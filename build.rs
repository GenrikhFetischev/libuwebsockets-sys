use std::env;
use std::path::{Path, PathBuf};

const DEFINES: &[&str] = &[
    "UWS_WITH_PROXY",
    #[cfg(feature = "tls")]
    "LIBUS_USE_OPENSSL",
    #[cfg(not(feature = "tls"))]
    "LIBUS_NO_SSL",
    "LIBUS_USE_LIBUV",
];

#[cfg(feature = "vendored")]
const USOCKETS_C_SOURCES: &[&str] = &[
    "uWebSockets/uSockets/src/bsd.c",
    "uWebSockets/uSockets/src/context.c",
    "uWebSockets/uSockets/src/loop.c",
    "uWebSockets/uSockets/src/quic.c",
    "uWebSockets/uSockets/src/socket.c",
    "uWebSockets/uSockets/src/udp.c",
    "uWebSockets/uSockets/src/eventing/epoll_kqueue.c",
    "uWebSockets/uSockets/src/eventing/gcd.c",
    "uWebSockets/uSockets/src/eventing/libuv.c",
    #[cfg(feature = "tls")]
    "uWebSockets/uSockets/src/crypto/openssl.c",
];

#[cfg(feature = "vendored")]
const USOCKETS_CPP_SOURCES: &[&str] = &["uWebSockets/uSockets/src/crypto/sni_tree.cpp"];

#[cfg(feature = "vendored")]
const CAPI_CPP_SOURCES: &[&str] = &["native/capi/libuwebsockets.cpp", "native/adapter.cpp"];

enum NativeDep {
    EnvOverride {
        include_dir: PathBuf,
        lib_dir: PathBuf,
        libs: &'static [&'static str],
    },
    PkgConfig {
        pkg_name: &'static str,
        include_paths: Vec<PathBuf>,
    },
}

fn is_static_requested() -> bool {
    env::var("PKG_CONFIG_ALL_STATIC")
        .map(|v| !v.is_empty() && v != "0" && !v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

fn emit_env_override_link_directives(lib_dir: &Path, libs: &[&str]) {
    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    let is_static = is_static_requested();
    for lib in libs {
        if is_static {
            println!("cargo:rustc-link-lib=static={lib}");
        } else {
            println!("cargo:rustc-link-lib={lib}");
        }
    }
}

fn emit_pkg_config_link_directives(pkg_name: &str) {
    pkg_config::Config::new()
        .cargo_metadata(true)
        .probe(pkg_name)
        .unwrap_or_else(|e| {
            panic!("Failed to emit pkg-config link directives for `{pkg_name}`: {e}")
        });
}

impl NativeDep {
    fn include_paths(&self) -> Vec<PathBuf> {
        match self {
            NativeDep::EnvOverride { include_dir, .. } => vec![include_dir.clone()],
            NativeDep::PkgConfig { include_paths, .. } => include_paths.clone(),
        }
    }

    fn emit_link_directives(&self) {
        match self {
            NativeDep::EnvOverride { lib_dir, libs, .. } => {
                emit_env_override_link_directives(lib_dir, libs);
            }
            NativeDep::PkgConfig { pkg_name, .. } => {
                emit_pkg_config_link_directives(pkg_name);
            }
        }
    }
}

fn discover_dep(env_var: &str, pkg_name: &'static str, libs: &'static [&'static str]) -> NativeDep {
    println!("cargo:rerun-if-env-changed={env_var}");
    if let Ok(dir) = env::var(env_var) {
        let root = PathBuf::from(&dir);
        let include_dir = root.join("include");
        let lib_dir = if root.join("lib").is_dir() {
            root.join("lib")
        } else if root.join("lib64").is_dir() {
            root.join("lib64")
        } else {
            root.join("lib")
        };
        if !include_dir.is_dir() {
            panic!(
                "{env_var} is set to `{dir}`, but include directory `{}` does not exist.",
                include_dir.display()
            );
        }
        return NativeDep::EnvOverride {
            include_dir,
            lib_dir,
            libs,
        };
    }

    let library = pkg_config::Config::new()
        .cargo_metadata(false)
        .probe(pkg_name)
        .unwrap_or_else(|e| {
            panic!(
                "Could not find `{pkg_name}` via pkg-config ({e}). \
         Install `{pkg_name}` development files and pkg-config, or set {env_var}=/path/to/prefix."
            )
        });

    NativeDep::PkgConfig {
        pkg_name,
        include_paths: library.include_paths,
    }
}

#[cfg(feature = "vendored")]
fn ensure_vendored_headers(manifest_dir: &Path) -> (PathBuf, PathBuf) {
    let capi_header = manifest_dir.join("native/capi/libuwebsockets.h");
    let usockets_header = manifest_dir.join("uWebSockets/uSockets/src/libusockets.h");

    if !capi_header.is_file() || !usockets_header.is_file() {
        panic!(
            "Missing vendored uWebSockets/uSockets headers (`{}` and/or `{}`).\n\
       If building from a git checkout, initialize submodules with:\n\
       \n    git submodule update --init --recursive\n",
            capi_header.display(),
            usockets_header.display()
        );
    }

    (capi_header, usockets_header)
}

#[cfg(not(feature = "vendored"))]
enum SystemUws {
    EnvOverride {
        lib_dir: PathBuf,
    },
    PkgConfig {
        pkg_name: &'static str,
        include_paths: Vec<PathBuf>,
    },
}

#[cfg(not(feature = "vendored"))]
impl SystemUws {
    fn include_paths(&self) -> &[PathBuf] {
        match self {
            SystemUws::EnvOverride { .. } => &[],
            SystemUws::PkgConfig { include_paths, .. } => include_paths,
        }
    }

    fn emit_link_directives(&self) {
        match self {
            SystemUws::EnvOverride { lib_dir } => {
                emit_env_override_link_directives(lib_dir, &["uwebsockets"]);
            }
            SystemUws::PkgConfig { pkg_name, .. } => {
                emit_pkg_config_link_directives(pkg_name);
            }
        }
    }
}

#[cfg(not(feature = "vendored"))]
fn discover_system_uws() -> SystemUws {
    if let Ok(dir) = env::var("UWS_LIB_DIR") {
        let lib_dir = PathBuf::from(&dir);
        if !lib_dir.is_dir() {
            panic!(
                "UWS_LIB_DIR is set to `{dir}`, but directory `{}` does not exist.",
                lib_dir.display()
            );
        }
        return SystemUws::EnvOverride { lib_dir };
    }

    for pkg_name in ["uwebsockets", "libuwebsockets"] {
        if let Ok(library) = pkg_config::Config::new()
            .cargo_metadata(false)
            .probe(pkg_name)
        {
            return SystemUws::PkgConfig {
                pkg_name,
                include_paths: library.include_paths,
            };
        }
    }

    panic!(
    "Non-vendored build (`default-features = false`) could not find a preinstalled `libuwebsockets`.\n\
     Tried:\n\
       1. `UWS_LIB_DIR` environment variable (not set)\n\
       2. `pkg-config` for `uwebsockets` and `libuwebsockets` (not found)\n\
     To fix this, either:\n\
       - Set `UWS_LIB_DIR=/path/to/lib` (and optionally `UWS_INCLUDE_DIR=/path/to/include`),\n\
       - Install a system `libuwebsockets` package with pkg-config metadata, or\n\
       - Enable the default `vendored` feature to compile uWebSockets from source."
  );
}

#[cfg(not(feature = "vendored"))]
fn resolve_non_vendored_headers(
    manifest_dir: &Path,
    system_uws: &SystemUws,
) -> (PathBuf, Vec<PathBuf>) {
    let vendored_us_src = manifest_dir.join("uWebSockets/uSockets/src");

    if let Ok(dir) = env::var("UWS_INCLUDE_DIR") {
        let inc_dir = PathBuf::from(&dir);
        let capi_header = inc_dir.join("libuwebsockets.h");
        if !capi_header.is_file() {
            panic!(
                "UWS_INCLUDE_DIR is set to `{dir}`, but `{}` does not exist.",
                capi_header.display()
            );
        }
        let mut extra_includes = vec![inc_dir.clone()];
        if !inc_dir.join("libusockets.h").is_file()
            && vendored_us_src.join("libusockets.h").is_file()
        {
            extra_includes.push(vendored_us_src);
        }
        return (capi_header, extra_includes);
    }

    for inc_dir in system_uws.include_paths() {
        let capi_header = inc_dir.join("libuwebsockets.h");
        if capi_header.is_file() {
            let mut extra_includes = system_uws.include_paths().to_vec();
            if !inc_dir.join("libusockets.h").is_file()
                && vendored_us_src.join("libusockets.h").is_file()
            {
                extra_includes.push(vendored_us_src);
            }
            return (capi_header, extra_includes);
        }
    }

    let vendored_capi_header = manifest_dir.join("native/capi/libuwebsockets.h");
    let vendored_us_header = vendored_us_src.join("libusockets.h");
    if vendored_capi_header.is_file() && vendored_us_header.is_file() {
        println!("cargo:rerun-if-changed={}", vendored_capi_header.display());
        println!("cargo:rerun-if-changed={}", vendored_us_header.display());
        return (vendored_capi_header, vec![vendored_us_src]);
    }

    panic!(
    "Non-vendored build could not locate `libuwebsockets.h` for bindgen.\n\
     Set `UWS_INCLUDE_DIR=/path/to/include` containing `libuwebsockets.h` (and `libusockets.h`),\n\
     or initialize the vendored `uWebSockets` submodule (`git submodule update --init --recursive`)."
  );
}

#[cfg(feature = "vendored")]
fn new_native_build(
    manifest_dir: &Path,
    cpp: bool,
    std: &str,
    includes: &[&Path],
    dep_includes: &[PathBuf],
    sources: &[&str],
) -> cc::Build {
    let mut build = cc::Build::new();
    if cpp {
        build.cpp(true);
    }
    build.std(std).pic(true).warnings(false);
    for define in DEFINES {
        build.define(define, None);
    }
    for inc in includes {
        build.include(inc);
    }
    for inc in dep_includes {
        build.include(inc);
    }
    for rel in sources {
        build.file(manifest_dir.join(rel));
    }
    build
}

#[cfg(not(feature = "vendored"))]
fn emit_cpp_stdlib(target_os: &str) {
    if target_os == "macos" || target_os == "ios" || target_os == "freebsd" {
        println!("cargo:rustc-link-lib=c++");
    } else {
        println!("cargo:rustc-link-lib=stdc++");
    }
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=PKG_CONFIG_ALL_STATIC");
    println!("cargo:rerun-if-env-changed=PKG_CONFIG_PATH");
    println!("cargo:rerun-if-env-changed=UWS_LIB_DIR");
    println!("cargo:rerun-if-env-changed=UWS_INCLUDE_DIR");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "windows" {
        panic!("Windows is not currently supported");
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    #[cfg(not(feature = "vendored"))]
    let system_uws = discover_system_uws();

    #[cfg(feature = "vendored")]
    let (capi_header, extra_includes) = {
        let us_src_dir = manifest_dir.join("uWebSockets/uSockets/src");
        let (capi_header, usockets_header) = ensure_vendored_headers(&manifest_dir);
        println!("cargo:rerun-if-changed={}", capi_header.display());
        println!("cargo:rerun-if-changed={}", usockets_header.display());
        (capi_header, vec![us_src_dir])
    };

    #[cfg(not(feature = "vendored"))]
    let (capi_header, extra_includes) = resolve_non_vendored_headers(&manifest_dir, &system_uws);

    let libuv = discover_dep("LIBUV_DIR", "libuv", &["uv"]);
    #[cfg(feature = "tls")]
    let openssl = discover_dep("OPENSSL_DIR", "openssl", &["ssl", "crypto"]);
    let zlib = discover_dep("ZLIB_DIR", "zlib", &["z"]);

    let mut dep_includes: Vec<PathBuf> = Vec::new();
    dep_includes.extend(libuv.include_paths());
    #[cfg(feature = "tls")]
    dep_includes.extend(openssl.include_paths());
    dep_includes.extend(zlib.include_paths());

    let mut bindgen_builder = bindgen::Builder::default()
        .header(capi_header.display().to_string())
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()));

    for define in DEFINES {
        bindgen_builder = bindgen_builder.clang_arg(format!("-D{define}"));
    }

    for inc in &extra_includes {
        bindgen_builder = bindgen_builder.clang_arg(format!("-I{}", inc.display()));
    }
    for inc in &dep_includes {
        bindgen_builder = bindgen_builder.clang_arg(format!("-I{}", inc.display()));
    }

    bindgen_builder
        .generate()
        .expect("Unable to generate bindings")
        .write_to_file(out_dir.join("bindings.rs"))
        .expect("Couldn't write bindings!");

    #[cfg(feature = "vendored")]
    {
        let uws_dir = manifest_dir.join("uWebSockets");
        let uws_src_dir = uws_dir.join("src");
        let us_src_dir = uws_dir.join("uSockets/src");

        // Engine updates can change only transitive C++ or uSockets headers.
        println!("cargo:rerun-if-changed={}", uws_src_dir.display());
        println!("cargo:rerun-if-changed={}", us_src_dir.display());

        for rel in CAPI_CPP_SOURCES
            .iter()
            .chain(USOCKETS_C_SOURCES.iter())
            .chain(USOCKETS_CPP_SOURCES.iter())
        {
            println!(
                "cargo:rerun-if-changed={}",
                manifest_dir.join(rel).display()
            );
        }

        // 1. Compile uWebSockets CAPI (C++17) -> libuwebsockets.a
        // Emitted first so GNU ld resolves its references into libusockets_c,
        // libusockets_cpp, transitive system libraries, and the C++ stdlib.
        new_native_build(
            &manifest_dir,
            true,
            "c++17",
            &[&uws_src_dir, &us_src_dir],
            &dep_includes,
            CAPI_CPP_SOURCES,
        )
        // HttpParser trims bytes below 33 using plain char comparisons.
        // Match unsigned-char platforms for opaque HTTP header values.
        .flag("-funsigned-char")
        .compile("uwebsockets");

        // 2. Compile uSockets C translation units (C11) -> libusockets_c.a
        let mut usockets_c_build = new_native_build(
            &manifest_dir,
            false,
            "c11",
            &[&us_src_dir],
            &dep_includes,
            USOCKETS_C_SOURCES,
        );
        usockets_c_build.flag_if_supported("-pthread");
        usockets_c_build.compile("usockets_c");

        // 3. Compile uSockets C++ translation unit (sni_tree.cpp, C++17) -> libusockets_cpp.a
        #[cfg(feature = "tls")]
        // Placed after libusockets_c so GNU ld resolves openssl.c -> sni_* symbols,
        // and cc automatically emits C++ stdlib linking after this archive as well.
        new_native_build(
            &manifest_dir,
            true,
            "c++17",
            &[&us_src_dir],
            &dep_includes,
            USOCKETS_CPP_SOURCES,
        )
        .compile("usockets_cpp");

        // 4. Emit transitive native library link directives after all local archives.
        libuv.emit_link_directives();
        #[cfg(feature = "tls")]
        openssl.emit_link_directives();
        zlib.emit_link_directives();
    }

    #[cfg(not(feature = "vendored"))]
    {
        // Emit preinstalled libuwebsockets first so linkers resolve its transitive
        // references against libuv, openssl, zlib, and the C++ standard library.
        system_uws.emit_link_directives();
        libuv.emit_link_directives();
        #[cfg(feature = "tls")]
        openssl.emit_link_directives();
        zlib.emit_link_directives();
        emit_cpp_stdlib(&target_os);
    }
}

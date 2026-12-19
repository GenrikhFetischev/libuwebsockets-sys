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
    #[cfg(feature = "vendored")]
    Cargo(Vec<PathBuf>),
    EnvOverride {
        include_dir: PathBuf,
        lib_dir: PathBuf,
        libs: &'static [&'static str],
    },
    PkgConfig {
        pkg_name: &'static str,
        library: Box<pkg_config::Library>,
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

// pkg-config-rs emits static= only for archives outside the system roots.
// A bare -l would prefer a sibling shared library and check the wrong ABI.
#[cfg(not(feature = "vendored"))]
fn pkg_archive(package: &str, paths: &[PathBuf], name: &str) -> Option<PathBuf> {
    let key = package.to_ascii_uppercase().replace('-', "_");
    if env::var_os(format!("{key}_STATIC")).is_none()
        && (env::var_os(format!("{key}_DYNAMIC")).is_some()
            || env::var_os("PKG_CONFIG_ALL_STATIC").is_none())
    {
        return None;
    }
    let roots = if cfg!(target_os = "macos") {
        vec![PathBuf::from("/Library"), PathBuf::from("/System")]
    } else {
        vec![env::var_os("PKG_CONFIG_SYSROOT_DIR")
            .or_else(|| env::var_os("SYSROOT"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/usr"))]
    };
    paths
        .iter()
        .filter(|dir| !roots.iter().any(|root| dir.starts_with(root)))
        .map(|dir| dir.join(format!("lib{name}.a")))
        .find(|file| file.is_file())
}

impl NativeDep {
    fn include_paths(&self) -> Vec<PathBuf> {
        match self {
            #[cfg(feature = "vendored")]
            Self::Cargo(paths) => paths.clone(),
            NativeDep::EnvOverride { include_dir, .. } => vec![include_dir.clone()],
            NativeDep::PkgConfig { library, .. } => library.include_paths.clone(),
        }
    }

    #[cfg(not(feature = "vendored"))]
    fn link_probe(&self, command: &mut std::process::Command) {
        match self {
            Self::EnvOverride { lib_dir, libs, .. } => {
                command.arg("-L").arg(lib_dir);
                for name in *libs {
                    if is_static_requested() {
                        command.arg(lib_dir.join(format!("lib{name}.a")));
                    } else {
                        command.arg(format!("-l{name}"));
                    }
                }
            }
            Self::PkgConfig { library, pkg_name } => {
                for dir in &library.link_paths {
                    command.arg("-L").arg(dir);
                }
                for name in &library.libs {
                    if let Some(archive) = pkg_archive(pkg_name, &library.link_paths, name) {
                        command.arg(archive);
                    } else {
                        command.arg(format!("-l{name}"));
                    }
                }
                command.args(&library.link_files);
                for path in &library.framework_paths {
                    command.arg("-F").arg(path);
                }
                for framework in &library.frameworks {
                    command.arg("-framework").arg(framework);
                }
                for args in &library.ld_args {
                    command.arg(format!("-Wl,{}", args.join(",")));
                }
            }
        }
    }

    #[cfg(not(feature = "vendored"))]
    fn watch_uws_library(&self) {
        let paths = match self {
            Self::EnvOverride { lib_dir, .. } => std::slice::from_ref(lib_dir),
            Self::PkgConfig { library, .. } => library.link_paths.as_slice(),
        };
        for dir in paths {
            for suffix in ["a", "so", "dylib"] {
                let file = dir.join(format!("libuwebsockets.{suffix}"));
                if file.is_file() {
                    println!("cargo:rerun-if-changed={}", file.display());
                }
            }
        }
    }

    fn emit_link_directives(&self) {
        match self {
            #[cfg(feature = "vendored")]
            Self::Cargo(_) => {} // Cargo links the sys crate after our native archives.
            NativeDep::EnvOverride { lib_dir, libs, .. } => {
                emit_env_override_link_directives(lib_dir, libs);
            }
            NativeDep::PkgConfig { pkg_name, .. } => {
                emit_pkg_config_link_directives(pkg_name);
            }
        }
    }
}

fn discover_dep(
    bundled: bool,
    metadata: &str,
    env_var: &str,
    pkg_name: &'static str,
    libs: &'static [&'static str],
) -> NativeDep {
    #[cfg(feature = "vendored")]
    if bundled {
        // libuv-sys2 emits an include path relative to its own source tree.
        if metadata == "DEP_UV_INCLUDE" {
            println!("cargo:rerun-if-changed=native/libuv/include");
            return NativeDep::Cargo(vec![PathBuf::from("native/libuv/include")]);
        }
        let paths = env::var_os(metadata).unwrap_or_else(|| panic!("Missing {metadata}"));
        return NativeDep::Cargo(env::split_paths(&paths).collect());
    }
    #[cfg(not(feature = "vendored"))]
    let _ = (bundled, metadata);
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
        library: Box::new(library),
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
const MODE: &str = if cfg!(feature = "tls") {
    "tls"
} else {
    "plain"
};

#[cfg(not(feature = "vendored"))]
fn incompatible(reason: impl std::fmt::Display) -> ! {
    panic!(
        "{reason}. Expected uWebSockets ABI revision 2 ({MODE}). Rebuild with \
        python3 scripts/install-native.py --prefix /path/to/prefix --mode {MODE} \
        and set PKG_CONFIG_PATH or both UWS_LIB_DIR and UWS_INCLUDE_DIR."
    )
}

#[cfg(not(feature = "vendored"))]
fn discover_system_uws() -> NativeDep {
    if let Some(dir) = env::var_os("UWS_LIB_DIR") {
        let lib_dir = PathBuf::from(dir);
        if !lib_dir.is_dir() {
            incompatible(format!("Missing UWS_LIB_DIR {}", lib_dir.display()));
        }
        let include_dir = env::var_os("UWS_INCLUDE_DIR")
            .unwrap_or_else(|| incompatible("Missing UWS_INCLUDE_DIR"));
        return NativeDep::EnvOverride {
            lib_dir,
            include_dir: include_dir.into(),
            libs: &["uwebsockets"],
        };
    }

    for pkg_name in ["uwebsockets", "libuwebsockets"] {
        if let Ok(library) = pkg_config::Config::new()
            .cargo_metadata(false)
            .probe(pkg_name)
        {
            return NativeDep::PkgConfig {
                pkg_name,
                library: Box::new(library),
            };
        }
    }
    incompatible("Could not find uwebsockets or libuwebsockets via pkg-config")
}

#[cfg(not(feature = "vendored"))]
fn installed_headers(uws: &NativeDep) -> (PathBuf, Vec<PathBuf>) {
    let paths = env::var_os("UWS_INCLUDE_DIR")
        .map(|dir| vec![PathBuf::from(dir)])
        .unwrap_or_else(|| uws.include_paths());
    let dir = paths
        .iter()
        .find(|dir| dir.join("libuwebsockets.h").is_file())
        .unwrap_or_else(|| incompatible(format!("Missing libuwebsockets.h in {paths:?}")));
    let sockets = dir.join("libusockets.h");
    if !sockets.is_file() {
        incompatible(format!("Missing {}", sockets.display()));
    }
    (dir.join("libuwebsockets.h"), paths)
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
fn cpp_stdlib(target_os: &str) -> &str {
    if target_os == "macos" || target_os == "ios" || target_os == "freebsd" {
        "c++"
    } else {
        "stdc++"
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

    #[cfg(feature = "vendored")]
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
    let (capi_header, extra_includes) = installed_headers(&system_uws);

    let libuv = discover_dep(
        cfg!(feature = "bundled-libuv"),
        "DEP_UV_INCLUDE",
        "LIBUV_DIR",
        "libuv",
        &["uv"],
    );
    #[cfg(feature = "tls")]
    let openssl = discover_dep(
        cfg!(feature = "bundled-openssl"),
        "DEP_OPENSSL_INCLUDE",
        "OPENSSL_DIR",
        "openssl",
        &["ssl", "crypto"],
    );
    let zlib = discover_dep(
        cfg!(feature = "bundled-zlib"),
        "DEP_Z_INCLUDE",
        "ZLIB_DIR",
        "zlib",
        &["z"],
    );

    let mut dep_includes: Vec<PathBuf> = Vec::new();
    dep_includes.extend(libuv.include_paths());
    #[cfg(feature = "tls")]
    dep_includes.extend(openssl.include_paths());
    dep_includes.extend(zlib.include_paths());

    #[cfg(not(feature = "vendored"))]
    {
        println!("cargo:rerun-if-changed=native/check-abi.c");
        let mut build = cc::Build::new();
        build
            .std("c11")
            .include(capi_header.parent().unwrap())
            .includes(&extra_includes)
            .includes(&dep_includes);
        for define in DEFINES {
            build.define(define, None);
        }
        let mut probe = build.get_compiler().to_command();
        probe.arg(format!(
            "-DEXPECTED_TLS={}",
            u8::from(cfg!(feature = "tls"))
        ));
        let symbol = format!("uws_rs_abi_2_{MODE}");
        probe
            .arg(format!("-DEXPECTED_ABI={symbol}"))
            .args(["native/check-abi.c", "-o"])
            .arg(out_dir.join("check-abi"));
        system_uws.watch_uws_library();
        system_uws.link_probe(&mut probe);
        libuv.link_probe(&mut probe);
        #[cfg(feature = "tls")]
        openssl.link_probe(&mut probe);
        zlib.link_probe(&mut probe);
        probe.arg(format!("-l{}", cpp_stdlib(&target_os)));
        if !probe
            .status()
            .expect("failed to invoke target compiler")
            .success()
        {
            incompatible(format!(
                "Target probe failed for installed headers, {symbol} and v1 adapter"
            ));
        }
    }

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

        println!("cargo:rerun-if-changed=native/private.hpp");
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
        .flag("-include")
        .flag("native/private.hpp")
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
        println!("cargo:rustc-link-lib={}", cpp_stdlib(&target_os));
    }
}

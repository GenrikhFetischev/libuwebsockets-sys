use std::env;
use std::path::{Path, PathBuf};

#[cfg(feature = "uws_vendored")]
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
  "uWebSockets/uSockets/src/crypto/openssl.c",
];

#[cfg(feature = "uws_vendored")]
const USOCKETS_CPP_SOURCES: &[&str] = &["uWebSockets/uSockets/src/crypto/sni_tree.cpp"];

#[cfg(feature = "uws_vendored")]
const CAPI_CPP_SOURCES: &[&str] = &["uWebSockets/capi/libuwebsockets.cpp"];

#[cfg_attr(not(feature = "uws_vendored"), allow(dead_code))]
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

impl NativeDep {
  fn include_paths(&self) -> Vec<PathBuf> {
    match self {
      NativeDep::EnvOverride { include_dir, .. } => vec![include_dir.clone()],
      NativeDep::PkgConfig { include_paths, .. } => include_paths.clone(),
    }
  }

  #[cfg(feature = "uws_vendored")]
  fn emit_link_directives(&self) {
    match self {
      NativeDep::EnvOverride { lib_dir, libs, .. } => {
        println!("cargo:rustc-link-search=native={}", lib_dir.display());
        let is_static = env::var("PKG_CONFIG_ALL_STATIC")
          .map(|v| !v.is_empty() && v != "0" && !v.eq_ignore_ascii_case("false"))
          .unwrap_or(false);
        for lib in *libs {
          if is_static {
            println!("cargo:rustc-link-lib=static={lib}");
          } else {
            println!("cargo:rustc-link-lib={lib}");
          }
        }
      }
      NativeDep::PkgConfig { pkg_name, .. } => {
        pkg_config::Config::new()
          .cargo_metadata(true)
          .probe(pkg_name)
          .unwrap_or_else(|e| {
            panic!("Failed to emit pkg-config link directives for `{pkg_name}`: {e}")
          });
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

fn ensure_submodule_headers(manifest_dir: &Path) -> (PathBuf, PathBuf) {
  let capi_header = manifest_dir.join("uWebSockets/capi/libuwebsockets.h");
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

fn main() {
  println!("cargo:rerun-if-changed=build.rs");
  println!("cargo:rerun-if-env-changed=PKG_CONFIG_ALL_STATIC");
  println!("cargo:rerun-if-env-changed=PKG_CONFIG_PATH");

  let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
  if target_os == "windows" {
    panic!("Windows is not currently supported");
  }

  let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
  let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
  let uws_dir = manifest_dir.join("uWebSockets");
  let us_src_dir = uws_dir.join("uSockets/src");

  let (capi_header, usockets_header) = ensure_submodule_headers(&manifest_dir);
  println!("cargo:rerun-if-changed={}", capi_header.display());
  println!("cargo:rerun-if-changed={}", usockets_header.display());

  let libuv = discover_dep("LIBUV_DIR", "libuv", &["uv"]);
  let openssl = discover_dep("OPENSSL_DIR", "openssl", &["ssl", "crypto"]);
  let zlib = discover_dep("ZLIB_DIR", "zlib", &["z"]);

  let mut dep_includes: Vec<PathBuf> = Vec::new();
  dep_includes.extend(libuv.include_paths());
  dep_includes.extend(openssl.include_paths());
  dep_includes.extend(zlib.include_paths());

  let mut bindgen_builder = bindgen::Builder::default()
    .clang_arg(format!("-I{}", us_src_dir.display()))
    .clang_arg("-DUWS_WITH_PROXY")
    .clang_arg("-DLIBUS_USE_OPENSSL")
    .clang_arg("-DLIBUS_USE_LIBUV")
    .header(capi_header.display().to_string())
    .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()));

  for inc in &dep_includes {
    bindgen_builder = bindgen_builder.clang_arg(format!("-I{}", inc.display()));
  }

  bindgen_builder
    .generate()
    .expect("Unable to generate bindings")
    .write_to_file(out_dir.join("bindings.rs"))
    .expect("Couldn't write bindings!");

  #[cfg(feature = "uws_vendored")]
  {
    let uws_src_dir = uws_dir.join("src");
    for rel in CAPI_CPP_SOURCES
      .iter()
      .chain(USOCKETS_C_SOURCES.iter())
      .chain(USOCKETS_CPP_SOURCES.iter())
    {
      println!("cargo:rerun-if-changed={}", manifest_dir.join(rel).display());
    }

    // 1. Compile uWebSockets CAPI (C++17) -> libuwebsockets.a
    // Emitted first so GNU ld resolves its references into libusockets_c,
    // libusockets_cpp, transitive system libraries, and the C++ stdlib.
    let mut capi_build = cc::Build::new();
    capi_build
      .cpp(true)
      .std("c++17")
      .pic(true)
      .define("UWS_WITH_PROXY", None)
      .define("LIBUS_USE_OPENSSL", None)
      .define("LIBUS_USE_LIBUV", None)
      .include(&uws_src_dir)
      .include(&us_src_dir)
      .warnings(false);
    for inc in &dep_includes {
      capi_build.include(inc);
    }
    for rel in CAPI_CPP_SOURCES {
      capi_build.file(manifest_dir.join(rel));
    }
    capi_build.compile("uwebsockets");

    // 2. Compile uSockets C translation units (C11) -> libusockets_c.a
    let mut usockets_c_build = cc::Build::new();
    usockets_c_build
      .std("c11")
      .pic(true)
      .flag_if_supported("-pthread")
      .define("UWS_WITH_PROXY", None)
      .define("LIBUS_USE_OPENSSL", None)
      .define("LIBUS_USE_LIBUV", None)
      .include(&us_src_dir)
      .warnings(false);
    for inc in &dep_includes {
      usockets_c_build.include(inc);
    }
    for rel in USOCKETS_C_SOURCES {
      usockets_c_build.file(manifest_dir.join(rel));
    }
    usockets_c_build.compile("usockets_c");

    // 3. Compile uSockets C++ translation unit (sni_tree.cpp, C++17) -> libusockets_cpp.a
    // Placed after libusockets_c so GNU ld resolves openssl.c -> sni_* symbols,
    // and cc automatically emits C++ stdlib linking after this archive as well.
    let mut usockets_cpp_build = cc::Build::new();
    usockets_cpp_build
      .cpp(true)
      .std("c++17")
      .pic(true)
      .define("UWS_WITH_PROXY", None)
      .define("LIBUS_USE_OPENSSL", None)
      .define("LIBUS_USE_LIBUV", None)
      .include(&us_src_dir)
      .warnings(false);
    for inc in &dep_includes {
      usockets_cpp_build.include(inc);
    }
    for rel in USOCKETS_CPP_SOURCES {
      usockets_cpp_build.file(manifest_dir.join(rel));
    }
    usockets_cpp_build.compile("usockets_cpp");

    // 4. Emit transitive native library link directives after all local archives.
    libuv.emit_link_directives();
    openssl.emit_link_directives();
    zlib.emit_link_directives();
  }
}

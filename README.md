# libuwebsockets-sys

Low-level Rust FFI bindings to the [uWebSockets CAPI](https://github.com/uNetworking/uWebSockets).

`libuwebsockets-sys` handles native compilation (in `vendored` mode) and emits all required linker directives (`libuv`, `openssl`, `zlib`, and the platform C++ standard library), so downstream crates do not need a custom `build.rs`.

This crate maintains the C API in [native/capi](native/capi). We copied
`libuwebsockets.h` and `libuwebsockets.cpp` unchanged from
[uWebSockets v20.58.0](https://github.com/uNetworking/uWebSockets/tree/fc2b7be765983fbce8a3839bc3ff16b51c81b44b/capi),
including their original notices. The upstream submodule supplies the engine
headers and uSockets sources.

## Host Prerequisites

Building `libuwebsockets-sys` requires:

- A C11 and C++17 compiler toolchain (Clang or GCC)
- `pkg-config`
- `libclang` (required by `bindgen` at build time)
- `libuv` development headers and libraries
- `openssl` (`libssl`, `libcrypto`) development headers and libraries for TLS builds only
- `zlib` development headers and libraries

### macOS (Homebrew)

Xcode Command Line Tools provide Clang, `libclang`, and `zlib`. Install the remaining dependencies with Homebrew:

```bash
xcode-select --install
brew install pkg-config libuv openssl@3
```

Both OpenSSL 3.x (`openssl@3`) and Homebrew OpenSSL 4.x (`openssl` / `openssl@4`) are supported on macOS. If Homebrew's OpenSSL formula is keg-only and not on your default `PKG_CONFIG_PATH`, either expose it to `pkg-config` or set `OPENSSL_DIR`:

```bash
export PKG_CONFIG_PATH="$(brew --prefix openssl@3)/lib/pkgconfig:${PKG_CONFIG_PATH}"
# or:
export OPENSSL_DIR="$(brew --prefix openssl@3)"
```

### Linux (Debian / Ubuntu)

```bash
sudo apt-get update
sudo apt-get install -y \
  build-essential \
  pkg-config \
  libclang-dev \
  libuv1-dev \
  libssl-dev \
  zlib1g-dev
```

## Migration to 0.1.0

The bundled adapter in [native/adapter.cpp](native/adapter.cpp) defines the
`uws_rs_v1_` symbols required by the Rust wrappers. System installations must
provide the same adapter built against compatible native sources. Default
features include TLS. Disable defaults and enable only `vendored` to omit
OpenSSL and compile with LIBUS_NO_SSL.

## Build Modes & Cargo Features

### Vendored (default)

```toml
[dependencies]
libuwebsockets-sys = "0.1.0"
```

The `vendored` feature is enabled by default. It compiles the bundled `uWebSockets` CAPI and `uSockets` sources out-of-tree inside Cargo's `OUT_DIR` using the `cc` crate, generates FFI bindings with `bindgen`, and links `libuv`, `openssl`, `zlib`, and the platform C++ standard library (`c++` on macOS, `stdc++` on Linux).

`uws_vendored` is retained as a compatibility alias for `vendored`.

### Install a native library

On Linux or macOS, use Python 3.9+, Cargo, `ar` and the build prerequisites
above. Initialize submodules for a Git checkout. Run this from the sys crate
directory on the target host, with dependencies visible through `pkg-config`.

```bash
prefix="$HOME/.local/uws-plain"
python3 scripts/install-native.py --prefix "$prefix" --mode plain
export PKG_CONFIG_PATH="$prefix/lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
pkg-config --cflags --libs uwebsockets
```

The helper builds the vendored release profile. It combines the bridge,
adapter, uSockets C objects and (for TLS) SNI C++ object into
`lib/libuwebsockets.a`. The relocatable `lib/pkgconfig/uwebsockets.pc`
lists the C++ runtime, zlib, libuv and (for TLS) OpenSSL. Use
`pkg-config --static --libs uwebsockets` for static transitive dependencies.

For TLS, rerun with `--mode tls` and a separate prefix, select that prefix
and add `features = ["tls"]` to the non-vendored dependency below.
Rebuild after changing revisions or native build settings. Reusing a prefix
replaces its archive, both headers and pkg-config file.

Both installed headers identify ABI revision 2 (four-argument pre-open)
and TLS mode (0 plain, 1 TLS). The macros are `UWS_ABI_REVISION` and
`UWS_ABI_TLS` in `include/libuwebsockets.h`, and `USOCKETS_ABI_REVISION`
and `USOCKETS_ABI_TLS` in `include/libusockets.h`. The matching adapter
exports `uws_rs_abi_2_plain` or `uws_rs_abi_2_tls`.

To bypass uWebSockets pkg-config discovery, set both directories instead.

```bash
export UWS_LIB_DIR="$prefix/lib"
export UWS_INCLUDE_DIR="$prefix/include"
```

From a source checkout, run `python3 scripts/test-install.py` to build
temporary installations in both modes, run standalone C and Rust consumers,
and check plain binaries for OpenSSL dependencies.

### Non-vendored (system library)

Disable default features to skip compiling `uWebSockets`/`uSockets` and link against a preinstalled `libuwebsockets`:

```toml
[dependencies]
libuwebsockets-sys = { version = "0.1.0", default-features = false }
```

In non-vendored mode, `build.rs` still runs `bindgen` and links transitive native dependencies (`libuv`, `zlib`, the C++ standard library and OpenSSL when TLS is enabled). It locates `libuwebsockets` in the following order:

1. `UWS_LIB_DIR`: directory containing the prebuilt `libuwebsockets` library (`cargo:rustc-link-search=native=$UWS_LIB_DIR` and `cargo:rustc-link-lib=uwebsockets`).
2. `pkg-config`: probes `uwebsockets`, then `libuwebsockets`.

For headers passed to `bindgen`, non-vendored mode checks:

1. `UWS_INCLUDE_DIR`: directory containing `libuwebsockets.h` (and `libusockets.h` if not using the bundled submodule header).
2. Include paths reported by `pkg-config` (when resolved via `pkg-config`).
3. Bundled headers (`native/capi` and `uWebSockets/uSockets/src`) if present.

## Environment Variable Overrides

Transitive native dependencies are discovered via `pkg-config` by default, with explicit prefix overrides for custom or non-`pkg-config` environments:

| Variable | Description |
| --- | --- |
| `OPENSSL_DIR` | Prefix containing `include/` and `lib/` (or `lib64/`) for OpenSSL (`ssl`, `crypto`). |
| `LIBUV_DIR` | Prefix containing `include/` and `lib/` (or `lib64/`) for `libuv` (`uv`). |
| `ZLIB_DIR` | Prefix containing `include/` and `lib/` (or `lib64/`) for `zlib` (`z`). |
| `PKG_CONFIG_ALL_STATIC` | When set to `1`, links `pkg-config`, `*_DIR`-overridden transitive dependencies, and `UWS_LIB_DIR` statically. |
| `UWS_LIB_DIR` | Non-vendored mode: directory containing prebuilt `libuwebsockets`. |
| `UWS_INCLUDE_DIR` | Non-vendored mode: directory containing `libuwebsockets.h` for `bindgen`. |

## Development

When building from a git checkout, initialize the `uWebSockets` and nested `uSockets` submodules:

```bash
git submodule update --init --recursive
cargo test
```

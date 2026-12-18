"""Install the host's Cargo-built uWebSockets C API under a chosen prefix."""

import argparse
import json
from pathlib import Path
import subprocess
import sys
import tempfile

SYS = Path(__file__).resolve().parents[1]


def build(mode):
    metadata = subprocess.check_output(
        ["cargo", "metadata", "--format-version=1", "--no-deps"], cwd=SYS)
    package = next(p for p in json.loads(metadata)["packages"]
                   if Path(p["manifest_path"]).resolve() == SYS / "Cargo.toml")
    features = "vendored,tls" if mode == "tls" else "vendored"
    messages = subprocess.check_output([
        "cargo", "build", "--release", "--lib", "--no-default-features",
        "--features", features, "--message-format=json-render-diagnostics",
    ], cwd=SYS)
    for message in map(json.loads, messages.splitlines()):
        if (message["reason"] == "build-script-executed"
                and message["package_id"] == package["id"]):
            return Path(message["out_dir"]), package["version"]
    raise RuntimeError("Cargo did not report the sys build output directory")


def combine(out, lib, mode):
    # Extract only the selected archives. OUT_DIR can contain stale objects.
    archives = ["libuwebsockets.a", "libusockets_c.a"]
    if mode == "tls":
        archives.append("libusockets_cpp.a")
    with tempfile.TemporaryDirectory(dir=lib) as directory:
        stage = Path(directory)
        for archive in archives:
            subprocess.run(["ar", "x", out / archive], cwd=stage, check=True)
        combined = stage / "libuwebsockets.a"
        subprocess.run(["ar", "rcs", combined, *sorted(stage.glob("*.o"))], check=True)
        combined.replace(lib / combined.name)


def install(prefix, mode):
    out, version = build(mode)
    include = prefix / "include"
    lib = prefix / "lib"
    include.mkdir(parents=True, exist_ok=True)
    (lib / "pkgconfig").mkdir(parents=True, exist_ok=True)
    combine(out, lib, mode)
    headers = {
        "UWS": SYS / "native/capi/libuwebsockets.h",
        "USOCKETS": SYS / "uWebSockets/uSockets/src/libusockets.h",
    }
    for name, source in headers.items():
        metadata = (f"#define {name}_ABI_REVISION 2\n"
                    f"#define {name}_ABI_TLS {int(mode == 'tls')}\n")
        (include / source.name).write_bytes(metadata.encode() + source.read_bytes())

    cpp = "c++" if sys.platform == "darwin" else "stdc++"
    requires = "libuv zlib" + (" openssl" if mode == "tls" else "")
    (lib / "pkgconfig/uwebsockets.pc").write_text(f"""prefix=${{pcfiledir}}/../..
libdir=${{prefix}}/lib
includedir=${{prefix}}/include

Name: uwebsockets
Description: uWebSockets C API and Rust adapter
Version: {version}
Requires: {requires}
Libs: -L${{libdir}} -luwebsockets -l{cpp}
Cflags: -I${{includedir}}
""")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--prefix", type=Path, required=True)
    parser.add_argument("--mode", choices=["plain", "tls"], required=True)
    args = parser.parse_args()
    install(args.prefix.resolve(), args.mode)

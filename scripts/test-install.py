"""Verify installed native libraries from an independent Cargo project."""

import json
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile

SYS = Path(__file__).resolve().parents[1]


def install(prefix, mode):
    subprocess.run([sys.executable, SYS / "scripts/install-native.py",
                    "--mode", mode, "--prefix", prefix], check=True)


def consumer(root, prefix, mode, discovery):
    project = root / f"{mode}-{discovery}"
    (project / "src").mkdir(parents=True)
    (project / "Cargo.toml").write_text(f"""
[package]
name = "consumer-{mode}-{discovery}"
version = "0.0.0"
edition = "2021"

[dependencies.libuwebsockets-sys]
path = "{SYS}"
default-features = false
features = { '["tls"]' if mode == "tls" else '[]' }
""")
    (project / "src/main.rs").write_text("""
use libuwebsockets_sys::*;
fn main() {
    assert_eq!(UWS_ABI_REVISION, 2);
    assert_eq!(USOCKETS_ABI_REVISION, 2);
    unsafe {
        let handle = uws_rs_v1_loop();
        assert!(!handle.is_null());
        let app = uws_create_app(0, std::mem::zeroed());
        assert!(!app.is_null() && !uws_constructor_failed(0, app));
        uws_app_close(0, app);
        uws_app_destroy(0, app);
        uws_rs_v1_release_loop(handle);
    }
}
""")
    env = os.environ.copy()
    env.pop("UWS_LIB_DIR", None)
    env.pop("UWS_INCLUDE_DIR", None)
    if discovery == "pkg":
        env["PKG_CONFIG_PATH"] = os.pathsep.join(
            [str(prefix / "lib/pkgconfig"), env.get("PKG_CONFIG_PATH", "")])
        native_consumer(project, mode, env)
    else:
        env.update(UWS_INCLUDE_DIR=str(prefix / "include"), UWS_LIB_DIR=str(prefix / "lib"))

    messages = subprocess.check_output(
        ["cargo", "build", "--message-format=json-render-diagnostics"], cwd=project, env=env)
    binary, = [event["executable"] for event in map(json.loads, messages.splitlines())
               if event.get("executable")]
    run(binary, project, mode)


def run(binary, project, mode):
    subprocess.run([binary], cwd=project, check=True)
    if mode == "plain":
        tool = ["otool", "-L"] if sys.platform == "darwin" else ["ldd"]
        dependencies = subprocess.check_output([*tool, binary], text=True)
        if "libssl." in dependencies or "libcrypto." in dependencies:
            raise RuntimeError(f"Unexpected OpenSSL dependency in {binary}: {dependencies}")


def native_consumer(project, mode, env):
    # Check the .pc file without Cargo supplying any transitive libraries.
    native = project / "native"
    source = project / "native.c"
    source.write_text(f"""
#include <libuwebsockets.h>
_Static_assert(UWS_ABI_REVISION == 2 && USOCKETS_ABI_REVISION == 2, "wrong ABI");
_Static_assert(UWS_ABI_TLS == {int(mode == 'tls')} && USOCKETS_ABI_TLS == UWS_ABI_TLS, "wrong TLS");
extern void uws_rs_abi_2_{mode}(void);
int main(void) {{
    uws_rs_abi_2_{mode}();
    return !uws_get_loop();
}}
""")
    flags = subprocess.check_output(
        ["pkg-config", "--cflags", "--libs", "uwebsockets"], text=True, env=env)
    subprocess.run(["cc", "-std=c11", source, "-o", native, *shlex.split(flags)], check=True)
    run(native, project, mode)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        for mode in ("plain", "tls"):
            install(root / mode, mode)
            for discovery in ("pkg", "dirs"):
                consumer(root, root / mode, mode, discovery)

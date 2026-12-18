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
    # The helper builds vendored, even in an environment with stale overrides.
    env = dict(os.environ, UWS_LIB_DIR=str(prefix / "missing-lib"),
               UWS_INCLUDE_DIR=str(prefix / "missing-include"))
    subprocess.run([sys.executable, SYS / "scripts/install-native.py",
                    "--mode", mode, "--prefix", prefix], check=True, env=env)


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
    for name in ("libusockets.h", "libuwebsockets.h"):
        header = prefix / "include" / name
        original = header.read_bytes()
        try:
            header.unlink()
            rejected(project, env, mode, name)
            header.write_bytes(original.replace(b"_ABI_REVISION 2", b"_ABI_REVISION 1"))
            rejected(project, env, mode, "ABI_REVISION")
            header.write_bytes(original.replace(
                f"_ABI_TLS {int(mode == 'tls')}".encode(),
                f"_ABI_TLS {int(mode != 'tls')}".encode()))
            rejected(project, env, mode, "ABI_TLS")
        finally:
            header.write_bytes(original)

    archive = prefix / "lib/libuwebsockets.a"
    original = archive.read_bytes()
    marker = f"uws_rs_abi_2_{mode}"
    other = "plain" if mode == "tls" else "tls"
    try:
        # Keep valid headers throughout. A legacy adapter exports v1 alone.
        fixture(project, archive, None)
        rejected(project, env, mode, marker)
        fixture(project, archive, f"uws_rs_abi_1_{mode}")
        rejected(project, env, mode, marker)
        fixture(project, archive, marker, adapter=False)
        rejected(project, env, mode, "uws_rs_v1_loop")
        archive.write_bytes((root / other / "lib/libuwebsockets.a").read_bytes())
        rejected(project, env, mode, marker)

        # A compatible shared object must not hide a stale static archive.
        fixture(project, archive, marker)
        shared = archive.with_suffix(".dylib" if sys.platform == "darwin" else ".so")
        subprocess.run(["cc", "-shared", "-fPIC", project / "fixture.c", "-o", shared],
                       check=True)
        try:
            fixture(project, archive, None)
            static = "UWEBSOCKETS_STATIC" if discovery == "pkg" else "PKG_CONFIG_ALL_STATIC"
            rejected(project, {**env, static: "1"}, mode, marker)
        finally:
            shared.unlink()

        # A cross-build must succeed even if running the probe would fail.
        fixture(project, archive, marker)
        subprocess.run(["cargo", "check"], cwd=project, env=env, check=True)
        if (project / "executed").exists():
            raise RuntimeError("The target probe was executed")
    finally:
        archive.write_bytes(original)


def fixture(project, archive, marker, adapter=True):
    # Link-only fixture. Give every symbol a visible side effect on execution.
    symbols = ["uws_get_loop"]
    if adapter:
        symbols.extend(["uws_rs_v1_loop", "uws_rs_v1_release_loop", "uws_rs_v1_defer",
                        "uws_rs_v1_abort_response", "uws_rs_v1_on_data"])
    if marker:
        symbols.append(marker)
    source = project / "fixture.c"
    source.write_text("#include <stdio.h>\n#include <stdlib.h>\n" + "".join(
        f'void {name}(void) {{ fopen("{project}/executed", "w"); abort(); }}\n'
        for name in symbols))
    obj = project / "fixture.o"
    subprocess.run(["cc", "-c", source, "-o", obj], check=True)
    archive.unlink()
    subprocess.run(["ar", "rcs", archive, obj], check=True)


def rejected(project, env, mode, reason):
    result = subprocess.run(["cargo", "check"], cwd=project, env=env,
                            stderr=subprocess.PIPE, text=True)
    expected = [reason, "ABI revision 2", f"--mode {mode}", "scripts/install-native.py"]
    if not result.returncode or any(message not in result.stderr for message in expected):
        raise RuntimeError(f"Expected rejection for {reason} in {project}: {result.stderr}")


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
    if sys.platform == "darwin" and "MACOSX_DEPLOYMENT_TARGET" not in os.environ:
        # Match the SDK default used by cc-rs for the installed archive.
        os.environ["MACOSX_DEPLOYMENT_TARGET"] = subprocess.check_output(
            ["xcrun", "--sdk", "macosx", "--show-sdk-version"], text=True).strip()
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        for mode in ("plain", "tls"):
            install(root / mode, mode)
        for mode in ("plain", "tls"):
            for discovery in ("pkg", "dirs"):
                consumer(root, root / mode, mode, discovery)

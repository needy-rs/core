import argparse
import os
import re
import shutil
import subprocess
import sys
import tempfile
from contextlib import contextmanager
from pathlib import Path

from .bootstrap import outputs_ready
from .packaging import release_windows as win
from .packaging.compact_assets import compact
from .packaging.release_windows import finish_bundle
from .packaging.textures import prepare

ROOT = Path(__file__).resolve().parents[2]
DIST = ROOT / "dist"
TARGET = ROOT / "target"
ABIS = {"arm64": "aarch64-linux-android", "armv7": "armv7-linux-androideabi"}
KEY = Path("/root/keys/android-debug.keystore")
OWNER = ROOT.stat()
UID = OWNER.st_uid
GID = OWNER.st_gid


def run(*args, **kwargs):
    result = subprocess.run(args, **kwargs)
    if result.returncode:
        raise SystemExit(result.returncode)


def build_user():
    for path in (TARGET, Path.home(), Path(os.environ["CARGO_HOME"])):
        path.mkdir(parents=True, exist_ok=True)
        os.chown(path, UID, GID)
    os.setgroups([])
    os.setgid(GID)
    os.setuid(UID)


@contextmanager
def checksums(folder):
    with tempfile.TemporaryDirectory(dir=folder) as temp:
        path = Path(temp, "SHA256SUMS")
        yield lambda artifact: win.report(artifact, path)
        path.replace(folder / path.name)


def linux(stage):
    run("cargo", "build", "--locked", "--release", "--bin", "desktop", "--bin", "launcher")
    release = TARGET / "release"
    folder = stage / "needy-linux-x86_64"
    shutil.copytree("assets", folder / "assets")
    compact(folder / "assets")
    binary = folder / "needy"
    shutil.copyfile(release / "desktop", binary)
    run("strip", binary)
    binary.chmod(0o755)
    epoch = int(os.environ.get("SOURCE_DATE_EPOCH", "0"))
    os.utime(binary, (epoch, epoch))
    shutil.copy2(binary, stage / "needy")
    one = stage / "needy-one"
    shutil.copyfile(release / "launcher", one)
    offset = one.stat().st_size
    with one.open("ab") as output, win.compressed_tar(output) as tar:
        for file in [binary, *sorted((folder / "assets").rglob("*"))]:
            if not file.is_file():
                continue
            name = "Needy.rs" if file == binary else file.relative_to(folder).as_posix()
            entry = tar.gettarinfo(str(file), arcname=name)
            entry.uid = entry.gid = 0
            entry.uname = entry.gname = ""
            entry.mtime = epoch
            entry.mode = 0o755 if file == binary else 0o644
            with file.open("rb") as source:
                tar.addfile(entry, source)
    finish_bundle(one, offset)
    one.chmod(0o755)
    os.utime(one, (epoch, epoch))


def windows(stage):
    triple = "x86_64-pc-windows-msvc"
    run(
        "cargo",
        "xwin",
        "build",
        "--locked",
        "--release",
        "--target",
        triple,
        "--bin",
        "desktop",
        "--bin",
        "launcher_win",
    )
    release = TARGET / triple / "release"
    folder = stage / "needy-win64"
    folder.mkdir()
    binary = folder / "needy.exe"
    win.copy_pe(release / "desktop.exe", binary)
    win.stage_assets(folder)
    readme = folder / "README.txt"
    readme.write_text("Run needy.exe with the assets directory beside it.\n")
    win.bundle(binary, release / "launcher_win.exe", stage, readme=readme, staged=folder)


def android_manifest(source, triple):
    result, count = re.subn(
        r"^build_targets = \[.*\]$", f'build_targets = ["{triple}"]', source, flags=re.MULTILINE
    )
    if count != 1:
        raise ValueError("Expected one Android build_targets entry")
    return result


def android_project(work):
    for name in ("src", "vendor", "android_res"):
        shutil.copytree(name, work / name)
    shutil.copyfile("build.rs", work / "build.rs")
    (work / "data").symlink_to(ROOT / "data")
    lock = Path("Cargo.lock").read_text()
    (work / "Cargo.lock").write_text(
        re.sub("^version = 4$", "version = 3", lock, count=1, flags=re.MULTILINE)
    )
    vendor = work / "dependencies"
    run("cargo", "vendor", "--locked", "--quiet", vendor, stdout=subprocess.DEVNULL)
    for script in ("ime", "lifecycle", "assets_fix"):
        run(sys.executable, f"tools/python/android/android_{script}.py", vendor)
    home = work / "cargo-home"
    home.mkdir()
    (home / "config.toml").write_text(
        '[source.crates-io]\nreplace-with = "vendored-sources"\n\n'
        f'[source.vendored-sources]\ndirectory = "{vendor}"\n'
    )
    run(sys.executable, "tools/python/bootstrap.py", "--poketter-icons")
    assets = work / "android_assets/assets"
    shutil.copytree(
        "assets", assets, ignore=shutil.ignore_patterns("videos", "Pien.png", "Pien_0.png")
    )
    run(
        sys.executable, "tools/python/android/android_videos.py", "assets/videos", assets / "videos"
    )
    prepare(assets)
    compact(assets)
    return home


def android(stage, abi):
    with tempfile.TemporaryDirectory(dir=TARGET) as tmp:
        work = Path(tmp)
        home = android_project(work)
        env = dict(
            os.environ,
            RUSTUP_TOOLCHAIN="1.87.0",
            CARGO_HOME=str(home),
            SOURCE_DATE_EPOCH="315532800",
            CARGO_NET_OFFLINE="true",
        )
        for name, triple in ABIS.items():
            if abi not in ("both", name):
                continue
            manifest = android_manifest(Path("Cargo.toml").read_text(), triple)
            (work / "Cargo.toml").write_text(manifest)
            run(
                "cargo",
                "quad-apk",
                "build",
                "--release",
                "--bin",
                "desktop",
                "--offline",
                "--nosign",
                cwd=work,
                env=env,
            )
            source = work / "target/android-artifacts/release/apk/desktop.apk"
            run("zipalign", "-c", "4", source)
            output = stage / f"needy-{name}-unsigned.apk"
            shutil.copyfile(source, output)


def sign(source, output):
    if not KEY.exists():
        with tempfile.TemporaryDirectory(dir=KEY.parent) as tmp:
            key = Path(tmp, KEY.name)
            run(
                "keytool",
                "-genkeypair",
                "-keystore",
                key,
                "-storepass",
                "android",
                "-alias",
                "androidebugkey",
                "-keypass",
                "android",
                "-dname",
                "CN=Android Debug,O=Android,C=US",
                "-keyalg",
                "RSA",
                "-keysize",
                "2048",
                "-validity",
                "10000",
            )
            key.chmod(0o600)
            os.chown(key, UID, GID)
            KEY.hardlink_to(key)
    run(
        "apksigner",
        "sign",
        "--ks",
        KEY,
        "--ks-pass",
        "pass:android",
        "--v4-signing-enabled",
        "false",
        "--out",
        output,
        source,
    )
    run("apksigner", "verify", output)
    os.chown(output, UID, GID)


def build(command, args, stage):
    if command == "bootstrap":
        run(sys.executable, "tools/python/bootstrap.py", *args)
        return
    if not outputs_ready():
        print("Preparing missing or incomplete game data with bootstrap...", flush=True)
        run(sys.executable, "tools/python/bootstrap.py")
        if not outputs_ready():
            raise SystemExit("Bootstrap finished with missing or empty output files.")
    if command == "test":
        run(sys.executable, "-m", "unittest", "discover", "-s", "tools/python")
        run(sys.executable, "tools/python/checks/check_parity.py")
        return
    if command in ("linux", "all"):
        linux(stage)
    if command in ("windows", "all"):
        windows(stage)
    if command in ("android", "all"):
        android(stage, args)


def publish(stage, destination):
    moves = []
    for artifact in sorted(stage.iterdir(), key=lambda p: p.name == "SHA256SUMS"):
        path = destination / artifact.name
        if path.is_symlink():
            raise ValueError(f"Refusing to publish through a symlink: {path}")
        if artifact.is_dir() and path.is_dir():
            moves.extend((item, path / item.name) for item in artifact.iterdir())
        else:
            moves.append((artifact, path))
    history = []
    try:
        for index, (source, target) in enumerate(moves):
            if target.exists() or target.is_symlink():
                previous = stage / f".previous-{index}"
                target.rename(previous)
                history.append((previous, target))
            source.replace(target)
            history.append((target, source))
    except OSError:
        for source, target in reversed(history):
            source.replace(target)
        raise


def main():
    os.chdir(ROOT)
    os.umask(0o022)
    command, *args = sys.argv[1:]
    if command in ("bootstrap", "test"):
        build_user()
        build(command, args, None)
        return
    parser = argparse.ArgumentParser()
    parser.set_defaults(abi="both", unsigned=False)
    if command in ("android", "all"):
        parser.add_argument("abi", choices=[*ABIS, "both"], nargs="?", default="both")
        parser.add_argument(
            "--unsigned", action="store_true", default=os.getenv("NEEDY_ANDROID_UNSIGNED") == "1"
        )
    options = parser.parse_args(args)
    if not DIST.exists():
        DIST.mkdir()
        os.chown(DIST, UID, GID)
    with tempfile.TemporaryDirectory(dir=DIST) as tmp:
        stage = Path(tmp)
        os.chown(stage, UID, GID)
        run(sys.executable, "-m", "tools.python.build", "worker", command, options.abi, stage)
        if not options.unsigned:
            for source in stage.glob("*-unsigned.apk"):
                sign(source, stage / source.name.replace("-unsigned", ""))
                source.unlink()
        build_user()
        with checksums(stage) as report:
            for artifact in sorted(stage.iterdir()):
                if artifact.is_file():
                    report(artifact)
        publish(stage, DIST)


if __name__ == "__main__":
    if sys.argv[1] == "worker":
        build_user()
        build(sys.argv[2], sys.argv[3], Path(sys.argv[4]))
    else:
        main()

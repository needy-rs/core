import argparse
import hashlib
import os
import shutil
import struct
import subprocess
import tarfile
import tempfile
import zipfile
from contextlib import contextmanager
from pathlib import Path

if __package__:
    from .compact_assets import compact
else:
    from compact_assets import compact


def report(path, manifest):
    print(path, flush=True)
    if manifest is None:
        return
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    line = f"{digest.hexdigest()}  {path.name}"
    print(f"SHA-256: {line}", flush=True)
    with manifest.open("a", encoding="ascii", newline="\n") as output:
        print(line, file=output)


def copy_pe(source, destination):
    shutil.copyfile(source, destination)
    with destination.open("r+b") as output:
        header = output.read(64)
        if len(header) != 64 or header[:2] != b"MZ":
            raise SystemExit(f"Invalid DOS header: {source}")
        offset = struct.unpack_from("<I", header, 60)[0]
        output.seek(offset)
        coff = output.read(24)
        if offset < 64 or len(coff) != 24 or coff[:4] != b"PE\0\0":
            raise SystemExit(f"Invalid PE header: {source}")
        output.seek(offset + 8)
        output.write(bytes(4))


def add_file(portable, path, name, tar=None):
    if len(name.encode("utf-8")) > 100:
        raise SystemExit(f"Asset path exceeds the launcher limit of 100 bytes: {name}")
    mode = 0o755 if name == "needy.exe" else 0o644
    entry = zipfile.ZipInfo(f"needy-win64/{name}", (1980, 1, 1, 0, 0, 0))
    entry.create_system = 3
    entry.external_attr = (0o100000 | mode) << 16
    entry.compress_type = zipfile.ZIP_DEFLATED
    entry.file_size = path.stat().st_size
    with path.open("rb") as source:
        if tar is not None:
            member = tarfile.TarInfo(name)
            member.mode = mode
            member.size = entry.file_size
            tar.addfile(member, source)
            source.seek(0)
        with portable.open(entry, "w") as target:
            shutil.copyfileobj(source, target)


@contextmanager
def compressed_tar(output):
    try:
        from compression import zstd
    except ImportError:
        if not shutil.which("zstd"):
            raise SystemExit("Install Python 3.14+ or put zstd on PATH to build a bundle.")
        with subprocess.Popen(
            ["zstd", "-q", "-3", "--single-thread", "--check", "-c"],
            stdin=subprocess.PIPE,
            stdout=output,
        ) as process:
            with (
                process.stdin as stream,
                tarfile.open(
                    fileobj=stream, mode="w|", format=tarfile.USTAR_FORMAT, encoding="utf-8"
                ) as tar,
            ):
                yield tar
            if process.wait():
                raise SystemExit("Bundle compression failed")
    else:
        options = {
            zstd.CompressionParameter.compression_level: 3,
            zstd.CompressionParameter.checksum_flag: 1,
        }
        with (
            zstd.ZstdFile(output, "wb", options=options) as stream,
            tarfile.open(
                fileobj=stream, mode="w|", format=tarfile.USTAR_FORMAT, encoding="utf-8"
            ) as tar,
        ):
            yield tar


def windows_assets(paths):
    files = {}
    for path in paths:
        name = path.as_posix()
        key = name.casefold()
        if key in files:
            previous = files[key].as_posix()
            if key in (
                "assets/scene/pien.png",
                "assets/scene/pien_0.png",
                "assets/tex/pien.png",
                "assets/tex/pien_0.png",
            ) and {previous, name} == {key, key.replace("/pien", "/Pien")}:
                files[key] = Path(key)
                continue
            raise SystemExit(f"Windows asset name collision: {previous} and {name}")
        files[key] = path
    return sorted(files.values(), key=Path.as_posix)


def stage_assets(root):
    for path in windows_assets(p for p in Path("assets").rglob("*") if p.is_file()):
        target = root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        try:
            target.hardlink_to(path)
        except FileExistsError:
            raise
        except OSError:
            shutil.copyfile(path, target)
    compact(root / "assets")


def bundle(binary, launcher, dist, manifest=None, readme=None, staged=None):
    with tempfile.TemporaryDirectory(dir=dist) as temp:
        if staged is None:
            staged = Path(temp)
            stage_assets(staged)
        assets = sorted((staged / "assets").rglob("*"), key=Path.as_posix)
        archive = Path(temp, "needy-win64.zip")
        one = Path(temp, "needy-win64-one.exe")
        copy_pe(launcher, one)
        with one.open("r+b") as output:
            offset = output.seek(0, os.SEEK_END)
            output.flush()
            with compressed_tar(output) as tar, zipfile.ZipFile(archive, "w") as portable:
                add_file(portable, binary, "needy.exe", tar)
                if readme is not None:
                    add_file(portable, readme, "README.txt")
                for path in assets:
                    if path.is_file():
                        add_file(portable, path, path.relative_to(staged).as_posix(), tar)
        finish_bundle(one, offset)
        for path in (archive, one):
            report(path.replace(dist / path.name), manifest)


def finish_bundle(path, offset):
    with path.open("r+b") as output:
        output.seek(offset)
        digest = hashlib.sha256()
        for chunk in iter(lambda: output.read(1024 * 1024), b""):
            digest.update(chunk)
        output.write(struct.pack("<Q8s16s", offset, digest.digest()[:8], b"NEEDY_PKG_V1"))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--bundle", action="store_true")
    parser.add_argument("--checksums", action="store_true")
    args = parser.parse_args()
    os.chdir(Path(__file__).resolve().parents[3])
    if not Path("assets/scene").is_dir() or not Path("data/scene_main.json").is_file():
        raise SystemExit("Run docker compose run --rm bootstrap first.")
    command = [
        "cargo",
        "build",
        "--locked",
        "--release",
        "--target-dir",
        "target",
        "--bin",
        "desktop",
    ]
    if args.bundle:
        command.extend(["--bin", "launcher_win"])
    dist = Path("dist")
    dist.mkdir(exist_ok=True)
    manifest = dist / "SHA256SUMS" if args.checksums else None
    if manifest is not None:
        manifest.write_bytes(b"")
    subprocess.run(command, check=True)
    binary = dist / "needy.exe"
    copy_pe(Path("target/release/desktop.exe"), binary)
    report(binary, manifest)
    if args.bundle:
        bundle(binary, Path("target/release/launcher_win.exe"), dist, manifest)


if __name__ == "__main__":
    main()

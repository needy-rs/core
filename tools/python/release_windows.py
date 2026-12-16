import argparse
import hashlib
import os
from pathlib import Path
import shutil
import struct
import subprocess
import tarfile
import tempfile
import zipfile


def report(path, manifest):
    print(path, flush=True)
    if manifest is None:
        return
    digest = hashlib.sha256()
    with path.open('rb') as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b''):
            digest.update(chunk)
    line = f'{digest.hexdigest()}  {path.name}'
    print(f'SHA-256: {line}', flush=True)
    with manifest.open('a', encoding='ascii', newline='\n') as output:
        print(line, file=output)


def bundle(binary, launcher, dist, manifest=None):
    with tempfile.TemporaryDirectory(dir=dist) as temp:
        archive = Path(temp, 'needy-win64.zip')
        one = Path(temp, 'needy-win64-one.exe')
        shutil.copyfile(launcher, one)
        with one.open('r+b') as output:
            offset = output.seek(0, os.SEEK_END)
            with tarfile.open(fileobj=output, mode='w', format=tarfile.USTAR_FORMAT, dereference=True) as tar, \
                    zipfile.ZipFile(archive, 'w', zipfile.ZIP_DEFLATED, compresslevel=1) as portable:
                tar.add(binary, arcname='needy.exe')
                portable.write(binary, 'needy-win64/needy.exe')
                for path in sorted(Path('assets').rglob('*')):
                    if not path.is_file():
                        continue
                    name = path.as_posix()
                    if len(name.encode('utf-8')) > 100:
                        raise SystemExit(f'Asset path exceeds the launcher limit of 100 bytes: {name}')
                    tar.add(path, arcname=name)
                    portable.write(path, f'needy-win64/{name}')
            output.seek(offset)
            digest = hashlib.sha256()
            for chunk in iter(lambda: output.read(1024 * 1024), b''):
                digest.update(chunk)
            output.seek(0, os.SEEK_END)
            output.write(struct.pack('<Q8s16s', offset, digest.digest()[:8], b'NEEDY_PKG_V1'))
        for path in (archive, one):
            report(path.replace(dist / path.name), manifest)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--bundle', action='store_true')
    parser.add_argument('--checksums', action='store_true')
    args = parser.parse_args()
    os.chdir(Path(__file__).resolve().parents[2])
    if not Path('assets/scene').is_dir() or not Path('data/scene_main.json').is_file():
        raise SystemExit('Run tools\\bootstrap.bat first.')
    command = ['cargo', 'build', '--locked', '--release', '--target-dir', 'target', '--bin', 'desktop']
    if args.bundle:
        command.extend(['--bin', 'launcher_win'])
    dist = Path('dist')
    dist.mkdir(exist_ok=True)
    manifest = dist / 'SHA256SUMS' if args.checksums else None
    if manifest is not None:
        manifest.write_bytes(b'')
    subprocess.run(command, check=True)
    binary = Path('target/release/desktop.exe')
    report(Path(shutil.copy2(binary, dist / 'needy.exe')), manifest)
    if args.bundle:
        bundle(binary, Path('target/release/launcher_win.exe'), dist, manifest)


if __name__ == '__main__':
    main()

from pathlib import Path
import struct
import sys
import zlib


def optimize(path):
    data = path.read_bytes()
    if not data.startswith(b'\x89PNG\r\n\x1a\n'):
        return 0
    offset = 8
    while offset + 12 <= len(data):
        length, kind = struct.unpack_from('>I4s', data, offset)
        end = offset + length + 12
        if kind != b'IDAT':
            offset = end
            continue
        if data[end + 4:end + 8] == b'IDAT' or length < 4096:
            return 0
        raw = zlib.decompress(data[offset + 8:end - 4])
        packed = zlib.compress(raw, 6)
        if len(packed) >= length:
            return 0
        chunk = b'IDAT' + packed
        replacement = struct.pack('>I', len(packed)) + chunk + struct.pack('>I', zlib.crc32(chunk))
        temp = path.with_suffix('.png.tmp')
        temp.write_bytes(data[:offset] + replacement + data[end:])
        temp.replace(path)
        return length - len(packed)
    return 0


def prepare(root):
    scene = root / 'scene'
    saved = 0
    for path in (root / 'tex').glob('*.png'):
        dest = scene / path.name
        if not dest.exists():
            path.rename(dest)
        elif dest.samefile(path) or dest.read_bytes() == path.read_bytes():
            saved += path.stat().st_size
            path.unlink()
        else:
            raise SystemExit(f'Conflicting Android texture: {path.name}')
    print(f'Removed {saved / 1e6:.1f} MB of duplicate textures')
    saved = sum(optimize(path) for path in scene.glob('*.png'))
    print(f'Saved {saved / 1e6:.1f} MB with lossless PNG compression')


if __name__ == '__main__':
    prepare(Path(sys.argv[1]))

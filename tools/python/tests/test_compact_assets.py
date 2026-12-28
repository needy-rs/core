import json
from pathlib import Path
import tempfile
import unittest


class CompactAssetsTest(unittest.TestCase):
    def test_source_assets_are_never_compacted(self):
        from tools.python.packaging.compact_assets import compact

        with self.assertRaisesRegex(SystemExit, "staging directory"):
            compact(Path(__file__).resolve().parents[3] / "assets")

    def test_lossless_compression_keeps_source_hard_link_intact(self):
        import struct
        import zlib
        from tools.python.packaging.compact_assets import compact

        def chunk(kind, data):
            return (
                struct.pack(">I", len(data))
                + kind
                + data
                + struct.pack(">I", zlib.crc32(kind + data))
            )

        raw = bytes(65 * 64)
        header = b"\x89PNG\r\n\x1a\n" + chunk(
            b"IHDR", struct.pack(">IIBBBBB", 64, 64, 8, 0, 0, 0, 0)
        )
        png = header + chunk(b"IDAT", zlib.compress(raw, 0)) + chunk(b"IEND", b"")
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp, "assets")
            source = Path(temp, "source.png")
            source.write_bytes(png)
            dest = root / "scene/texture.png"
            dest.parent.mkdir(parents=True)
            dest.hardlink_to(source)
            compact(root)
            self.assertLess(dest.stat().st_size, len(png))
            self.assertEqual(zlib.decompress(dest.read_bytes()[len(header) + 8 :]), raw)
            self.assertEqual(source.read_bytes(), png)

    def test_packed_files_round_trip_and_repeat(self):
        from tools.python.packaging.compact_assets import compact

        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp, "assets")
            files = {
                "scene/あ.png": b"abc",
                "tex/あ.png": b"abc",
                "scene/c.png": b"abd",
                "audio/x.ogg": b"xyz",
                "audio/y.ogg": b"xyz",
                "videos/a.m4v": b"xyz",
            }
            for name, data in files.items():
                path = root / name
                path.parent.mkdir(exist_ok=True, parents=True)
                path.write_bytes(data)
            compact(root)
            manifest = root / "aliases.json"
            first = manifest.read_bytes()
            aliases = json.loads(first)
            self.assertEqual(
                aliases,
                {
                    "assets/tex/あ.png": "assets/scene/あ.png",
                    "assets/audio/y.ogg": "assets/audio/x.ogg",
                },
            )
            for name, data in files.items():
                logical = "assets/" + name
                self.assertEqual((root.parent / aliases.get(logical, logical)).read_bytes(), data)
                self.assertEqual((root / name).exists(), logical not in aliases)
            compact(root)
            self.assertEqual(first, manifest.read_bytes())

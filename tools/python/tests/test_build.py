import hashlib
import struct
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from tools.python.build import android_manifest, checksums, finish_bundle, publish


class ReleaseTest(unittest.TestCase):
    def test_failed_publication_restores_previous_binary_and_manifest(self):
        with tempfile.TemporaryDirectory() as tmp:
            dist = Path(tmp)
            stage = dist / "stage"
            stage.mkdir()
            for name in ("needy", "SHA256SUMS"):
                (stage / name).write_bytes(b"new")
                (dist / name).write_bytes(b"old")
            replace = Path.replace

            def fail_manifest(path, target):
                if path == stage / "SHA256SUMS":
                    raise PermissionError(path)
                return replace(path, target)

            with patch.object(Path, "replace", fail_manifest), self.assertRaises(PermissionError):
                publish(stage, dist)
            self.assertEqual((dist / "needy").read_bytes(), b"old")
            self.assertEqual((dist / "SHA256SUMS").read_bytes(), b"old")

    def test_publishing_twice_preserves_saves_and_replaces_assets(self):
        with tempfile.TemporaryDirectory() as tmp:
            dist = Path(tmp, "dist")
            game = dist / "needy-win64"
            (game / "saves").mkdir(parents=True)
            save = game / "saves/day1"
            save.write_bytes(b"keep")
            for name in ("first", "second"):
                with tempfile.TemporaryDirectory(dir=dist) as temp:
                    stage = Path(temp)
                    folder = stage / game.name
                    (folder / "assets").mkdir(parents=True)
                    (folder / "assets" / name).touch()
                    (folder / "needy.exe").touch()
                    publish(stage, dist)
            self.assertEqual(save.read_bytes(), b"keep")
            self.assertEqual(list((game / "assets").iterdir()), [game / "assets/second"])

    def test_android_changes_only_the_copy_for_the_selected_abi(self):
        source = '[package]\nversion = "4"\nbuild_targets = ["aarch64-linux-android"]\n'
        arm = android_manifest(source, "armv7-linux-androideabi")
        self.assertEqual(arm, source.replace("aarch64-linux-android", "armv7-linux-androideabi"))
        with self.assertRaises(ValueError):
            android_manifest("[package]", "aarch64-linux-android")

    def test_launcher_trailer_covers_only_the_payload(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = Path(tmp, "bundle")
            binary.write_bytes(b"stubpayload")
            finish_bundle(binary, 4)
            offset, digest, magic = struct.unpack("<Q8s16s", binary.read_bytes()[-32:])
            self.assertEqual(offset, 4)
            self.assertEqual(digest, hashlib.sha256(b"payload").digest()[:8])
            self.assertEqual(magic, b"NEEDY_PKG_V1" + bytes(4))

    def test_failed_release_keeps_previous_manifest(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            path = folder / "needy"
            path.write_bytes(b"release")
            with checksums(folder) as manifest:
                manifest(path)
            with self.assertRaises(FileNotFoundError), checksums(folder) as manifest:
                manifest(folder / "missing")
            expected = hashlib.sha256(b"release").hexdigest() + "  needy\n"
            self.assertEqual((folder / "SHA256SUMS").read_text(), expected)

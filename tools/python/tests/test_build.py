import hashlib
import struct
import tempfile
import unittest
from contextlib import chdir
from pathlib import Path
from unittest.mock import patch

from tools.python import bootstrap, build
from tools.python.build import android_manifest, checksums, finish_bundle, publish


class BootstrapTest(unittest.TestCase):
    def test_build_prepares_once_and_repairs_incomplete_outputs(self):
        def generate(*args):
            Path("data").mkdir(exist_ok=True)
            Path("assets/scene").mkdir(parents=True, exist_ok=True)
            Path("data/scene_main.json").write_text("{}")
            Path("data/apps.json").write_text("{}")
            Path("assets/scene/test.png").write_bytes(b"image")
            bootstrap.record_outputs()

        with (
            tempfile.TemporaryDirectory() as tmp,
            chdir(tmp),
            patch.object(build, "run", side_effect=generate) as run,
            patch.object(build, "linux"),
            patch.object(build, "windows"),
            patch.object(build, "android"),
        ):
            build.build("all", "both", None)
            run.assert_called_once_with(build.sys.executable, "tools/python/bootstrap.py")
            build.build("linux", "both", None)
            self.assertEqual(run.call_count, 1)
            Path("data/apps.json").unlink()
            build.build("windows", "both", None)
            Path("assets/scene/test.png").write_bytes(b"")
            build.build("android", "both", None)
            self.assertEqual(run.call_count, 3)

    def test_interrupted_bootstrap_is_retried_before_tests(self):
        with tempfile.TemporaryDirectory() as tmp, chdir(tmp), patch.object(build, "run") as run:
            Path("data").mkdir()
            Path("data/scene_main.json").write_text("{}")
            Path("assets/scene").mkdir(parents=True)
            run.side_effect = SystemExit("Missing decomp/ngov3")
            with self.assertRaisesRegex(SystemExit, "Missing decomp"):
                build.build("test", [], None)
            run.assert_called_once_with(build.sys.executable, "tools/python/bootstrap.py")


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

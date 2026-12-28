from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from PIL import Image


class PictureExportTest(unittest.TestCase):
    def test_bootstrap_verbose_help(self):
        script = Path(__file__).resolve().parents[1] / "bootstrap.py"
        run = subprocess.run(
            [sys.executable, script, "--help"], capture_output=True, text=True, check=True
        )
        self.assertIn("--verbose", run.stdout)

    def test_incomplete_export_stops_before_writing_tables(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            script = root / "tools/python/bootstrap.py"
            script.parent.mkdir(parents=True)
            script.write_bytes((Path(__file__).resolve().parents[1] / "bootstrap.py").read_bytes())
            (root / "assets_export/ExportedProject/Assets").mkdir(parents=True)
            result = subprocess.run([sys.executable, script], capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("WindowUITestScene.unity", result.stderr)
            self.assertIn("AssetRipper", result.stderr)
            self.assertNotIn("Traceback", result.stderr)
            self.assertFalse((root / "data").exists())

    def test_clean_export_restores_gallery_and_prefers_png(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            assets = root / "assets_export/ExportedProject/Assets"
            master = assets / "Resources/localmaster/ResourceLocalMaster.asset"
            master.parent.mkdir(parents=True)
            master.write_text(
                "  - Id: A\n    FileName: '@art'\n    Path: Assets/@art.jpeg\n"
                "  - Id: B\n    FileName: photo\n    Path: Assets/photo.png\n"
                "  - Id: C\n    FileName: photo\n    Path: Assets/photo.jpg\n"
            )
            Image.new("RGB", (4, 3), "red").save(assets / "@art.jpeg")
            Image.new("RGB", (5, 6), "green").save(assets / "photo.png")
            Image.new("RGB", (2, 1), "blue").save(assets / "photo.jpg")
            script = Path(__file__).resolve().parents[1] / "extractors/extract_pictures.py"
            pics = root / "assets/scene/pics"
            for pending in (2, 0):
                run = subprocess.run(
                    [sys.executable, script], cwd=root, check=True, capture_output=True, text=True
                )
                if pending:
                    self.assertIn("0/2", run.stderr)
                    self.assertIn("1/2", run.stderr)
                    self.assertIn("ETA", run.stderr)
                    self.assertIn("2/2 100%", run.stderr)
                else:
                    self.assertIn("MyPicture: 2 already present", run.stderr)
                self.assertEqual(
                    (pics / "photo.png").read_bytes(), (assets / "photo.png").read_bytes()
                )
                with (
                    Image.open(pics / "'@art'.png") as png,
                    Image.open(assets / "@art.jpeg") as jpg,
                ):
                    self.assertEqual(png.format, "PNG")
                    self.assertEqual(png.tobytes(), jpg.tobytes())
            custom = (pics / "'@art'.png").read_bytes()
            (pics / "photo.png").write_bytes(custom)
            subprocess.run([sys.executable, script], cwd=root, check=True)
            self.assertEqual((pics / "photo.png").read_bytes(), custom)
            (pics / "'@art'.png").unlink()
            (assets / "@art.jpeg").unlink()
            run = subprocess.run([sys.executable, script], cwd=root, capture_output=True, text=True)
            self.assertNotEqual(run.returncode, 0)
            self.assertIn("Missing MyPicture image '@art'", run.stderr)

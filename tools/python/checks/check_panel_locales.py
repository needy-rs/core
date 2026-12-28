import os
from pathlib import Path
import subprocess
import tempfile

from PIL import Image


LOCALES = {"ru_RU": 10, "ja_JP": 0, "ko_KR": 3}
INK_GREEN_LIMIT = 200
MAX_CHANNEL_DELTA = 20
LABEL_BOUNDS = [
    (27, 7, 64, 15),
    (26, 8, 58, 16),
    (26, 7, 46, 16),
    (26, 6, 52, 15),
    (26, 7, 46, 16),
    (26, 8, 66, 16),
    (26, 8, 63, 16),
    (27, 8, 63, 14),
    (26, 8, 59, 14),
    (26, 7, 59, 16),
    (26, 9, 63, 16),
]


def capture(root, locale):
    with tempfile.TemporaryDirectory(prefix="panel-") as directory:
        work = Path(directory).resolve()
        (work / "assets").symlink_to(root / "assets", target_is_directory=True)
        shot = work / "panel.png"
        env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
        env.update(
            LC_ALL=locale + ".UTF-8",
            NEEDY_NOBOOT="1",
            NEEDY_DAY="10",
            NEEDY_PART="0",
            NEEDY_SCRIPT_POINTER_ONLY="1",
            NEEDY_CURSOR_AT="1x1",
            NEEDY_APP="ControlPanel",
            NEEDY_SHOT=str(shot),
            NEEDY_SHOT_FRAME="24",
        )
        subprocess.run([root / "target/release/desktop"], cwd=work, env=env, check=True, timeout=60)
        with Image.open(shot) as image:
            if image.size != (960, 540):
                raise SystemExit(f"{locale}: expected 960x540, got {image.size}")
            return image.convert("RGB")


def check():
    root = Path(__file__).resolve().parents[3]
    if not (root / "assets").is_dir() or not (root / "target/release/desktop").is_file():
        raise SystemExit("Local assets and target/release/desktop are required")
    labels = {}
    icons = set()
    for locale, selected in LOCALES.items():
        image = capture(root, locale)
        for index, expected in enumerate(LABEL_BOUNDS):
            x = 326 + 70 * (index % 4)
            y = 276 + 25 * (index // 4)
            cell = image.crop((x, y, x + 70, y + 26))
            if index == selected:
                icon = cell.crop((0, 0, 25, 26))
                icons.add(icon.tobytes())
                if icon.getpixel((12, 13)) != (123, 95, 128):
                    raise SystemExit(f"{locale}: missing selection at ({x}, {y})")
                print(f"{locale}: selection 25x26 at ({x}, {y})")
            elif any(
                cell.getpixel((a, b)) != (205, 236, 253) for a in range(6, 19) for b in range(7, 20)
            ):
                raise SystemExit(f"{locale}: unexpected toggle background in cell {index}")
            label = cell.crop((25, 0, 70, 26)).tobytes()
            ink = {
                (a, b)
                for a in range(25, 70)
                for b in range(26)
                if cell.getpixel((a, b))[1] < INK_GREEN_LIMIT
            }
            if not ink:
                raise SystemExit(f"{locale}: missing label in cell {index}")
            xs, ys = zip(*ink)
            bounds = min(xs), min(ys), max(xs), max(ys)
            if bounds != expected:
                raise SystemExit(
                    f"{locale}: cell {index} label bounds {bounds}, expected {expected}"
                )
            reference, mask = labels.setdefault(index, (label, ink))
            if mask != ink:
                raise SystemExit(f"{locale}: cell {index} glyph mask differs from ru_RU")
            delta = max(abs(a - b) for a, b in zip(reference, label))
            if delta > MAX_CHANNEL_DELTA:
                raise SystemExit(f"{locale}: cell {index} label channel changed by {delta}")
    if len(icons) != 1:
        raise SystemExit("Selection sprite crops differ across locales")
    print("Frame 24: all 11 label masks and selection sprite match across locales")


if __name__ == "__main__":
    check()

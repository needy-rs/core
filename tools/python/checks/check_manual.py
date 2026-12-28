import os
from pathlib import Path
import subprocess
import tempfile

from PIL import Image


def capture(binary, work, name, actions, locale="ru_RU.UTF-8"):
    steps = [""] * 5 + ["open:ManualHaishin"] + [""] * 4
    steps += [
        "click:mh:t=" + "界А" * 9,
        "click:mh:enter",
        "click:mh:t=" + "界А" * 9 + "界",
        "click:mh:enter",
        "click:mh:t=last",
    ]
    steps += actions
    shot = work / f"{name}.png"
    env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
    env.update(
        LC_ALL=locale,
        NEEDY_NOBOOT="1",
        NEEDY_DAY="10",
        NEEDY_PART="0",
        NEEDY_CURSOR_AT="1x1",
        NEEDY_RESIZE="TaskManager,l,-80,0",
        NEEDY_SCRIPT=",".join(steps),
        NEEDY_SHOT=str(shot),
        NEEDY_SHOT_FRAME=str(len(steps) * 6 + 24),
    )
    subprocess.run([binary], cwd=work, env=env, check=True, timeout=90)
    with Image.open(shot) as image:
        if image.size != (960, 540):
            raise SystemExit(f"{name}: expected 960x540 for pixel measurements, got {image.size}")
        return image.convert("RGB")


def selection(image, name, top, bottom, x=592):
    rows = []
    for y in range(90, 313):
        r, g, b = image.getpixel((x, y))
        if r >= 245 and 210 <= g <= 230 and 155 <= b <= 180:
            rows.append(y)
    if rows != list(range(top, bottom)):
        raise SystemExit(f"{name}: expected selection [{top}, {bottom}) at x={x}, got {rows}")
    print(f"{name}: selection y={top}..{bottom - 1}, height={len(rows)} px")


def check():
    root = Path(__file__).resolve().parents[3]
    binary = root / "target/release/desktop"
    assets = root / "assets"
    if not binary.is_file() or not assets.is_dir():
        raise SystemExit("Local assets and target/release/desktop are required")
    with tempfile.TemporaryDirectory(prefix="manual-") as directory:
        work = Path(directory).resolve()
        (work / "assets").symlink_to(assets, target_is_directory=True)
        covered = ["open:TaskManager"] + [""] * 5 + ["at:1240x828"]
        blocked = capture(binary, work, "covered", covered)
        selection(blocked, "covered", 136, 153)
        r, g, b = blocked.getpixel((600, 126))
        if not (r < 100 and g < 60 and b > 190):
            raise SystemExit("Resized TaskManager did not cover the click column")
        actions = covered + ["at:1160x828"]
        exposed = capture(binary, work, "exposed", actions)
        selection(exposed, "exposed", 108, 136, 533)
        for y in (99, 117, 127):
            if not any(max(exposed.getpixel((x, y))) < 160 for x in range(535, 547)):
                raise SystemExit(f"Missing rendered glyphs at y={y}")
        japanese = work / "ja"
        japanese.mkdir()
        (japanese / "assets").symlink_to(assets, target_is_directory=True)
        jp = capture(binary, japanese, "ja", actions, "ja_JP.UTF-8")
        selection(jp, "ja", 108, 136, 533)
        rows = (535, 91, 715, 136)
        if exposed.crop(rows).tobytes() != jp.crop(rows).tobytes():
            raise SystemExit("Russian and Japanese editor glyphs differ")
        overflow = ["click:mh:enter", "click:mh:t=abc"] * 13
        bottom = capture(binary, work, "bottom", overflow)
        selection(bottom, "bottom", 294, 312)
        top = capture(binary, work, "top", overflow + ["click:mh:up"] * 15)
        selection(top, "top", 91, 108, 534)


if __name__ == "__main__":
    check()

import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from PIL import Image


def capture(binary, work, name, frames, **options):
    env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
    shot = work / f"{name}.png"
    env.update(NEEDY_SHOT=str(shot), NEEDY_SHOT_FRAME=str(frames), **options)
    with (work / f"{name}.log").open("w") as log:
        subprocess.run([binary], cwd=work, env=env, stderr=log, check=True, timeout=600)
    with Image.open(shot) as image:
        return image.convert("RGB")


def check_cast(log):
    start = 'Call("PopWindows")'
    launch = "CUE finish HaishinStart_Ideon "
    if log.count(start) != 1 or log.count(launch) != 1 or log.index(start) > log.index(launch):
        raise SystemExit("Expected one Ideon window reveal followed by one broadcast")
    intro, cast = log.split(launch)
    if "Ideon_taiki" not in intro or "day=12 part=0" not in intro:
        raise SystemExit("Missing day 12 morning waiting screen")
    live = re.findall(r"^LIVE Ending_Ideon_haishin speed=\d+ at=(\d+) typing=(\d+)", cast, re.M)
    captions = sum(int(duration) > 0 for _, duration in live)
    if len(live) != 139 or captions != 21:
        raise SystemExit(
            f"Expected 139 broadcast cues and 21 captions, got {len(live)} and {captions}"
        )
    before, outro = cast.rsplit("LIVE Ending_Ideon_haishin ", 1)
    if 'wins=["Broadcast"]' not in before:
        raise SystemExit("Missing active broadcast window")
    expected = [
        "CloseAll",
        'Shader("None")',
        "Wait(4000)",
        'Window("Ideon_webcam")',
        "Wait(4000)",
        "Wait(4000)",
        'Achievement("Ending_Ideon")',
        "Osimai",
    ]
    cues = re.findall(r"^CUE frame \d+: (.+)$", outro, re.M)
    if cues[: len(expected)] != expected or cues[len(expected) :] not in ([], ["End"]):
        raise SystemExit(f"Unexpected Ideon outro: {cues}")
    if "EndingDialog" in log.split(": Osimai", 1)[0] or 'wins=["Ideon_webcam"]' not in outro:
        raise SystemExit("Premature ending dialog or missing post-stream webcam")
    print(
        f"Ideon: {len(live)} live cues at {live[0][0]}–{live[-1][0]} ms, "
        f"{captions} captions, outro passed"
    )


def check_settings(work):
    settings = json.loads((work / "settings.json").read_text(encoding="utf-8"))
    if settings["mita_end"] != ["Ending_Ideon"]:
        raise SystemExit(f"Unexpected endings: {settings['mita_end']}")
    for name in ["wikipedia", "seinarukana", "news", "futaba2", "futaba", "insta"]:
        if settings["image_history"].count(name) != 1:
            raise SystemExit(f"Expected one saved image: {name}")


def check_gallery(image):
    for index in range(24):
        x = round((500 + 40 * index) * image.width / 1920)
        y = round(1012 * image.height / 1080)
        r, g, b = image.getpixel((x, y))
        if not (min(r, g, b) >= 245 if index == 23 else r < 40 and g < 15 and b >= 245):
            raise SystemExit(f"Unexpected gallery slot {index + 1}: {r}, {g}, {b}")


def check():
    root = Path(__file__).resolve().parents[3]
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    binary = root / target / "release" / ("desktop.exe" if os.name == "nt" else "desktop")
    assets = root / "assets"
    if not assets.is_dir() or not binary.is_file():
        raise SystemExit("Local assets and a release desktop binary are required")
    work = Path(tempfile.mkdtemp(prefix="ideon-")).resolve()
    print(f"Prepared Ideon replay: {work}", flush=True)
    (work / "assets").symlink_to(assets, target_is_directory=True)
    binary = Path(shutil.copy(binary, work))
    (work / "settings.json").write_text('{"language":"En"}', encoding="utf-8")
    steps = ["adv"] * 10 + [""] * 16 + ["click:ideon:start"]
    steps += [""] * 273 + (["click:ending:submit"] + [""] * 9) * 200
    ending = capture(
        binary,
        work,
        "ending",
        13200,
        NEEDY_NOBOOT="1",
        NEEDY_DAY="12",
        NEEDY_PART="0",
        NEEDY_TRACE="1",
        NEEDY_CUE_LOG="1",
        NEEDY_EVENT="Ending_Ideon",
        NEEDY_SCRIPT=",".join(steps),
    )
    check_cast((work / "ending.log").read_text(encoding="utf-8"))
    check_settings(work)
    colors = ending.getcolors(ending.width * ending.height)
    blue = sum(n for n, (r, g, b) in colors if r < 40 and g < 15 and b >= 245)
    white = sum(n for n, (r, g, b) in colors if min(r, g, b) >= 245)
    if blue < ending.width * ending.height * 0.8 or white < 100:
        raise SystemExit("Missing blue ending screen or white text")
    gallery = capture(binary, work, "gallery", 60, NEEDY_BOOT_STAGE="2", NEEDY_BOOT_SCRIPT="OK")
    check_gallery(gallery)
    check_settings(work)
    binary.unlink()
    print("Restart passed: only slot 24 unlocked, six Ideon images retained")


if __name__ == "__main__":
    check()

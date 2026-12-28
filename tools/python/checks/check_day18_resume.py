import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from check_overnight import expect_once, expect_sequence


def replay(work, day, steps, frames):
    shot = work / f"{day}.png"
    env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
    env.update(
        NEEDY_NOBOOT="1",
        NEEDY_DAY=str(day),
        NEEDY_PART="0",
        NEEDY_TRACE="1",
        NEEDY_CUE_LOG="1",
        NEEDY_AUDIO_LOG="1",
        NEEDY_SHOT=str(shot),
        NEEDY_SHOT_FRAME=str(frames),
        NEEDY_SCRIPT_POINTER_ONLY="1",
        NEEDY_CURSOR_AT="1x1",
        NEEDY_SCRIPT=steps,
    )
    run = subprocess.run(
        [work / "desktop"], cwd=work, env=env, timeout=90, stderr=subprocess.PIPE, text=True
    )
    if run.returncode or not shot.is_file():
        raise SystemExit(f"Capture failed: {run.returncode}\n{run.stderr}")
    return run.stderr


def check():
    root = Path(__file__).resolve().parents[3]
    target = root / os.environ.get("CARGO_TARGET_DIR", "target")
    with tempfile.TemporaryDirectory(prefix="day18-") as tmp:
        work = Path(tmp)
        shutil.copy2(target / "release/desktop", work / "desktop")
        (work / "assets").symlink_to(root / "assets", target_is_directory=True)
        replay(work, 18, "f5", 48)
        path = work / "save.json"
        seed = json.loads(path.read_text())
        seed["moved"] = True
        for key in ("rng", "notifications", "executing_action", "pending_day_notifier"):
            seed.pop(key, None)
        legacy = json.dumps(seed).encode()
        path.write_bytes(legacy)
        steps = (
            "," * 10
            + "f9,,,,,,,,sc:Asobu,,,,at:720x480,"
            + "at:960x380,adv,click:chipget:next," * 55
            + "note0,adv,adv,adv," * 6
        )
        log = replay(work, 10, steps, 1440)
        if path.read_bytes() != legacy:
            raise SystemExit("Synthetic quicksave changed")
        post = re.search(r'ACTION post EntameGame .*tweet="(Tweet\d+)" ending=None', log)
        if not post:
            raise SystemExit(f"Missing game action\n{log}")
        markers = (
            "ACTION post EntameGame ",
            "ACTION done ",
            f"POKE Result spawn {post[1]} ",
            "AUDIO se SE_renewal ",
            "CUE finish ChipGet_Gamejikkyou_1 ",
            "CUE finish ChipGet_Show ",
            "ACTION time ",
            "CUE finish TimePassing1 ",
        )
        expect_once(log, markers)
        expect_sequence(
            log,
            (
                r"day=10 part=0 ",
                r'day=18 part=0 .*"Asobu".*notif=0',
                *markers[:-1],
                r"day=18 part=0 .*tl=1 fx=0 notif=1",
                markers[-1],
                r"day=18 part=1 .*notif=0",
            ),
        )
        print("\n".join(line for line in log.splitlines() if line.startswith(markers)))
        print(
            f"Synthetic F9: day 10 → 18, EntameGame, {post[1]}, "
            "renewal, idea and time notice once; part 1"
        )


if __name__ == "__main__":
    check()

import os
from pathlib import Path
import re
import subprocess
import tempfile


def check():
    root = Path(__file__).resolve().parents[2]
    subprocess.run(["cargo", "build", "--locked", "--release", "--bin", "desktop"], cwd=root, check=True)
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    binary = root / target / "release" / ("desktop.exe" if os.name == "nt" else "desktop")
    assets = (root / "assets").resolve(strict=True)
    if not assets.is_dir():
        raise SystemExit("Missing local assets directory")
    steps = (
        ",,,note0,adv,adv,adv,adv,adv,sc:Sleep,,,,at:1052x514,,,,at:856x438,"
        + "at:960x380,adv," * 48
        + "note0,adv,adv,adv," * 5
        + "," * 36
        + "note0,adv,adv,adv," * 8
        + "sc:Asobu,,,,at:720x480"
    )
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        (work / "assets").symlink_to(assets, target_is_directory=True)
        shot = work / "overnight.png"
        env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
        env.update(NEEDY_NOBOOT="1", NEEDY_DAY="17", NEEDY_PART="2", NEEDY_TRACE="1",
                   NEEDY_CUE_LOG="1", NEEDY_SHOT=str(shot), NEEDY_SHOT_FRAME="1290",
                   NEEDY_SCRIPT=steps)
        run = subprocess.run([binary], cwd=work, env=env, timeout=90, stderr=subprocess.PIPE, text=True)
        log = run.stderr
        if run.returncode or not shot.is_file() or not shot.read_bytes().startswith(b"\x89PNG\r\n\x1a\n"):
            raise SystemExit(f"Capture failed, exit {run.returncode}\n{log}")
        if not (work / "saves/Data1_Day18.json").is_file():
            raise SystemExit(f"Missing day 18 autosave\n{log}")
        for marker in ("ACTION post SleepToTomorrow1 ", "CUE finish DayPassing ", "ACTION post EntameGame "):
            if log.count(marker) != 1:
                raise SystemExit(f"Expected once: {marker}\n{log}")
        offset = 0
        for pattern in (
            r'day=17 part=2 .*"Sleep"',
            r'TIMEPASS dialog for SleepToTomorrow → SleepToTomorrow1',
            r'ACTION post SleepToTomorrow1 ',
            r'CUE finish ChipGet_Show ',
            r'CUE finish TimePassing1 ',
            r'CUE finish DayPassing ',
            r'day=18 part=0 .*daypass=Some\(\(18, 0, [\d.]+, 1\.0\)\)',
            r'day=18 part=0 .*daypass=None .*cur=None .*"Asobu"',
            r'ACTION post EntameGame ',
        ):
            match = re.search(pattern, log[offset:])
            if not match:
                raise SystemExit(f"Expected in sequence at 60 fps: {pattern}\n{log}")
            offset += match.end()
        print("Prepared day 17 night: sleep, day 18 calendar, autosave and EntameGame accepted")


if __name__ == "__main__":
    check()

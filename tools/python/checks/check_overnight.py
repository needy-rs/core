import os
from pathlib import Path
import re
import subprocess
import tempfile


def expect_once(log, markers):
    for marker in markers:
        if log.count(marker) != 1:
            raise SystemExit(f"Expected once: {marker}\n{log}")


def expect_sequence(log, patterns):
    offset = 0
    for pattern in patterns:
        match = re.search(pattern, log[offset:])
        if not match:
            raise SystemExit(f"Expected in sequence at 60 fps: {pattern}\n{log}")
        offset += match.end()
    return log[offset:]


def check():
    root = Path(__file__).resolve().parents[3]
    subprocess.run(
        ["cargo", "build", "--locked", "--release", "--bin", "desktop"], cwd=root, check=True
    )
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
        + "sc:Asobu,,,,at:720x480,"
        + "at:960x380,adv,click:chipget:next," * 55
        + "note0,adv,adv,adv," * 6
    )
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        (work / "assets").symlink_to(assets, target_is_directory=True)
        shot = work / "overnight.png"
        env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
        env.update(
            NEEDY_NOBOOT="1",
            NEEDY_DAY="17",
            NEEDY_PART="2",
            NEEDY_TRACE="1",
            NEEDY_CUE_LOG="1",
            NEEDY_AUDIO_LOG="1",
            NEEDY_SHOT=str(shot),
            NEEDY_SHOT_FRAME="2550",
            NEEDY_SCRIPT_POINTER_ONLY="1",
            NEEDY_CURSOR_AT="1x1",
            NEEDY_SCRIPT=steps,
        )
        run = subprocess.run(
            [binary], cwd=work, env=env, timeout=90, stderr=subprocess.PIPE, text=True
        )
        log = run.stderr
        if (
            run.returncode
            or not shot.is_file()
            or not shot.read_bytes().startswith(b"\x89PNG\r\n\x1a\n")
        ):
            raise SystemExit(f"Capture failed, exit {run.returncode}\n{log}")
        if not (work / "saves/Data1_Day18.json").is_file():
            raise SystemExit(f"Missing day 18 autosave\n{log}")
        expect_once(
            log,
            ("ACTION post SleepToTomorrow1 ", "CUE finish DayPassing ", "ACTION post EntameGame "),
        )
        turn = expect_sequence(
            log,
            (
                r'day=17 part=2 .*"Sleep"',
                r"TIMEPASS dialog for SleepToTomorrow → SleepToTomorrow1",
                r"ACTION post SleepToTomorrow1 ",
                r"CUE finish ChipGet_Show ",
                r"CUE finish TimePassing1 ",
                r"CUE finish DayPassing ",
                r"day=18 part=0 .*daypass=Some\(\(18, 0, [\d.]+, 1\.0\)\)",
                r'day=18 part=0 .*daypass=None .*cur=None .*"Asobu".*notif=0',
                r"ACTION post EntameGame ",
            ),
        )
        post = re.match(r'.*tweet="(Tweet\d+)" ending=None', turn)
        if not post:
            raise SystemExit(f"Missing EntameGame tweet\n{turn}")
        tweet = post.group(1)
        expect_once(
            turn,
            (
                "ACTION done ",
                f"POKE Result spawn {tweet} ",
                "ACTION time ",
                "CUE finish ChipGet_Gamejikkyou_1 ",
                "CUE finish ChipGet_Show ",
                "CUE finish TimePassing1 ",
            ),
        )
        expect_sequence(
            turn,
            (
                rf'ACTION done tweet="{tweet}" queue 1 .*notes \[\]',
                rf"POKE Result spawn {tweet} ",
                r"AUDIO se SE_renewal ",
                r"CUE finish ChipGet_Gamejikkyou_1 ",
                r"CUE finish ChipGet_Show ",
                r"ACTION time ",
                r'day=18 part=0 .*"Result".*tl=1 fx=0 notif=1',
                r"CUE finish TimePassing1 ",
                r"day=18 part=1 ",
            ),
        )
        print(
            "Prepared day 17 night: sleep, day 18 calendar, autosave, EntameGame, "
            f"{tweet}, gaming idea and time notification through part 1"
        )


if __name__ == "__main__":
    check()

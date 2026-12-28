import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def capture(through_cast=False):
    root = Path(__file__).resolve().parents[3]
    binary = root / "target/release/desktop"
    if not binary.is_file() or not (root / "assets").is_dir():
        raise SystemExit("Local assets and a release desktop binary are required")
    with tempfile.TemporaryDirectory(prefix="hakkyo-") as directory:
        work = Path(directory)
        (work / "assets").symlink_to(root / "assets", target_is_directory=True)
        shot = work / "hakkyo.png"
        env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
        env.update(
            NEEDY_NOBOOT="1",
            NEEDY_HORROR="1",
            NEEDY_NODAYPASS="1",
            NEEDY_STAT="DayIndex:28",
            NEEDY_PART="0",
            NEEDY_TRACE="1",
            NEEDY_CUE_LOG="1",
            NEEDY_DEBUG_HITS="1",
            NEEDY_SCRIPT="adv," * 12 + "pick:0," + "adv," * 62 + "at:346x977,,,,,,at:883x451",
            NEEDY_SHOT=str(shot),
            NEEDY_SHOT_FRAME="540",
        )
        if through_cast:
            env["NEEDY_SCRIPT"] += ",hover:1x1" + ",adv,pick:0" * 52
            env.update(NEEDY_AUDIO_LOG="1", NEEDY_SHOT_FRAME="4500")
        run = subprocess.run(
            [binary], cwd=work, env=env, stderr=subprocess.PIPE, text=True, timeout=240
        )
        log = "\n".join(line for line in run.stderr.splitlines() if not line.startswith("HIT "))
        if (
            run.returncode
            or not shot.is_file()
            or not shot.read_bytes().startswith(b"\x89PNG\r\n\x1a\n")
        ):
            raise SystemExit(f"Capture failed, exit {run.returncode}\n{log[-3000:]}")
        return log


def verify(log):
    morning = r"^TRACE f=\d+ .*day=28 part=0 .*"
    event = "Scenario_horror_day4_day"
    steps = (
        morning + rf'cur=Some\(\("{event}",',
        rf"^CUE choose {event} #0",
        r"^CUE say Ending_KowaiInternet_Day4_LINE006 ",
        rf"^CUE finish {event} ",
        morning + r'cur=None wins=\[(?![^\]]*"Hakkyo")',
        r"^CLICK 346,977 → None",
        morning + r'cur=None wins=\[[^\]]*"Hakkyo"',
        r'^CLICK 883,451 → Some\("hakkyo:submit"\)',
        morning + rf'cur=Some\(\("{event}_hakkyoed",',
    )
    remaining = log
    for pattern in steps:
        match = re.search(pattern, remaining, re.M)
        if not match:
            raise SystemExit(f"Missing in sequence: {pattern}\n{log[-4000:]}")
        remaining = remaining[match.end() :]
    print(
        f"Prepared day 28 morning: {event}, shortcut (346, "
        f"977), submit (883, 451), {event}_hakkyoed"
    )


def verify_bank(log):
    start = 'CUE fx Window("Bank")'
    end = 'CUE fx Close("Bank")'
    _, opened, tail = log.partition(start)
    bank, closed, after = tail.partition(end)
    samples = re.findall(r'^TRACE f=\d+ t=([0-9.]+) day=28 part=2 .*bank=true .*"Bank"', bank, re.M)
    if (
        not opened
        or not closed
        or start in tail
        or end in after
        or "TRACE bank close" in bank
        or len(samples) < 2
        or float(samples[-1]) - float(samples[0]) < 14.8
        or not re.search(r"^AUDIO bgm BANK_bank vol \S+ loop false$", bank, re.M)
        or "AUDIO bgm BGM_mainloop_" in bank
        or not re.search(r"^AUDIO bgm BGM_horrornoise_B vol \S+ loop true$", after, re.M)
        or "LIVE haishin_horror_day4 " not in after
    ):
        raise SystemExit(
            "Missing scripted BANK handoff\n"
            + "\n".join(
                line
                for line in log.splitlines()
                if line.startswith(
                    ("TRACE f=", "TRACE bank", "CUE fx Window", "AUDIO bgm", "LIVE ")
                )
            )[-6500:]
        )
    print(
        f"Day 28: {len(samples)} BANK samples from {samples[0]} "
        f"to {samples[-1]} s before scripted broadcast"
    )


if __name__ == "__main__":
    through_cast = "--through-cast" in sys.argv
    log = capture(through_cast)
    verify(log)
    if through_cast:
        verify_bank(log)

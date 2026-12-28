import json
import os
from pathlib import Path
import re
import subprocess
import tempfile


def replay(binary, work, name, day, steps, frame):
    shot = work / f"{name}.png"
    env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
    env.update(
        NEEDY_NOBOOT="1",
        NEEDY_NODAYPASS="1",
        NEEDY_DAY=str(day),
        NEEDY_TRACE="1",
        NEEDY_CUE_LOG="1",
        NEEDY_DEBUG_HITS="1",
        NEEDY_SCRIPT_TEXT_ONLY="1",
        NEEDY_SCRIPT=steps,
        NEEDY_SHOT=str(shot),
        NEEDY_SHOT_FRAME=str(frame),
    )
    run = subprocess.run([binary], cwd=work, env=env, timeout=90, stderr=subprocess.PIPE, text=True)
    log = "\n".join(line for line in run.stderr.splitlines() if not line.startswith("HIT "))
    if (
        run.returncode
        or not shot.is_file()
        or not shot.read_bytes().startswith(b"\x89PNG\r\n\x1a\n")
    ):
        raise SystemExit(f"{name}: capture failed, exit {run.returncode}\n{log}")
    return log


def expect_sequence(log, patterns):
    offset = 0
    for pattern in patterns:
        match = re.search(pattern, log[offset:])
        if not match:
            raise SystemExit(f"Missing in sequence: {pattern}\n{log}")
        offset += match.end()


def saves(work):
    return {p.name: p.read_bytes() for p in (work / "saves").glob("Data*_Day*.json")}


def check():
    root = Path(__file__).resolve().parents[3]
    assets = root / "assets"
    if not assets.is_dir():
        raise SystemExit("Missing local assets directory")
    subprocess.run(
        ["cargo", "build", "--locked", "--offline", "--release", "--bin", "desktop"],
        cwd=root,
        check=True,
    )
    binary = root / os.environ.get("CARGO_TARGET_DIR", "target") / "release" / "desktop"
    restart = (
        ",,,,,,,,,,,,,,,start,,,,,,,,,,sc:LoadData,,,,,,,,,,at:1050x721,"
        + "note0,adv," * 23
        + "sc:Login,,,,,,type:angelkawaii2,click:login:go,"
        + "adv," * 24
    )
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        (work / "assets").symlink_to(assets, target_is_directory=True)
        replay(binary, work, "prepare", 2, ",,click:ld:new:1,,,stat:DayIndex:2,stat:DayIndex:3", 55)
        before = saves(work)
        if set(before) != {f"Data1_Day{d}.json" for d in (1, 2, 3)}:
            raise SystemExit(f"Unexpected synthetic saves: {sorted(before)}")
        for option in (0, 1):
            steps = restart + f"pick:{option},,,,"
            if option == 1:
                steps += "stat:DayIndex:2"
            log = replay(binary, work, f"reply{option}", 10, steps, 750)
            expect_sequence(
                log,
                (
                    r'day=10 .*wins=\[.*"LoadData"\]',
                    r'CLICK 1050,721 → Some\("ld:load:1:1"\)',
                    r'day=1 .*cur=Some\(\("Scenario_loop1_day0_night", .*wins=\[\]',
                    r"CUE say Day0_JINE001 ",
                    r"CUE say Event_Password_JINE001 ",
                    r'day=1 .*wins=\["Jine"\] .*notif=0',
                    r'wins=\["Jine", "Login"\]',
                    r"CUE say Day0_JINE008 ",
                    r'day=1 .*wins=\["Webcam", "TaskManager", "Jine"\] .*notif=0',
                    rf"CUE choose Scenario_loop1_day0_night_AfterLogin #{option}",
                    r"CUE say Day0_JINE009 ",
                ),
            )
            after = saves(work)
            if option == 0:
                if set(after) != set(before) | {"Data1_Day10.json"} or any(
                    after[k] != v for k, v in before.items()
                ):
                    raise SystemExit(f"Restart changed synthetic history: {sorted(after)}\n{log}")
                print(
                    "Day 10 → LoadData → day 1: login and reply 0, days 1–3 byte-identical",
                    flush=True,
                )
            else:
                expect_sequence(log, (r"CUE say Day0_JINE009 ", r"day=2 "))
                if (
                    set(after) != {"Data1_Day1.json", "Data1_Day2.json", "Data1_Day10.json"}
                    or after["Data1_Day1.json"] != before["Data1_Day1.json"]
                    or after["Data1_Day2.json"] == before["Data1_Day2.json"]
                ):
                    raise SystemExit(
                        f"Unexpected day 2 autosave or pruning: {sorted(after)}\n{log}"
                    )
                json.loads(after["Data1_Day2.json"])
                print(
                    "Reply 1, scripted day 2 autosave replaced day 2, "
                    "pruned day 3 and retained day 10"
                )


if __name__ == "__main__":
    check()

import os
from pathlib import Path
import re
import subprocess
import tempfile


def replay(root, binary, event, steps, expected, frames=90, extra="", day=4):
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        (work / "assets").symlink_to(root / "assets", target_is_directory=True)
        shot = work / "outing.png"
        env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
        env.update(
            NEEDY_NOBOOT="1",
            NEEDY_DAY=str(day),
            NEEDY_PART="0",
            NEEDY_TRACE="1",
            NEEDY_TIP_LOG="1",
            NEEDY_AUDIO_LOG="1",
            NEEDY_CUE_LOG="1",
            NEEDY_SHOT=str(shot),
            NEEDY_SHOT_FRAME=str(frames),
            NEEDY_SCRIPT_POINTER_ONLY="1",
            NEEDY_CURSOR_AT="1x1",
            NEEDY_SCRIPT=steps + ",at:500x340,,,,,at:500x340" + extra,
        )
        if event:
            env["NEEDY_EVENT"] = event
        run = subprocess.run(
            [binary], cwd=work, env=env, timeout=60, stderr=subprocess.PIPE, text=True
        )
        log = run.stderr
        name = event or steps.split("click:")[-1]
        if (
            run.returncode
            or not shot.is_file()
            or not shot.read_bytes().startswith(b"\x89PNG\r\n\x1a\n")
        ):
            raise SystemExit(f"{name}: capture failed, exit {run.returncode}\n{log}")
        offset = 0
        for marker in expected:
            pos = log.find(marker, offset)
            if pos < 0 or log.count(marker) != 1:
                raise SystemExit(f"{name}: expected once in sequence: {marker}\n{log}")
            offset = pos + len(marker)
        print(f"{name}: separate departure and return clicks passed", flush=True)
        return log


def check_time_notice(root, binary, skip, day=4):
    extra = ",at:40x40" * 140 if skip else ""
    log = replay(
        root,
        binary,
        None,
        "open:GoOut,click:OdekakeHospital",
        [
            "GOOUT skip departure OdekakeHospital",
            "GOOUT skip train OdekakeHospital",
            "GOOUT back OdekakeHospital ",
            "RESULT reading ",
            "RESULT finished ",
            "ACTION time ",
        ],
        frames=1000 if skip else 1300,
        extra=extra,
        day=day,
    )
    reading = re.search(r"RESULT reading at=(\d+) remaining=(\d+) delay=(\d+)", log)
    finished = re.search(r"RESULT finished at=(\d+) due=(\d+)", log)
    if not reading or not finished or int(reading[3]) != 2200 + int(reading[2]) * 4400:
        raise SystemExit("Incorrect Result reading delay")
    if (
        int(reading[1]) + int(reading[3]) != int(finished[2])
        or (int(finished[1]) < int(finished[2])) != skip
    ):
        raise SystemExit(f"Incorrect Result skip: {reading[0]}, {finished[0]}")
    tip = "TIP hide (status reveal complete)"
    if day == 2:
        show = log.find("TIP show_tutorial ", log.index("GOOUT back OdekakeHospital "))
        renewal = log.find("AUDIO se SE_renewal ", show)
        if not 0 <= show < renewal < log.find(tip) < log.index("ACTION time "):
            raise SystemExit(f"Incorrect stats tutorial order\n{log}")
    elif tip in log:
        raise SystemExit("Unexpected stats tutorial after day 2")
    match = re.search(r"ACTION time at=(\d+) due=(\d+) skipped=(true|false)", log)
    if not match or (int(match[1]) < int(match[2])) != skip or (match[3] == "true") != skip:
        raise SystemExit(f"Incorrect final delay, skip={skip}\n{log}")
    final = [line for line in log.splitlines() if line.startswith("TRACE f=")][-1]
    if f"day={day} part=0 " not in final or not final.endswith("notif=1"):
        raise SystemExit(f"Expected a pending time notification: {final}")
    print(f"Hospital time notice: skip={skip}, at={match[1]}, due={match[2]}")


def check():
    root = Path(__file__).resolve().parents[3]
    subprocess.run(
        ["cargo", "build", "--locked", "--release", "--bin", "desktop"], cwd=root, check=True
    )
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    binary = root / target / "release" / ("desktop.exe" if os.name == "nt" else "desktop")
    replay(
        root,
        binary,
        None,
        "open:GoOut,click:OdekakeShibuya",
        [
            "TRACE fx window Train f=12\n",
            "TRACE fx close Train f=42\n",
            "GOOUT jine ",
            "GOOUT back OdekakeShibuya tweet ",
        ],
    )
    replay(
        root,
        binary,
        "Event_Sea",
        "adv,adv,adv,adv,pick:0",
        [
            "CUE choose Event_Sea #0",
            "TRACE fx window Train f=30\n",
            "TRACE f=60 ",
            "CUE fx SeaReturn",
            "CUE say Event_Sea_JINE003 ",
            "TRACE f=90 ",
        ],
    )
    replay(
        root,
        binary,
        "Event_MV_shuroku",
        "adv," * 10 + "pick:0,at:500x340,adv,adv,adv",
        [
            "CUE choose Event_MV_shuroku #0",
            "CUE say Event_Song_LINE005 ",
            "CUE say Event_Song_LINE006 ",
            "CUE say Event_Song_LINE007 ",
            'CUE fx Se("SE_Odekake_zazaza")',
            "TRACE fx window Train f=90\n",
            "TRACE f=120 ",
            "CUE fx SeaReturn",
            'CUE fx Tweet("Event_Song_Tweet001_omote")',
            'CUE fx Tweet("Event_Song_Tweet001_ura")',
            "CUE fx NotifyTime(2)",
            "CUE finish Event_MV_shuroku ",
        ],
        frames=240,
    )
    for skip in (False, True):
        check_time_notice(root, binary, skip)
        check_time_notice(root, binary, skip, day=2)


if __name__ == "__main__":
    check()

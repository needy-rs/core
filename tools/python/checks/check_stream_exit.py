import json
import os
from pathlib import Path
import re
import subprocess
import tempfile


def capture():
    root = Path(__file__).resolve().parents[3]
    binary = root / os.environ.get("CARGO_TARGET_DIR", "target") / "release" / "desktop"
    if not binary.is_file() or not (root / "assets").is_dir():
        raise SystemExit("Local assets and a release desktop binary are required")
    steps = ["hover:1x1", "adv"] + [""] * 5
    steps += ["open:NetaChoose", "click:chip:Zatudan", "click:haishin_start", "", "at:1x1"]
    steps += [""] * 8
    for app in ["Jine", "Poketter", "TaskManager"] * 13:
        steps += [f"open:{app}"] + [""] * 9
    steps += ["note0"]
    with tempfile.TemporaryDirectory(prefix="stream-exit-") as directory:
        work = Path(directory)
        (work / "assets").symlink_to(root / "assets", target_is_directory=True)
        (work / "settings.json").write_text('{"haishin_speed":2,"language":"En"}')
        shot = work / "exit.png"
        env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
        env.update(
            NEEDY_NOBOOT="1",
            NEEDY_NOBASIC="1",
            NEEDY_DAY="4",
            NEEDY_PART="0",
            NEEDY_EVENT="Event_Hairstyle",
            NEEDY_CUE_LOG="1",
            NEEDY_AUDIO_LOG="1",
            NEEDY_TRACE="1",
            NEEDY_SCRIPT=",".join(steps),
            NEEDY_SHOT=str(shot),
            NEEDY_SHOT_FRAME=str(len(steps) * 6 + 180),
        )
        run = subprocess.run(
            [binary], cwd=work, env=env, stderr=subprocess.PIPE, text=True, timeout=180
        )
        if (
            run.returncode
            or not shot.is_file()
            or not shot.read_bytes().startswith(b"\x89PNG\r\n\x1a\n")
        ):
            raise SystemExit(f"Capture failed, exit {run.returncode}\n{run.stderr[-3000:]}")
        return run.stderr, (len(steps) - 1) * 6


def verify(log, click_frame):
    traces = [line for line in log.splitlines() if line.startswith("TRACE f=")]

    def require(ok, message):
        if not ok:
            raise SystemExit(message + "\n" + "\n".join(traces[:4] + traces[-10:]))

    def focus(rows):
        return {json.loads(re.search(r"wins=(\[.*?\])", row)[1])[-1] for row in rows}

    require(
        log.count("CUE say Event_Hairstyle_JINE001 ") == 1
        and re.search(r"CUE say Event_Hairstyle_JINE001 at=\d+ stress=5\b", log)
        and re.search(r"^TRACE f=30 .*part=0 alpha=None .*wins=\[\] .*notif=1$", log, re.M),
        "Expected one unread Hairstyle preview with JINE closed",
    )
    require(
        re.search(r'^TRACE f=60 .*alpha=Some\("Zatudan"\) lvl=1 .*bank=true .*notif=0$', log, re.M),
        "Expected the stream command to consume the preview",
    )
    end = "AUDIO se SE_endHaishin "
    require(log.count(end) == 1, "Expected one stream end card")
    live, cleanup = log.split(end)
    exits = re.findall(r"^CUE cast exit at=(\d+)", cleanup, re.M)
    rewards = re.findall(r"^CUE stream rewards at=(\d+)", cleanup, re.M)
    require(
        len(exits) == len(rewards) == 1 and int(rewards[0]) > int(exits[0]),
        "Expected one deferred reward dispatch after the cast exit",
    )
    cues = re.findall(r"^LIVE Netatip_Zatudan_Level1 speed=2 at=(\d+)", live, re.M)
    require(len(cues) >= 24 and "LIVE " not in cleanup, "Incomplete or repeated broadcast")
    apps = {"Jine", "Poketter", "TaskManager"}
    active = [
        row for row in live.splitlines() if row.startswith("TRACE f=") and '"Broadcast"' in row
    ]
    require(
        apps <= focus(active) and all(row.endswith("notif=0") for row in active),
        "Expected all three windows to take focus during the broadcast without a new preview",
    )
    require(
        cleanup.count("AUDIO se SE_renewal ") == 3
        and cleanup.count("AUDIO se SE_status_down ") == 1,
        "Expected one reward renewal and one pair of unread renewals with a single love decrease",
    )
    before, marker, after = cleanup.partition(f"TRACE f={click_frame} ")
    require(
        marker and "part=1 " not in before and after.splitlines()[0].endswith("notif=1"),
        "Expected the time notification to wait for the scripted click",
    )
    rows = [row for row in before.splitlines() if row.startswith("TRACE f=")]
    waiting = rows[next((i for i, row in enumerate(rows) if row.endswith("notif=1")), len(rows)) :]
    require(
        apps <= focus(waiting)
        and all(
            '"Broadcast"' not in row
            and '"Webcam"' in row
            and '"Result"' in row
            and "part=0 " in row
            and row.endswith("notif=1")
            for row in waiting
        ),
        "Expected a pending notification across window switches after broadcast cleanup",
    )
    require(
        re.search(r"^CUE say LineWeekDay\d+ at=\d+ stress=29$", after, re.M)
        and "day=4 part=1 " in traces[-1]
        and '"Broadcast"' not in traces[-1],
        "Expected day 4 part 1 and stress 5 + 20 for the stream + 4 for one unread reaction",
    )
    print(
        f"Prepared day 4: {len(cues)} live cues, "
        "JINE/Poketter/TaskManager switched during cast and "
        f"pending time notice; stress 5 → 29, part 0 → 1 after note0 at frame {click_frame}"
    )


if __name__ == "__main__":
    verify(*capture())

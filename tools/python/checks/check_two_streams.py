import json
import os
from pathlib import Path
import re
import subprocess
import tempfile


def route():
    stream = (
        "sc:NetaChoose,,,,click:chip:Gamejikkyou,click:haishin_start,"
        + "at:960x380,click:live:skip,adv,note0," * 43
    )
    return (
        ",,,note0,adv,adv,adv,adv,adv,"
        + stream
        + "open:GoOut,click:OdekakeAkihabara,"
        + "at:500x340,adv,note0,adv," * 13
        + "at:960x380,adv,note0,click:chipget:next,adv," * 30
        + stream
        + "note0,adv,adv,adv," * 16
    )


def check_trace(log):
    trips = re.findall(r'^GOOUT back OdekakeAkihabara tweet "([^"]+)" queue (\d+)$', log, re.M)
    if len(trips) != 1:
        raise SystemExit(f"Expected one Akihabara return: {trips}")
    tweet, count = trips[0]
    if tweet not in {"Tweet080", "Tweet081", "Tweet082", "Tweet083", "Tweet084"} or int(count) != (
        1 if tweet == "Tweet083" else 2
    ):
        raise SystemExit(f"Unexpected Akihabara tweet or queue size: {trips}")
    offset = 0
    for marker in (
        "day=17 part=2 ",
        "LIVE Netatip_Gamejikkyou_Level1 ",
        "CUE finish DayPassing ",
        "day=18 part=0 ",
        "GOOUT travel OdekakeAkihabara train=Train ",
        "TRACE fx window Train ",
        "TRACE fx close Train ",
        f'GOOUT back OdekakeAkihabara tweet "{tweet}" queue {count}',
        "CUE finish ChipGet_Gamejikkyou_2 ",
        "CUE finish TimePassing2 ",
        "day=18 part=2 ",
        "LIVE Netatip_Gamejikkyou_Level2 ",
        "CUE finish DayPassing ",
        'day=19 part=0 alpha=Some("Gamejikkyou") lvl=2 daypass=Some',
        'day=19 part=0 alpha=Some("Gamejikkyou") lvl=2 daypass=None bank=false',
    ):
        pos = log.find(marker, offset)
        if pos < 0:
            raise SystemExit(f"Expected in sequence at 60 fps: {marker}\n{log}")
        offset = pos + len(marker)
    for marker in ("LIVE Netatip_", "CUE finish DayPassing "):
        if log.count(marker) != 2:
            raise SystemExit(f"Expected twice: {marker}\n{log}")
    return tweet


def check_save(work, day, actions, tweets):
    path = work / f"saves/Data1_Day{day}.json"
    if not path.is_file():
        raise SystemExit(f"Missing day {day} autosave")
    save = json.loads(path.read_text(encoding="utf-8"))
    stats = {s["name"]: s["current"] for s in save["statuses"]}
    streams = [["Gamejikkyou", level] for level in range(1, day - 16)]
    for key, expected in {
        "DayIndex": day,
        "DayPart": 0,
        "RenzokuHaishinCount": len(streams),
        "used_alpha": streams,
        "day_action_history": actions,
        "tweet_history": tweets,
    }.items():
        actual = stats.get(key, save.get(key))
        if actual != expected:
            raise SystemExit(f"Day {day} {key}: expected {expected}, got {actual}")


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
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        (work / "assets").symlink_to(assets, target_is_directory=True)
        shot = work / "two_streams.png"
        env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
        env.update(
            NEEDY_NOBOOT="1",
            NEEDY_DAY="17",
            NEEDY_PART="2",
            NEEDY_CHIPS="1",
            NEEDY_STAT="Follower:20000",
            NEEDY_TRACE="1",
            NEEDY_CUE_LOG="1",
            NEEDY_SHOT=str(shot),
            NEEDY_SHOT_FRAME="3780",
            NEEDY_SCRIPT=route(),
        )
        run = subprocess.run(
            [binary], cwd=work, env=env, timeout=180, stderr=subprocess.PIPE, text=True
        )
        if (
            run.returncode
            or not shot.is_file()
            or not shot.read_bytes().startswith(b"\x89PNG\r\n\x1a\n")
        ):
            raise SystemExit(f"Capture failed, exit {run.returncode}\n{run.stderr}")
        trip_tweet = check_trace(run.stderr)
        actions = ["Gamejikkyou_1", "OdekakeAkihabara", "Gamejikkyou_2"]
        tweets = ["AfterTweet_Gamejikkyou1", trip_tweet, "AfterTweet_Gamejikkyou2"]
        check_save(work, 18, actions[:1], tweets[:1])
        check_save(work, 19, actions, tweets)
        print(
            "Prepared day 17 night: Gamejikkyou 1, Akihabara, Gamejikkyou 2; "
            "day 18 and 19 autosave histories passed"
        )


if __name__ == "__main__":
    check()

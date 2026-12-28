import json
import os
from pathlib import Path
import re
import shutil
import sys
import tempfile

from check_fresh_gallery import (
    capture,
    check_jikka_saves,
    check_saves,
    check_screen,
    check_settings,
    restart,
    route,
    snapshot,
)


def clone_gallery(gallery, work):
    expected = {
        f"Data{slot}_Day{day}.json"
        for slot, days in [(1, 3), (2, 10)]
        for day in range(1, days + 1)
    }
    names = {path.name for path in (gallery / "saves").glob("*.json")}
    if names != expected:
        raise SystemExit(
            f"Expected only Healthy and Jikka autosaves; differences: {sorted(names ^ expected)}"
        )
    (work / "saves").mkdir()
    shutil.copyfile(gallery / "settings.json", work / "settings.json")
    for name in expected:
        shutil.copyfile(gallery / "saves" / name, work / "saves" / name)
    unlocked = {10: "Ending_Healthy", 21: "Ending_Jikka"}
    check_settings(work, unlocked)
    check_saves(work)
    check_jikka_saves(work)
    return unlocked


def steps():
    tutorial, separator, _ = route(2).partition(",sc:Sleep,")
    if not separator:
        raise SystemExit("Missing tutorial boundary in gallery route")
    flow = ["adv", "adv", "pick:0", "note", "click:chipget:next"]
    script = tutorial.split(",")
    script += ["sc:Sleep", "", "click:SleepToTomorrow", "", "click:timepass:ok"]
    script += ["at:40x40", "adv"] * 8 + flow * 40
    for turn in range(17):
        script += ["sc:Jine", "", "click:jine:stamp:0", "", "sc:Asobu", "", "click:PlayIchatuku"]
        script += ["", "click:timepass:ok", "at:40x40"] + ["", "click:ame:nade"] * 3
        script += flow * (36 if turn % 3 == 2 else 19)
    script += (flow + ["click:ending:submit"]) * 60
    return script


def check_run(work, image, previous):
    trace = (work / "sukisuki.log").read_text(encoding="utf-8")
    actions = re.findall(r"^NADE done (PlayIchatuku\w+) queue \d+ love=(\d+)", trace, re.M)
    print(f"PlayIchatuku Love values: {[int(love) for _, love in actions]}", flush=True)
    markers = [
        "CUE finish Scenario_loop1_day0_night ",
        'wins=["Jine"]',
        "CUE finish Scenario_loop1_day0_night_AfterLogin ",
        "LIVE Haishin_Day0 ",
        "CUE finish Scenario_loop1_day0_night_AfterHaisin ",
        "CUE finish DayPassing ",
        "CUE finish Scenario_loop1_day1_day ",
        "ACTION post SleepToTomorrow3 ",
        "CUE finish DayPassing ",
        "CUE finish Scenario_Yachin ",
        "NADE done PlayIchatukuIchatuku ",
        "NADE done PlayIchatukuKizu ",
        "love=100 ",
        'NowEnding("Ending_Sukisuki")',
        "JINE_Ending_Sukisuki001",
        "LoveOut",
        "JINE_Ending_Sukisuki002",
        'Achievement("Ending_Sukisuki")',
        ": Osimai",
        "day=7 part=2",
        '"EndingDialog"',
    ]
    offset = 0
    for marker in markers:
        index = trace.find(marker, offset)
        if index < 0:
            raise SystemExit(f"Missing or out of order: {marker}")
        offset = index + len(marker)
    commands = ["PlayIchatukuIchatuku"] * 10 + ["PlayIchatukuKizu"] * 4
    values = [*range(44, 81, 4), 86, 92, 98, 100]
    if actions != list(zip(commands, map(str, values))) or trace.count("NADE start ") != len(
        commands
    ):
        raise SystemExit(f"Unexpected PlayIchatuku sequence: {actions}")
    if snapshot(work, "Data[12]_*.json") != previous:
        raise SystemExit("Sukisuki changed an earlier slot")
    if len(snapshot(work)) != len(previous) + 7 or trace.count("CUE finish DayPassing ") != 6:
        raise SystemExit("Unexpected autosave or day transition count")
    for day, love in enumerate([40, 40, 40, 52, 64, 76, 92], 1):
        path = work / "saves" / f"Data3_Day{day}.json"
        save = json.loads(path.read_text(encoding="utf-8"))
        stats = {row["name"]: row["current"] for row in save["statuses"]}
        actual = tuple(stats[key] for key in ["DayIndex", "DayPart", "Follower", "Love"])
        if actual != (day, 2 if day == 1 else 0, 1 if day == 1 else 1001, love):
            raise SystemExit(f"Unexpected stats in {path}: {actual}")
        history = [] if day < 3 else ["SleepToTomorrow3"] + commands[: 3 * (day - 3)]
        if save["day_action_history"] != history:
            raise SystemExit(f"Unexpected commands in {path}: {save['day_action_history']}")
    check_screen(image)
    print("Sukisuki: day 7, Love 100, ending screen passed", flush=True)


def check(gallery=None):
    root = Path(__file__).resolve().parents[3]
    source = root / os.environ.get("CARGO_TARGET_DIR", "target") / "release" / "desktop"
    work = Path(tempfile.mkdtemp(prefix="fresh-sukisuki-")).resolve()
    print(f"Fresh Sukisuki replay: {work}", flush=True)
    (work / "assets").symlink_to((root / "assets").resolve(strict=True), target_is_directory=True)
    if gallery is None:
        (work / "settings.json").write_text('{"language":"En"}', encoding="utf-8")
        unlocked = {}
    else:
        unlocked = clone_gallery(gallery, work)
    previous = snapshot(work)
    if len(previous) != (13 if gallery is not None else 0) or snapshot(work, "Data3_*.json"):
        raise SystemExit("Unexpected initial saves or occupied slot 3")
    print(
        f"Starting with gallery slots {list(unlocked)}, {len(previous)} saves and empty slot 3",
        flush=True,
    )
    binary = Path(shutil.copy(source, work))
    try:
        script = steps()
        image = capture(
            binary,
            work,
            "sukisuki",
            6 * len(script) + 600,
            NEEDY_TRACE="1",
            NEEDY_CUE_LOG="1",
            NEEDY_JINE_LOG="1",
            NEEDY_SCRIPT=",".join(script),
            NEEDY_BOOT_SCRIPT="at:40x40,OK,data3,kettei," * 500,
        )
        check_run(work, image, previous)
        unlocked[13] = "Ending_Sukisuki"
        restart(binary, work, unlocked)
    finally:
        binary.unlink()


if __name__ == "__main__":
    if len(sys.argv) > 2 or sys.argv[1:] in (["-h"], ["--help"]):
        print("Usage: python3 check_fresh_sukisuki.py [CHECK_FRESH_GALLERY_OUTPUT]")
        raise SystemExit(2 if len(sys.argv) > 2 else 0)
    check(Path(sys.argv[1]) if len(sys.argv) == 2 else None)

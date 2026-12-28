import json
import os
from pathlib import Path
import shutil
import tempfile

from check_ideon import capture


def route(slot):
    flow = ["adv", "adv", "pick:0", "note"]
    steps = ["note", "adv", "adv"] * 18
    steps += ["sc:Login", "", "type:angelkawaii2", "click:login:go"]
    steps += flow * 19 + ["at:40x40"] + flow * 44 + ["click:live:skip"]
    steps += flow * 67 + ["click:jine:stamp:0"] + flow * 4
    if slot == 1:
        for wait in [68, 70, 45]:
            steps += ["sc:GoOut", "", "click:OdekakeHospital", "", "click:timepass:ok"]
            steps += ["at:40x40", "adv"] * 4 + flow * wait
    else:
        for _ in range(9):
            steps += ["sc:Sleep", "", "click:SleepToTomorrow", "", "click:timepass:ok"]
            steps += ["at:40x40", "adv"] * 8 + (flow + ["click:chipget:next"]) * 40
    steps += (flow + ["click:ending:submit"]) * 70
    return ",".join(steps)


def check_saves(work):
    for day, part, followers, stress, yami in [
        (1, 2, 1, 5, 15),
        (2, 0, 1001, 15, 15),
        (3, 0, 1001, 0, 0),
    ]:
        path = work / "saves" / f"Data1_Day{day}.json"
        save = json.loads(path.read_text(encoding="utf-8"))
        stats = {row["name"]: row["current"] for row in save["statuses"]}
        actual = tuple(stats[key] for key in ["DayIndex", "DayPart", "Follower", "Stress", "Yami"])
        if actual != (day, part, followers, stress, yami):
            raise SystemExit(f"Unexpected day {day} autosave: {actual}")
        if save["day_action_history"] != ["OdekakeHospital"] * (2 if day == 3 else 0):
            raise SystemExit(f"Unexpected commands in {path}")
        if save["tweet_history"].count("Day0_Poketter_001") != int(day > 1):
            raise SystemExit(f"Unexpected tutorial tweet count in {path}")


def check_settings(work, unlocked):
    settings = json.loads((work / "settings.json").read_text(encoding="utf-8"))
    if settings["mita_end"] != list(unlocked.values()):
        raise SystemExit(f"Unexpected endings: {settings['mita_end']}")


def viewport(image):
    scale = min(image.width / 1920, image.height / 1080)
    left = round((image.width - 1920 * scale) / 2)
    top = round((image.height - 1080 * scale) / 2)
    return image.crop((left, top, image.width - left, image.height - top))


def snapshot(work, pattern="*.json"):
    return {p: p.read_bytes() for p in (work / "saves").glob(pattern)}


def restart(binary, work, unlocked):
    check_settings(work, unlocked)
    saves = snapshot(work)
    gallery = capture(
        binary, work, f"gallery-{len(unlocked)}", 480, NEEDY_BOOT_SCRIPT="at:40x40,OK," * 40
    )
    gallery = viewport(gallery)
    for index in range(24):
        x = round((500 + 40 * index) * gallery.width / 1920)
        y = round(1012 * gallery.height / 1080)
        r, g, b = gallery.getpixel((x, y))
        if not (min(r, g, b) >= 245 if index + 1 in unlocked else r < 40 and g < 15 and b >= 245):
            raise SystemExit(f"Unexpected gallery slot {index + 1}: {r}, {g}, {b}")
    check_settings(work, unlocked)
    if saves != snapshot(work):
        raise SystemExit("Restart changed the saves")
    print(
        f"Restart passed: gallery slots {list(unlocked)}, {len(saves)} autosaves unchanged",
        flush=True,
    )


def check_run(work, image, name):
    path = work / f"{name}.log"
    trace = path.read_text(encoding="utf-8")
    markers = [
        "CUE finish Scenario_loop1_day0_night ",
        'wins=["Jine"]',
        "CUE finish Scenario_loop1_day0_night_AfterLogin ",
        "bank=true",
        "LIVE Haishin_Day0 ",
        "CUE say Day0_JINE024 ",
        "CUE finish Scenario_loop1_day0_night_AfterHaisin ",
        "CUE finish DayPassing ",
        "CUE finish Scenario_loop1_day1_day ",
    ]
    if name == "jikka":
        markers += [
            "ACTION post SleepToTomorrow3 ",
            "CUE finish Scenario_Yachin ",
            "CUE finish Scenario_Yachin_Aseri ",
            "day=10 part=0",
            "ACTION post SleepToTomorrow3 ",
            'NowEnding("Ending_Jikka")',
            "Event_Aim_NotAchieved_Day14_LINE001",
            "Event_Aim_NotAchieved_Day14_LINE002",
            'Anim("stream_ame_out_a")',
            'Achievement("Ending_Common")',
            'Window("EndingDialog")',
        ]
    else:
        markers += healthy_markers()
    offset = 0
    for marker in markers:
        index = trace.find(marker, offset)
        if index < 0:
            raise SystemExit(f"Missing or out of order: {marker} in {path}")
        offset = index + len(marker)
    if name == "jikka":
        if (
            trace.count("ACTION post SleepToTomorrow3 ") != 9
            or trace.count("CUE finish DayPassing ") != 9
        ):
            raise SystemExit("Expected nine full days of sleep and nine day transitions")
        check_jikka_saves(work)
    else:
        if (
            trace.count("GOOUT back OdekakeHospital ") != 3
            or trace.count("CUE finish DayPassing ") != 2
        ):
            raise SystemExit("Expected three hospital visits and two day transitions")
        check_saves(work)
    check_screen(image)
    print(f"{name}: tutorial, commands, autosaves and ending screen passed", flush=True)


def healthy_markers():
    return [
        "GOOUT back OdekakeHospital ",
        "CUE finish Scenario_loop1_day1_night ",
        "TIMEPASS dialog for OdekakeHospital ",
        "GOOUT back OdekakeHospital ",
        "CUE finish DayPassing ",
        "CUE finish Scenario_Yachin ",
        "GOOUT back OdekakeHospital ",
        'NowEnding("Ending_Healthy")',
        "Ending_Kenjou_Tweet001",
        "Ending_Kenjou_Tweet002",
        "Ending_Kenjou_Tweet003",
        'Achievement("Ending_Healthy")',
        'Window("EndingDialog")',
    ]


def check_jikka_saves(work):
    for day in range(1, 11):
        path = work / "saves" / f"Data2_Day{day}.json"
        save = json.loads(path.read_text(encoding="utf-8"))
        stats = {row["name"]: row["current"] for row in save["statuses"]}
        actual = tuple(stats[key] for key in ["DayIndex", "DayPart", "Follower"])
        if actual != (day, 2 if day == 1 else 0, 1 if day == 1 else 1001):
            raise SystemExit(f"Unexpected autosave in {path}: {actual}")
        if save["day_action_history"] != ["SleepToTomorrow3"] * max(0, day - 2):
            raise SystemExit(f"Unexpected commands in {path}")


def check_screen(image):
    image = viewport(image)
    colors = image.getcolors(image.width * image.height)
    blue = sum(n for n, (r, g, b) in colors if r < 40 and g < 15 and b >= 245)
    white = sum(n for n, rgb in colors if min(rgb) >= 245)
    if blue < image.width * image.height * 0.8 or white < 100:
        raise SystemExit("Missing blue ending screen or white text")


def play(binary, work, slot, name, frames):
    if snapshot(work, f"Data{slot}_*.json"):
        raise SystemExit(f"Slot {slot} already contains saves")
    image = capture(
        binary,
        work,
        name,
        frames,
        NEEDY_TRACE="1",
        NEEDY_CUE_LOG="1",
        NEEDY_JINE_LOG="1",
        NEEDY_BOOT_SCRIPT=f"at:40x40,OK,data{slot},kettei," * 500,
        NEEDY_SCRIPT=route(slot),
    )
    check_run(work, image, name)


def check():
    root = Path(__file__).resolve().parents[3]
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    source = root / target / "release" / "desktop"
    assets = (root / "assets").resolve(strict=True)
    work = Path(tempfile.mkdtemp(prefix="fresh-gallery-")).resolve()
    print(f"Fresh gallery replay: {work}", flush=True)
    (work / "assets").symlink_to(assets, target_is_directory=True)
    binary = Path(shutil.copy(source, work))
    try:
        (work / "settings.json").write_text('{"language":"En"}', encoding="utf-8")
        play(binary, work, 1, "healthy", 10300)
        restart(binary, work, {10: "Ending_Healthy"})
        first = snapshot(work)
        play(binary, work, 2, "jikka", 18000)
        if first != snapshot(work, "Data1_*.json"):
            raise SystemExit("Second playthrough changed the first slot")
        restart(binary, work, {10: "Ending_Healthy", 21: "Ending_Jikka"})
    finally:
        binary.unlink()


if __name__ == "__main__":
    check()

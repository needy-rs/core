import json
from pathlib import Path
import re
import tempfile

import check_horror_quick


def old_save(seed):
    save = json.loads(seed)
    save["quick_slot"] = 3
    save["flags"]["is_horror"] = True
    save["flags"].pop("now_ending_name", None)
    save["events_history"] = ["Scenario_horror_day3_day"]
    save["desktop_history"]["jine"] = [[True, "\x01day:27"]]
    for status in save["statuses"]:
        if status["name"] == "DayIndex":
            status["current"] = 27
        elif status["name"] == "DayPart":
            status["current"] = 0
    return json.dumps(save).encode()


def verify(lines, work, original):
    errors = []
    if (work / "save.json").read_bytes() != original:
        errors.append("F5 overwrote the old day 27 quicksave")
    autosave = work / "saves/Data3_Day28.json"
    if not autosave.is_file():
        errors.append("Missing slot 3 day 28 autosave")
    else:
        saved = json.loads(autosave.read_bytes())
        statuses = {s["name"]: s["current"] for s in saved["statuses"]}
        if (statuses.get("DayIndex"), statuses.get("DayPart")) != (28, 0):
            errors.append("Expected day 28 morning in slot 3 autosave")
        if saved["flags"].get("now_ending_name") != "KowaiInternet" or saved["flags"]["now_ending"]:
            errors.append("Expected intermediate ending name without terminal state")
        for event in (
            "Scenario_horror_day3_day_AfterSine",
            "Action_HaishinStart",
            "TimePassing1",
            "DayPassing",
        ):
            if saved["events_history"].count(event) != 1:
                errors.append(f"Expected {event} once in autosave")

    trace = [
        line
        for line in lines
        if line.startswith(("TRACE ", "CLICK ", "CUE ", "TEN CLIP ", "LIVE "))
    ]
    for step, expected in [("OpenSheet", 20), ("UpdateSheet", 80), ("Mark", 5)]:
        count = trace.count(f"CUE fx AfterSine({step})")
        if count != expected:
            errors.append(f"Expected {expected} {step} cues, got {count}")
    for marker in (
        "CUE cast finished ",
        "CUE DieOut ",
        "CUE finish TimePassing1 ",
        "CUE finish DayPassing ",
    ):
        count = sum(line.startswith(marker) for line in trace)
        if count != 1:
            errors.append(f"Expected {marker.strip()} once, got {count}")

    playback = [line for line in trace if line.startswith(("TEN CLIP ", "LIVE "))]
    initial = "TEN CLIP stream_cho_horror_iei (event haishin haishin_horror_day3)"
    if not playback or playback[0] != initial:
        errors.append(f"Expected first playback marker: {initial}")
    if any(
        not line.startswith("LIVE haishin_horror_day3 ")
        for line in playback
        if line.startswith("LIVE ")
    ):
        errors.append("Unexpected broadcast")

    sequence = (
        r'TRACE f=60 .* day=27 part=0 .*cur=None .*"Die"',
        r'CLICK 883,451 → Some\("die:submit"\)',
        r'TRACE f=\d+ .* day=27 part=0 .*"PillPuron_Horror"',
        r'TRACE f=\d+ .* day=27 part=0 .*"Darkness"',
        r'CUE fx Close\("Darkness"\)',
        r"CUE finish Scenario_horror_day3_day_AfterSine ",
        r'TRACE f=540 .* day=27 part=2 .*bank=true .*"Bank"',
        r"TRACE bank skip by click Some\(\(500\.0, 340\.0\)\) f=540$",
        re.escape(initial),
        r"LIVE haishin_horror_day3 .* delay=\d+$",
        r'TRACE f=600 .* day=27 part=2 .*bank=false .*"Broadcast"',
        r"CUE skip haishin_horror_day3 f=600 at=\d+ remaining=[1-9]\d*$",
        r"CUE cast finished haishin_horror_day3 ",
        r"CUE cast exit ",
        r"CUE quicksave blocked f=798 .* horror_pending=true$",
        r"CUE DieOut labels=40 next=TimePassing1 ",
        r"CUE finish TimePassing1 ",
        r"CUE finish DayPassing ",
        r"TRACE f=1200 .* day=28 part=0 ",
    )
    remaining = iter(trace)
    for pattern in sequence:
        if not any(re.match(pattern, line) for line in remaining):
            errors.append(f"Missing in sequence: {pattern}")
            break
    if errors:
        summary = [
            line
            for line in trace
            if line.startswith(
                (
                    "CLICK ",
                    "TRACE bank ",
                    "CUE finish ",
                    "CUE skip ",
                    "CUE quicksave ",
                    "CUE cast ",
                    "CUE DieOut ",
                    "TEN CLIP ",
                    "LIVE ",
                )
            )
            or re.match(r"TRACE f=(60|540|600|780|810|1200) ", line)
        ]
        raise SystemExit("\n".join(errors + summary))


def verify_reload(lines, work, original):
    trace = "\n".join(lines)
    marker = "CUE quicksave blocked f=798 "
    before, blocked, after = trace.partition(marker)
    if (
        not blocked
        or "CUE cast exit " not in before
        or "horror_pending=true" not in after.splitlines()[0]
        or "CUE DieOut " in trace
        or "CUE finish TimePassing1 " in trace
        or "CUE finish DayPassing " in trace
        or "day=28 " in trace
        or (work / "saves/Data3_Day28.json").exists()
        or (work / "save.json").read_bytes() != original
    ):
        raise SystemExit("F9 failed to cancel the pending transition or preserve the old save")
    for frame in (900, 1200):
        if not re.search(
            rf'^TRACE f={frame} .* day=27 part=0 .*shader=\[\] cur=None wins=\["Webcam", "Die"\]',
            after,
            re.M,
        ):
            raise SystemExit(f"Expected the original day 27 prompt after reload at frame {frame}")


def check():
    root = Path(__file__).resolve().parents[3]
    binary = root / "target/release/desktop"
    if not binary.is_file() or not (root / "assets").is_dir():
        raise SystemExit("Local assets and a release desktop binary are required")
    with tempfile.TemporaryDirectory(prefix="day27-") as tmp:
        seed, work, reload = (Path(tmp) / name for name in ("seed", "replay", "reload"))
        for directory in (seed, work, reload):
            directory.mkdir()
            (directory / "assets").symlink_to(root / "assets", target_is_directory=True)
        check_horror_quick.replay(binary, seed, ["f5"], 16)
        original = old_save((seed / "save.json").read_bytes())
        (work / "save.json").write_bytes(original)
        actions = {
            0: "f9",
            6: "hover:1x1",
            60: "at:883x451",
            540: "at:500x340",
            600: "click:live:skip",
            798: "f5",
        }
        steps = [actions.get(frame, "") for frame in range(0, 799, 6)]
        lines = check_horror_quick.replay(binary, work, steps, 1200)
        verify(lines, work, original)
        print(
            "Day 27: F9 → Die → AfterSine → BANK → skipped broadcast → "
            "40 labels → day 28 morning; quicksave unchanged",
            flush=True,
        )
        (reload / "save.json").write_bytes(original)
        lines = check_horror_quick.replay(binary, reload, steps + ["f9"], 1200)
        verify_reload(lines, reload, original)
        print("F9 during the post-stream wait restored Die and cancelled the pending day change")


if __name__ == "__main__":
    check()

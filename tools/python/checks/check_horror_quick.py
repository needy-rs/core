import json
import os
from pathlib import Path
import subprocess
import tempfile


def replay(binary, work, steps, frame):
    shot = work / f"frame{frame}.png"
    env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
    env.update(
        NEEDY_NOBOOT="1",
        NEEDY_DAY="29",
        NEEDY_PART="0",
        NEEDY_TRACE="1",
        NEEDY_SCRIPT_POINTER_ONLY="1",
        NEEDY_CURSOR_AT="1x1",
        NEEDY_CUE_LOG="1",
        NEEDY_DEBUG_HITS="1",
        NEEDY_SCRIPT=",".join(steps),
        NEEDY_SHOT=str(shot),
        NEEDY_SHOT_FRAME=str(frame),
    )
    run = subprocess.run([binary], cwd=work, env=env, timeout=90, stderr=subprocess.PIPE, text=True)
    lines = [line for line in run.stderr.splitlines() if not line.startswith("HIT ")]
    if run.returncode or not shot.is_file() or not (work / "save.json").is_file():
        raise RuntimeError(f"Capture failed, exit {run.returncode}\n" + "\n".join(lines[-15:]))
    return lines


def check_day(binary, work, seed, day):
    event = f"Scenario_horror_day{day - 24}_day"
    app, suffix = ("Die", "AfterSine") if day == 27 else ("Hakkyo", "hakkyoed")
    save = json.loads(seed)
    save["quick_slot"] = 3
    save["flags"]["is_horror"] = True
    save["flags"].pop("now_ending_name", None)
    save["events_history"] = [event]
    save["desktop_history"]["jine"] = [[True, f"\x01day:{day}"]]
    for status in save["statuses"]:
        if status["name"] in ("DayIndex", "DayPart"):
            status["current"] = day if status["name"] == "DayIndex" else 0
    path = work / "save.json"
    original = json.dumps(save).encode()
    path.write_bytes(original)
    steps = ["f9", "", "", "", "", "f5", "", "", "", "", "at:883x451"]
    if day == 28:
        steps[6] = "at:346x977"
    lines = replay(binary, work, steps, 94)
    errors = []
    if path.read_bytes() != original:
        errors.append("F5 overwrote the quicksave")
    trace = [line for line in lines if line.startswith(("TRACE ", "CLICK ", "CUE "))]
    morning = f" day={day} part=0 "
    for frame in (30, 60):
        line = next((s for s in trace if s.startswith(f"TRACE f={frame} ")), "")
        if morning not in line or "cur=None" not in line or '"Webcam"' not in line:
            errors.append(f"frame {frame}: missing idle morning after basic windows reset")
        expected = day == 27 or frame == 60
        if (f'"{app}"' in line) != expected:
            errors.append(f"frame {frame}: expected {app} {'open' if expected else 'closed'}")
    if day == 28 and "CLICK 346,977 → None" not in trace:
        errors.append("missing Hakkyo shortcut click")
    click = f'CLICK 883,451 → Some("{app.lower()}:submit")'
    if click not in trace:
        errors.append(f"missing {app} submit click")
    elif not any(f'cur=Some(("{event}_{suffix}",' in s for s in trace[trace.index(click) + 1 :]):
        errors.append(f"click did not start {event}_{suffix}")
    if errors:
        print(f"Day {day}: {'; '.join(errors)}\n" + "\n".join(trace))
    else:
        print(
            f"Day {day}: F9 restored {app}, F5 preserved save.json, click started {event}_{suffix}"
        )
    return errors


def check():
    root = Path(__file__).resolve().parents[3]
    binary = root / "target/release/desktop"
    if not binary.is_file() or not (root / "assets").is_dir():
        raise SystemExit("Local assets and a release desktop binary are required")
    failures = []
    with tempfile.TemporaryDirectory(prefix="horror-quick-") as tmp:
        for day in (29, 27, 28):
            work = Path(tmp) / str(day)
            work.mkdir()
            (work / "assets").symlink_to(root / "assets", target_is_directory=True)
            if day == 29:
                replay(binary, work, ["f5"], 16)
                seed = (work / "save.json").read_bytes()
            else:
                failures.extend(check_day(binary, work, seed, day))
    if failures:
        raise SystemExit(f"{len(failures)} horror quickload checks failed")


if __name__ == "__main__":
    check()

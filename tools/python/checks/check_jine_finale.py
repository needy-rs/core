import json
from pathlib import Path
import re
import tempfile

from check_horror_quick import replay


def check():
    root = Path(__file__).resolve().parents[3]
    binary = root / "target/release/desktop"
    with tempfile.TemporaryDirectory(prefix="jine-finale-") as tmp:
        work = Path(tmp)
        (work / "assets").symlink_to(root / "assets", target_is_directory=True)
        replay(binary, work, ["f5"], 16)
        path = work / "save.json"
        save = json.loads(path.read_bytes())
        save["midokumushi"] = 4
        for stat in save["statuses"]:
            if stat["name"] == "DayIndex":
                stat["current"] = 4
        save["notifications"] = {
            "list": [{"app": "Jine", "id": 1, "kind": {"App": "Jine"}, "text": "unread"}],
            "next_id": 2,
            "clear_event_queue": False,
        }
        original = json.dumps(save).encode()
        path.write_bytes(original)
        steps = [
            "f9",
            "",
            "",
            "",
            "open:GoOut",
            "",
            "click:OdekakeHospital",
            "",
            "click:timepass:ok",
        ]
        for skip in (True, False):
            clicks = ["at:40x40"] * (110 if skip else 6)
            lines = replay(binary, work, steps + clicks, 720 if skip else 1300)
            verify(lines, skip)
            if path.read_bytes() != original:
                raise SystemExit("The prepared quicksave changed")


def verify(lines, skip):
    traces = [
        line
        for line in lines
        if line.startswith(("TRACE f=", "UNREAD ", "ACTION post ", "GOOUT back "))
    ]
    penalties = [line for line in traces if line.startswith("UNREAD count=5 ")]
    dialogs = [line for line in traces if '"EndingDialog"' in line]
    if len(penalties) != 1 or not dialogs:
        raise SystemExit("\n".join(traces))
    start = int(re.search(r"at=(\d+)", penalties[0])[1])
    end = float(re.search(r" t=([\d.]+)", dialogs[0])[1]) * 1000
    sequence = lines[lines.index(penalties[0]) : lines.index(dialogs[0])]
    departures = [line for line in sequence if line.startswith('CUE fx Anim("stream_ame_out')]
    timing = 0 <= end - start < 4400 if skip else end - start >= 8750
    if not timing or len(departures) != 1 or "day=4 part=0 " not in dialogs[-1]:
        raise SystemExit("\n".join(traces + departures))
    print(
        f"Prepared day 4: fifth ignored JINE message to dialog in about {end - start:.0f} ms, "
        f"skip={skip}"
    )


if __name__ == "__main__":
    check()

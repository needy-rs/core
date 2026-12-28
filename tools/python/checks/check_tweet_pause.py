import os
from pathlib import Path
import re
import tempfile

from check_ideon import capture


def check():
    root = Path(__file__).resolve().parents[3]
    binary = root / os.environ.get("CARGO_TARGET_DIR", "target") / "release/desktop"
    for event, tweet, skip in [
        ("Event_jinsei0", "Tweet287", False),
        ("Event_hukkatu", "Event_hukkatu_001", True),
    ]:
        with tempfile.TemporaryDirectory(prefix="tweet-pause-") as tmp:
            work = Path(tmp)
            (work / "assets").symlink_to(root / "assets", target_is_directory=True)
            capture(
                binary,
                work,
                "pause",
                360,
                NEEDY_NOBOOT="1",
                NEEDY_DAY="4",
                NEEDY_PART="0",
                NEEDY_EVENT=event,
                NEEDY_CUE_LOG="1",
                NEEDY_SCRIPT_POINTER_ONLY="1",
                NEEDY_CURSOR_AT="1x1",
                NEEDY_SCRIPT=",,,,at:40x40" if skip else "",
            )
            log = (work / "pause.log").read_text()
            start = re.findall(rf"CUE tweet pause {event} at=(\d+) due=(\d+)", log)
            end = re.findall(rf"CUE finish {event} at=(\d+)", log)
            marker = f'CUE fx Tweet("{tweet}")'
            if len(start) != 1 or len(end) != 1 or log.count(marker) != 1:
                raise SystemExit(log)
            at, due = map(int, start[0])
            elapsed = int(end[0]) - at
            if (
                due - at != 4400
                or elapsed <= 0
                or (elapsed < 4400) != skip
                or log.index(marker) > log.index(f"CUE finish {event} ")
            ):
                raise SystemExit(log)
            print(f"{event}: one post, skip={skip}, elapsed={elapsed} ms")


if __name__ == "__main__":
    check()

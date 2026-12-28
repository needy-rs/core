import os
from pathlib import Path
import re
import tempfile

from check_ideon import capture


def check():
    root = Path(__file__).resolve().parents[3]
    binary = root / os.environ.get("CARGO_TARGET_DIR", "target") / "release/desktop"
    with tempfile.TemporaryDirectory(prefix="nade-") as tmp:
        work = Path(tmp)
        (work / "assets").symlink_to(root / "assets", target_is_directory=True)
        for skip, love, expected in [(False, 40, 44), (True, 80, 86)]:
            steps = ["open:Asobu", "", "click:PlayIchatuku"]
            steps += ["at:40x40"] if skip else [""] * 16
            steps += ["", "click:ame:nade"] * 3
            steps += ["adv", "adv", "pick:0", "click:chipget:next"] * 45
            capture(
                binary,
                work,
                "nade",
                1320,
                NEEDY_NOBOOT="1",
                NEEDY_DAY="4",
                NEEDY_PART="0",
                NEEDY_SCRIPT_POINTER_ONLY="1",
                NEEDY_CURSOR_AT="1x1",
                NEEDY_AUDIO_LOG="1",
                NEEDY_STAT=f"Love:{love}",
                NEEDY_TRACE="1",
                NEEDY_CUE_LOG="1",
                NEEDY_SCRIPT=",".join(steps),
            )
            log = (work / "nade.log").read_text()
            ready = re.search(r"NADE ready (\w+) at=(\d+) due=(\d+)", log)
            if not ready or (int(ready[2]) < int(ready[3])) != skip:
                raise SystemExit(f"Unexpected prompt timing: {ready}")
            offset = ready.end()
            for marker in [
                "NADE third ",
                "AUDIO se SE_renewal ",
                f"NADE done {ready[1]} queue 0 love={expected} ",
                "ACTION time ",
            ]:
                index = log.find(marker, offset)
                if index < 0 or log.count(marker) != 1:
                    raise SystemExit(
                        f"Expected once in sequence: {marker}\n"
                        + "\n".join(
                            line
                            for line in log.splitlines()
                            if line.startswith(("NADE ", "POKE ", "ACTION ", "AUDIO se "))
                        )
                    )
                offset = index + len(marker)
            print(
                f"{ready[1]}: skip={skip}, three pats, Love {love} to {expected}, one time notice"
            )


if __name__ == "__main__":
    check()

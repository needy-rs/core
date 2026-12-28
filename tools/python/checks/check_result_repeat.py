import json
import os
from pathlib import Path
import re
import tempfile

from check_ideon import capture


def check():
    root = Path(__file__).resolve().parents[3]
    binary = root / os.environ.get("CARGO_TARGET_DIR", "target") / "release/desktop"
    with tempfile.TemporaryDirectory(prefix="result-repeat-") as tmp:
        work = Path(tmp)
        (work / "assets").symlink_to(root / "assets", target_is_directory=True)
        options = dict(
            NEEDY_NOBOOT="1",
            NEEDY_DAY="4",
            NEEDY_PART="0",
            NEEDY_TRACE="1",
            NEEDY_CUE_LOG="1",
            NEEDY_AUDIO_LOG="1",
            NEEDY_SCRIPT_POINTER_ONLY="1",
            NEEDY_CURSOR_AT="1x1",
        )
        capture(binary, work, "seed", 40, NEEDY_SCRIPT="f5", **options)
        path = work / "save.json"
        save = json.loads(path.read_text())
        save.update(
            tweet_queue=[["Tweet180", True]] * 2,
            tweet_days=[4, 4],
            tweet_engagement=[dict(rt=i, fav=i * 2, replies=[]) for i in [3, 10]],
        )
        original = json.dumps(save).encode()
        path.write_bytes(original)
        steps = (
            ["f9", "", "", "open:Result"]
            + [""] * 5
            + ["click:win:min:Result"]
            + [""] * 72
            + ["open:Result"]
        )
        capture(binary, work, "repeat", 630, NEEDY_SCRIPT=",".join(steps), **options)
        log = (work / "repeat.log").read_text()
        posts = re.findall(
            r"POKE Result spawn Tweet180 omote=true f=(\d+) t=([\d.]+) show=([\d.]+)", log
        )
        if (
            len(posts) != 2
            or log.count("AUDIO se SE_tweet_load ") != 2
            or path.read_bytes() != original
        ):
            raise SystemExit(log)
        first, second = posts
        if (
            not 54 < int(first[0]) < int(second[0]) < 492
            or float(second[1]) - float(first[1]) < float(first[2]) + 1.08
            or not re.search(r"TRACE f=630 .*tl=2 ", log)
            or "AUDIO se SE_pirodown " not in log
        ):
            raise SystemExit(log)
        print(
            "Repeated Tweet180: two publications while minimized, "
            f"two sounds, no replay after restore: {posts}"
        )


if __name__ == "__main__":
    check()

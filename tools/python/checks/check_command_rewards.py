import os
from pathlib import Path
import tempfile

from check_ideon import capture


def verify(log):
    frames = [line for line in log.splitlines() if line.startswith("TRACE f=")]
    markers = (
        "ACTION post InternetYoutube ",
        "ACTION done ",
        "RESULT reading ",
        "RESULT finished ",
        "TIP show_tutorial ",
        "AUDIO se SE_renewal ",
        "TIP hide (status reveal complete)",
        "ACTION time ",
    )
    evidence = [
        line
        for line in log.splitlines()
        if line.startswith(
            (
                "ACTION ",
                "RESULT ",
                "POKE Result ",
                "TIP ",
                "UNREAD ",
                "AUDIO se SE_renewal ",
                "CUE say ",
                "CUE finish ",
            )
        )
    ]
    print("\n".join(frames[:1] + evidence + frames[-1:]))
    if (
        not frames
        or "day=2 part=0 " not in frames[0]
        or "jine=0 " not in frames[0]
        or not frames[0].endswith("notif=0")
    ):
        raise SystemExit("Expected day 2 morning with empty JINE and no notifications")
    if "UNREAD count=" in log or "Tweet_Midokumushi" in log:
        raise SystemExit("Unexpected unread penalty")
    offset = 0
    for marker in markers:
        index = log.find(marker, offset)
        if index < 0 or log.count(marker) != 1:
            raise SystemExit(f"Expected once in sequence: {marker}")
        offset = index + len(marker)
    if "day=2 part=0 " not in frames[-1] or frames[-1].endswith("notif=0"):
        raise SystemExit("Expected pending notifications on day 2 morning")


def check():
    root = Path(__file__).resolve().parents[3]
    binary = root / os.environ.get("CARGO_TARGET_DIR", "target") / "release/desktop"
    with tempfile.TemporaryDirectory(prefix="command-rewards-") as tmp:
        work = Path(tmp)
        (work / "assets").symlink_to(root / "assets", target_is_directory=True)
        steps = [""] * 6 + ["open:Internet", "", "click:InternetYoutube"]
        steps += ["adv", "adv", "pick:0", "click:chipget:next"] * 65
        capture(
            binary,
            work,
            "command",
            1680,
            NEEDY_NOBOOT="1",
            NEEDY_DAY="2",
            NEEDY_PART="0",
            NEEDY_SCRIPT_POINTER_ONLY="1",
            NEEDY_CURSOR_AT="1x1",
            NEEDY_AUDIO_LOG="1",
            NEEDY_TIP_LOG="1",
            NEEDY_TRACE="1",
            NEEDY_CUE_LOG="1",
            NEEDY_SCRIPT=",".join(steps),
        )
        verify((work / "command.log").read_text())


if __name__ == "__main__":
    check()

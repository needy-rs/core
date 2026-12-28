import os
from pathlib import Path
import subprocess
import tempfile


def check():
    root = Path(__file__).resolve().parents[3]
    binary = root / "target/release/desktop"
    assets = root / "assets"
    if not binary.is_file() or not assets.is_dir():
        raise SystemExit("Local assets and target/release/desktop are required")

    nope = "at:952x101"
    like = "at:1162x101"
    steps = [""] * 5 + ["open:Dinder"] + [""] * 5
    steps += [nope, nope] + [""] * 17 + [nope, nope, like, nope, like]
    with tempfile.TemporaryDirectory(prefix="dinder-") as directory:
        work = Path(directory).resolve()
        (work / "assets").symlink_to(assets, target_is_directory=True)
        shot = work / "match.png"
        env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
        env.update(
            NEEDY_NOBOOT="1",
            NEEDY_DAY="10",
            NEEDY_PART="0",
            NEEDY_CURSOR_AT="1x1",
            NEEDY_SCRIPT=",".join(steps),
            NEEDY_DEBUG_HITS="1",
            NEEDY_CUE_LOG="1",
            NEEDY_SHOT=str(shot),
            NEEDY_SHOT_FRAME=str(len(steps) * 6 + 24),
        )
        run = subprocess.run(
            [binary], cwd=work, env=env, stderr=subprocess.PIPE, text=True, timeout=90
        )
        if run.returncode or not shot.is_file():
            raise SystemExit(f"Dinder capture failed ({run.returncode}): {run.stderr[-1500:]}")

    swipe = [
        'CLICK 952,101 → Some("dinder:nope")',
        'CUE fx Se("SE_kuraiSelect")',
        "CLICK 952,101 → None",
    ]
    expected = swipe * 2 + [
        'CLICK 1162,101 → Some("InternetDeai")',
        "ACTION post InternetDeai2",
        'CUE fx Anim("stream_ame_out_a")',
        "CLICK 952,101 → None",
        "CLICK 1162,101 → None",
    ]
    events = []
    buttons = []
    for line in run.stderr.splitlines():
        if line.startswith("  window r=") and "win:grab:Dinder" in line:
            buttons.append(("dinder:nope" in line, "InternetDeai" in line))
        elif line.startswith("ACTION post InternetDeai"):
            events.append(line.partition(" due=")[0])
        elif line.startswith(
            ("CLICK ", 'CUE fx Se("SE_kuraiSelect")', 'CUE fx Anim("stream_ame_out_a")')
        ):
            events.append(line)
    ready, moving, chosen = (True, True), (False, True), (False, False)
    if buttons != [ready, moving, ready, moving, moving, chosen, chosen]:
        raise SystemExit(f"Unexpected Dinder (Nope, Like) hit availability: {buttons}")
    if events != expected:
        raise SystemExit(
            f"Unexpected Dinder order (script clicks every six frames):\n"
            f"expected {expected}\nobserved {events}"
        )
    print(
        "Day 10: two swipes, both repeat clicks blocked, Like during swipe, "
        "both buttons inactive after acceptance"
    )


if __name__ == "__main__":
    check()

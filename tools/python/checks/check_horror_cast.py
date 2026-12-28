import os
from pathlib import Path
import re
import subprocess
import tempfile


def capture(day):
    root = Path(__file__).resolve().parents[3]
    binary = root / "target/release/desktop"
    if not binary.is_file() or not (root / "assets").is_dir():
        raise SystemExit("Local assets and a release desktop binary are required")
    with tempfile.TemporaryDirectory(prefix="horror-cast-") as directory:
        work = Path(directory)
        (work / "assets").symlink_to(root / "assets", target_is_directory=True)
        (work / "settings.json").write_text('{"haishin_speed":2,"language":"En"}')
        shot = work / "cast.png"
        env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
        env.update(
            NEEDY_NOBOOT="1",
            NEEDY_NOBASIC="1",
            NEEDY_HORROR="1",
            NEEDY_DAY=str(24 + day),
            NEEDY_PART="2",
            NEEDY_STREAM=f"haishin_horror_day{day}",
            NEEDY_SCRIPT_POINTER_ONLY="1",
            NEEDY_CURSOR_AT="1x1",
            NEEDY_SCRIPT="hover:1x1" + "," * 10 + "click:live:skip",
            NEEDY_CUE_LOG="1",
            NEEDY_TRACE="1",
            NEEDY_AUDIO_LOG="1",
            NEEDY_SHOT=str(shot),
            NEEDY_SHOT_FRAME="600" if day == 3 else "240",
        )
        run = subprocess.run(
            [binary], cwd=work, env=env, stderr=subprocess.PIPE, text=True, timeout=180
        )
        if (
            run.returncode
            or not shot.is_file()
            or not shot.read_bytes().startswith(b"\x89PNG\r\n\x1a\n")
        ):
            raise SystemExit(f"Capture failed, exit {run.returncode}\n{run.stderr[-3000:]}")
        return run.stderr


def verify(day, log):
    errors = []
    shader = "horror" if day == 3 else "Yugami"
    live, end, cleanup = log.partition(f"CUE cast finished haishin_horror_day{day} at=")
    if "AUDIO se SE_endHaishin " in log:
        errors.append("unexpected ordinary end sound")
    weight = "0.13" if day == 3 else "0.3"
    if not re.match(rf"\d+ weight={re.escape(weight)} black=true\n", cleanup):
        errors.append("missing black panel or wrong playback weight")
    exits = re.findall(r"^CUE cast exit at=(\d+) shader=(.*?) weight=(\S+)$", cleanup, re.M)
    expected = ('["horror"]', "0.13") if day == 3 else ("[]", "1")
    if len(exits) != 1 or exits[0][1:] != expected:
        errors.append(f"wrong post-reset state: {exits}")
    cues = re.findall(
        rf"^LIVE haishin_horror_day{day} speed=2 at=(\d+) typing=\d+ delay=(\d+)$", live, re.M
    )
    skips = re.findall(
        rf"^CUE skip haishin_horror_day{day} f=60 at=\d+ remaining=[1-9]\d*$", live, re.M
    )
    if not end or not cues or "LIVE " in cleanup or len(skips) != 1:
        errors.append("missing skipped broadcast or final cue")
    rows = [
        line for line in live.splitlines() if line.startswith("TRACE f=") and '"Broadcast"' in line
    ]
    if not rows or any(f'shader=["{shader}"]' not in line for line in rows):
        errors.append(f"expected {shader} during playback: {rows[:1]}")
    if day == 3:
        before, marker, after = cleanup.partition("CUE finish TimePassing1 at=")
        if not marker or marker in after or "day=28 part=0 " not in after:
            errors.append("expected one TimePassing1 followed by day 28 morning")
        else:
            labels = re.findall(r"^CUE DieOut labels=40 next=TimePassing1 at=(\d+)$", before, re.M)
            if len(labels) != 1 or not exits or int(labels[0]) - int(exits[0][0]) < 3000:
                errors.append(f"missing or premature DieOut completion: {labels}")
            closed = [
                line
                for line in before.splitlines()
                if line.startswith("TRACE f=") and '"Broadcast"' not in line
            ]
            if not closed or any(
                "day=27 part=2 " not in line or 'shader=["horror"]' not in line for line in closed
            ):
                errors.append(f"expected horror after exit before TimePassing1: {closed[:1]}")
            if cues and end and exits:
                if int(exits[0][0]) - int(cleanup.split()[0]) < 2200:
                    errors.append("Premature cleanup before the end of the 2200 ms wait")
                elapsed = int(after.split()[0]) - int(cues[-1][0])
                card_ms = 2200
                die_out_ms = 40 * 20
                middle_ms = 2200
                if elapsed < card_ms + die_out_ms + middle_ms:
                    errors.append(
                        f"TimePassing1 after {elapsed} ms from final cue; "
                        "expected 2200 ms card + 3000 ms exit"
                    )
                else:
                    print(
                        f"Day 3: {elapsed} ms from final cue to TimePassing1, "
                        f"{len(closed)} post-exit samples"
                    )
    if not errors:
        print(f"Day {day}: {shader} in {len(rows)} playback samples")
    return [f"Day {day}: {error}" for error in errors]


if __name__ == "__main__":
    failures = [error for day in (3, 4) for error in verify(day, capture(day))]
    if failures:
        raise SystemExit("\n".join(failures))

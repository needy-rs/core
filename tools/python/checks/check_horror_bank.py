import os
from pathlib import Path
import re
import subprocess
import tempfile


def capture(day):
    root = Path(__file__).resolve().parents[3]
    binary = root / "target/release/desktop"
    assets = root / "assets"
    if not binary.is_file() or not assets.is_dir():
        raise SystemExit("Local assets and a release desktop binary are required")
    with tempfile.TemporaryDirectory(prefix=f"horror-bank-{day}-") as directory:
        work = Path(directory)
        (work / "assets").symlink_to(assets, target_is_directory=True)
        shot = work / "broadcast.png"
        env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
        env.update(
            NEEDY_NOBOOT="1",
            NEEDY_NOBASIC="1",
            NEEDY_HORROR="1",
            NEEDY_DAY=str(day),
            NEEDY_PART="2",
            NEEDY_EVENT="Action_HaishinStart",
            NEEDY_SCRIPT="hover:1x1,,,,,at:500x340",
            NEEDY_CUE_LOG="1",
            NEEDY_TRACE="1",
            NEEDY_SHOT=str(shot),
            NEEDY_SHOT_FRAME="60",
        )
        run = subprocess.run(
            [binary], cwd=work, env=env, stderr=subprocess.PIPE, text=True, timeout=90
        )
        if (
            run.returncode
            or not shot.is_file()
            or not shot.read_bytes().startswith(b"\x89PNG\r\n\x1a\n")
        ):
            raise SystemExit(
                f"Day {day}: capture failed, exit {run.returncode}\n{run.stderr[-3000:]}"
            )
        return run.stderr


def verify(day, log):
    scenario = f"haishin_horror_day{day - 24}"
    clip = "stream_cho_bad" if day == 27 else "stream_cho_kashikoma"
    state = f"day={day} part=2 alpha=None lvl=0 "
    before, skip, after = log.partition("TRACE bank skip by click Some((500.0, 340.0)) f=30\n")
    bank = rf'^TRACE f=30 .* {state}.*bank=true .*wins=\["Bank"\] '
    broadcast = rf'^TRACE f=60 .* {state}.*bank=false .*wins=\["Broadcast"\] '
    initial = f"TEN CLIP {clip} (event haishin {scenario})"
    cues = re.findall(r"^LIVE (\S+) speed=\d+ at=\d+ typing=\d+ delay=\d+$", log, re.M)
    if not skip or log.count("TRACE bank ") != 1 or not re.search(bank, before, re.M):
        raise SystemExit(f"Day {day}: expected BANK and one click skip\n{log[-3000:]}")
    opened = re.search(broadcast, after, re.M)
    playback = (
        [
            line
            for line in after[: opened.start()].splitlines()
            if line.startswith(("TEN CLIP ", "LIVE "))
        ]
        if opened
        else []
    )
    if (
        not playback
        or playback[0] != initial
        or set(cues) != {scenario}
        or not any(line.startswith(f"LIVE {scenario} ") for line in playback)
        or "TEN CLIP " in before
        or "LIVE " in before
        or log.count("(event haishin ") != 1
    ):
        raise SystemExit(f"Day {day}: expected {initial} then LIVE and Broadcast\n{log[-3000:]}")
    note = " (standalone: no inherited KowaiInternet ending name)" if day == 27 else ""
    print(f"Day {day}: BANK click -> {scenario}, {clip}, {len(cues)} live cues{note}")


if __name__ == "__main__":
    for day in (25, 26, 27):
        verify(day, capture(day))

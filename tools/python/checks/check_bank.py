import os
from pathlib import Path
import re
import subprocess
import tempfile
from threading import Timer
from time import monotonic


def capture(binary, work, early=False):
    env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
    env.update(
        NEEDY_NOBOOT="1",
        NEEDY_DAY="5",
        NEEDY_PART="2",
        NEEDY_TRACE="1",
        NEEDY_AUDIO_LOG="1",
        NEEDY_CUE_LOG="1",
        NEEDY_SCRIPT="open:NetaChoose,click:chip:Zatudan,click:haishin_start",
    )
    if early:
        env["NEEDY_SCRIPT"] += ",at:500x340"
        env.update(
            NEEDY_SHOT=str(work / "early.png"),
            NEEDY_SHOT_FRAME="180",
            NEEDY_SCRIPT_POINTER_ONLY="1",
            NEEDY_CURSOR_AT="1x1",
        )
    events = []
    with subprocess.Popen(
        [binary],
        cwd=work,
        env=env,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
        errors="replace",
    ) as process:
        deadline = Timer(60, process.kill)
        deadline.start()
        try:
            for line in process.stderr:
                events.append((monotonic(), line.rstrip()))
                if line.startswith(
                    "AUDIO decoded bgm BGM_mainloop_kenjo" if early else "AUDIO se SE_piporo "
                ):
                    return events
            raise SystemExit(
                "Desktop exited or timed out before broadcast audio:\n"
                + "\n".join(line for _, line in events[-12:])
            )
        finally:
            deadline.cancel()
            process.kill()


def verify(events):
    cues = [
        (t, line)
        for t, line in events
        if line.startswith(
            (
                "AUDIO bgm ",
                "AUDIO stop bgm ",
                "AUDIO decoded bgm ",
                "AUDIO se SE_piporo ",
                "TRACE bank ",
                "LIVE ",
                "AUDIO stop-all",
            )
        )
    ]
    expected = [
        r"AUDIO bgm BANK_bank vol ([0-9.]+) loop false",
        r"AUDIO decoded bgm BANK_bank",
        r"TRACE bank close f=\d+ t=([0-9.]+) t0=([0-9.]+) dur=15\.35",
        r"LIVE Netatip_Zatudan_Level1 speed=\d+ at=(\d+) .*",
        r"AUDIO stop bgm BANK_bank",
        r"AUDIO bgm BGM_mainloop_kenjo vol ([0-9.]+) loop true",
        r"AUDIO decoded bgm BGM_mainloop_kenjo",
        r"AUDIO se SE_piporo vol ([0-9.]+) loop false",
    ]
    matches = [re.fullmatch(pattern, line) for pattern, (_, line) in zip(expected, cues)]
    if len(cues) != len(expected) or not all(matches):
        raise SystemExit("Unexpected BANK transition:\n" + "\n".join(line for _, line in cues))
    close, opened = map(float, matches[2].groups())
    live = int(matches[3][1]) / 1000
    bank, decoded, closing, _, stop, cast, ready, piporo = [t for t, _ in cues]
    print(f"Game clock: BANK {opened:.2f}–{close:.2f}s, first live cue {live:.3f}s")
    print(
        f"Stderr relative to BANK request: decode {decoded - bank:.3f}s, "
        f"close {closing - bank:.3f}s, "
        f"stop {stop - bank:.3f}s, broadcast {cast - bank:.3f}s, piporo {piporo - bank:.3f}s, "
        f"broadcast decode {ready - bank:.3f}s"
    )
    print(f"Request gains: BANK {matches[0][1]}, broadcast {matches[5][1]}, piporo {matches[7][1]}")
    if not 15.34 <= close - opened <= 15.50 or abs(live - close) > 0.01:
        raise SystemExit("Unexpected BANK duration or first live cue time")
    if abs(closing - bank - 15) > 0.15 or piporo - closing > 0.15:
        raise SystemExit("Unexpected request timing or desktop stall (>150 ms tolerance)")


def verify_early(events):
    lines = [line for _, line in events]
    order = [
        "TRACE bank skip by click ",
        "AUDIO bgm BANK_bank ",
        "BANK skipped elapsed=",
        "LIVE Netatip_Zatudan_Level1 ",
        "AUDIO stop bgm BANK_bank",
        "AUDIO bgm BGM_mainloop_kenjo ",
    ]
    indices = []
    for prefix in order:
        hits = [i for i, line in enumerate(lines) if line.startswith(prefix)]
        if len(hits) != 1:
            raise SystemExit(f"Expected once: {prefix}\n" + "\n".join(lines[-40:]))
        indices.append(hits[0])
    elapsed = float(lines[indices[2]].split("=")[-1])
    if indices != sorted(indices) or not 0.35 <= elapsed < 0.5:
        raise SystemExit(f"Unexpected BANK skip: {indices}, {elapsed}")
    print(f"Early click: BANK requested once and stopped after {elapsed:.3f}s of intro")


def check():
    root = Path(__file__).resolve().parents[3]
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    binary = root / target / "release" / ("desktop.exe" if os.name == "nt" else "desktop")
    assets = root / "assets"
    if not assets.is_dir() or not binary.is_file():
        raise SystemExit("Local assets and a release desktop binary are required")
    with tempfile.TemporaryDirectory(prefix="bank-") as directory:
        work = Path(directory)
        (work / "assets").symlink_to(assets, target_is_directory=True)
        verify_early(capture(binary, work, early=True))
        verify(capture(binary, work))


if __name__ == "__main__":
    check()

import json
import os
from pathlib import Path
import re
import subprocess
import tempfile


def check_trace(log):
    durations = re.findall(r"^CUE Kyouso picture elapsed=(\d+) click=false$", log, re.M)
    if len(durations) != 1 or int(durations[0]) < 26400:
        raise SystemExit(f"Expected one automatic picture timeout after 26400 ms: {durations}")
    live = "LIVE Ending_kyouso_haishin "
    if live not in log or "day=30 part=0 " not in log.split(live, 1)[0]:
        raise SystemExit("Missing day 30 Kyouso broadcast")
    cast = False
    reset_time = None
    photo_frame = None
    picture_time = None
    dialog_frame = None
    for line in log.splitlines():
        if line.startswith("PHOTO "):
            _, frame, width, height = line.split()
            if float(width) >= 1440 and float(height) == 1030:
                photo_frame = int(frame)
            continue
        match = re.match(r"TRACE f=(\d+) t=([\d.]+) .* wins=(\[.*?\]) ", line)
        if not match:
            continue
        frame, time, windows = match.groups()
        wins = json.loads(windows)
        if "EndingDialog" in wins:
            if (
                picture_time is None
                or photo_frame is None
                or wins[-2:] != ["ImageViewer", "EndingDialog"]
            ):
                raise SystemExit(f"Premature or misplaced dialog: {line}")
            if dialog_frame is None:
                elapsed = float(time) - picture_time
                if elapsed < 25.8:
                    raise SystemExit(f"Picture timeout too short: {elapsed:.1f}s")
                dialog_frame = int(frame)
        elif dialog_frame is not None:
            raise SystemExit(f"Dialog disappeared: {line}")
        elif "ImageViewer" in wins:
            if (
                reset_time is None
                or wins[-1] != "ImageViewer"
                or "Broadcast" in wins
                or "shader=[]" not in line
            ):
                raise SystemExit(f"Unexpected picture window: {line}")
            if picture_time is None:
                picture_time = float(time)
                if picture_time - reset_time < 1.6:
                    raise SystemExit("Missing second wait after shader reset")
        elif picture_time is not None:
            raise SystemExit(f"Viewer disappeared: {line}")
        elif "Broadcast" in wins:
            if 'shader=["Kakusei"]' in line and reset_time is None:
                cast = True
            elif "shader=[]" in line and cast:
                if reset_time is None:
                    reset_time = float(time)
            else:
                raise SystemExit(f"Unexpected Kyouso shader: {line}")
    if dialog_frame is None or photo_frame <= dialog_frame:
        raise SystemExit("Missing maximized Kyouso photo behind dialog")
    print(
        f"Kakusei broadcast, picture for {durations[0]} ms, "
        f"dialog over maximized photo at frame {photo_frame}"
    )


def check():
    root = Path(__file__).resolve().parents[3]
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    binary = root / target / "release" / ("desktop.exe" if os.name == "nt" else "desktop")
    assets = root / "assets"
    if not binary.is_file() or not assets.is_dir():
        raise SystemExit("Local assets and a release desktop binary are required")
    work = Path(tempfile.mkdtemp(prefix="kyouso-")).resolve()
    print(f"Prepared Kyouso replay: {work}", flush=True)
    (work / "assets").symlink_to(assets, target_is_directory=True)
    env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
    shot = work / "dialog.png"
    env.update(
        NEEDY_NOBOOT="1",
        NEEDY_DAY="30",
        NEEDY_PART="0",
        NEEDY_ENDING_PLAY="Kyouso",
        NEEDY_TRACE="1",
        NEEDY_CUE_LOG="1",
        NEEDY_DUMP_ALL="1",
        NEEDY_DUMP_ITEMS="1",
        NEEDY_SCRIPT_POINTER_ONLY="1",
        NEEDY_CURSOR_AT="1x1",
        NEEDY_SCRIPT="," * 14 + "at:960x380,click:live:skip",
        NEEDY_SHOT=str(shot),
        NEEDY_SHOT_FRAME="2400",
    )
    trace = work / "kyouso.log"
    with (
        trace.open("w", encoding="utf-8") as log,
        subprocess.Popen(
            [binary], cwd=work, env=env, stderr=subprocess.PIPE, text=True, encoding="utf-8"
        ) as process,
    ):
        window = None
        for line in process.stderr:
            if line.startswith("FRAME "):
                window = re.match(r"FRAME (\d+) win \([^,]+, [^,]+, ([\d.]+), ([\d.]+)\)", line)
            elif line.startswith("ITEM "):
                if window and " viewer/photo/image pics/kyouso_ending.png " in line:
                    print("PHOTO", *window.groups(), file=log)
            elif not line.startswith("HIT "):
                log.write(line)
    if process.returncode or not shot.read_bytes().startswith(b"\x89PNG\r\n\x1a\n"):
        raise SystemExit(f"Desktop capture failed: {trace}")
    settings = json.loads((work / "settings.json").read_text(encoding="utf-8"))
    if settings["image_history"].count("kyouso_ending") != 1:
        raise SystemExit("Expected kyouso_ending once in settings")
    check_trace(trace.read_text(encoding="utf-8"))


if __name__ == "__main__":
    check()

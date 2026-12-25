import os
from pathlib import Path
import re
import subprocess
import tempfile


def replay(root, binary, event, steps, frames):
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        (work / "assets").symlink_to(root / "assets", target_is_directory=True)
        shot = work / "chat.png"
        env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
        env.update(NEEDY_NOBOOT="1", NEEDY_DAY="10", NEEDY_PART="0", NEEDY_CUE_LOG="1",
                   NEEDY_TRACE="1", NEEDY_SHOT_FRAME=str(frames), NEEDY_EVENT=event,
                   NEEDY_SCRIPT=",".join(steps), NEEDY_SHOT=str(shot))
        run = subprocess.run([binary], cwd=work, env=env, timeout=60, stderr=subprocess.PIPE, text=True)
        log = run.stderr
        if run.returncode or not shot.is_file() or not shot.read_bytes().startswith(b"\x89PNG\r\n\x1a\n"):
            raise SystemExit(f"{event}: capture failed, exit {run.returncode}\n{log}")
        if log.count(f"CUE finish {event} ") != 1:
            raise SystemExit(f"{event}: expected one completion\n{log}")
        return log


def check():
    root = Path(__file__).resolve().parents[2]
    subprocess.run(["cargo", "build", "--locked", "--release", "--bin", "desktop"], cwd=root, check=True)
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    binary = root / target / "release" / ("desktop.exe" if os.name == "nt" else "desktop")
    steps = ["adv"]
    for choice, pauses in [(2, 2), (0, 2), (1, 1), (2, 2)]:
        steps += ["adv", "adv", "adv", f"pick:{choice}", "adv"] + ["adv"] * pauses
    log = replay(root, binary, "Event_MailInterview", steps + ["adv"], 210)
    articles = re.findall(r"CUE say Event_MailInterbiew_Kiji(\d+)", log)
    if articles != ["003", "004", "008", "012"] or not re.search(r"CUE finish Event_MailInterview at=\d+ stress=4\b", log):
        raise SystemExit(f"Interview choices or stress mismatch\n{log}")
    print("Interview: four articles and one stress reduction")
    steps = ["open:Jine", "adv", "adv", "type:test", "click:jine:send", "at:500x340"]
    log = replay(root, binary, "Event_Pinojien", steps, 60)
    times = re.search(r"JINE input=false at=(\d+).*?CUE finish Event_Pinojien at=(\d+)", log, re.S)
    if not times or not 0 < int(times[2]) - int(times[1]) < 1600:
        raise SystemExit(f"Expected an early reply after sending\n{log}")
    print("Pinojien: early reply completed once")


if __name__ == "__main__":
    check()

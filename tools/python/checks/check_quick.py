import json
import os
from pathlib import Path
import subprocess
import tempfile


def replay(binary, work, steps):
    shot = work / "quick.png"
    shot.unlink(missing_ok=True)
    env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
    env.update(
        NEEDY_NOBOOT="1",
        NEEDY_DAY="29",
        NEEDY_PART="0",
        NEEDY_TRACE="1",
        NEEDY_CUE_LOG="1",
        NEEDY_SHOT=str(shot),
        NEEDY_SHOT_FRAME="48",
        NEEDY_SCRIPT=steps,
    )
    run = subprocess.run([binary], cwd=work, env=env, timeout=60, stderr=subprocess.PIPE, text=True)
    path = work / "save.json"
    if run.returncode or not shot.is_file() or not path.is_file():
        raise SystemExit(f"{steps}: capture failed, exit {run.returncode}\n{run.stderr}")
    return json.loads(path.read_text(encoding="utf-8")), run.stderr


def check():
    root = Path(__file__).resolve().parents[3]
    subprocess.run(
        ["cargo", "build", "--offline", "--locked", "--release", "--bin", "desktop"],
        cwd=root,
        check=True,
    )
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    binary = root / target / "release" / ("desktop.exe" if os.name == "nt" else "desktop")
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        (work / "assets").symlink_to(root / "assets", target_is_directory=True)
        seed, _ = replay(binary, work, "f5")
        seed["quick_slot"] = 3
        seed["desktop_history"]["jine"] = [[True, "\x01day:29"]]
        seed["rng"] = 123456
        for part in range(3):
            values = {"DayPart": part, "Follower": 100000, "Stress": 30, "Love": 40}
            for status in seed["statuses"]:
                if status["name"] in values:
                    status["current"] = values[status["name"]]
            (work / "save.json").write_text(json.dumps(seed), encoding="utf-8")
            saved, log = replay(
                binary, work, "f9,stat:Stress:32,f5,stat:Stress:33,f9,stat:Love:41,f5"
            )
            actual = {s["name"]: s["current"] for s in saved["statuses"]}
            expected = {**values, "DayIndex": 29, "Stress": 32, "Love": 41}
            if any(actual[k] != v for k, v in expected.items()):
                raise SystemExit(f"part {part}: expected {expected}, got {actual}\n{log}")
            for key in ("quick_slot", "desktop_history", "events_history", "got_alpha", "rng"):
                if saved[key] != seed[key]:
                    raise SystemExit(f"part {part}: changed {key}\n{log}")
            print(f"day 29 part {part}: two idle reloads retained one marker and the same topics")


if __name__ == "__main__":
    check()

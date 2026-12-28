import json
import os
from pathlib import Path
import subprocess
import tempfile


def replay(root, binary, name, **hooks):
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        (work / "assets").symlink_to(root / "assets", target_is_directory=True)
        settings = {"unlocked_zip": list(range(1, 31))}
        (work / "settings.json").write_text(json.dumps(settings), encoding="utf-8")
        shot = work / "bios.png"
        env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
        env.update(
            NEEDY_NOBOOT="1",
            NEEDY_DAY="12",
            NEEDY_AUDIO_LOG="1",
            NEEDY_SHOT=str(shot),
            NEEDY_SHOT_FRAME="185",
            **hooks,
        )
        run = subprocess.run(
            [binary], cwd=work, env=env, timeout=60, stderr=subprocess.PIPE, text=True
        )
        if (
            run.returncode
            or not shot.is_file()
            or not shot.read_bytes().startswith(b"\x89PNG\r\n\x1a\n")
        ):
            raise SystemExit(f"{name}: capture failed, exit {run.returncode}\n{run.stderr}")
        cues = sum(line.startswith("AUDIO se SE_BIOS_piko ") for line in run.stderr.splitlines())
        if cues != 1:
            raise SystemExit(f"{name}: expected one BIOS cue, got {cues}\n{run.stderr}")
        for save in (work / "saves").glob("Data*_Day1.json"):
            raise SystemExit(f"{name}: unexpected day-one save: {save.name}")
        print(f"{name}: frame 185 captured, one BIOS cue, no day-one save", flush=True)


def check():
    root = Path(__file__).resolve().parents[3]
    if not (root / "assets").is_dir():
        raise SystemExit("Missing local assets directory")
    subprocess.run(
        ["cargo", "build", "--locked", "--offline", "--release", "--bin", "desktop"],
        cwd=root,
        check=True,
    )
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    binary = root / target / "release" / "desktop"
    replay(root, binary, "reboot", NEEDY_SCRIPT=",,,,click:reboot:ok")
    replay(root, binary, "gallery", NEEDY_OMAKE_OPEN="1", NEEDY_OMAKE_CLICK2="1447x49")
    replay(root, binary, "ending", NEEDY_ENDING_SCREEN="Normal", NEEDY_ENDING_CLICK="1")


if __name__ == "__main__":
    check()

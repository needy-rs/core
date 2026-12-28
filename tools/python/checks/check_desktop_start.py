import os
from pathlib import Path
import subprocess
import tempfile


def check():
    root = Path(__file__).resolve().parents[3]
    subprocess.run(
        ["cargo", "build", "--locked", "--release", "--bin", "desktop"], cwd=root, check=True
    )
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    binary = root / target / "release" / ("desktop.exe" if os.name == "nt" else "desktop")
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        (work / "assets").symlink_to(root / "assets", target_is_directory=True)
        for panel in [None, "Angel", "Yachin", "Vaporwave"]:
            shot = work / f"{panel or 'bios'}.png"
            env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
            env.update(NEEDY_SHOT=str(shot), NEEDY_SHOT_FRAME="10")
            if panel:
                env.update(NEEDY_NOBOOT="1", NEEDY_EFFECT=f"{panel}:idle")
            run = subprocess.run(
                [binary], cwd=work, env=env, timeout=60, stderr=subprocess.PIPE, text=True
            )
            if run.returncode or "PostFX " in run.stderr or not shot.is_file():
                raise SystemExit(f"{shot.stem}: exit {run.returncode}\n{run.stderr}")
            if not shot.read_bytes().startswith(b"\x89PNG\r\n\x1a\n"):
                raise SystemExit(f"{shot.stem}: invalid screenshot")
            print(f"{shot.stem}: frame 10 captured, exit 0", flush=True)


if __name__ == "__main__":
    check()

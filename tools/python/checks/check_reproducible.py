import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def build(folder):
    subprocess.run(
        ["cargo", "build", "--locked", "--release", "--bin", "desktop"],
        cwd=folder,
        check=True,
        env={**os.environ, "CARGO_TARGET_DIR": str(folder / "target"), "SOURCE_DATE_EPOCH": "0"},
    )
    binary = folder / "target/release" / ("desktop.exe" if os.name == "nt" else "desktop")
    digest = hashlib.sha256(binary.read_bytes()).hexdigest()
    print(digest, flush=True)
    return digest


def main():
    root = Path(__file__).resolve().parents[3]
    (root / "target").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=root / "target") as temp:
        folder = Path(temp)
        for name in ["Cargo.toml", "Cargo.lock", "build.rs"]:
            shutil.copyfile(root / name, folder / name)
        for name in ["src", "vendor/quad-snd", "android_res", "data"]:
            shutil.copytree(root / name, folder / name)
        original = build(folder)
        for path in sorted((folder / "data").glob("*.json")):
            data = json.loads(
                path.read_text(encoding="utf-8"),
                object_pairs_hook=lambda pairs: dict(reversed(pairs)),
            )
            path.write_bytes(
                json.dumps(data, ensure_ascii=True, indent=2).replace("\n", "\r\n").encode("ascii")
            )
        if build(folder) != original:
            raise SystemExit("JSON formatting changed the executable")
        path = folder / "data/systemtext.json"
        rows = json.loads(path.read_bytes())
        rows[0]["BodyEn"] = "reproducibility control"
        path.write_bytes(json.dumps(rows).encode("ascii"))
        if build(folder) == original:
            raise SystemExit("Changed game data did not change the executable")


if __name__ == "__main__":
    main()

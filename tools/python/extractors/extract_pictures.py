import json
import os
import re
import shutil
import sys
from time import monotonic
from pathlib import Path
from PIL import Image


SOURCE = Path(
    "assets_export/ExportedProject/Assets/Resources/localmaster/ResourceLocalMaster.asset"
)
OUTPUT = Path("data/pictures.json")
PICS = Path("assets/scene/pics")


def extract(text):
    entries = re.findall(r"^  - Id: (.+)\n    FileName: (.+)\n    Path: (.+)$", text, re.M)
    if not entries or len(entries) != text.count("  - Id:"):
        raise ValueError(f"Unexpected resource list in {SOURCE}")
    pictures = []
    sources = {}
    for identifier, filename, path in entries:
        image = Path(path.strip("'"))
        if image.suffix.lower() in {".png", ".jpg", ".jpeg"} and image.stem == filename.strip("'"):
            if (
                not image.parts
                or image.parts[0] != "Assets"
                or ".." in image.parts
                or "\\" in filename
            ):
                raise ValueError(f"Invalid image path: {image}")
            pictures.append({"id": identifier.strip("'"), "file": filename})
            source = SOURCE.parents[3] / image
            if source.is_file() and (filename not in sources or image.suffix.lower() == ".png"):
                sources[filename] = source
    return pictures, sources


def progress(done, total, started):
    final = done == total
    interactive = sys.stderr.isatty()
    if not interactive and not final and done % max(1, total // 10):
        return
    filled = 20 * done // total
    bar = "#" * filled + "-" * (20 - filled)
    eta = "--:--"
    if done:
        seconds = round((monotonic() - started) * (total - done) / done)
        eta = f"{seconds // 60:02}:{seconds % 60:02}"
    line = f"MyPicture [{bar}] {done}/{total} {100 * done // total:3}%  ETA {eta}"
    print(line, file=sys.stderr, end="\r" if interactive and not final else "\n", flush=True)


def track(pending):
    if sys.stderr.isatty() and os.getenv("TERM") != "dumb":
        try:
            from tqdm import tqdm
        except ImportError:
            pass
        else:
            yield from tqdm(
                pending,
                desc="  Pictures",
                unit="img",
                miniters=1,
                dynamic_ncols=True,
                colour=None if "NO_COLOR" in os.environ else "magenta",
            )
            return
    started = monotonic()
    progress(0, len(pending), started)
    for done, pair in enumerate(pending, 1):
        yield pair
        progress(done, len(pending), started)


def export_images(pictures, sources):
    PICS.mkdir(parents=True, exist_ok=True)
    names = sorted({row["file"] for row in pictures})
    pending = []
    for name in names:
        dest = PICS / f"{name}.png"
        if dest.is_file() and dest.stat().st_size:
            continue
        if name not in sources:
            raise SystemExit(
                f"Missing MyPicture image {name}. "
                f"Export the referenced Assets/_NGO folders or supply {dest}."
            )
        pending.append((sources[name], dest))
    if not pending:
        print(f"MyPicture: {len(names)} already present", file=sys.stderr)
        return
    for source, dest in track(pending):
        temp = dest.with_suffix(".png.tmp")
        if source.suffix.lower() == ".png":
            shutil.copyfile(source, temp)
        else:
            with Image.open(source) as image:
                image.save(temp, "PNG")
        temp.replace(dest)


if __name__ == "__main__":
    pictures, sources = extract(SOURCE.read_text(encoding="utf-8"))
    export_images(pictures, sources)
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(json.dumps(pictures, ensure_ascii=False), encoding="utf-8")

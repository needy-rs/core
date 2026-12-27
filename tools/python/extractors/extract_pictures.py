import json
import re
import shutil
from pathlib import Path
from PIL import Image


SOURCE = Path("assets_export/ExportedProject/Assets/Resources/localmaster/ResourceLocalMaster.asset")
OUTPUT = Path("data/pictures.json")
PICS = Path('assets/scene/pics')


def extract(text):
    entries = re.findall(r"^  - Id: (.+)\n    FileName: (.+)\n    Path: (.+)$", text, re.M)
    if not entries or len(entries) != text.count("  - Id:"):
        raise ValueError(f"Unexpected resource list in {SOURCE}")
    pictures = []
    sources = {}
    for identifier, filename, path in entries:
        image = Path(path.strip("'"))
        if image.suffix.lower() in {".png", ".jpg", ".jpeg"} and image.stem == filename.strip("'"):
            if not image.parts or image.parts[0] != 'Assets' or '..' in image.parts or '\\' in filename:
                raise ValueError(f'Invalid image path: {image}')
            pictures.append({"id": identifier.strip("'"), "file": filename})
            source = SOURCE.parents[3] / image
            if source.is_file() and (filename not in sources or image.suffix.lower() == '.png'):
                sources[filename] = source
    return pictures, sources


def export_images(pictures, sources):
    PICS.mkdir(parents=True, exist_ok=True)
    for name in sorted({row['file'] for row in pictures}):
        dest = PICS / f'{name}.png'
        if dest.is_file() and dest.stat().st_size:
            continue
        if name not in sources:
            raise SystemExit(f'Missing MyPicture image {name}. Export the referenced Assets/_NGO folders or supply {dest}.')
        source = sources[name]
        temp = dest.with_suffix('.png.tmp')
        if source.suffix.lower() == '.png':
            shutil.copyfile(source, temp)
        else:
            with Image.open(source) as image:
                image.save(temp, 'PNG')
        temp.replace(dest)


if __name__ == "__main__":
    pictures, sources = extract(SOURCE.read_text(encoding="utf-8"))
    export_images(pictures, sources)
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(json.dumps(pictures, ensure_ascii=False), encoding="utf-8")

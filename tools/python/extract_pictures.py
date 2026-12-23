import json
import re
from pathlib import Path


SOURCE = Path("assets_export/ExportedProject/Assets/Resources/localmaster/ResourceLocalMaster.asset")
OUTPUT = Path("data/pictures.json")


def extract(text):
    entries = re.findall(r"^  - Id: (.+)\n    FileName: (.+)\n    Path: (.+)$", text, re.M)
    if not entries or len(entries) != text.count("  - Id:"):
        raise ValueError(f"Unexpected resource list in {SOURCE}")
    pictures = []
    for identifier, filename, path in entries:
        image = Path(path.strip("'"))
        if image.suffix.lower() in {".png", ".jpg", ".jpeg"} and image.stem == filename.strip("'"):
            pictures.append({"id": identifier.strip("'"), "file": filename})
    return pictures


if __name__ == "__main__":
    pictures = extract(SOURCE.read_text(encoding="utf-8"))
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(json.dumps(pictures, ensure_ascii=False), encoding="utf-8")

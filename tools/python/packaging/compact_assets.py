from collections import defaultdict
import hashlib
import json
from pathlib import Path
import sys

if __package__:
    from .textures import optimize
else:
    from textures import optimize


def compact(root):
    if root.resolve() == Path(__file__).resolve().parents[3] / "assets":
        raise SystemExit("Use a release staging directory, not the source assets.")
    manifest = root / "aliases.json"
    groups = defaultdict(list)
    for path in root.rglob("*"):
        if path.suffix.lower() in {".png", ".ogg", ".wav", ".ttf", ".otf"} and path.is_file():
            groups[path.stat().st_size].append(path)
    aliases = json.loads(manifest.read_bytes()) if manifest.exists() else {}
    removed = []
    for paths in groups.values():
        if len(paths) < 2:
            continue
        originals = {}
        for path in sorted(paths, key=lambda p: p.as_posix()):
            name = "assets/" + path.relative_to(root).as_posix()
            data = path.read_bytes()
            digest = hashlib.sha256(data).digest()
            if digest not in originals:
                originals[digest] = (name, path)
                continue
            target, original = originals[digest]
            if original.read_bytes() != data:
                raise ValueError(f"Asset digest collision: {name}")
            aliases[name] = target
            removed.append(path)
    temp = manifest.with_suffix(".tmp")
    temp.write_text(
        json.dumps(aliases, ensure_ascii=False, sort_keys=True, separators=(",", ":")),
        encoding="utf-8",
    )
    temp.replace(manifest)
    saved = sum(path.stat().st_size for path in removed)
    for path in removed:
        path.unlink()
    print(f"Removed {len(removed)} duplicate files ({saved / 1e6:.1f} MB)")
    saved = sum(optimize(path) for path in (root / "scene").glob("*.png"))
    print(f"Saved {saved / 1e6:.1f} MB with lossless PNG compression")


if __name__ == "__main__":
    compact(Path(sys.argv[1]))

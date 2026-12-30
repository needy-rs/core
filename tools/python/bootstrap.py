import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from time import monotonic

TOOLS = Path(__file__).resolve().parents[1]
EXPORT = Path("assets_export/ExportedProject/Assets")
OUTPUTS = Path("data/.bootstrap-files")


def record_outputs():
    tables = sorted(Path("data").glob("*.json"))
    assets = sorted(p for p in Path("assets").rglob("*") if p.is_file())
    if not assets or Path("data/scene_main.json") not in tables:
        raise SystemExit("Bootstrap did not produce the main scene and assets.")
    files = [p.as_posix() for p in tables + assets]
    temp = OUTPUTS.with_suffix(".tmp")
    temp.write_text(json.dumps(files), encoding="utf-8")
    temp.replace(OUTPUTS)
    return len(tables), len(assets)


def outputs_ready():
    try:
        files = json.loads(OUTPUTS.read_text(encoding="utf-8"))
        return (
            isinstance(files, list)
            and "data/scene_main.json" in files
            and any(name.startswith("assets/") for name in files if isinstance(name, str))
            and all(
                isinstance(name, str) and os.path.isfile(name) and os.path.getsize(name)
                for name in files
            )
        )
    except (OSError, ValueError):
        return False


def poketter_icons():
    scene = Path("assets/scene")
    scene.mkdir(parents=True, exist_ok=True)
    names = [
        f"icon_kusoripu_{color}"
        for color in ("black", "blue", "cyan", "orange", "pink", "purple", "yellow")
    ]
    names.extend(f"icon_kusoripu{i}" for i in range(8, 33))
    for name in names:
        dest = scene / f"{name}.png"
        if dest.is_file() and dest.stat().st_size:
            continue
        source = EXPORT / "Resources/icons" / dest.name
        if not source.is_file() or not source.stat().st_size:
            raise SystemExit(f"Missing Poketter avatar {source}")
        shutil.copy2(source, dest)


def paint(text, color):
    if not sys.stderr.isatty() or "NO_COLOR" in os.environ or os.getenv("TERM") == "dumb":
        return text
    return f"\033[{color}m{text}\033[0m"


def run_step(step, verbose):
    script, *args = step.split()
    if verbose:
        print(f"  > {step}", file=sys.stderr)
    result = subprocess.run(
        [sys.executable, "-X", "utf8", TOOLS / "python" / f"{script}.py", *args],
        stdout=None if verbose else subprocess.PIPE,
        encoding="utf-8",
    )
    if result.returncode:
        if result.stdout:
            print(result.stdout, file=sys.stderr, end="")
        raise SystemExit(paint(f"Failed: {step} (exit {result.returncode})", 91))


def run_stage(label, steps, verbose):
    if not verbose and sys.stderr.isatty() and os.getenv("TERM") != "dumb" and len(steps) > 1:
        try:
            from tqdm import tqdm
        except ImportError:
            pass
        else:
            yield from tqdm(
                steps,
                desc=label,
                dynamic_ncols=True,
                mininterval=0,
                colour=None if "NO_COLOR" in os.environ else "cyan",
                bar_format="{desc} {bar} {n_fmt}/{total_fmt} [{elapsed}]",
            )
            return
    print(label.rstrip(), file=sys.stderr, flush=True)
    yield from steps


def bootstrap(verbose=False):
    started = monotonic()
    print(paint("NEEDY.RS", "1;95") + "  /  Bootstrap", file=sys.stderr)
    for scene in (
        "Scenes/WindowUITestScene.unity",
        "Scenes/BiosToLoad.unity",
        "Scenes/Window2DTestScene.unity",
        "ChooseZip.unity",
    ):
        if not (EXPORT / scene).is_file():
            raise SystemExit(
                f"Missing {EXPORT / scene}. "
                "Restore the AssetRipper export before running bootstrap."
            )
    for directory in (EXPORT, Path("decomp/ngov3"), Path("decomp/NGO")):
        if not directory.is_dir():
            raise SystemExit(f"Missing {directory}. See README.md for local game inputs.")
    for command in ("ffmpeg", "ffprobe"):
        if not shutil.which(command):
            raise SystemExit(f"Add {command} to PATH first.")
    try:
        import yaml
        from PIL import Image
    except ImportError:
        raise SystemExit(
            f'Install dependencies with "{sys.executable}" -m pip install pyyaml pillow'
        )
    OUTPUTS.unlink(missing_ok=True)
    for directory in (
        "data",
        "assets/audio",
        "assets/scene/pics",
        "assets/tex",
        "assets/cursor",
        "assets/videos",
        "assets/font",
        "assets/tinder",
    ):
        Path(directory).mkdir(parents=True, exist_ok=True)
    stages = (
        (
            "Scenes & apps",
            (
                "exporters/convert_all",
                "exporters/export_scene WindowUITestScene data/scene_main.json",
                "exporters/export_scene BiosToLoad data/scene_bios.json",
                "exporters/export_prefabs",
                "extractors/extract_apps",
            ),
        ),
        (
            "Audio & interface",
            (
                "extractors/extract_jien",
                "exporters/convert_sounds",
                "exporters/export_neta",
                "exporters/export_stamps",
                "exporters/export_tooltips",
                "exporters/export_tooltip_prefabs",
            ),
        ),
        (
            "Animations",
            (
                "extractors/extract_anims",
                "extractors/extract_gothic_panels",
                "extractors/extract_manual_anims",
            ),
        ),
        (
            "Events & endings",
            (
                "extractors/extract_effects",
                "extractors/extract_endings",
                "extractors/extract_ending_bgm",
                "extractors/extract_ending_reps",
                "extractors/extract_event_branches",
                "extractors/extract_event_ops --write",
                "extractors/extract_event_meta",
            ),
        ),
        (
            "Streams & scenarios",
            (
                "extractors/extract_event_ops2",
                "extractors/extract_live",
                "extractors/extract_profiles",
                "extractors/extract_shaders",
                "exporters/sound_pcm",
                "exporters/export_emoji",
                "extractors/extract_actions",
                "extractors/extract_scenarios",
            ),
        ),
        ("MyPicture", ("extractors/extract_pictures",)),
        (
            "Runtime assets",
            ("extractors/extract_reactions", "extractors/extract_calendar_fonts", copy_assets),
        ),
    )
    for i, (name, steps) in enumerate(stages, 1):
        label = paint(f"[{i}/{len(stages)}]", 96) + f"  {name:<20}"
        for step in run_stage(label, steps, verbose):
            if callable(step):
                step()
            else:
                run_step(step, verbose)
    tables, assets = record_outputs()
    print(
        f"{paint('Ready', '1;92')}  /  {tables} JSON  /  {assets} "
        f"assets  /  {monotonic() - started:.1f}s",
        file=sys.stderr,
    )
    print(
        "Event reports: tools/event_{branches,ops}_report.txt  |  Details: --verbose",
        file=sys.stderr,
    )


def copy_assets():
    shutil.copy2(
        EXPORT / "Texture2D" / "placeholder_no_image.png", "assets/scene/pics/NoImagePicture.png"
    )
    for source in (EXPORT / "Texture2D").glob("*.png"):
        folders = ["scene", "tex"]
        if source.name.startswith("tinder_"):
            folders.append("tinder")
        for folder in folders:
            dest = Path("assets", folder, source.name)
            if dest.exists() and dest.samefile(source):
                continue
            try:
                os.link(source, dest)
            except OSError:
                shutil.copy2(source, dest)
    poketter_icons()
    for source, folder in (
        ("Font", "font"),
        ("Resources/cursor", "cursor"),
        ("Resources/videos", "videos"),
    ):
        if (EXPORT / source).is_dir():
            shutil.copytree(EXPORT / source, Path("assets", folder), dirs_exist_ok=True)
    balloon = Path("assets/scene/tooltip_balloon.png")
    flipped = balloon.with_name("tooltip_balloon_l.png")
    if balloon.is_file() and not flipped.exists():
        subprocess.run(
            ["ffmpeg", "-y", "-loglevel", "error", "-i", balloon, "-vf", "hflip", flipped],
            check=True,
        )


if __name__ == "__main__":
    os.chdir(TOOLS.parent)
    parser = argparse.ArgumentParser(
        description="Prepare Needy.rs data and assets from the local game export."
    )
    parser.add_argument(
        "--poketter-icons", action="store_true", help="restore missing Poketter icons only"
    )
    parser.add_argument(
        "-v", "--verbose", action="store_true", help="show all generator diagnostics"
    )
    args = parser.parse_args()
    try:
        if args.poketter_icons:
            poketter_icons()
        else:
            bootstrap(args.verbose)
    except KeyboardInterrupt:
        print("\nBootstrap cancelled.", file=sys.stderr)
        sys.exit(130)

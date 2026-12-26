import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys

TOOLS = Path(__file__).resolve().parents[1]
EXPORT = Path('assets_export/ExportedProject/Assets')


def poketter_icons():
    scene = Path('assets/scene')
    scene.mkdir(parents=True, exist_ok=True)
    names = [f'icon_kusoripu_{color}' for color in ('black', 'blue', 'cyan', 'orange', 'pink', 'purple', 'yellow')]
    names.extend(f'icon_kusoripu{i}' for i in range(8, 33))
    for name in names:
        dest = scene / f'{name}.png'
        if dest.is_file() and dest.stat().st_size:
            continue
        source = EXPORT / 'Resources/icons' / dest.name
        if not source.is_file() or not source.stat().st_size:
            raise SystemExit(f'Missing Poketter avatar {source}')
        shutil.copy2(source, dest)


def bootstrap():
    for directory in (EXPORT, Path('decomp/ngov3'), Path('decomp/NGO')):
        if not directory.is_dir():
            raise SystemExit(f'Missing {directory}. See README.md for local game inputs.')
    for command in ('ffmpeg', 'ffprobe'):
        if not shutil.which(command):
            raise SystemExit(f'Add {command} to PATH first.')
    try:
        import yaml
    except ImportError:
        raise SystemExit(f'Install PyYAML with "{sys.executable}" -m pip install pyyaml')
    for directory in ('data', 'assets/audio', 'assets/scene/pics', 'assets/tex', 'assets/cursor', 'assets/videos', 'assets/font', 'assets/tinder'):
        Path(directory).mkdir(parents=True, exist_ok=True)
    steps = (
        'convert_all', 'export_scene WindowUITestScene data/scene_main.json',
        'export_scene BiosToLoad data/scene_bios.json', 'export_prefabs', 'extract_apps',
        'extract_jien', 'convert_sounds', 'export_neta', 'export_stamps', 'export_tooltips',
        'export_tooltip_prefabs', 'extract_anims', 'extract_gothic_panels', 'extract_manual_anims',
        'extract_effects', 'extract_endings', 'extract_ending_bgm', 'extract_ending_reps',
        'extract_event_branches', 'extract_event_ops --write', 'extract_event_meta',
        'extract_event_ops2', 'extract_live', 'extract_profiles', 'extract_shaders',
        'sound_pcm', 'export_emoji', 'extract_actions', 'extract_scenarios',
        'extract_pictures', 'extract_reactions', 'extract_calendar_fonts',
    )
    for step in steps:
        script, *args = step.split()
        subprocess.run([sys.executable, '-X', 'utf8', TOOLS / 'python' / f'{script}.py', *args], check=True)
    shutil.copy2(EXPORT / 'Texture2D' / 'placeholder_no_image.png', 'assets/scene/pics/NoImagePicture.png')
    for source in (EXPORT / 'Texture2D').glob('*.png'):
        folders = ['scene', 'tex']
        if source.name.startswith('tinder_'):
            folders.append('tinder')
        for folder in folders:
            dest = Path('assets', folder, source.name)
            if dest.exists() and dest.samefile(source):
                continue
            try:
                os.link(source, dest)
            except OSError:
                shutil.copy2(source, dest)
    poketter_icons()
    for source, folder in (('Font', 'font'), ('Resources/cursor', 'cursor'), ('Resources/videos', 'videos')):
        if (EXPORT / source).is_dir():
            shutil.copytree(EXPORT / source, Path('assets', folder), dirs_exist_ok=True)
    balloon = Path('assets/scene/tooltip_balloon.png')
    flipped = balloon.with_name('tooltip_balloon_l.png')
    if balloon.is_file() and not flipped.exists():
        subprocess.run(['ffmpeg', '-y', '-loglevel', 'error', '-i', balloon, '-vf', 'hflip', flipped], check=True)
    if not Path('assets/scene/pics/Ngocredits_1.png').is_file():
        print('Export MyPicture images separately into assets/scene/pics. See AGENTS.md.', file=sys.stderr)
    print(f'Prepared {len(list(Path("data").glob("*.json")))} JSON files and assets/.')


if __name__ == '__main__':
    os.chdir(TOOLS.parent)
    parser = argparse.ArgumentParser()
    parser.add_argument('--poketter-icons', action='store_true')
    if parser.parse_args().poketter_icons:
        poketter_icons()
    else:
        bootstrap()

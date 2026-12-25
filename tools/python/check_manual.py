import os
from pathlib import Path
import subprocess
import tempfile

from PIL import Image


def capture(binary, work, name, actions):
    steps = [''] * 5 + ['open:ManualHaishin'] + [''] * 4
    steps += ['click:mh:t=' + '界' * 16, 'click:mh:enter',
              'click:mh:t=' + '界' * 17, 'click:mh:enter', 'click:mh:t=last']
    steps += actions
    shot = work / f'{name}.png'
    env = {k: v for k, v in os.environ.items() if not k.startswith('NEEDY_')}
    env.update(LC_ALL='ru_RU.UTF-8', NEEDY_NOBOOT='1', NEEDY_DAY='10', NEEDY_PART='0', NEEDY_CURSOR_AT='1x1',
               NEEDY_RESIZE='TaskManager,l,-80,0', NEEDY_SCRIPT=','.join(steps),
               NEEDY_SHOT=str(shot), NEEDY_SHOT_FRAME=str(len(steps) * 6 + 24))
    subprocess.run([binary], cwd=work, env=env, check=True, timeout=90)
    with Image.open(shot) as image:
        if image.size != (960, 540):
            raise SystemExit(f'{name}: expected 960x540 for pixel measurements, got {image.size}')
        return image.convert('RGB')


def selection(image, name, top, bottom, x=592):
    rows = []
    for y in range(95, 390):
        r, g, b = image.getpixel((x, y))
        if r >= 245 and 210 <= g <= 230 and 155 <= b <= 180:
            rows.append(y)
    if rows != list(range(top, bottom)):
        raise SystemExit(f'{name}: expected selection [{top}, {bottom}) at x={x}, got {rows}')
    print(f'{name}: selection y={top}..{bottom - 1}, height={len(rows)} px')


def check():
    root = Path(__file__).resolve().parents[2]
    binary = root / 'target/release/desktop'
    assets = root / 'assets'
    if not binary.is_file() or not assets.is_dir():
        raise SystemExit('Local assets and target/release/desktop are required')
    with tempfile.TemporaryDirectory(prefix='manual-') as directory:
        work = Path(directory).resolve()
        (work / 'assets').symlink_to(assets, target_is_directory=True)
        covered = ['open:TaskManager'] + [''] * 5 + ['at:1240x798']
        blocked = capture(binary, work, 'covered', covered)
        selection(blocked, 'covered', 150, 167)
        r, g, b = blocked.getpixel((599, 141))
        if not (r < 100 and g < 60 and b > 190):
            raise SystemExit('Resized TaskManager did not cover the click column')
        exposed = capture(binary, work, 'exposed', covered + ['at:1160x798'])
        selection(exposed, 'exposed', 122, 150, 740)
        for y in (113, 131, 141):
            if not any(max(exposed.getpixel((x, y))) < 160 for x in range(562, 573)):
                raise SystemExit(f'Missing rendered glyphs at y={y}')
        overflow = ['click:mh:enter', 'click:mh:t=abc'] * 13
        bottom = capture(binary, work, 'bottom', overflow)
        selection(bottom, 'bottom', 352, 370)
        top = capture(binary, work, 'top', overflow + ['click:mh:up'] * 15)
        selection(top, 'top', 105, 122, 560)


if __name__ == '__main__':
    check()

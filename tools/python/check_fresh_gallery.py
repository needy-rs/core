import json
import os
from pathlib import Path
import shutil
import tempfile

from check_ideon import capture


def route():
    flow = ['adv', 'adv', 'pick:0', 'note']
    steps = ['note', 'adv', 'adv'] * 18
    steps += ['sc:Login', '', 'type:angelkawaii2', 'click:login:go']
    steps += flow * 19 + ['at:40x40'] + flow * 44 + ['click:live:skip']
    steps += flow * 67 + ['click:jine:stamp:0'] + flow * 4
    for wait in [68, 70, 45]:
        steps += ['sc:GoOut', '', 'click:OdekakeHospital', '', 'click:timepass:ok']
        steps += ['at:40x40', 'adv'] * 4 + flow * wait
    steps += (flow + ['click:ending:submit']) * 70
    return ','.join(steps)


def check_saves(work):
    for day, part, followers, stress, yami in [(1, 2, 1, 5, 15), (2, 0, 1001, 15, 15), (3, 0, 1001, 0, 0)]:
        path = work / 'saves' / f'Data1_Day{day}.json'
        save = json.loads(path.read_text(encoding='utf-8'))
        stats = {row['name']: row['current'] for row in save['statuses']}
        actual = tuple(stats[key] for key in ['DayIndex', 'DayPart', 'Follower', 'Stress', 'Yami'])
        if actual != (day, part, followers, stress, yami):
            raise SystemExit(f'Unexpected day {day} autosave: {actual}')
        if save['day_action_history'] != ['OdekakeHospital'] * (2 if day == 3 else 0):
            raise SystemExit(f'Unexpected commands in {path}')
        if save['tweet_history'].count('Day0_Poketter_001') != int(day > 1):
            raise SystemExit(f'Unexpected tutorial tweet count in {path}')


def check_settings(work):
    settings = json.loads((work / 'settings.json').read_text(encoding='utf-8'))
    if settings['mita_end'] != ['Ending_Healthy']:
        raise SystemExit(f"Unexpected endings: {settings['mita_end']}")


def viewport(image):
    scale = min(image.width / 1920, image.height / 1080)
    left = round((image.width - 1920 * scale) / 2)
    top = round((image.height - 1080 * scale) / 2)
    return image.crop((left, top, image.width - left, image.height - top))


def restart(binary, work):
    check_settings(work)
    saves = {p: p.read_bytes() for p in (work / 'saves').glob('*.json')}
    gallery = capture(binary, work, 'gallery', 480, NEEDY_BOOT_SCRIPT='at:40x40,OK,' * 40)
    gallery = viewport(gallery)
    for index in range(24):
        x = round((500 + 40 * index) * gallery.width / 1920)
        y = round(1012 * gallery.height / 1080)
        r, g, b = gallery.getpixel((x, y))
        if not (min(r, g, b) >= 245 if index == 9 else r < 40 and g < 15 and b >= 245):
            raise SystemExit(f'Unexpected gallery slot {index + 1}: {r}, {g}, {b}')
    check_settings(work)
    if saves != {p: p.read_bytes() for p in (work / 'saves').glob('*.json')}:
        raise SystemExit('Restart changed the saves')
    print('Restart passed: only gallery slot 10 unlocked, autosaves unchanged')


def check_run(work, image):
    trace = (work / 'ending.log').read_text(encoding='utf-8')
    markers = [
        'CUE finish Scenario_loop1_day0_night ',
        'wins=["Jine"]',
        'CUE finish Scenario_loop1_day0_night_AfterLogin ',
        'bank=true',
        'LIVE Haishin_Day0 ',
        'CUE say Day0_JINE024 ',
        'CUE finish Scenario_loop1_day0_night_AfterHaisin ',
        'CUE finish DayPassing ',
        'CUE finish Scenario_loop1_day1_day ',
        'GOOUT back OdekakeHospital ',
        'CUE finish Scenario_loop1_day1_night ',
        'TIMEPASS dialog for OdekakeHospital ',
        'GOOUT back OdekakeHospital ',
        'CUE finish DayPassing ',
        'CUE finish Scenario_Yachin ',
        'GOOUT back OdekakeHospital ',
        'NowEnding("Ending_Healthy")',
        'Ending_Kenjou_Tweet001',
        'Ending_Kenjou_Tweet002',
        'Ending_Kenjou_Tweet003',
        'Achievement("Ending_Healthy")',
        'Window("EndingDialog")',
    ]
    offset = 0
    for marker in markers:
        index = trace.find(marker, offset)
        if index < 0:
            raise SystemExit(f'Missing or out of order: {marker} in {work}/ending.log')
        offset = index + len(marker)
    if trace.count('GOOUT back OdekakeHospital ') != 3 or trace.count('CUE finish DayPassing ') != 2:
        raise SystemExit('Expected three hospital visits and two day transitions')
    check_saves(work)
    image = viewport(image)
    colors = image.getcolors(image.width * image.height)
    blue = sum(n for n, (r, g, b) in colors if r < 40 and g < 15 and b >= 245)
    white = sum(n for n, rgb in colors if min(rgb) >= 245)
    if blue < image.width * image.height * 0.8 or white < 100:
        raise SystemExit('Missing blue ending screen or white text')
    print('New slot 1: tutorial broadcast, three hospital visits and day 3 Healthy passed')


def check():
    root = Path(__file__).resolve().parents[2]
    target = Path(os.environ.get('CARGO_TARGET_DIR', 'target'))
    source = root / target / 'release' / 'desktop'
    assets = (root / 'assets').resolve(strict=True)
    work = Path(tempfile.mkdtemp(prefix='fresh-gallery-')).resolve()
    print(f'Fresh gallery replay: {work}', flush=True)
    (work / 'assets').symlink_to(assets, target_is_directory=True)
    binary = Path(shutil.copy(source, work))
    try:
        (work / 'settings.json').write_text('{"language":"En"}', encoding='utf-8')
        ending = capture(binary, work, 'ending', 10300, NEEDY_TRACE='1', NEEDY_CUE_LOG='1',
                         NEEDY_JINE_LOG='1', NEEDY_BOOT_SCRIPT='at:40x40,OK,data1,kettei,' * 500,
                         NEEDY_SCRIPT=route())
        check_run(work, ending)
        restart(binary, work)
    finally:
        binary.unlink()


if __name__ == '__main__':
    check()

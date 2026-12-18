import json
import re
from pathlib import Path

assets = Path('assets_export/ExportedProject/Assets')


def index(files):
    return {re.search(r'guid: (\w+)', p.read_text())[1]: p.with_suffix('') for p in files}


controllers = index((assets / 'AnimatorController').glob('*.controller.meta'))
animations = index(assets.rglob('*.anim.meta'))
textures = index((assets / 'Texture2D').glob('*.png.meta'))
sprites = index((assets / 'Sprite').glob('*.asset.meta'))


def texture(guid):
    if guid in sprites:
        guid = re.search(r'texture: .*guid: (\w+)', sprites[guid].read_text())[1]
    return textures[guid].name


def motion(text):
    tracks = []
    frames = []
    for section, end, sep in [('m_ScaleCurves', 'm_FloatCurves', '  - curve:'),
                              ('m_FloatCurves', 'm_PPtrCurves', '  - serializedVersion: 2'),
                              ('m_PPtrCurves', 'm_SampleRate', '  - serializedVersion: 2')]:
        curves = text.split(section + ':', 1)[1].split(end + ':', 1)[0]
        for curve in curves.split('\n' + sep)[1:]:
            path = re.search(r'^    path:(.*)', curve, re.M)[1].strip()
            if section == 'm_PPtrCurves':
                keys = re.findall(r'- time: (\S+)\s+value: \{fileID: 21300000, guid: (\w+)', curve)
                assert len(keys) == curve.count('- time:') and keys
                frames.append(dict(path=path, frames=[[float(t), texture(g)] for t, g in keys]))
                continue
            keys = re.findall(r'time: (\S+)\s+value: (.+)', curve)
            assert keys
            if section == 'm_ScaleCurves':
                for axis in 'xy':
                    tracks.append([path, axis, [[float(t), float(re.search(axis + r': ([^,}]+)', v)[1]), None, None] for t, v in keys]])
            else:
                attr = re.search(r'^    attribute: (.*)', curve, re.M)[1]
                slopes = re.findall(r'inSlope: (\S+)\s+outSlope: (\S+)', curve)
                assert len(slopes) == len(keys)
                values = []
                for (t, v), pair in zip(keys, slopes):
                    tangents = [None if 'inf' in s.lower() else float(s) for s in pair]
                    values.append([float(t), float(v), *tangents])
                tracks.append([path, attr, values])
    return dict(stop=float(re.search(r'm_StopTime: (\S+)', text)[1]),
                curves=tracks, tracks=frames, **{'loop': 'm_LoopTime: 1' in text})


scene = (assets / 'Scenes/WindowUITestScene.unity').read_text().split('\n--- ')
layouts = {}
for block in scene:
    match = re.search(r'm_Name: ChanceEffect_(\w+)Layout$', block, re.M)
    if match and match[1] not in ('Gothic', 'Ide'):
        layouts[block.splitlines()[0].split('&')[1]] = match[1]

panels = {}
for block in scene:
    if not block.startswith('!u!95 '):
        continue
    name = layouts.get(re.search(r'm_GameObject: \{fileID: (\d+)', block)[1])
    if not name:
        continue
    controller = controllers[re.search(r'm_Controller: .*guid: (\w+)', block)[1]].read_text()
    states = {}
    for state, guid in re.findall(r'^  m_Name: (\w+)\n(?:(?!^---).)*?m_Motion: \{fileID: 7400000, guid: (\w+)', controller, re.M | re.S):
        states[state] = motion(animations[guid].read_text())
    assert {'in', 'idle', 'out', 'win', 'win_stop'} <= states.keys()
    exit_time = float(re.search(r'm_ExitTime: (\S+)', controller)[1])
    duration = float(re.search(r'm_TransitionDuration: (\S+)', controller)[1])
    assert 'm_HasFixedDuration: 1' in controller
    panels[name] = dict(states=states, idle_start=states['in']['stop'] * exit_time, blend=duration)
assert len(panels) == len(layouts) == 9
Path('data/chance_panels.json').write_text(json.dumps(panels))

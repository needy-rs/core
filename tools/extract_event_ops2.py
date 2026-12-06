"""Дополняет data/event_ops.json побочными операциями событий, которые ещё не описаны.

Берёт только классы БЕЗ ветвлений (OnChangeHistory / StartOption / switch / if): там порядок
действий линейный, и его можно выполнять по времени. Ветвящиеся и условные события пропускает —
их нужно выписывать вручную по исходнику.
"""
import glob, json, os, re

try:
    OPS = json.load(open('data/event_ops.json'))
except FileNotFoundError:
    OPS = {}  # первый запуск
DE = {os.path.basename(p)[:-3]: open(p, encoding='utf-8').read() for p in glob.glob('decomp/ngov3/*.cs')}

RE_JINE = re.compile(r'AddJineHistory\(JineType\.(\w+)\)')
RE_SE = re.compile(r'PlaySeByType\(SoundType\.(\w+)')
RE_BGM = re.compile(r'PlayBgmByType\(SoundType\.(\w+)')
RE_WIN = re.compile(r'NewWindow\(AppType\.(\w+)')
RE_CLOSE = re.compile(r'CloseApp\(AppType\.(\w+)')
RE_ANIM = re.compile(r'PlayAnim\("(\w+)"')
RE_ANIM_BASE = re.compile(r'SetBaseAnim\("(\w+)"')
RE_WAIT = re.compile(r'(?:DelaySkippable|UniTask\.Delay)\(([\w.*]+)')
RE_TWEET = re.compile(r'AddQueueWithKosoreps\(TweetType\.(\w+)\)')

def ops_of(src):
    out = []
    for line in src.splitlines():
        s = line.strip()
        if s.startswith('//'): continue
        for r, kind in ((RE_TWEET, 'tweet'), (RE_JINE, 'jine'), (RE_SE, 'se'), (RE_BGM, 'bgm'), (RE_WIN, 'window'), (RE_CLOSE, 'close'), (RE_ANIM_BASE, 'anim_base'), (RE_ANIM, 'anim')):
            m = r.search(s)
            if m:
                out.append([kind, m.group(1)])
                break
        else:
            m = RE_WAIT.search(s)
            if m and 'Instance.' not in s:
                out.append(['wait', m.group(1).strip()])
    return out

BRANCH = ('OnChangeHistory', 'StartOption', 'switch (')
SKIP_IF = ('ToggleSpeed', 'isTestScene')
added = {}
for name, src in sorted(DE.items()):
    if name in OPS: continue
    if not re.match(r'^(Event|Scenario|Status|ChipGet|Yami|Ending)_', name): continue
    body = src[src.find('startEvent'):] if 'startEvent' in src else src
    if any(b in body for b in BRANCH):
        continue
    if re.search(r'if \(', body):
        continue
    ops = ops_of(body)
    if len(ops) >= 2:
        added[name] = ops

OPS.update(added)
json.dump(OPS, open('data/event_ops.json', 'w'), ensure_ascii=False, indent=0)
print(len(added), 'новых классов:', ', '.join(sorted(added)))

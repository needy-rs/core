"""Аудит побочных действий событий: исходник vs данные порта.

Для каждого `Event_*`/`Scenario_*`/`Status_*`/`ChipGet_*` (наследник `NgoEvent`) сверяет:
  * линейные действия `startEvent` — с `data/event_ops.json` (и `data/effects.json`/`data/event_meta.json`
    для статов, времени и концовок);
  * тела ветвей выбора `OnChangeHistory` — с `data/event_branches.json` (+ статы из `effects.json`);
  * действия во вложенных подписках и `call`-методах — отдельно, как неавтоматизируемые (в данных их
    либо нет, либо они покрыты старой аппроксимацией).

Печатает сводку и пишет `tools/event_ops_audit.txt`.
"""
import collections
import glob
import json
import os
import re
import sys

import extract_event_ops as ex

AUDIT = 'tools/event_ops_audit.txt'
STAT_KINDS = {'stat', 'statmax', 'tdelta', 'time', 'ending', 'callending', 'notify', 'morning'}
BRANCH_FX = {'se', 'bgm', 'window', 'close', 'clean', 'anim', 'tweet', 'webcam'}
# классы, чьё поведение реализовано кодом, а не данными
CODE_COVERED = {
    'Event_CheckBGM': 'audio::mainloop_bgm (день/подписчики/хоррор)',
    'Event_Uzagarami_Dokuhaku': 'uzagarami.rs (уникальная реплика/очередь)',
}
# частичное покрытие кодом: данные/рантайм дополняют друг друга
NOTES = {
    'Scenario_loop1_day0_night_AfterHaisin': 'твит/статы дублированы в desktop.rs (after_tutorial_stream)',
}


def norm(op):
    return tuple(op)


def multiset(ops):
    return collections.Counter(norm(o) for o in ops)


def body_after(src, pos):
    b = src.find('{', pos)
    return src[b + 1:ex.match_brace(src, b) - 1] if b >= 0 else ''


def sources(cls, src):
    """Действия класса по местам: linear / branches / subscriptions / methods."""
    start = ex.method_body(src, 'startEvent') or ''
    linear = ex.collect(src, cls, ex.Report())
    branches = {}
    for m in re.finditer(r'x\.Value\.id == JineType\.(\w+)', start):
        branches.setdefault(m.group(1), [o for o in ex.ops_of_safe(body_after(start, m.end()), cls) if o[0] not in ex.SKIP_KINDS])
    subs = []
    for m in re.finditer(r'\.Subscribe\(', start):
        b = start.find('{', m.end())
        if b < 0:
            continue
        before = start[max(0, m.start() - 220):m.start()]
        if 'OnChangeHistory' in before:
            continue  # ветви выбора уже сверены отдельно
        what = 'свободный ввод (Message)' if '.Message' in before else 'подписка'
        subs += [(what, o) for o in ex.ops_of_safe(start[b + 1:ex.match_brace(start, b) - 1], cls) if o[0] in ex.FX_KINDS]
    methods = {}
    for m in re.finditer(r'\b(?:void|UniTask)\s+(\w+)\s*\(', src):
        name = m.group(1)
        if name == 'startEvent':
            continue
        mb = ex.method_body(src, name)
        if mb is None or 'StartOption' in mb or 'OnChangeHistory' in mb:
            continue
        fx = [o for o in ex.ops_of_safe(ex.strip_subscriptions(mb), cls) if o[0] in ex.FX_KINDS]
        if fx:
            methods[name] = fx
    return linear, branches, subs, methods


def load():
    return {
        'ops': json.load(open('data/event_ops.json', encoding='utf-8')),
        'branches': json.load(open('data/event_branches.json', encoding='utf-8')),
        'effects': json.load(open('data/effects.json', encoding='utf-8')),
        'meta': json.load(open('data/event_meta.json', encoding='utf-8')),
    }


def covered_kinds(data, cls):
    """Сколько каждого вида fx покрыто данными класса (event_ops + ветви)."""
    c = multiset(data['ops'].get(cls) or [])
    for ops in (data['branches'].get(cls) or {}).values():
        c.update(norm(o) for o in ops)
    return c


def main():
    data = load()
    lines = []
    miss_linear, miss_branch, manual, approx, code = [], [], [], [], []
    n_cls = 0
    for p in sorted(glob.glob('decomp/ngov3/Event_*.cs') + glob.glob('decomp/ngov3/Scenario_*.cs')
                    + glob.glob('decomp/ngov3/Status_*.cs') + glob.glob('decomp/ngov3/ChipGet_*.cs')):
        src = open(p, encoding='utf-8').read()
        m = ex.RE_CLASS.search(src)
        if not m:
            continue
        cls = m.group(1)
        n_cls += 1
        if cls in CODE_COVERED:
            code.append((cls, CODE_COVERED[cls]))
            continue
        linear, branches, subs, methods = sources(cls, src)
        effects = data['effects'].get(cls) or {}
        meta = data['meta'].get(cls) or {}
        have = covered_kinds(data, cls)
        for bgm in meta.get('bgm', []):
            have[norm(['bgm', bgm])] += 1

        # линейные fx
        lost = []
        for o in linear:
            if o[0] not in ex.FX_KINDS:
                continue
            key = norm(o)
            if have[key] > 0:
                have[key] -= 1
            else:
                lost.append(key)
        if lost:
            miss_linear.append((cls, lost))
        # линейные статы/время/концовки — как они покрыты
        st_miss = []
        stat_ops = multiset(o for o in linear if o[0] in STAT_KINDS)
        for key, n in stat_ops.items():
            if have[key] > 0:
                have[key] -= 1
            elif key[0] == 'stat' and (effects.get('always') or any(s[0] == key[1] for s in effects.get('always', []))):
                continue
            elif key[0] in ('tdelta', 'time') and effects.get('time'):
                continue
            elif key[0] == 'ending' and any(f[0] == 'nowEnding' for f in meta.get('flags', [])):
                continue
            else:
                st_miss.append(list(key))
        if st_miss:
            miss_linear.append((cls, [norm(o) for o in st_miss]))
        # ветви
        bmiss = []
        for opt, want in branches.items():
            got = multiset(data['branches'].get(cls, {}).get(opt) or [])
            lost = []
            for o in want:
                if o[0] not in BRANCH_FX:
                    continue
                if got[norm(o)] > 0:
                    got[norm(o)] -= 1
                else:
                    lost.append(norm(o))
            if lost:
                bmiss.append((opt, lost))
        if bmiss:
            miss_branch.append((cls, bmiss))
        # подписки/методы — неавтоматизируемые; уже покрытые данными не дублируем
        cov = covered_kinds(data, cls)
        for bgm in meta.get('bgm', []):
            cov[norm(['bgm', bgm])] += 1
        for what, o in subs:
            key = norm(o)
            if cov[key] > 0:
                cov[key] -= 1
                approx.append((cls, f'{what}: {o[0]}:{o[1]}'))
            else:
                manual.append((cls, f'{what}: {o[0]}:{o[1]}'))
        for name, fx in methods.items():
            for o in fx:
                key = norm(o)
                if cov[key] > 0:
                    cov[key] -= 1
                    approx.append((cls, f'метод {name}(): {o[0]}:{o[1]}'))
                else:
                    manual.append((cls, f'метод {name}(): {o[0]}:{o[1]}'))
    if code:
        lines.append('== Покрыто кодом (не данными) ==')
        for cls, how in code:
            lines.append(f'{cls}: {how}')
        lines.append('')
    lines.append(f'== Линейные действия без данных ({len(miss_linear)} классов) ==')
    for cls, lost in miss_linear:
        note = f' ({NOTES[cls]})' if cls in NOTES else ''
        lines.append(f'{cls}: ' + ', '.join(f'{o[0]}:{o[1]}' for o in lost) + note)
    lines.append('')
    lines.append(f'== Ветви без данных ({len(miss_branch)} классов) ==')
    for cls, bmiss in miss_branch:
        lines.append(f'{cls}: ' + '; '.join(f'{opt}: ' + ', '.join(f'{o[0]}:{o[1]}' for o in lost) for opt, lost in bmiss))
    lines.append('')
    lines.append(f'== Покрыто без отдельного места в event_ops (ветви/подписки/старый дамп, {len(approx)} упоминаний) ==')
    ap = collections.OrderedDict()
    for cls, what in approx:
        ap.setdefault(cls, []).append(what)
    for cls, items in ap.items():
        lines.append(f'{cls}: ' + '; '.join(items))
    lines.append('')
    lines.append(f'== Неавтоматизируемое: подписки и call-методы ({len(manual)} упоминаний) ==')
    by_cls = collections.OrderedDict()
    for cls, what in manual:
        by_cls.setdefault(cls, []).append(what)
    for cls, items in by_cls.items():
        lines.append(f'{cls}: ' + '; '.join(items))
    with open(AUDIT, 'w', encoding='utf-8') as f:
        f.write('Аудит побочных действий событий (исходник vs data/event_ops.json, event_branches.json):\n\n')
        f.write('\n'.join(lines) + '\n')
    print(f'классов: {n_cls}; код: {len(code)}; линейных дыр: {len(miss_linear)}; '
          f'ветвей с дырами: {len(miss_branch)}; неавтоматизируемых классов: {len(by_cls)}')
    print(f'→ {AUDIT}')


if __name__ == '__main__':
    sys.exit(main())

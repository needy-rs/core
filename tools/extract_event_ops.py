"""Извлекает побочные действия событий (`Event_*`/`Scenario_*`/`Status_*`/`ChipGet_*`) в data/event_ops.json.

Формат значения — список ops в порядке выполнения:
  ["jine", id] ["wait", "Constants.FAST"|"мс"] ["se"/"bgm"/"window"/"close"/"anim"/"tweet"/"clean"/"webcam", id]
  ["stat", имя, дельта] ["tdelta"/"time", n] ["ending", имя] ["notify", n] ["unclose", app]
  у любой op третий элемент — `cond` (`isHorror`, `stat:Stress>=10`) для блока под `if`.

Класс без `StartOption`/`OnChangeHistory` обрабатывается целиком: подписки `OnChangeHistory`/`Message`
и вложенные `ObserveEveryValueChanged` вырезаются, распознанные `if` разворачиваются в `cond`, нераспознанные
условия/циклы пропускаются и попадают в отчёт. Ветвящиеся классы (`StartOption`/`OnChangeHistory`) не
перегенерируются — их тела уже в data/event_branches.json; в отчёт идут оставшиеся линейные действия.

`jine` остаются только для пейсинга: реплики уже в data/scenarios.json и идут диалогом.
"""
import collections
import glob
import json
import os
import re
import sys

OUT = 'data/event_ops.json'
REPORT = 'tools/event_ops_report.txt'

RE_CLASS = re.compile(r'public\s+(?:sealed\s+|abstract\s+|partial\s+)*class\s+(\w+)\s*:\s*NgoEvent')
RE_METHOD = re.compile(r'\b(?:private|public|protected)\s+(?:async\s+)?(?:void|UniTask)\s+(\w+)\s*\(')

# (regex, функция) — op из вызова в исходнике
OPS = [
    (re.compile(r'AddJineHistory\(JineType\.(\w+)\)'), lambda m: ['jine', m.group(1)]),
    (re.compile(r'addEventSeparator\(JineType\.(\w+)\)'), lambda m: ['sep', m.group(1)]),
    (re.compile(r'PlaySeByType\(SoundType\.(\w+)'), lambda m: ['se', m.group(1)]),
    (re.compile(r'PlayBgmByType\(SoundType\.(\w+)'), lambda m: ['bgm', m.group(1)]),
    (re.compile(r'NewWindow\(AppType\.(\w+)'), lambda m: ['window', m.group(1)]),
    (re.compile(r'CloseApp\(AppType\.(\w+)'), lambda m: ['close', m.group(1)]),
    (re.compile(r'Clean(All|OnCommand)\(\)'), lambda m: ['clean', 'CleanAll' if m.group(1) == 'All' else 'CleanOnCommand']),
    (re.compile(r'AddQueueWithK(?:o|u)?soreps\(TweetType\.(\w+)'), lambda m: ['tweet', m.group(1)]),
    (re.compile(r'AddTweet\(TweetType\.(\w+)'), lambda m: ['tweet', m.group(1)]),
    # `SetBaseAnim` меняет `baseAnim` (её возвращает `PlayCurrentAnim` после каждого JINE),
    # `PlayAnim` — разовый клип; это разные эффекты в порте (`Fx::AnimBase`/`Fx::Anim`).
    (re.compile(r'SetBaseAnim\("(\w+)"\)'), lambda m: ['anim_base', m.group(1)]),
    (re.compile(r'PlayAnim\("(\w+)"\)'), lambda m: ['anim', m.group(1)]),
    (re.compile(r'WebCamManager>\.Instance\.GoOut\(\)'), lambda m: ['webcam', 'GoOut']),
    (re.compile(r'AddTimePassingNotifier\((\d+)\)'), lambda m: ['notify', int(m.group(1))]),
    (re.compile(r'UpdateStatus\(StatusType\.(\w+),\s*(-?\d+)\)'), lambda m: ['stat', m.group(1), int(m.group(2))]),
    (re.compile(r'UpdateStatusMaxToNumber\(StatusType\.(\w+),\s*(-?\d+)\)'), lambda m: ['statmax', m.group(1), int(m.group(2))]),
    (re.compile(r'TimeDelta\((-?\d+)\)'), lambda m: ['tdelta', int(m.group(1))]),
    (re.compile(r'\.timePassing\((\d*)\)'), lambda m: ['time', int(m.group(1) or 1)]),
    (re.compile(r'\.timePassingToNextMorning\(\)'), lambda m: ['morning', '']),
    (re.compile(r'nowEnding = EndingType\.(\w+)'), lambda m: ['ending', m.group(1)]),
    (re.compile(r'\bCallEnding\(\)'), lambda m: ['callending']),
]
RE_WAIT = re.compile(r'(?:DelaySkippable|UniTask\.Delay)\(([^()]*)\)')

RE_COND = [
    (re.compile(r'EventManager>\.Instance\.isHorror'), lambda m: 'isHorror'),
    (re.compile(r'GetStatus\(StatusType\.(\w+)\)\s*(==|!=|>=|<=|>|<)\s*(-?\d+)'), lambda m: f'stat:{m.group(1)}{m.group(2)}{m.group(3)}'),
    (re.compile(r'StatusType\.(\w+)\)?\s*\.?\s*(?:get\(\)|\.Value)?\s*(==|!=|>=|<=|>|<)\s*(-?\d+)'), lambda m: f'stat:{m.group(1)}{m.group(2)}{m.group(3)}'),
]

# op, которые не являются действиями: `stamp`/`sep` — диалог и разделители из scenarios.json,
# `call` — вызов метода класса (его тело разворачивается отдельно)
SKIP_KINDS = {'stamp', 'sep'}
# op с понятной рантайм-семантикой (остальное — статы/время/концовки — применяется другими данными)
FX_KINDS = {'se', 'bgm', 'window', 'close', 'clean', 'anim', 'anim_base', 'tweet', 'webcam'}
# op, которые вообще нечего хранить в event_ops (только для отчёта)
MEANINGFUL = FX_KINDS | {'stat', 'statmax', 'tdelta', 'time', 'morning', 'ending', 'callending', 'notify'}
# классы, линейную часть которых перегенерируем, даже если старый дамп содержал условные op:
# у Event_Dialog твит выбирается по `point` в `lastTweet()` (три твита подряд из старого дампа — ошибка).
LINEAR_OVERRIDE = {'Event_Dialog'}
# классы со специальной обработкой в порте: их данные не трогаем
MANUAL_KEEP = {'Scenario_loop1_day0_night_AfterHaisin'}


class Report:
    def __init__(self):
        self.lines = []

    def add(self, cls, reason):
        self.lines.append((cls, reason))

    def save(self):
        with open(REPORT, 'w', encoding='utf-8') as f:
            f.write('События с неавтоматизируемыми действиями (в event_ops.json не попали):\n\n')
            for cls, reason in self.lines:
                f.write(f'{cls}: {reason}\n')
        return len(self.lines)


def match_brace(src, i):
    """`src[i] == '{'` → позиция после парной `}`."""
    depth = 0
    while i < len(src):
        c = src[i]
        if c == '{':
            depth += 1
        elif c == '}':
            depth -= 1
            if depth == 0:
                return i + 1
        elif c == '"':
            i += 1
            while i < len(src) and src[i] != '"':
                i += 2 if src[i] == '\\' else 1
        i += 1
    return len(src)


def match_paren(src, i):
    """`src[i] == '('` → позиция после парной `)`."""
    depth = 0
    while i < len(src):
        c = src[i]
        if c == '(':
            depth += 1
        elif c == ')':
            depth -= 1
            if depth == 0:
                return i + 1
        elif c == '"':
            i += 1
            while i < len(src) and src[i] != '"':
                i += 2 if src[i] == '\\' else 1
        i += 1
    return len(src)


def skip_ws(src, i):
    while i < len(src):
        if src[i].isspace():
            i += 1
        elif src.startswith('//', i):
            j = src.find('\n', i)
            i = len(src) if j < 0 else j + 1
        elif src.startswith('/*', i):
            j = src.find('*/', i)
            i = len(src) if j < 0 else j + 2
        else:
            break
    return i


def statement_end(src, i):
    """Конец выражения: `;` вне (), [], {}."""
    par = brk = cur = 0
    while i < len(src):
        c = src[i]
        if c == '"':
            i += 1
            while i < len(src) and src[i] != '"':
                i += 2 if src[i] == '\\' else 1
            i += 1
            continue
        if c == '(':
            par += 1
        elif c == ')':
            par -= 1
        elif c == '[':
            brk += 1
        elif c == ']':
            brk -= 1
        elif c == '{':
            cur += 1
        elif c == '}':
            cur -= 1
        elif c == ';' and par == 0 and brk == 0 and cur == 0:
            return i
        i += 1
    return len(src)


def cond_of(text):
    """Условие `if` как строка cond: `isHorror`, `stat:X>=N`, конъюнкция через ` && `. None — не распознано."""
    parts = []
    for piece in text.split('&&'):
        piece = piece.strip().strip('()').strip()
        if not piece:
            continue
        for rx, fn in RE_COND:
            m = rx.search(piece)
            if m:
                parts.append(fn(m))
                break
        else:
            return None
    return ' && '.join(parts) if parts else None


def ops_of(stmt):
    out = []
    for rx, fn in OPS:
        for m in rx.finditer(stmt):
            op = fn(m)
            if op[0] not in SKIP_KINDS:
                out.append(op)
    if not out:
        m = RE_WAIT.search(stmt)
        if m:
            out.append(['wait', m.group(1).strip()])
    return out


def parse(src, i, end, out, cls, report, cond=None):
    """Рекурсивно разбирает блок `[i, end)` в ops. `cond` — условие объемлющего `if`."""
    while i < end:
        i = skip_ws(src, i)
        if i >= end:
            break
        m = re.match(r'if\s*\(', src[i:])
        if m:
            p = match_paren(src, i + m.end() - 1)
            ctext = cond_of(src[i + m.end():p - 1])
            body = skip_ws(src, p)
            if body < end and src[body] == '{':
                bend = match_brace(src, body)
                block, after = src[body + 1:bend - 1], bend
            else:
                send = statement_end(src, body)
                block, after = src[body:send], min(send + 1, end)
            if ctext is None:
                if any(ops_of(s) for s in block.split(';')):
                    report.add(cls, f'условие не распознано: if ({src[i + m.end():p - 1].strip()[:80]})')
            else:
                parse(block, 0, len(block), out, cls, report, cond=combine(cond, ctext))
            i = after
            continue
        m = re.match(r'(?:else|switch\s*\(|for\s*\(|foreach\s*\(|while\s*\()', src[i:])
        if m:
            body = skip_ws(src, i + m.end())
            if m.group(0).startswith(('switch', 'for', 'foreach', 'while')):
                p = match_paren(src, i + m.group(0).find('('))
                body = skip_ws(src, p)
            if body < end and src[body] == '{':
                bend = match_brace(src, body)
                block, after = src[body + 1:bend - 1], bend
            else:
                send = statement_end(src, body)
                block, after = src[body:send], min(send + 1, end)
            if any(x[0] in FX_KINDS for x in ops_of_safe(block, cls)):
                report.add(cls, f'{m.group(0).split("(")[0].strip()} с действиями пропущен: {block.strip().splitlines()[0][:80] if block.strip() else ""}')
            i = after
            continue
        m = re.match(r'StartOption\s*\(', src[i:])
        if m:
            i = skip_ws(src, match_paren(src, i + m.end() - 1))
            if i < end and src[i] == ';':
                i += 1
            continue
        send = statement_end(src, i)
        stmt = src[i:send]
        for op in ops_of(stmt):
            out.append(op + [cond] if cond else op)
        i = send + 1


def combine(a, b):
    return b if not a else f'{a} && {b}'


def ops_of_safe(block, cls):
    return [op for stmt in block.split(';') for op in ops_of(stmt)]


def strip_subscriptions(src):
    """Вырезает тела `<...>.Subscribe(...)` (ветви выбора и реактивные подписки)."""
    cuts = []
    for m in re.finditer(r'\.Subscribe\(', src):
        b = src.find('{', m.end())
        if b < 0:
            continue
        cuts.append((b, match_brace(src, b)))
    out, pos = [], 0
    for a, b in cuts:
        if a >= pos:
            out.append(src[pos:a])
            pos = b
    out.append(src[pos:])
    return ''.join(out)


def method_body(src, name):
    m = re.search(r'\b(?:void|UniTask)\s+' + re.escape(name) + r'\s*\(', src)
    if not m:
        return None
    b = src.find('{', m.end())
    return src[b + 1:match_brace(src, b) - 1] if b >= 0 else None


def collect(src, cls, report, seen=()):
    """Линейные ops: startEvent + вызванные им методы класса (без ветвлений)."""
    body = method_body(src, 'startEvent')
    if body is None:
        return []
    body = strip_subscriptions(body)
    out = []
    parse(body, 0, len(body), out, cls, report)
    # методы класса, которые не разворачиваются: их fx остаются в отчёте
    for name in set(re.findall(r'\b(\w+)\(\)', src)):
        if name in {'startEvent'}:
            continue
        mb = method_body(src, name)
        if mb is None or 'StartOption' in mb or 'OnChangeHistory' in mb:
            continue
        fx = [op for op in ops_of_safe(strip_subscriptions(mb), cls) if op[0] in FX_KINDS]
        if fx:
            report.add(cls, f'метод {name}() не разворачивается: ' + ', '.join(f'{o[0]}:{o[1]}' for o in fx))
    # вызовы методов этого класса (`eventContinue1()`), тело которых не ветвится
    for name in set(re.findall(r'\b(\w+)\(\);', body)):
        if name in seen or name == 'startEvent':
            continue
        mb = method_body(src, name)
        if mb is None:
            continue
        if 'StartOption' in mb or 'OnChangeHistory' in mb or '.Subscribe(' in mb:
            continue
        parse(strip_subscriptions(mb), 0, len(mb), out, cls, report, cond=None)
    return out


def trim(ops):
    """Убирает хвост после последнего осмысленного действия: jine/wait после него двигают только
    время уже завершённого события."""
    last = -1
    for i, o in enumerate(ops):
        if o[0] in MEANINGFUL:
            last = i
    return ops[:last + 1]


def main():
    apply = '--write' in sys.argv
    try:
        event_ops = json.load(open(OUT, encoding='utf-8'))
    except FileNotFoundError:
        event_ops = {}  # первый запуск: база ещё не создана
    branches = json.load(open('data/event_branches.json', encoding='utf-8'))
    report = Report()
    simple, branched = {}, {}
    for p in sorted(glob.glob('decomp/ngov3/Event_*.cs') + glob.glob('decomp/ngov3/Scenario_*.cs')
                    + glob.glob('decomp/ngov3/Status_*.cs') + glob.glob('decomp/ngov3/ChipGet_*.cs')):
        src = open(p, encoding='utf-8').read()
        m = RE_CLASS.search(src)
        if not m:
            continue
        cls = m.group(1)
        ops = extract(src, cls, report)
        if 'StartOption' in src or 'OnChangeHistory' in src:
            branched[cls] = ops
        else:
            simple[cls] = ops
    changed, kept, dropped = [], [], []
    for cls, ops in sorted({**simple, **branched}.items()):
        old = event_ops.get(cls)
        if old and cls in MANUAL_KEEP:
            continue
        if old and cls not in LINEAR_OVERRIDE:
            # старый дамп — линейный скан файла: линейная часть + хвосты call-методов + подписки.
            # Всё, что теперь покрыто линейной частью и ветвями, выкидываем; неразобранный остаток
            # (реактивные подписки, циклы) не теряем: у ветвящихся классов дописываем в конец,
            # у простых — оставляем старый дамп целиком.
            have = collections.Counter((o[0], o[1] if len(o) > 1 else '') for o in ops)
            for ev in (branches.get(cls) or {}).values():
                have.update((o[0], o[1]) for o in ev if len(o) >= 2)
            left = []
            for o in old:
                if o[0] not in FX_KINDS:
                    continue
                key = (o[0], o[1] if len(o) > 1 else '')
                if have[key] > 0:
                    have[key] -= 1
                else:
                    left.append(o)
            if left:
                kept.append((cls, [tuple(o) for o in left]))
                if cls not in branched:
                    continue
        if not any(o[0] in MEANINGFUL for o in ops):
            if old is not None:
                event_ops.pop(cls, None)
                dropped.append(cls)
            continue
        ops = trim(ops)
        if old != ops:
            changed.append(cls)
        event_ops[cls] = ops
    n_new = sum(1 for c in changed if c not in _OLD_SIMPLE)
    for cls, lost in kept:
        report.add(cls, 'fx из подписок/циклов: ' + ', '.join(f'{k}:{v}' for k, v in lost) +
                   ('' if cls in branched else ' (оставлен старый дамп целиком)'))
    if apply:
        json.dump(event_ops, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=0)
    n = report.save()
    fx = sum(1 for c in changed for o in event_ops[c] if o[0] in FX_KINDS)
    print(f'простых {len(simple)}, ветвящихся {len(branched)}; изменено {len(changed)} (новых {n_new}), fx-ops {fx}')
    print(f'оставлено старым (условные действия): {len(kept)}, удалено пустых: {len(dropped)}')
    print(f'кандидатов на ручной разбор: {n} → {REPORT}')
    if changed:
        print('изменены:', ', '.join(sorted(changed)))
    if not apply:
        print('(dry-run; запись — с --write)')


def extract(src, cls, report):
    """Линейные ops класса. Ветвящиеся классы — только код вне подписок выбора; их тела ветвей
    лежат в data/event_branches.json (`call`-методы по-прежнему не разворачиваются)."""
    if 'StartOption' in src or 'OnChangeHistory' in src:
        return trim(collect(src, cls, report))
    return trim(collect(src, cls, report))


_OLD_SIMPLE = {}


def _load_old():
    try:
        old = json.load(open(OUT, encoding='utf-8'))
    except FileNotFoundError:
        return
    for p in glob.glob('decomp/ngov3/Event_*.cs'):
        src = open(p, encoding='utf-8').read()
        m = RE_CLASS.search(src)
        if m and m.group(1) in old and 'StartOption' not in src and 'OnChangeHistory' not in src:
            _OLD_SIMPLE[m.group(1)] = old[m.group(1)]


if __name__ == '__main__':
    _load_old()
    main()

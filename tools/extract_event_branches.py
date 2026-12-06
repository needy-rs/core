"""Извлекает ветви выбора JINE-диалогов в data/event_branches.json.

Ветвь — тело подписки `OnChangeHistory.Where(x.Value.id == JineType.<опция>).Subscribe(async _ => ...)`
из декомпилированных `Event_*`/`Scenario_*`: последовательность операций, которую оригинал выполняет
после выбора варианта (реплики, паузы, статы, окна, звук, концовки). Ключ — id варианта (`*_Option*`),
значение — ops в порядке следования, формат как у data/event_ops.json:

  ["jine", id] ["wait", "Constants.FAST"|"мс"] ["stat", имя, дельта] ["tdelta", n]
  ["ending", имя] ["achv", ачивка] ["callending"] ["end"] ["call", метод]
  ["se"/"bgm"/"window"/"close"/"tweet"/"anim"/"sep"/"unclose", id] ["stamp"]

Распознанные `if` внутри ветви дают cond-суффикс у ops блока (isHorror, сравнение стата);
нераспознанное (счётчики, freeMessage, вызовы чужих API) — в tools/event_branches_report.txt,
в JSON не попадает. Тела вложенных `ObserveEveryValueChanged(...).Subscribe` разворачиваются
inline после остального тела; подписки `OnChangeHistory`/`Message` вырезаются целиком
(их ветви извлекаются отдельными проходами).
"""
import glob
import json
import os
import re

OUT = 'data/event_branches.json'
REPORT = 'tools/event_branches_report.txt'

RE_ID = re.compile(r'x\.Value\.id == JineType\.(\w+)')
RE_METHOD = re.compile(r'\b(?:private|public|protected)\s+(?:async\s+)?[\w<>\[\],\s]*?(\w+)\s*\(')
COMMON_MEMBERS = {'Awake', 'Start', 'Update', 'startEvent', 'OnDestroy', 'OnEnable', 'OnDisable'}

RE_OPS = [
    (re.compile(r'AddJineHistory\(JineType\.(\w+)\)'), lambda m: ['jine', m.group(1)]),
    (re.compile(r'NgoEvent\.DelaySkippable\(([^()]+)\)'), lambda m: ['wait', m.group(1).strip()]),
    (re.compile(r'UniTask\.Delay\((\d+)\)'), lambda m: ['wait', m.group(1)]),
    (re.compile(r'UpdateStatus\(StatusType\.(\w+),\s*(-?\d+)\)'), lambda m: ['stat', m.group(1), int(m.group(2))]),
    (re.compile(r'TimeDelta\((\d+)\)'), lambda m: ['tdelta', int(m.group(1))]),
    (re.compile(r'nowEnding = EndingType\.(\w+)'), lambda m: ['ending', m.group(1)]),
    (re.compile(r'CallEnding\(\)'), lambda m: ['callending']),
    (re.compile(r'AchievementStatsUpdater\.UpdateStats\("(\w+)"\)'), lambda m: ['achv', m.group(1)]),
    (re.compile(r'\bendEvent\(\)'), lambda m: ['end']),
    (re.compile(r'\bStartStamp\(\)'), lambda m: ['stamp']),
    (re.compile(r'addEventSeparator\(JineType\.(\w+)\)'), lambda m: ['sep', m.group(1)]),
    (re.compile(r'PlaySeByType\(SoundType\.(\w+)'), lambda m: ['se', m.group(1)]),
    (re.compile(r'PlayBgmByType\(SoundType\.(\w+)'), lambda m: ['bgm', m.group(1)]),
    (re.compile(r'NewWindow\(AppType\.(\w+)'), lambda m: ['window', m.group(1)]),
    (re.compile(r'Clean(All|OnCommand)\(\)'), lambda m: ['clean', 'CleanAll' if m.group(1) == 'All' else 'CleanOnCommand']),
    (re.compile(r'CloseApp\(AppType\.(\w+)'), lambda m: ['close', m.group(1)]),
    (re.compile(r'AddQueueWithK(?:o|u)?soreps\(TweetType\.(\w+)\)'), lambda m: ['tweet', m.group(1)]),
    (re.compile(r'AddTweet\(TweetType\.(\w+)\)'), lambda m: ['tweet', m.group(1)]),
    (re.compile(r'AddTimePassingNotifier\((\d+)\)'), lambda m: ['notify', int(m.group(1))]),
    (re.compile(r'WebCamManager>\.Instance\.GoOut\(\)'), lambda m: ['webcam', 'GoOut']),
    (re.compile(r'(?:SetBaseAnim|PlayAnim)\("(\w+)"\)'), lambda m: ['anim', m.group(1)]),
    (re.compile(r'Uncloseable\(AppType\.(\w+)\)'), lambda m: ['unclose', m.group(1)]),
]

# распознаваемые условия `if`: isHorror, сравнение стата с числом
RE_COND = [
    (re.compile(r'EventManager>\.Instance\.isHorror'), lambda m: 'isHorror'),
    (re.compile(r'StatusType\.(\w+)\)\s*\.?\s*(?:get\(\)|\.Value)?\s*(==|!=|>=|<=|>|<)\s*(\d+)'), lambda m: f'stat:{m.group(1)}{m.group(2)}{m.group(3)}'),
]


def lambda_body(src, start):
    """Тело блока, начинающегося с `{` на позиции start: (текст, позиция после закрывающей `}`)."""
    depth = 0
    i = start
    instr = False
    while i < len(src):
        c = src[i]
        if instr:
            if c == '\\':
                i += 2
                continue
            if c == '"':
                instr = False
        elif c == '"':
            instr = True
        elif c == '{':
            depth += 1
        elif c == '}':
            depth -= 1
            if depth == 0:
                return src[start + 1:i], i + 1
        i += 1
    return None, None


class Report:
    def __init__(self):
        self.lines = []

    def add(self, cls, opt, text):
        self.lines.append(f'{cls} {opt}: {text}')

    def save(self):
        with open(REPORT, 'w', encoding='utf-8') as f:
            f.write('Нераспознанное в ветвях JINE (в JSON не попало):\n\n')
            f.write('\n'.join(self.lines) + '\n')
        return len(self.lines)


def parse_ops(body, methods, cls, opt, report, method_bodies=None, depth=0):
    """ops тела ветви. Вложенные ObserveEveryValueChanged-подписки — inline,
    OnChangeHistory/Message-подписки и блоки StartOption/if — вырезаются целиком."""
    ops = []
    lines = [(m.start(), m.end(), m.group(0)) for m in re.finditer(r'[^\n]+', body)]
    i = 0
    while i < len(lines):
        s = lines[i][2].strip()
        if not s or s.startswith('//'):
            i += 1
            continue
        # известный шум: закрывашки блоков и элементы списков JineType
        if s in ('{', '}', '});', '}).AddTo(compositeDisposable);', ');') or re.fullmatch(r'JineType\.\w+,?', s):
            i += 1
            continue
        # блок StartOption(...) — регистрация следующей группы выбора, не эффект
        if 'StartOption' in s:
            while i < len(lines) and '});' not in lines[i][2]:
                i += 1
            i += 1
            continue
        # вложенная подписка: ObserveEveryValueChanged → inline, OnChangeHistory/Message → вырезать
        is_nested = ('ObserveEveryValueChanged' in s) or ('.Subscribe(' in s and ('OnChangeHistory' in s or '.Message' in s))
        if is_nested:
            j = body.find('.Subscribe(', lines[i][1])
            b = body.find('{', j)
            sub, end = lambda_body(body, b)
            if sub is None:
                report.add(cls, opt, f'не найдено тело вложенной подписки: {s[:80]}')
                i += 1
                continue
            if 'ObserveEveryValueChanged' in s:
                ops += [o for o in parse_ops(sub, methods, cls, opt, report, method_bodies, depth)]
            elif '.Message' in s:
                report.add(cls, opt, f'подписка Message (свободный ввод игрока) пропущена: {s[:60]}')
            # OnChangeHistory: ветви следующей группы извлекаются отдельным проходом
            i += 1
            while i < len(lines) and lines[i][0] < end:
                i += 1
            continue
        # `if (...)`: распознанное условие → cond у ops блока; иначе блок в отчёт
        if s.startswith('if (') or s.startswith('} else') or s.startswith('else'):
            cond = None
            for rc, fn in RE_COND:
                m = rc.search(s)
                if m:
                    cond = fn(m)
                    break
            if cond is None:
                report.add(cls, opt, f'условие не распознано, блок пропущен: {s[:90]}')
                cond = None
            b = body.find('{', lines[i][1])
            sub, end = lambda_body(body, b) if b != -1 else (None, None)
            if sub is not None:
                if cond:
                    for o in parse_ops(sub, methods, cls, opt, report, method_bodies, depth):
                        ops.append(o + [cond])
                else:
                    parse_ops(sub, methods, cls, opt, report, method_bodies, depth)
                i += 1
                while i < len(lines) and lines[i][0] < end:
                    i += 1
                continue
            # однострочный `if (…) statement;` без блока
            i += 1
            continue
        # op-строки идут раньше вызовов методов: `endEvent()`/`GoOut()` из базового класса — тоже op
        op = None
        for rx, fn in RE_OPS:
            m = rx.search(s)
            if m:
                op = fn(m)
                break
        if op is not None:
            ops.append(op)
            i += 1
            continue
        # вызов метода этого же класса: хвост диалога уже отражён в scenarios.json
        m = re.fullmatch(r'(?:await\s+)?(\w+)\(\);', s)
        if m and m.group(1) in methods:
            name = m.group(1)
            mb = (method_bodies or {}).get(name)
            # `*_pi`-ветвь играется линейно (единственная опция): хвост `call`-метода можно
            # развернуть на месте, если в нём нет своих ветвей выбора
            if (mb is not None and '_Option' not in opt and depth < 4
                    and 'StartOption' not in mb and 'OnChangeHistory' not in mb):
                sub = parse_ops(mb, methods, cls, opt, report, method_bodies, depth + 1)
                ops += [o for o in sub if o[0] != 'end']
            else:
                ops.append(['call', name])
            i += 1
            continue
        report.add(cls, opt, s[:110])
        i += 1
    return ops


def where_ids(cond):
    """Ключи ветви: все `x.Value.id == JineType.X` (могут идти через `||`). None — условие не по id."""
    ids = RE_ID.findall(cond)
    rest = re.sub(r'^\s*\(CollectionAddEvent<JineData>\s*\w+\)\s*=>', '', cond)
    rest = RE_ID.sub('', rest).replace('||', '').replace(' ', '').replace('(', '').replace(')', '')
    if ids and not rest:
        return ids
    return None


def method_bodies(src):
    out = {}
    for m in re.finditer(r'\b(?:void|UniTask)\s+(\w+)\s*\(', src):
        b = src.find('{', m.end())
        if b < 0:
            continue
        out[m.group(1)] = src[b + 1:lambda_body_end(src, b) - 1]
    return out


def lambda_body_end(src, start):
    depth = 0
    i = start
    while i < len(src):
        c = src[i]
        if c == '{':
            depth += 1
        elif c == '}':
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    return len(src)


def class_methods(src):
    """Методы события и базового `NgoEvent` (`GoOut`, `endEvent`, `DelaySkippable`, ...)."""
    base = open('decomp/ngov3/NgoEvent.cs', encoding='utf-8').read()
    names = set(RE_METHOD.findall(src)) | set(RE_METHOD.findall(base))
    return names - COMMON_MEMBERS


def main():
    report = Report()
    branches = {}
    n_files = 0
    for p in sorted(glob.glob('decomp/ngov3/Event_*.cs') + glob.glob('decomp/ngov3/Scenario_*.cs')):
        src = open(p, encoding='utf-8').read()
        if 'OnChangeHistory' not in src:
            continue
        cls = os.path.basename(p)[:-3]
        methods = class_methods(src)
        bodies = method_bodies(src)
        n_files += 1
        for m in re.finditer(r'OnChangeHistory\.Where\(', src):
            i = m.end()
            depth = 1
            while i < len(src):
                c = src[i]
                if c == '(':
                    depth += 1
                elif c == ')':
                    depth -= 1
                    if depth == 0:
                        break
                i += 1
            cond = src[m.end():i]
            ids = where_ids(cond)
            sm = re.match(r'\.Subscribe\(', src[i + 1:])
            if sm is None:
                continue
            if ids is None:
                report.add(cls, '?', f'условие не по id варианта, ветвь пропущена: {cond[:90]}')
                continue
            b = src.find('{', i + 1 + sm.end())
            body, _ = lambda_body(src, b)
            if body is None:
                report.add(cls, ids[0], 'тело ветви не найдено')
                continue
            ops = parse_ops(body, methods, cls, ids[0], report, bodies)
            for opt in ids:
                branches.setdefault(cls, {})[opt] = ops
    json.dump(branches, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=0)
    n = report.save()
    n_ops = sum(len(v) for c in branches.values() for v in c.values())
    print(f'{len(branches)} событий, {sum(len(c) for c in branches.values())} ветвей, {n_ops} ops, {n_files} файлов; {n} нераспознанных строк → {REPORT}')


if __name__ == '__main__':
    main()

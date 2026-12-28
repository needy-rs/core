import glob
import json
import os
import re

if __package__:
    from .event_report import save_report
else:
    from event_report import save_report

OUT = "data/event_branches.json"
REPORT = "tools/event_branches_report.txt"

RE_ID = re.compile(r"x\.Value\.id == JineType\.(\w+)")
RE_METHOD = re.compile(r"\b(?:private|public|protected)\s+(?:async\s+)?[\w<>\[\],\s]*?(\w+)\s*\(")
COMMON_MEMBERS = {"Awake", "Start", "Update", "startEvent", "OnDestroy", "OnEnable", "OnDisable"}

RE_OPS = [
    (
        re.compile(r'Find\("water"\)\.gameObject\.SetActive\(value: (true|false)\)'),
        lambda m: ["water", m.group(1) == "true"],
    ),
    (re.compile(r"MinifyApp\(AppType\.(\w+)"), lambda m: ["minify", m.group(1)]),
    (re.compile(r"disableAllCommands\(\)"), lambda m: ["commands", False]),
    (re.compile(r"\.shootTweetAll\(\)"), lambda m: ["shootTweets"]),
    (
        re.compile(r"PostEffectManager\.Instance\.AnmakuWeight\(1f\)"),
        lambda m: ["shader", "anmaku"],
    ),
    (re.compile(r"PostEffectManager\.Instance\.ResetShader\(\)"), lambda m: ["shader", "reset"]),
    (
        re.compile(r"WebCamManager>\.Instance\.(WatchSp|RandomizeAmeAnimation)\(\)"),
        lambda m: ["webcam", m.group(1)],
    ),
    (re.compile(r"\btimePassing\((\d+)\)"), lambda m: ["timePassing", int(m.group(1))]),
    (re.compile(r"\bpoint\+\+"), lambda m: ["point", 1]),
    (
        re.compile(
            r"ExecuteActionConfirmed\(ActionType\.\w+,\s*CmdType\.(\w+),\s*isEventCommand: true\)"
        ),
        lambda m: ["action", m.group(1)],
    ),
    (
        re.compile(r"SetShortcutState\(isEnable: (true|false)\)"),
        lambda m: ["shortcuts", m.group(1) == "true"],
    ),
    (re.compile(r"Uncloseable\(w\)"), lambda m: ["unclose", "GoOut"]),
    (
        re.compile(r"EventManager>\.Instance\.wishlist = (\d+)"),
        lambda m: ["wishlist", int(m.group(1))],
    ),
    (
        re.compile(r"UpdateStatusMaxToNumber\(StatusType\.(\w+),\s*(-?\d+)\)"),
        lambda m: ["statmax", m.group(1), int(m.group(2))],
    ),
    (re.compile(r"ClearEventQueue\(\)"), lambda m: ["clear"]),
    (re.compile(r"AddJineHistory\(JineType\.(\w+)\)"), lambda m: ["jine", m.group(1)]),
    (re.compile(r"NgoEvent\.DelaySkippable\(([^()]+)\)"), lambda m: ["wait", m.group(1).strip()]),
    (re.compile(r"UniTask\.Delay\((\d+)\)"), lambda m: ["wait", m.group(1)]),
    (
        re.compile(r"UpdateStatus\(StatusType\.(\w+),\s*(-?\d+)\)"),
        lambda m: ["stat", m.group(1), int(m.group(2))],
    ),
    (re.compile(r"TimeDelta\((\d+)\)"), lambda m: ["tdelta", int(m.group(1))]),
    (re.compile(r"nowEnding = EndingType\.(\w+)"), lambda m: ["ending", m.group(1)]),
    (re.compile(r"CallEnding\(\)"), lambda m: ["callending"]),
    (
        re.compile(r'AchievementStatsUpdater\.UpdateStats\("(\w+)"\)'),
        lambda m: ["achv", m.group(1)],
    ),
    (re.compile(r"\bendEvent\(\)"), lambda m: ["end"]),
    (re.compile(r"\bStartStamp\(\)"), lambda m: ["stamp"]),
    (re.compile(r"addEventSeparator\(JineType\.(\w+)\)"), lambda m: ["sep", m.group(1)]),
    (re.compile(r"PlaySeByType\(SoundType\.(\w+)"), lambda m: ["se", m.group(1)]),
    (re.compile(r"PlayBgmByType\(SoundType\.(\w+)"), lambda m: ["bgm", m.group(1)]),
    (re.compile(r"NewWindow\(AppType\.(\w+)"), lambda m: ["window", m.group(1)]),
    (
        re.compile(r"Clean(All|OnCommand)\(\)"),
        lambda m: ["clean", "CleanAll" if m.group(1) == "All" else "CleanOnCommand"],
    ),
    (re.compile(r"CloseApp\(AppType\.(\w+)"), lambda m: ["close", m.group(1)]),
    (
        re.compile(r"AddQueueWithK(?:o|u)?soreps\(TweetType\.(\w+)\)"),
        lambda m: ["tweet", m.group(1)],
    ),
    (re.compile(r"AddTweet\(TweetType\.(\w+)\)"), lambda m: ["tweet", m.group(1)]),
    (re.compile(r"AddTimePassingNotifier\((\d+)\)"), lambda m: ["notify", int(m.group(1))]),
    (re.compile(r"WebCamManager>\.Instance\.GoOut\(\)"), lambda m: ["webcam", "GoOut"]),
    (re.compile(r'SetBaseAnim\("(\w+)"\)'), lambda m: ["anim_base", m.group(1)]),
    (re.compile(r'PlayAnim\("(\w+)"\)'), lambda m: ["anim", m.group(1)]),
    (re.compile(r"Uncloseable\(AppType\.(\w+)\)"), lambda m: ["unclose", m.group(1)]),
]


RE_COND = [
    (re.compile(r"EventManager>\.Instance\.isHorror"), lambda m: "isHorror"),
    (
        re.compile(r"StatusType\.(\w+)\)\s*\.?\s*(?:get\(\)|\.Value)?\s*(==|!=|>=|<=|>|<)\s*(\d+)"),
        lambda m: f"stat:{m.group(1)}{m.group(2)}{m.group(3)}",
    ),
]


def lambda_body(src, start):

    depth = 0
    i = start
    instr = False
    while i < len(src):
        c = src[i]
        if instr:
            if c == "\\":
                i += 2
                continue
            if c == '"':
                instr = False
        elif c == '"':
            instr = True
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return src[start + 1 : i], i + 1
        i += 1
    return None, None


class Report:
    def __init__(self):
        self.lines = []

    def add(self, cls, opt, text):
        self.lines.append((cls, f"{opt}: {text}"))

    def save(self):
        return save_report(REPORT, "branches", self.lines)


def parse_ops(body, methods, cls, opt, report, method_bodies=None, depth=0):

    ops = []
    lines = [(m.start(), m.end(), m.group(0)) for m in re.finditer(r"[^\n]+", body)]
    i = 0
    while i < len(lines):
        s = lines[i][2].strip()
        if not s or s.startswith("//"):
            i += 1
            continue

        if s in ("{", "}", "});", "}).AddTo(compositeDisposable);", ");") or re.fullmatch(
            r"JineType\.\w+,?", s
        ):
            i += 1
            continue

        if "StartOption" in s:
            while i < len(lines) and "});" not in lines[i][2]:
                i += 1
            i += 1
            continue

        is_nested = ("ObserveEveryValueChanged" in s) or (
            ".Subscribe(" in s and ("OnChangeHistory" in s or ".Message" in s)
        )
        if is_nested:
            j = body.find(".Subscribe(", lines[i][0])
            b = body.find("{", j) if j >= 0 else -1
            sub, end = lambda_body(body, b) if b >= 0 else (None, None)
            if sub is None:
                report.add(cls, opt, f"не найдено тело вложенной подписки: {s}")
                i += 1
                continue
            if "ObserveEveryValueChanged" in s:
                if "_notiferParent.childCount" in s:
                    ops.append(["drain", "notifications"])
                elif "_tweetQueue.Count" in s:
                    ops.append(["drain", "tweets"])
                ops += [o for o in parse_ops(sub, methods, cls, opt, report, method_bodies, depth)]
            elif ".Message" in s:
                report.add(cls, opt, f"подписка Message (свободный ввод игрока) пропущена: {s}")

            i += 1
            while i < len(lines) and lines[i][0] < end:
                i += 1
            continue

        if s.startswith("if (") or s.startswith("} else") or s.startswith("else"):
            cond = None
            for rc, fn in RE_COND:
                m = rc.search(s)
                if m:
                    cond = fn(m)
                    break
            if cond is None:
                report.add(cls, opt, f"условие не распознано, блок пропущен: {s}")
                cond = None
            b = body.find("{", lines[i][1])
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

            i += 1
            continue

        op = None
        if cls == "Scenario_horror_day4_day_hakkyoed" and "ResetShaderCalmly()" in s:
            ops.append(["shader_calm", "16"])
            i += 1
            continue
        if cls == "Scenario_horror_day4_day_hakkyoed" and "SetShader(EffectType.Psyche)" in s:
            ops.append(["shader_set", "Psyche"])
            i += 1
            continue
        if cls == "Scenario_horror_day5_day" and "}, 1f, 2.2f).SetEase" in s:
            ops.append(["wait", "2200"])
            i += 1
            continue
        for rx, fn in RE_OPS:
            m = rx.search(s)
            if m:
                op = fn(m)
                break
        if op is not None:
            if op[0] != "shortcuts" or cls in ("Event_LoveJINE", "Event_Okusan"):
                ops.append(op)
            i += 1
            continue

        m = re.fullmatch(r"(?:await\s+)?(\w+)\(\);", s)
        if m and m.group(1) in methods:
            name = m.group(1)
            mb = (method_bodies or {}).get(name)

            if (
                mb is not None
                and "_Option" not in opt
                and depth < 4
                and "StartOption" not in mb
                and "OnChangeHistory" not in mb
            ):
                sub = parse_ops(mb, methods, cls, opt, report, method_bodies, depth + 1)
                ops += [o for o in sub if o[0] != "end"]
            else:
                ops.append(["call", name])
            i += 1
            continue
        report.add(cls, opt, s)
        i += 1
    return ops


def where_ids(cond):

    ids = RE_ID.findall(cond)
    rest = re.sub(r"^\s*\(CollectionAddEvent<JineData>\s*\w+\)\s*=>", "", cond)
    rest = RE_ID.sub("", rest).replace("||", "").replace(" ", "").replace("(", "").replace(")", "")
    if ids and not rest:
        return ids
    return None


def method_bodies(src):
    out = {}
    for m in re.finditer(r"\b(?:void|UniTask)\s+(\w+)\s*\(", src):
        b = src.find("{", m.end())
        if b < 0:
            continue
        out[m.group(1)] = src[b + 1 : lambda_body_end(src, b) - 1]
    return out


def lambda_body_end(src, start):
    depth = 0
    i = start
    while i < len(src):
        c = src[i]
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    return len(src)


def class_methods(src):

    base = open("decomp/ngov3/NgoEvent.cs", encoding="utf-8").read()
    names = set(RE_METHOD.findall(src)) | set(RE_METHOD.findall(base))
    return names - COMMON_MEMBERS


def main():
    report = Report()
    branches = {}
    n_files = 0
    for p in sorted(glob.glob("decomp/ngov3/Event_*.cs") + glob.glob("decomp/ngov3/Scenario_*.cs")):
        src = open(p, encoding="utf-8").read()
        if "OnChangeHistory" not in src:
            continue
        cls = os.path.basename(p)[:-3]
        methods = class_methods(src)
        bodies = method_bodies(src)
        n_files += 1
        for method in bodies.values():
            for subscription in re.finditer(r"OnChangeHistory\.Subscribe\(", method):
                prefix = method[: subscription.start()]
                options = list(
                    re.finditer(r"StartOption\(new List<JineType>\s*\{([^}]+)\}", prefix)
                )
                if not options:
                    continue
                ids = re.findall(r"JineType\.(\w+)", options[-1].group(1))
                b = method.find("{", subscription.end())
                body, _ = lambda_body(method, b)
                if body is None or not ids:
                    continue
                ops = parse_ops(body, methods, cls, ids[0], report, bodies)
                for opt in ids:
                    branches.setdefault(cls, {})[opt] = ops
        for m in re.finditer(r"OnChangeHistory\.Where\(", src):
            i = m.end()
            depth = 1
            while i < len(src):
                c = src[i]
                if c == "(":
                    depth += 1
                elif c == ")":
                    depth -= 1
                    if depth == 0:
                        break
                i += 1
            cond = src[m.end() : i]
            ids = where_ids(cond)
            sm = re.match(r"\.Subscribe\(", src[i + 1 :])
            if sm is None:
                continue
            if ids is None:
                report.add(cls, "?", f"условие не по id варианта, ветвь пропущена: {cond}")
                continue
            b = src.find("{", i + 1 + sm.end())
            body, _ = lambda_body(src, b)
            if body is None:
                report.add(cls, ids[0], "тело ветви не найдено")
                continue
            ops = parse_ops(body, methods, cls, ids[0], report, bodies)
            for opt in ids:
                branches.setdefault(cls, {})[opt] = ops
    json.dump(branches, open(OUT, "w", encoding="utf-8"), ensure_ascii=False, indent=0)
    n = report.save()
    n_ops = sum(len(v) for c in branches.values() for v in c.values())
    print(
        f"{len(branches)} событий, {sum(len(c) for c in branches.values())} ветвей, "
        f"{n_ops} ops, {n_files} файлов; требуют проверки: {n} → {REPORT}"
    )


if __name__ == "__main__":
    main()

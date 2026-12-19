import glob, json, os, re
S = r"SingletonMonoBehaviour<EventManager>\.Instance\."
flag_re = re.compile(S + r"(\w+) = ([^;]+);")


def strip_subscribe_bodies(src):


    out, pos = [], 0
    while True:
        j = src.find(".Subscribe(", pos)
        if j == -1:
            out.append(src[pos:])
            return "".join(out)
        k = j + len(".Subscribe(")
        depth, brace = 1, -1
        while k < len(src):
            c = src[k]
            if c == "(":
                depth += 1
            elif c == ")":
                depth -= 1
                if depth == 0:
                    break
            elif c == "{" and depth == 1:
                brace = k
                break
            k += 1
        if brace == -1:
            out.append(src[pos : j + 1])
            pos = j + 1
            continue
        d, i, instr = 0, brace, False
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
                d += 1
            elif c == "}":
                d -= 1
                if d == 0:
                    break
            i += 1
        out.append(src[pos : brace + 1])
        pos = i + 1
next_re = re.compile(r"(?:AddEvent|AddEventQueue)<(\w+)>\(\)")
nexts_s = re.compile(r'(?:AddEvent|AddEventQueue)\("(\w+)"\)')
bgm_re = re.compile(r"PlayBgmByType\(SoundType\.(\w+)")
tip_re = re.compile(r"ShowTutorial\(TooltipType\.(\w+)")
out = {}
for p in sorted(glob.glob("decomp/ngov3/*.cs")):
    t = open(p, encoding="utf-8").read()
    m = re.search(r"class (\w+) : NgoEvent", t)
    if not m:
        continue
    name = m.group(1)


    t_flags = strip_subscribe_bodies(t)
    flags = []
    for k, v in flag_re.findall(t_flags):
        v = v.strip()
        if k in ("executingAction",):
            continue
        flags.append([k, v])
    nx = [n for n in next_re.findall(t) if n not in ("JineData",)] + nexts_s.findall(t)
    meta = {
        "flags": flags,
        "next": nx,
        "bgm": list(dict.fromkeys(bgm_re.findall(t))),
        "tooltips": list(dict.fromkeys(tip_re.findall(t))),
        "day_passing": "DayPassing" in t and "AddEvent" in t,
    }
    if name == "Event_tekiTalk":
        literals = re.findall(r'AddJineHistoryFromString\(\s*("(?:[^"\\]|\\.)*")\s*\)', t)
        if len(literals) != 1:
            raise ValueError(f"{name}: expected one literal JINE message")
        meta["jine_text"] = json.loads(literals[0])
    if name in ("Action_PlayMakeLove", "Action_PlayKimeLove"):
        conditional_flags = [f for f in flags if f == ["nowEnding", "EndingType.Ending_Lust"]]
        conditional_next = [n for n in nx if n == "Ending_Lust"]
        meta["flags"] = [f for f in flags if f not in conditional_flags]
        meta["next"] = [n for n in nx if n not in conditional_next]
        meta["love_ending_flags"] = conditional_flags
        meta["love_ending_next"] = conditional_next
    if any(meta.values()):
        out[name] = meta
json.dump(out, open("data/event_meta.json", "w"))
allc = len(glob.glob("decomp/ngov3/*.cs"))
nev = sum(1 for p in glob.glob("decomp/ngov3/*.cs") if re.search(r"class \w+ : NgoEvent", open(p, encoding="utf-8").read()))
print("NgoEvent classes:", nev, "| with meta:", len(out))
import collections
print(collections.Counter(k for v in out.values() for k, _ in v["flags"]).most_common(20))
print("with next:", sum(1 for v in out.values() if v["next"]), "bgm:", sum(1 for v in out.values() if v["bgm"]), "tips:", sum(1 for v in out.values() if v["tooltips"]))

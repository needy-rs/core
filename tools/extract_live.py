import glob, json, os, re

def split_args(s):
    out, depth, cur, instr = [], 0, "", False
    i = 0
    while i < len(s):
        c = s[i]
        if instr:
            cur += c
            if c == "\\":
                cur += s[i + 1]; i += 1
            elif c == '"':
                instr = False
        elif c == '"':
            instr = True; cur += c
        elif c in "([{<":
            depth += 1; cur += c
        elif c in ")]}>":
            depth -= 1; cur += c
        elif c == "," and depth == 0:
            out.append(cur.strip()); cur = ""
        else:
            cur += c
        i += 1
    if cur.strip():
        out.append(cur.strip())
    return out

def text_ids(expr):
    """TenTalk("x", _lang) / Kome("x", _lang) / строки, склеенные через ___ -> список id."""
    ids = re.findall(r'NgoEx\.(?:TenTalk|Kome|KusoTalk)\("([^"]+)"', expr)
    return ids

def parse_playing(inner):
    a = split_args(inner)
    named = {}
    pos = []
    for x in a:
        m = re.match(r"^(\w+):\s*(.*)$", x, re.S)
        if m and m.group(1) in ("isJimaku", "isBadComment", "isLoopAnim", "startRead", "isloop", "color", "showAnti", "antiComment"):
            named[m.group(1)] = m.group(2)
        else:
            pos.append(x)
    if "startRead" in named:
        return {"k": "read"}
    if len(pos) == 1 and not named:
        m = re.match(r'^"(\w*)"$', pos[0])
        if m:
            return {"k": "mob", "pos": m.group(1)}
    if pos and pos[0].startswith("SoundType."):
        return {"k": "sound", "id": pos[0][len("SoundType."):], "loop": (pos[1] if len(pos) > 1 else named.get("isloop", "false")) in ("true",)}
    if pos and pos[0].startswith("ChanceEffectType."):
        return {"k": "effect", "id": pos[0][len("ChanceEffectType."):], "inout": pos[1].strip('"') if len(pos) > 1 else ""}
    jim = named.get("isJimaku") or ""
    if not jim and pos and pos[0] in ("true", "false"):
        jim = pos.pop(0)
    bad = "isBadComment" in named
    if pos and pos[0] in ("true", "false") and "isBadComment" not in named:
        pass
    # положения: nakami, [difftype, delta, additional, henji, henjiAnim, animation, isLoopAnim, color]
    nakami = pos[0] if pos else '""'
    rest = pos[1:]
    d = {"k": "jimaku" if jim == "true" else "comment", "text": text_ids(nakami), "bad": bad}
    if bad and rest:
        pass
    if len(rest) >= 3 and rest[0].startswith("StatusType."):
        d["stat"] = rest[0][len("StatusType."):]
        d["delta"] = int(rest[1]); d["add"] = int(rest[2])
        d["henji"] = text_ids(rest[3]) if len(rest) > 3 else []
        d["henji_anim"] = re.findall(r'"([^"]*)"', rest[4]) if len(rest) > 4 else []
        d["anim"] = re.findall(r'"([^"]*)"', rest[5]) if len(rest) > 5 else []
    if "isLoopAnim" in named:
        d["loop"] = named["isLoopAnim"] == "true"
    # `Playing` по умолчанию `Tension/1` (обычный комментарий), `isBadComment` — `Stress/-1`.
    # Эти поля нужны `LiveComment.sakujo` (`delta != 0 && diffStatusType != Tension`)
    if d["k"] == "comment":
        if bad:
            d["stat"] = "Stress"
            d["delta"] = -1
        elif "stat" not in d:
            d["stat"] = "Tension"
            d["delta"] = 1
    if "color" in named:
        d["color"] = named["color"].replace("SuperchatType.", "")
    elif rest and rest[-1].startswith("SuperchatType."):
        d["color"] = rest[-1].replace("SuperchatType.", "")
    if not d["text"]:
        lit = re.findall(r'"([^"]*)"', nakami)
        if lit and lit != [""]:
            d["literal"] = lit
    return d

out = {}
for p in sorted(glob.glob("decomp/ngov3/*.cs")):
    t = open(p, encoding="utf-8").read()
    m = re.search(r"class (\w+) : LiveScenario", t)
    if not m:
        continue
    name = m.group(1)
    title = re.search(r"title = ([^;]+);", t)
    items = []
    for pm in re.finditer(r"playing\.Add\(new Playing\((.*)\)\);", t):
        items.append(parse_playing(pm.group(1)))
    out[name] = {"title": text_ids(title.group(1)) if title else [], "items": items}
json.dump(out, open("data/live_scenarios.json", "w"), ensure_ascii=False)
n = sum(len(v["items"]) for v in out.values())
import collections
print(len(out), "scenarios;", n, "items;", collections.Counter(i["k"] for v in out.values() for i in v["items"]))
z = out["Netatip_Zatudan_Level1"]
print(z["title"], len(z["items"]), z["items"][:4], z["items"][-3:])

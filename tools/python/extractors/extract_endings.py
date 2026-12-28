import glob, json, os, re

CONST = {"FAST": 1100, "MIDDLE": 2200, "SLOW": 4400}


def wait_ms(expr):
    expr = expr.strip()
    m = re.match(r"^(\d+)(?:,|$)", expr)
    if m:
        return int(m.group(1))
    for k, v in CONST.items():
        mm = re.match(r"^Constants\." + k + r"(?:\s*/\s*(\d+))?(?:\s*\*\s*(\d+))?", expr)
        if mm:
            val = v
            if mm.group(1):
                val //= int(mm.group(1))
            if mm.group(2):
                val *= int(mm.group(2))
            return val
    return None


def parse_body(body):
    cues = []

    option_open = False
    kept_option_handler = False
    skip_handler = False

    text_vars = {}
    loop_repeat = 1
    for raw in body.split("\n"):
        ln = raw.strip()
        if skip_handler:
            if ln.startswith("})"):
                skip_handler = False
            continue
        if not ln or ln.startswith("//"):
            continue
        m = re.search(r"string (\w+) = NgoEx\.SystemTextFromType\(SystemTextType\.(\w+)", ln)
        if m:
            text_vars[m.group(1)] = m.group(2)
            continue
        m = re.search(r"for \(int \w+ = 0; \w+ < (\d+);", ln)
        if m:
            loop_repeat = max(1, int(m.group(1)))
            continue
        m = re.search(r"StartPoem\((\w+)\)", ln)
        if m:
            cues.append({"poem": text_vars.get(m.group(1), m.group(1))})
            continue
        if re.search(r"CleanPoem\(\)", ln):
            cues.append({"poem_clean": True})
            continue
        m = re.search(r"AddJineHistoryFromString\((\w+)\)", ln)
        if m and m.group(1) in text_vars:
            cues.append({"jine_raw": text_vars[m.group(1)], "jine_raw_count": loop_repeat})
            loop_repeat = 1
            continue
        if option_open and ".OnChangeHistory.Where(" in ln and ".Subscribe(" in ln:
            if kept_option_handler:
                skip_handler = True
                continue
            kept_option_handler = True
        m = re.search(r"AddJineHistory\(JineType\.(\w+)\)", ln)
        if m:
            cues.append({"jine": m.group(1)})
            continue
        m = re.search(r"AddQueueWithKusoreps\(TweetType\.(\w+)(?:,\s*new List<KusoRepType>)?", ln)
        if m:
            c = {"tweet": m.group(1)}
            if "new List<KusoRepType>" in ln:
                c["kuso"] = []
            cues.append(c)
            continue
        m = re.search(r"AddTweet\(TweetType\.(\w+)\)", ln)
        if m:
            cues.append({"tweet": m.group(1)})
            continue
        m = re.search(r"KusoRepType\.(\w+)", ln)
        if m and cues and "kuso" in cues[-1]:
            cues[-1]["kuso"].append(m.group(1))
            continue
        m = re.search(r"PlayBgmByType\(SoundType\.(\w+)(?:,\s*isLoop:\s*(true|false))?", ln)
        if m:
            cues.append({"bgm": m.group(1), "loop": m.group(2) == "true"})
            continue
        m = re.search(r"StopByType\(SoundType\.(\w+)", ln)
        if m:
            cues.append({"stop_se": m.group(1)})
            continue
        if re.search(r"StopBgm\(\)|StopAll\(\)", ln):
            c = {"stop_audio": True}
            if "StopAll()" in ln:
                c["stop_all"] = True
            cues.append(c)
            continue
        m = re.search(r"PlaySeByType\(SoundType\.(\w+)", ln)
        if m:
            cues.append({"se": m.group(1)})
            continue
        m = re.search(r"(?:UniTask\.Delay|DelaySkippable)\(([^;]*)\);", ln)
        if m:
            w = wait_ms(m.group(1))
            cues.append({"wait": w if w is not None else m.group(1)})
            continue
        m = re.search(r"SetShader\(EffectType\.(\w+)\)", ln)
        if m:
            cues.append({"shader": m.group(1)})
            continue
        if re.search(r"ResetShader", ln):
            cues.append({"shader": "None"})
            continue
        m = re.search(r"NewWindow\(AppType\.(\w+)", ln)
        if m:
            cues.append({"window": m.group(1)})
            continue
        m = re.search(r"CloseApp\(AppType\.(\w+)\)", ln)
        if m:
            cues.append({"close": m.group(1)})
            continue
        m = re.search(r"AddMaturoNotifier\(\)", ln)
        if m:
            cues.append({"maturo": True})
            continue
        m = re.search(r"StartOption\(new List<JineType> \{(.+)\}\)", ln)
        if m:
            cues.append({"option": re.findall(r"JineType\.(\w+)", m.group(1))})
            option_open = True
            kept_option_handler = False
            continue
        m = re.search(r"StartOption\(new List<JineType>", ln)
        if m:
            cues.append({"option": []})
            option_open = True
            kept_option_handler = False
            continue
        if re.search(r"WindowManager>\.Instance\.CleanAll\(\)", ln):
            cues.append({"close_all": True})
            continue
        if "yearsPass(" in ln:
            cues.append({"years_pass": "isBackObi: false" not in ln})
            continue
        m = re.search(r"StatusManager>\.Instance\.timePassing\((\d*)\)", ln)
        if m:
            cues.append({"time_passing": int(m.group(1) or 1)})
            continue
        m = re.search(r"AddEvent(?:Queue)?<(Ending_\w+|Action_\w+)>\(\)", ln)
        if m:
            cues.append({"queue_event": m.group(1)})
            continue
        m = re.search(r"StartOption\((\w+)\)", ln)
        if m:
            cues.append({"option_var": m.group(1)})
            continue
        if cues and "option" in cues[-1] and re.match(r"^JineType\.(\w+),?$", ln):
            cues[-1]["option"].append(re.match(r"^JineType\.(\w+)", ln).group(1))
            continue
        m = re.search(r"UpdateStats\(\"(\w+)\"\)", ln)
        if m:
            cues.append({"achievement": m.group(1)})
            continue
        m = re.search(r"nowEnding = EndingType\.(\w+)", ln)
        if m:
            cues.append({"now_ending": m.group(1)})
            continue
        m = re.search(r"\.alpha = AlphaType\.(\w+)", ln)
        if m:
            cues.append({"alpha": m.group(1)})
            continue
        m = re.search(r"\.alphaLevel = (\d+)", ln)
        if m:
            cues.append({"alpha_level": int(m.group(1))})
            continue
        m = re.search(r"SetBaseAnim\(\"(\w+)\"\)|PlayAnim\(\"(\w+)\"\)", ln)
        if m:
            cues.append({"anim": m.group(1) or m.group(2)})
            continue
        m = re.search(
            r"UpdateStatusToNumber\(StatusType\.(\w+),\s*(?:Random\.Range\((\d+), (\d+)\)|(\d+))\)",
            ln,
        )
        if m:
            cues.append(
                {
                    "set_stat": m.group(1),
                    "range": [int(m.group(2)), int(m.group(3))] if m.group(2) else None,
                    "value": int(m.group(4)) if m.group(4) else None,
                }
            )
            continue
        m = re.match(r"^(?:await\s+|_ = )?(\w+)\((?:token|true|false|)\)(?:\.Forget\(\))?;$", ln)
        if (
            m
            and m.group(1)[0].isupper()
            or (m and m.group(1) in ("night", "hibi", "hutuutumannai"))
        ):
            cues.append({"call": m.group(1)})
            continue
        m = re.match(r"^(?:await\s+)?(?:this\.)?(\w+)\(\);$", ln)
        if m and m.group(1) not in ("endEvent", "Forget"):
            cues.append({"call": m.group(1)})
            continue
        if re.search(r"\bendEvent\(\)", ln):
            cues.append({"end": True})
            continue

    deduped = []
    for c in cues:
        if deduped and "call" in c and c == deduped[-1]:
            continue
        deduped.append(c)
    return deduped


out = {}
for p in sorted(glob.glob("decomp/ngov3/Ending_*.cs")):
    cls = os.path.basename(p)[:-3]
    t = open(p, encoding="utf-8").read()
    methods = {}
    for m in re.finditer(
        r"\n\t(?:public|private|protected)(?: override)?(?: "
        r"async)? (?:UniTask(?:Void)?|void|\w+) (\w+)\([^\n]*\)\n\t\{\n(.*?)\n\t\}",
        t,
        re.S,
    ):
        cues = parse_body(m.group(2))
        if cues:
            methods[m.group(1)] = cues
    if methods:
        out[cls] = methods
json.dump(out, open("data/ending_scripts.json", "w"), ensure_ascii=False)
import collections

cnt = collections.Counter(k for ms in out.values() for cs in ms.values() for c in cs for k in c)
print(len(out), "ending classes;", sum(len(m) for m in out.values()), "methods;", dict(cnt))
print(json.dumps(out["Ending_Normal"]["Seikai"]))

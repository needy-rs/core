import json
import re
import sys
from collections import Counter
from pathlib import Path


ROOT = Path(__file__).resolve().parents[3]
CS = ROOT / "decomp/ngov3"
BASE = (
    "protected override void Awake()",
    "base.Awake();",
    "public override async UniTask StartScenario()",
    "await base.StartScenario();",
)
TALK = r'NgoEx\.TenTalk\("(\w+)", _lang\)'
PART = TALK.replace(r"(\w+)", r"\w+")
TEXT = re.compile(
    r"isJimaku: (true|false), (isBadComment: true, )?"
    r'(?:NgoEx\.(Kome|TenTalk)\("(\w+)", _lang\)|"([^"]*)")'
    r"(?:, StatusType\.(\w+)(?:, (-?\d+)(?:, (-?\d+), "
    rf'(""|{PART}(?: \+ "___" \+ {PART})*)'
    r'(?:, "([^"]*)"(?:, "([^"]*)"(?:, isLoopAnim: (true|false))?)?)?'
    r"(?:, SuperchatType\.(\w+), showAnti: true, " + TALK + r")?)?)?)?"
)


def cue(args):
    if args == "startRead: true":
        return dict(k="read")
    m = re.fullmatch(r'"(first|middle|last|rainbow)"', args)
    if m:
        return dict(k="mob", pos=m[1])
    m = re.fullmatch(r"SoundType\.(\w+), isloop: (true|false)", args)
    if m:
        return dict(k="sound", id=m[1], loop=m[2] == "true")
    m = re.fullmatch(r'ChanceEffectType\.(\w+), "(\w+)"', args)
    if m:
        return dict(k="effect", id=m[1], inout=m[2])
    m = TEXT.fullmatch(args)
    if not m:
        return None
    jim, bad, table, key, literal, stat, delta, add, reply, reaction, anim, loop, color, anti = (
        m.groups()
    )
    caption = jim == "true"
    if table and table != ("TenTalk" if caption else "Kome"):
        return None
    row = dict(k="jimaku" if caption else "comment", text=[key] if key else [], bad=bool(bad))
    if literal:
        row["literal"] = [literal]
    if stat or not caption:
        row.update(
            stat="Stress" if bad else stat or "Tension", delta=-1 if bad else int(delta or 1)
        )
    if add:
        row.update(
            add=int(add),
            henji=re.findall(TALK, reply),
            henji_anim=[] if reaction is None else [reaction],
            anim=[] if anim is None else [anim],
        )
    if loop:
        row["loop"] = loop == "true"
    if anti:
        if color != "White":
            return None
        row["anti"] = [anti]
    return row


def sources():
    result = {}
    for path in sorted(CS.glob("*.cs")):
        text = path.read_text(encoding="utf-8-sig")
        for name in re.findall(r"\bclass\s+(\w+)\s*:\s*LiveScenario\b", text):
            if name in result or name != path.stem:
                raise ValueError(f"Unexpected class layout: {path}")
            result[name] = [s.strip() for s in text.splitlines() if s.strip()]
    return result


def overrides():
    rust = (ROOT / "src/live.rs").read_text()

    def body(name):
        return rust.split(f"pub fn scenario_{name}(", 1)[1].split("\n}", 1)[0]

    def mapping(name):
        return {
            key: value
            for keys, value in re.findall(r'(["\w|\s]+)=>\s*(?:\{\s*)?"(\w+)"', body(name))
            for key in re.findall(r'"(\w+)"', keys)
        }

    def names(name):
        return set(re.findall(r'"(\w+)"', body(name)))

    if "!matches!" not in body("bgm_looped"):
        raise ValueError("Review BGM loop predicate")
    bgm, once = mapping("bgm"), names("bgm_looped")
    follow = mapping("next")
    desktop = (ROOT / "src/bin/desktop/broadcast_frame.rs").read_text()
    tutorial = re.search(
        r"else if tutorial_stream \|\| ended_scenario.as_deref\(\) == "
        r'Some\("Haishin_Day0"\) \{[^}]*?enq\([^;]*?"(\w+)"\);',
        desktop,
    )
    if tutorial:
        follow["Haishin_Day0"] = tutorial[1]
    return {
        "bgm": {k: (v, k not in once) for k, v in bgm.items()},
        "next": follow,
        "uncontrollable": dict.fromkeys(names("uncontrollable"), True),
        "oiwai": dict.fromkeys(names("oiwai"), True),
    }


def inspect(lines):
    cues, extra, flags, titles = [], [], {}, []
    for line in lines:
        if line in BASE or line in ("{", "}", "_Live.EndHaishin();"):
            continue
        if line.startswith(("namespace ", "public class ", "using ")):
            continue
        m = re.fullmatch(r"playing\.Add\(new Playing\((.*)\)\);", line)
        if m:
            cues.append(cue(m[1]))
            continue
        m = re.fullmatch(r"title = (.*);", line)
        if m:
            titles.append(m[1])
            continue
        m = re.fullmatch(
            r"AudioManager\.Instance\??\.PlayBgmByType\(SoundType\.(\w+)(, isLoop: true)?\);", line
        )
        event = re.fullmatch(
            r"SingletonMonoBehaviour<EventManager>\.Instance\.AddEvent(?:Queue)?<(\w+)>\(\);", line
        )
        if m:
            key, value = "bgm", (m[1], bool(m[2]))
        elif event:
            key, value = "next", event[1]
        elif line in ("_Live.isOiwai = true;", "_Live.isUncontrollable = true;"):
            key, value = line.split(" ")[0][8:].lower(), True
        else:
            extra.append(line.split("(")[0].split(" = ")[0].rstrip(";"))
            continue
        if key in flags:
            extra.append("repeated " + key)
        flags[key] = value
    if lines.count("_Live.EndHaishin();") != 1:
        extra.append("nonstandard exit")
    return cues, titles, flags, extra


def main():
    src = sources()
    data = json.loads((ROOT / "data/live_scenarios.json").read_text())
    if len(src) != 83 or src.keys() != data.keys():
        sys.exit(
            f"classes={len(src)} missing={src.keys() - data.keys()} "
            f"extra={data.keys() - src.keys()}"
        )
    rust = overrides()
    default = re.search(r"public string title = (.*);", (CS / "LiveScenario.cs").read_text())[1]
    passed, kinds, issues, counts = Counter(), Counter(), Counter(), Counter()
    complete, loop_overrides = [], Counter()
    failed = False
    for name, lines in src.items():
        rows, titles, flags, extra = inspect(lines)
        items = data[name]["items"]
        checks = {}
        checks["base"] = [s for s in lines if s in BASE] == list(BASE)
        checks["count"] = bool(rows) and len(rows) == len(items) == sum(
            s.count("playing.Add(") for s in lines
        )
        checks["kinds"] = checks["count"] and all(
            r and r["k"] == a.get("k") for r, a in zip(rows, items)
        )
        counts["source"] += len(rows)
        counts["export"] += len(items)
        kinds.update(r["k"] for r in rows if r)
        problems = []
        for index, (row, actual) in enumerate(zip(rows, items), 1):
            if row is None:
                problems.append(f"{index}:unsupported")
            elif row != actual:
                fields = sorted(
                    k for k in row.keys() | actual.keys() if row.get(k) != actual.get(k)
                )
                problems.append(f"{index}:{','.join(fields)}")
                issues.update(fields)
            else:
                counts["matched"] += 1
            if row and row["k"] == "jimaku" and row.get("loop") is False and any(row["anim"]):
                loop_overrides[name] += 1
        checks["fields"] = checks["count"] and not problems
        title = titles[-1] if titles else default
        lookup = re.fullmatch(TALK, title)
        literal = re.fullmatch(r'"([^"\\]*)"', title)
        expected_literal = literal[1] if literal else ""
        checks["title"] = (
            bool(lookup or literal)
            and data[name]["title"] == ([lookup[1]] if lookup else [])
            and data[name].get("title_literal", "") == expected_literal
        )
        if not titles:
            counts["inherited"] += 1
        elif lookup:
            counts["localized"] += 1
        else:
            counts["literal" if expected_literal else "empty"] += 1
        for key, mapping in rust.items():
            checks[key] = flags.get(key) == mapping.get(name)
            counts[key] += int(key in flags)
        failed |= not all(checks.values())
        checks["ordinary operations"] = not extra
        passed.update(k for k, ok in checks.items() if ok)
        if all(checks.values()):
            complete.append(name)
        else:
            print(
                name,
                ", ".join(k for k, ok in checks.items() if not ok),
                *problems,
                "; ".join(sorted(set(extra))),
            )
    print("Source cue kinds:", dict(kinds))
    print("Cue totals, titles and source overrides:", dict(counts))
    print("Differing fields:", dict(issues))
    print(
        "Explicit non-looping caption animations: "
        f"{sum(loop_overrides.values())} in {len(loop_overrides)} scenarios"
    )
    for key in checks:
        print(f"{key}: {passed[key]}/{len(src)}")
    print(f"All static checks including ordinary exit: {len(complete)}/{len(src)}", *complete)
    print("Extra operations require separate review. No runtime behavior checked.")
    print("Use --strict to fail also on extra operations.")
    return failed or ("--strict" in sys.argv and len(complete) != len(src))


if __name__ == "__main__":
    sys.exit(main())

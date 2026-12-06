"""Совместимость порта с декомпиляцией: классы игры, их покрытие и явная карта соответствий.

Метрика не «упоминание имени», а статус каждого класса:
  ported      — поведение перенесено (Rust/данные)
  equivalent  — движковый/презентационный хелпер, заменён функцией порта (where)
  dead        — класс нигде не вызывается и не висит на ассетах
  out_of_scope— сторонний плагин, платформа, тест/дебаг (с причиной)
  todo        — ещё не разобран
В знаменатель входят ported/equivalent/dead/todo (все игровые классы),
out_of_scope исключается с явной причиной в data/compat_map.json.
"""
import glob
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
os.chdir(ROOT)

MAP_PATH = "data/compat_map.json"


def classes():
    out = {}
    for f in glob.glob("decomp/**/*.cs", recursive=True):
        t = open(f, encoding="utf-8").read()
        for m in re.finditer(r"public (?:sealed |abstract |static |partial )*class (\w+)", t):
            name = m.group(1)
            parts = f.split(os.sep)
            if "ngov3" in parts:
                mod = "ngov3"
            elif "NGO" in parts:
                mod = "NGO"
            elif len(parts) == 2:
                mod = "root"
            else:
                mod = parts[1]
            out.setdefault(name, {"file": f.replace(os.sep, "/"), "module": mod, "refs": 0, "assets": 0})
    return out


def collect_data_names():
    names = set()

    def walk(x):
        if isinstance(x, dict):
            for k, v in x.items():
                names.add(k)
                walk(v)
        elif isinstance(x, list):
            for v in x:
                walk(v)

    # только поведенческие данные; в scene_main/scene_bios/prefabs имена узлов совпадают
    # с классами компонентов и давали ложное «ported»
    skip = {"scene_main.json", "scene_bios.json", "prefabs.json"}
    for f in glob.glob("data/*.json"):
        if os.path.basename(f) in skip:
            continue
        try:
            walk(json.load(open(f, encoding="utf-8")))
        except Exception:
            pass
    return names


def collect_rust():
    return "".join(open(f, encoding="utf-8").read() for f in glob.glob("src/**/*.rs", recursive=True))


def collect_refs(cls, rust):
    # ссылки в коде декомпиляции (без собственного файла)
    for name, c in cls.items():
        stem = os.path.splitext(os.path.basename(c["file"]))[0]
        n = 0
        for f in glob.glob("decomp/**/*.cs", recursive=True):
            if os.path.basename(f) == stem + ".cs":
                continue
            t = open(f, encoding="utf-8").read()
            n += len(re.findall(r"\b" + re.escape(name) + r"\b", t))
        c["refs"] = n
    # ссылки на скрипт в ассетах: guid берём из экспортированных .cs.meta (в decomp их нет)
    guid = {}
    for f in glob.glob("assets_export/**/Scripts/**/*.cs.meta", recursive=True):
        m = re.search(r"guid: ([0-9a-f]{32})", open(f, encoding="utf-8").read())
        if m:
            guid[os.path.basename(f)[:-8]] = m.group(1)
    asset_text = []
    for pat in ("assets_export/**/*.prefab", "assets_export/**/*.unity", "assets_export/**/*.asset"):
        for f in glob.glob(pat, recursive=True):
            try:
                asset_text.append(open(f, encoding="utf-8", errors="ignore").read())
            except Exception:
                pass
    blob = "\n".join(asset_text)
    for name, c in cls.items():
        g = guid.get(name)
        c["assets"] = blob.count(g) if g else 0


def main():
    cls = classes()
    names = collect_data_names()
    rust = collect_rust()
    collect_refs(cls, rust)
    cmap = {}
    if os.path.exists(MAP_PATH):
        cmap = json.load(open(MAP_PATH, encoding="utf-8"))

    AUTO_THIRD = {"Rewired", "ES3Types", "Qitz", "SFB", "CSVUtil", "Extensions", "MasterLoader"}
    AUTO_DEBUG = re.compile(r"^(Test_|CanvasSample|BasicSample|EventChooser|Debug|FPSCounter|MasterChecker|LogWriter|UnitySourceGenerated)")
    AUTO_PLATFORM = re.compile(r"(Steam|PlayStation|Nintendo|Switch|Vibration|ControllerGuide|GamePad|Trophy|Tropy|PlatformDefine|PlatformDiff|ImageChangerForPlatform|PlayStationInputDisable)")
    AUTO_MASTER = re.compile(r"(Master$|DataStore$|^Load\w+Data$|^LoadNetaData$|^LoadPictures$|TypeToData(Asset)?$|Data$|Definition$|^MusicTitle$)")

    # мастера и загрузчики уже живут в data/*.json; где именно — фиксируем в карте
    MASTER_DATA = {
        "ActMaster": "data/act.json", "CmdMaster": "data/cmd.json", "CommandMaster": "data/cmd.json",
        "EgosaMaster": "data/egosa.json", "EndingMaster": "data/ending.json", "EndingTextMaster": "data/ending_text.json",
        "EventTextMaster": "data/event_text.json", "KituneMaster": "data/kitune.json", "KituneSuretaiMaster": "data/kitune_suretai.json",
        "KRepMaster": "data/krep.json", "KusoCommentMaster": "data/krep.json", "LineMaster": "data/line.json",
        "MobCommentMaster": "data/mobcomment.json", "MusicTitleMaster": "data/music_title.json", "ResourceMaster": "data/pictures.json",
        "StatusLabelMaster": "data/status_label.json", "StatusTextMaster": "data/systemtext.json", "SystemTextMaster": "data/systemtext.json",
        "TenCommentMaster": "data/tencomment.json", "TooltipMaster": "data/tooltips.json", "TweetMaster": "data/tweet.json",
        "yakujoMaster": "data/yakujo.json", "AchievementDataStore": "data/achievement.json", "DemoAnimationKeyMaster": "data/manual_anims.json",
        "SetJineSeparator": "data/event_meta.json",
    }

    rows = []
    for name, c in sorted(cls.items()):
        st = cmap.get(name)
        if st:
            status = st.get("status", "todo")
            where = st.get("where", "")
            reason = st.get("reason", "")
        else:
            covered = name in names or re.search(r"\b" + re.escape(name) + r"\b", rust) is not None
            if name in MASTER_DATA:
                status, where, reason = "ported", MASTER_DATA[name], ""
            elif c["module"] in AUTO_THIRD:
                status, where, reason = "out_of_scope", "", "сторонний плагин/движковое расширение"
            elif AUTO_DEBUG.search(name):
                status, where, reason = "out_of_scope", "", "тест/дебаг/пример"
            elif AUTO_PLATFORM.search(name):
                status, where, reason = "out_of_scope", "", "платформа/контроллер/трофеи"
            elif covered:
                status, where, reason = "ported", "", ""
            elif c["refs"] == 0 and c["assets"] == 0:
                status, where, reason = "dead", "", "нет ссылок в коде и ассетах"
            elif AUTO_MASTER.search(name):
                status, where, reason = "todo", "", "мастер/данные — нужна карта"
            else:
                status, where, reason = "todo", "", ""
        rows.append((name, c, status, where, reason))

    scope = [r for r in rows if r[2] != "out_of_scope"]
    ok = [r for r in scope if r[2] in ("ported", "equivalent", "dead")]
    pct = 100.0 * len(ok) / max(1, len(scope))
    by = {}
    for _, _, st, _, _ in rows:
        by[st] = by.get(st, 0) + 1
    print("статусы:", ", ".join(f"{k}={v}" for k, v in sorted(by.items())))
    print(f"в границах: {len(ok)}/{len(scope)} = {pct:.1f}%")
    todo = [r for r in scope if r[2] == "todo"]
    if todo:
        print(f"\nTODO ({len(todo)}):")
        for name, c, _, _, _ in todo:
            print(f"  {name:36s} {c['module']:7s} refs={c['refs']:3d} assets={c['assets']:2d}  {c['file']}")
    if "--json" in sys.argv:
        out = {
            "summary": {"total_classes": len(rows), "in_scope": len(scope), "covered": len(ok), "percent": round(pct, 2), "by_status": by},
            "todo": [{"name": n, "module": c["module"], "refs": c["refs"], "assets": c["assets"], "file": c["file"]} for n, c, _, _, _ in todo],
            "rows": [{"name": n, "module": c["module"], "refs": c["refs"], "assets": c["assets"], "status": st, "where": w, "reason": r} for n, c, st, w, r in rows],
        }
        json.dump(out, open("/tmp/opencode/compat_report.json", "w"), ensure_ascii=False, indent=1)
    return 0 if not todo else 1


if __name__ == "__main__":
    sys.exit(main())

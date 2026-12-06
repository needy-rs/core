"""Резолвит Volume-профили PostEffectManager и выгружает активные компоненты в data/postfx_profiles.json.

Источник: сцена assets_export/.../Scenes/Window2DTestScene.unity (единственная выгрузка,
где есть компонент PostEffectManager с сериализованными ссылками на Volume), .asset-файлы
Volume и компонентов (MonoBehaviour/*.asset).

Формат:
{
  "EffectType": {
    "profile": "02_Overdose Volume",
    "components": [ {"name": "RgbBlockNoise", "params": {...}}, ... ]   # только active=1
  },
  ...
}
"""
import re, os, glob, json

ROOT = "assets_export/ExportedProject/Assets"
MB = os.path.join(ROOT, "MonoBehaviour")
SCENE = os.path.join(ROOT, "Scenes/Window2DTestScene.unity")

# guid -> path для всех asset
guid_file = {}
for meta in glob.glob(os.path.join(ROOT, "**/*.asset.meta"), recursive=True):
    mt = open(meta, encoding="utf-8", errors="ignore").read()
    mg = re.search(r"guid:\s*([0-9a-f]+)", mt)
    if mg:
        guid_file[mg.group(1)] = meta[:-5]


def parse_components(path):
    """MonoBehaviour Volume/Profile: список guid компонентов."""
    txt = open(path, encoding="utf-8", errors="ignore").read()
    name = re.search(r"m_Name:\s*(.*)", txt)
    name = name.group(1).strip() if name else os.path.basename(path)
    comps = re.findall(r"- \{fileID: \d+, guid: ([0-9a-f]+), type: 2\}", txt)
    shared = re.search(r"sharedProfile:\s*\{fileID: \d+, guid: ([0-9a-f]+)", txt)
    return name, comps, (shared.group(1) if shared else None)


def num(s):
    s = s.strip()
    try:
        return int(s)
    except ValueError:
        try:
            return float(s)
        except ValueError:
            return s


def parse_component(path):
    """Компонент VolumeComponent: name, active, параметры."""
    txt = open(path, encoding="utf-8", errors="ignore").read()
    nm = re.search(r"m_Name:\s*(.*)", txt)
    name = nm.group(1).strip() if nm else os.path.basename(path)
    act = re.search(r"^  active:\s*(\d)", txt, re.M)
    active = int(act.group(1)) if act else 1
    params = {}
    lines = txt.splitlines()
    i = 0
    while i < len(lines):
        ln = lines[i]
        m = re.match(r"^  ([A-Za-z_][\w]*):\s*(.*)$", ln)
        if m:
            key, val = m.group(1), m.group(2).strip()
            if key.startswith("m_") or key == "active" or key == "m_Script":
                i += 1
                continue
            if val == "":
                # возможно вложенный m_Value на следующем уровне
                j = i + 1
                got = False
                while j < len(lines) and (lines[j].startswith("    ") or lines[j].strip() == ""):
                    vm = re.match(r"^    m_Value:\s*(.*)$", lines[j])
                    if vm:
                        v = vm.group(1).strip()
                        if v.startswith("{"):
                            params[key] = vec(v)
                        else:
                            params[key] = num(v)
                        got = True
                        break
                    j += 1
                if not got:
                    # вложенный объект целиком (например color/tint)
                    obj = parse_brace_block(lines, i + 1)
                    if obj is not None:
                        params[key] = obj
            elif val.startswith("{"):
                params[key] = vec(val)
            else:
                params[key] = num(val)
        i += 1
    if name == "ColorCurves":
        params["master"] = parse_master_curve(txt)
    return {"name": name, "active": active, "params": params}


def vec(s):
    return [num(x) for x in re.findall(r"-?[\d.]+", s)]


def parse_brace_block(lines, start):
    """Если под ключом идёт m_Value с многострочным объектом — вернуть список чисел."""
    return None


def parse_master_curve(txt):
    """Точки master-кривой ColorCurves: [(time,value), ...]."""
    m = re.search(r"^  master:\s*$(.*?)^  red:", txt, re.M | re.S)
    if not m:
        return []
    block = m.group(1)
    pts = []
    for tm in re.finditer(r"time:\s*(-?[\d.]+)\s*\n\s*value:\s*(-?[\d.]+)", block):
        pts.append([float(tm.group(1)), float(tm.group(2))])
    return pts


def load_profile(guid):
    path = guid_file.get(guid)
    if not path:
        return None, []
    name, comps, _ = parse_components(path)
    out = []
    for g in comps:
        cp = guid_file.get(g)
        if not cp:
            continue
        c = parse_component(cp)
        if c["active"]:
            out.append(c)
    return name, out


def main():
    txt = open(SCENE, encoding="utf-8", errors="ignore").read()

    def doc(fid):
        m = re.search(r"^--- !u!114 &" + str(fid) + r"\n(.*?)(?=^--- !u!)", txt, flags=re.M | re.S)
        return m.group(1) if m else ""

    fields = {
        "OD": 4065, "OD2": 3714, "OD3": 3713, "Psyche": 4063, "Weed": 4064,
        "GoCrazy": 3715, "Kyouizon": 3716, "Bleeding": 4932, "SatujinNoise": 3712,
        "SatujinGata": 4646, "Anmaku": 4646, "Otona": 4104, "Noisy": 4536,
        "Invert": 4289, "horror": 4924, "Yugami": 3710, "BloomLight": 4677,
        "Kakusei": 4724, "Powapowa": 4041,
    }
    result = {}
    for eff, fid in fields.items():
        b = doc(fid)
        prof = re.search(r"sharedProfile:\s*\{fileID: \d+, guid: ([0-9a-f]+)", b)
        if not prof:
            continue
        name, comps = load_profile(prof.group(1))
        wm = re.search(r"^\s*weight:\s*(-?[\d.]+)", b, re.M)
        result[eff] = {
            "profile": name,
            "weight": float(wm.group(1)) if wm else 1.0,
            "components": [{"name": c["name"], "params": c["params"]} for c in comps],
        }
    # Volume `Noise` из `DayPassing2D` (смена дня / `yearsPass`) ссылается на профиль `LCD`,
    # а не на один из `EffectType`; вес анимируется кодом (`Noise.weight` 0.02→1→0).
    # `YamiNoise` из `Poem` (сцена `Window2DTestScene`) — профиль `poem.asset`: Bloom, CrtBlur,
    # HappyParticle, SidePanel*, HorizontalNoise, Boxes; вес 0.2→1 ведёт `Poem.StartPoem`.
    for extra, guid in {"DayPassingNoise": "00c10ae7e25275c4db634508718d3e48", "PoemNoise": "bc44ded828bbe1e459d590570681fd8e"}.items():
        name, comps = load_profile(guid)
        result[extra] = {
            "profile": name,
            "weight": 0.0,
            "components": [{"name": c["name"], "params": c["params"]} for c in comps],
        }
    os.makedirs("data", exist_ok=True)
    json.dump(result, open("data/postfx_profiles.json", "w"), indent=1, ensure_ascii=False)
    print(len(result), "типов -> data/postfx_profiles.json")


if __name__ == "__main__":
    main()

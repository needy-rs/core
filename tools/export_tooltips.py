"""Выгрузка `TooltipCaller` из префабов приложений (`export_prefabs.py` сохраняет только имена скриптов).

Для каждого узла с компонентом `TooltipCaller` пишем поля, которые читает `TooltipCaller.OnPointerEnter`:
`isShowTooltip`, `isTutorial`, `isHoming`, `type` (enum `TooltipType`) и `textNakami` (текст для `type == None`).
Идентификатор узла — `fileID` GameObject, тот же, что в `data/prefabs.json`.

Результат: `data/tooltips.json` → {"apps": {app: {node_id: {...}}}}.
"""
import json
import re
import sys

sys.path.insert(0, "tools")
import export_scene as E

TOOLTIP_GUID = "dab028c43edcd48adcc65a3f31146096"
A = E.A

def tooltip_type_names():
    return E.enum_names("decomp/TooltipType.cs")


def export_prefab(path, type_names):
    objs = E.parse(path)
    out = {}
    for fid, (cls, body, _) in objs.items():
        if cls != 114:
            continue
        if "m_Script: {fileID: 11500000, guid: %s" % TOOLTIP_GUID not in body:
            continue
        if re.search(r"^  m_Enabled: 0", body, re.M):
            continue
        m = re.search(r"m_GameObject: \{fileID: (-?\d+)\}", body)
        if not m:
            continue
        typ = int(E.val(body, "type", "999"))
        out[m.group(1)] = {
            "type": type_names.get(typ, str(typ)),
            "text": E.val(body, "textNakami", ""),
            "show": E.val(body, "isShowTooltip", "1") == "1",
            "tutorial": E.val(body, "isTutorial", "0") == "1",
            "homing": E.val(body, "isHoming", "1") == "1",
        }
    return out


def main():
    prefabs = json.load(open("data/prefabs.json"))
    names = tooltip_type_names()
    apps = {}
    total = 0
    for app, a in prefabs["apps"].items():
        pf = a.get("prefab")
        if not pf:
            continue
        items = export_prefab(A + "GameObject/%s.prefab" % pf, names)
        if items:
            apps[app] = items
            total += len(items)
    json.dump({"apps": apps}, open("data/tooltips.json", "w"), ensure_ascii=False)
    print(total, "TooltipCaller узлов в", len(apps), "приложениях")
    for app, v in list(apps.items())[:8]:
        print(app, len(v), list(v.values())[:2])


if __name__ == "__main__":
    main()

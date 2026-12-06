"""Выгрузка префабов `StatusTooltip2D` и его строк в `data/tooltip_prefabs.json`.

`TooltipManager`/`StatusTooltip2D` создают строки `DiffParent` из отдельных префабов:
`StatusdiffComponent2D`, `MainStatusdiffComponent2D`, `FollowerdiffComponent2D` и
`Bonus2D` (через `FollowerDiffComponent2D._bonusPrefab`). Здесь они сохраняются
деревьями в том же формате, что и `data/prefabs.json` (`export_scene.export`).
"""
import json
import os
import sys

sys.path.insert(0, "tools")
import export_scene as E  # noqa: E402

FILES = {
    "status_tooltip": "StatusTooltip2D",
    "status_diff": "StatusdiffComponent2D",
    "main_status_diff": "MainStatusdiffComponent2D",
    "follower_diff": "FollowerdiffComponent2D",
    "bonus": "Bonus2D",
}

out = {}
for key, name in FILES.items():
    path = E.A + "GameObject/%s.prefab" % name
    if not os.path.exists(path):
        raise SystemExit("no prefab: " + path)
    out[key] = E.export(None, None, path=path, quiet=True)

with open("data/tooltip_prefabs.json", "w", encoding="utf-8") as f:
    json.dump(out, f, ensure_ascii=False)
print("Wrote data/tooltip_prefabs.json:", {k: len(v) for k, v in out.items()})

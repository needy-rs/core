import re, json

enum = open("decomp/ngov3/AppType.cs").read()
names = {int(n): k for k, n in re.findall(r"\t(\w+) = (\d+)", enum)}
stx = {
    int(n): k
    for k, n in re.findall(r"\t(\w+) = (\d+)", open("decomp/NGO/SystemTextType.cs").read())
}
t = open("assets_export/ExportedProject/Assets/Resources_moved/Apps.asset", encoding="utf-8").read()


def parse(sec):
    out = []
    for blk in ("\n" + sec).split("\n  - AppNameJP:")[1:]:
        d = {"AppNameJP": blk.split("\n")[0].strip()}
        for ln in blk.split("\n")[1:]:
            m = re.match(r"^\s+(\w+): (.*)$", ln)
            if m:
                d.setdefault(m.group(1), m.group(2).strip())
        out.append(
            {
                "app": names[int(d["appType"])],
                "name_jp": d["AppNameJP"],
                "w": float(d["FirstWidth"]),
                "h": float(d["FirstHeight"]),
                "x": float(d["FirstPosX"]),
                "y": float(d["FirstPosY"]),
                "only": d["isOnly"] == "1",
                "is2d": d["is2DWindow"] == "1",
                "sys": stx.get(int(d["AppName"]), ""),
            }
        )
    return out


parts = re.split(r"\n  (AppList|AppDiffForCERO_D|AppDiffForSteam):\n", t)
sections = {parts[i]: parts[i + 1] for i in range(1, len(parts) - 1, 2)}
apps = parse(sections.get("AppList", ""))
steam = {a["app"]: a for a in parse(sections.get("AppDiffForSteam", ""))}
apps = [steam.get(a["app"], a) for a in apps]
have = {a["app"] for a in apps}
apps += [a for a in parse(sections.get("AppDiffForSteam", "")) if a["app"] not in have]
json.dump(apps, open("data/apps.json", "w"), ensure_ascii=False)
json.dump(sorted(names.values()), open("data/app_types.json", "w"))
print(len(apps), "apps;", sum(a["only"] for a in apps), "single-instance;", apps[1])
print(
    len(names),
    "AppType values; without data:",
    [n for n in names.values() if n not in {a["app"] for a in apps}],
)

import sys, re, json, glob, os
from parse_scene import parse, val, vec

A = "assets_export/ExportedProject/Assets/"


def build_sprite_index(pictures=None):
    tex_guid2png = {}
    textures = glob.glob(A + "Texture2D/*.png.meta")
    sprites = glob.glob(A + "Sprite/*.asset.meta")
    if pictures:
        textures.extend(path + ".meta" for path in pictures)
        sprites.extend(
            path[:-4] + ".asset.meta"
            for path in pictures
            if os.path.isfile(path[:-4] + ".asset.meta")
        )
    for m in textures:
        g = re.search(r"guid: (\w+)", open(m, encoding="utf-8").read()).group(1)
        tex_guid2png[g] = (pictures or {}).get(m[:-5], os.path.basename(m)[:-5])
    idx = {}
    for m in sprites:
        sg = re.search(r"guid: (\w+)", open(m, encoding="utf-8").read()).group(1)
        t = open(m[:-5], encoding="utf-8").read()
        tx = re.search(r"texture: \{fileID: \d+, guid: (\w+)", t)
        if not tx or tx.group(1) not in tex_guid2png:
            continue
        r = re.search(
            r"m_Rect:\s+serializedVersion: \d+\s+x: ([-\d.]+)\s+y: "
            r"([-\d.]+)\s+width: ([-\d.]+)\s+height: ([-\d.]+)",
            t,
        )
        b = re.search(r"m_Border: \{x: ([-\d.]+), y: ([-\d.]+), z: ([-\d.]+), w: ([-\d.]+)\}", t)
        p = re.search(r"m_Pivot: \{x: ([-\d.]+), y: ([-\d.]+)\}", t)
        ppu = re.search(r"m_PixelsToUnits: ([-\d.]+)", t)
        idx[sg] = {
            "png": tex_guid2png[tx.group(1)],
            "rect": [float(x) for x in r.groups()] if r else None,
            "border": [float(x) for x in b.groups()] if b else [0, 0, 0, 0],
            "pivot": [float(x) for x in p.groups()] if p else [0.5, 0.5],
            "ppu": float(ppu.group(1)) if ppu else 100.0,
        }
    for g, f in tex_guid2png.items():
        idx.setdefault(
            g, {"png": f, "rect": None, "border": [0, 0, 0, 0], "pivot": [0.5, 0.5], "ppu": 100.0}
        )
    return idx


def color(body, key):
    m = re.search(
        r"^  %s: \{r: ([-\d.e]+), g: ([-\d.e]+), b: ([-\d.e]+), a: ([-\d.e]+)\}" % key, body, re.M
    )
    return [float(x) for x in m.groups()] if m else [1, 1, 1, 1]


def fileref(body, key):
    m = re.search(r"^  %s: \{fileID: (-?\d+)(?:, guid: (\w+))?" % key, body, re.M)
    return (m.group(1), m.group(2)) if m else (None, None)


def enum_names(path):

    t = open(path, encoding="utf-8").read()
    body = t[t.index("{", t.index("enum ")) + 1 : t.rindex("}")]
    out, nxt = {}, 0
    for line in body.split("\n"):
        m = re.match(r"^\s*(\w+)(?:\s*=\s*(-?\d+))?\s*,?\s*$", line)
        if not m:
            continue
        if m.group(2) is not None:
            nxt = int(m.group(2))
        out[nxt] = m.group(1)
        nxt += 1
    return out


_GUID2CLS = None


def guid2cls():
    global _GUID2CLS
    if _GUID2CLS is None:
        _GUID2CLS = {}
        for m in glob.glob(A + "Scripts/**/*.cs.meta", recursive=True):
            _GUID2CLS[re.search(r"guid: (\w+)", open(m, encoding="utf-8").read()).group(1)] = (
                os.path.basename(m)[:-8]
            )
    return _GUID2CLS


def export(scene, out, path=None, quiet=False, spr=None):
    objs = parse(path or (A + "Scenes/" + scene + ".unity"))
    app_names = enum_names("decomp/ngov3/AppType.cs")
    act_names = enum_names("decomp/ngov3/ActionType.cs")
    if spr is None:
        spr = build_sprite_index()
    if scene == "WindowUITestScene":
        frames = []
        for _, (c, b, _) in objs.items():
            script = re.search(r"m_Script: \{fileID: -?\d+, guid: (\w+)", b) if c == 114 else None
            owner, _ = fileref(b, "m_GameObject")
            if (
                script
                and guid2cls().get(script.group(1)) == "noisetex"
                and owner in objs
                and val(objs[owner][1], "m_Name") == "water"
            ):
                frames = [spr[g] for g in re.findall(r"- \{fileID: -?\d+, guid: (\w+)", b)]
        if out:
            json.dump(frames, open(os.path.join(os.path.dirname(out), "water.json"), "w"))
    go = {}
    for fid, (c, b, _) in objs.items():
        if c == 1:
            go[fid] = {
                "name": val(b, "m_Name"),
                "active": val(b, "m_IsActive") == "1",
                "comps": re.findall(r"component: \{fileID: (-?\d+)\}", b),
                "children": [],
                "id": fid,
            }
    xf = {}
    for fid, (c, b, _) in objs.items():
        if c in (4, 224):
            g = re.search(r"m_GameObject: \{fileID: (-?\d+)\}", b).group(1)
            father = re.search(r"m_Father: \{fileID: (-?\d+)\}", b).group(1)
            d = {
                "go": g,
                "father": father,
                "ui": c == 224,
                "pos": vec(b, "m_AnchoredPosition") if c == 224 else vec(b, "m_LocalPosition"),
                "scale": vec(b, "m_LocalScale"),
                "order": 0,
            }
            if c == 224:
                d.update(
                    amin=vec(b, "m_AnchorMin"),
                    amax=vec(b, "m_AnchorMax"),
                    size=vec(b, "m_SizeDelta"),
                    pivot=vec(b, "m_Pivot"),
                )
            xf[fid] = d
    for fid, x in xf.items():
        if x["go"] in go:
            go[x["go"]]["xf"] = {k: v for k, v in x.items() if k not in ("go",)}
            go[x["go"]]["xf_id"] = fid
    sys_targets = []

    for gid, g in go.items():
        for cid in g["comps"]:
            if cid not in objs:
                continue
            c, b, _ = objs[cid]
            if c == 114:
                mg = re.search(r"m_Script: \{fileID: -?\d+, guid: (\w+)", b)
                cls = guid2cls().get(mg.group(1)) if mg else None
                if cls:
                    g.setdefault("scripts", []).append(cls)
                if (
                    "m_Script: {fileID: -146154839, guid: d3e719b59ab71ba3f6b398058c866280" in b
                    and val(b, "m_Enabled") == "1"
                    and val(b, "m_Padding") == "{x: 0, y: 0, z: 0, w: 0}"
                    and val(b, "m_Softness") == "{x: 0, y: 0}"
                ):
                    g.setdefault("scripts", []).append("RectMask2D")

            if (
                c == 114
                and "d3e719b59ab71ba3f6b398058c866280" in b
                and re.search(r"m_Script: \{fileID: (1297475563|-405508275)", b)
                and not re.search(r"^  m_Enabled: 0", b, re.M)
            ):

                def vi(k):
                    return int(val(b, k, "0"))

                g["layout"] = {
                    "vertical": "1297475563" in b.split("m_Script:")[1].split("}")[0],
                    "pad": [vi("m_Left"), vi("m_Right"), vi("m_Top"), vi("m_Bottom")],
                    "spacing": float(val(b, "m_Spacing", "0")),
                    "align": vi("m_ChildAlignment"),
                    "control_w": vi("m_ChildControlWidth") == 1,
                    "control_h": vi("m_ChildControlHeight") == 1,
                    "expand_w": vi("m_ChildForceExpandWidth") == 1,
                    "expand_h": vi("m_ChildForceExpandHeight") == 1,
                }
            if (
                c == 114
                and re.search(
                    r"m_Script: \{fileID: -2095666955, guid: d3e719b59ab71ba3f6b398058c866280", b
                )
                and not re.search(r"^  m_Enabled: 0", b, re.M)
            ):

                def vx(k):
                    m = re.search(r"^  %s: \{x: ([-\d.e]+), y: ([-\d.e]+)" % k, b, re.M)
                    return [float(m.group(1)), float(m.group(2))] if m else [0.0, 0.0]

                def vi2(k):
                    return int(val(b, k, "0"))

                g["grid"] = {
                    "cell": vx("m_CellSize"),
                    "spacing": vx("m_Spacing"),
                    "constraint": vi2("m_Constraint"),
                    "count": vi2("m_ConstraintCount"),
                    "corner": vi2("m_StartCorner"),
                    "axis": vi2("m_StartAxis"),
                    "align": vi2("m_ChildAlignment"),
                    "pad": [vi2("m_Left"), vi2("m_Right"), vi2("m_Top"), vi2("m_Bottom")],
                }
            if c == 114 and cls == "LabelLangChanger":
                tm = re.search(r"^  type: (\d+)", b, re.M)
                lf, _ = fileref(b, "label")
                if tm and lf and lf in objs:
                    mgo = re.search(r"m_GameObject: \{fileID: (\d+)", objs[lf][1])
                    names = enum_names("decomp/NGO/SystemTextType.cs")
                    if mgo and int(tm.group(1)) in names:
                        sys_targets.append((mgo.group(1), names[int(tm.group(1))]))
            if c == 114 and cls == "GraphManager":

                def go_of(fid_ref):
                    o = objs.get(fid_ref)
                    if not o:
                        return None
                    m = re.search(r"m_GameObject: \{fileID: (-?\d+)\}", o[1])
                    return m.group(1) if m else None

                def ref(key):
                    m = re.search(r"^  %s: \{fileID: (-?\d+)\}" % key, b, re.M)
                    return go_of(m.group(1)) if m else None

                bars = (
                    re.findall(r"- \{fileID: (-?\d+)\}", b.split("graphBars:")[1])
                    if "graphBars:" in b
                    else []
                )
                g["graph"] = {
                    "type": int(val(b, "type", "0")),
                    "value": ref("value"),
                    "max": ref("MaxValue"),
                    "label": ref("label"),
                    "topic": ref("statusTopic"),
                    "diff": ref("diffText"),
                    "bars": [go_of(x) for x in bars],
                }
            if c == 114 and "m_FillCenter:" in b and "m_Sprite:" in b:
                _, guid = fileref(b, "m_Sprite")
                s = spr.get(guid)
                g["image"] = {
                    "sprite": s,
                    "color": color(b, "m_Color"),
                    "type": int(val(b, "m_Type", "0")),
                    "enabled": val(b, "m_Enabled", "1") == "1",
                    "raycast": val(b, "m_RaycastTarget", "1") == "1",
                }
            elif c == 114 and "m_FontData:" in b and "m_Text:" in b:
                size = re.search(r"m_FontSize: (\d+)", b)
                al = re.search(r"m_Alignment: (\d+)", b)
                g["text"] = {
                    "text": val(b, "m_Text", "").strip("'\""),
                    "size": int(size.group(1)) if size else 14,
                    "color": color(b, "m_Color"),
                    "align": int(al.group(1)) if al else 0,
                }
            elif c == 114 and "m_text:" in b:
                size = re.search(r"m_fontSize: ([\d.]+)", b)
                g["tmp"] = {
                    "text": val(b, "m_text", "").strip("'\""),
                    "size": float(size.group(1)) if size else 24.0,
                    "color": color(b, "m_fontColor"),
                    "halign": int(val(b, "m_HorizontalAlignment", "1")),
                    "valign": int(val(b, "m_VerticalAlignment", "256")),
                    "wrap": val(b, "m_enableWordWrapping", "1") == "1",
                }
                mg = re.search(
                    r"m_margin: \{x: ([-\d.e]+), y: ([-\d.e]+), z: ([-\d.e]+), w: ([-\d.e]+)\}", b
                )
                if mg and any(float(v) != 0 for v in mg.groups()):
                    g["tmp"]["margin"] = [float(v) for v in mg.groups()]
            elif c == 212:
                _, guid = fileref(b, "m_Sprite")
                g["sprite_renderer"] = {
                    "sprite": spr.get(guid),
                    "color": color(b, "m_Color"),
                    "order": int(val(b, "m_SortingOrder", "0")),
                    "flip_x": val(b, "m_FlipX", "0") == "1",
                    "flip_y": val(b, "m_FlipY", "0") == "1",
                    "draw_mode": int(val(b, "m_DrawMode", "0")),
                    "enabled": val(b, "m_Enabled", "1") == "1",
                }
            elif c == 114 and "2c9ec13d0881590a5ea9f9d57d076018" in b:
                at = int(val(b, "appType", "-1"))
                acts = (
                    re.findall(r"- (\d+)", b.split("actionList:")[1].split("label:")[0])
                    if "actionList:" in b
                    else []
                )
                g["shortcut"] = {
                    "app": app_names.get(at, str(at)),
                    "actions": [act_names.get(int(a), a) for a in acts],
                }
            elif c == 114 and any(
                x in b
                for x in (
                    "e8f0d72f4e1af41b77cb7b3be3bd4f39",
                    "953118c46c53a2eebdecfcfc95a0dbf0",
                    "88b9fd34a5360da3d81dda48e5d9f89b",
                )
            ):
                at = int(val(b, "actionType", "-1"))
                g["action_button"] = {"action": act_names.get(at, str(at))}
            elif c == 225:
                g["canvas_group"] = {"alpha": float(val(b, "m_Alpha", "1"))}
            elif c == 223:
                g["canvas"] = {
                    "mode": int(val(b, "m_RenderMode", "0")),
                    "order": int(val(b, "m_SortingOrder", "0")),
                }

    xf_to_go = {fid: x["go"] for fid, x in xf.items()}
    roots = []
    for tgo, sid in sys_targets:
        if tgo in go:
            go[tgo]["sys"] = sid
    for gid, g in go.items():
        x = g.get("xf")
        if not x:
            continue
        parent = xf_to_go.get(x["father"])
        (go[parent]["children"] if parent in go else roots).append(gid)

    for fid, x in xf.items():
        g = go.get(x["go"])
        if not g:
            continue
        b = objs[fid][1]
        order = (
            re.findall(r"- \{fileID: (-?\d+)\}", b.split("m_Children:")[1].split("m_Father")[0])
            if "m_Children:" in b
            else []
        )
        gids = [xf_to_go.get(o) for o in order]
        g["children"] = [c for c in gids if c in go]

    def clean(gid):
        g = go[gid]
        o = {"id": gid}
        o.update(
            {
                k: g[k]
                for k in (
                    "name",
                    "active",
                    "image",
                    "text",
                    "tmp",
                    "sprite_renderer",
                    "canvas_group",
                    "canvas",
                    "shortcut",
                    "action_button",
                    "scripts",
                    "graph",
                    "layout",
                    "grid",
                    "sys",
                )
                if k in g
            }
        )
        x = g["xf"]
        o["xf"] = {k: x[k] for k in x if k not in ("father", "order")}
        o["children"] = [clean(c) for c in g["children"]]
        return o

    tree = [clean(r) for r in roots]
    json.dump(tree, open(out, "w"), ensure_ascii=False) if out else None
    if quiet:
        return tree
    n = len(go)
    imgs = sum(1 for g in go.values() if "image" in g)
    txt = sum(1 for g in go.values() if "text" in g or "tmp" in g)
    print(
        scene,
        n,
        "objects;",
        len(tree),
        "roots;",
        imgs,
        "images;",
        txt,
        "texts;",
        sum(1 for g in go.values() if "sprite_renderer" in g),
        "sprite renderers",
    )


if __name__ == "__main__":
    export(sys.argv[1], sys.argv[2])

import json
from pathlib import Path
import re


def extract(name):
    root = Path("assets_export/ExportedProject/Assets")
    source = (root / "MonoBehaviour" / f"{name} SDF.asset").read_text(encoding="utf-8")
    atlas = f"{name} SDF Atlas.png"
    meta = (root / "Texture2D" / f"{atlas}.meta").read_text(encoding="utf-8")
    guid = re.search(r"m_AtlasTextures:\s+- .*guid: (\w+)", source)[1]
    if f"guid: {guid}" not in meta:
        raise ValueError(f"Unexpected atlas for {name}")
    height = int(re.search(r"m_AtlasHeight: (\d+)", source)[1])
    point = int(re.search(r"m_PointSize: (\d+)", source)[1])
    glyphs = {}
    for block in (
        source.split("  m_GlyphTable:\n")[1]
        .split("  m_CharacterTable:")[0]
        .split("  - m_Index: ")[1:]
    ):
        index, metrics = block.split("\n", 1)
        rect = metrics.split("    m_GlyphRect:\n")[1]
        x, y, w, h = (
            int(re.search(rf"m_{key}: (\d+)", rect)[1]) for key in ("X", "Y", "Width", "Height")
        )
        bx, by, advance = (
            float(re.search(rf"m_Horizontal{key}: (\S+)", metrics)[1])
            for key in ("BearingX", "BearingY", "Advance")
        )
        glyphs[index] = [x, height - y - h, w, h, bx, by, advance]
    chars = {
        chr(int(code)): glyphs[index]
        for code, index in re.findall(r"m_Unicode: (\d+)\s+m_GlyphIndex: (\d+)", source)
    }
    return {"atlas": atlas, "point": point, "glyphs": chars}


if __name__ == "__main__":
    fonts = [extract(name) for name in ("PressStart2P", "PixelMplus10-Regular")]
    Path("data/calendar_fonts.json").write_text(
        json.dumps(fonts, ensure_ascii=False), encoding="utf-8"
    )

"""Выгрузка вызовов PostEffectManager по классам событий: data/shader_ops.json

Схема (массив объектов, отсортирован по времени):
  {"t": мс, "op": "set",   "kind": "OD"}                       # SetShader (мгновенно включает Volume)
  {"t": мс, "op": "tween", "to": 1.0, "dur": 1.2, "ease": "InExpo"}   # DOTween.To(weight 0 -> to)
  {"t": мс, "op": "weight","to": 0.13}                         # SetShaderWeight (мгновенно, все Volume)
  {"t": мс, "op": "anmaku","to": 1.0, "dur": 0.8, "ease": "OutQuad"}  # AnmakuWeight
  {"t": мс, "op": "calm",  "dur": 16.0, "cond": "Darkness"?}   # ResetShaderCalmly (16 с Linear до 0, затем Kenjo)
  {"t": мс, "op": "reset"}                                     # ResetShader (мгновенно Kenjo)

Время `t` — сумма DelaySkippable/UniTask.Delay и ожидаемых DOTween.To (они `await`).
Тела шейдеров не нужны: профили Volume выгружает tools/extract_profiles.py.
"""
import re, glob, json, os

W = {"Constants.FAST": 1100, "Constants.MIDDLE": 2200, "Constants.SLOW": 4400}


def num(expr):
    """Разобрать число/константу выражения, включая `CONST * k`."""
    e = expr.strip()
    mul = 1.0
    if "*" in e:
        head, tail = e.split("*", 1)
        try:
            mul = float(tail.strip())
        except ValueError:
            mul = 1.0
        e = head.strip()
    base = W.get(e)
    if base is None:
        m = re.match(r"-?\d+(?:\.\d+)?", e)
        base = float(m.group(0)) if m else 0.0
    return base * mul


def ms(expr):
    return int(round(num(expr)))


def parse_file(text):
    lines = text.splitlines()
    ops = []
    now = 0.0
    mt = re.search(r"float totalTime\s*=\s*(-?[\d.]+)f", text)
    loop_total = float(mt.group(1)) if mt else 0.0
    i = 0
    while i < len(lines):
        line = lines[i]
        stripped = line.strip()

        # Цикл в Ending_Ideon: `for (; currentTime < totalTime; ...) { ... await yield; }` — тратим totalTime.
        if loop_total and "currentTime < totalTime" in line and "for" in line:
            now += loop_total * 1000.0
            i += 1
            continue

        # Задержки
        m = re.search(r"(?:DelaySkippable|UniTask\.Delay)\(([^,)]+)", line)
        if m and "Instance." not in m.group(1):
            now += ms(m.group(1))

        # `App_Webcam.Yusayusa`: `await` в `Action_*` — 8 петель по 0.2 + 0.2 с (тряска окна)
        if ".Yusayusa()" in line:
            now += 3200.0

        # DOTween.To(weight 0 -> to, dur).SetEase(...)
        if "DOTween.To(" in line:
            block = "\n".join(lines[i:i + 8])
            m = re.search(r"\}\s*,\s*(-?[\d.]+f?)\s*,\s*(-?[\d.]+f?)\s*\)\s*\.SetEase\(Ease\.(\w+)\)", block)
            if not m:
                m2 = re.search(r"\}\s*,\s*(-?[\d.]+f?)\s*,\s*(-?[\d.]+f?)", block)
                ease = re.search(r"SetEase\(Ease\.(\w+)\)", block)
                if m2:
                    to = float(m2.group(1).rstrip("f"))
                    dur = float(m2.group(2).rstrip("f"))
                    ops.append({"t": int(now), "op": "tween", "to": to, "dur": round(dur, 3),
                                "ease": ease.group(1) if ease else "OutQuad"})
                    if "await" in block:
                        now += dur * 1000.0
            else:
                to = float(m.group(1).rstrip("f"))
                dur = float(m.group(2).rstrip("f"))
                ops.append({"t": int(now), "op": "tween", "to": to, "dur": round(dur, 3), "ease": m.group(3)})
                if "await" in block:
                    now += dur * 1000.0
            # пропустить тело колбэка
            i += 1
            continue

        # Условный Invert в Action_HaishinStart (alpha == Darkness)
        cond = None
        for j in range(i, max(-1, i - 4), -1):
            if "if (" in lines[j] and "Darkness" in lines[j]:
                cond = "Darkness"
                break

        m = re.search(r"SetShader\(EffectType\.(\w+)\)", line)
        if m:
            op = {"t": int(now), "op": "set", "kind": m.group(1)}
            if cond:
                op["cond"] = cond
            ops.append(op)
            i += 1
            continue

        m = re.search(r"SetShaderWeight\(\s*(-?[\d.]+f?)\s*(?:,|\))", line)
        if m:
            ops.append({"t": int(now), "op": "weight", "to": float(m.group(1).rstrip("f"))})
            i += 1
            continue

        m = re.search(r"AnmakuWeight\(\s*(-?[\d.]+f?)\s*\)", line)
        if m:
            ops.append({"t": int(now), "op": "anmaku", "to": float(m.group(1).rstrip("f")),
                        "dur": 0.8, "ease": "OutQuad"})
            i += 1
            continue

        if "ResetShaderCalmly" in line:
            op = {"t": int(now), "op": "calm", "dur": 16.0}
            if cond:
                op["cond"] = cond
            ops.append(op)
            i += 1
            continue
        if re.search(r"ResetShader\(\)", line):
            ops.append({"t": int(now), "op": "reset"})
            i += 1
            continue

        i += 1

    ops.sort(key=lambda o: o["t"])
    return ops


# `Action_HaishinStart`: `SetShader(Invert)`/`SetShaderWeight(1)` — в начале события (после
# необязательной ветки Yamihaishin), `ResetShaderCalmly` — в `startCast` по закрытию рекламы банка
# (8/15 с или клик). Линейный парсер сложил бы обе ветки seed (9000 + 15000), поэтому тайминги
# сброса задаются портом в момент `startCast`, а не расписанием.
MANUAL = {
    "Action_HaishinStart": [
        {"t": 0, "op": "set", "kind": "Invert", "cond": "Darkness"},
        {"t": 0, "op": "weight", "to": 1.0, "cond": "Darkness"},
    ],
}


def main():
    out = {}
    for f in sorted(glob.glob("decomp/ngov3/*.cs")):
        text = open(f, encoding="utf-8").read()
        if "PostEffectManager.Instance" not in text or os.path.basename(f).startswith("PostEffect"):
            continue
        cls = os.path.basename(f)[:-3]
        ops = MANUAL.get(cls, parse_file(text))
        if ops:
            out[cls] = ops
    json.dump(out, open("data/shader_ops.json", "w"), ensure_ascii=False, indent=0)
    print(len(out), "классов")


if __name__ == "__main__":
    main()

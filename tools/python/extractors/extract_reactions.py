import json
import re
from pathlib import Path


SOURCE = Path("decomp/ngov3")


def kusoreps():
    source = (SOURCE / "NgoEx.cs").read_text(encoding="utf-8")
    pools = {}
    for name, body in re.findall(
        r"(\w+)Kusoreps\s*=\s*new List<KusoRepType>\s*\{([^}]*)\}", source
    ):
        pools[name.lower()] = re.findall(r"KusoRepType\.(\w+)", body)
    if len(pools) != 4 or not all(pools.values()):
        raise ValueError("Missing reply pools in NgoEx.cs")
    return pools


def read_animations():
    enum = (SOURCE / "AlphaType.cs").read_text(encoding="utf-8")
    alphas = re.findall(r"^\s*(\w+)\s*=", enum, re.M)
    source = (SOURCE / "Live.cs").read_text(encoding="utf-8")
    body = source.split("private string getReadAnimationFromHaishin(", 1)[1]
    body = body.split("\n\t}", 1)[0].split("{", 1)[1]
    rule = re.compile(
        r"\s*(?:switch \(alpha\)\s*\{|break;\s*\}|"
        r"(?:case AlphaType\.(\w+):\s*)?"
        r"(?:if \((?:alpha == AlphaType\.(\w+) && )?level == (\d+)\)\s*\{\s*)?"
        r'return "([^"]*)";(?(3)\s*\}))'
    )
    rules = []
    while body.strip():
        match = rule.match(body)
        if not match:
            raise ValueError(f"Unsupported read animation rule: {body[:100]}")
        body = body[match.end() :]
        case, condition, level, animation = match.groups()
        if animation is not None:
            rules.append((case or condition, int(level) if level else None, animation))
    result = {}
    for alpha in alphas:
        if alpha in ("first", "none"):
            continue
        for n in range(1, 7):
            result[f"{alpha}_{n}"] = next(
                animation
                for topic, level, animation in rules
                if topic in (None, alpha) and level in (None, n)
            )
    return result


if __name__ == "__main__":
    output = Path("data")
    output.mkdir(exist_ok=True)
    for name, table in [("kusoreps", kusoreps()), ("read_anim", read_animations())]:
        (output / f"{name}.json").write_text(json.dumps(table), encoding="utf-8")

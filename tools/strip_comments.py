#!/usr/bin/env python3
"""Сборка исходников порта без комментариев (для release-архива).

Комментарии не попадают в бинарник (их удаляет компилятор), но если нужен
«чистый» исходник для поставки — этот скрипт делает копию дерева и вырезает
//, ///, //! и /* */, не трогая строки, raw-строки, char-литералы и лайфтаймы.

Использование:
    python3 tools/strip_comments.py src dist/needy-src
    python3 tools/strip_comments.py --self-test
"""
import os
import shutil
import sys


def strip_rust(text: str) -> str:
    out = []
    i, n = 0, len(text)

    def emit_newlines(chunk: str):
        out.append("\n" * chunk.count("\n"))

    while i < n:
        c = text[i]
        # line comment
        if c == "/" and i + 1 < n and text[i + 1] == "/":
            j = text.find("\n", i)
            if j < 0:
                break
            out.append("\n")
            i = j + 1
            continue
        # block comment (nested, как в Rust)
        if c == "/" and i + 1 < n and text[i + 1] == "*":
            depth, j = 1, i + 2
            while j < n and depth:
                if text.startswith("/*", j):
                    depth += 1
                    j += 2
                elif text.startswith("*/", j):
                    depth -= 1
                    j += 2
                else:
                    j += 1
            emit_newlines(text[i:j])
            i = j
            continue
        # raw string: r"..." / r#"..."# / br#"..."#
        raw_start = None
        if c == "r" and i + 1 < n:
            raw_start = i + 1
        elif c == "b" and i + 2 < n and text[i + 1] == "r":
            raw_start = i + 2
        if raw_start is not None:
            h = raw_start
            while h < n and text[h] == "#":
                h += 1
            if h < n and text[h] == '"':
                hashes = h - raw_start
                end = text.find('"' + "#" * hashes, h + 1)
                if end < 0:
                    out.append(text[i:])
                    break
                end += 1 + hashes
                out.append(text[i:end])
                i = end
                continue
        # byte string / обычная строка
        if c == "b" and i + 1 < n and text[i + 1] == '"':
            i += 1
            c = '"'
            out.append("b")
        if c == '"':
            j = i + 1
            while j < n:
                if text[j] == "\\":
                    j += 2
                elif text[j] == '"':
                    j += 1
                    break
                else:
                    j += 1
            out.append(text[i:j])
            i = j
            continue
        # char-литерал или лайфтайм
        if c == "'":
            # '\n' / '\'' / 'a' — литерал; 'a — лайфтайм
            if i + 1 < n and text[i + 1] == "\\":
                j = i + 2
                while j < n and text[j] != "'":
                    j += 1
                j = min(j + 1, n)
                out.append(text[i:j])
                i = j
                continue
            if i + 2 < n and text[i + 2] == "'":
                out.append(text[i:i + 3])
                i += 3
                continue
            out.append(c)
            i += 1
            continue
        out.append(c)
        i += 1
    return "".join(out)


SAMPLE = r'''
// line comment
/// doc
/* block /* nested */ still block */
fn main<'a>(x: &'a str) {
    let url = "http://x/*not comment*/";
    let raw = r#"a // b /* c */"#;
    let ch = '\'';
    let brace = '{';
    println!("{} {}", url, raw);
}
'''


def self_test():
    got = strip_rust(SAMPLE)
    assert "line comment" not in got and "doc" not in got
    assert "http://x/*not comment*/" in got
    assert 'r#"a // b /* c */"#\\n' in got.replace("\r", "") or 'r#"a // b /* c */"#;' in got
    assert "fn main<'a>(x: &'a str)" in got
    assert "let ch = '\\'';" in got
    print("self-test ok")


def main():
    if "--self-test" in sys.argv:
        self_test()
        return
    if len(sys.argv) < 3:
        print(__doc__)
        sys.exit(2)
    src, dst = sys.argv[1], sys.argv[2]
    if os.path.exists(dst):
        shutil.rmtree(dst)
    for root, dirs, files in os.walk(src):
        rel = os.path.relpath(root, src)
        os.makedirs(os.path.join(dst, rel), exist_ok=True)
        for f in files:
            p = os.path.join(root, f)
            q = os.path.join(dst, rel, f)
            if f.endswith(".rs"):
                open(q, "w", encoding="utf-8").write(strip_rust(open(p, encoding="utf-8").read()))
            else:
                shutil.copy2(p, q)
    print("stripped ->", dst)


if __name__ == "__main__":
    main()

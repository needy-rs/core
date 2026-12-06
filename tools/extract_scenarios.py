"""data/scenarios.json: реплики JINE по классам событий.

Порядок как в `startEvent`: `AddJineHistory(JineType.X)`, затем `StartOption(List<JineType>)`
и подписки `OnChangeHistory.Where(... JineType.X ...)`. Дубли опций сохраняются: диалог
(`build_steps`) сам склеивает одинаковые варианты, а порядок задаёт ветвление.
"""
import glob
import json
import os
import re

CLASS = re.compile(r'class\s+(\w+)\s*:\s*NgoEvent')
# один проход по телу класса в порядке исходника
TOKEN = re.compile(
    r'AddJineHistory\(JineType\.(\w+)\)'
    r'|StartOption\(new List<JineType>\s*\{(?P<opts>[^}]*)\}\)'
    r'|JineType\.(\w+)'
)

line_ids = {r["Id"] for r in json.load(open("data/line.json", encoding="utf-8"))}
out = {}
for path in sorted(glob.glob('decomp/ngov3/*.cs')):
    src = open(path, encoding='utf-8').read()
    matches = list(CLASS.finditer(src))
    for i, m in enumerate(matches):
        name = m.group(1)
        end = matches[i + 1].start() if i + 1 < len(matches) else len(src)
        body = src[m.end():end]
        lines = []
        for t in TOKEN.finditer(body):
            if t.group(1):
                lines.append(t.group(1))
            elif t.group('opts') is not None:
                lines.extend(re.findall(r'JineType\.(\w+)', t.group('opts')))
            elif t.group(3) and t.group(3) in line_ids:
                # опции из `OnChangeHistory.Where(... id == JineType.X)` идут после StartOption
                lines.append(t.group(3))
        if lines:
            out[name] = lines

json.dump(out, open('data/scenarios.json', 'w'), ensure_ascii=False, separators=(',', ':'))
print(len(out), 'scenarios')

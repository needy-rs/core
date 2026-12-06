"""data/stamps.json: спрайты стикеров по языкам из Resources/StampTypeToData.asset (+ копии PNG в assets/scene)."""
import re, sys, json, os, shutil
sys.path.insert(0, 'tools')
import export_scene as E
t = open(E.A + 'Resources/StampTypeToData.asset', encoding='utf-8').read()
spr = E.build_sprite_index()
names = E.enum_names('decomp/ngov3/StampType.cs')
langs = ['jp', 'en', 'cn', 'ko', 'tw', 'vn', 'fr', 'it', 'ge', 'sp', 'ru']
out = {}
for b in t.split('\n  - type:')[1:]:
    ty = int(b.split('\n')[0].strip())
    row = {}
    for l in langs:
        m = re.search(l.capitalize() + r'Image: \{fileID: \d+, guid: (\w+)', b)
        s = spr.get(m.group(1)) if m else None
        if s:
            row[l] = s['png']
            d = 'assets/scene/' + s['png']
            if not os.path.exists(d) and os.path.exists(E.A + 'Texture2D/' + s['png']):
                shutil.copy(E.A + 'Texture2D/' + s['png'], d)
    out[names[ty]] = row
json.dump(out, open('data/stamps.json', 'w'))
print({k: len(v) for k, v in out.items()})

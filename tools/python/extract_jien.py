import json
from pathlib import Path

prefab = Path('assets_export/ExportedProject/Assets/GameObject/kitune_res_AA.prefab')
for line in prefab.read_text(encoding='utf-8').splitlines():
    key, _, value = line.strip().partition(': ')
    if key == 'm_Text':
        art = json.loads(value).replace('\r\n', '\n')
        Path('data/jien.txt').write_text(art, encoding='utf-8')
        break
else:
    raise ValueError(f'Missing m_Text in {prefab}')

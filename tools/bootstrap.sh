#!/usr/bin/env bash
# Собирает data/ и assets/ из ВАШЕЙ выгрузки игры (assets_export) и декомпиляции (decomp).
# В репозитории нет ни ассетов, ни текстов, ни декомпилированного кода.
#
#   1) AssetRipper: экспорт игры в assets_export/ExportedProject
#   2) ILSpy/Il2CppDumper: decomp/ngov3/*.cs (и decomp/NGO/*.cs)
#   3) ./tools/bootstrap.sh
#   4) cargo run --release --bin desktop
set -euo pipefail
cd "$(dirname "$0")/.."

A="assets_export/ExportedProject/Assets"
if [[ ! -d "$A" ]]; then
  echo "нет $A — сначала экспортируйте игру через AssetRipper" >&2
  exit 1
fi
if [[ ! -d decomp/ngov3 || ! -d decomp/NGO ]]; then
  echo "нет decomp/ngov3 или decomp/NGO — декомпилируйте Assembly-CSharp (ILSpy)" >&2
  exit 1
fi
command -v python3 >/dev/null || { echo "нужен python3 + PyYAML" >&2; exit 1; }
python3 -c 'import yaml' 2>/dev/null || { echo "установите PyYAML: python3 -m pip install pyyaml" >&2; exit 1; }

mkdir -p data assets/{audio,scene,tex,cursor,videos,font,tinder,scene/pics}

echo "== мастера и сцены"
python3 tools/convert_all.py
python3 tools/export_scene.py WindowUITestScene data/scene_main.json
python3 tools/export_scene.py BiosToLoad data/scene_bios.json
python3 tools/export_prefabs.py
python3 tools/extract_apps.py
# `extract_ending_bgm` читает `data/sounds.json`, поэтому конвертируем звук заранее
python3 tools/convert_sounds.py

echo "== данные окон/игр"
python3 tools/export_neta.py
python3 tools/export_stamps.py
python3 tools/export_tooltips.py
python3 tools/export_tooltip_prefabs.py
python3 tools/extract_anims.py
python3 tools/extract_manual_anims.py

echo "== события/концовки/эффекты"
python3 tools/extract_effects.py
python3 tools/extract_endings.py
python3 tools/extract_ending_bgm.py
python3 tools/extract_ending_reps.py
python3 tools/extract_event_branches.py
python3 tools/extract_event_ops.py --write
python3 tools/extract_event_meta.py
python3 tools/extract_event_ops2.py
python3 tools/extract_scenarios.py || true
python3 tools/extract_live.py
python3 tools/extract_profiles.py
python3 tools/extract_shaders.py

echo "== звук (таблица PCM)"
python3 tools/sound_pcm.py

echo "== небольшие таблицы порта (не текст игры)"
cp tools/data_src/*.json data/

echo "== текстуры/шрифты/курсоры/видео"
copy() { cp -l "$1" "$2" 2>/dev/null || cp -a "$1" "$2"; }
while IFS= read -r -d '' f; do copy "$f" "assets/scene/$(basename "$f")"; done < <(find "$A/Texture2D" -maxdepth 1 -name '*.png' -print0)
while IFS= read -r -d '' f; do copy "$f" "assets/tex/$(basename "$f")"; done < <(find "$A/Texture2D" -maxdepth 1 -name '*.png' -print0)
while IFS= read -r -d '' f; do copy "$f" "assets/tinder/$(basename "$f")"; done < <(find "$A/Texture2D" -maxdepth 1 -name 'tinder_*.png' -print0)
if [[ -d "$A/Font" ]]; then cp -a "$A/Font/." assets/font/; fi
if [[ -d "$A/Resources/cursor" ]]; then cp -a "$A/Resources/cursor/." assets/cursor/; fi
if [[ -d "$A/Resources/videos" ]]; then cp -a "$A/Resources/videos/." assets/videos/; fi

# Зеркальный 9-slice-пузырь подсказки (Tooltip2D.m_FlipX): делаем из обычного.
if [[ -f assets/scene/tooltip_balloon.png && ! -f assets/scene/tooltip_balloon_l.png ]]; then
  if command -v ffmpeg >/dev/null; then
    ffmpeg -y -loglevel error -i assets/scene/tooltip_balloon.png -vf hflip assets/scene/tooltip_balloon_l.png
  fi
fi

if [[ ! -f assets/scene/pics/Credits_1.png ]]; then
  cat >&2 <<'EOF'
!! assets/scene/pics не заполнены: картинки MyPicture лежат в StreamingAssets/aa/...bundle.
   Экспортируйте их AssetStudio/AssetRipper в assets_export и скопируйте PNG в assets/scene/pics.
   data/pictures.json — список id → файл (его можно поправить вручную).
EOF
fi

echo "готово. data/: $(find data -name '*.json' | wc -l) файлов; assets/: $(du -sh assets | cut -f1)"

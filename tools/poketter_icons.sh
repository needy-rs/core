#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

icons=assets_export/ExportedProject/Assets/Resources/icons
mkdir -p assets/scene
for name in icon_kusoripu_{black,blue,cyan,orange,pink,purple,yellow} icon_kusoripu{8..32}; do
    file="$name.png"
    if [[ -s "assets/scene/$file" ]]; then continue; fi
    if [[ ! -s "$icons/$file" ]]; then
        echo "Missing Poketter avatar $file in assets/scene and $icons" >&2
        exit 1
    fi
    cp "$icons/$file" "assets/scene/$file"
done

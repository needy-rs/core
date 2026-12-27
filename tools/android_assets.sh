#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

if [ ! -d assets ]; then
    echo "assets/ not found: run tools/bootstrap.sh first" >&2
    exit 1
fi

./tools/bootstrap.sh --poketter-icons
rm -rf android_assets
mkdir -p android_assets/assets
cp -al assets/. android_assets/assets/ 2>/dev/null || cp -a assets/. android_assets/assets/
rm -rf android_assets/assets/videos
python3 tools/python/android/android_videos.py assets/videos android_assets/assets/videos
find android_assets/assets -type f \( -name 'Pien.png' -o -name 'Pien_0.png' \) -delete
python3 tools/python/packaging/textures.py android_assets/assets
python3 tools/python/packaging/compact_assets.py android_assets/assets

echo "android_assets ready: $(du -sh android_assets | cut -f1)"

# needy-rs / core

Rust-порт NEEDY GIRL OVERDOSE на macroquad. В репозитории **только исходный код порта и
инструменты выгрузки**. Ассетов, текстов, декомпилированного кода и собранных бандлов здесь нет:
их нужно получить из **своей** копии игры.

## Что нужно

- Rust (stable) и `cargo`;
- Python 3 + `pyyaml`;
- [AssetRipper](https://github.com/AssetRipper/AssetRipper) — выгрузка ресурсов;
- ILSpy (`ilspycmd`) — декомпиляция `Assembly-CSharp.dll` и `NGO.dll`;
- `ffmpeg`/`ffprobe` — видео и таблица длин звуков;
- `zstd`, `7z` — one-file-сборки (опционально);
- `cargo-xwin` — Windows-сборка (опционально).

## 1. Выгрузка игры

1. Скопируйте установленную игру в отдельную папку (не трогайте оригинал).
2. AssetRipper → Export → `assets_export/ExportedProject` (структура `Assets/...`).
   Нужны как минимум `Texture2D`, `AudioClip`, `Font`, `Resources`, `Scenes`, `GameObject`,
   `Sprite`, `AnimationClip`, `AnimatorController`, `StreamingAssets`.
3. Декомпилируйте сборки в `decomp/`:
   - `decomp/ngov3/*.cs` — классы `ngov3` (`Action_*`, `Event_*`, `Scenario_*`, `TooltipManager`, ...);
   - `decomp/NGO/*.cs` — `NGO` (`SystemTextType`, `AlphaType`, `CmdType`, ...).

Ожидаемая структура:

```
assets_export/ExportedProject/Assets/...
decomp/ngov3/*.cs
decomp/NGO/*.cs
```

## 2. Генерация данных и ассетов

```bash
python3 -m pip install pyyaml
./tools/bootstrap.sh
```

Скрипт заполняет `data/*.json` и `assets/{scene,tex,audio,font,cursor,videos,tinder}`.
Он не выкладывает и не скачивает игру — только читает вашу выгрузку.
Без `data/` сборка не начнётся (`include_str!`), это ожидаемо: сначала `bootstrap.sh`.

Отдельно: картинки «マイピクチャ» лежат в `StreamingAssets/aa/...bundle`; их нужно
экспортировать AssetStudio/AssetRipper в PNG и положить в `assets/scene/pics/`
(см. предупреждение в конце `bootstrap.sh`).

Небольшие таблицы, которые нельзя вывести автоматически, лежат в `tools/data_src/`
(`action_events`, `action_tweets`, `read_anim`, `kusoreps`, `pictures`, `scenarios`); `bootstrap.sh` копирует их в `data/`.

## 3. Сборка и запуск

```bash
cargo run --release --bin desktop
```

`cargo test` дополнительно проверяет соответствие декомпиляции (`decomp/ngov3`) — без неё
часть parity-тестов не запустится; сборка и сама игра от `decomp/` не зависят.

Linux:

```bash
cargo build --release --bin desktop
./dist/needy          # portable: бинарник + assets рядом
./tools/bundle.sh     # dist/needy-one (один файл)
```

Windows (из Linux, MSVC target):

```bash
cargo install cargo-xwin --locked
rustup target add x86_64-pc-windows-msvc
./tools/bundle-win.sh # dist/needy-win64, zip и needy-win64-one.exe
```

## Что где

- `src/` — порт: сцены, окна, JINE, Poketter, стрим, события, концовки, звук, память;
- `data/` — **генерируется** `bootstrap.sh` (в git не входит);
- `assets/` — **генерируется** из вашей выгрузки (в git не входит);
- `tools/` — экстракторы и конвертеры (`bootstrap.sh` — точка входа);
- отладочные стенды — переменные окружения `NEEDY_*` (см. `src/bin/desktop.rs`).

## Совместимость

```bash
python3 tools/compat.py
```

Метрика сверяет классы `decomp/ngov3` с портом и данными; на текущем срезе —
**739/739 = 100%** в заявленных границах (без сторонних плагинов, платформы, тестов и
невозможного без AudioMixer `ShaderAudioFader`).

## Важно

- Не выкладывайте в этот репозиторий `assets/`, `assets_export/`, `decomp/`, `data/*.json`,
  `dist/`, `saves/`, `settings.json` — они уже в `.gitignore`.
- Ассеты и текст игры принадлежат правообладателю; для сборки нужна собственная легальная копия.
- Код порта распространяется по **GNU GPL v3.0** (см. `LICENSE`). Это не меняет прав на ассеты и текст игры: они принадлежат правообладателю и в репозиторий не входят.

# AGENTS.md

Rust-порт NEEDY GIRL OVERDOSE на macroquad. В git только код порта и инструменты:
`assets/`, `assets_export/`, `decomp/` и почти весь `data/*.json` генерируются из
**собственной** копии игры (см. `README.md`). Не пытайся скачать игру/ассеты.

## Сборка невозможна без бутстрапа

`src/**` включает `include_str!("../data/...")` — без сгенерированных JSON не
компилируется даже `cargo check` на чистом клоне.

```bash
python3 -m pip install pyyaml          # также нужны ffmpeg/ffprobe
./tools/bootstrap.sh                   # читает assets_export/ и decomp/
cargo run --release --bin desktop
```

`bootstrap.sh` требует `assets_export/ExportedProject/Assets` и `decomp/{ngov3,NGO}`.
Он же копирует ручные таблицы `tools/data_src/*.json` в `data/`.

## Команды

```bash
cargo test                                  # lib + все bin-тесты
cargo test --lib <substr>                   # один lib-тест, напр. cargo test --lib branches_json
cargo test --bin desktop <substr>           # тест в src/bin/desktop.rs
python3 tools/compat.py                     # сверка с декомпиляцией (медленно: полный скан decomp)
```

Тестам нужны не только `decomp/`, но и `assets/`: часть тестов проверяет файлы на
диске (`anim`, `audio`, `cursor`, `stream`). `video`-тест сам скипается, если нет
ffmpeg или исходного `.m4v`.

Текущее состояние `cargo test --lib`: 537 passed / 3 failed
(`runner::tests::branches_json_covers_reference_events`,
`scene::tests::compact_and_nointeractive_frames_drop_extra_buttons`,
`stream::tests::idle_sprites_exist_on_disk`). Это рассинхрон сгенерированных
`data/`/`assets/` с `src`, а не обязательно регрессия твоей правки — сначала
перегенерируй бутстрап, потом чини код.

## Где что

- `src/game.rs` — состояние игры; `src/runner.rs` — события; `src/scene.rs` —
  рендер/лейаут сцен из JSON; `src/bin/desktop.rs` — главный цикл, ввод, загрузка
  ассетов. Последние два файла очень большие (~7–8k строк) — ищи по grep, не читай целиком.
- `src/bin/cli.rs` и `src/bin/autoplay.rs` — прогон логики без окна, удобно для проверок.
- `tools/data_src/*.json` — единственные ручные таблицы. Правь их, **не** `data/*.json`
  (генерируются, в `.gitignore`). `data/compat_map.json` — исключение: он в git.
- Ассеты ищутся относительно exe: если рядом нет `assets/`, `desktop` переключает cwd
  на папку бинарника. `settings.json` и `saves/` лежат в cwd.

## Конвенции и гочи

- Комментарии в коде и коммиты — по-русски.
- Никогда не коммить `assets/`, `assets_export/`, `decomp/`, `data/*.json`, `dist/`,
  `saves/`, `settings.json`.
- Логический канвас — 1920×1080 (`CANVAS_W`/`CANVAS_H` в `src/scene.rs`), окно масштабируется.
- Игровые строки/сцены живут в `data/*.json`, не хардкодь их в Rust.
- Отладка через env `NEEDY_*`: `NEEDY_SHOT` + `NEEDY_SHOT_FRAME` (скриншот),
  `NEEDY_SCRIPT`, `NEEDY_NOINTERACTIVE`, `NEEDY_AUDIO_LOG`, `NEEDY_TEX_LOG` и др.
  Полный список: `grep -rho 'NEEDY_[A-Z_0-9]*' src | sort -u`.
- Дистрибутивы: `tools/release.sh`, `tools/bundle.sh` (Linux one-file),
  `tools/bundle-win.sh` (нужен `cargo-xwin`).

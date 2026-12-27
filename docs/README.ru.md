<h1 align="center">Needy.rs</h1>

<p align="center">Неофициальный порт <b>NEEDY GIRL OVERDOSE</b> / <b>NEEDY STREAMER OVERLOAD</b> на Rust.</p>

<p align="center">
  <a href="https://github.com/needy-rs/core"><img src="https://img.shields.io/badge/GitHub-181717?style=flat-square&logo=github&logoColor=white" alt="GitHub"></a>
  <a href="https://t.me/needy_rs"><img src="https://img.shields.io/badge/Telegram-0088CC?style=flat-square&logo=telegram&logoColor=white" alt="Telegram"></a>
</p>

<p align="center">
  <a href="../README.md">English</a> · <b>Русский</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a>
</p>

> **Официальные репозитории**
>
> Актуальная версия исходного кода всегда доступна только в двух репозиториях — [github.com/needy-rs/core](https://github.com/needy-rs/core) и [git.kangel.xyz/needy-rs/core](https://git.kangel.xyz/needy-rs/core).

<p align="center">
  <a href="#платформы-и-замеры">Платформы и замеры</a> · <a href="#сборка">Сборка</a> · <a href="#android">Android</a> · <a href="#разработка">Разработка</a> · <a href="#лицензии-и-права">Лицензии</a>
</p>

| Главный экран | Игровой рабочий стол |
| :---: | :---: |
| <img src="../photos/start.png" width="480" alt="Главный экран"> | <img src="../photos/example.png" width="480" alt="Игровой рабочий стол"> |

## Платформы и замеры

Needy.rs работает на Linux, Windows и Android. На macOS порт пока не проверяли.

**Место на диске (Linux x86-64).** Файл `needy-one` занимает **1,13 ГиБ**. При первом запуске игра распакует ещё **1,43 ГиБ** (исполняемый файл на 20,1 МиБ и ресурсы). Итого **2,56 ГиБ** на одну сборку, если оставить оба экземпляра. Это сумма размеров файлов без сохранений и промежуточных файлов сборки. Для сравнения, установленная через Steam оригинальная игра занимает 1,26 ГиБ.

| Сцена | PSS (МиБ) | RSS (МиБ) |
| :--- | ---: | ---: |
| Экран входа | 153 | 231 |
| Рабочий стол, день 10 | 121 | 200 |
| Настройки | 218 | 297 |
| После смены музыки | 158 | 236 |

PSS учитывает долю общих страниц памяти, RSS — их полный размер. Замеры сделаны для одного процесса в подготовленных сценах на Linux при 960×540 с русским интерфейсом. Расход зависит от сцены, языка и разрешения. Для ориентира: в прежнем замере через 22 секунды после запуска из Steam у `Windose.exe` было 1 161 МиБ RSS. Сцены и моменты замера различались.

## Сборка

### Что понадобится

- Стабильная версия Rust и Cargo
- Python 3 и PyYAML
- Своя копия **NEEDY GIRL OVERDOSE** для извлечения ресурсов и текстов
- [AssetRipper](https://github.com/AssetRipper/AssetRipper) для экспорта ресурсов
- ILSpy (`ilspycmd`) для декомпиляции `Assembly-CSharp.dll` и `NGO.dll`
- `ffmpeg` и `ffprobe` для обработки видео и звука

### Подготовка и запуск

1. Экспортируйте установленную игру с помощью AssetRipper в `assets_export/ExportedProject/Assets`.
2. Декомпилируйте `Assembly-CSharp.dll` и `NGO.dll` из `Windose_Data/Managed/` в `decomp/`. Сохраните [структуру каталогов пространств имён](../AGENTS.md#setup-what-to-take-from-the-game).
3. В корне репозитория выполните команды для подготовки данных и запуска игры на ПК.

   ```bash
   python3 -m pip install pyyaml
   ./tools/bootstrap.sh
   cargo run --release --bin desktop
   ```

Скрипт создаст `data/*.json` и подготовит игровые ресурсы. Для галереи MyPicture нужен [отдельный экспорт](../AGENTS.md#2-assetripper-export---assets_export).

На ПК игра сначала ищет `assets/` в рабочем каталоге, затем рядом с исполняемым файлом. Настройки `settings.json` и сохранения `saves/` записываются в рабочий каталог.

**Однофайловые сборки.** У каждой сборки свой рабочий каталог. По умолчанию это `~/.local/share/needy-bundle/<id>/` на Linux и `%LOCALAPPDATA%\needy-bundle\<id>\` на Windows. Перед обновлением или удалением старого каталога сделайте копию `saves/`, `save.json` (быстрое сохранение) и `settings.json`, если они есть. Запустите новую сборку один раз, закройте игру и перенесите копию в новый каталог.

### Windows x64 без WSL

- Rust stable (x64 MSVC) + Visual Studio Build Tools (Desktop development with C++)
- Python 3 (`py`), `ffmpeg` + `ffprobe` (`PATH`)

После шагов 1 и 2 выполните эти команды в cmd из корня проекта.

```bat
py -3 -m pip install pyyaml
tools\bootstrap.bat
tools\release.bat
dist\needy.exe
```

Запускайте EXE из корня проекта или положите `assets` рядом с ним. Не публикуйте сборки с ресурсами игры.

`tools\bundle.bat` = `tools\bundle-win.bat` = `tools\release.bat --bundle` → `dist\needy-win64.zip` + `dist\needy-win64-one.exe`

### Упаковка на Linux

- Linux → `tar`, `zstd`
- Linux → Windows x64 → `cargo-xwin`, Python 3.14+ / `zstd`

```bash
./tools/release.sh      # Linux — dist/needy
./tools/bundle.sh       # Linux — dist/needy-one
./dist/needy-one --install-desktop  # Linux — Needy.rs (.desktop)
./tools/bundle-win.sh   # Windows — dist/needy-win64 + отдельный EXE со всеми ресурсами
```

Чтобы добавить Needy.rs в меню приложений, запустите `./needy-one --install-desktop` из папки, где будете хранить файл. После перемещения файла повторите команду. Для первого запуска нужны `tar` с поддержкой `--zstd` и `zstd`.

### Как проверить расход памяти на Linux

Найдите PID игры в системном мониторе. Подставьте его вместо `12345` и выполните:

```bash
grep -E '^(Pss|Rss):' /proc/12345/smaps_rollup
```

Разделите значения на 1024, чтобы получить МиБ. В системном мониторе KDE 6.8.4 столбец «Память» по возможности показывает PSS. Между точными замерами KDE выводит оценку, поэтому цифры могут временно расходиться.

### Горячие клавиши

Нажмите `Tab` или `Shift+Tab`, чтобы переключаться между окнами на панели задач, включая свёрнутые. Нажмите `F8`, чтобы открыть первое уведомление.

## Android (Linux + Docker)

Для `arm64-v8a` и `armeabi-v7a` собираются отдельные APK. Они содержат ресурсы из вашей копии игры и предназначены для личного использования. Не публикуйте их.

Понадобятся Docker с образом `notfl3/cargo-apk` (cargo-quad-apk, Android SDK/NDK и Java 8), rustup с Rust 1.87.0 и `adb` для установки.

```bash
./tools/android_build.sh          # dist/needy-arm64.apk + dist/needy-armv7.apk
./tools/android_build.sh arm64    # только arm64
./tools/android_build.sh armv7    # только armv7
adb install -r dist/needy-arm64.apk
```

`tools/android_assets.sh` готовит ресурсы в `android_assets/` с помощью `ffmpeg` и `ffprobe` на компьютере. Музыкальный клип (H.264, 960×720) воспроизводится через Android MediaCodec. Для 32 роликов Psyche используется индексированный MJPEG. Сборка повторно использует неизменившиеся файлы из `target/android-video-cache/` (около 362 МиБ).

Пакет `com.needy.desktop` хранит настройки и сохранения в `/data/data/com.needy.desktop/files`.

Прокручивайте списки вертикальным свайпом. Чтобы снова открыть клавиатуру, коснитесь поля Login, текстовой строки ManualHaishin или поля ввода JINE. Для ввода нескольких символов за раз `tools/android_build.sh` после `cargo vendor` запускает `tools/python/android_ime.py`, который меняет копию miniquad для Android.

## Разработка

После подготовки ресурсов можно запустить тесты или симуляцию прохождения без окна.

```bash
cargo test
cargo run --release --bin autoplay -- 40000
```

Тестам нужны локальный экспорт и декомпилированные исходники. В `AGENTS.md` описаны [параметры отладки на ПК](../AGENTS.md#debugging-desktop) и [структура проекта](../AGENTS.md#where-things-live).

## Лицензии и права

- **Код порта** распространяется по [GNU GPL v3.0](../LICENSE). При распространении бинарных файлов предоставьте и соответствующий исходный код на условиях GPL.
- **Оригинальная игра** *NEEDY GIRL OVERDOSE* / *NEEDY STREAMER OVERLOAD*, её персонажи, графика, музыка, озвучка, тексты, товарные знаки и другие материалы принадлежат соответствующим правообладателям. GPL на них не распространяется.
- **Ресурсы игры** в `assets/`, `assets_export/`, `decomp/` и сгенерированные `data/*.json` создаются из вашей копии игры и исключены из Git. Не распространяйте их.
- **Сторонние библиотеки Rust** сохраняют свои лицензии, в основном MIT/Apache-2.0. См. `Cargo.lock` и метаданные пакетов. Включённая в репозиторий копия `quad-snd` сохраняет лицензию MIT/Apache-2.0.

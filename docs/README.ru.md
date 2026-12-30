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

| Показатель | Needy Girl Overdose | Needy.rs |
| :--- | ---: | ---: |
| Размер файлов без сжатия | 1,352 ГБ | 1,166 ГБ |
| Память через 22 с после запуска (RSS) | ~861 МиБ | ~233 МиБ |
| Память через 22 с после запуска (PSS) | ~709 МиБ | ~152 МиБ |
| Платформы | Windows, macOS | Windows, Linux, Android, macOS (не проверено) |

В таблице учтены `needy` и папка `assets/` из переносной сборки Linux (`docker compose run --rm linux`). При упаковке одинаковые файлы сохраняются один раз, а PNG сцен сжимаются без потерь. Оставьте `assets/aliases.json` в папке с ресурсами. Файл `needy-one` занимает 1,107 ГБ и при первом запуске распаковывает отдельную копию игры. 1 ГБ = миллиард байт.

Обе игры запускали по очереди на одном ПК с Linux: `Windose.exe` через Wine, `dist/needy` напрямую. Через 22 секунды после запуска замеряли память основного процесса. До замера ничего не нажимали. Сцены могли различаться. RSS учитывает общие страницы целиком, PSS — пропорционально доле процесса.

## Сборка

### Что понадобится

- Docker + Compose + Buildx (`linux/amd64`)
- Своя копия **NEEDY GIRL OVERDOSE** для извлечения ресурсов и текстов
- [AssetRipper](https://github.com/AssetRipper/AssetRipper) для экспорта ресурсов
- ILSpy (`ilspycmd`) для декомпиляции `Assembly-CSharp.dll` и `NGO.dll`
- Только для локальной разработки: Rust + Cargo, Python 3 + PyYAML + Pillow + tqdm, FFmpeg

### Подготовка и запуск

1. Экспортируйте установленную игру с помощью AssetRipper в `assets_export/ExportedProject/Assets`.
2. Декомпилируйте `Assembly-CSharp.dll` и `NGO.dll` из `Windose_Data/Managed/` в `decomp/`. Сохраните [структуру каталогов пространств имён](../AGENTS.md#setup-what-to-take-from-the-game).
3. Запустите нужную сборку или тесты через Compose из корня проекта. Bootstrap запустится сам при первом запуске и при потере или обнулении файлов. Старые данные без `data/.bootstrap-files` пересоздаются один раз. После изменения исходных файлов игры можно запустить подготовку вручную:

   ```bash
   docker compose run --rm bootstrap
   ```

Скрипт создаст `data/*.json` и подготовит игровые ресурсы. Включите папки `_NGO/` в экспорт AssetRipper: из них скрипт восстановит недостающие картинки MyPicture в `assets/scene/pics/`.

На ПК игра сначала ищет `assets/` в рабочем каталоге, затем рядом с исполняемым файлом. Настройки `settings.json` и сохранения `saves/` записываются в рабочий каталог.

### Docker Compose

```bash
docker compose run --rm test
docker compose run --rm linux
docker compose run --rm windows
docker compose run --rm build
```

- Linux → `dist/needy`, `dist/needy-linux-x86_64/`, `dist/needy-one`
- Windows → `dist/needy-win64/`, `dist/needy-win64.zip`, `dist/needy-win64-one.exe`
- `build` → Linux + Windows + Android + `dist/SHA256SUMS`
- Rust → `cargo run --release --bin desktop`

После изменения Dockerfile выполните `docker compose build`. В образы попадает только содержимое `docker/`. Сборка читает экспорт игры из локальной папки проекта. Зависимости и результаты компиляции хранятся в томах Docker. Каждая успешная сборка заменяет `dist/SHA256SUMS` списком файлов текущего запуска. Для общего списка используйте `build`.

Для распаковки `needy-one` в Linux нужны `tar` и `zstd`. При локальной разработке можно подготовить данные через `python3 tools/python/bootstrap.py`. На Windows с MSVC доступна команда `py -3 tools/python/packaging/release_windows.py --bundle` (Python 3.14+ или `zstd`).

### Горячие клавиши

Нажмите `Tab` или `Shift+Tab`, чтобы переключаться между окнами на панели задач, включая свёрнутые. Нажмите `F8`, чтобы открыть первое уведомление.

## Android (Docker Compose)

Для `arm64-v8a` и `armeabi-v7a` собираются отдельные APK. Они содержат ресурсы из вашей копии игры и предназначены для личного использования. Не публикуйте их.

Для обновления укажите в `NEEDY_KEY_DIR` абсолютный путь к каталогу со старым `android-debug.keystore` до сборки. По умолчанию Compose создаёт отладочный ключ в томе `keys`. Сделайте резервную копию: при удалении тома ключ пропадёт. С другой подписью обновление невозможно, а удаление игры стирает сохранения.

В Linux прежний скрипт хранил ключ в `${XDG_DATA_HOME:-$HOME/.local/share}/needy-rs`. Путь можно задать в `.env` в корне проекта, например `NEEDY_KEY_DIR=/home/user/.local/share/needy-rs`. Установите `adb` на компьютере для установки APK. Вариант `--unsigned` предназначен для сравнения сборок.

```bash
docker compose run --rm android
docker compose run --rm android arm64
docker compose run --rm android armv7
docker compose run --rm android --unsigned
adb install -r dist/needy-arm64.apk
```

Музыкальный клип (H.264, 960×720) воспроизводится через Android MediaCodec. Для 32 роликов Psyche используется индексированный MJPEG. Сборка повторно использует неизменившиеся файлы из `target/android-video-cache/` (около 362 МиБ).

Пакет `com.needy.desktop` хранит настройки и сохранения в `/data/data/com.needy.desktop/files`.

Прокручивайте списки вертикальным свайпом. Чтобы снова открыть клавиатуру, коснитесь поля Login, текстовой строки ManualHaishin или поля ввода JINE. Для ввода нескольких символов за раз `tools/python/build.py` после `cargo vendor` запускает `tools/python/android/android_ime.py`, который меняет копию miniquad для Android.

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

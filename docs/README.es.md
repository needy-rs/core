<h1 align="center">Needy.rs</h1>

<p align="center">Adaptación no oficial de <b>NEEDY GIRL OVERDOSE</b> / <b>NEEDY STREAMER OVERLOAD</b> en Rust.</p>

<p align="center">
  <a href="https://github.com/needy-rs/core"><img src="https://img.shields.io/badge/GitHub-181717?style=flat-square&logo=github&logoColor=white" alt="GitHub"></a>
  <a href="https://t.me/needy_rs"><img src="https://img.shields.io/badge/Telegram-0088CC?style=flat-square&logo=telegram&logoColor=white" alt="Telegram"></a>
</p>

<p align="center">
  <a href="../README.md">English</a> · <a href="README.ru.md">Русский</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <b>Español</b>
</p>

> **Repositorios oficiales**
>
> Solo [github.com/needy-rs/core](https://github.com/needy-rs/core) y [git.kangel.xyz/needy-rs/core](https://git.kangel.xyz/needy-rs/core) ofrecen siempre la última versión del código fuente.

<p align="center">
  <a href="#plataformas-y-mediciones">Plataformas y mediciones</a> · <a href="#compilación">Compilación</a> · <a href="#android">Android</a> · <a href="#desarrollo">Desarrollo</a> · <a href="#licencias-y-derechos">Licencias</a>
</p>

| Pantalla de inicio | Escritorio del juego |
| :---: | :---: |
| <img src="../photos/start.png" width="480" alt="Pantalla de inicio"> | <img src="../photos/example.png" width="480" alt="Escritorio del juego"> |

## Plataformas y mediciones

| Métrica | Needy Girl Overdose | Needy.rs |
| :--- | ---: | ---: |
| Tamaño sin comprimir | 1,352 GB | 1,166 GB |
| Memoria residente (RSS) a los 22 s del inicio | ~861 MiB | ~233 MiB |
| Memoria proporcional (PSS) a los 22 s del inicio | ~709 MiB | ~152 MiB |
| Plataformas | Windows, macOS | Windows, Linux, Android, macOS (sin verificar) |

La versión portátil para Linux (`docker compose run --rm linux`) incluye `needy` y `assets/`. El empaquetado guarda una sola copia de cada archivo idéntico y comprime los PNG de las escenas sin pérdidas. Conserva `assets/aliases.json`. El archivo `needy-one` ocupa 1,107 GB y extrae una copia aparte al iniciarse por primera vez. 1 GB = mil millones de bytes.

Ambos juegos se ejecutaron por separado en el mismo equipo Linux: `Windose.exe` con Wine y `dist/needy` de forma nativa. Se midió solo el proceso principal a los 22 segundos, sin intervención. Las escenas pueden diferir. El RSS cuenta las páginas compartidas completas y el PSS las reparte entre procesos.

## Compilación

### Requisitos

- Docker + Compose + Buildx (`linux/amd64`)
- Una copia propia de **NEEDY GIRL OVERDOSE** para extraer recursos y textos
- [AssetRipper](https://github.com/AssetRipper/AssetRipper) para exportar los recursos
- ILSpy (`ilspycmd`) para descompilar `Assembly-CSharp.dll` y `NGO.dll`
- Solo para desarrollo local: Rust + Cargo, Python 3 + PyYAML + Pillow + tqdm, FFmpeg

### Preparación y ejecución

1. Exporta el juego instalado a `assets_export/ExportedProject/Assets` con AssetRipper.
2. Descompila `Assembly-CSharp.dll` y `NGO.dll` de `Windose_Data/Managed/` en `decomp/`. Conserva la [estructura de directorios por espacio de nombres](../AGENTS.md#setup-what-to-take-from-the-game).
3. Ejecuta una compilación o las pruebas con Compose desde la raíz del repositorio. Bootstrap se ejecuta automáticamente si falta `data/.bootstrap-files` o si algún archivo registrado falta o está vacío. Para regenerar los datos manualmente:

   ```bash
   docker compose run --rm bootstrap
   ```

El script genera `data/*.json` y los recursos necesarios para ejecutar el juego. Incluye las carpetas `_NGO/` en la exportación de AssetRipper para recuperar las imágenes de MyPicture que falten en `assets/scene/pics/`.

La versión de escritorio busca `assets/` en el directorio de trabajo y, si no lo encuentra, junto al ejecutable. Guarda los ajustes en `settings.json` y las partidas en `saves/` dentro del directorio de trabajo.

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

Ejecuta `docker compose build` después de cambiar el Dockerfile. Los archivos del juego se montan localmente y la caché se guarda en volúmenes de Docker. `dist/SHA256SUMS` cubre la última compilación; usa `build` para incluir todas las plataformas. Linux necesita `tar` y `zstd` para extraer `needy-one`. Para desarrollo local usa `python3 tools/python/bootstrap.py`. Con MSVC en Windows: `py -3 tools/python/packaging/release_windows.py --bundle` (Python 3.14+ o `zstd`).

### Atajos de teclado

Usa `Tab` y `Shift+Tab` para recorrer las ventanas de la barra de tareas, incluidas las minimizadas. Pulsa `F8` para abrir la primera notificación.

## Android (Docker Compose)

Se genera un APK para `arm64-v8a` y otro para `armeabi-v7a`. Ambos contienen recursos de tu copia del juego y son para uso personal. No los publiques.

Para actualizar, define `NEEDY_KEY_DIR` con la ruta absoluta de la carpeta que contiene el `android-debug.keystore` anterior. Por defecto Compose crea una clave de depuración en el volumen `keys`. Haz una copia antes de eliminar el volumen. Otra firma impide actualizar y desinstalar borra las partidas.

```bash
docker compose run --rm android
docker compose run --rm android arm64
docker compose run --rm android armv7
docker compose run --rm android --unsigned
adb install -r dist/needy-arm64.apk
```

Android MediaCodec reproduce el vídeo musical en H.264 a 960×720. Los 32 vídeos de Psyche usan MJPEG indexado. La compilación reutiliza los archivos sin cambios de `target/android-video-cache/` (unos 362 MiB).

El paquete `com.needy.desktop` guarda los ajustes y las partidas en `/data/data/com.needy.desktop/files`.

Desliza el dedo hacia arriba o abajo para recorrer las listas. Para volver a abrir el teclado, toca el campo de Login, una línea de texto de ManualHaishin o el campo de entrada de JINE. Para admitir varios caracteres a la vez, `tools/python/build.py` ejecuta `tools/python/android/android_ime.py` después de `cargo vendor` y modifica la copia de miniquad para Android.

## Desarrollo

Tras preparar los recursos locales, puedes ejecutar las pruebas o simular una partida sin abrir una ventana.

```bash
cargo test
cargo run --release --bin autoplay -- 40000
```

Las pruebas también necesitan los recursos exportados y el código descompilado. Consulta las [opciones de depuración para escritorio](../AGENTS.md#debugging-desktop) y la [estructura del código](../AGENTS.md#where-things-live) en `AGENTS.md`.

## Licencias y derechos

- **Código de la adaptación**. Se distribuye bajo la [GNU GPL v3.0](../LICENSE). Si distribuyes un binario, debes ofrecer también el código fuente correspondiente bajo la GPL.
- **Juego original**. Los derechos de *NEEDY GIRL OVERDOSE* / *NEEDY STREAMER OVERLOAD*, incluidos los personajes, gráficos, música, voces, textos, marcas y demás recursos, pertenecen a sus respectivos titulares. La GPL no cubre estos contenidos.
- **Recursos del juego**. `assets/`, `assets_export/`, `decomp/` y los archivos `data/*.json` generados proceden de tu copia local y se excluyen de Git. No los redistribuyas.
- **Bibliotecas de Rust de terceros**. Cada dependencia conserva su licencia, en su mayoría MIT/Apache-2.0. Consulta `Cargo.lock` y los metadatos de cada paquete. La copia incluida de `quad-snd` conserva su licencia original MIT/Apache-2.0.

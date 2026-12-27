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

Needy.rs funciona en Linux, Windows y Android. Aún no se ha probado en macOS.

**Espacio en disco (Linux x86-64).** `needy-one` ocupa **1,13 GiB**. El primer inicio extrae **1,43 GiB** adicionales (el ejecutable de 20,1 MiB y los recursos). Conservar ambos requiere **2,56 GiB** por versión. Son tamaños lógicos sin las partidas ni los archivos intermedios de compilación. La instalación local de Steam ocupa 1,26 GiB.

| Escena | PSS (MiB) | RSS (MiB) |
| :--- | ---: | ---: |
| Inicio de sesión | 153 | 231 |
| Escritorio, día 10 | 121 | 200 |
| Ajustes | 218 | 297 |
| Tras cambiar la música | 158 | 236 |

PSS reparte las páginas compartidas entre procesos y RSS las cuenta por completo. Las cifras corresponden a un proceso en escenas preparadas en Linux a 960×540 con la interfaz en ruso. El consumo varía según la escena, el idioma y la resolución. Como referencia, en una medición anterior `Windose.exe` registró 1161 MiB de RSS a los 22 segundos de iniciarse desde Steam. Las escenas y los tiempos de medición eran distintos.

## Compilación

### Requisitos

- Rust estable y Cargo
- Python 3 y PyYAML
- Una copia propia de **NEEDY GIRL OVERDOSE** para extraer recursos y textos
- [AssetRipper](https://github.com/AssetRipper/AssetRipper) para exportar los recursos
- ILSpy (`ilspycmd`) para descompilar `Assembly-CSharp.dll` y `NGO.dll`
- `ffmpeg` y `ffprobe` para procesar vídeo y audio

### Preparación y ejecución

1. Exporta el juego instalado a `assets_export/ExportedProject/Assets` con AssetRipper.
2. Descompila `Assembly-CSharp.dll` y `NGO.dll` de `Windose_Data/Managed/` en `decomp/`. Conserva la [estructura de directorios por espacio de nombres](../AGENTS.md#setup-what-to-take-from-the-game).
3. Desde la raíz del repositorio, genera los datos y recursos e inicia la versión de escritorio.

   ```bash
   python3 -m pip install pyyaml
   ./tools/bootstrap.sh
   cargo run --release --bin desktop
   ```

El script genera `data/*.json` y los recursos necesarios para ejecutar el juego. La galería MyPicture requiere una [exportación aparte](../AGENTS.md#2-assetripper-export---assets_export).

La versión de escritorio busca `assets/` en el directorio de trabajo y, si no lo encuentra, junto al ejecutable. Guarda los ajustes en `settings.json` y las partidas en `saves/` dentro del directorio de trabajo.

**Versiones de un solo archivo.** Cada compilación tiene su propio directorio de trabajo: por defecto, `~/.local/share/needy-bundle/<id>/` en Linux y `%LOCALAPPDATA%\needy-bundle\<id>\` en Windows. Antes de actualizar o borrar el directorio anterior, haz una copia de `saves/`, `save.json` (guardado rápido) y `settings.json` si existen. Inicia la nueva versión una vez, ciérrala y copia los datos al nuevo directorio.

### Windows x64 sin WSL

- Rust stable (x64 MSVC) + Visual Studio Build Tools (Desktop development with C++)
- Python 3 (`py`), `ffmpeg` + `ffprobe` (`PATH`)

Tras los pasos 1 y 2, ejecuta estos comandos en cmd desde la raíz del proyecto.

```bat
py -3 -m pip install pyyaml
tools\bootstrap.bat
tools\release.bat
dist\needy.exe
```

Ejecuta el EXE desde la raíz o coloca `assets` a su lado. No publiques los paquetes con recursos del juego.

`tools\bundle.bat` = `tools\bundle-win.bat` = `tools\release.bat --bundle` → `dist\needy-win64.zip` + `dist\needy-win64-one.exe`

### Empaquetado en Linux

- Linux → `tar`, `zstd`
- Linux → Windows x64 → `cargo-xwin`, Python 3.14+ / `zstd`

```bash
./tools/release.sh      # Linux — dist/needy
./tools/bundle.sh       # Linux — dist/needy-one
./dist/needy-one --install-desktop  # Linux — Needy.rs (.desktop)
./tools/bundle-win.sh   # Windows — dist/needy-win64 + un único archivo EXE
```

### Atajos de teclado

Usa `Tab` y `Shift+Tab` para recorrer las ventanas de la barra de tareas, incluidas las minimizadas. Pulsa `F8` para abrir la primera notificación.

## Android (Linux + Docker)

Se genera un APK para `arm64-v8a` y otro para `armeabi-v7a`. Ambos contienen recursos de tu copia del juego y son para uso personal. No los publiques.

Necesitas Docker (la imagen `notfl3/cargo-apk` incluye cargo-quad-apk, el SDK y el NDK de Android y Java 8), rustup con Rust 1.87.0 y `adb` para la instalación.

```bash
./tools/android_build.sh          # dist/needy-arm64.apk + dist/needy-armv7.apk
./tools/android_build.sh arm64    # solo arm64
./tools/android_build.sh armv7    # solo armv7
adb install -r dist/needy-arm64.apk
```

`tools/android_assets.sh` prepara los recursos en `android_assets/` con `ffmpeg` y `ffprobe` en el equipo de compilación. Android MediaCodec reproduce el vídeo musical en H.264 a 960×720. Los 32 vídeos de Psyche usan MJPEG indexado. La compilación reutiliza los archivos sin cambios de `target/android-video-cache/` (unos 362 MiB).

El paquete `com.needy.desktop` guarda los ajustes y las partidas en `/data/data/com.needy.desktop/files`.

Desliza el dedo hacia arriba o abajo para recorrer las listas. Para volver a abrir el teclado, toca el campo de Login, una línea de texto de ManualHaishin o el campo de entrada de JINE. Para admitir varios caracteres a la vez, `tools/android_build.sh` ejecuta `tools/python/android_ime.py` después de `cargo vendor` y modifica la copia de miniquad para Android.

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

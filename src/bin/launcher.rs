//! Самораспаковывающийся запускатор одного файла: `needy-one`.
//!
//! Формат файла:
//!   [ELF launcher][tar.zst: needy + assets][u64 offset архива][16 байт "NEEDY_PKG_V1\0\0\0\0"]
//!
//! При первом запуске архив распаковывается в `~/.local/share/needy-bundle/<id>`,
//! затем запускается игра из этой папки. Дальше распаковка не повторяется.
//! Нужен системный `tar` с поддержкой zstd (стандартный GNU tar на Linux).

use std::env;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

const MAGIC: [u8; 16] = *b"NEEDY_PKG_V1\0\0\0\0";

fn cache_root() -> PathBuf {
    if let Ok(p) = env::var("NEEDY_BUNDLE_DIR") {
        return PathBuf::from(p);
    }
    let base = env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|_| env::var("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|_| PathBuf::from("."));
    base.join("needy-bundle")
}

fn die(msg: &str) -> ! {
    eprintln!("needy-one: {msg}");
    std::process::exit(1);
}

fn main() {
    let exe = env::current_exe().unwrap_or_else(|e| die(&format!("current_exe: {e}")));
    let mut f = File::open(&exe).unwrap_or_else(|e| die(&format!("open self: {e}")));
    let len = f.metadata().unwrap_or_else(|e| die(&format!("metadata: {e}"))).len();
    if len < 32 {
        die("файл повреждён (нет footer)");
    }
    let mut tail = [0u8; 32];
    if let Err(e) = f.seek(SeekFrom::End(-32)).and_then(|_| f.read_exact(&mut tail)) {
        die(&format!("read footer: {e}"));
    }
    if tail[16..] != MAGIC {
        die("это не bundled-бинарник (нет метки NEEDY_PKG_V1)");
    }
    let offset = u64::from_le_bytes(tail[..8].try_into().unwrap());
    let version = u64::from_le_bytes(tail[8..16].try_into().unwrap());
    if offset >= len.saturating_sub(32) {
        die("смещение архива вне файла");
    }
    let archive_len = len - 32 - offset;

    // версия из bundle.sh (хеш архива): обновлённый bundle распакуется в новую папку
    let id = format!("{version:016x}-{archive_len:x}");
    let dir = cache_root().join(&id);
    let game = dir.join("needy");

    if !game.exists() {
        let tmp = cache_root().join(format!("{id}.tmp-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap_or_else(|e| die(&format!("mkdir {}: {e}", tmp.display())));

        let mut child = Command::new("tar")
            .args(["--zstd", "-xf", "-", "-C"])
            .arg(&tmp)
            .stdin(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| die(&format!("не удалось запустить tar (нужен tar с zstd): {e}")));
        {
            let mut stdin = child.stdin.take().unwrap();
            f.seek(SeekFrom::Start(offset)).unwrap_or_else(|e| die(&format!("seek archive: {e}")));
            let mut left = archive_len;
            let mut buf = vec![0u8; 1 << 20];
            while left > 0 {
                let want = buf.len().min(left as usize);
                let n = f.read(&mut buf[..want]).unwrap_or_else(|e| die(&format!("read archive: {e}")));
                if n == 0 {
                    break;
                }
                stdin.write_all(&buf[..n]).unwrap_or_else(|e| die(&format!("pipe: {e}")));
                left -= n as u64;
            }
        }
        let status = child.wait().unwrap_or_else(|e| die(&format!("tar wait: {e}")));
        if !status.success() {
            let _ = fs::remove_dir_all(&tmp);
            die("tar завершился с ошибкой");
        }
        // атомарно: tmp -> final
        if dir.exists() {
            let _ = fs::remove_dir_all(&dir);
        }
        fs::rename(&tmp, &dir).unwrap_or_else(|e| die(&format!("rename: {e}")));
    }

    // запуск игры с рабочей папкой bundle (assets/settings/saves рядом)
    #[cfg(unix)]
    {
        let err = Command::new(&game)
            .current_dir(&dir)
            .args(env::args_os().skip(1))
            .exec();
        die(&format!("exec {}: {err}", game.display()));
    }
    #[cfg(not(unix))]
    {
        let status = Command::new(&game)
            .current_dir(&dir)
            .args(env::args_os().skip(1))
            .status()
            .unwrap_or_else(|e| die(&format!("run {}: {e}", game.display())));
        std::process::exit(status.code().unwrap_or(1));
    }
}

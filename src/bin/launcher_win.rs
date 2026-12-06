//! Windows one-file launcher: ELF/PE launcher + uncompressed tar (needy.exe + assets).
//! Формат как у Linux `needy-one`: [launcher][tar][u64 offset][u64 version][16 байт MAGIC].
//! Распаковка в `%LOCALAPPDATA%\needy-bundle\<version>`, затем запуск `needy.exe`.

use std::env;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

const MAGIC: [u8; 16] = *b"NEEDY_PKG_V1\0\0\0\0";

fn die(msg: &str) -> ! {
    eprintln!("needy-one: {msg}");
    std::process::exit(1);
}

fn cache_root() -> PathBuf {
    if let Ok(p) = env::var("NEEDY_BUNDLE_DIR") {
        return PathBuf::from(p);
    }
    env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|_| env::var("USERPROFILE").map(|h| PathBuf::from(h).join("AppData/Local")))
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("needy-bundle")
}

fn field(b: &[u8]) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    String::from_utf8_lossy(&b[..end]).trim().to_string()
}

fn extract_tar(f: &mut File, offset: u64, len: u64, dst: &Path) -> std::io::Result<()> {
    f.seek(SeekFrom::Start(offset))?;
    let mut left = len;
    let mut header = [0u8; 512];
    while left >= 512 {
        f.read_exact(&mut header)?;
        left -= 512;
        if header.iter().all(|&b| b == 0) {
            break;
        }
        let name = field(&header[0..100]);
        if name.is_empty() {
            continue;
        }
        let size = u64::from_str_radix(field(&header[124..136]).as_str(), 8).unwrap_or(0);
        let typ = header[156];
        let rel: PathBuf = name
            .split('/')
            .filter(|p| !p.is_empty() && *p != "." && *p != "..")
            .collect();
        if rel.as_os_str().is_empty() {
            continue;
        }
        let out = dst.join(rel);
        if typ == b'5' {
            fs::create_dir_all(&out)?;
            continue;
        }
        let is_file = typ == b'0' || typ == 0;
        let pad = (512 - (size % 512)) % 512;
        if is_file {
            if let Some(parent) = out.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut file = File::create(&out)?;
            let mut body = vec![0u8; 1 << 20];
            let mut need = size;
            while need > 0 {
                let want = body.len().min(need as usize);
                f.read_exact(&mut body[..want])?;
                file.write_all(&body[..want])?;
                need -= want as u64;
            }
            if pad > 0 {
                let mut skip = vec![0u8; pad as usize];
                f.read_exact(&mut skip)?;
            }
        } else {
            let mut skip = vec![0u8; (size + pad) as usize];
            f.read_exact(&mut skip)?;
        }
        left = left.saturating_sub(size + pad);
    }
    Ok(())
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
        die("это не bundled-exe (нет метки NEEDY_PKG_V1)");
    }
    let offset = u64::from_le_bytes(tail[..8].try_into().unwrap());
    let version = u64::from_le_bytes(tail[8..16].try_into().unwrap());
    if offset >= len.saturating_sub(32) {
        die("смещение архива вне файла");
    }
    let archive_len = len - 32 - offset;
    let id = format!("{version:016x}-{archive_len:x}");
    let dir = cache_root().join(&id);
    let game = dir.join("needy.exe");

    if !game.exists() {
        let tmp = cache_root().join(format!("{id}.tmp-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap_or_else(|e| die(&format!("mkdir {}: {e}", tmp.display())));
        extract_tar(&mut f, offset, archive_len, &tmp)
            .unwrap_or_else(|e| die(&format!("распаковка tar: {e}")));
        if dir.exists() {
            let _ = fs::remove_dir_all(&dir);
        }
        fs::rename(&tmp, &dir).unwrap_or_else(|e| die(&format!("rename: {e}")));
    }

    let status = Command::new(&game)
        .current_dir(&dir)
        .args(env::args_os().skip(1))
        .status()
        .unwrap_or_else(|e| die(&format!("run {}: {e}", game.display())));
    std::process::exit(status.code().unwrap_or(1));
}

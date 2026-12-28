use std::env;
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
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

fn invalid(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

fn extract_tar(f: &mut impl Read, dst: &Path) -> io::Result<()> {
    let mut header = [0u8; 512];
    loop {
        f.read_exact(&mut header)?;
        if header.iter().all(|&b| b == 0) {
            f.read_exact(&mut header)?;
            if header.iter().any(|&b| b != 0) {
                return Err(invalid("invalid tar terminator"));
            }
            return Ok(());
        }
        let name = field(&header[0..100]);
        let size = u64::from_str_radix(&field(&header[124..136]), 8).map_err(|_| invalid("invalid tar size"))?;
        let typ = header[156];
        if name.contains(['\\', ':'])
            || name.split('/').any(|p| matches!(p, "" | "." | ".."))
            || !(name == "needy.exe" || name.starts_with("assets/"))
            || !matches!(typ, b'0' | 0)
        {
            return Err(invalid("invalid bundle entry"));
        }
        let out = dst.join(name);
        fs::create_dir_all(out.parent().unwrap())?;
        let mut file = File::create_new(out)?;
        if io::copy(&mut f.take(size), &mut file)? != size {
            return Err(invalid("truncated tar entry"));
        }
        let pad = (512 - (size % 512)) % 512;
        f.read_exact(&mut header[..pad as usize])?;
    }
}

#[cfg(any(windows, test))]
fn extract_zstd(input: impl Read, dst: &Path) -> io::Result<()> {
    let mut stream = ruzstd::StreamingDecoder::new(input).map_err(io::Error::other)?;
    extract_tar(&mut stream, dst)?;
    io::copy(&mut stream, &mut io::sink())?;
    let checksum = stream.decoder.get_checksum_from_data();
    if checksum.is_none() || checksum != stream.decoder.get_calculated_checksum() {
        return Err(invalid("invalid zstd checksum"));
    }
    Ok(())
}

fn extract_bundle(f: &mut File, offset: u64, len: u64, dst: &Path) -> io::Result<()> {
    f.seek(SeekFrom::Start(offset))?;
    let input = io::BufReader::new(f.take(len));
    #[cfg(any(windows, test))]
    let mut input = input;
    #[cfg(any(windows, test))]
    if io::BufRead::fill_buf(&mut input)?.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]) {
        return extract_zstd(input, dst);
    }
    extract_tar(&mut { input }, dst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_truncated_tar_and_unsafe_names() {
        for name in [
            "../escape",
            "assets/../escape",
            "assets/drive:file",
            "assets/..\\escape",
        ] {
            let mut header = [0u8; 512];
            header[..name.len()].copy_from_slice(name.as_bytes());
            header[124] = b'0';
            assert!(extract_tar(&mut &header[..], Path::new(".")).is_err());
        }
        assert!(extract_tar(&mut &[0u8; 512][..], Path::new(".")).is_err());
    }

    #[test]
    #[ignore = "requires a local Windows one-file build and extraction directory"]
    fn unpack_local_windows_bundle() {
        let mut file = File::open(env::var_os("NEEDY_TEST_BUNDLE").unwrap()).unwrap();
        let dst = PathBuf::from(env::var_os("NEEDY_TEST_EXTRACT").unwrap());
        fs::create_dir(&dst).unwrap();
        let end = file.seek(SeekFrom::End(-32)).unwrap();
        let mut footer = [0; 32];
        file.read_exact(&mut footer).unwrap();
        assert_eq!(footer[16..], MAGIC);
        let offset = u64::from_le_bytes(footer[..8].try_into().unwrap());
        extract_bundle(&mut file, offset, end - offset, &dst).unwrap();
        assert!(dst.join("needy.exe").is_file());
    }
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
        if let Err(e) = extract_bundle(&mut f, offset, archive_len, &tmp) {
            let _ = fs::remove_dir_all(&tmp);
            die(&format!("распаковка архива: {e}"));
        }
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

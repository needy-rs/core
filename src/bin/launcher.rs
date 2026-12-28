use std::env;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

const MAGIC: [u8; 16] = *b"NEEDY_PKG_V1\0\0\0\0";

#[cfg(target_os = "linux")]
fn desktop_path(path: &std::path::Path, executable: bool) -> std::io::Result<String> {
    let value = path
        .to_str()
        .filter(|s| !s.contains(['\n', '\r']))
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "invalid desktop path"))?;
    let mut result = String::new();
    for ch in value.chars() {
        if executable {
            match ch {
                '"' | '`' | '$' | '\\' => result.push_str("\\\\"),
                '%' => result.push('%'),
                _ => {}
            }
        }
        if ch == '\\' {
            result.push('\\');
        }
        result.push(ch);
    }
    Ok(result)
}

#[cfg(target_os = "linux")]
#[test]
fn desktop_paths_escape_exec_fields_and_reject_line_breaks() {
    let path = std::path::Path::new("/Games 100%/$test");
    assert_eq!(desktop_path(path, true).unwrap(), r"/Games 100%%/\\$test");
    assert_eq!(desktop_path(path, false).unwrap(), "/Games 100%/$test");
    assert!(desktop_path(std::path::Path::new("/x\nExec=other"), true).is_err());
}

#[cfg(target_os = "linux")]
fn install_desktop(exe: &std::path::Path) -> std::io::Result<()> {
    let data = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "HOME"))?;
    let apps = data.join("applications");
    let icons = data.join("icons/hicolor/192x192/apps");
    let icon = icons.join("needy.rs.png");
    let entry = apps.join("needy.rs.desktop");
    let exec = desktop_path(exe, true)?;
    let image = desktop_path(&icon, false)?;
    fs::create_dir_all(icons)?;
    fs::create_dir_all(apps)?;
    fs::write(icon, include_bytes!("../../android_res/mipmap-xxxhdpi/ic_launcher.png"))?;
    let desktop = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Needy.rs\n\
         Exec=\"{exec}\"\n\
         Icon={image}\n\
         StartupWMClass=needy.rs\n\
         Categories=Game;\n\
         Terminal=false\n"
    );
    fs::write(&entry, desktop)?;
    println!("{}", entry.display());
    Ok(())
}

#[cfg(target_os = "linux")]
fn application_scope() {
    let Ok(group) = fs::read_to_string("/proc/self/cgroup") else {
        return;
    };
    if !group.contains("/user.slice/") || group.contains("/app-needy.rs-") || group.contains("/app-needy.rs@") {
        return;
    }
    let pid = std::process::id().to_string();
    let unit = format!("app-needy.rs-{pid}.scope");
    let _ = Command::new("busctl")
        .args([
            "--user",
            "--timeout=1s",
            "call",
            "org.freedesktop.systemd1",
            "/org/freedesktop/systemd1",
            "org.freedesktop.systemd1.Manager",
            "StartTransientUnit",
            "ssa(sv)a(sa(sv))",
            &unit,
            "fail",
            "3",
            "Slice",
            "s",
            "app.slice",
            "Description",
            "s",
            "Needy.rs",
            "PIDs",
            "au",
            "1",
            &pid,
            "0",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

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

    #[cfg(target_os = "linux")]
    if env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--install-desktop")) {
        return install_desktop(&exe).unwrap_or_else(|e| die(&format!("desktop: {e}")));
    }

    let id = format!("{version:016x}-{archive_len:x}");
    let dir = cache_root().join(&id);
    let game = dir.join("Needy.rs");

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
            f.seek(SeekFrom::Start(offset))
                .unwrap_or_else(|e| die(&format!("seek archive: {e}")));
            let mut left = archive_len;
            let mut buf = vec![0u8; 1 << 20];
            while left > 0 {
                let want = buf.len().min(left as usize);
                let n = f
                    .read(&mut buf[..want])
                    .unwrap_or_else(|e| die(&format!("read archive: {e}")));
                if n == 0 {
                    break;
                }
                stdin
                    .write_all(&buf[..n])
                    .unwrap_or_else(|e| die(&format!("pipe: {e}")));
                left -= n as u64;
            }
        }
        let status = child.wait().unwrap_or_else(|e| die(&format!("tar wait: {e}")));
        if !status.success() {
            let _ = fs::remove_dir_all(&tmp);
            die("tar завершился с ошибкой");
        }

        if dir.exists() {
            let _ = fs::remove_dir_all(&dir);
        }
        fs::rename(&tmp, &dir).unwrap_or_else(|e| die(&format!("rename: {e}")));
    }

    #[cfg(unix)]
    {
        #[cfg(target_os = "linux")]
        application_scope();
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

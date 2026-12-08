//! The user's own RAR program, when there is one: WinRAR's console tool
//! (`Rar.exe`) on Windows, `rar` on Linux and macOS (the same makers').
//! RAR cannot be written by any open library, so a RAR archive is written
//! only through it; nothing of it comes with Renome. Found where the
//! option points (the program, or the folder it is in), else where it is
//! installed by default, else on the `PATH`.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The program's file name.
const EXE: &str = if cfg!(windows) { "Rar.exe" } else { "rar" };

/// Where to look, in order: what the option says, then the usual places.
fn candidates(option: &str) -> Vec<PathBuf> {
    let option = option.trim();
    if !option.is_empty() {
        let p = PathBuf::from(option);
        // WinRAR's window program, or the folder: its console tool beside it.
        let is_window = p
            .file_name()
            .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("winrar.exe"));
        let p = if p.is_dir() {
            p.join(EXE)
        } else if is_window {
            p.with_file_name(EXE)
        } else {
            p
        };
        // In a Flatpak, a path of the system (`/usr/bin/rar`) is seen
        // under `/run/host`.
        let mut v = vec![p.clone()];
        if let Some(host) = host_path(&p) {
            v.push(host);
        }
        return v;
    }
    let mut v = Vec::new();
    if cfg!(windows) {
        for var in ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"] {
            if let Some(d) = std::env::var_os(var) {
                v.push(PathBuf::from(d).join("WinRAR").join(EXE));
            }
        }
    } else {
        for d in ["/usr/bin", "/usr/local/bin", "/opt/homebrew/bin"] {
            v.push(Path::new(d).join(EXE));
        }
        // The system's own, seen from inside a Flatpak (which may read
        // the system's programs, read only, under `/run/host`).
        if in_flatpak() {
            for d in ["/run/host/usr/bin", "/run/host/usr/local/bin"] {
                v.push(Path::new(d).join(EXE));
            }
        }
        // Installed for the person alone (Homebrew on Linux, ~/.local/bin).
        if let Some(home) = std::env::var_os("HOME") {
            v.push(PathBuf::from(&home).join(".local/bin").join(EXE));
        }
        v.push(Path::new("/home/linuxbrew/.linuxbrew/bin").join(EXE));
    }
    if let Some(path) = std::env::var_os("PATH") {
        v.extend(std::env::split_paths(&path).map(|d| d.join(EXE)));
    }
    v
}

/// Whether this program runs inside a Flatpak.
fn in_flatpak() -> bool {
    cfg!(target_os = "linux") && Path::new("/.flatpak-info").exists()
}

/// A system path (`/usr/…`) as a Flatpak sees it (`/run/host/usr/…`), when
/// this program runs in one and the path itself is not there.
fn host_path(p: &Path) -> Option<PathBuf> {
    if !in_flatpak() || p.exists() || !p.starts_with("/usr") {
        return None;
    }
    let host = Path::new("/run/host").join(p.strip_prefix("/").ok()?);
    host.exists().then_some(host)
}

fn command(exe: &Path) -> Command {
    let mut cmd = Command::new(exe);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // No console window flashing up.
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

/// Whether the file is named as the RAR program is (`rar`, `Rar.exe`, any
/// case). Nothing else is ever run: the option may point anywhere, and a
/// program of a window (Notepad, say) would open and keep the check
/// waiting.
fn named_rar(exe: &Path) -> bool {
    exe.file_name().is_some_and(|n| {
        let n = n.to_string_lossy();
        n.eq_ignore_ascii_case("rar") || n.eq_ignore_ascii_case("rar.exe")
    })
}

/// The version the program says (`rar -iver`), when it is a RAR program:
/// a file named as one (`rar`, `Rar.exe`), not kept from running by the
/// system (macOS: downloaded and not allowed yet), that answers with a version within ten
/// seconds (else it is stopped).
pub fn version(exe: &Path) -> Option<String> {
    if !exe.is_file() || !named_rar(exe) || quarantined(exe) {
        return None;
    }
    let mut child = command(exe).arg("-iver").spawn().ok()?;
    let mut stdout = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut v = Vec::new();
        let _ = std::io::Read::read_to_end(&mut stdout, &mut v);
        v
    });
    let start = std::time::Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if start.elapsed() < std::time::Duration::from_secs(10) => {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    let out = reader.join().ok()?;
    let v = String::from_utf8_lossy(&out).trim().to_string();
    (status.success() && v.chars().next().is_some_and(|c| c.is_ascii_digit())).then_some(v)
}

/// The RAR program to use and its version: the option's (empty: looked
/// for), or `None` when there is none that answers as one.
pub fn find(option: &str) -> Option<(PathBuf, String)> {
    candidates(option)
        .into_iter()
        .find_map(|p| version(&p).map(|v| (p, v)))
}

/// Whether macOS keeps the file marked as downloaded and not allowed yet
/// (`com.apple.quarantine` without its "user approved" flag, 0x40): the
/// system does not let such a program run (Gatekeeper). It is never
/// started: the system would put up its own warning (with "Move to
/// Trash") and keep it waiting. Elsewhere, never.
#[cfg(target_os = "macos")]
fn quarantined(exe: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(c) = std::ffi::CString::new(exe.as_os_str().as_bytes()) else {
        return false;
    };
    let name = c"com.apple.quarantine";
    let mut buf = [0u8; 256];
    // SAFETY: both strings end with a nul; the buffer's length is given.
    let n = unsafe {
        libc::getxattr(
            c.as_ptr(),
            name.as_ptr(),
            buf.as_mut_ptr().cast(),
            buf.len(),
            0,
            0,
        )
    };
    n >= 0 && !quarantine_approved(&buf[..n as usize])
}

/// A `com.apple.quarantine` value ("0083;…;Safari;…") whose flags say the
/// user allowed the file.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn quarantine_approved(value: &[u8]) -> bool {
    let text = String::from_utf8_lossy(value);
    let flags = text.split(';').next().unwrap_or_default();
    u32::from_str_radix(flags.trim(), 16).is_ok_and(|f| f & 0x40 != 0)
}

#[cfg(not(target_os = "macos"))]
fn quarantined(_exe: &Path) -> bool {
    false
}

/// When no RAR program answers ([`find`] gives `None`): the one the option
/// names (or the first found where it is usually installed) that the
/// system refuses to start because it came from the internet and was not
/// allowed yet (macOS), to tell how to allow it.
pub fn blocked(option: &str) -> Option<PathBuf> {
    candidates(option)
        .into_iter()
        .find(|p| p.is_file() && named_rar(p) && quarantined(p))
}

/// A spare file or folder for `path`'s work, named `.NAME.renome-KIND`
/// beside it (so files are linked there rather than copied). On Windows,
/// for a path of 240 characters or more, it is in the system's temporary
/// folder instead: a program cannot be started in a folder that long (the
/// system refuses it, "the directory name is invalid"), and `Rar.exe`
/// creates an archive at such a path but cannot update one there (it
/// stops with a write error).
fn spare(path: &Path, kind: &str) -> PathBuf {
    let file = path.file_name().unwrap_or_default().to_string_lossy();
    let name = format!(".{file}.renome-{kind}");
    let beside = path.with_file_name(&name);
    let long = std::path::absolute(&beside)
        .map(|p| p.as_os_str().len())
        .unwrap_or(0)
        >= 240;
    if cfg!(windows) && long {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        // The kind keeps its extension (the program adds `.rar` to a name
        // without it).
        return std::env::temp_dir().join(format!("renome-{}-{n}-{kind}", std::process::id()));
    }
    beside
}

/// Puts `from` in `to`'s place: renamed when it can be, else (another
/// disk: the temporary folder) copied beside `to` first and renamed there.
fn take_place(from: &Path, to: &Path) -> Result<(), String> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    let file = to.file_name().unwrap_or_default().to_string_lossy();
    let near = to.with_file_name(format!(".{file}.renome-in"));
    let moved = std::fs::copy(from, &near)
        .and_then(|_| std::fs::rename(&near, to))
        .map_err(|e| e.to_string());
    if moved.is_err() {
        let _ = std::fs::remove_file(&near);
    }
    let _ = std::fs::remove_file(from);
    moved
}

/// Writes `files` (name inside the archive, bytes) into a new RAR 5
/// archive at `path` with the program `exe`: they are put in a work folder
/// beside it first, taken away after. Errors: a name that is not a plain
/// relative path, the program's exit code and message.
pub fn write(exe: &Path, path: &Path, files: &[(&str, &[u8])]) -> Result<(), String> {
    let dir = path.parent().ok_or("no folder")?;
    let work = spare(path, "rar");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir(&work).map_err(|e| e.to_string())?;
    let made = (|| {
        let mut list = String::new();
        for (name, data) in files {
            let rel = Path::new(name);
            if name.is_empty()
                || rel.is_absolute()
                || rel
                    .components()
                    .any(|c| !matches!(c, std::path::Component::Normal(_)))
            {
                return Err(format!("name {name}"));
            }
            let to = work.join(rel);
            if let Some(d) = to.parent() {
                std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
            }
            std::fs::write(&to, data).map_err(|e| e.to_string())?;
            list.push_str(&list_name(name));
            list.push('\n');
        }
        let list_file = work.join(".renome-list");
        std::fs::write(&list_file, list).map_err(|e| e.to_string())?;
        let target = std::path::absolute(dir.join(path.file_name().unwrap_or_default()))
            .map_err(|e| e.to_string())?;
        // Add, no messages, the best compression, RAR 5, the list in UTF-8.
        let out = command(exe)
            .current_dir(&work)
            .args(["a", "-idq", "-m5", "-ma5", "-scfl", "--"])
            .arg(&target)
            .arg("@.renome-list")
            .output()
            .map_err(|e| e.to_string())?;
        if out.status.success() {
            Ok(())
        } else {
            let msg = String::from_utf8_lossy(&out.stderr);
            Err(format!(
                "rar {}: {}",
                out.status.code().unwrap_or(-1),
                msg.trim()
            ))
        }
    })();
    let _ = std::fs::remove_dir_all(&work);
    if made.is_err() {
        let _ = std::fs::remove_file(path);
    }
    made
}

/// Writes the files on disk `files` (name inside the archive, the file)
/// into a new RAR 5 archive at `path` (best level), with the program
/// `exe`. The files are linked (else copied) into a work folder beside it
/// first, taken away after. What it holds is checked against `want` (name,
/// size, CRC-32) when given. Errors as [`write()`]'s, `rarVerify`.
pub fn write_files(
    exe: &Path,
    path: &Path,
    files: &[(&str, &Path)],
    want: Option<&[(String, u64, u32)]>,
) -> Result<(), String> {
    let work = spare(path, "rar");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir(&work).map_err(|e| e.to_string())?;
    let made = (|| {
        let mut names = Vec::new();
        for (name, from) in files {
            let rel = Path::new(name);
            if name.is_empty()
                || rel
                    .components()
                    .any(|c| !matches!(c, std::path::Component::Normal(_)))
            {
                return Err(format!("rarFailed: name {name}"));
            }
            let to = work.join(rel);
            if let Some(d) = to.parent() {
                std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
            }
            if std::fs::hard_link(from, &to).is_err() {
                std::fs::copy(from, &to).map_err(|e| e.to_string())?;
            }
            names.push(*name);
        }
        // The program adds `.rar` to a name without it.
        let target = if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("rar"))
        {
            path.to_path_buf()
        } else {
            let mut t = path.as_os_str().to_owned();
            t.push(".rar");
            PathBuf::from(t)
        };
        let _ = std::fs::remove_file(&target);
        run(exe, Some(&work), "a", &target, &names)?;
        if target != path {
            std::fs::rename(&target, path).map_err(|e| e.to_string())?;
        }
        if let Some(want) = want {
            let mut have: Vec<(String, u64, u32)> = Vec::new();
            renome_archive::read(path, |e, data| {
                if e.dir || e.other {
                    return Ok(true);
                }
                let mut h = crc32fast::Hasher::new();
                let mut n = 0u64;
                let mut buf = vec![0u8; 1 << 16];
                loop {
                    let k = std::io::Read::read(data, &mut buf).map_err(|e| e.to_string())?;
                    if k == 0 {
                        break;
                    }
                    h.update(&buf[..k]);
                    n += k as u64;
                }
                have.push((e.name.clone(), n, h.finalize()));
                Ok(true)
            })
            .map_err(|_| "rarVerify".to_string())?;
            let mut want = want.to_vec();
            have.sort();
            want.sort();
            if have != want {
                return Err("rarVerify".into());
            }
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&work);
    if made.is_err() {
        let _ = std::fs::remove_file(path);
    }
    made
}

/// Name, size and CRC-32 of each file in a RAR archive (`None`: it cannot
/// be read whole).
pub fn contents(path: &Path) -> Option<Vec<(String, u64, u32)>> {
    let mut have = Vec::new();
    renome_archive::read(path, |e, data| {
        if e.dir || e.other || e.encrypted {
            return Ok(!e.encrypted);
        }
        let mut h = crc32fast::Hasher::new();
        let mut n = 0u64;
        let mut buf = vec![0u8; 1 << 16];
        loop {
            let k = std::io::Read::read(data, &mut buf).map_err(|e| e.to_string())?;
            if k == 0 {
                break;
            }
            h.update(&buf[..k]);
            n += k as u64;
        }
        have.push((e.name.clone(), n, h.finalize()));
        Ok(true)
    })
    .ok()?;
    Some(have)
}

/// Where the program's option comes from (the settings file, read by the
/// services crate), set once when the program starts.
static OPTION: std::sync::OnceLock<fn() -> String> = std::sync::OnceLock::new();
/// The program found for an option, kept so it is not asked again for
/// every file.
static FOUND: std::sync::Mutex<Option<(std::time::Instant, String, Option<PathBuf>)>> =
    std::sync::Mutex::new(None);

/// Tells where the option is read from (called once at start).
pub fn set_option_source(read: fn() -> String) {
    let _ = OPTION.set(read);
}

/// The RAR program to use now: the option's (read again each time, so a
/// change in the Options counts), else the one found in the usual places;
/// `None` when there is none.
pub fn program() -> Option<PathBuf> {
    let mut found = FOUND.lock().unwrap_or_else(|e| e.into_inner());
    // Asked for many files in a row: the answer of the last two seconds.
    if let Some((at, _, p)) = found.as_ref()
        && at.elapsed() < std::time::Duration::from_secs(2)
    {
        return p.clone();
    }
    let option = OPTION.get().map(|f| f()).unwrap_or_default();
    if let Some((_, o, p)) = found.as_mut()
        && *o == option
    {
        let p = p.clone();
        *found = Some((std::time::Instant::now(), option, p.clone()));
        return p;
    }
    let p = find(&option).map(|(p, _)| p);
    *found = Some((std::time::Instant::now(), option, p.clone()));
    p
}

/// Whether the file is a RAR archive (by its first bytes).
pub fn is_rar(path: &Path) -> bool {
    let mut head = [0u8; 8];
    std::fs::File::open(path)
        .and_then(|mut f| std::io::Read::read(&mut f, &mut head))
        .is_ok_and(|n| renome_archive::is_rar(&head[..n]))
}

/// An entry of an archive: its name, and its content (`None`: a folder or
/// a link).
pub type Entry = (String, Option<Vec<u8>>);

/// Every entry of a RAR archive, read whole: name, `None` for a folder,
/// else the content. Errors as text (`archiveLocked` for a password).
pub fn entries(path: &Path) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    let mut locked = false;
    renome_archive::read(path, |e, data| {
        if e.encrypted {
            locked = true;
            return Ok(false);
        }
        if e.dir || e.other {
            out.push((e.name.clone(), None));
            return Ok(true);
        }
        let mut d = Vec::new();
        std::io::Read::read_to_end(data, &mut d).map_err(|e| e.to_string())?;
        out.push((e.name.clone(), Some(d)));
        Ok(true)
    })
    .map_err(|e| format!("archiveBroken: {e}"))?;
    if locked {
        return Err("archiveLocked".into());
    }
    Ok(out)
}

/// The archive's file entries by name, case kept.
fn files_of(all: &[Entry]) -> Vec<(&str, &[u8])> {
    all.iter()
        .filter_map(|(n, d)| d.as_deref().map(|d| (n.as_str(), d)))
        .collect()
}

/// Puts `data` in the RAR archive at `path` as entry `name` (in its place
/// when it is there, added when not), or takes the entry out for `None`,
/// with the program `exe`. Only that entry changes: the others are not
/// compressed again, and the archive keeps its format (RAR 4 stays RAR 4).
/// The work is done on a copy beside it, read back whole (every other
/// file as it was, the entry as asked) before it takes the archive's
/// place. Errors: `archiveBroken: …`, `archiveLocked`, `rarFailed: …`,
/// `rarVerify`.
pub fn put(exe: &Path, path: &Path, name: &str, data: Option<&[u8]>) -> Result<(), String> {
    edit(exe, path, &[(name, data)])
}

/// [`put`] for several entries at once.
pub fn edit(exe: &Path, path: &Path, changes: &[(&str, Option<&[u8]>)]) -> Result<(), String> {
    let before = entries(path)?;
    // The program adds `.rar` to a name without it: the copy has it.
    let copy = spare(path, "new.rar");
    let work = spare(path, "work");
    let _ = std::fs::remove_dir_all(&work);
    let done = (|| {
        std::fs::copy(path, &copy).map_err(|e| e.to_string())?;
        let gone: Vec<&str> = changes
            .iter()
            .filter(|(n, d)| d.is_none() && before.iter().any(|(b, _)| b == n))
            .map(|(n, _)| *n)
            .collect();
        if !gone.is_empty() {
            run(exe, None, "d", &copy, &gone)?;
        }
        let added: Vec<(&str, &[u8])> = changes
            .iter()
            .filter_map(|(n, d)| d.map(|d| (*n, d)))
            .collect();
        if !added.is_empty() {
            std::fs::create_dir(&work).map_err(|e| e.to_string())?;
            for (n, d) in &added {
                let rel = Path::new(n);
                if n.is_empty()
                    || rel
                        .components()
                        .any(|c| !matches!(c, std::path::Component::Normal(_)))
                {
                    return Err(format!("rarFailed: name {n}"));
                }
                let to = work.join(rel);
                if let Some(d) = to.parent() {
                    std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
                }
                std::fs::write(&to, d).map_err(|e| e.to_string())?;
            }
            let names: Vec<&str> = added.iter().map(|(n, _)| *n).collect();
            run(exe, Some(&work), "a", &copy, &names)?;
        }
        // Read back: what was there, but the entries changed.
        let after = entries(&copy).map_err(|_| "rarVerify".to_string())?;
        let mut want: Vec<(&str, &[u8])> = files_of(&before)
            .into_iter()
            .filter(|(n, _)| !changes.iter().any(|(c, _)| c == n))
            .collect();
        want.extend(added.iter().copied());
        let mut have = files_of(&after);
        want.sort();
        have.sort();
        if want != have {
            return Err("rarVerify".into());
        }
        if let Ok(m) = std::fs::metadata(path) {
            let _ = std::fs::set_permissions(&copy, m.permissions());
        }
        take_place(&copy, path)
    })();
    let _ = std::fs::remove_dir_all(&work);
    if done.is_err() {
        let _ = std::fs::remove_file(&copy);
    }
    done
}

/// A name inside the archive as the program finds it in a list: on
/// Windows, `Rar.exe` takes only a backslash between folders there (a name with
/// `/` matches no file).
fn list_name(name: &str) -> String {
    if cfg!(windows) {
        name.replace('/', "\\")
    } else {
        name.to_string()
    }
}

/// Runs the program on `archive` with command `cmd` (`a`, `d`) and the
/// entries named (from `dir`), the names given in a UTF-8 list.
fn run(
    exe: &Path,
    dir: Option<&Path>,
    cmd: &str,
    archive: &Path,
    names: &[&str],
) -> Result<(), String> {
    let archive = std::path::absolute(archive).map_err(|e| e.to_string())?;
    let mut list = archive.as_os_str().to_owned();
    list.push(".list");
    let list = PathBuf::from(list);
    let text: String = names.iter().map(|n| list_name(n) + "\n").collect();
    std::fs::write(&list, text).map_err(|e| e.to_string())?;
    let mut c = command(exe);
    if let Some(d) = dir {
        c.current_dir(d);
    }
    // No messages, yes to all, names as given (no wildcards), the list in
    // UTF-8; a new archive (when there was none) as RAR 5 at the best level.
    let out = c
        .args([cmd, "-idq", "-y", "-scfl", "-m5"])
        .arg("--")
        .arg(&archive)
        .arg(format!("@{}", list.display()))
        .output();
    let _ = std::fs::remove_file(&list);
    let out = out.map_err(|e| format!("rarFailed: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "rarFailed: {} {}",
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

// ------------------------------------------------- the archive as it was

/// A block of a RAR archive: where its header is, and its data area
/// (offset, length) after it.
#[derive(Debug, Clone, PartialEq)]
struct Block {
    head: std::ops::Range<u64>,
    data: std::ops::Range<u64>,
}

/// A data area this long or less is kept whole in the recipe; a longer one
/// is found again by its length and hash.
const INLINE: u64 = 64 << 10;
const RECIPE: &[u8] = b"RNRAR1\n";

/// A RAR 5 variable-length number at `at` in `b`: value and bytes used.
fn vint(b: &[u8], at: usize) -> Option<(u64, usize)> {
    let mut v = 0u64;
    for i in 0..10 {
        let c = *b.get(at + i)?;
        v |= u64::from(c & 0x7f) << (7 * i);
        if c & 0x80 == 0 {
            return Some((v, i + 1));
        }
    }
    None
}

/// The blocks of a RAR 4 or RAR 5 archive, from its signature (at the
/// start) to the end of the file; `None` when it cannot be cut into
/// blocks that cover it all (bytes after the end block are one more
/// block with no header).
fn blocks(f: &mut std::fs::File) -> Option<Vec<Block>> {
    use std::io::{Read, Seek, SeekFrom};
    let len = f.metadata().ok()?.len();
    let mut sig = [0u8; 8];
    f.seek(SeekFrom::Start(0)).ok()?;
    f.read_exact(&mut sig).ok()?;
    let v5 = sig == *b"Rar!\x1a\x07\x01\x00";
    if !v5 && sig[..7] != *b"Rar!\x1a\x07\x00" {
        return None;
    }
    let start = if v5 { 8 } else { 7 };
    let mut out = vec![Block {
        head: 0..start,
        data: start..start,
    }];
    let mut at = start;
    let mut ended = false;
    while at < len && !ended {
        let mut h = vec![0u8; 64];
        f.seek(SeekFrom::Start(at)).ok()?;
        let n = f.read(&mut h).ok()?;
        h.truncate(n);
        let (head, data) = if v5 {
            let (size, used) = vint(&h, 4)?;
            let head = 4 + used as u64 + size;
            let body = 4 + used;
            let (kind, k) = vint(&h, body)?;
            let (flags, l) = vint(&h, body + k)?;
            let mut p = body + k + l;
            if flags & 1 != 0 {
                p += vint(&h, p)?.1;
            }
            let data = if flags & 2 != 0 { vint(&h, p)?.0 } else { 0 };
            ended = kind == 5;
            (head, data)
        } else {
            if h.len() < 7 {
                return None;
            }
            let kind = h[2];
            let flags = u16::from_le_bytes([h[3], h[4]]);
            let head = u64::from(u16::from_le_bytes([h[5], h[6]]));
            let mut data = 0u64;
            if flags & 0x8000 != 0 || kind == 0x74 || kind == 0x7a {
                data = u64::from(u32::from_le_bytes(h.get(7..11)?.try_into().ok()?));
                if (kind == 0x74 || kind == 0x7a) && flags & 0x100 != 0 {
                    let high = u32::from_le_bytes(h.get(32..36)?.try_into().ok()?);
                    data |= u64::from(high) << 32;
                }
            }
            ended = kind == 0x7b;
            (head, data)
        };
        if head < 7 {
            return None;
        }
        let end = at.checked_add(head)?.checked_add(data)?;
        if end > len {
            return None;
        }
        out.push(Block {
            head: at..at + head,
            data: at + head..end,
        });
        at = end;
    }
    if at < len {
        out.push(Block {
            head: at..at,
            data: at..len,
        });
    }
    Some(out)
}

fn read_at(f: &mut std::fs::File, r: &std::ops::Range<u64>) -> Option<Vec<u8>> {
    use std::io::{Read, Seek, SeekFrom};
    let mut b = vec![0u8; usize::try_from(r.end - r.start).ok()?];
    f.seek(SeekFrom::Start(r.start)).ok()?;
    f.read_exact(&mut b).ok()?;
    Some(b)
}

fn hash_at(f: &mut std::fs::File, r: &std::ops::Range<u64>) -> Option<u64> {
    use std::io::{Read, Seek, SeekFrom};
    f.seek(SeekFrom::Start(r.start)).ok()?;
    let mut h = xxhash_rust::xxh3::Xxh3::new();
    let mut left = r.end - r.start;
    let mut buf = vec![0u8; 1 << 16];
    while left > 0 {
        let k = (buf.len() as u64).min(left) as usize;
        f.read_exact(&mut buf[..k]).ok()?;
        h.update(&buf[..k]);
        left -= k as u64;
    }
    Some(h.digest())
}

fn put_u64(out: &mut Vec<u8>, v: u64) {
    out.extend_from_slice(&v.to_le_bytes());
}

/// How to make the archive at `path` again, byte for byte, from what an
/// edit by the program leaves of it: every block's header, the small
/// data areas whole, the large ones by length and hash (the program does
/// not compress them again), and the whole file's length and hash. A few
/// kilobytes for a comic of hundreds of pages; `None` when the archive
/// cannot be cut into blocks.
pub fn recipe(path: &Path) -> Option<Vec<u8>> {
    let mut f = std::fs::File::open(path).ok()?;
    let all = blocks(&mut f)?;
    let len = f.metadata().ok()?.len();
    let whole = hash_at(&mut f, &(0..len))?;
    let mut out = RECIPE.to_vec();
    put_u64(&mut out, len);
    put_u64(&mut out, whole);
    put_u64(&mut out, all.len() as u64);
    for b in &all {
        let head = read_at(&mut f, &b.head)?;
        put_u64(&mut out, head.len() as u64);
        out.extend_from_slice(&head);
        let n = b.data.end - b.data.start;
        if n <= INLINE {
            out.push(0);
            put_u64(&mut out, n);
            out.extend_from_slice(&read_at(&mut f, &b.data)?);
        } else {
            out.push(1);
            put_u64(&mut out, n);
            put_u64(&mut out, hash_at(&mut f, &b.data)?);
        }
    }
    Some(out)
}

/// A part of a recipe: bytes kept, or a data area to find.
enum Part {
    Bytes(std::ops::Range<usize>),
    Find(u64, u64),
}

fn parse_recipe(r: &[u8]) -> Option<(u64, u64, Vec<Part>)> {
    if !r.starts_with(RECIPE) {
        return None;
    }
    let mut at = RECIPE.len();
    let u64_at = |at: &mut usize| -> Option<u64> {
        let v = u64::from_le_bytes(r.get(*at..*at + 8)?.try_into().ok()?);
        *at += 8;
        Some(v)
    };
    let len = u64_at(&mut at)?;
    let whole = u64_at(&mut at)?;
    let count = u64_at(&mut at)?;
    let mut parts = Vec::new();
    for _ in 0..count {
        let h = usize::try_from(u64_at(&mut at)?).ok()?;
        parts.push(Part::Bytes(
            at..at.checked_add(h).filter(|e| *e <= r.len())?,
        ));
        at += h;
        let kind = *r.get(at)?;
        at += 1;
        let n = u64_at(&mut at)?;
        if kind == 0 {
            let n = usize::try_from(n).ok()?;
            parts.push(Part::Bytes(
                at..at.checked_add(n).filter(|e| *e <= r.len())?,
            ));
            at += n;
        } else {
            parts.push(Part::Find(n, u64_at(&mut at)?));
        }
    }
    (at == r.len()).then_some((len, whole, parts))
}

/// Makes the RAR archive at `path` again as it was when `recipe` was
/// taken, from its blocks now. Fails (the file left as it is) when a data
/// area is not there any more (the program compressed it again: a solid
/// archive) or the result is not the old file byte for byte.
pub fn rebuild(path: &Path, recipe: &[u8]) -> Result<(), String> {
    use std::collections::HashMap;
    use std::io::{Read, Seek, SeekFrom, Write};
    let (len, whole, parts) = parse_recipe(recipe).ok_or("rarRecipe")?;
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let now = blocks(&mut f).ok_or("rarRecipe")?;
    // The data areas there now, by length (hashed only when asked for).
    let mut by_len: HashMap<u64, Vec<std::ops::Range<u64>>> = HashMap::new();
    for b in now {
        let n = b.data.end - b.data.start;
        if n > INLINE {
            by_len.entry(n).or_default().push(b.data);
        }
    }
    let mut hashed: HashMap<(u64, u64), Vec<std::ops::Range<u64>>> = HashMap::new();
    let tmp = path.with_file_name(format!(
        ".{}.renome-undo",
        path.file_name().unwrap_or_default().to_string_lossy()
    ));
    let made = (|| -> Result<(), String> {
        let out = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
        let mut w = std::io::BufWriter::new(out);
        let mut h = xxhash_rust::xxh3::Xxh3::new();
        let mut total = 0u64;
        for p in &parts {
            match p {
                Part::Bytes(r) => {
                    let b = &recipe[r.clone()];
                    w.write_all(b).map_err(|e| e.to_string())?;
                    h.update(b);
                    total += b.len() as u64;
                }
                Part::Find(n, want) => {
                    if let Some(list) = by_len.remove(n) {
                        for r in list {
                            let k = hash_at(&mut f, &r).ok_or("rarRecipe")?;
                            hashed.entry((*n, k)).or_default().push(r);
                        }
                    }
                    let r = hashed
                        .get_mut(&(*n, *want))
                        .and_then(|l| (!l.is_empty()).then(|| l.remove(0)))
                        .ok_or("rarRecipe")?;
                    f.seek(SeekFrom::Start(r.start))
                        .map_err(|e| e.to_string())?;
                    let mut left = *n;
                    let mut buf = vec![0u8; 1 << 16];
                    while left > 0 {
                        let k = (buf.len() as u64).min(left) as usize;
                        f.read_exact(&mut buf[..k]).map_err(|e| e.to_string())?;
                        w.write_all(&buf[..k]).map_err(|e| e.to_string())?;
                        h.update(&buf[..k]);
                        left -= k as u64;
                    }
                    total += n;
                }
            }
        }
        if total != len || h.digest() != whole {
            return Err("rarRecipe".into());
        }
        let out = w.into_inner().map_err(|e| e.error().to_string())?;
        if let Ok(m) = std::fs::metadata(path) {
            let _ = out.set_permissions(m.permissions());
        }
        out.sync_all().map_err(|e| e.to_string())?;
        drop(out);
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    })();
    if made.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_option_points_to_the_program_its_folder_or_winrar_beside_it() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(
            candidates(d.path().to_str().unwrap()),
            vec![d.path().join(EXE)]
        );
        let w = d.path().join("WinRAR.exe");
        assert_eq!(candidates(w.to_str().unwrap()), vec![d.path().join(EXE)]);
        let r = d.path().join("myrar");
        assert_eq!(candidates(r.to_str().unwrap()), vec![r.clone()]);
        // A file that does not answer as RAR is not one.
        std::fs::write(&r, b"not a program").unwrap();
        assert!(find(r.to_str().unwrap()).is_none());
        // Only a file named as the program is run at all.
        assert!(named_rar(Path::new("/usr/bin/rar")));
        assert!(named_rar(Path::new("C:/Program Files/WinRAR/Rar.exe")));
        assert!(named_rar(Path::new("RAR.EXE")));
        assert!(!named_rar(Path::new("C:/Windows/notepad.exe")));
        assert!(!named_rar(Path::new("/usr/bin/unrar")));
        // Downloaded (Safari, curl): not allowed; allowed by the user: 0x40.
        assert!(!quarantine_approved(b"0083;6b14fb2f;Safari;"));
        assert!(!quarantine_approved(b"0081;6b14fb2f;curl;"));
        assert!(quarantine_approved(b"00c3;6b14fb2f;Safari;"));
        assert!(!quarantine_approved(b""));
        if let Some((exe, _)) = find("") {
            // The real one, copied under another name, is not run.
            let other = d.path().join(if cfg!(windows) { "x.exe" } else { "x" });
            std::fs::copy(&exe, &other).unwrap();
            assert!(version(&other).is_none());
            assert!(version(&exe).is_some());
        }
        assert!(!candidates("").is_empty());
    }

    #[test]
    fn one_entry_is_changed_added_or_taken_out_and_the_rest_kept() {
        let Some((exe, _)) = find("") else {
            return;
        };
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("c.cbr");
        // RAR 4 (made by an old program) stays RAR 4.
        std::fs::copy("../renome-archive/tests/data/rar4.rar", &a).unwrap();
        let head4 = std::fs::read(&a).unwrap()[..7].to_vec();
        let before = entries(&a).unwrap();
        put(&exe, &a, "ComicInfo.xml", Some(b"<ComicInfo/>")).unwrap();
        let after = entries(&a).unwrap();
        assert_eq!(after.len(), before.len() + 1);
        assert!(after.contains(&("ComicInfo.xml".into(), Some(b"<ComicInfo/>".to_vec()))));
        assert_eq!(std::fs::read(&a).unwrap()[..7], head4[..]);
        put(
            &exe,
            &a,
            "ComicInfo.xml",
            Some("<ComicInfo>é</ComicInfo>".as_bytes()),
        )
        .unwrap();
        assert!(entries(&a).unwrap().contains(&(
            "ComicInfo.xml".into(),
            Some("<ComicInfo>é</ComicInfo>".as_bytes().to_vec())
        )));
        put(&exe, &a, "ComicInfo.xml", None).unwrap();
        let mut back = entries(&a).unwrap();
        let mut was = before.clone();
        back.sort();
        was.sort();
        assert_eq!(files_of(&back), files_of(&was));
        // In a folder inside (on Windows the program wants a backslash).
        put(&exe, &a, "sub/ComicInfo.xml", Some(b"<ComicInfo/>")).unwrap();
        assert!(
            entries(&a)
                .unwrap()
                .contains(&("sub/ComicInfo.xml".into(), Some(b"<ComicInfo/>".to_vec())))
        );
        put(&exe, &a, "sub/ComicInfo.xml", None).unwrap();
        assert!(
            !entries(&a)
                .unwrap()
                .iter()
                .any(|(n, d)| n == "sub/ComicInfo.xml" && d.is_some())
        );
        let left: Vec<_> = std::fs::read_dir(d.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(left, vec!["c.cbr"]);
        // A damaged archive is told, and left as it was.
        let bad = d.path().join("bad.cbr");
        std::fs::write(&bad, b"Rar!\x1a\x07\x00junk").unwrap();
        assert!(put(&exe, &bad, "ComicInfo.xml", Some(b"x")).is_err());
        assert_eq!(std::fs::read(&bad).unwrap(), b"Rar!\x1a\x07\x00junk");
    }

    #[test]
    fn rar_archives_are_cut_into_blocks_that_cover_them() {
        for name in ["rar4.rar", "rar5.rar", "rar4-locked.rar"] {
            let p = format!("../renome-archive/tests/data/{name}");
            let mut f = std::fs::File::open(&p).unwrap();
            let all = blocks(&mut f).unwrap();
            let len = f.metadata().unwrap().len();
            let mut at = 0;
            for b in &all {
                assert_eq!(b.head.start, at, "{name}");
                assert_eq!(b.head.end, b.data.start, "{name}");
                at = b.data.end;
            }
            assert_eq!(at, len, "{name}");
            assert!(all.len() > 2, "{name}");
            // Made again from itself, it is the same.
            let r = recipe(Path::new(&p)).unwrap();
            let d = tempfile::tempdir().unwrap();
            let c = d.path().join("c.rar");
            std::fs::copy(&p, &c).unwrap();
            rebuild(&c, &r).unwrap();
            assert_eq!(std::fs::read(&c).unwrap(), std::fs::read(&p).unwrap());
        }
        // Not a RAR, or cut short: no blocks.
        let d = tempfile::tempdir().unwrap();
        let bad = d.path().join("bad.rar");
        let mut b = std::fs::read("../renome-archive/tests/data/rar5.rar").unwrap();
        b.truncate(b.len() - 40);
        std::fs::write(&bad, &b).unwrap();
        assert!(recipe(&bad).is_none(), "a block past the end");
        std::fs::write(&bad, b"PK\x03\x04").unwrap();
        assert!(recipe(&bad).is_none());
    }

    /// A RAR 5 archive written the way some programs do: each data size
    /// with one byte more than it needs (the program writes it shortest).
    fn padded(b: &[u8]) -> Vec<u8> {
        let mut out = b[..8].to_vec();
        let mut at = 8;
        while at < b.len() {
            let (size, used) = vint(b, at + 4).unwrap();
            let body = at + 4 + used;
            let head = &b[body..body + size as usize];
            let (_, k) = vint(head, 0).unwrap();
            let (flags, l) = vint(head, k).unwrap();
            let mut p = k + l;
            if flags & 1 != 0 {
                p += vint(head, p).unwrap().1;
            }
            let mut data = 0;
            let mut new = head.to_vec();
            if flags & 2 != 0 {
                let (n, m) = vint(head, p).unwrap();
                data = n as usize;
                let mut v = Vec::new();
                let mut x = n;
                loop {
                    v.push((x & 0x7f) as u8 | 0x80);
                    x >>= 7;
                    if x == 0 {
                        break;
                    }
                }
                v.push(0);
                new.splice(p..p + m, v);
            }
            let mut sz = Vec::new();
            let mut x = new.len() as u64;
            loop {
                let c = (x & 0x7f) as u8;
                x >>= 7;
                if x == 0 {
                    sz.push(c);
                    break;
                }
                sz.push(c | 0x80);
            }
            let mut h = crc32fast::Hasher::new();
            h.update(&sz);
            h.update(&new);
            out.extend_from_slice(&h.finalize().to_le_bytes());
            out.extend_from_slice(&sz);
            out.extend_from_slice(&new);
            let d = body + size as usize;
            out.extend_from_slice(&b[d..d + data]);
            at = d + data;
        }
        out
    }

    #[test]
    fn undo_gives_the_archive_back_byte_for_byte() {
        let Some((exe, _)) = find("") else {
            return;
        };
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("src");
        std::fs::create_dir(&src).unwrap();
        // Pages large enough to be found again by their hash.
        let mut seed = 7u32;
        let mut files = Vec::new();
        for i in 0..3 {
            let page: Vec<u8> = (0..200_000)
                .map(|_| {
                    seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
                    (seed >> 16) as u8
                })
                .collect();
            files.push((format!("p{i}.jpg"), page));
        }
        let refs: Vec<(&str, &[u8])> = files
            .iter()
            .map(|(n, b)| (n.as_str(), b.as_slice()))
            .collect();
        for (n, b) in &refs {
            std::fs::write(src.join(n), b).unwrap();
        }
        // No quick-open record: its offsets would be wrong once padded.
        let made = d.path().join("made.rar");
        let ok = command(&exe)
            .current_dir(&src)
            .args(["a", "-idq", "-m3", "-ma5", "-qo-", "--"])
            .arg(&made)
            .args(refs.iter().map(|(n, _)| n))
            .status()
            .unwrap();
        assert!(ok.success());
        let a = d.path().join("c.cbr");
        std::fs::write(&a, padded(&std::fs::read(&made).unwrap())).unwrap();
        let was = std::fs::read(&a).unwrap();
        assert_ne!(was, std::fs::read(&made).unwrap());
        assert_eq!(files_of(&entries(&a).unwrap()), refs);
        for old in [None, Some(&b"<ComicInfo>old</ComicInfo>"[..])] {
            let mut was = was.clone();
            if let Some(o) = old {
                put(&exe, &a, "ComicInfo.xml", Some(o)).unwrap();
                was = std::fs::read(&a).unwrap();
            }
            let r = recipe(&a).unwrap();
            assert!(r.len() < 4096, "only headers are kept: {}", r.len());
            put(
                &exe,
                &a,
                "ComicInfo.xml",
                Some(b"<ComicInfo>new</ComicInfo>"),
            )
            .unwrap();
            assert_ne!(std::fs::read(&a).unwrap(), was);
            rebuild(&a, &r).unwrap();
            assert_eq!(std::fs::read(&a).unwrap(), was);
        }
        // Taking the entry out with the program gives the same files, but
        // not the same bytes: why the recipe is kept.
        std::fs::write(&a, &was).unwrap();
        let r = recipe(&a).unwrap();
        put(&exe, &a, "ComicInfo.xml", Some(b"x")).unwrap();
        put(&exe, &a, "ComicInfo.xml", None).unwrap();
        // A page that is not the same any more: refused, nothing changed.
        let mut bad = std::fs::read(&a).unwrap();
        let mid = bad.len() / 2;
        bad[mid] ^= 1;
        let broken = d.path().join("broken.cbr");
        std::fs::write(&broken, &bad).unwrap();
        assert!(rebuild(&broken, &r).is_err());
        assert_eq!(std::fs::read(&broken).unwrap(), bad);
        std::fs::remove_file(&broken).unwrap();
        rebuild(&a, &r).unwrap();
        let left: Vec<_> = std::fs::read_dir(d.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with('.'))
            .collect();
        assert!(left.is_empty(), "{left:?}");
    }
}

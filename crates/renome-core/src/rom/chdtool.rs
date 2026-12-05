//! Making, checking, taking apart and recompressing CHD disk images with the
//! chdman the program carries (see [`crate::chdman`]).
//!
//! Every output is written beside its place under a temporary name, checked
//! (made images are read back whole by chdman's own `verify`) and only then
//! put in place; nothing that exists is overwritten. Errors are text keys
//! (`chdExists`, `chdVerify`, `chdStopped`, `chdStalled`, `chdUnknownKind`) or
//! `chdFailed: what chdman said`.

use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// What kind of disk a CHD holds (and so which chdman commands make it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    /// A CD (or GD-ROM): tracks described by a `.cue`, `.gdi`, `.toc` or an `.iso`.
    Cd,
    /// A hard disk image (or any raw image of sectors of 512 bytes).
    Hd,
    /// A DVD `.iso`.
    Dvd,
}

impl Kind {
    /// The kind a word names (`cd`, `hd`, `dvd`), as the window and the
    /// command line give it.
    pub fn from_name(name: &str) -> Option<Kind> {
        match name {
            "cd" => Some(Kind::Cd),
            "hd" => Some(Kind::Hd),
            "dvd" => Some(Kind::Dvd),
            _ => None,
        }
    }
}

/// The files a CHD is made from (the window's file picker offers these).
pub const INPUTS: [&str; 9] = [
    "cue", "gdi", "toc", "ccd", "iso", "img", "hdd", "raw", "vhd",
];

/// What the file name and size say an input is made into; `None` when
/// they do not say.
pub fn kind_of(input: &Path) -> Option<Kind> {
    let ext = input.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "cue" | "gdi" | "toc" | "ccd" => Some(Kind::Cd),
        "iso" => {
            // A CD holds up to about 900 MB.
            let big = std::fs::metadata(input).is_ok_and(|m| m.len() > 900 * 1024 * 1024);
            Some(if big { Kind::Dvd } else { Kind::Cd })
        }
        "img" | "hdd" | "raw" | "vhd" => Some(Kind::Hd),
        _ => None,
    }
}

/// What `chdman info` says of an image.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Info {
    pub version: u32,
    pub kind: Option<Kind>,
    /// "734,400 bytes" as chdman writes it.
    pub logical_size: String,
    pub compression: String,
    /// The hash the DATs list (data and metadata).
    pub sha1: String,
    /// The hash of the data alone.
    pub data_sha1: String,
}

/// How long chdman may say nothing before it is taken for stuck (it has
/// been seen to loop on a damaged image).
static STALL_SECS: AtomicU64 = AtomicU64::new(60);

/// Sets how many seconds of silence mean chdman is stuck (for tests).
pub fn set_stall_secs(s: u64) {
    STALL_SECS.store(s.max(1), Ordering::Relaxed);
}

/// Runs chdman with `args`, calling `progress` (0 to 100) as it reports;
/// the text it wrote when it ends. `cancelled` is looked at every tenth of
/// a second: when true, chdman is stopped (`chdStopped`).
fn run(
    exe: &Path,
    args: &[OsString],
    progress: &mut dyn FnMut(f32),
    cancelled: &dyn Fn() -> bool,
) -> Result<(bool, String), String> {
    let mut cmd = Command::new(exe);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // No console window flashing up.
        cmd.creation_flags(0x0800_0000);
    }
    let mut child = cmd.spawn().map_err(|e| format!("chdFailed: {e}"))?;
    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    let mut readers = Vec::new();
    for pipe in [
        child
            .stdout
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
        child
            .stderr
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    ]
    .into_iter()
    .flatten()
    {
        let tx = tx.clone();
        readers.push(std::thread::spawn(move || {
            let mut pipe = pipe;
            let mut buf = [0u8; 4096];
            while let Ok(n) = pipe.read(&mut buf) {
                if n == 0 || tx.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        }));
    }
    drop(tx);
    let mut text = String::new();
    let mut last = Instant::now();
    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(chunk) => {
                last = Instant::now();
                let s = String::from_utf8_lossy(&chunk);
                if let Some(p) = percent(&s) {
                    progress(p);
                }
                text.push_str(&s);
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
        if cancelled() {
            let _ = child.kill();
            let _ = child.wait();
            return Err("chdStopped".into());
        }
        if last.elapsed() > Duration::from_secs(STALL_SECS.load(Ordering::Relaxed)) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("chdStalled".into());
        }
    }
    for r in readers {
        let _ = r.join();
    }
    let ok = child.wait().is_ok_and(|s| s.success());
    Ok((ok, text))
}

/// The last "NN.N% complete" of what chdman wrote.
fn percent(s: &str) -> Option<f32> {
    let at = s.rfind("% complete")?;
    let head = &s[..at];
    let start = head
        .rfind(|c: char| !(c.is_ascii_digit() || c == '.'))
        .map_or(0, |i| i + 1);
    head[start..].parse().ok()
}

/// The last line chdman wrote that is not progress.
fn last_message(text: &str) -> String {
    text.split(['\n', '\r'])
        .map(str::trim)
        .rfind(|l| !l.is_empty() && !l.contains("% complete"))
        .unwrap_or("")
        .to_string()
}

fn failed(text: &str) -> String {
    format!("chdFailed: {}", last_message(text))
}

fn temp_of(out: &Path) -> PathBuf {
    let mut n = out.file_name().unwrap_or_default().to_os_string();
    n.push(".renome-new");
    out.with_file_name(n)
}

/// Reads an image whole with chdman's `verify`: `Ok(true)` when it is sound.
pub fn verify(
    exe: &Path,
    chd: &Path,
    progress: &mut dyn FnMut(f32),
    cancelled: &dyn Fn() -> bool,
) -> Result<bool, String> {
    let args = ["verify".into(), "-i".into(), chd.as_os_str().to_owned()];
    let (ok, text) = run(exe, &args, progress, cancelled)?;
    Ok(ok && text.contains("verification successful"))
}

/// What an image is.
pub fn info(exe: &Path, chd: &Path) -> Result<Info, String> {
    let args = ["info".into(), "-i".into(), chd.as_os_str().to_owned()];
    let (ok, text) = run(exe, &args, &mut |_| {}, &|| false)?;
    if !ok {
        return Err(failed(&text));
    }
    let mut i = Info::default();
    for line in text.lines() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let v = v.trim();
        match k.trim() {
            "File Version" => i.version = v.parse().unwrap_or(0),
            "Logical size" => i.logical_size = v.to_string(),
            "Compression" => i.compression = v.to_string(),
            "SHA1" => i.sha1 = v.to_string(),
            "Data SHA1" => i.data_sha1 = v.to_string(),
            "Metadata" if i.kind.is_none() => {
                i.kind = match v.split('\'').nth(1).unwrap_or("") {
                    "CHT2" | "CHTR" | "CHCD" | "CHGT" | "CHGD" => Some(Kind::Cd),
                    "GDDD" => Some(Kind::Hd),
                    t if t.starts_with("DVD") => Some(Kind::Dvd),
                    _ => None,
                };
            }
            _ => {}
        }
    }
    Ok(i)
}

/// Puts `temp` in place of `out` once checked (`check`: read it back whole).
fn finish(
    exe: &Path,
    temp: &Path,
    out: &Path,
    check: bool,
    progress: &mut dyn FnMut(f32),
    cancelled: &dyn Fn() -> bool,
) -> Result<(), String> {
    if check {
        match verify(exe, temp, progress, cancelled) {
            Ok(true) => {}
            Ok(false) => {
                let _ = std::fs::remove_file(temp);
                return Err("chdVerify".into());
            }
            Err(e) => {
                let _ = std::fs::remove_file(temp);
                return Err(e);
            }
        }
    }
    if out.exists() {
        let _ = std::fs::remove_file(temp);
        return Err("chdExists".into());
    }
    std::fs::rename(temp, out).map_err(|e| {
        let _ = std::fs::remove_file(temp);
        format!("chdFailed: {e}")
    })
}

/// Makes the image `out` of `input` (compression `codecs`, as chdman
/// writes them: `lzma,zlib,huff,flac`; empty: its own choice). Read back
/// whole before it is put in place.
pub fn create(
    exe: &Path,
    input: &Path,
    out: &Path,
    kind: Kind,
    codecs: Option<&str>,
    progress: &mut dyn FnMut(f32),
    cancelled: &dyn Fn() -> bool,
) -> Result<(), String> {
    if out.exists() {
        return Err("chdExists".into());
    }
    let temp = temp_of(out);
    let _ = std::fs::remove_file(&temp);
    let cmd = match kind {
        Kind::Cd => "createcd",
        Kind::Hd => "createhd",
        Kind::Dvd => "createdvd",
    };
    let mut args: Vec<OsString> = vec![
        cmd.into(),
        "-i".into(),
        input.as_os_str().to_owned(),
        "-o".into(),
        temp.as_os_str().to_owned(),
    ];
    if let Some(c) = codecs.filter(|c| !c.trim().is_empty()) {
        args.push("-c".into());
        args.push(c.trim().into());
    }
    let (ok, text) = match run(exe, &args, progress, cancelled) {
        Ok(r) => r,
        Err(e) => {
            let _ = std::fs::remove_file(&temp);
            return Err(e);
        }
    };
    if !ok {
        let _ = std::fs::remove_file(&temp);
        return Err(failed(&text));
    }
    finish(exe, &temp, out, true, progress, cancelled)
}

/// Writes the image again with other compression (or the current CHD
/// version), as `out`.
pub fn recompress(
    exe: &Path,
    chd: &Path,
    out: &Path,
    codecs: Option<&str>,
    progress: &mut dyn FnMut(f32),
    cancelled: &dyn Fn() -> bool,
) -> Result<(), String> {
    if out.exists() {
        return Err("chdExists".into());
    }
    let temp = temp_of(out);
    let _ = std::fs::remove_file(&temp);
    let mut args: Vec<OsString> = vec![
        "copy".into(),
        "-i".into(),
        chd.as_os_str().to_owned(),
        "-o".into(),
        temp.as_os_str().to_owned(),
    ];
    if let Some(c) = codecs.filter(|c| !c.trim().is_empty()) {
        args.push("-c".into());
        args.push(c.trim().into());
    }
    let (ok, text) = match run(exe, &args, progress, cancelled) {
        Ok(r) => r,
        Err(e) => {
            let _ = std::fs::remove_file(&temp);
            return Err(e);
        }
    };
    if !ok {
        let _ = std::fs::remove_file(&temp);
        return Err(failed(&text));
    }
    finish(exe, &temp, out, true, progress, cancelled)
}

/// Takes an image apart into `dir`: a `.cue` and `.bin` for a CD, an
/// `.img` for a hard disk, an `.iso` for a DVD. The files made.
pub fn extract(
    exe: &Path,
    chd: &Path,
    dir: &Path,
    progress: &mut dyn FnMut(f32),
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<PathBuf>, String> {
    let kind = info(exe, chd)?.kind.ok_or("chdUnknownKind")?;
    let stem = chd
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let names: Vec<(&str, String)> = match kind {
        Kind::Cd => vec![
            ("-o", format!("{stem}.cue")),
            ("-ob", format!("{stem}.bin")),
        ],
        Kind::Hd => vec![("-o", format!("{stem}.img"))],
        Kind::Dvd => vec![("-o", format!("{stem}.iso"))],
    };
    let outs: Vec<PathBuf> = names.iter().map(|(_, n)| dir.join(n)).collect();
    if outs.iter().any(|o| o.exists()) {
        return Err("chdExists".into());
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("chdFailed: {e}"))?;
    let cmd = match kind {
        Kind::Cd => "extractcd",
        Kind::Hd => "extracthd",
        Kind::Dvd => "extractdvd",
    };
    let mut args: Vec<OsString> = vec![cmd.into(), "-i".into(), chd.as_os_str().to_owned()];
    for ((flag, _), path) in names.iter().zip(&outs) {
        args.push((*flag).into());
        args.push(path.as_os_str().to_owned());
    }
    match run(exe, &args, progress, cancelled) {
        Ok((true, _)) => Ok(outs),
        Ok((false, text)) => {
            for o in &outs {
                let _ = std::fs::remove_file(o);
            }
            Err(failed(&text))
        }
        Err(e) => {
            for o in &outs {
                let _ = std::fs::remove_file(o);
            }
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_is_the_last_percent_chdman_wrote() {
        assert_eq!(
            percent("Compressing, 12.3% complete... (ratio=57.1%)"),
            Some(12.3)
        );
        assert_eq!(percent("x 1.0% complete\rx 45.5% complete"), Some(45.5));
        assert_eq!(percent("nothing"), None);
        assert_eq!(
            last_message("Compressing, 1.0% complete\rData size 3 is not divisible\nFatal error\n"),
            "Fatal error"
        );
    }

    #[test]
    fn what_a_name_says_an_input_is() {
        assert_eq!(kind_of(Path::new("a.cue")), Some(Kind::Cd));
        assert_eq!(kind_of(Path::new("a.GDI")), Some(Kind::Cd));
        assert_eq!(kind_of(Path::new("a.img")), Some(Kind::Hd));
        assert_eq!(kind_of(Path::new("a.bin")), None);
        // What the window offers to pick is what is known.
        for e in INPUTS {
            assert!(kind_of(Path::new(&format!("a.{e}"))).is_some(), "{e}");
        }
        assert_eq!(Kind::from_name("dvd"), Some(Kind::Dvd));
        assert_eq!(Kind::from_name("tape"), None);
    }
}

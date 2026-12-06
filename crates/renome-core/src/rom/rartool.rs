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
        return vec![if p.is_dir() {
            p.join(EXE)
        } else if is_window {
            p.with_file_name(EXE)
        } else {
            p
        }];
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
    }
    if let Some(path) = std::env::var_os("PATH") {
        v.extend(std::env::split_paths(&path).map(|d| d.join(EXE)));
    }
    v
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

/// The version the program says (`rar -iver`), when it is a RAR program.
pub fn version(exe: &Path) -> Option<String> {
    if !exe.is_file() {
        return None;
    }
    let out = command(exe).arg("-iver").output().ok()?;
    let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && v.chars().next().is_some_and(|c| c.is_ascii_digit())).then_some(v)
}

/// The RAR program to use and its version: the option's (empty: looked
/// for), or `None` when there is none that answers as one.
pub fn find(option: &str) -> Option<(PathBuf, String)> {
    candidates(option)
        .into_iter()
        .find_map(|p| version(&p).map(|v| (p, v)))
}

/// Writes `files` (name inside the archive, bytes) into a new RAR 5
/// archive at `path` with the program `exe`: they are put in a work folder
/// beside it first, taken away after. Errors: a name that is not a plain
/// relative path, the program's exit code and message.
pub fn write(exe: &Path, path: &Path, files: &[(&str, &[u8])]) -> Result<(), String> {
    let dir = path.parent().ok_or("no folder")?;
    let mut work = path.as_os_str().to_owned();
    work.push(".renome-rar");
    let work = PathBuf::from(work);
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
            list.push_str(name);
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
        assert!(!candidates("").is_empty());
    }
}

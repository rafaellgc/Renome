//! The copy of `chdman` (MAME's CHD tool) carried inside the program.
//!
//! It is a separate program, never linked: its bytes are part of the
//! executable, written to a folder of the program's cache the first time
//! they are needed (and again if what is there is not the same size), and
//! run from there. Licenses: `assets/chdman/THIRD-PARTY-NOTICES.md`.
//! Systems with no copy (see `build.rs`) get `None`.

use std::path::{Path, PathBuf};

mod blob {
    include!(concat!(env!("OUT_DIR"), "/chdman.rs"));
}

/// Whether this build carries chdman.
pub fn available() -> bool {
    blob::BLOB.is_some()
}

/// The path of chdman inside `dir`, written there when it is not already
/// (or is not what this build carries). Error keys: `chdUnavailable`,
/// `chdExtract`.
pub fn extract(dir: &Path) -> Result<PathBuf, String> {
    let bytes = blob::BLOB.ok_or("chdUnavailable")?;
    let file = dir.join(blob::NAME);
    let same = std::fs::metadata(&file).is_ok_and(|m| m.len() == bytes.len() as u64)
        && std::fs::read(&file).is_ok_and(|b| b == bytes);
    if !same {
        std::fs::create_dir_all(dir).map_err(|_| "chdExtract".to_string())?;
        // Written beside, then put in place: a program running it never
        // meets half of it.
        let part = dir.join(format!("{}.part-{}", blob::NAME, std::process::id()));
        std::fs::write(&part, bytes).map_err(|_| "chdExtract".to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&part, std::fs::Permissions::from_mode(0o755))
                .map_err(|_| "chdExtract".to_string())?;
        }
        std::fs::rename(&part, &file).map_err(|_| {
            let _ = std::fs::remove_file(&part);
            "chdExtract".to_string()
        })?;
    }
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copy_is_written_once_and_runs() {
        if !available() {
            return;
        }
        let d = tempfile::tempdir().unwrap();
        let exe = extract(d.path()).unwrap();
        assert!(exe.is_file());
        let again = extract(d.path()).unwrap();
        assert_eq!(exe, again);
        let out = std::process::Command::new(&exe).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains("CHD"), "{text}");
    }
}

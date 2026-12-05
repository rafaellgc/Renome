//! Emptying the quarantine folder a rebuild fills with the files it used.
//!
//! The files go to the system's Trash, not away for good, and only the
//! ones in the folder itself (what a rebuild put there is named
//! `00000-name`). Sending them away makes the undo of that rebuild unable
//! to put them back, so the entry's undo tells they are missing.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde::Serialize;

/// What emptying a quarantine did (or would do).
#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Cleaned {
    pub files: usize,
    pub bytes: u64,
    /// `bytes` as the window and the command line write a size
    /// ([`crate::text::size`]).
    pub size: String,
    /// Kept: younger than asked.
    pub kept: usize,
    /// (what, why).
    pub errors: Vec<(PathBuf, String)>,
}

fn size_of(p: &Path) -> u64 {
    walkdir::WalkDir::new(p)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}

/// Sends what is in `dir` (files and archives, one level) to the Trash;
/// only what is older than `older_than_days` when given. With `dry`
/// nothing is sent: the result tells what would be. Error key:
/// `romQuarantineNone` (not a folder).
pub fn clean(dir: &Path, older_than_days: Option<u64>, dry: bool) -> Result<Cleaned, String> {
    if !dir.is_dir() {
        return Err("romQuarantineNone".into());
    }
    let limit = older_than_days.map(|d| Duration::from_secs(d * 86_400));
    let now = SystemTime::now();
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    entries.sort();
    let mut out = Cleaned::default();
    for p in entries {
        if let Some(limit) = limit {
            let age = std::fs::metadata(&p)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| now.duration_since(t).ok());
            if age.is_none_or(|a| a < limit) {
                out.kept += 1;
                continue;
            }
        }
        let bytes = size_of(&p);
        if dry {
            out.files += 1;
            out.bytes += bytes;
            continue;
        }
        match crate::files::to_trash(&p) {
            Ok(()) => {
                out.files += 1;
                out.bytes += bytes;
            }
            Err(e) => out.errors.push((p, e)),
        }
    }
    out.size = crate::text::size(out.bytes);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dry_run_counts_and_touches_nothing_and_young_files_stay() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("00000-a.bin"), [0u8; 100]).unwrap();
        std::fs::write(d.path().join("00001-b.bin"), [0u8; 50]).unwrap();
        let r = clean(d.path(), None, true).unwrap();
        assert_eq!((r.files, r.bytes, r.kept), (2, 150, 0));
        assert!(d.path().join("00000-a.bin").exists());
        let r = clean(d.path(), Some(30), true).unwrap();
        assert_eq!((r.files, r.kept), (0, 2));
        assert_eq!(
            clean(&d.path().join("nope"), None, true),
            Err("romQuarantineNone".to_string())
        );
    }
}

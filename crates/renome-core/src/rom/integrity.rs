//! Checking a collection for silent damage: a file whose size and date
//! are as they were when its hashes were kept, but whose content now
//! hashes to something else, has been corrupted behind the file system's
//! back. The first run only records what is there (and fills in what an
//! earlier scan left unread); later runs compare.

use std::path::PathBuf;

use serde::Serialize;

use super::hash::{Container, HashStore, Hashes, examine, is_archive};
use super::scan::walk;

/// A file whose content changed with no change of size or date.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Changed {
    pub path: PathBuf,
    /// The file inside the archive, when it is one that changed.
    pub inner: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    /// Files compared with what was kept.
    pub compared: usize,
    /// Files recorded now: the first time, or what was never read.
    pub recorded: usize,
    pub bytes: u64,
    pub changed: Vec<Changed>,
    pub unreadable: Vec<PathBuf>,
}

fn differ(a: &Hashes, b: &Hashes) -> bool {
    a.size != b.size
        || a.crc32 != b.crc32
        || matches!((a.md5, b.md5), (Some(x), Some(y)) if x != y)
        || matches!((a.sha1, b.sha1), (Some(x), Some(y)) if x != y)
}

/// Reads every file under `roots` and compares it with what the store
/// kept; what has nothing kept is recorded. `None` when `cancelled` said
/// to stop (what was recorded stays recorded). The store is not saved.
pub fn verify(
    roots: &[PathBuf],
    store: &HashStore,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Option<Check> {
    let files: Vec<PathBuf> = walk(roots).into_iter().map(|(p, _)| p).collect();
    let total: u64 = files
        .iter()
        .filter_map(|p| std::fs::metadata(p).ok())
        .map(|m| m.len())
        .sum();
    let mut done = 0u64;
    let mut out = Check::default();
    for p in &files {
        if cancelled() {
            return None;
        }
        let before = done;
        let tick = |n: u64| {
            let _ = n;
            !cancelled()
        };
        let fresh = examine(p, &|_| true, true, &tick)?;
        done = before + fresh.size;
        out.bytes += fresh.size;
        progress(done, total);
        if fresh.broken || fresh.inners.iter().any(|i| i.unreadable) {
            out.unreadable.push(p.clone());
            continue;
        }
        let kept: Option<Container> = store.recorded(p);
        let mut changed = false;
        let mut complete = kept.is_some();
        if let Some(k) = &kept {
            for i in &fresh.inners {
                let old = k.inners.iter().find(|o| o.name == i.name);
                match (old.and_then(|o| o.hashes), i.hashes) {
                    (Some(a), Some(b)) if differ(&a, &b) => {
                        changed = true;
                        out.changed.push(Changed {
                            path: p.clone(),
                            inner: is_archive(p).then(|| i.name.clone()),
                        });
                    }
                    (Some(_), _) => {}
                    // Never read before: recorded now.
                    (None, _) => complete = false,
                }
            }
        }
        if changed {
            // Kept as it was: the next run says it again.
            continue;
        }
        if complete {
            out.compared += 1;
        } else {
            out.recorded += 1;
            store.put(&fresh);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_run_records_the_next_compares_and_rot_is_found() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("a.bin");
        std::fs::write(&f, vec![1u8; 4000]).unwrap();
        let store = HashStore::memory();
        let run = || verify(&[d.path().to_path_buf()], &store, &mut |_, _| {}, &|| false).unwrap();
        let first = run();
        assert_eq!((first.recorded, first.compared), (1, 0));
        assert_eq!(run().compared, 1);
        // The same size and date, other content: silent damage.
        let when = std::fs::metadata(&f).unwrap().modified().unwrap();
        let mut bytes = std::fs::read(&f).unwrap();
        bytes[100] ^= 0xff;
        std::fs::write(&f, &bytes).unwrap();
        std::fs::File::options()
            .write(true)
            .open(&f)
            .unwrap()
            .set_modified(when)
            .unwrap();
        let after = run();
        assert_eq!(after.changed.len(), 1, "{after:?}");
        assert_eq!(after.compared, 0);
        // Said again the next time, not forgotten.
        assert_eq!(run().changed.len(), 1);
    }
}

//! The person's DAT library and which of its DATs knows the files of a
//! list. A collection uses one DAT at a time; this says which ones could
//! be it: the files are read (the CRC-32 an archive keeps for each file,
//! the hashes of loose files, with the store as everywhere) and each DAT
//! counts the files it knows. The name of a folder or an extension never
//! decides.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::dat::{DatFile, Signatures, inspect, signatures};
use super::hash::{self, Container, HashStore, Reading};

/// A DAT that knows some of the files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hit {
    pub path: String,
    /// How many files of the list it knows.
    pub files: usize,
}

/// What the library makes of the files of a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    /// One DAT knows them (its path).
    One(String),
    /// Several DATs know the same files: the person picks one.
    Choose,
    /// The files are of different systems: no DAT knows most of them.
    Mixed,
    /// No DAT knows any.
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recognition {
    /// Files looked at (archives count as one).
    pub files: usize,
    /// Files some DAT of the library knows.
    pub known: usize,
    /// The DATs that know any, the one that knows most first.
    pub hits: Vec<Hit>,
    pub verdict: Verdict,
    /// The DATs worth choosing from (`Choose`), or the DAT of each system
    /// that knows most (`Mixed`), the best first.
    pub candidates: Vec<String>,
}

/// A DAT whose known files are at least this share of the best's is an
/// alternative to it (two DATs of one system).
const ALTERNATIVE: f64 = 0.5;
/// More than this share of the known files outside the best DAT: the list
/// mixes systems.
const OUTSIDE: f64 = 0.1;

/// The DAT files of the library's lines (files and folders), as the
/// library shows them.
pub fn index(lines: &[PathBuf]) -> Vec<DatFile> {
    inspect(lines)
}

/// The `(size, CRC-32)` and SHA-1 of what a container holds, as read.
fn sums_of(c: &Container) -> (Vec<(u64, u32)>, Vec<[u8; 20]>) {
    let mut sums = Vec::new();
    let mut sha1s = Vec::new();
    for i in &c.inners {
        for h in i
            .hashes
            .iter()
            .chain(i.headerless.iter().map(|(_, h)| h))
            .chain(i.swapped.iter().map(|(_, h)| h))
            .chain(i.padded.iter().map(|(_, h)| h))
        {
            sums.push((h.size, h.crc32));
            if let Some(s) = h.sha1 {
                sha1s.push(s);
            }
        }
    }
    (sums, sha1s)
}

/// Which DATs of `dats` know the `files` (files, or folders with files),
/// and what that says. `None` when `cancelled` said to stop.
pub fn recognize(
    dats: &[PathBuf],
    files: &[PathBuf],
    store: &HashStore,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Option<Recognition> {
    let signed: Vec<(PathBuf, Arc<Signatures>)> = index(dats)
        .into_iter()
        .filter(|d| d.error.is_none())
        .filter_map(|d| {
            let p = PathBuf::from(&d.path);
            signatures(&p).map(|s| (p, s))
        })
        .collect();
    let paths: Vec<PathBuf> = super::scan::walk(files)
        .into_iter()
        .map(|(p, _)| p)
        .collect();
    let wanted = |size: u64| signed.iter().any(|(_, s)| s.has_size(size));
    let how = Reading {
        wanted: &wanted,
        strong: false,
        threads: std::thread::available_parallelism()
            .map_or(2, |n| n.get())
            .min(4),
        fresh: false,
        gentle: false,
        changed: None,
    };
    let containers = hash::examine_all(&paths, &how, store, progress, cancelled)?;
    let mut counts = vec![0usize; signed.len()];
    // For each file, the DATs that know it.
    let mut knowers: Vec<Vec<usize>> = Vec::new();
    for c in &containers {
        let (sums, sha1s) = sums_of(c);
        let who: Vec<usize> = signed
            .iter()
            .enumerate()
            .filter(|(_, (_, s))| {
                sums.iter().any(|(size, crc)| s.has(*size, *crc))
                    || sha1s.iter().any(|h| s.has_sha1(h))
            })
            .map(|(i, _)| i)
            .collect();
        for &i in &who {
            counts[i] += 1;
        }
        if !who.is_empty() {
            knowers.push(who);
        }
    }
    let mut order: Vec<usize> = (0..signed.len()).filter(|&i| counts[i] > 0).collect();
    order.sort_by(|&a, &b| {
        counts[b]
            .cmp(&counts[a])
            .then_with(|| signed[a].0.cmp(&signed[b].0))
    });
    let hits: Vec<Hit> = order
        .iter()
        .map(|&i| Hit {
            path: signed[i].0.to_string_lossy().into_owned(),
            files: counts[i],
        })
        .collect();
    let (verdict, candidates) = decide(&order, &counts, &knowers, &signed);
    Some(Recognition {
        files: containers.len(),
        known: knowers.len(),
        hits,
        verdict,
        candidates,
    })
}

/// The verdict from the counts: the best DAT, the DATs that know about as
/// much as it (alternatives) and the files it does not know.
fn decide(
    order: &[usize],
    counts: &[usize],
    knowers: &[Vec<usize>],
    signed: &[(PathBuf, Arc<Signatures>)],
) -> (Verdict, Vec<String>) {
    let path = |i: usize| signed[i].0.to_string_lossy().into_owned();
    let Some(&best) = order.first() else {
        return (Verdict::None, Vec::new());
    };
    let outside = knowers.iter().filter(|w| !w.contains(&best)).count();
    #[allow(clippy::cast_precision_loss)]
    if outside as f64 > OUTSIDE * knowers.len() as f64 {
        // One DAT per system: each time, the DAT that knows most of the
        // files not yet taken.
        let mut left: Vec<&Vec<usize>> = knowers.iter().collect();
        let mut picked = Vec::new();
        while !left.is_empty() {
            let mut tally = vec![0usize; signed.len()];
            for w in &left {
                for &i in *w {
                    tally[i] += 1;
                }
            }
            let Some(top) = (0..signed.len())
                .filter(|&i| tally[i] > 0)
                .max_by(|&a, &b| {
                    tally[a]
                        .cmp(&tally[b])
                        .then_with(|| signed[b].0.cmp(&signed[a].0))
                })
            else {
                break;
            };
            picked.push(path(top));
            left.retain(|w| !w.contains(&top));
        }
        return (Verdict::Mixed, picked);
    }
    #[allow(clippy::cast_precision_loss)]
    let alternatives: Vec<String> = order
        .iter()
        .filter(|&&i| counts[i] as f64 >= ALTERNATIVE * counts[best] as f64)
        .map(|&i| path(i))
        .collect();
    if alternatives.len() > 1 {
        (Verdict::Choose, alternatives)
    } else {
        (Verdict::One(path(best)), vec![path(best)])
    }
}

/// What a DAT offers to choose one game per family by: its regions and
/// language codes, sorted, and whether it has families at all.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Choices {
    pub families: bool,
    pub regions: Vec<String>,
    pub languages: Vec<String>,
    /// How many games of the DAT show each region in their names.
    #[serde(default)]
    pub region_counts: std::collections::HashMap<String, usize>,
    /// The kinds of version the DAT's names have: each with what is done
    /// with it by default, how many games are of it and the first one's
    /// name (kinds no game is of are left out).
    pub kinds: Vec<(String, String, usize, String)>,
    /// The criteria in their default order.
    pub criteria: Vec<String>,
}

/// The [`Choices`] of a DAT file (errors are text keys).
pub fn choices(dat: &Path) -> Result<Choices, String> {
    let d = super::dat::read(dat)?;
    Ok(Choices {
        families: d.entries.iter().any(|e| e.parent.is_some()),
        regions: super::select::regions_in(&d),
        languages: super::select::languages_in(&d),
        region_counts: super::select::region_counts(&d),
        kinds: super::select::kinds_in(&d)
            .into_iter()
            .filter(|(_, n, _)| *n > 0)
            .map(|(s, n, example)| {
                let a = match s.default_accept() {
                    super::select::Accept::Yes => "yes",
                    super::select::Accept::Never => "never",
                };
                (s.word().to_string(), a.to_string(), n, example)
            })
            .collect(),
        criteria: super::select::Criterion::DEFAULT
            .iter()
            .map(|c| c.word().to_string())
            .collect(),
    })
}

/// Whether a DAT file is in the library's lines (named, or in a folder
/// named).
pub fn contains(lines: &[PathBuf], dat: &Path) -> bool {
    let set: HashSet<String> = index(lines).into_iter().map(|d| d.path).collect();
    set.contains(&*dat.to_string_lossy())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rom::dat::system_of;

    fn crc(b: &[u8]) -> String {
        format!("{:08x}", crc32fast::hash(b))
    }

    fn rom(name: &str, b: &[u8]) -> String {
        format!(
            r#"<rom name="{name}" size="{}" crc="{}"/>"#,
            b.len(),
            crc(b)
        )
    }

    /// A DAT file with games of one file each.
    fn dat(dir: &Path, file: &str, name: &str, games: &[(&str, &[u8])]) -> PathBuf {
        let body: String = games
            .iter()
            .map(|(g, b)| format!(r#"<game name="{g}">{}</game>"#, rom(&format!("{g}.bin"), b)))
            .collect();
        let p = dir.join(file);
        std::fs::write(
            &p,
            format!(r#"<?xml version="1.0"?><datafile><header><name>{name}</name></header>{body}</datafile>"#),
        )
        .unwrap();
        p
    }

    fn files(dir: &Path, list: &[(&str, &[u8])]) -> PathBuf {
        let d = dir.join("files");
        std::fs::create_dir_all(&d).unwrap();
        for (n, b) in list {
            std::fs::write(d.join(n), b).unwrap();
        }
        d
    }

    fn run(dats: &[PathBuf], root: &Path) -> Recognition {
        recognize(
            dats,
            &[root.to_path_buf()],
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
    }

    const A: &[u8] = b"alpha alpha alpha";
    const B: &[u8] = b"bravo bravo bravo bravo";
    const C: &[u8] = b"charlie charlie";
    const D: &[u8] = b"delta delta delta delta delta";

    #[test]
    fn one_dat_that_knows_the_files_is_the_one() {
        let t = tempfile::tempdir().unwrap();
        let one = dat(
            t.path(),
            "one.dat",
            "Sys One",
            &[("Alpha", A), ("Bravo", B)],
        );
        let other = dat(t.path(), "other.dat", "Sys Two", &[("Delta", D)]);
        let r = run(
            &[one.clone(), other],
            &files(
                t.path(),
                &[("a.bin", A), ("b.bin", B), ("x.txt", b"nothing")],
            ),
        );
        assert_eq!(r.files, 3);
        assert_eq!(r.known, 2);
        assert_eq!(r.verdict, Verdict::One(one.to_string_lossy().into_owned()));
    }

    #[test]
    fn two_dats_of_one_system_ask_for_a_choice() {
        let t = tempfile::tempdir().unwrap();
        let pc = dat(
            t.path(),
            "pc.dat",
            "Sys One (Parent-Clone)",
            &[("Alpha", A), ("Bravo", B)],
        );
        let plain = dat(
            t.path(),
            "plain.dat",
            "Sys One",
            &[("Alpha", A), ("Bravo", B)],
        );
        let r = run(
            &[pc, plain],
            &files(t.path(), &[("a.bin", A), ("b.bin", B)]),
        );
        assert_eq!(r.verdict, Verdict::Choose);
        assert_eq!(r.candidates.len(), 2);
    }

    #[test]
    fn files_of_several_systems_are_mixed() {
        let t = tempfile::tempdir().unwrap();
        let one = dat(
            t.path(),
            "one.dat",
            "Sys One",
            &[("Alpha", A), ("Bravo", B)],
        );
        let two = dat(
            t.path(),
            "two.dat",
            "Sys Two",
            &[("Charlie", C), ("Delta", D)],
        );
        let r = run(
            &[one.clone(), two.clone()],
            &files(t.path(), &[("a", A), ("b", B), ("c", C), ("d", D)]),
        );
        assert_eq!(r.verdict, Verdict::Mixed);
        assert_eq!(r.candidates.len(), 2);
    }

    #[test]
    fn nothing_known_says_none() {
        let t = tempfile::tempdir().unwrap();
        let one = dat(t.path(), "one.dat", "Sys One", &[("Alpha", A)]);
        let r = run(&[one], &files(t.path(), &[("z", D)]));
        assert_eq!(r.verdict, Verdict::None);
        assert!(r.hits.is_empty());
    }

    #[test]
    fn a_system_is_told_without_the_projects_suffixes() {
        assert_eq!(system_of("Sys One (Parent-Clone)"), "Sys One");
        assert_eq!(
            system_of("Sys One (Parent-Clone) (20261129-212532)"),
            "Sys One"
        );
        assert_eq!(
            system_of("Sys Two - Datfile (2457) (2026-06-14 12-36-08)"),
            "Sys Two"
        );
        assert_eq!(
            system_of("Sys Three - Demos (TOSEC-v2024-07-03)"),
            "Sys Three - Demos"
        );
        assert_eq!(
            system_of("Sys Four (Tapes) (Parent-Clone)"),
            "Sys Four (Tapes)"
        );
    }

    #[test]
    fn sharing_is_told_from_the_dat() {
        let t = tempfile::tempdir().unwrap();
        let console = dat(t.path(), "c.dat", "Console", &[("Alpha", A), ("Bravo", B)]);
        let p = t.path().join("arcade.dat");
        std::fs::write(
            &p,
            format!(
                r#"<?xml version="1.0"?><datafile><header><name>Arcade</name></header><machine name="pa">{}{}</machine><machine name="cl" cloneof="pa">{}{}</machine></datafile>"#,
                rom("a", A),
                rom("b", B),
                rom("a", A),
                rom("c", C)
            ),
        )
        .unwrap();
        // A console's clone with the very file of its parent: two copies,
        // not sets that share.
        let q = t.path().join("pc.dat");
        std::fs::write(
            &q,
            format!(
                r#"<?xml version="1.0"?><datafile><header><name>Console PC</name></header><game name="Alpha (USA)">{}</game><game name="Alpha (Europe)" cloneof="Alpha (USA)">{}</game></datafile>"#,
                rom("a", A),
                rom("a", A)
            ),
        )
        .unwrap();
        let info = index(&[console, p, q]);
        assert!(!info[0].sharing && !info[0].parent_clone && !info[0].multi);
        assert!(info[1].sharing && info[1].parent_clone && info[1].multi);
        assert!(!info[2].sharing && info[2].parent_clone && !info[2].multi);
    }
}

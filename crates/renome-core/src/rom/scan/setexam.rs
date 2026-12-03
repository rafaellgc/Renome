//! The exam by set: for a DAT whose games share files, a game's set (the
//! archive or the folder named for it) must hold exactly what the
//! arrangement asks for. The sets come from the same code the rebuild uses
//! ([`super::super::rebuild::sets`]), so the exam and the rebuild agree on
//! what each set is.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::super::dat::Item;
use super::super::rebuild::{Mode, sets};
use super::{Found, Index, Report, Totals, base};

/// What is wrong with a set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SetState {
    /// Some file the arrangement asks for is not in it.
    Incomplete,
    /// It has all it asks for, and files it does not (the DAT does not know
    /// them, or they are of another game).
    Surplus,
    /// It is the game's set again: a second archive or folder of the same
    /// name.
    Repeated,
    /// In this arrangement the game has no set of its own (a clone, when
    /// the parent holds its files).
    Unneeded,
}

/// A set that is not as the arrangement asks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetIssue {
    pub dat: String,
    pub game: String,
    /// The archive, or the folder.
    pub path: PathBuf,
    pub state: SetState,
    /// Files the arrangement asks for and the set does not have.
    pub missing: Vec<String>,
    /// Files that are another game's (the parent's, a BIOS's, a clone's):
    /// out of their place for this arrangement.
    pub misplaced: Vec<String>,
    /// Files no game of the DAT has.
    pub surplus: Vec<String>,
}

fn same_content(a: &Item, b: &Item) -> bool {
    a.size == b.size && a.crc32 == b.crc32 && a.md5 == b.md5 && a.sha1 == b.sha1
}

/// The container a file is in, by the name a game can have: an archive's
/// name without its extension, or the name of its folder.
fn container(f: &Found) -> (PathBuf, String) {
    if f.place.inner.is_some() {
        let stem = f
            .place
            .path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        (f.place.path.clone(), stem)
    } else {
        let dir = f
            .place
            .path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let name = dir
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        (dir, name)
    }
}

/// The name of a file as the set sees it: inside an archive, its path
/// there; loose, its file name.
fn name_in_set(f: &Found) -> String {
    match &f.place.inner {
        Some(i) => i.clone(),
        None => f
            .place
            .path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
    }
}

/// Examines the sets of every DAT a file was found for, in `mode`; what is
/// not as it should be goes to `report.sets`, and the counts to `t`.
pub(super) fn examine(
    index: &Index,
    found: &[Found],
    mode: Mode,
    report: &mut Report,
    t: &mut Totals,
) {
    // Where the files are, by container.
    let mut by_container: BTreeMap<PathBuf, (String, Vec<&Found>)> = BTreeMap::new();
    for f in found {
        let (path, name) = container(f);
        by_container
            .entry(path)
            .or_insert_with(|| (name, Vec::new()))
            .1
            .push(f);
    }
    for (d, dat) in index.dats.iter().enumerate() {
        let d = d as u32;
        let mut conflicts = Vec::new();
        let defs = sets(dat, mode, &mut conflicts);
        let have_set: HashMap<String, usize> = defs
            .iter()
            .enumerate()
            .map(|(n, s)| (s.entry.name.to_lowercase(), n))
            .collect();
        let no_set: HashSet<String> = dat
            .entries
            .iter()
            .map(|e| e.name.to_lowercase())
            .filter(|n| !have_set.contains_key(n))
            .collect();
        let mut seen: HashSet<usize> = HashSet::new();
        for (path, (name, members)) in &by_container {
            // Only the containers with a file this DAT knows.
            if !members.iter().any(|f| f.refs.iter().any(|r| r.dat == d)) {
                continue;
            }
            let key = name.to_lowercase();
            if no_set.contains(&key) {
                report.sets.push(SetIssue {
                    dat: dat.name.clone(),
                    game: name.clone(),
                    path: path.clone(),
                    state: SetState::Unneeded,
                    missing: Vec::new(),
                    misplaced: Vec::new(),
                    surplus: Vec::new(),
                });
                t.sets_bad += 1;
                continue;
            }
            let Some(&n) = have_set.get(&key) else {
                continue;
            };
            let def = &defs[n];
            let game = def.entry.name.clone();
            if !seen.insert(n) {
                report.sets.push(SetIssue {
                    dat: dat.name.clone(),
                    game,
                    path: path.clone(),
                    state: SetState::Repeated,
                    missing: Vec::new(),
                    misplaced: Vec::new(),
                    surplus: Vec::new(),
                });
                t.sets_bad += 1;
                continue;
            }
            // What the set has, against what it asks for.
            let mut used = vec![false; members.len()];
            let mut missing = Vec::new();
            for want in def.items.iter().filter(|s| s.item.has_hash()) {
                let at = members.iter().enumerate().position(|(i, f)| {
                    !used[i]
                        && f.refs
                            .iter()
                            .any(|r| r.dat == d && same_content(index.item(*r), want.item))
                });
                match at {
                    Some(i) => used[i] = true,
                    None => missing.push(base(&want.name).to_string()),
                }
            }
            let mut misplaced = Vec::new();
            let mut surplus = Vec::new();
            for (_, f) in members.iter().enumerate().filter(|(i, _)| !used[*i]) {
                if f.refs.iter().any(|r| r.dat == d) {
                    misplaced.push(base(&name_in_set(f)).to_string());
                } else {
                    surplus.push(base(&name_in_set(f)).to_string());
                }
            }
            let state = if !missing.is_empty() {
                SetState::Incomplete
            } else if !misplaced.is_empty() || !surplus.is_empty() {
                SetState::Surplus
            } else {
                t.sets_ok += 1;
                continue;
            };
            missing.sort();
            misplaced.sort();
            surplus.sort();
            report.sets.push(SetIssue {
                dat: dat.name.clone(),
                game,
                path: path.clone(),
                state,
                missing,
                misplaced,
                surplus,
            });
            t.sets_bad += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::super::super::dat::{Dat, parse};
    use super::super::super::hash::HashStore;
    use super::super::{Options, scan};
    use super::*;

    fn bytes(seed: u8, len: usize) -> Vec<u8> {
        (0..len)
            .map(|i| (i as u8).wrapping_mul(seed).wrapping_add(seed))
            .collect()
    }

    fn rom(name: &str, b: &[u8], merge: Option<&str>) -> String {
        format!(
            "<rom name=\"{name}\" size=\"{}\" crc=\"{:08x}\"{}/>",
            b.len(),
            crc32fast::hash(b),
            merge.map(|m| format!(" merge=\"{m}\"")).unwrap_or_default()
        )
    }

    fn dat() -> Dat {
        let (p, c, k) = (bytes(1, 300), bytes(2, 200), bytes(3, 100));
        parse(&format!(
            "<datafile><header><name>Made Up</name></header>\
             <game name=\"Parent\">{}{}</game>\
             <game name=\"Clone\" cloneof=\"Parent\">{}{}</game></datafile>",
            rom("p.rom", &p, None),
            rom("shared.rom", &c, None),
            rom("shared.rom", &c, Some("shared.rom")),
            rom("c.rom", &k, None),
        ))
        .unwrap()
    }

    /// (game, state, missing, misplaced, surplus).
    /// A file of a folder: its name, the seed of its bytes and their length.
    type Made = (&'static str, u8, usize);

    type Row = (String, SetState, Vec<String>, Vec<String>, Vec<String>);

    /// The sets that are not as the arrangement asks, by game, for a
    /// collection of folders named for the games: (game, state, missing,
    /// misplaced, surplus).
    fn exam(mode: Mode, folders: &[(&str, &[Made])]) -> (Vec<Row>, usize) {
        let d = tempfile::tempdir().unwrap();
        for (folder, files) in folders {
            let dir = d.path().join(folder);
            fs::create_dir_all(&dir).unwrap();
            for (name, seed, len) in *files {
                fs::write(dir.join(name), bytes(*seed, *len)).unwrap();
            }
        }
        let opts = Options {
            arrangement: Some(mode),
            ..Options::default()
        };
        let r = scan(
            &[dat()],
            &[d.path().to_path_buf()],
            &opts,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap();
        let mut v: Vec<_> = r
            .sets
            .iter()
            .map(|i| {
                (
                    i.game.clone(),
                    i.state,
                    i.missing.clone(),
                    i.misplaced.clone(),
                    i.surplus.clone(),
                )
            })
            .collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        (v, r.totals.sets_ok)
    }

    const PARENT: &[(&str, u8, usize)] = &[("p.rom", 1, 300), ("shared.rom", 2, 200)];

    #[test]
    fn sets_as_the_split_arrangement_asks_are_all_right() {
        let clone: &[(&str, u8, usize)] = &[("c.rom", 3, 100)];
        let (bad, ok) = exam(Mode::Split, &[("Parent", PARENT), ("Clone", clone)]);
        assert!(bad.is_empty(), "{bad:?}");
        assert_eq!(ok, 2);
    }

    #[test]
    fn a_clone_holding_the_parents_file_is_out_of_place_in_split() {
        let clone: &[(&str, u8, usize)] = &[("c.rom", 3, 100), ("shared.rom", 2, 200)];
        let (bad, ok) = exam(Mode::Split, &[("Parent", PARENT), ("Clone", clone)]);
        assert_eq!(ok, 1);
        assert_eq!(
            bad,
            vec![(
                "Clone".into(),
                SetState::Surplus,
                vec![],
                vec!["shared.rom".into()],
                vec![]
            )]
        );
    }

    #[test]
    fn the_same_clone_is_right_in_non_merged() {
        let clone: &[(&str, u8, usize)] = &[("c.rom", 3, 100), ("shared.rom", 2, 200)];
        let (bad, ok) = exam(Mode::NonMerged, &[("Parent", PARENT), ("Clone", clone)]);
        assert!(bad.is_empty(), "{bad:?}");
        assert_eq!(ok, 2);
    }

    #[test]
    fn a_set_lacking_a_file_says_which() {
        let parent: &[(&str, u8, usize)] = &[("shared.rom", 2, 200)];
        let (bad, _) = exam(Mode::Split, &[("Parent", parent)]);
        assert_eq!(
            bad,
            vec![(
                "Parent".into(),
                SetState::Incomplete,
                vec!["p.rom".into()],
                vec![],
                vec![]
            )]
        );
    }

    #[test]
    fn a_file_no_game_has_is_surplus() {
        let parent: &[(&str, u8, usize)] =
            &[("p.rom", 1, 300), ("shared.rom", 2, 200), ("x.rom", 7, 40)];
        let (bad, _) = exam(Mode::Split, &[("Parent", parent)]);
        assert_eq!(
            bad,
            vec![(
                "Parent".into(),
                SetState::Surplus,
                vec![],
                vec![],
                vec!["x.rom".into()]
            )]
        );
    }

    #[test]
    fn a_clone_has_no_set_of_its_own_when_merged() {
        let clone: &[(&str, u8, usize)] = &[("c.rom", 3, 100)];
        let merged: &[(&str, u8, usize)] =
            &[("p.rom", 1, 300), ("shared.rom", 2, 200), ("c.rom", 3, 100)];
        let (bad, ok) = exam(Mode::Merged, &[("Parent", merged), ("Clone", clone)]);
        assert_eq!(ok, 1);
        assert_eq!(bad.len(), 1);
        assert_eq!(bad[0].0, "Clone");
        assert_eq!(bad[0].1, SetState::Unneeded);
    }
}

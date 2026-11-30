//! `.m3u` playlists for games on several discs: the files of one game
//! in a folder (`Name (Disc 1).cue`, `Name (Disc 2).cue`…) listed in
//! disc order in `Name.m3u`, which the emulators that swap discs read.
//! Nothing is overwritten: a playlist that already says the same is left
//! alone, one that says something else is reported and kept.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Disc image extensions a playlist lists, best first: when a game has
/// the same discs in more than one, the first one found is listed.
pub const EXTENSIONS: [&str; 6] = ["cue", "chd", "gdi", "iso", "cdi", "ccd"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Playlist {
    pub path: PathBuf,
    /// The discs' file names, in disc order (the playlist is in the same
    /// folder).
    pub lines: Vec<String>,
}

impl Playlist {
    pub fn text(&self) -> String {
        let mut t = self.lines.join("\n");
        t.push('\n');
        t
    }
}

/// What writing one playlist came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wrote {
    Made,
    /// There already was one that says the same.
    Same,
    /// There already is one that says something else: kept as it is.
    Differs,
}

/// The disc number in a name's tag (`(Disc 2)`, `(Disk 2)`, `(Disc 2 of 3)`,
/// `(CD2)`), and the name without that tag.
fn disc_of(stem: &str) -> Option<(u32, String)> {
    let mut start = 0;
    while let Some(i) = stem[start..].find('(').map(|i| i + start) {
        let j = stem[i..].find(')')? + i;
        let inside = stem[i + 1..j].trim().to_lowercase();
        let rest = inside
            .strip_prefix("disc")
            .or_else(|| inside.strip_prefix("disk"))
            .or_else(|| inside.strip_prefix("cd"));
        if let Some(r) = rest {
            let digits: String = r
                .trim_start()
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            if let Ok(n) = digits.parse::<u32>() {
                let after = r.trim_start()[digits.len()..].trim();
                if after.is_empty() || after.starts_with("of ") {
                    let mut name = format!("{}{}", &stem[..i], &stem[j + 1..]);
                    name = name.split_whitespace().collect::<Vec<_>>().join(" ");
                    return Some((n, name));
                }
            }
        }
        start = j + 1;
    }
    None
}

/// The playlists the files call for: one for each game of a folder that
/// has two or more discs.
pub fn plan(files: &[PathBuf]) -> Vec<Playlist> {
    // (folder, game name) -> (extension rank -> (disc -> file name))
    type Discs = BTreeMap<u32, String>;
    let mut games: BTreeMap<(PathBuf, String), BTreeMap<usize, Discs>> = BTreeMap::new();
    for f in files {
        let (Some(dir), Some(file)) = (f.parent(), f.file_name().and_then(|n| n.to_str())) else {
            continue;
        };
        let Some((stem, ext)) = file.rsplit_once('.') else {
            continue;
        };
        let Some(rank) = EXTENSIONS.iter().position(|e| e.eq_ignore_ascii_case(ext)) else {
            continue;
        };
        let Some((n, name)) = disc_of(stem) else {
            continue;
        };
        games
            .entry((dir.to_path_buf(), name))
            .or_default()
            .entry(rank)
            .or_default()
            .insert(n, file.to_string());
    }
    let mut out = Vec::new();
    for ((dir, name), by_ext) in games {
        // The best extension that has two or more discs.
        let Some(discs) = by_ext.into_values().find(|d| d.len() >= 2) else {
            continue;
        };
        out.push(Playlist {
            path: dir.join(format!("{name}.m3u")),
            lines: discs.into_values().collect(),
        });
    }
    out
}

/// The files of `inputs`: the files themselves, and what is inside the
/// folders (hidden ones left alone).
pub fn collect(inputs: &[PathBuf]) -> Vec<PathBuf> {
    super::scan::walk(inputs)
        .into_iter()
        .map(|(p, _)| p)
        .collect()
}

/// Writes one playlist (never over another that says something else).
pub fn write(p: &Playlist) -> Result<Wrote, String> {
    let text = p.text();
    if let Ok(old) = std::fs::read_to_string(&p.path) {
        return Ok(if old.replace("\r\n", "\n") == text {
            Wrote::Same
        } else {
            Wrote::Differs
        });
    }
    let tmp = tmp_name(&p.path);
    std::fs::write(&tmp, text).map_err(|e| format!("playlistWrite: {e}"))?;
    std::fs::rename(&tmp, &p.path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("playlistWrite: {e}")
    })?;
    Ok(Wrote::Made)
}

fn tmp_name(p: &Path) -> PathBuf {
    let mut n = p.file_name().unwrap_or_default().to_os_string();
    n.push(".renome-new");
    p.with_file_name(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn disc_tags() {
        assert_eq!(
            disc_of("Game (USA) (Disc 2)"),
            Some((2, "Game (USA)".into()))
        );
        assert_eq!(
            disc_of("Game (Disc 1 of 3) (USA)"),
            Some((1, "Game (USA)".into()))
        );
        assert_eq!(disc_of("Game (CD2)"), Some((2, "Game".into())));
        assert_eq!(disc_of("Game (Disc Two)"), None);
        assert_eq!(disc_of("Game (Discovery)"), None);
        assert_eq!(disc_of("Game (USA)"), None);
    }

    #[test]
    fn a_playlist_for_each_game_with_two_discs() {
        let files = [
            p("/r/Game (USA) (Disc 2).cue"),
            p("/r/Game (USA) (Disc 1).cue"),
            p("/r/Game (USA) (Disc 1).bin"),
            p("/r/Game (USA) (Disc 1).chd"),
            p("/r/Single (USA) (Disc 1).cue"),
            p("/r/sub/Other (Disc 1).chd"),
            p("/r/sub/Other (Disc 2).chd"),
            p("/r/Plain.cue"),
        ];
        let pl = plan(&files);
        assert_eq!(pl.len(), 2);
        assert_eq!(pl[0].path, p("/r/Game (USA).m3u"));
        assert_eq!(
            pl[0].lines,
            ["Game (USA) (Disc 1).cue", "Game (USA) (Disc 2).cue"]
        );
        assert_eq!(pl[1].path, p("/r/sub/Other.m3u"));
        assert_eq!(pl[1].text(), "Other (Disc 1).chd\nOther (Disc 2).chd\n");
    }

    #[test]
    fn writing_never_overwrites() {
        let d = tempfile::tempdir().unwrap();
        let pl = Playlist {
            path: d.path().join("G.m3u"),
            lines: vec!["G (Disc 1).cue".into(), "G (Disc 2).cue".into()],
        };
        assert_eq!(write(&pl), Ok(Wrote::Made));
        assert_eq!(write(&pl), Ok(Wrote::Same));
        std::fs::write(&pl.path, "mine\n").unwrap();
        assert_eq!(write(&pl), Ok(Wrote::Differs));
        assert_eq!(std::fs::read_to_string(&pl.path).unwrap(), "mine\n");
    }
}

//! Track sheets of disc images (`.cue`, `.gdi`): the small text files that
//! name the track files of an image. A DAT lists them like any other file,
//! so a rebuilt set needs the sheet too; when the person's own sheet names
//! the tracks as they were called before, this rewrites the names to the
//! DAT's and keeps the result only when it is, byte for byte, the file the
//! DAT lists (size and codes). Nothing else is ever written.

use std::collections::HashMap;
use std::ops::Range;
use std::path::{Path, PathBuf};

use super::hash::{Hashes, hash_stream};
use super::scan::Want;

/// Whether a file name is a track sheet.
pub fn is_sheet(name: &str) -> bool {
    let n = name.to_lowercase();
    n.ends_with(".cue") || n.ends_with(".gdi")
}

/// The track sheets the person keeps (the ones the project that made the
/// DAT publishes): found by what they hold, never by name. A sheet a DAT
/// lists and nobody has as listed is taken from here when a file of the
/// library has exactly its size and hashes.
#[derive(Debug, Default)]
pub struct Library {
    by_size: HashMap<u64, Vec<PathBuf>>,
    /// What each file holds, read once.
    read: std::cell::RefCell<HashMap<PathBuf, Option<Hashes>>>,
}

/// A sheet is small: a bigger file is not one.
const MAX_SHEET: u64 = 1 << 20;

impl Library {
    /// The sheets under `lines` (files, or folders searched below).
    pub fn new(lines: &[PathBuf]) -> Library {
        let mut lib = Library::default();
        for (p, _) in super::scan::walk(lines) {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned());
            if !name.is_some_and(|n| is_sheet(&n)) {
                continue;
            }
            if let Ok(m) = std::fs::metadata(&p)
                && m.len() <= MAX_SHEET
            {
                lib.by_size.entry(m.len()).or_default().push(p);
            }
        }
        lib
    }

    pub fn is_empty(&self) -> bool {
        self.by_size.is_empty()
    }

    /// How many sheets the library holds.
    pub fn len(&self) -> usize {
        self.by_size.values().map(Vec::len).sum()
    }

    fn hashes(&self, p: &Path) -> Option<Hashes> {
        let mut read = self.read.borrow_mut();
        *read.entry(p.to_path_buf()).or_insert_with(|| {
            let mut f = std::fs::File::open(p).ok()?;
            hash_stream(&mut f, true, &|_| true).ok().flatten()
        })
    }

    /// The sheet that is, byte for byte as far as size and every hash the
    /// DAT gives say, the file `want` describes. A DAT that gives no hash
    /// at all finds nothing.
    pub fn find(&self, want: &Want) -> Option<PathBuf> {
        let size = want.size?;
        if want.crc32.is_none() && want.md5.is_none() && want.sha1.is_none() {
            return None;
        }
        self.by_size.get(&size)?.iter().find_map(|p| {
            let h = self.hashes(p)?;
            (want.crc32.is_none_or(|c| c == h.crc32)
                && want.md5.is_none_or(|m| Some(m) == h.md5)
                && want.sha1.is_none_or(|s| Some(s) == h.sha1))
            .then(|| p.clone())
        })
    }
}

/// One line of the library (a folder, or a file) and what it holds.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    pub path: String,
    pub exists: bool,
    pub cue: usize,
    pub gdi: usize,
}

/// What the library holds and what it does for the DATs in use.
#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub places: Vec<Place>,
    /// Sheets the DATs list (with their hashes), and how many of them the
    /// library has exactly.
    pub wanted: usize,
    pub found: usize,
}

/// The library `lines` against the DATs `dats`.
pub fn summary(lines: &[PathBuf], dats: &[super::Dat]) -> Summary {
    let places = lines
        .iter()
        .map(|l| {
            let (mut cue, mut gdi) = (0, 0);
            for (p, _) in super::scan::walk(std::slice::from_ref(l)) {
                match p.extension().map(|e| e.to_string_lossy().to_lowercase()) {
                    Some(e) if e == "cue" => cue += 1,
                    Some(e) if e == "gdi" => gdi += 1,
                    _ => {}
                }
            }
            Place {
                path: l.display().to_string(),
                exists: l.exists(),
                cue,
                gdi,
            }
        })
        .collect();
    let lib = Library::new(lines);
    let (mut wanted, mut found) = (0, 0);
    for item in dats
        .iter()
        .flat_map(|d| d.entries.iter())
        .flat_map(|e| e.items.iter())
        .filter(|i| is_sheet(&i.name) && i.has_hash() && i.status != super::dat::Status::NoDump)
    {
        wanted += 1;
        if !lib.is_empty()
            && lib
                .find(&Want {
                    size: item.size,
                    crc32: item.crc32,
                    md5: item.md5,
                    sha1: item.sha1,
                })
                .is_some()
        {
            found += 1;
        }
    }
    Summary {
        places,
        wanted,
        found,
    }
}

fn token(s: &str, from: usize) -> Option<(Range<usize>, Range<usize>)> {
    // The token starting at the first non-blank at or after `from`: the
    // range with its quotes, and the range of the text inside them.
    let rest = &s[from..];
    let start = from + rest.len() - rest.trim_start_matches([' ', '\t']).len();
    let r = &s[start..];
    if r.is_empty() || r.starts_with(['\r', '\n']) {
        return None;
    }
    if let Some(inner) = r.strip_prefix('"') {
        let end = inner.find('"')?;
        Some((start..start + end + 2, start + 1..start + 1 + end))
    } else {
        let end = r.find([' ', '\t', '\r', '\n']).unwrap_or(r.len());
        Some((start..start + end, start..start + end))
    }
}

/// The ranges of the track file names in a sheet (`name` tells the kind).
fn names(text: &str, name: &str) -> Vec<(Range<usize>, bool)> {
    let gdi = name.to_lowercase().ends_with(".gdi");
    let mut out = Vec::new();
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let base = at;
        at += line.len();
        if gdi {
            // `track lba type sector "file" offset`
            let mut pos = 0;
            let mut tokens = Vec::new();
            while let Some((full, inner)) = token(line, pos) {
                pos = full.end;
                tokens.push((inner.start..inner.end, full.len() != inner.len()));
            }
            if tokens.len() >= 6 {
                let (t, quoted) = &tokens[4];
                out.push((base + t.start..base + t.end, *quoted));
            }
        } else {
            let t = line.trim_start();
            let lead = line.len() - t.len();
            if t.len() >= 5
                && t[..4].eq_ignore_ascii_case("FILE")
                && t[4..].starts_with([' ', '\t'])
                && let Some((full, inner)) = token(line, lead + 4)
            {
                out.push((
                    base + inner.start..base + inner.end,
                    full.len() != inner.len(),
                ));
            }
        }
    }
    out
}

fn base_name(s: &str) -> String {
    s.rsplit(['/', '\\']).next().unwrap_or(s).to_lowercase()
}

/// The sheet with every track name replaced by the one `map` gives for it
/// (keys: the old file name, lowercase, no folders). `None` when the sheet
/// names a file the map does not know, or names none.
pub fn rewrite(text: &str, name: &str, map: &HashMap<String, String>) -> Option<String> {
    let ranges = names(text, name);
    if ranges.is_empty() {
        return None;
    }
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for (r, quoted) in ranges {
        let new = map.get(&base_name(&text[r.clone()]))?;
        out.push_str(&text[at..r.start]);
        // A name with a space needs its quotes.
        if !quoted && new.contains(' ') {
            out.push('"');
            out.push_str(new);
            out.push('"');
        } else {
            out.push_str(new);
        }
        at = r.end;
    }
    out.push_str(&text[at..]);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect()
    }

    #[test]
    fn a_cue_keeps_everything_but_the_names() {
        let cue = "REM x\r\nFILE \"old one.bin\" BINARY\r\n  TRACK 01 MODE1/2352\r\n    INDEX 01 00:00:00\r\nFILE Two.BIN BINARY\r\n";
        let m = map(&[
            ("old one.bin", "Game (Track 1).bin"),
            ("two.bin", "Game (Track 2).bin"),
        ]);
        assert_eq!(
            rewrite(cue, "a.cue", &m).unwrap(),
            "REM x\r\nFILE \"Game (Track 1).bin\" BINARY\r\n  TRACK 01 MODE1/2352\r\n    INDEX 01 00:00:00\r\nFILE \"Game (Track 2).bin\" BINARY\r\n"
        );
        // A name nobody knows, or a sheet that names nothing: not rewritten.
        assert!(rewrite(cue, "a.cue", &map(&[("old one.bin", "x")])).is_none());
        assert!(rewrite("REM only\n", "a.cue", &m).is_none());
    }

    #[test]
    fn a_gdi_names_its_tracks_in_the_fifth_column() {
        let gdi = "3\n1 0 4 2352 track01.bin 0\n2 450 0 2352 \"track 02.raw\" 0\n3 45000 4 2352 track03.bin 0\n";
        let m = map(&[
            ("track01.bin", "G (Track 1).bin"),
            ("track 02.raw", "G (Track 2).raw"),
            ("track03.bin", "G (Track 3).bin"),
        ]);
        let r = rewrite(gdi, "a.gdi", &m).unwrap();
        assert!(r.contains("1 0 4 2352 \"G (Track 1).bin\" 0"), "{r}");
        assert!(r.contains("\"G (Track 2).raw\""), "{r}");
        assert!(r.starts_with("3\n"));
    }
}

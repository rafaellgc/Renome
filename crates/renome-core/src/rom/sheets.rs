//! Track sheets of disc images (`.cue`, `.gdi`): the small text files that
//! name the track files of an image. A DAT lists them like any other file,
//! so a rebuilt set needs the sheet too; when the person's own sheet names
//! the tracks as they were called before, this rewrites the names to the
//! DAT's and keeps the result only when it is, byte for byte, the file the
//! DAT lists (size and codes). Nothing else is ever written.

use std::collections::HashMap;
use std::ops::Range;
use std::path::PathBuf;

use super::hash::{Hashes, hash_stream};
use super::scan::Want;

/// Whether a file name is a track sheet.
pub fn is_sheet(name: &str) -> bool {
    let n = name.to_lowercase();
    n.ends_with(".cue") || n.ends_with(".gdi")
}

/// Where the hashes of the sheets are kept between scans (set once by the
/// program; unset, nothing is kept and each scan reads them again).
static INDEX_FILE: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

/// Sets the file the sheets' index is kept in.
#[cfg(not(test))]
pub fn set_index_file(file: PathBuf) {
    if let Ok(mut f) = INDEX_FILE.lock() {
        *f = Some(file);
    }
}

/// The file the sheets' index is kept in, if any.
#[cfg(not(test))]
fn index_file() -> Option<PathBuf> {
    INDEX_FILE.lock().ok().and_then(|f| f.clone())
}

// In the tests the index is the test's own (its thread's): tests run side
// by side, and one reading or writing another's index would make it fail
// now and then.
#[cfg(test)]
thread_local! {
    static TEST_INDEX_FILE: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub fn set_index_file(file: PathBuf) {
    TEST_INDEX_FILE.with(|f| *f.borrow_mut() = Some(file));
}

#[cfg(test)]
fn index_file() -> Option<PathBuf> {
    let _ = &INDEX_FILE;
    TEST_INDEX_FILE.with(|f| f.borrow().clone())
}

/// What the index keeps of a sheet: how the file was (size, time), and what
/// it holds.
#[derive(serde::Serialize, serde::Deserialize, Clone)]
struct Kept {
    size: u64,
    time: u64,
    crc32: u32,
    md5: Option<String>,
    sha1: Option<String>,
}

impl Kept {
    fn hashes(&self) -> Hashes {
        Hashes {
            size: self.size,
            crc32: self.crc32,
            md5: self.md5.as_deref().and_then(super::dat::from_hex::<16>),
            sha1: self.sha1.as_deref().and_then(super::dat::from_hex::<20>),
        }
    }
}

fn stamp(m: &std::fs::Metadata) -> u64 {
    m.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos() as u64)
}

fn load_index(file: Option<&PathBuf>) -> HashMap<String, Kept> {
    file.and_then(|f| std::fs::read(f).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn save_index(file: Option<&PathBuf>, index: &HashMap<String, Kept>) {
    let Some(f) = file else { return };
    let Ok(bytes) = serde_json::to_vec(index) else {
        return;
    };
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let tmp = f.with_extension("tmp");
    if std::fs::write(&tmp, bytes).is_ok() {
        let _ = std::fs::rename(&tmp, f);
    }
}

/// What the file holds, for the index (`None`: not readable).
fn keep(p: &std::path::Path, m: &std::fs::Metadata) -> Option<Kept> {
    let mut f = std::fs::File::open(p).ok()?;
    let h = hash_stream(&mut f, true, &|_| true).ok().flatten()?;
    Some(Kept {
        size: m.len(),
        time: stamp(m),
        crc32: h.crc32,
        md5: h.md5.map(|x| super::dat::hex(&x)),
        sha1: h.sha1.map(|x| super::dat::hex(&x)),
    })
}

/// Puts the sheets just copied into the library in the index, so the first
/// scan does not have to read them: the hashes are taken as they arrive.
pub fn index_files(paths: &[PathBuf]) {
    let file = index_file();
    if file.is_none() {
        return;
    }
    let mut index = load_index(file.as_ref());
    for p in paths {
        let Ok(m) = std::fs::metadata(p) else {
            continue;
        };
        if let Some(k) = keep(p, &m) {
            index.insert(p.to_string_lossy().into_owned(), k);
        }
    }
    save_index(file.as_ref(), &index);
}

/// The track sheets the person keeps (the ones the project that made the
/// DAT publishes): found by what they hold, never by name. A sheet a DAT
/// lists and nobody has as listed is taken from here when a file of the
/// library has exactly its size and hashes. What each sheet holds is read
/// once and kept (by size and time of the file), so a library of tens of
/// thousands is looked up by its hashes, not read again.
#[derive(Debug, Default)]
pub struct Library {
    /// By size and CRC: the sheets that may be the one wanted.
    by_code: HashMap<(u64, u32), Vec<(PathBuf, Hashes)>>,
    count: usize,
}

/// A sheet is small: a bigger file is not one.
const MAX_SHEET: u64 = 1 << 20;

impl Library {
    /// The sheets under `lines` (files, or folders searched below).
    pub fn new(lines: &[PathBuf]) -> Library {
        let file = index_file();
        let mut index = load_index(file.as_ref());
        let mut dirty = false;
        let mut seen = std::collections::HashSet::new();
        let mut lib = Library::default();
        for (p, _) in super::scan::walk(lines) {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned());
            if !name.is_some_and(|n| is_sheet(&n)) {
                continue;
            }
            let Ok(m) = std::fs::metadata(&p) else {
                continue;
            };
            if m.len() > MAX_SHEET {
                continue;
            }
            let key = p.to_string_lossy().into_owned();
            let time = stamp(&m);
            seen.insert(key.clone());
            let kept = match index.get(&key) {
                Some(k) if k.size == m.len() && k.time == time => k.clone(),
                _ => {
                    let Some(k) = keep(&p, &m) else { continue };
                    index.insert(key, k.clone());
                    dirty = true;
                    k
                }
            };
            let h = kept.hashes();
            lib.by_code
                .entry((h.size, h.crc32))
                .or_default()
                .push((p, h));
            lib.count += 1;
        }
        // What was kept for files under these lines that are gone.
        let roots: Vec<String> = lines
            .iter()
            .map(|l| l.to_string_lossy().into_owned())
            .collect();
        let before = index.len();
        index.retain(|k, _| seen.contains(k) || !roots.iter().any(|r| k.starts_with(r.as_str())));
        dirty |= index.len() != before;
        if dirty {
            save_index(file.as_ref(), &index);
        }
        lib
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// How many sheets the library holds.
    pub fn len(&self) -> usize {
        self.count
    }

    /// The sheet that is, byte for byte as far as size and every hash the
    /// DAT gives say, the file `want` describes. A DAT that gives no hash
    /// at all finds nothing.
    pub fn find(&self, want: &Want) -> Option<PathBuf> {
        let size = want.size?;
        let fits = |h: &Hashes| {
            want.crc32.is_none_or(|c| c == h.crc32)
                && want.md5.is_none_or(|m| Some(m) == h.md5)
                && want.sha1.is_none_or(|s| Some(s) == h.sha1)
        };
        if let Some(crc) = want.crc32 {
            return self
                .by_code
                .get(&(size, crc))?
                .iter()
                .find(|(_, h)| fits(h))
                .map(|(p, _)| p.clone());
        }
        if want.md5.is_none() && want.sha1.is_none() {
            return None;
        }
        self.by_code
            .iter()
            .filter(|((s, _), _)| *s == size)
            .flat_map(|(_, v)| v)
            .find(|(_, h)| fits(h))
            .map(|(p, _)| p.clone())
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

#[cfg(test)]
mod index_tests {
    use super::*;

    fn want_of(bytes: &[u8]) -> Want {
        let h = hash_stream(&mut std::io::Cursor::new(bytes.to_vec()), true, &|_| true)
            .unwrap()
            .unwrap();
        Want {
            size: Some(h.size),
            crc32: Some(h.crc32),
            md5: h.md5,
            sha1: h.sha1,
        }
    }

    #[test]
    fn same_size_sheets_are_told_apart_by_hash_and_the_index_is_kept() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("sheets");
        std::fs::create_dir_all(&dir).unwrap();
        // Many sheets of the same size, one of them the wanted.
        for i in 0..300 {
            std::fs::write(
                dir.join(format!("{i}.cue")),
                format!("FILE \"{i:04}.bin\" BINARY\n"),
            )
            .unwrap();
        }
        let wanted = b"FILE \"0123.bin\" BINARY\n";
        let index = d.path().join("index.json");
        set_index_file(index.clone());
        let lib = Library::new(std::slice::from_ref(&dir));
        assert_eq!(lib.len(), 300);
        assert_eq!(lib.find(&want_of(wanted)), Some(dir.join("123.cue")));
        assert_eq!(lib.find(&want_of(b"FILE \"9999.bin\" BINARY\n")), None);
        assert!(index.is_file());
        // Sheets copied in are indexed at once (nothing to read later).
        let extra = dir.join("new.cue");
        std::fs::write(&extra, b"FILE \"new.bin\" BINARY\n").unwrap();
        index_files(std::slice::from_ref(&extra));
        assert!(
            std::fs::read_to_string(&index)
                .unwrap()
                .contains("new.cue\"")
        );
        std::fs::remove_file(&extra).unwrap();
        // Second time: read from the index (even a file's content swapped
        // under the same size and time would not be re-read; a changed one
        // is).
        std::fs::write(dir.join("123.cue"), b"FILE \"zzzz.bin\" BINARY\n").unwrap();
        let again = Library::new(std::slice::from_ref(&dir));
        assert_eq!(again.find(&want_of(wanted)), None);
        assert_eq!(
            again.find(&want_of(b"FILE \"zzzz.bin\" BINARY\n")),
            Some(dir.join("123.cue"))
        );
        // A sheet that is gone leaves the index.
        std::fs::remove_file(dir.join("5.cue")).unwrap();
        assert_eq!(Library::new(std::slice::from_ref(&dir)).len(), 299);
        assert!(
            !std::fs::read_to_string(&index)
                .unwrap()
                .contains("/5.cue\"")
        );
        TEST_INDEX_FILE.with(|f| *f.borrow_mut() = None);
    }
}

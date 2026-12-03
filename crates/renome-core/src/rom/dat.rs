//! DAT files: the lists of games and files (with sizes and hashes) that
//! preservation projects publish, in the XML form most of them use. The
//! program ships none: they are the user's.
//!
//! What is read: the header (name, description, version, date, author,
//! URL) and the games (`game`, `machine`, `resource`): name, description,
//! year, maker, the parent it is a clone of and the BIOS it needs, and
//! the files each has (`rom`, `disk`, `sample`) with name, size, hashes,
//! how good the dump is, the name in the parent and the BIOS it belongs
//! to. Anything else is ignored.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// A DAT bigger than this is refused (it would not fit in memory as a
/// tree).
const MAX_BYTES: u64 = 700 << 20;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Dat {
    pub name: String,
    pub description: String,
    pub version: String,
    pub date: String,
    pub author: String,
    pub url: String,
    pub entries: Vec<Entry>,
    /// Files of the DAT left out for lack of a size or a readable hash.
    pub skipped: usize,
}

/// A game, machine or resource.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Entry {
    pub name: String,
    pub description: String,
    pub year: String,
    pub maker: String,
    /// The game this one is a clone of.
    pub parent: Option<String>,
    /// The BIOS set it needs.
    pub bios_of: Option<String>,
    /// The devices (machines of their own, with files) it uses.
    pub devices: Vec<String>,
    /// The DAT says this machine is a BIOS (`isbios="yes"`).
    pub is_bios: bool,
    /// The DAT says this machine is a device, not a game (`isdevice="yes"`).
    pub is_device: bool,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    #[default]
    Rom,
    Disk,
    Sample,
}

/// How good the dump of a file is, as the DAT says.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    #[default]
    Good,
    /// Dumped, but known to be wrong.
    BadDump,
    /// Never dumped: it cannot be found anywhere.
    NoDump,
    Verified,
}

/// A file a game needs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Item {
    pub kind: Kind,
    pub name: String,
    pub size: Option<u64>,
    pub crc32: Option<u32>,
    pub md5: Option<[u8; 16]>,
    pub sha1: Option<[u8; 20]>,
    pub status: Status,
    /// Its name in the parent, when it is the parent's file.
    pub merge: Option<String>,
    pub bios: Option<String>,
    /// Known to exist, but not in any public collection (`mia="yes"`): it
    /// has hashes, so it is recognised when someone has it, and is not
    /// counted as missing when nobody does.
    pub mia: bool,
}

impl Item {
    /// Whether anything but the name tells this item from another.
    pub fn has_hash(&self) -> bool {
        self.crc32.is_some() || self.md5.is_some() || self.sha1.is_some()
    }
}

/// Hex text as bytes: `None` for anything else, or another length.
pub fn from_hex<const N: usize>(s: &str) -> Option<[u8; N]> {
    let s = s.trim();
    let s = s.strip_prefix("0x").or(s.strip_prefix("0X")).unwrap_or(s);
    if s.len() != N * 2 || !s.is_ascii() {
        return None;
    }
    let mut out = [0u8; N];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

/// A CRC-32 as hex, short forms (leading zeros dropped) included.
pub(crate) fn crc_of(s: &str) -> Option<u32> {
    let s = s.trim();
    let s = s.strip_prefix("0x").or(s.strip_prefix("0X")).unwrap_or(s);
    if s.is_empty() || s.len() > 8 {
        return None;
    }
    u32::from_str_radix(s, 16).ok()
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Reads the DAT at `path` (`datUnreadable`, `datTooBig`, `datBroken`:
/// not XML, `datNotDat`: XML of another kind).
pub fn read(path: &Path) -> Result<Dat, String> {
    let len = std::fs::metadata(path)
        .map_err(|_| "datUnreadable".to_string())?
        .len();
    if len > MAX_BYTES {
        return Err("datTooBig".into());
    }
    let bytes = std::fs::read(path).map_err(|_| "datUnreadable".to_string())?;
    // Some DATs are not UTF-8; names with accents then come out wrong,
    // but the hashes stay right.
    let text = match String::from_utf8(bytes) {
        Ok(t) => t,
        Err(e) => encoding_rs::WINDOWS_1252
            .decode(e.as_bytes())
            .0
            .into_owned(),
    };
    parse(text.trim_start_matches('\u{feff}'))
}

/// The DATs read from files and folders (a folder: every `.dat` and
/// `.xml` file in it, with its subfolders), and those that could not be.
#[derive(Debug, Default)]
pub struct Loaded {
    pub dats: Vec<Dat>,
    pub errors: Vec<(std::path::PathBuf, String)>,
}

pub fn load(paths: &[std::path::PathBuf]) -> Loaded {
    let mut files: Vec<std::path::PathBuf> = Vec::new();
    for p in paths {
        if p.is_dir() {
            let mut found: Vec<std::path::PathBuf> = walkdir::WalkDir::new(p)
                .sort_by_file_name()
                .into_iter()
                .filter_map(Result::ok)
                .filter(|e| e.file_type().is_file())
                .map(walkdir::DirEntry::into_path)
                .filter(|f| {
                    f.extension()
                        .and_then(|x| x.to_str())
                        .is_some_and(|x| matches!(x.to_ascii_lowercase().as_str(), "dat" | "xml"))
                })
                .collect();
            files.append(&mut found);
        } else {
            files.push(p.clone());
        }
    }
    let mut out = Loaded::default();
    for f in files {
        match read(&f) {
            Ok(mut d) => {
                if d.name.is_empty() {
                    d.name = f
                        .file_stem()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default();
                }
                out.dats.push(d);
            }
            Err(e) => out.errors.push((f, e)),
        }
    }
    out
}

/// A DAT file of a list, as the card of the rule shows it: where it is,
/// what it is called and how many games it has, or why it is not one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DatFile {
    /// The line of the list it comes from (a folder's DATs share it).
    pub line: usize,
    /// The file, as a path.
    pub path: String,
    /// Found in a folder named on the line, not named itself.
    pub in_folder: bool,
    pub name: String,
    pub description: String,
    pub version: String,
    pub games: usize,
    /// Why it is not a DAT (a text key): `datNotFound`, `datUnreadable`,
    /// `datTooBig`, `datBroken`, `datNotDat`, `datEmptyFolder`.
    pub error: Option<String>,
    /// The system it is for: its name without the project's suffixes
    /// (`(Parent-Clone)`, dates, counts), to put DATs of one system side
    /// by side.
    pub system: String,
    /// Who made it, short (its homepage, or its author when short).
    pub project: String,
    pub date: String,
    /// Some game is a clone of another (the DAT can choose one game per
    /// family).
    pub parent_clone: bool,
    /// Sets share files (`merge`, a BIOS, devices, or a clone with its
    /// parent's file): how the sets are stored matters for this DAT.
    pub sharing: bool,
    /// Games of more than one file are common here (arcade sets, discs of
    /// several tracks): putting sets together means something for this DAT.
    #[serde(default)]
    pub multi: bool,
    /// MAME and what descends from it (FinalBurn Neo, the old arcade
    /// cores): every version of the set is its own DAT, because each
    /// emulator version needs the set of its own version.
    #[serde(default)]
    pub versioned: bool,
}

/// Whether a DAT is of the arcade family whose sets are tied to the version
/// of the emulator (MAME, FinalBurn and their kin), by what the header and
/// the project call it.
pub fn keeps_versions(name: &str, description: &str, project: &str) -> bool {
    let all = format!("{name} {description} {project}").to_lowercase();
    ["mame", "finalburn", "fbneo", "fbalpha", "final burn"]
        .iter()
        .any(|k| all.contains(k))
}

/// What a DAT's files are, to tell quickly whether it knows a file:
/// `(size, CRC-32)` of its items with both, and the SHA-1 of those with
/// only that (disk images), each sorted.
#[derive(Debug, Default)]
pub struct Signatures {
    pub sums: Vec<(u64, u32)>,
    pub sha1s: Vec<[u8; 20]>,
}

impl Signatures {
    fn of(d: &Dat) -> Signatures {
        let mut out = Signatures::default();
        for i in d.entries.iter().flat_map(|e| &e.items) {
            match (i.size, i.crc32, i.sha1) {
                (Some(size), Some(crc), _) => out.sums.push((size, crc)),
                (_, None, Some(sha1)) => out.sha1s.push(sha1),
                _ => {}
            }
        }
        out.sums.sort_unstable();
        out.sums.dedup();
        out.sha1s.sort_unstable();
        out.sha1s.dedup();
        out
    }

    pub fn has(&self, size: u64, crc: u32) -> bool {
        self.sums.binary_search(&(size, crc)).is_ok()
    }

    pub fn has_sha1(&self, sha1: &[u8; 20]) -> bool {
        self.sha1s.binary_search(sha1).is_ok()
    }

    pub fn has_size(&self, size: u64) -> bool {
        let i = self.sums.partition_point(|(s, _)| *s < size);
        self.sums.get(i).is_some_and(|(s, _)| *s == size)
    }
}

/// The system of a DAT's name: without what the projects add after it
/// (`(Parent-Clone)`, a date or version in parentheses, a count, `- Datfile`,
/// `- Discs`), so two DATs of one system have the same.
pub fn system_of(name: &str) -> String {
    let mut s = name.trim().to_string();
    loop {
        let before = s.clone();
        if s.ends_with(')')
            && let Some(i) = s.rfind(" (")
        {
            let inner = s[i + 2..s.len() - 1].to_lowercase();
            let noise = inner == "parent-clone"
                || inner.starts_with("tosec")
                || inner.chars().next().is_some_and(|c| c.is_ascii_digit())
                || inner.starts_with('v') && inner[1..].starts_with(|c: char| c.is_ascii_digit());
            if noise {
                s.truncate(i);
            }
        }
        for tail in [" - Datfile", " - Discs", " - Cuesheets"] {
            if let Some(t) = s.strip_suffix(tail) {
                s = t.to_string();
            }
        }
        s = s.trim().to_string();
        if s == before {
            return s;
        }
    }
}

/// Whether sets of this DAT share files: a `merge` name, a BIOS or
/// devices, or a clone that lists a file of its parent (same size and
/// CRC-32).
fn shares(d: &Dat) -> bool {
    if d.entries.iter().any(|e| {
        e.bios_of.is_some() || !e.devices.is_empty() || e.items.iter().any(|i| i.merge.is_some())
    }) {
        return true;
    }
    let by_name: std::collections::HashMap<&str, &Entry> =
        d.entries.iter().map(|e| (e.name.as_str(), e)).collect();
    d.entries.iter().any(|e| {
        let Some(p) = e.parent.as_deref().and_then(|p| by_name.get(p)) else {
            return false;
        };
        e.items.iter().any(|i| {
            i.crc32.is_some()
                && p.items
                    .iter()
                    .any(|j| j.crc32 == i.crc32 && j.size == i.size)
        })
    })
}

/// Who made a DAT, short: its homepage or URL when it is a name (not a
/// long address), else its author when short.
fn project_of(d: &Dat) -> String {
    let short = |s: &str| {
        let s = s.trim();
        let s = s
            .strip_prefix("https://")
            .or_else(|| s.strip_prefix("http://"))
            .unwrap_or(s);
        let s = s.strip_prefix("www.").unwrap_or(s).trim_end_matches('/');
        (!s.is_empty() && s.chars().count() <= 32).then(|| s.to_string())
    };
    // An author line that names the site among people (`Jackal |
    // redump.org`, `MESS & redump.org`) gives the site.
    let site = d
        .author
        .split(|c: char| c.is_whitespace() || matches!(c, '|' | ',' | '&' | ';'))
        .find(|w| {
            w.rsplit_once('.').is_some_and(|(head, tld)| {
                !head.is_empty()
                    && (2..=6).contains(&tld.len())
                    && tld.chars().all(|c| c.is_ascii_alphabetic())
            })
        })
        .map(|w| w.to_lowercase());
    short(&d.url)
        .or(site)
        .or_else(|| short(&d.author))
        .unwrap_or_default()
}

type Signed = (
    u64,
    Option<std::time::SystemTime>,
    std::sync::Arc<Signatures>,
);

/// The signatures of each DAT read, while the file is as it was.
static SIGNED: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<PathBuf, Signed>>> =
    std::sync::LazyLock::new(Default::default);

/// The signatures of a DAT file (read when not kept, or changed); `None`
/// when it is not a DAT.
pub fn signatures(file: &Path) -> Option<std::sync::Arc<Signatures>> {
    let meta = std::fs::metadata(file).ok()?;
    let key = (meta.len(), meta.modified().ok());
    if let Some((l, t, s)) = SIGNED.lock().ok().and_then(|k| k.get(file).cloned())
        && (l, t) == key
    {
        return Some(s);
    }
    describe(file);
    SIGNED
        .lock()
        .ok()
        .and_then(|k| k.get(file).map(|(_, _, s)| s.clone()))
}

type Known = (u64, Option<std::time::SystemTime>, DatFile);

/// What was read of each file, while it is as it was (a list of a
/// hundred DATs is asked for again at each edit).
static KNOWN: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<PathBuf, Known>>> =
    std::sync::LazyLock::new(Default::default);

pub(super) fn describe(file: &Path) -> DatFile {
    let meta = std::fs::metadata(file).ok();
    let key = meta.as_ref().map(|m| (m.len(), m.modified().ok()));
    if let Some((len, time)) = key
        && let Some((l, t, d)) = KNOWN.lock().ok().and_then(|k| k.get(file).cloned())
        && l == len
        && t == time
    {
        return d;
    }
    let mut out = DatFile {
        path: file.to_string_lossy().into_owned(),
        ..DatFile::default()
    };
    if meta.is_none() {
        out.error = Some("datNotFound".into());
        return out;
    }
    match read(file) {
        Ok(d) => {
            out.system = system_of(if d.name.is_empty() {
                &d.description
            } else {
                &d.name
            });
            out.project = project_of(&d);
            out.date = if d.date.is_empty() {
                d.version.clone()
            } else {
                d.date.clone()
            };
            out.versioned = keeps_versions(&d.name, &d.description, &out.project);
            out.parent_clone = d.entries.iter().any(|e| e.parent.is_some());
            // One odd game of two files among thousands (a lock-on
            // cartridge) does not make a DAT of sets: at least 1 in 100,
            // and two.
            let several = d.entries.iter().filter(|e| e.items.len() > 1).count();
            out.multi = several >= 2 && several * 100 >= d.entries.len();
            // With one file a game, two games with the same file are two
            // copies, not a set that leans on another: how the sets are
            // stored only matters when they have several files.
            out.sharing = out.multi && shares(&d);
            if let (Some((len, time)), Ok(mut k)) = (key, SIGNED.lock()) {
                k.insert(
                    file.to_path_buf(),
                    (len, time, std::sync::Arc::new(Signatures::of(&d))),
                );
            }
            out.name = if d.name.is_empty() {
                file.file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default()
            } else {
                d.name
            };
            out.description = d.description;
            out.version = d.version;
            out.games = d.entries.len();
        }
        Err(e) => out.error = Some(e),
    }
    if let (Some((len, time)), Ok(mut k)) = (key, KNOWN.lock()) {
        k.insert(file.to_path_buf(), (len, time, out.clone()));
    }
    out
}

/// The files of a list of lines (files and folders), one entry for each
/// DAT: a folder gives its `.dat` and `.xml` files (subfolders too); a
/// line that is not there, or a folder with none, is an entry with its
/// error.
pub fn inspect(lines: &[PathBuf]) -> Vec<DatFile> {
    let mut out = Vec::new();
    for (n, p) in lines.iter().enumerate() {
        if p.is_dir() {
            let before = out.len();
            for f in dat_files_in(p) {
                let mut d = describe(&f);
                d.line = n;
                d.in_folder = true;
                out.push(d);
            }
            if out.len() == before {
                out.push(DatFile {
                    line: n,
                    path: p.to_string_lossy().into_owned(),
                    error: Some("datEmptyFolder".into()),
                    ..DatFile::default()
                });
            }
        } else {
            let mut d = describe(p);
            d.line = n;
            out.push(d);
        }
    }
    out
}

/// The `.dat` and `.xml` files in a folder, with its subfolders.
pub(super) fn dat_files_in(dir: &Path) -> Vec<PathBuf> {
    walkdir::WalkDir::new(dir)
        .sort_by_file_name()
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .map(walkdir::DirEntry::into_path)
        .filter(|f| {
            f.extension()
                .and_then(|x| x.to_str())
                .is_some_and(|x| matches!(x.to_ascii_lowercase().as_str(), "dat" | "xml"))
        })
        .collect()
}

/// A DAT in any of the forms read: Logiqx XML (also what MAME writes),
/// the text with parentheses, or a handheld scene list.
pub fn parse(text: &str) -> Result<Dat, String> {
    let t = text.trim_start();
    if !t.starts_with('<') && super::dattext::looks_like(t) {
        return super::dattext::parse(t);
    }
    parse_xml(text)
}

fn parse_xml(text: &str) -> Result<Dat, String> {
    let opts = roxmltree::ParsingOptions {
        allow_dtd: true,
        ..Default::default()
    };
    let doc =
        roxmltree::Document::parse_with_options(text, opts).map_err(|_| "datBroken".to_string())?;
    let root = doc.root_element();
    if root.has_tag_name("dat") {
        return super::dattext::parse_scene(&doc);
    }
    // The list a MAME program writes of its own machines has `mame` at
    // the top and no header.
    let listing = root.has_tag_name("mame");
    if !root.has_tag_name("datafile") && !listing {
        return Err("datNotDat".into());
    }
    let mut dat = Dat::default();
    if listing {
        dat.name = "MAME".into();
        dat.version = root.attribute("build").unwrap_or_default().to_string();
    }
    let mut ids: HashMap<String, String> = HashMap::new();
    let mut by_id: Vec<(usize, String)> = Vec::new();
    for n in root.children().filter(|n| n.is_element()) {
        match n.tag_name().name() {
            "header" => {
                for h in n.children().filter(|h| h.is_element()) {
                    let v = h.text().unwrap_or_default().trim().to_string();
                    match h.tag_name().name() {
                        "name" => dat.name = v,
                        "description" => dat.description = v,
                        "version" => dat.version = v,
                        "date" => dat.date = v,
                        "author" => dat.author = v,
                        "url" => dat.url = v,
                        "homepage" if dat.url.is_empty() => dat.url = v,
                        _ => {}
                    }
                }
            }
            "game" | "machine" | "resource" => {
                let e = entry(n, &mut dat.skipped);
                if !e.name.is_empty() {
                    if let Some(id) = n.attribute("id").filter(|s| !s.is_empty()) {
                        ids.insert(id.to_string(), e.name.clone());
                    }
                    if e.parent.is_none()
                        && let Some(of) = n.attribute("cloneofid").filter(|s| !s.is_empty())
                    {
                        by_id.push((dat.entries.len(), of.to_string()));
                    }
                    dat.entries.push(e);
                }
            }
            _ => {}
        }
    }
    // A DAT that names the parent by `id` (`cloneofid`) and not by name
    // still has its families.
    for (i, of) in by_id {
        if let Some(name) = ids.get(&of)
            && *name != dat.entries[i].name
        {
            dat.entries[i].parent = Some(name.clone());
        }
    }
    Ok(dat)
}

fn entry(n: roxmltree::Node, skipped: &mut usize) -> Entry {
    let mut e = Entry {
        name: n.attribute("name").unwrap_or_default().to_string(),
        parent: n
            .attribute("cloneof")
            .filter(|s| !s.is_empty())
            .map(String::from),
        bios_of: n
            .attribute("romof")
            .filter(|s| !s.is_empty())
            .map(String::from),
        is_bios: n.attribute("isbios") == Some("yes"),
        is_device: n.attribute("isdevice") == Some("yes"),
        ..Entry::default()
    };
    for c in n.children().filter(|c| c.is_element()) {
        let text = || c.text().unwrap_or_default().trim().to_string();
        match c.tag_name().name() {
            "description" => e.description = text(),
            "year" => e.year = text(),
            "manufacturer" => e.maker = text(),
            "rom" => push(&mut e, c, Kind::Rom, skipped),
            "disk" => push(&mut e, c, Kind::Disk, skipped),
            "sample" => push(&mut e, c, Kind::Sample, skipped),
            "device_ref" => {
                if let Some(d) = c.attribute("name").filter(|d| !d.is_empty())
                    && !e.devices.iter().any(|x| x == d)
                {
                    e.devices.push(d.to_string());
                }
            }
            _ => {}
        }
    }
    e
}

fn push(e: &mut Entry, c: roxmltree::Node, kind: Kind, skipped: &mut usize) {
    let a = |k: &str| c.attribute(k).map(str::trim).filter(|s| !s.is_empty());
    let name = a("name").unwrap_or_default().to_string();
    if name.is_empty() {
        *skipped += 1;
        return;
    }
    let status = match a("status") {
        Some("baddump") => Status::BadDump,
        Some("nodump") => Status::NoDump,
        Some("verified") => Status::Verified,
        _ => Status::Good,
    };
    let item = Item {
        kind,
        name,
        size: a("size").and_then(|s| s.parse().ok()),
        crc32: a("crc").and_then(crc_of),
        md5: a("md5").and_then(from_hex::<16>),
        sha1: a("sha1").and_then(from_hex::<20>),
        status,
        merge: a("merge").map(String::from),
        bios: a("bios").map(String::from),
        mia: a("mia").is_some_and(|m| m.eq_ignore_ascii_case("yes")),
    };
    // A file nobody can recognise: no hash and not a missing dump.
    if !item.has_hash() && status != Status::NoDump {
        *skipped += 1;
        return;
    }
    e.items.push(item);
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) const SAMPLE: &str = r#"<?xml version="1.0"?>
<!DOCTYPE datafile PUBLIC "-//Logiqx//DTD ROM Management Datafile//EN" "http://www.logiqx.com/Dats/datafile.dtd">
<datafile>
  <header><name>Test System</name><description>Test System (made up)</description><version>1</version><author>nobody</author></header>
  <game name="Alpha Quest"><description>Alpha Quest</description><year>1990</year><manufacturer>Acme</manufacturer>
    <rom name="Alpha Quest.bin" size="4" crc="0xB63CFBCD" md5="d41d8cd98f00b204e9800998ecf8427e" sha1="da39a3ee5e6b4b0d3255bfef95601890afd80709"/>
  </game>
  <machine name="beta" cloneof="alpha" romof="bios"><rom name="b.rom" size="3" crc="00ff" status="baddump"/><rom name="gone.rom" status="nodump" size="2"/><rom name="x"/></machine>
</datafile>"#;

    #[test]
    fn the_site_in_an_author_line_is_the_project() {
        let mut d = Dat {
            author: "ElBarto, Jackal, Extrems | redump.org".into(),
            ..Dat::default()
        };
        assert_eq!(project_of(&d), "redump.org");
        d.author = "MESS & redump.org".into();
        assert_eq!(project_of(&d), "redump.org");
        d.author = "Someone".into();
        assert_eq!(project_of(&d), "Someone");
        d.url = "https://www.example.org/".into();
        assert_eq!(project_of(&d), "example.org");
    }

    #[test]
    fn a_parent_named_by_id_is_found() {
        let d = parse(
            r#"<datafile><header><name>T</name></header>
<game name="A (USA)" id="1"><rom name="a" size="1" crc="00ff"/></game>
<game name="A (Europe)" id="2" cloneofid="1"><rom name="b" size="2" crc="00ff"/></game>
<game name="Lost" id="3" cloneofid="99"><rom name="c" size="3" crc="00ff"/></game></datafile>"#,
        )
        .unwrap();
        assert_eq!(d.entries[0].parent, None);
        assert_eq!(d.entries[1].parent.as_deref(), Some("A (USA)"));
        assert_eq!(d.entries[2].parent, None);
    }

    #[test]
    fn a_dat_is_read() {
        let d = parse(SAMPLE).unwrap();
        assert_eq!((d.name.as_str(), d.version.as_str()), ("Test System", "1"));
        assert_eq!(d.entries.len(), 2);
        let a = &d.entries[0];
        assert_eq!((a.year.as_str(), a.maker.as_str()), ("1990", "Acme"));
        assert_eq!(a.items[0].crc32, Some(0xB63C_FBCD));
        assert!(a.items[0].md5.is_some() && a.items[0].sha1.is_some());
        let b = &d.entries[1];
        assert_eq!(b.parent.as_deref(), Some("alpha"));
        assert_eq!(b.bios_of.as_deref(), Some("bios"));
        // Short CRC kept, no-dump kept, a file with nothing to tell it by left out.
        assert_eq!(b.items[0].crc32, Some(0xff));
        assert_eq!(b.items[0].status, Status::BadDump);
        assert_eq!(b.items[1].status, Status::NoDump);
        assert_eq!(b.items.len(), 2);
        assert_eq!(d.skipped, 1);
    }

    #[test]
    fn what_is_not_a_dat_is_told() {
        assert_eq!(parse("<other/>").unwrap_err(), "datNotDat");
        assert_eq!(parse("not xml <").unwrap_err(), "datBroken");
        assert_eq!(
            read(Path::new("/no/such/dat.xml")).unwrap_err(),
            "datUnreadable"
        );
    }

    #[test]
    fn files_and_folders_of_dats_are_loaded() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("sub")).unwrap();
        std::fs::write(d.path().join("a.dat"), SAMPLE).unwrap();
        std::fs::write(
            d.path().join("sub/b.XML"),
            "<datafile><game name=\"g\"><rom name=\"r\" size=\"1\" crc=\"1\"/></game></datafile>",
        )
        .unwrap();
        std::fs::write(d.path().join("sub/note.txt"), "x").unwrap();
        std::fs::write(d.path().join("bad.dat"), "<x/>").unwrap();
        let l = load(&[d.path().to_path_buf()]);
        assert_eq!(l.dats.len(), 2);
        assert_eq!(l.errors.len(), 1);
        assert_eq!(l.errors[0].1, "datNotDat");
        // A DAT without a name takes its file's.
        assert_eq!(l.dats[1].name, "b");
    }

    #[test]
    fn hex_is_strict() {
        assert_eq!(from_hex::<2>("0aFF"), Some([10, 255]));
        assert_eq!(from_hex::<2>("0aF"), None);
        assert_eq!(from_hex::<2>("zz00"), None);
        assert_eq!(hex(&[1, 255]), "01ff");
    }

    #[test]
    fn the_list_of_dats_is_told_file_by_file() {
        let d = tempfile::tempdir().unwrap();
        let dats = d.path().join("dats");
        std::fs::create_dir_all(dats.join("deeper")).unwrap();
        std::fs::write(dats.join("one.dat"), SAMPLE).unwrap();
        std::fs::write(dats.join("deeper/two.xml"), SAMPLE).unwrap();
        std::fs::write(dats.join("note.xml"), "<note/>").unwrap();
        std::fs::write(dats.join("readme.txt"), "not looked at").unwrap();
        let empty = d.path().join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        let lines = vec![
            dats.clone(),
            d.path().join("gone.dat"),
            empty,
            dats.join("one.dat"),
        ];
        let l = inspect(&lines);
        let by = |name: &str| {
            l.iter()
                .find(|f| f.path.ends_with(name))
                .unwrap_or_else(|| panic!("{name} not listed: {l:?}"))
        };
        // A folder gives its DAT files, one entry each, under its line.
        let (one, two) = (by("one.dat"), by("two.xml"));
        assert!(one.error.is_none() && two.error.is_none());
        assert!(one.games > 0 && !one.name.is_empty());
        assert!(one.in_folder && one.line == 0 && two.line == 0);
        // What is not a DAT says why, and what is not there is told.
        assert_eq!(by("note.xml").error.as_deref(), Some("datNotDat"));
        assert_eq!(by("gone.dat").error.as_deref(), Some("datNotFound"));
        assert_eq!(by("gone.dat").line, 1);
        // A folder with none, and a file named on its own line.
        assert!(
            l.iter()
                .any(|f| f.error.as_deref() == Some("datEmptyFolder") && f.line == 2)
        );
        assert!(
            l.iter()
                .any(|f| f.line == 3 && !f.in_folder && f.error.is_none())
        );
        assert!(!l.iter().any(|f| f.path.ends_with("readme.txt")));
        // Asked again, the same (what was read is kept while a file is as it was).
        assert_eq!(inspect(&lines), l);
        // A changed file is read again.
        std::fs::write(dats.join("one.dat"), "<datafile></datafile>").unwrap();
        let again = inspect(&lines);
        assert_eq!(
            again
                .iter()
                .find(|f| f.path.ends_with("one.dat") && f.line == 0)
                .unwrap()
                .games,
            0
        );
    }
}

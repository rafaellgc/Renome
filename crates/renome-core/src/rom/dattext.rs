//! DATs in the other forms projects publish: the text with parentheses
//! (`name ( key value … )`, used by several libraries and by the DOS
//! collections, with `rom`, `file` or `disk` entries), and the XML of
//! the handheld scene lists (one `romCRC` per game). Both end as the same
//! [`Dat`] the Logiqx XML makes.

use super::dat::{Dat, Entry, Item, Kind, Status, crc_of, from_hex};

// ------------------------------------------------------------------ text

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tok<'a> {
    Open,
    Close,
    Word(&'a str),
}

struct Lexer<'a> {
    s: &'a str,
    i: usize,
}

impl<'a> Lexer<'a> {
    fn next(&mut self) -> Option<Tok<'a>> {
        let b = self.s.as_bytes();
        while self.i < b.len() && b[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
        let c = *b.get(self.i)?;
        match c {
            b'(' => {
                self.i += 1;
                Some(Tok::Open)
            }
            b')' => {
                self.i += 1;
                Some(Tok::Close)
            }
            b'"' => {
                let start = self.i + 1;
                // A quote ends at the next quote (names are not escaped).
                let end = self.s[start..]
                    .find('"')
                    .map_or(self.s.len(), |e| start + e);
                self.i = (end + 1).min(self.s.len());
                Some(Tok::Word(&self.s[start..end]))
            }
            _ => {
                let start = self.i;
                while self.i < b.len() && !b[self.i].is_ascii_whitespace() && b[self.i] != b')' {
                    self.i += 1;
                }
                Some(Tok::Word(&self.s[start..self.i]))
            }
        }
    }

    fn peek(&mut self) -> Option<Tok<'a>> {
        let save = self.i;
        let t = self.next();
        self.i = save;
        t
    }
}

/// Whether the text looks like this form: a word, then `(`.
pub fn looks_like(text: &str) -> bool {
    let mut l = Lexer { s: text, i: 0 };
    matches!(l.next(), Some(Tok::Word(_))) && l.next() == Some(Tok::Open)
}

/// What a block holds: its words by key, in order (a key may repeat), and
/// the blocks inside it.
#[derive(Default)]
struct Block<'a> {
    pairs: Vec<(&'a str, &'a str)>,
    blocks: Vec<(&'a str, Block<'a>)>,
}

impl<'a> Block<'a> {
    fn get(&self, key: &str) -> Option<&'a str> {
        self.pairs
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| *v)
    }
}

/// Reads the inside of a block, after its `(`.
fn block<'a>(l: &mut Lexer<'a>) -> Block<'a> {
    let mut b = Block::default();
    while let Some(t) = l.next() {
        match t {
            Tok::Close => break,
            Tok::Open => {}
            Tok::Word(key) => match l.peek() {
                Some(Tok::Open) => {
                    l.next();
                    b.blocks.push((key, block(l)));
                }
                Some(Tok::Word(v)) => {
                    l.next();
                    let mut v = v;
                    // A date and a time are two words.
                    if key.eq_ignore_ascii_case("date")
                        && let Some(Tok::Word(time)) = l.peek()
                        && time.contains(':')
                    {
                        l.next();
                        v = key;
                    }
                    b.pairs.push((key, v));
                }
                _ => {}
            },
        }
    }
    b
}

/// The header block of a DOS-collection DAT is plain lines (`Key: value`);
/// the others use the parenthesised form.
fn header_lines(text: &str) -> Option<(Vec<(String, String)>, usize)> {
    let open = text.find('(')?;
    let close = text[open..].find("\n)")? + open + 2;
    let body = &text[open + 1..close - 1];
    if !body.lines().any(|l| {
        l.trim_start()
            .split_once(':')
            .is_some_and(|(k, _)| !k.contains(' ') && !k.contains('"'))
    }) {
        return None;
    }
    let pairs = body
        .lines()
        .filter_map(|l| {
            let (k, v) = l.trim().split_once(':')?;
            Some((k.trim().to_lowercase(), v.trim().to_string()))
        })
        .collect();
    Some((pairs, close))
}

pub fn parse(text: &str) -> Result<Dat, String> {
    let mut dat = Dat::default();
    let mut l = Lexer { s: text, i: 0 };
    let Some(Tok::Word(kind)) = l.next() else {
        return Err("datBroken".into());
    };
    let dos = kind.eq_ignore_ascii_case("doscenter");
    if l.next() != Some(Tok::Open) {
        return Err("datBroken".into());
    }
    // Header.
    let mut header: Vec<(String, String)> = Vec::new();
    if let Some((pairs, end)) = header_lines(text) {
        header = pairs;
        l.i = end;
    } else {
        let b = block(&mut l);
        for (k, v) in &b.pairs {
            header.push((k.to_lowercase(), (*v).to_string()));
        }
    }
    for (k, v) in header {
        match k.as_str() {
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
    // Games.
    while let Some(t) = l.next() {
        let Tok::Word(w) = t else { continue };
        if l.peek() != Some(Tok::Open) {
            continue;
        }
        l.next();
        let b = block(&mut l);
        if !matches!(
            w.to_ascii_lowercase().as_str(),
            "game" | "machine" | "resource" | "set"
        ) {
            continue;
        }
        let mut e = Entry {
            name: b.get("name").unwrap_or_default().to_string(),
            description: b.get("description").unwrap_or_default().to_string(),
            year: b.get("year").unwrap_or_default().to_string(),
            maker: b
                .get("manufacturer")
                .or_else(|| b.get("publisher"))
                .unwrap_or_default()
                .to_string(),
            parent: b.get("cloneof").map(String::from),
            bios_of: b.get("romof").map(String::from),
            ..Entry::default()
        };
        if dos && let Some(s) = e.name.strip_suffix(".zip") {
            e.name = s.to_string();
        }
        for (k, ib) in &b.blocks {
            let kind = match k.to_ascii_lowercase().as_str() {
                "rom" | "file" => Kind::Rom,
                "disk" => Kind::Disk,
                "sample" => Kind::Sample,
                _ => continue,
            };
            let status = match ib.get("flags").or_else(|| ib.get("status")) {
                Some("baddump") => Status::BadDump,
                Some("nodump") => Status::NoDump,
                Some("verified") => Status::Verified,
                _ => Status::Good,
            };
            let item = Item {
                kind,
                name: ib.get("name").unwrap_or_default().to_string(),
                size: ib.get("size").and_then(|s| s.parse().ok()),
                crc32: ib.get("crc").and_then(crc_of),
                md5: ib.get("md5").and_then(from_hex::<16>),
                sha1: ib.get("sha1").and_then(from_hex::<20>),
                status,
                merge: ib.get("merge").map(String::from),
                bios: ib.get("bios").map(String::from),
                mia: false,
            };
            if item.name.is_empty() || (!item.has_hash() && status != Status::NoDump) {
                dat.skipped += 1;
                continue;
            }
            e.items.push(item);
        }
        if !e.name.is_empty() {
            dat.entries.push(e);
        }
    }
    Ok(dat)
}

// ----------------------------------------------------------- scene lists

/// The XML of the handheld scene lists: `<dat>` with `<configuration>` and
/// `<games>`, each game a `title`, a `romSize` and `files` with the
/// `romCRC` of the cartridge image (its extension in an attribute).
pub fn parse_scene(doc: &roxmltree::Document) -> Result<Dat, String> {
    let root = doc.root_element();
    let mut dat = Dat::default();
    let Some(games) = root.children().find(|n| n.has_tag_name("games")) else {
        return Err("datNotDat".into());
    };
    if let Some(c) = root.children().find(|n| n.has_tag_name("configuration")) {
        let text = |tag: &str| {
            c.children()
                .find(|n| n.has_tag_name(tag))
                .and_then(|n| n.text())
                .unwrap_or_default()
                .trim()
                .to_string()
        };
        dat.name = text("datName");
        dat.version = text("datVersion");
        dat.description = text("system");
    }
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for g in games.children().filter(|n| n.has_tag_name("game")) {
        let text = |tag: &str| {
            g.children()
                .find(|n| n.has_tag_name(tag))
                .and_then(|n| n.text())
                .unwrap_or_default()
                .trim()
                .to_string()
        };
        let title = text("title");
        if title.is_empty() {
            continue;
        }
        let size: Option<u64> = text("romSize").parse().ok();
        let mut e = Entry {
            description: title.clone(),
            maker: text("publisher"),
            ..Entry::default()
        };
        // Two releases can share a title: the number tells them apart.
        let n = seen.entry(title.to_lowercase()).or_insert(0);
        *n += 1;
        e.name = if *n == 1 {
            title.clone()
        } else {
            format!("{title} ({})", text("releaseNumber"))
        };
        if let Some(files) = g.children().find(|n| n.has_tag_name("files")) {
            for f in files.children().filter(|n| n.has_tag_name("romCRC")) {
                let Some(crc) = f.text().and_then(crc_of) else {
                    dat.skipped += 1;
                    continue;
                };
                let ext = f.attribute("extension").unwrap_or_default();
                e.items.push(Item {
                    kind: Kind::Rom,
                    name: format!("{}{ext}", e.name),
                    size,
                    crc32: Some(crc),
                    ..Item::default()
                });
            }
        }
        if !e.items.is_empty() {
            dat.entries.push(e);
        }
    }
    Ok(dat)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_text_form_is_read() {
        let t = r#"clrmamepro (
	name "Made Up"
	description "Made Up System"
	version "v1"
	homepage "https://example.invalid"
)

game (
	name "Game 'A'"
	description "Game A"
	publisher "Acme"
	year 1999
	rom ( name "a.bin" size 4 crc B63CFBCD sha1 da39a3ee5e6b4b0d3255bfef95601890afd80709 )
	rom ( name "gone.bin" size 3 flags nodump )
)
game (
	name "Game B"
	cloneof "Game 'A'"
	rom ( name "b.bin" size 2 crc 00FF )
	rom ( name "nothing" )
)
"#;
        let d = parse(t).unwrap();
        assert_eq!((d.name.as_str(), d.version.as_str()), ("Made Up", "v1"));
        assert_eq!(d.url, "https://example.invalid");
        assert_eq!(d.entries.len(), 2);
        let a = &d.entries[0];
        assert_eq!(
            (a.name.as_str(), a.maker.as_str(), a.year.as_str()),
            ("Game 'A'", "Acme", "1999")
        );
        assert_eq!(a.items[0].crc32, Some(0xB63C_FBCD));
        assert!(a.items[0].sha1.is_some());
        assert_eq!(a.items[1].status, Status::NoDump);
        assert_eq!(d.entries[1].parent.as_deref(), Some("Game 'A'"));
        assert_eq!(d.skipped, 1);
    }

    #[test]
    fn the_dos_collection_form_has_file_lines_with_dates_and_plain_headers() {
        let t = "DOSCenter (\n\tName:Made Up Collection .dat\n\tVersion: 0.24+\n\tDate: Sunday, November 29, 2026@00:01\n)\ngame (\n\tname \"Tool (1990).zip\"\n\tfile ( name a.txt size 390 date 2014/12/06 13:35:22 crc 2B8F9C36 )\n\tfile ( name \"b c.exe\" size 5 date 1994/09/22 14:07:40 crc 00000005 )\n)\n";
        let d = parse(t).unwrap();
        assert_eq!(d.name, "Made Up Collection .dat");
        assert_eq!(d.version, "0.24+");
        assert_eq!(d.entries.len(), 1);
        assert_eq!(d.entries[0].name, "Tool (1990)");
        assert_eq!(d.entries[0].items.len(), 2);
        assert_eq!(d.entries[0].items[0].crc32, Some(0x2B8F_9C36));
        assert_eq!(d.entries[0].items[1].name, "b c.exe");
    }

    #[test]
    fn damaged_text_never_panics() {
        let t = "clrmamepro (\n\tname \"A\"\n)\ngame (\n\tname \"G\"\n\trom ( name \"a b\" size 4 crc 00FF date 2014/12/06 13:35:22 )\n)\n";
        let chars: Vec<char> = t.chars().collect();
        for cut in 0..=chars.len() {
            let prefix: String = chars[..cut].iter().collect();
            let _ = super::super::dat::parse(&prefix);
            let mut without = chars.clone();
            if cut < without.len() {
                without.remove(cut);
                let _ = super::super::dat::parse(&without.iter().collect::<String>());
            }
        }
    }

    #[test]
    fn the_scene_list_is_read() {
        let x = r#"<dat><configuration><datName>Scene Made Up</datName><datVersion>0001</datVersion><system>Handheld</system></configuration>
<games><game><releaseNumber>1</releaseNumber><title>Alpha</title><romSize>262144</romSize><publisher>Acme</publisher><files><romCRC extension=".gba">5BD0B123</romCRC></files></game>
<game><releaseNumber>2</releaseNumber><title>Alpha</title><romSize>1</romSize><files><romCRC extension=".gba">00000001</romCRC></files></game></games></dat>"#;
        let doc = roxmltree::Document::parse(x).unwrap();
        let d = parse_scene(&doc).unwrap();
        assert_eq!(d.name, "Scene Made Up");
        assert_eq!(d.entries.len(), 2);
        assert_eq!(d.entries[0].items[0].name, "Alpha.gba");
        assert_eq!(d.entries[0].items[0].size, Some(262_144));
        assert_eq!(d.entries[1].name, "Alpha (2)");
    }
}

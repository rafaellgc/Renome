//! Headers some ROM files carry that the preservation DATs do not count:
//! a few bytes in front of the cartridge's own data, put there by an
//! emulator's file format or by an old copier. A file with one has a size
//! and hashes the DAT does not know, but without it they are the DAT's.
//!
//! The rules below come from the public descriptions of those formats
//! (the signature or the size left over when the copier's block is
//! counted); the person can add more (`sig` and `size` lines). The
//! file's bytes are never changed: a file found through its header is
//! renamed as it is, and a rebuild writes the set with a copy of what
//! follows the header, as the DAT counts it.

/// The order of bytes a Nintendo 64 cartridge image may be in, other than
/// the big-endian one the DATs count (`80 37 12 40` at the start): a
/// copier's pairs swapped (`37 80 40 12`, `.v64`) or each word reversed
/// (`40 12 37 80`, `.n64`). Described in the emulators' public docs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Swap {
    Pairs,
    Words,
}

impl Swap {
    /// Which order a file is in, from its first bytes (`None`: the
    /// DATs' order, or not a Nintendo 64 image).
    pub fn of(head: &[u8]) -> Option<Swap> {
        match head.get(..4)? {
            [0x37, 0x80, 0x40, 0x12] => Some(Swap::Pairs),
            [0x40, 0x12, 0x37, 0x80] => Some(Swap::Words),
            _ => None,
        }
    }

    /// Puts whole words of `b` in the DATs' order (a swap is its own
    /// inverse); a part of a word at the end is left as it is.
    pub fn apply(self, b: &mut [u8]) {
        for w in b.as_chunks_mut::<4>().0 {
            match self {
                Swap::Pairs => {
                    w.swap(0, 1);
                    w.swap(2, 3);
                }
                Swap::Words => w.reverse(),
            }
        }
    }

    /// The extension the file keeps (a swapped image is not a `.z64`).
    pub fn extension(self) -> &'static str {
        match self {
            Swap::Pairs => "v64",
            Swap::Words => "n64",
        }
    }
}

/// How many bytes of a file's start [`header_len`] looks at.
pub const PEEK: usize = 128;

/// A rule the person adds for a system the built-in ones do not know.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Custom {
    /// The file starts with these bytes: the header is `len` long.
    Signature(Vec<u8>, usize),
    /// The size has this remainder when divided by the modulus: the
    /// header is `len` long.
    Size(u64, u64, usize),
}

/// The rules the person added to the built-in ones.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rules {
    list: Vec<Custom>,
    print: u64,
}

impl Rules {
    /// Parses the person's rules, one per line: `sig HEX LEN` (the file
    /// starts with the bytes) or `size MODULUS REMAINDER LEN` (its size
    /// leaves that remainder); `#` starts a comment. Error key:
    /// `romBadHeaderRule`.
    pub fn parse(text: &str) -> Result<Rules, String> {
        let list = parse_custom(text)?;
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for b in format!("{list:?}").bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
        Ok(Rules {
            print: if list.is_empty() { 0 } else { h },
            list,
        })
    }

    /// Tells which added rules these are (0: none), so what was kept
    /// under other ones is read again.
    pub fn fingerprint(&self) -> u64 {
        self.print
    }

    /// Whether a file of this size could start with a header after which
    /// what is left has a size `wanted` says (a cheap test, before any
    /// file is opened).
    pub fn may_have_header(&self, size: u64, wanted: &dyn Fn(u64) -> bool) -> bool {
        let custom = self.list.iter().map(|r| match r {
            Custom::Signature(_, n) | Custom::Size(_, _, n) => *n,
        });
        [16usize, 64, 128, 512]
            .into_iter()
            .chain(custom)
            .any(|n| (n as u64) < size && wanted(size - n as u64))
    }

    /// The header length of a file: the added rules first, then the
    /// built-in ones.
    pub fn header_len(&self, head: &[u8], size: u64) -> Option<usize> {
        self.list
            .iter()
            .find_map(|r| match r {
                Custom::Signature(sig, n) => head.starts_with(sig).then_some(*n),
                Custom::Size(m, rem, n) => (size % m == *rem && size > *n as u64).then_some(*n),
            })
            .or_else(|| header_len(head, size))
    }
}

/// Whether the text is a valid list of added rules.
pub fn validate(text: &str) -> Result<(), String> {
    parse_custom(text).map(|_| ())
}

/// Parses the person's rules, one per line: `sig HEX LEN` (the file
/// starts with the bytes) or `size MODULUS REMAINDER LEN` (its size leaves
/// that remainder); `#` starts a comment. Error key: `romBadHeaderRule`.
fn parse_custom(text: &str) -> Result<Vec<Custom>, String> {
    let bad = || "romBadHeaderRule".to_string();
    let mut v = Vec::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let w: Vec<&str> = line.split_whitespace().collect();
        let len = |s: &str| {
            s.parse::<usize>()
                .ok()
                .filter(|n| (1..=4096).contains(n))
                .ok_or_else(bad)
        };
        match w.as_slice() {
            ["sig", hex, n] => {
                let hex = hex.trim_start_matches("0x");
                if hex.is_empty() || hex.len() % 2 != 0 || hex.len() / 2 > PEEK {
                    return Err(bad());
                }
                let bytes = (0..hex.len() / 2)
                    .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16))
                    .collect::<Result<Vec<u8>, _>>()
                    .map_err(|_| bad())?;
                v.push(Custom::Signature(bytes, len(n)?));
            }
            ["size", m, r, n] => {
                let m: u64 = m.parse().map_err(|_| bad())?;
                let r: u64 = r.parse().map_err(|_| bad())?;
                if m == 0 || r >= m {
                    return Err(bad());
                }
                v.push(Custom::Size(m, r, len(n)?));
            }
            _ => return Err(bad()),
        }
    }
    Ok(v)
}

/// The length of the header a file starts with, from its first bytes and
/// its whole size; `None` when it has none the rules know.
pub fn header_len(head: &[u8], size: u64) -> Option<usize> {
    let starts = |sig: &[u8]| head.starts_with(sig);
    // iNES / NES 2.0, and the Famicom disk image: 16 bytes.
    if starts(b"NES\x1a") || starts(b"FDS\x1a") {
        return Some(16);
    }
    // Atari 7800: a version byte, then the name, 128 bytes.
    if head.len() > 10 && head[0] == 1 && &head[1..10] == b"ATARI7800" {
        return Some(128);
    }
    // Atari Lynx: 64 bytes.
    if starts(b"LYNX") {
        return Some(64);
    }
    // Copier headers: a block of 512 bytes in front of data that is a whole
    // number of kilobytes (the Super Nintendo's) or of 8 KiB (the
    // PC Engine's).
    if size > 512 && (size % 1024 == 512 || size % 8192 == 512) {
        return Some(512);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures_and_leftover_sizes_are_headers() {
        assert_eq!(header_len(b"NES\x1a\x02\x01", 40_976), Some(16));
        assert_eq!(header_len(b"FDS\x1a", 65_516), Some(16));
        let mut a = vec![1u8];
        a.extend_from_slice(b"ATARI7800");
        a.extend_from_slice(&[0; 20]);
        assert_eq!(header_len(&a, 32_896), Some(128));
        assert_eq!(header_len(b"LYNX", 131_136), Some(64));
        assert_eq!(header_len(&[0; 16], 524_800), Some(512));
        assert_eq!(header_len(&[0; 16], 8_704), Some(512));
        assert_eq!(header_len(&[0; 16], 524_288), None);
        assert_eq!(header_len(&[0; 16], 512), None);
        assert_eq!(header_len(b"", 0), None);
    }

    #[test]
    fn swapped_images_are_told_and_put_right() {
        assert_eq!(Swap::of(&[0x37, 0x80, 0x40, 0x12, 0]), Some(Swap::Pairs));
        assert_eq!(Swap::of(&[0x40, 0x12, 0x37, 0x80]), Some(Swap::Words));
        assert_eq!(Swap::of(&[0x80, 0x37, 0x12, 0x40]), None);
        let mut v = [0x37, 0x80, 0x40, 0x12, 9];
        Swap::Pairs.apply(&mut v);
        assert_eq!(v, [0x80, 0x37, 0x12, 0x40, 9]);
        let mut n = [0x40, 0x12, 0x37, 0x80];
        Swap::Words.apply(&mut n);
        assert_eq!(n, [0x80, 0x37, 0x12, 0x40]);
    }

    #[test]
    fn added_rules_are_read_and_wrong_ones_refused() {
        let v = parse_custom("# a note\nsig 5445535421 32\nsize 4096 100 100\n").unwrap();
        assert_eq!(
            v,
            [
                Custom::Signature(b"TEST!".to_vec(), 32),
                Custom::Size(4096, 100, 100)
            ]
        );
        for bad in [
            "sig 5 32",
            "sig zz 4",
            "size 0 0 4",
            "size 8 9 4",
            "nope",
            "sig 41 0",
        ] {
            assert_eq!(
                parse_custom(bad),
                Err("romBadHeaderRule".to_string()),
                "{bad}"
            );
        }
    }
}

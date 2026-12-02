//! Headers some ROM files carry that the preservation DATs do not count:
//! a few bytes in front of the cartridge's own data, put there by an
//! emulator's file format or by an old copier. A file with one has a size
//! and hashes the DAT does not know, but without it they are the DAT's.
//!
//! The rules below come from the public descriptions of those formats
//! (the signature or the size left over when the copier's block is
//! counted). The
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

/// What a ROM found through another form of the DAT's file needs to be
/// that file: the header left off, the bytes put in the DATs' order, the
/// end given back to a trimmed ROM. `size` and `crc32` are the DAT's file
/// (what is written is checked against them).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Fix {
    pub skip: usize,
    pub swap: Option<Swap>,
    /// The byte a trimmed ROM is filled with, and the size it is filled
    /// up to.
    pub pad: Option<(u8, u64)>,
    pub size: u64,
    pub crc32: u32,
}

/// Whether a DAT is the "headerless" one of a group that publishes the
/// same console with and without headers (it says so in its name or its
/// description): only then is a header the person's file has taken off
/// when it is named for the DAT. Most DATs count files without the header
/// although emulators want it there (NES, Atari 7800, Lynx), so a header
/// is kept for any other DAT.
pub fn headerless_dat(name: &str, description: &str) -> bool {
    let says = |s: &str| s.to_lowercase().contains("headerless");
    says(name) || says(description)
}

/// How many bytes of a file's start [`header_len`] looks at.
pub const PEEK: usize = 128;

/// Whether a file of this size could start with a header after which
/// what is left has a size `wanted` says (a cheap test, before any file
/// is opened).
pub fn may_have_header(size: u64, wanted: &dyn Fn(u64) -> bool) -> bool {
    [16u64, 64, 128, 512]
        .into_iter()
        .any(|n| n < size && wanted(size - n))
}

/// The length of the header a file starts with, from its first bytes and
/// its whole size; `None` when it has none the rules know.
pub fn header_len(head: &[u8], size: u64) -> Option<usize> {
    let starts = |sig: &[u8]| head.starts_with(sig);
    // iNES / NES 2.0, and the Famicom disk image: 16 bytes.
    if starts(b"NES\x1a") || starts(b"FDS\x1a") {
        return Some(16);
    }
    // Atari 7800: 128 bytes, told by the name after the version byte (any
    // version: the later ones keep the layout) or by the text that ends the
    // header.
    if head.get(1..10) == Some(b"ATARI7800")
        || head.get(100..128) == Some(b"ACTUAL CART DATA STARTS HERE")
    {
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
        let mut v4 = vec![4u8];
        v4.extend_from_slice(b"ATARI7800");
        assert_eq!(header_len(&v4, 32_896), Some(128));
        let mut end = vec![0u8; 100];
        end.extend_from_slice(b"ACTUAL CART DATA STARTS HERE");
        assert_eq!(header_len(&end, 32_896), Some(128));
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
}

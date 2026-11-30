//! Headers some ROM files carry that the preservation DATs do not count:
//! a few bytes in front of the cartridge's own data, put there by an
//! emulator's file format or by an old copier. A file with one has a size
//! and hashes the DAT does not know, but without it they are the DAT's.
//!
//! The rules below come from the public descriptions of those formats
//! (the signature or the size left over when the copier's block is
//! counted). Only identification uses them: the file's bytes are never
//! changed, and a file found through its header is renamed as it is.

/// How many bytes of a file's start [`header_len`] looks at.
pub const PEEK: usize = 128;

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
}

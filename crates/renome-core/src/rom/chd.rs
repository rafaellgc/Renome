//! The header of a CHD disk image: it holds the hashes the DATs list for
//! the image, so a file is identified from its first bytes without
//! reading (or unpacking) the gigabytes behind them.
//!
//! The layouts are those of the format's public description, for versions
//! 3, 4 and 5 (all numbers big-endian). Older versions are told as not
//! supported; the content is never read here.

use std::fs::File;
use std::io::Read;
use std::path::Path;

const TAG: &[u8; 8] = b"MComprHD";

/// What the header says an image is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    pub version: u32,
    /// The hash the DATs list (data and metadata together from version 4;
    /// the data's alone in version 3).
    pub sha1: [u8; 20],
    /// Version 3 also has an MD5 of the data.
    pub md5: Option<[u8; 16]>,
    /// The image this one is a child of, when it has a parent.
    pub parent_sha1: Option<[u8; 20]>,
}

/// Why a file is not read as a CHD.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// Not a CHD at all (or cut short).
    NotChd,
    /// A CHD of a version this reader does not know.
    Unsupported(u32),
}

fn be32(b: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn array<const N: usize>(b: &[u8], at: usize) -> [u8; N] {
    let mut a = [0u8; N];
    a.copy_from_slice(&b[at..at + N]);
    a
}

fn nonzero<const N: usize>(a: [u8; N]) -> Option<[u8; N]> {
    a.iter().any(|b| *b != 0).then_some(a)
}

/// Reads the header from the bytes a file starts with.
pub fn parse(head: &[u8]) -> Result<Info, Fault> {
    if head.len() < 16 || &head[..8] != TAG {
        return Err(Fault::NotChd);
    }
    let (len, version) = (be32(head, 8) as usize, be32(head, 12));
    let need = match version {
        3 => 120,
        4 => 108,
        5 => 124,
        v => return Err(Fault::Unsupported(v)),
    };
    if len != need || head.len() < need {
        return Err(Fault::NotChd);
    }
    Ok(match version {
        3 => Info {
            version,
            md5: nonzero(array::<16>(head, 44)),
            sha1: array(head, 80),
            parent_sha1: nonzero(array::<20>(head, 100)),
        },
        4 => Info {
            version,
            md5: None,
            sha1: array(head, 48),
            parent_sha1: nonzero(array::<20>(head, 68)),
        },
        _ => Info {
            version,
            md5: None,
            sha1: array(head, 84),
            parent_sha1: nonzero(array::<20>(head, 104)),
        },
    })
}

/// The header of the CHD at `path`.
pub fn read(path: &Path) -> Result<Info, Fault> {
    let mut head = Vec::with_capacity(128);
    File::open(path)
        .and_then(|f| f.take(128).read_to_end(&mut head))
        .map_err(|_| Fault::NotChd)?;
    parse(&head)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(version: u32, len: u32) -> Vec<u8> {
        let mut h = vec![0u8; len as usize];
        h[..8].copy_from_slice(TAG);
        h[8..12].copy_from_slice(&len.to_be_bytes());
        h[12..16].copy_from_slice(&version.to_be_bytes());
        h
    }

    #[test]
    fn each_version_gives_its_hash() {
        let mut v5 = header(5, 124);
        v5[84..104].copy_from_slice(&[5; 20]);
        v5[104..124].copy_from_slice(&[6; 20]);
        let i = parse(&v5).unwrap();
        assert_eq!(
            (i.version, i.sha1, i.parent_sha1),
            (5, [5; 20], Some([6; 20]))
        );
        let mut v4 = header(4, 108);
        v4[48..68].copy_from_slice(&[4; 20]);
        assert_eq!(parse(&v4).unwrap().sha1, [4; 20]);
        assert_eq!(parse(&v4).unwrap().parent_sha1, None);
        let mut v3 = header(3, 120);
        v3[80..100].copy_from_slice(&[3; 20]);
        v3[44..60].copy_from_slice(&[9; 16]);
        let i = parse(&v3).unwrap();
        assert_eq!((i.sha1, i.md5), ([3; 20], Some([9; 16])));
    }

    #[test]
    fn what_is_not_a_chd_or_is_old_is_told() {
        assert_eq!(parse(b"nope"), Err(Fault::NotChd));
        assert_eq!(parse(&header(2, 80)), Err(Fault::Unsupported(2)));
        assert_eq!(parse(&header(5, 100)), Err(Fault::NotChd));
        assert_eq!(parse(&header(5, 124)[..60]), Err(Fault::NotChd));
    }
}

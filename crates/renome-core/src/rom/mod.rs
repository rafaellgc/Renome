//! ROMs and disc images: files identified by size and hash against the
//! DAT files a user brings, then named for what they are and reported on.
//! The window and the command line use this and nothing else (SPEC §2.7).

pub mod dat;
pub mod hash;
pub mod scan;

pub use dat::{Dat, Entry, Item, Kind, Loaded, Status, load};
pub use hash::{Container, HashStore, Hashes};
pub use scan::{
    Checks, DatReport, Dest, EntryReport, Hint, ItemReport, Left, Mode, Options, Place, Report,
    State, Totals, Unknown, Verdict, check_template, scan,
};

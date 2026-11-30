//! ROMs and disc images: files identified by size and hash against the
//! DAT files a user brings, then named for what they are and reported on.
//! The window and the command line use this and nothing else (SPEC §2.7).

pub mod dat;
pub mod export;
pub mod hash;
pub mod pack;
pub mod rule;
pub mod scan;

pub use dat::{Dat, DatFile, Entry, Item, Kind, Loaded, Status, inspect, load};
pub use export::{
    Cap, DatSummary, Format, GamesPage, Group, GroupFile, Groups, LABELS, ListKind, ListPage,
    Overview, PAGE_MAX, Show, export, export_capped, export_to,
};
pub use hash::{Container, HashStore, Hashes};
pub use pack::{Member, Packed, Source};
pub use rule::{folder_name, options_of, scan_files, trim_memory};
pub use scan::{
    DatReport, Dest, EntryReport, Expected, Fate, FileResult, Hint, ItemReport, Left, Options,
    Place, Report, State, Totals, Unknown, Verdict, Want, check_template, scan,
};

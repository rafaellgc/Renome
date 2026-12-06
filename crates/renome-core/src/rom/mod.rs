//! ROMs and disc images: files identified by size and hash against the
//! DAT files a user brings, then named for what they are and reported on.
//! The window and the command line use this and nothing else (SPEC §2.7).

pub mod adjust;
pub mod chd;
pub mod chdtool;
pub mod convert;
pub mod dat;
pub mod datmake;
pub mod dattext;
pub mod djw;
pub mod export;
pub mod filter;
pub mod fixsum;
pub mod hash;
pub mod headers;
pub mod inarchive;
pub mod library;
pub mod naming;
pub mod nesdb;
pub mod pack;
pub mod patch;
pub mod playlist;
pub mod quarantine;
pub mod rartool;
pub mod rebuild;
pub mod rule;
pub mod scan;
pub mod select;
pub mod sheets;
pub mod store;
pub mod vcdiff;

pub use dat::{Dat, DatFile, Entry, Item, Kind, Loaded, Status, inspect, load};
pub use datmake::{
    Changed, Diff, FolderOptions, Mode, diff, fixdats, from_folder, from_picks, write_fixdats,
};
pub use export::{
    Cap, DatSummary, Format, GamesPage, Group, GroupFile, Groups, LABELS, ListKind, ListPage,
    Overview, PAGE_MAX, Show, export, export_capped, export_to,
};
pub use filter::Filter;
pub use hash::{Container, HashStore, Hashes};
pub use pack::{Member, Packed, Source};
pub use rule::{
    arrangement_of, dats_of, fixdats_for, folder_name, options_of, scan_files, scan_files_with,
    sheets_summary, trim_memory,
};
pub use scan::{
    DatReport, Dest, EntryReport, Expected, Fate, FileResult, Hint, ItemReport, Left, Lot, Options,
    Place, Report, SetIssue, SetState, SheetFill, State, Tally, Totals, Unknown, Verdict, Want,
    check_folders, check_template, folder_levels, scan,
};

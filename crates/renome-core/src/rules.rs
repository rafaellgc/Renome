//! Renaming rules. Each [`Step`] is a rule that can be turned on or off;
//! the [`Pipeline`] compiles the list and applies the rules in order.

use std::borrow::Cow;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use chrono::format::{Item, StrftimeItems};
use chrono::{DateTime, Local, NaiveDateTime, TimeZone};
use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;

use crate::books::{self, BookMatch};
use crate::comics;
use crate::files::{FileEntry, join_name, split_name};
use crate::music::{self, AudioTags};
use crate::text;
use crate::tmdb::{self, MovieMatch};
use crate::tv::{self, EpisodeMatch};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    #[serde(default = "yes")]
    pub enabled: bool,
    pub rule: Rule,
    /// Only the files whose names this filter takes (as the list's
    /// filter: `srt`, `*.mkv`, `-trailer`); empty: all.
    #[serde(default)]
    pub only: String,
}

fn yes() -> bool {
    true
}

fn page_size() -> u32 {
    2400
}

/// Part of the name a text rule acts on.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Target {
    #[default]
    Name,
    Ext,
    Full,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CaseMode {
    Lower,
    Upper,
    Sentence,
    Title,
    TitleSmart,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum InsertSource {
    Text,
    Now,
    Modified,
    /// Date the photo was taken (EXIF).
    Taken,
    /// Name of the folder the file is in.
    Folder,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Anchor {
    Start,
    End,
    /// Position N counted from the start (1 = before the first character).
    Index,
    /// Position N counted from the end (0 = after the last character).
    FromEnd,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Bound {
    Start,
    End,
    Position,
    Text,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ExtMode {
    Set,
    Lower,
    Upper,
    Remove,
    /// The one the content calls for (a `.jpg` that is a PNG becomes
    /// `.png`); a fitting one, or content not told, stays.
    Content,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[allow(clippy::large_enum_variant)]
pub enum Rule {
    Replace {
        find: String,
        replace: String,
        #[serde(default)]
        case_sensitive: bool,
        #[serde(default)]
        first_only: bool,
        #[serde(default)]
        target: Target,
    },
    Regex {
        pattern: String,
        replace: String,
        #[serde(default)]
        case_sensitive: bool,
        #[serde(default)]
        first_only: bool,
        #[serde(default)]
        target: Target,
    },
    Case {
        mode: CaseMode,
        #[serde(default)]
        target: Target,
        /// Words (in any case) that stay as they were in the name, whatever
        /// the mode (`swat` keeps `SWAT`).
        #[serde(default)]
        #[serde(rename = "keepWords", alias = "keep")]
        keep: String,
    },
    Insert {
        source: InsertSource,
        #[serde(default)]
        text: String,
        /// strftime format for dates (`%Y-%m-%d`).
        #[serde(default)]
        date_format: String,
        /// For `Taken`: files without that date use the modification date.
        #[serde(default)]
        fallback: bool,
        at: Anchor,
        #[serde(default)]
        position: usize,
    },
    Number {
        /// Template with `{n}`, `{name}` and `{folder}` (or the Portuguese
        /// and Spanish names: `{nome}`, `{nombre}`, `{pasta}`, `{carpeta}`).
        template: String,
        start: i64,
        step: i64,
        digits: usize,
        /// Restarts the numbering in each folder.
        #[serde(default)]
        per_folder: bool,
        /// Files of one name with other extensions (`a.mkv`, `a.srt`)
        /// count as one.
        #[serde(default)]
        pairs: bool,
    },
    Remove {
        #[serde(default)]
        all_spaces: bool,
        #[serde(default)]
        extra_spaces: bool,
        #[serde(default)]
        accents: bool,
        #[serde(default)]
        digits: bool,
        #[serde(default)]
        chars: String,
        /// A track number at the start (`01 - `, `01. `, `1-05 `).
        #[serde(default)]
        leading_number: bool,
        /// Cut to this many characters (0: no limit).
        #[serde(default)]
        max_length: usize,
        #[serde(default)]
        target: Target,
    },
    /// Characters turned into others.
    Convert {
        /// Accents broken by a wrong encoding (`SÃ£o` → `São`).
        #[serde(default)]
        mojibake: bool,
        /// Cyrillic and Greek in Latin letters (`Кино` → `Kino`).
        #[serde(default)]
        #[serde(rename = "transliterate", alias = "latin")]
        latin: bool,
        /// A name any server takes, with this between words (`-`, `_`);
        /// empty: off.
        #[serde(default)]
        #[serde(rename = "webSafe", alias = "web")]
        web: String,
        /// Words written together apart (`DougCantDance` → `Doug Cant Dance`).
        #[serde(default)]
        split_words: bool,
        #[serde(default)]
        target: Target,
    },
    RemoveRange {
        from: Bound,
        #[serde(default)]
        from_position: usize,
        #[serde(default)]
        from_text: String,
        to: Bound,
        #[serde(default)]
        to_position: usize,
        #[serde(default)]
        to_text: String,
        /// When the bounds are text, also removes the delimiters.
        #[serde(default)]
        inclusive: bool,
    },
    CharAt {
        position: usize,
        #[serde(default)]
        from_end: bool,
        /// Only changes it if the current character is this one (empty = any).
        #[serde(default)]
        only_if: String,
        /// Whether `only_if` must match case.
        #[serde(default)]
        case_sensitive: bool,
        /// Replacement; empty deletes the character.
        #[serde(default)]
        replace: String,
    },
    Extension {
        mode: ExtMode,
        #[serde(default)]
        value: String,
    },
    /// Splits the name into parts at `separator` and rebuilds it from
    /// `order`, where numbers refer to parts (1-based) and everything else
    /// is kept as text: `1 - 3 - 2`.
    Rearrange {
        separator: String,
        order: String,
        #[serde(default)]
        target: Target,
    },
    /// New names typed or pasted, one per line, in the list's order. The
    /// extension stays.
    List {
        names: String,
        /// Files of one name with other extensions count as one.
        #[serde(default)]
        pairs: bool,
    },
    /// Names the file after the movie chosen for it on TMDB (files without
    /// one are left alone). The search itself happens outside the rules.
    Movie {
        /// `{title}`, `{original}`, `{year}`, `{id}` (or `{título}`, `{ano}`…).
        template: String,
        /// What `:` in titles becomes.
        #[serde(default = "colon")]
        #[serde(rename = "colonAs", alias = "colon")]
        colon: String,
        /// Write `.nfo` and poster next to renamed videos.
        #[serde(default)]
        #[serde(rename = "nfo", alias = "sidecar")]
        sidecar: bool,
        /// Also the backdrop image and the title logo.
        #[serde(default)]
        #[serde(rename = "backdrop", alias = "fanart")]
        fanart: bool,
        /// Moves each file into a folder with the new name.
        #[serde(default)]
        folder: bool,
        /// Lists the released movies missing from the collections the
        /// files are in (used by the app, not here).
        #[serde(default = "yes")]
        missing: bool,
        /// Downloads subtitles in `sub_langs` along with the rename (used
        /// by the app, not here).
        #[serde(default)]
        subtitles: bool,
        /// Their languages, in order: `pt-BR, en`.
        #[serde(default)]
        sub_langs: String,
        /// Title, date and cover written inside MKV and MP4 videos (by
        /// the app).
        #[serde(default)]
        video_tags: bool,
    },
    /// Names each file after the episode chosen for it on TMDB (files
    /// without one are left alone). The search happens outside the rules.
    Series {
        /// `{show}`, `{year}`, `{season}`, `{episode}`, `{title}`…
        template: String,
        #[serde(default = "colon")]
        #[serde(rename = "colonAs", alias = "colon")]
        colon: String,
        /// The show to look for, as typed (used by the app, not here).
        #[serde(default)]
        show: String,
        /// Moves each file into `<show folder>/Season NN`.
        #[serde(default)]
        folders: bool,
        /// Name of the show's folder, with the same keys as `template`.
        #[serde(default = "show_folder")]
        folder_template: String,
        /// Write `.nfo` files and images (used by the app, not here).
        #[serde(default)]
        #[serde(rename = "nfo", alias = "sidecar")]
        sidecar: bool,
        /// Also backdrop and logo (used by the app, not here).
        #[serde(default)]
        #[serde(rename = "backdrop", alias = "fanart")]
        fanart: bool,
        /// Lists the aired episodes missing from the seasons the files
        /// cover (used by the app, not here).
        #[serde(default = "yes")]
        missing: bool,
        /// Downloads subtitles in `sub_langs` along with the rename (used
        /// by the app, not here).
        #[serde(default)]
        subtitles: bool,
        /// Their languages, in order: `pt-BR, en`.
        #[serde(default)]
        sub_langs: String,
        /// Title, date and cover written inside MKV and MP4 videos (by
        /// the app).
        #[serde(default)]
        video_tags: bool,
    },
    /// Names songs after their tags; files without them are left alone.
    Music {
        /// `{track}`, `{title}`, `{artist}`, `{album}`…
        template: String,
        #[serde(default = "colon")]
        #[serde(rename = "colonAs", alias = "colon")]
        colon: String,
        /// `1-01` on albums with more than one disc.
        #[serde(default = "yes")]
        disc_prefix: bool,
        /// Missing tags come from the file name and its folder.
        #[serde(default)]
        from_name: bool,
        /// Moves each song into folders made from `folder_template`.
        #[serde(default)]
        folders: bool,
        /// Folder levels separated by `/`.
        #[serde(default = "music_folder")]
        folder_template: String,
        /// Save the album's cover from MusicBrainz (used by the app).
        #[serde(default)]
        cover: bool,
        /// Write a playlist for each album (used by the app).
        #[serde(default)]
        playlist: bool,
        /// Identify songs by their sound on AcoustID (used by the app).
        #[serde(default = "yes")]
        #[serde(rename = "identifyBySound", alias = "listen")]
        listen: bool,
        /// Write the release's details into the songs' tags (used by the app).
        #[serde(default)]
        write_tags: bool,
        /// With `write_tags`, the front cover too, in place of the pictures
        /// the songs have.
        #[serde(default = "yes")]
        embed_cover: bool,
        /// The embedded cover's size in pixels: 1200, 500 or 250, the
        /// sizes the Cover Art Archive has (used by the app).
        #[serde(default = "cover_size")]
        cover_size: u32,
        /// With `write_tags`, the songs' other tags go (site names, ripper
        /// notes), but for lyrics, loudness and the like.
        #[serde(default = "yes")]
        clean_tags: bool,
        /// Lists the tracks missing from the albums with a release (used
        /// by the app).
        #[serde(default = "yes")]
        missing: bool,
    },
    /// Names each book after the one chosen for it on Open Library (files
    /// without one are left alone). The search happens outside the rules.
    Book {
        /// `{author}`, `{title}`, `{year}`, `{series}`, `{volume}`…
        template: String,
        #[serde(default = "colon")]
        #[serde(rename = "colonAs", alias = "colon")]
        colon: String,
        /// Moves each book into folders made from `folder_template`.
        #[serde(default)]
        folders: bool,
        /// Folder levels separated by `/`, with the same keys as `template`.
        #[serde(default = "book_folder")]
        folder_template: String,
        /// Save the cover next to the book (used by the app).
        #[serde(default)]
        cover: bool,
        /// Write a `metadata.opf` file (used by the app).
        #[serde(default)]
        #[serde(rename = "metadataOpf", alias = "opf")]
        opf: bool,
        /// Lists the volumes missing between a series' books (used by the
        /// app).
        #[serde(default = "yes")]
        missing: bool,
        /// Converts the books (and Word, OpenDocument, text and HTML
        /// documents) to this format: `epub`, `kepub`, `azw3`, `fb2`, `pdf`, `txt`, `md`,
        /// `docx` or `odt`;
        /// empty: no conversion. They are named with its extension here;
        /// the app converts them after renaming (see [`crate::bookconv`]).
        #[serde(default)]
        convert_to: String,
        /// Audiobooks (their audio files, grouped in books) too.
        #[serde(default = "yes")]
        audiobooks: bool,
    },
    /// Names comics after their series and number: the issue chosen on
    /// Comic Vine, else what the file's `ComicInfo.xml` and name say. Files
    /// with neither are left alone.
    Comic {
        /// `{series}`, `{number}`, `{volume}`, `{chapter}`, `{year}`…
        template: String,
        #[serde(default = "colon")]
        #[serde(rename = "colonAs", alias = "colon")]
        colon: String,
        /// The series to look for, as typed (used by the app, not here).
        #[serde(default)]
        series: String,
        /// Where to look it up: `gcd`, `comicvine` or `mangadex` (used by
        /// the app, not here).
        #[serde(default = "comic_source")]
        source: String,
        /// Moves each comic into folders made from `folder_template`.
        #[serde(default)]
        folders: bool,
        /// Folder levels separated by `/`, with the same keys as `template`.
        #[serde(default = "comic_folder")]
        folder_template: String,
        /// The series is the name of the folder each file is in.
        #[serde(default)]
        #[serde(rename = "seriesByFolder", alias = "byFolder")]
        by_folder: bool,
        /// Lists the issues missing from the series the files are from
        /// (used by the app, not here).
        #[serde(default = "yes")]
        missing: bool,
        /// CBR, CB7 and CBT files (and `.cbz` files that are not zips) and
        /// PDFs are named `.cbz`: the app then converts them (see
        /// [`crate::convert`]).
        #[serde(default)]
        convert: bool,
        /// PDF pages that are not just a picture are drawn; else such PDFs
        /// are not converted.
        #[serde(default = "yes")]
        #[serde(rename = "drawPdfPages", alias = "drawPages")]
        draw_pages: bool,
        /// The long side, in pixels, of a drawn page with no picture (used
        /// by the app).
        #[serde(default = "page_size")]
        page_size: u32,
        /// The `ComicInfo.xml` CBZ files already have is cleared: written
        /// again with only what the app writes (with `writeInfo`), or
        /// taken out (without it). Done by the app; marks such files.
        #[serde(default)]
        clean_info: bool,
        /// Comics made into an e-book for readers: `epub`, `kepub`, `azw3`,
        /// `cbz` or `pdf` (named so here; the app converts them, see
        /// [`crate::comicbook`]).
        #[serde(default)]
        ebook: String,
        /// The reader the pages are fit to.
        #[serde(default)]
        device: crate::comicbook::Device,
        /// Empty margins cut away.
        #[serde(default)]
        crop: bool,
        /// Double pages split in two.
        #[serde(default)]
        split: bool,
        /// A CBZ whose pictures are made smaller (longer side, quality
        /// and format are the app's options, see [`crate::comicbook`]).
        #[serde(default)]
        reduce: bool,
        /// With `convert`: the pages are renumbered (`001`, `002`…), the
        /// pictures left as they are.
        #[serde(default)]
        renumber: bool,
        /// A CBR renumbered or made smaller stays a CBR (written with the
        /// user's RAR program; without one it becomes a CBZ).
        #[serde(default)]
        keep_cbr: bool,
    },
    /// Names photos and videos by when they were taken (see
    /// [`crate::photos`]); files without a date are left alone.
    Photo {
        /// `{year}`, `{month}`, `{day}`, `{hour}`, `{minute}`, `{second}`,
        /// `{camera}`, `{width}`, `{height}`, `{name}`…
        template: String,
        /// The date in the name, for files without one inside.
        #[serde(default = "yes")]
        from_name: bool,
        /// Then the file's change date.
        #[serde(default)]
        modified: bool,
        /// Hours added to the camera's time.
        #[serde(default)]
        shift_hours: i32,
        /// Moves each file into folders made from `folder_template`.
        #[serde(default)]
        folders: bool,
        /// Folder levels separated by `/`.
        #[serde(default = "photo_folder")]
        folder_template: String,
        /// Sets the renamed files' change date to when they were taken
        /// (used by the app).
        #[serde(default)]
        set_modified: bool,
    },
    /// Names ROMs and disc images by what they are: each file is
    /// identified by its size and hash in the DAT files and takes the
    /// name the DAT gives it (see [`crate::rom`]); files no DAT knows are
    /// left alone. The app reads the files; this rule only names.
    Rom {
        /// The DAT files (or folders of them), one path per line.
        #[serde(default)]
        dats: String,
        /// A loose file's name, from the DAT's fields (`{game}`, `{file}`…).
        #[serde(default = "rom_loose")]
        loose_name: String,
        /// The name of an archive that holds a whole game.
        #[serde(default = "rom_archive")]
        archive_name: String,
        /// Names (with `*` and `?`) of files that do not belong, one per
        /// line.
        #[serde(default)]
        ignore: String,
        /// Only files with these extensions, separated by commas (empty:
        /// all).
        #[serde(default)]
        extensions: String,
        /// Each file goes into a folder named for its DAT.
        #[serde(default)]
        by_dat: bool,
        /// Instead of the DAT's folder: the folders this pattern says, apart
        /// by `/` (`{region}/{letter}`; fields `{system}` `{game}`
        /// `{title}` `{letter}` `{region}` `{languages}`).
        #[serde(default)]
        folders: String,
        /// Everything is read again, not trusting what was kept.
        #[serde(default)]
        fresh: bool,
        /// Each game whole is made into one zip (the app does it after the
        /// renames; the files go into it, and the undo takes them out).
        #[serde(default)]
        pack: bool,
        /// The format each game is packed in, and the archives of the list
        /// are converted to: `zip`, `zipZstd`, `sevenZ` or `folders`.
        #[serde(default = "rom_pack_as")]
        pack_as: String,
        /// A rewritten archive's original is kept: left at the source when
        /// the new one goes elsewhere, in `_replaced` when it is rewritten
        /// in place. Off: deleted once the new one is checked.
        #[serde(default = "yes")]
        backup: bool,
        /// A loose ROM found trimmed is written whole (filled up to the
        /// DAT's size) as it is named.
        #[serde(default = "yes")]
        untrim: bool,
        /// A loose Nintendo 64 image in another order of bytes (`.v64`,
        /// `.n64`) is written in the DATs' order (`.z64`) as it is named.
        #[serde(default)]
        unswap: bool,
        /// A loose ROM's header is taken off as it is named, for a DAT that
        /// says it is headerless.
        #[serde(default = "yes")]
        unheader: bool,
        /// How the sets of games that share files are kept, for the exam by
        /// set: `split`, `merged`, `nonMerged`, `standalone` (empty: the
        /// exam is by file, not by set).
        #[serde(default)]
        arrangement: String,
        /// The report lists the files the DAT says nobody has dumped (they
        /// are never counted as missing either way).
        #[serde(default)]
        show_nodump: bool,
        /// Where the track sheets (`.cue`, `.gdi`) are kept, one path per
        /// line: a game that lacks only a sheet the DAT lists gets the one
        /// that is exactly it, as it is named.
        #[serde(default)]
        sheets: String,
        /// Instead of the trash, what the rule discards (files no DAT knows,
        /// copies, versions outside the selection) is moved to
        /// `unknown_dir` (a quarantine; undone from the History).
        #[serde(default)]
        unknown_quarantine: bool,
        /// The quarantine folder for the unknown files.
        #[serde(default)]
        unknown_dir: String,
        /// Which games are looked at: one term per line (text, `/regex/`,
        /// `region:Europe`, a leading `-` leaves out); see
        /// [`crate::rom::Filter`]. Empty: all.
        #[serde(default)]
        filter: String,
        /// Spare the computer: files are read one at a time, at a lower
        /// priority (slower, and the computer stays free for other uses).
        #[serde(default)]
        gentle: bool,
        /// One game per family (only for DATs that say which games are
        /// versions of one another); see [`crate::rom::select`].
        #[serde(default)]
        one_game: bool,
        /// The regions in the order liked, one per line (as the DAT
        /// writes them).
        #[serde(default)]
        regions: String,
        /// Families with versions only of regions not in the list are
        /// taken too, after every other.
        #[serde(default)]
        outside_regions: bool,
        /// The only regions wanted, one per line (empty: all). A game whose
        /// name shows regions, none of them in the list, is outside the
        /// selection for any DAT; one with at least one of them stays.
        #[serde(default)]
        only_regions: String,
        /// The language codes wanted, in the order liked, one per line
        /// (empty: all). Games in none of them are outside the selection
        /// for any DAT; with one game per family, the order is a criterion.
        #[serde(default)]
        languages: String,
        /// Kinds of version left out, `kind=never` one per line (`yes`, and
        /// `fallback` of earlier rules: kept); for any DAT.
        #[serde(default)]
        kinds: String,
        /// The criteria's order, words separated by commas (empty: the
        /// default order).
        #[serde(default)]
        criteria: String,
    },
    /// Subtitle tools (see [`crate::subtext`], [`crate::mkvsubs`]): other
    /// text formats named `.srt` (the app then makes them SubRip); the
    /// rest (encoding, cleaning, times, tracks taken out of videos) is
    /// done by the app after the rename. Names are not changed otherwise.
    Subtitle {
        #[serde(default)]
        to_srt: bool,
        #[serde(default = "yes")]
        utf8: bool,
        #[serde(default)]
        ads: bool,
        #[serde(default)]
        hearing: bool,
        /// Milliseconds added to every time.
        #[serde(default)]
        shift_ms: i64,
        /// Frame rates to retime from and to (0: not).
        #[serde(default)]
        fps_from: f64,
        #[serde(default)]
        fps_to: f64,
        /// Text tracks of Matroska videos written beside them.
        #[serde(default)]
        extract: bool,
        /// The languages taken out (`pt-BR, en`; empty: all).
        #[serde(default)]
        extract_langs: String,
    },
}

fn rom_pack_as() -> String {
    "zip".into()
}

fn rom_loose() -> String {
    "{file}".into()
}

fn rom_archive() -> String {
    "{game}".into()
}

fn photo_folder() -> String {
    "{year}/{year}-{month}".into()
}

fn cover_size() -> u32 {
    1200
}

fn colon() -> String {
    " - ".into()
}

fn comic_source() -> String {
    "gcd".into()
}

fn comic_folder() -> String {
    "{series} ({series year})".into()
}

fn book_folder() -> String {
    "{author}/{title}".into()
}

fn music_folder() -> String {
    "{album artist}/{album} ({year})".into()
}

/// A song's tags for the music rule: `None` for other files and songs
/// without a title (even from the name, with `from_name`).
pub fn song_tags(file: &FileEntry, from_name: bool) -> Option<AudioTags> {
    if file.is_dir || !music::is_audio(&file.ext) {
        return None;
    }
    let mut t = file.audio_tags().cloned().unwrap_or_default();
    if from_name {
        t.fill_from(music::from_name(&file.stem, &file.dir));
    } else if t.track.is_none() {
        // No track number in the tags: the one the name starts with stays,
        // or renaming would lose the order.
        t.track = music::from_name(&file.stem, &file.dir).track;
    }
    (!t.title.is_empty()).then_some(t)
}

/// A song's tags even without a title: for songs identified by their sound,
/// whose details come from the release.
pub fn any_song_tags(file: &FileEntry) -> Option<AudioTags> {
    (!file.is_dir && music::is_audio(&file.ext))
        .then(|| file.audio_tags().cloned().unwrap_or_default())
}

fn song_of(ctx: &Ctx, from_name: bool) -> Option<AudioTags> {
    match ctx.song {
        Some(t) => Some(t.clone()),
        None => song_tags(ctx.file, from_name),
    }
}

fn show_folder() -> String {
    "{show} ({year}) [tmdbid-{id}]".into()
}

/// Where a rule moves a renamed file.
#[derive(Debug, Clone, PartialEq)]
pub enum Move {
    /// Into a folder named after its new name, in its current folder.
    OwnFolder,
    /// Into `root/folders…` (a show's folder and season folder).
    Into { root: PathBuf, folders: Vec<String> },
}

/// A rule configuration error: index in the list, code
/// (`invalidRegex`, `invalidDateFormat`) and detail.
#[derive(Debug, Clone, Serialize)]
pub struct RuleError {
    pub index: usize,
    pub code: &'static str,
    pub detail: String,
}

/// Per-file context while applying the rules.
#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    pub index: usize,
    /// Position among the files of the same folder.
    pub folder_index: usize,
    /// Like `index` and `folder_index`, files of one name with other
    /// extensions (`a.mkv`, `a.srt`, `a.pt-BR.srt`) counting as one.
    pub pair_index: usize,
    pub pair_folder_index: usize,
    pub file: &'a FileEntry,
    pub now: DateTime<Local>,
    /// The movie chosen for this file, for the movie rule.
    pub movie: Option<&'a MovieMatch>,
    /// The episode chosen for this file, for the series rule.
    pub episode: Option<&'a EpisodeMatch>,
    /// The song's tags with the album-wide fields agreed (by the preview),
    /// for the music rule; read from the file when missing.
    pub song: Option<&'a AudioTags>,
    /// The book chosen for this file, for the book rule.
    pub book: Option<&'a BookMatch>,
    /// The issue chosen for this file, for the comic rule; else the
    /// comic is named from the file.
    pub comic: Option<&'a crate::comics::ComicMatch>,
    /// The series its folder is named after, when not its own (see
    /// [`crate::comics::arrange`]).
    pub comic_folder: Option<&'a crate::comics::ComicMatch>,
    /// The video whose picture names it: itself, or a subtitle's video.
    pub video: Option<&'a FileEntry>,
    /// Names the movie's folder: as the video, without a subtitle's
    /// language or the picture's size.
    pub as_folder: bool,
    /// What the photo rule names this file by (its photo's date).
    pub photo: Option<&'a crate::photos::Named>,
    /// What the scan made of this file, for the ROM rule.
    pub rom: Option<&'a crate::rom::FileResult>,
    /// For each step with its own filter ([`Step::only`]), the places of
    /// the files it takes among themselves.
    pub step_places: Option<&'a [Option<Places>]>,
}

/// Where each file is in a list: `[index, folder_index, pair_index,
/// pair_folder_index]` (see [`Ctx`]).
#[derive(Debug, Default)]
pub struct Places(HashMap<PathBuf, [usize; 4]>);

impl Places {
    pub fn of<'f>(files: impl Iterator<Item = &'f FileEntry>) -> Self {
        let mut out = HashMap::new();
        let mut folder: HashMap<&Path, usize> = HashMap::new();
        let mut seen: HashMap<(&Path, String), (usize, usize)> = HashMap::new();
        let mut pair_folder: HashMap<&Path, usize> = HashMap::new();
        for (index, f) in files.enumerate() {
            let n = folder.entry(&f.dir).or_default();
            *n += 1;
            let at = *n - 1;
            let next = seen.len();
            let base = pair_split(f).0.to_lowercase();
            let pair = *seen.entry((f.dir.as_path(), base)).or_insert_with(|| {
                let n = pair_folder.entry(&f.dir).or_default();
                *n += 1;
                (next, *n - 1)
            });
            out.insert(f.path.clone(), [index, at, pair.0, pair.1]);
        }
        Self(out)
    }

    pub fn get(&self, path: &Path) -> Option<[usize; 4]> {
        self.0.get(path).copied()
    }
}

// A rename has a handful of steps: the size of the plain rule (the ROM
// rule holds many fields) costs nothing worth a box in every match.
#[allow(clippy::large_enum_variant)]
enum Compiled {
    /// Replace text: what was typed, in any of its forms (see
    /// [`text::find_typed`]).
    Typed {
        find: String,
        replace: String,
        case_sensitive: bool,
        first_only: bool,
        target: Target,
    },
    Replace {
        re: Regex,
        replace: String,
        first_only: bool,
        target: Target,
    },
    List(Vec<String>, bool),
    Plain(Rule),
}

impl Compiled {
    /// A rule that looks the file up by its name.
    fn is_lookup(&self) -> bool {
        matches!(
            self,
            Compiled::Plain(
                Rule::Movie { .. } | Rule::Series { .. } | Rule::Book { .. } | Rule::Comic { .. }
            )
        )
    }
}

pub struct Pipeline {
    steps: Vec<Compiled>,
    /// Each step's own filter (see [`Step::only`]).
    only: Vec<Option<crate::filter::Filter>>,
    pub errors: Vec<RuleError>,
}

impl Pipeline {
    /// A comic rule converts comics to CBZ: whether it draws PDF pages.
    /// A rule that names an e-book format makes e-books instead (rules
    /// saved with both on keep working: the e-book wins).
    pub fn converts_comics(&self) -> Option<bool> {
        self.steps.iter().find_map(|s| match s {
            Compiled::Plain(Rule::Comic {
                convert: true,
                draw_pages,
                ebook,
                reduce: false,
                ..
            }) if ebook_target(ebook).is_none() => Some(*draw_pages),
            _ => None,
        })
    }

    /// A book rule converts books: to what.
    pub fn converts_books(&self) -> Option<crate::bookconv::Target> {
        self.steps.iter().find_map(|s| match s {
            Compiled::Plain(Rule::Book { convert_to, .. }) => {
                crate::bookconv::Target::from_ext(convert_to)
            }
            _ => None,
        })
    }

    /// The subtitle rule's tools, and whether (and which languages) it
    /// takes text tracks out of videos, when one is on.
    pub fn subtitle_tools(&self) -> Option<(crate::subtext::Tools, Option<String>)> {
        self.steps.iter().find_map(|s| match s {
            Compiled::Plain(Rule::Subtitle {
                to_srt,
                utf8,
                ads,
                hearing,
                shift_ms,
                fps_from,
                fps_to,
                extract,
                extract_langs,
            }) => Some((
                crate::subtext::Tools {
                    to_srt: *to_srt,
                    utf8: *utf8,
                    ads: *ads,
                    hearing: *hearing,
                    shift_ms: *shift_ms,
                    fps_from: *fps_from,
                    fps_to: *fps_to,
                },
                extract.then(|| extract_langs.clone()),
            )),
            _ => None,
        })
    }

    /// A comic rule makes comics e-books: the format, how, and whether it
    /// draws PDF pages.
    pub fn comic_ebook(&self) -> Option<(crate::comicbook::Format, bool, bool)> {
        self.steps.iter().find_map(|s| match s {
            Compiled::Plain(Rule::Comic {
                ebook,
                draw_pages,
                convert,
                reduce,
                renumber,
                keep_cbr,
                ..
            }) => comic_target(ebook, *convert, *reduce, *renumber)
                .map(|t| (t, *draw_pages, *keep_cbr && ebook_target(ebook).is_none())),
            _ => None,
        })
    }

    /// A comic rule clears the `ComicInfo.xml` CBZ files have.
    pub fn cleans_comic_info(&self) -> bool {
        self.steps.iter().any(|s| {
            matches!(
                s,
                Compiled::Plain(Rule::Comic {
                    clean_info: true,
                    ..
                })
            )
        })
    }

    /// Compiles the enabled rules. Invalid rules are skipped and reported in
    /// `errors`, so the preview keeps working while the user is typing.
    /// Each step's own filter, in order (as `Ctx::step_places`).
    pub fn filters(&self) -> impl Iterator<Item = Option<&crate::filter::Filter>> {
        self.only.iter().map(Option::as_ref)
    }

    pub fn new(steps: &[Step]) -> Self {
        let mut compiled = Vec::new();
        let mut only = Vec::new();
        let mut errors = Vec::new();
        for (index, step) in steps.iter().enumerate().filter(|(_, s)| s.enabled) {
            let filter = match step.only.trim() {
                "" => None,
                text => match crate::filter::Filter::new(text) {
                    Ok(f) => Some(f),
                    Err(e) => {
                        errors.push(RuleError {
                            index,
                            code: "invalidFilter",
                            detail: e,
                        });
                        continue;
                    }
                },
            };
            match compile(&step.rule) {
                Ok(Some(c)) => {
                    compiled.push(c);
                    only.push(filter);
                }
                Ok(None) => {}
                Err((code, detail)) => errors.push(RuleError {
                    index,
                    code,
                    detail,
                }),
            }
        }
        Self {
            steps: compiled,
            only,
            errors,
        }
    }

    /// Computes a file's new name (stem, extension).
    pub fn run(&self, ctx: &Ctx) -> (String, String) {
        let (stem, ext, _) = self.run_full(ctx);
        (stem, ext)
    }

    /// The photo rule's way of reading dates, and whether it sets the
    /// files' change dates, when one is on.
    pub fn photos(&self) -> Option<(crate::photos::Options, bool)> {
        self.steps.iter().find_map(|s| match s {
            Compiled::Plain(Rule::Photo {
                template,
                from_name,
                modified,
                shift_hours,
                folders,
                folder_template,
                set_modified,
            }) => Some((
                crate::photos::Options {
                    from_name: *from_name,
                    modified: *modified,
                    shift_hours: *shift_hours,
                    places: crate::photos::names_place(template)
                        || (*folders && crate::photos::names_place(folder_template)),
                    lang: crate::geo::Lang::default(),
                },
                *set_modified,
            )),
            _ => None,
        })
    }

    /// Whether a ROM rule is on.
    pub fn roms(&self) -> bool {
        self.steps
            .iter()
            .any(|s| matches!(s, Compiled::Plain(Rule::Rom { .. })))
    }

    /// The music rule's `(from_name, folders)`, when one is on.
    /// A movie rule is on.
    pub fn movie(&self) -> bool {
        self.steps
            .iter()
            .any(|s| matches!(s, Compiled::Plain(Rule::Movie { .. })))
    }

    pub fn series(&self) -> bool {
        self.steps
            .iter()
            .any(|s| matches!(s, Compiled::Plain(Rule::Series { .. })))
    }

    /// The lookup rule on (`movie`, `series`, `music`, `book`, `comic`),
    /// and, for the book rule, whether it takes audiobooks too.
    pub fn lookup_kind(&self) -> Option<(&'static str, bool)> {
        self.steps.iter().find_map(|s| match s {
            Compiled::Plain(Rule::Movie { .. }) => Some(("movie", false)),
            Compiled::Plain(Rule::Series { .. }) => Some(("series", false)),
            Compiled::Plain(Rule::Music { .. }) => Some(("music", false)),
            Compiled::Plain(Rule::Book { audiobooks, .. }) => Some(("book", *audiobooks)),
            Compiled::Plain(Rule::Comic { .. }) => Some(("comic", false)),
            _ => None,
        })
    }

    pub fn music(&self) -> Option<(bool, bool)> {
        self.steps.iter().find_map(|s| match s {
            Compiled::Plain(Rule::Music {
                from_name, folders, ..
            }) => Some((*from_name, *folders)),
            _ => None,
        })
    }

    /// Like [`run`](Self::run), plus where a rule moves the file (movie
    /// rule with "folder", series rule with "folders").
    pub fn run_full(&self, ctx: &Ctx) -> (String, String, Option<Move>) {
        self.run_steps(ctx, false)
    }

    /// The name (stem, extension) the rules above the first lookup rule
    /// (movie, series, book, comic) make: what that rule reads and looks
    /// up. `None` without a lookup rule.
    pub fn lookup_name(&self, ctx: &Ctx) -> Option<(String, String)> {
        self.steps.iter().any(Compiled::is_lookup).then(|| {
            let (stem, ext, _) = self.run_steps(ctx, true);
            (stem, ext)
        })
    }

    fn run_steps(&self, ctx: &Ctx, to_lookup: bool) -> (String, String, Option<Move>) {
        let mut moved = None;
        let mut stem = ctx.file.stem.clone();
        let mut ext = ctx.file.ext.clone();
        let all = *ctx;
        for (i, (step, only)) in self.steps.iter().zip(&self.only).enumerate() {
            if to_lookup && step.is_lookup() {
                break;
            }
            if only.as_ref().is_some_and(|f| !f.takes(ctx.file)) {
                continue;
            }
            // Counted among the files the step takes.
            let own = only
                .as_ref()
                .and(all.step_places)
                .and_then(|p| p.get(i)?.as_ref()?.get(&all.file.path));
            let ctx = &match own {
                Some([index, folder_index, pair_index, pair_folder_index]) => Ctx {
                    index,
                    folder_index,
                    pair_index,
                    pair_folder_index,
                    ..all
                },
                None => all,
            };
            match step {
                Compiled::Typed {
                    find,
                    replace,
                    case_sensitive,
                    first_only,
                    target,
                } => {
                    let limit = usize::from(*first_only);
                    on_target(&mut stem, &mut ext, *target, |s| {
                        replace_typed(s, find, replace, *case_sensitive, limit)
                    });
                }
                Compiled::Replace {
                    re,
                    replace,
                    first_only,
                    target,
                } => {
                    let limit = usize::from(*first_only);
                    on_target(&mut stem, &mut ext, *target, |s| {
                        re.replacen(s, limit, replace.as_str()).into_owned()
                    });
                }
                Compiled::List(names, pairs) => {
                    let index = if *pairs { ctx.pair_index } else { ctx.index };
                    if let Some(new) = names.get(index) {
                        let kept = if *pairs { pair_split(ctx.file).1 } else { "" };
                        stem = list_name(new, &ext) + kept;
                    }
                }
                Compiled::Plain(rule) => {
                    if let Some(m) = rule_move(rule, ctx, &stem) {
                        moved = Some(m);
                    }
                    apply_plain(rule, &mut stem, &mut ext, ctx)
                }
            }
            // Folder names have no extension: undo any split made by a
            // rule on the full name.
            if ctx.file.is_dir && !ext.is_empty() {
                stem = join_name(&stem, &ext);
                ext.clear();
            }
        }
        (stem, ext, moved)
    }
}

/// `s` with up to `limit` (0: all) of the typed text `find` replaced.
fn replace_typed(s: &str, find: &str, replace: &str, case_sensitive: bool, limit: usize) -> String {
    let mut out = String::with_capacity(s.len());
    let mut from = 0;
    for r in text::find_typed(s, find, case_sensitive, limit) {
        out.push_str(&s[from..r.start]);
        out.push_str(replace);
        from = r.end;
    }
    out.push_str(&s[from..]);
    out
}

/// Where a lookup rule with folders moves the file: into its own folder
/// (a movie), or into the library's folders (an episode, a book, a comic,
/// a photo, a song). `None` when the rule does not move it. Folders
/// themselves are renamed in place.
fn rule_move(rule: &Rule, ctx: &Ctx, stem: &str) -> Option<Move> {
    let mut moved = None;
    if !ctx.file.is_dir
        && let Rule::Movie { folder: true, .. } = rule
        && ctx.movie.is_some()
    {
        moved = Some(Move::OwnFolder);
    } else if !ctx.file.is_dir
        && let Rule::Series {
            folders: true,
            folder_template,
            colon,
            ..
        } = rule
        && let Some(m) = ctx.episode
    {
        moved = Some(Move::Into {
            root: tv::library_root(&ctx.file.dir, m),
            folders: vec![
                tv::episode_name(folder_template, m, colon, None),
                tv::season_folder(m.season),
            ],
        });
    }
    if !ctx.file.is_dir
        && let Rule::Book {
            folders: true,
            folder_template,
            colon,
            ..
        } = rule
        && let Some(m) = ctx.book
    {
        let levels = books::folders(folder_template, m, colon);
        if !levels.is_empty() {
            // An audiobook's disc folders (`CD1`) are the book's folder.
            let dir = crate::audiobook::book_dir(&ctx.file.dir);
            moved = Some(Move::Into {
                root: books::library_root(&dir, m, &levels),
                folders: levels,
            });
        }
    }
    if !ctx.file.is_dir
        && let Rule::Comic {
            folders: true,
            folder_template,
            colon,
            by_folder,
            ..
        } = rule
        && let Some(m) = comic_of(ctx, *by_folder, stem)
    {
        let m = ctx.comic_folder.cloned().unwrap_or(m);
        let levels = comics::folders(folder_template, &m, colon);
        // Already in its series' folder: it stays.
        if !levels.is_empty() && !comics::in_place(&ctx.file.dir, &m) {
            moved = Some(Move::Into {
                root: comics::library_root(&ctx.file.dir, &m, &levels),
                folders: levels,
            });
        }
    }
    if !ctx.file.is_dir
        && let Rule::Photo {
            folders: true,
            folder_template,
            ..
        } = rule
        && let Some(p) = ctx.photo
    {
        let levels = crate::photos::folders(folder_template, &p.shot);
        if !levels.is_empty() {
            moved = Some(Move::Into {
                root: crate::photos::library_root(&ctx.file.base, levels.len()),
                folders: levels,
            });
        }
    }
    if !ctx.file.is_dir
        && let Rule::Rom {
            by_dat, folders, ..
        } = rule
        && let Some(r) = ctx.rom
        && r.fate != crate::rom::Fate::Ignored
        && !r.dat.is_empty()
    {
        let levels = if !folders.trim().is_empty() {
            crate::rom::folder_levels(folders, &r.dat, &r.game)
        } else if *by_dat {
            vec![crate::rom::folder_name(&r.dat)]
        } else {
            Vec::new()
        };
        // An incomplete game of several files: its loose files together in
        // a folder of its own, inside the template's.
        let levels: Vec<String> = levels.into_iter().chain(r.own_folder()).collect();
        // No folders asked for: the games it keeps are gathered in the folder
        // they were added with (those it discards, and the ones held back,
        // stay where they are).
        let gathered = levels.is_empty()
            && r.fate == crate::rom::Fate::Identified
            && r.pick != Some(crate::rom::select::Pick::Outside)
            && ctx.file.dir != ctx.file.base
            && ctx.file.dir.starts_with(&ctx.file.base);
        if gathered {
            moved = Some(Move::Into {
                root: ctx.file.base.clone(),
                folders: Vec::new(),
            });
        }
        // Already in its folder: it stays.
        let target = levels.iter().fold(ctx.file.base.clone(), |p, l| p.join(l));
        if !levels.is_empty() && !levels.iter().any(String::is_empty) && ctx.file.dir != target {
            moved = Some(Move::Into {
                root: ctx.file.base.clone(),
                folders: levels,
            });
        }
    }
    if let Rule::Music {
        folders: true,
        folder_template,
        colon,
        from_name,
        ..
    } = rule
        && let Some(t) = song_of(ctx, *from_name)
    {
        let levels = music::folders(folder_template, &t, colon);
        if !levels.is_empty() {
            moved = Some(Move::Into {
                root: music::library_root(&ctx.file.dir, &t, &levels),
                folders: levels,
            });
        }
    }
    moved
}

fn compile(rule: &Rule) -> Result<Option<Compiled>, (&'static str, String)> {
    let (pattern, replace, case_sensitive, first_only, target) = match rule {
        Rule::Replace {
            find,
            replace,
            case_sensitive,
            first_only,
            target,
        } => {
            if find.is_empty() {
                return Ok(None);
            }
            return Ok(Some(Compiled::Typed {
                find: find.clone(),
                replace: replace.clone(),
                case_sensitive: *case_sensitive,
                first_only: *first_only,
                target: *target,
            }));
        }
        Rule::Regex {
            pattern,
            replace,
            case_sensitive,
            first_only,
            target,
        } => {
            if pattern.is_empty() {
                return Ok(None);
            }
            (
                pattern.clone(),
                replace,
                *case_sensitive,
                *first_only,
                *target,
            )
        }
        Rule::Insert {
            source: InsertSource::Now | InsertSource::Modified | InsertSource::Taken,
            date_format,
            ..
        } => {
            validate_date_format(date_format)?;
            return Ok(Some(Compiled::Plain(rule.clone())));
        }
        // The character compared is one letter (or sign, or emoji): a
        // longer text would never be it.
        Rule::CharAt { only_if, .. } if text::graphemes(only_if).len() > 1 => {
            return Err(("onlyIfOne", only_if.clone()));
        }
        Rule::Rom {
            loose_name,
            archive_name,
            filter,
            folders,
            ..
        } => {
            if crate::rom::check_folders(folders).is_err() {
                return Err(("romTemplateField", folders.clone()));
            }
            if crate::rom::Filter::parse(filter).is_err() {
                return Err(("romBadFilter", filter.clone()));
            }
            for t in [loose_name, archive_name] {
                if crate::rom::check_template(t).is_err() {
                    return Err(("romTemplateField", t.clone()));
                }
            }
            return Ok(Some(Compiled::Plain(rule.clone())));
        }
        Rule::List { names, pairs } => {
            let names: Vec<String> = names
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(String::from)
                .collect();
            return Ok((!names.is_empty()).then_some(Compiled::List(names, *pairs)));
        }
        _ => return Ok(Some(Compiled::Plain(rule.clone()))),
    };
    let re = RegexBuilder::new(&pattern)
        .case_insensitive(!case_sensitive)
        .build()
        .map_err(|e| ("invalidRegex", e.to_string()))?;
    Ok(Some(Compiled::Replace {
        re,
        replace: replace.clone(),
        first_only,
        target,
    }))
}

/// A file's name apart from its extension, for files counted as one, and
/// what follows it: a subtitle's language (`a.pt-BR.srt`: `a`, `.pt-BR`),
/// an edit's photo extension (`a.CR2.xmp`: `a`, `.CR2`), a picture's kind
/// (`a-thumb.jpg`: `a`, `-thumb`).
pub fn pair_split(f: &FileEntry) -> (&str, &str) {
    let cut = if crate::tmdb::is_subtitle(&f.ext) {
        f.stem.len() - crate::tmdb::subtitle_suffix(&f.stem, &f.ext).len()
    } else if crate::photos::is_sidecar(&f.ext) {
        crate::files::split_name(&f.stem).0.len()
    } else if ARTWORK_EXT.iter().any(|e| f.ext.eq_ignore_ascii_case(e))
        && let Some((base, kind)) = f.stem.rsplit_once('-')
        && ARTWORK.iter().any(|k| kind.eq_ignore_ascii_case(k))
    {
        base.len()
    } else {
        f.stem.len()
    };
    f.stem.split_at(cut)
}

/// A video's pictures as media servers name them (`Episode-thumb.jpg`).
const ARTWORK: [&str; 10] = [
    "thumb",
    "poster",
    "fanart",
    "landscape",
    "banner",
    "clearlogo",
    "logo",
    "clearart",
    "disc",
    "backdrop",
];
const ARTWORK_EXT: [&str; 5] = ["jpg", "jpeg", "png", "webp", "tbn"];

/// A new name from a list, without the file's own extension if the line
/// has it.
fn list_name(name: &str, ext: &str) -> String {
    if !ext.is_empty()
        && let Some((stem, e)) = name.rsplit_once('.')
        && e.eq_ignore_ascii_case(ext)
        && !stem.is_empty()
    {
        return stem.to_string();
    }
    name.to_string()
}

fn validate_date_format(fmt: &str) -> Result<(), (&'static str, String)> {
    if StrftimeItems::new(fmt).any(|i| matches!(i, Item::Error)) {
        Err(("invalidDateFormat", fmt.to_string()))
    } else {
        Ok(())
    }
}

fn on_target(stem: &mut String, ext: &mut String, target: Target, f: impl Fn(&str) -> String) {
    match target {
        Target::Name => *stem = f(stem),
        Target::Ext => *ext = f(ext),
        Target::Full => {
            let full = f(&join_name(stem, ext));
            let (s, e) = split_name(&full);
            (*stem, *ext) = (s.to_string(), e.to_string());
        }
    }
}

fn format_date(ts: NaiveDateTime, fmt: &str) -> String {
    let fmt = if fmt.is_empty() { "%Y-%m-%d" } else { fmt };
    // `/` cannot appear in file names.
    ts.format(fmt).to_string().replace('/', "-")
}

/// Puts the rule's text, date or folder name into the name, at its place.
fn insert(rule: &Rule, stem: &mut String, ctx: &Ctx) {
    let Rule::Insert {
        source,
        text: literal,
        date_format,
        fallback,
        at,
        position,
    } = rule
    else {
        return;
    };
    let modified = || {
        let t = Local.timestamp_opt(ctx.file.modified?, 0).single()?;
        Some(t.naive_local())
    };
    let date = match source {
        InsertSource::Now => Some(ctx.now.naive_local()),
        InsertSource::Modified => modified(),
        InsertSource::Taken => ctx
            .file
            .taken()
            .or_else(|| if *fallback { modified() } else { None }),
        InsertSource::Text | InsertSource::Folder => None,
    };
    let piece = match source {
        InsertSource::Text => literal.clone(),
        InsertSource::Folder => folder_name(ctx.file),
        _ => match date {
            Some(t) => format_date(t, date_format),
            // No date for this file: leave the name as it is.
            None => return,
        },
    };
    let g = text::graphemes(stem);
    let idx = match at {
        Anchor::Start => 0,
        Anchor::End => g.len(),
        Anchor::Index => position.saturating_sub(1).min(g.len()),
        Anchor::FromEnd => g.len().saturating_sub(*position),
    };
    *stem = format!("{}{}{}", g[..idx].concat(), piece, g[idx..].concat());
}

/// Changes the case of the name (lower, upper, sentence or title), keeping the words asked.
fn case_rule(rule: &Rule, stem: &mut String, ext: &mut String) {
    let Rule::Case { mode, target, keep } = rule else {
        return;
    };
    on_target(stem, ext, *target, |s| {
        let changed = match mode {
            CaseMode::Lower => s.to_lowercase(),
            CaseMode::Upper => s.to_uppercase(),
            CaseMode::Sentence => text::sentence_case(s),
            CaseMode::Title => text::title_case(s, false),
            CaseMode::TitleSmart => text::title_case(s, true),
        };
        text::keep_words(s, &changed, keep)
    })
}

/// Numbers the files from the template, from `start` by `step`.
fn number_rule(rule: &Rule, stem: &mut String, ctx: &Ctx) {
    let Rule::Number {
        template,
        start,
        step,
        digits,
        per_folder,
        pairs,
    } = rule
    else {
        return;
    };
    let index = match (*per_folder, *pairs) {
        (false, false) => ctx.index,
        (true, false) => ctx.folder_index,
        (false, true) => ctx.pair_index,
        (true, true) => ctx.pair_folder_index,
    };
    let n = start.saturating_add(step.saturating_mul(index as i64));
    let num = format!("{n:0digits$}");
    let folder = folder_name(ctx.file);
    let kept = if *pairs { pair_split(ctx.file).1 } else { "" };
    let name = stem.strip_suffix(kept).unwrap_or(stem).to_string();
    *stem = expand(template, |key| match key {
        "n" => Some(num.as_str()),
        "name" | "nome" | "nombre" => Some(name.as_str()),
        "folder" | "pasta" | "carpeta" => Some(folder.as_str()),
        _ => None,
    }) + kept;
}

/// Takes out the spaces, accents, digits, leading number or characters asked.
fn remove_rule(rule: &Rule, stem: &mut String, ext: &mut String) {
    let Rule::Remove {
        all_spaces,
        extra_spaces,
        accents,
        digits,
        chars,
        leading_number,
        max_length,
        target,
    } = rule
    else {
        return;
    };
    on_target(stem, ext, *target, |s| {
        let mut s = s.to_string();
        if *leading_number
            && let Some(m) = LEADING_NUMBER.find(&s)
            && m.end() < s.len()
        {
            s = s[m.end()..].to_string();
        }
        if *accents {
            s = text::plain_letters(&s);
        }
        if *digits {
            s.retain(|c| !c.is_ascii_digit());
        }
        if !chars.is_empty() {
            // `?` also takes `？`, put in names in its place.
            let typed: Vec<&str> = chars.graphemes(true).collect();
            s = s
                .graphemes(true)
                .filter(|g| !typed.iter().any(|t| text::same_char(t, g, true)))
                .collect();
        }
        if *all_spaces {
            s.retain(|c| !c.is_whitespace() && !text::is_invisible(c));
        } else if *extra_spaces {
            s = text::collapse_spaces(&s);
        }
        if *max_length > 0 {
            s = text::cut(&s, *max_length);
        }
        s
    });
}

/// Repairs the name: wrong encoding, non-Latin letters, glued words, web-unsafe characters.
fn convert_rule(rule: &Rule, stem: &mut String, ext: &mut String) {
    let Rule::Convert {
        mojibake,
        latin,
        web,
        split_words,
        target,
    } = rule
    else {
        return;
    };
    on_target(stem, ext, *target, |s| {
        let mut s = s.to_string();
        if *mojibake {
            s = text::fix_mojibake(&s);
        }
        if *latin {
            s = text::to_latin(&s);
        }
        if *split_words {
            s = text::split_glued(&s);
        }
        if !web.is_empty() {
            s = text::web_safe(&s, web);
        }
        s
    });
}

/// Takes out a stretch of the name, by position or between two marks.
fn remove_range_rule(rule: &Rule, stem: &mut String) {
    let Rule::RemoveRange {
        from,
        from_position,
        from_text,
        to,
        to_position,
        to_text,
        inclusive,
    } = rule
    else {
        return;
    };
    if let Some(s) = remove_range(
        stem,
        *from,
        *from_position,
        from_text,
        *to,
        *to_position,
        to_text,
        *inclusive,
    ) {
        *stem = s;
    }
}

/// Changes the character at a position of the name when it passes the condition.
fn char_at_rule(rule: &Rule, stem: &mut String) {
    let Rule::CharAt {
        position,
        from_end,
        only_if,
        case_sensitive,
        replace,
    } = rule
    else {
        return;
    };
    let mut g = text::graphemes(stem);
    if *position == 0 || *position > g.len() {
        return;
    }
    let i = if *from_end {
        g.len() - position
    } else {
        position - 1
    };
    let same = if *case_sensitive {
        g[i] == only_if
    } else {
        g[i].to_lowercase() == only_if.to_lowercase()
    };
    if !only_if.is_empty() && !same {
        return;
    }
    if replace.is_empty() {
        g.remove(i);
    } else {
        g[i] = replace;
    }
    *stem = g.concat();
}

/// Puts the parts of the name, split at a separator, in another order.
fn rearrange_rule(rule: &Rule, stem: &mut String, ext: &mut String) {
    let Rule::Rearrange {
        separator,
        order,
        target,
    } = rule
    else {
        return;
    };
    on_target(stem, ext, *target, |s| {
        rearrange(s, separator, order).unwrap_or_else(|| s.to_string())
    })
}

/// Names a song from its tags with the music template.
fn music_rule(rule: &Rule, stem: &mut String, ctx: &Ctx) {
    let Rule::Music {
        template,
        colon,
        disc_prefix,
        from_name,
        ..
    } = rule
    else {
        return;
    };
    if let Some(t) = song_of(ctx, *from_name) {
        let name = music::expand(template, &t, colon, *disc_prefix);
        if !name.is_empty() {
            *stem = name;
        }
    }
}

/// Names a book from its data with the book template.
fn book_rule(rule: &Rule, stem: &mut String, ext: &mut String, ctx: &Ctx) {
    let Rule::Book {
        template,
        colon,
        convert_to,
        ..
    } = rule
    else {
        return;
    };
    if let Some(m) = ctx.book {
        let name = books::book_name(template, m, colon);
        if !name.is_empty() {
            *stem = name;
        }
    }
    if let Some(t) = crate::bookconv::Target::from_ext(convert_to)
        && converts_book(ctx.file, t)
    {
        *ext = t.ext().into();
    }
}

/// Names a comic from its data with the comic template.
fn comic_rule(rule: &Rule, stem: &mut String, ext: &mut String, ctx: &Ctx) {
    let Rule::Comic {
        template,
        colon,
        by_folder,
        convert,
        draw_pages,
        ebook,
        reduce,
        renumber,
        keep_cbr,
        ..
    } = rule
    else {
        return;
    };
    let target = comic_target(ebook, *convert, *reduce, *renumber)
        .map(|t| kept_cbr(ctx.file, t, *keep_cbr && ebook_target(ebook).is_none()));
    // One conversion at a time: a rule that names an e-book format (or
    // makes the pictures smaller) makes that, whatever else it was saved
    // with.
    let convert = &(*convert && ebook_target(ebook).is_none() && !*reduce);
    // A folder only when it becomes a CBZ.
    let folder_ok = !ctx.file.is_dir || (*convert && converts(ctx.file, *draw_pages));
    if folder_ok && let Some(m) = comic_of(ctx, *by_folder, stem) {
        let name = comics::comic_name(template, &m, colon);
        if !name.is_empty() {
            *stem = name;
        }
    }
    if *convert && converts(ctx.file, *draw_pages) {
        *ext = "cbz".into();
    }
    if let Some(t) = target
        && to_ebook(ctx.file, *draw_pages)
    {
        *ext = t.ext().into();
    }
}

/// Names a ROM or disc image as the DAT it was identified in names it
/// (the whole file name, extension too).
fn rom_rule(stem: &mut String, ext: &mut String, ctx: &Ctx) {
    if let Some(name) = ctx.rom.and_then(|r| r.name.as_deref()) {
        let (s, e) = split_name(name);
        *stem = s.to_string();
        *ext = e.to_string();
    }
}

/// Names a photo from its date with the photo template.
fn photo_rule(rule: &Rule, stem: &mut String, ctx: &Ctx) {
    let Rule::Photo { template, .. } = rule else {
        return;
    };
    if let Some(p) = ctx.photo {
        let name = crate::photos::expand(template, &p.shot, &ctx.file.stem, false);
        if !name.is_empty() {
            *stem = name + &p.kept;
        }
    }
}

fn apply_plain(rule: &Rule, stem: &mut String, ext: &mut String, ctx: &Ctx) {
    match rule {
        Rule::Case { .. } => case_rule(rule, stem, ext),

        Rule::Insert { .. } => insert(rule, stem, ctx),

        Rule::Number { .. } => number_rule(rule, stem, ctx),

        Rule::Remove { .. } => remove_rule(rule, stem, ext),

        Rule::Convert { .. } => convert_rule(rule, stem, ext),

        Rule::RemoveRange { .. } => remove_range_rule(rule, stem),

        Rule::CharAt { .. } => char_at_rule(rule, stem),

        Rule::Extension { .. } if ctx.file.is_dir => {}
        Rule::Extension { mode, value } => match mode {
            ExtMode::Set => *ext = value.trim_start_matches('.').to_string(),
            ExtMode::Lower => *ext = ext.to_lowercase(),
            ExtMode::Upper => *ext = ext.to_uppercase(),
            ExtMode::Remove => ext.clear(),
            ExtMode::Content => {
                if let Some((s, e)) = ctx.file.kind().and_then(|k| k.fix_name(stem, ext)) {
                    *stem = s;
                    *ext = e;
                }
            }
        },

        Rule::Rearrange { .. } => rearrange_rule(rule, stem, ext),

        Rule::List { .. } => {}

        Rule::Movie {
            template, colon, ..
        } => {
            if let Some(m) = ctx.movie {
                let m = &with_release_movie(m, ctx.file);
                let name = tmdb::movie_name(template, m, colon, video_of(ctx, template));
                if !name.is_empty() {
                    let suffix = if ctx.as_folder {
                        String::new()
                    } else {
                        tmdb::subtitle_tags(stem, ext)
                    };
                    *stem = name + &suffix;
                }
            }
        }

        Rule::Series {
            template, colon, ..
        } => {
            if let Some(m) = ctx.episode {
                let m = &with_release_episode(m, ctx.file);
                let name = tv::episode_name(template, m, colon, video_of(ctx, template));
                if !name.is_empty() {
                    *stem = name + &tmdb::subtitle_tags(stem, ext);
                }
            }
        }

        Rule::Music { .. } => music_rule(rule, stem, ctx),

        Rule::Book { .. } => book_rule(rule, stem, ext, ctx),

        Rule::Comic { .. } => comic_rule(rule, stem, ext, ctx),

        Rule::Photo { .. } => photo_rule(rule, stem, ctx),

        Rule::Rom { .. } => rom_rule(stem, ext, ctx),

        Rule::Subtitle { to_srt: true, .. } => {
            if !ctx.file.is_dir && crate::subtext::converts(ext, ctx.file.subtitle()) {
                *ext = "srt".into();
            }
        }
        Rule::Subtitle { .. } => {}

        Rule::Replace { .. } | Rule::Regex { .. } => unreachable!("compiled separately"),
    }
}

/// A comic the comic rule's "convert" turns into a CBZ: a RAR, 7z or tar
/// inside, named as a comic, or a PDF that opens (with `draw` off, only
/// one with no page to draw), or an EPUB, Kindle book or folder of
/// pictures only.
pub fn converts(file: &crate::files::FileEntry, draw: bool) -> bool {
    if file.is_dir {
        return file.convert_check().is_some();
    }
    let ext = file.ext.to_lowercase();
    let kind = file.kind();
    if ext == "pdf" {
        return kind.is_some_and(|k| k.names.contains(&"pdf"))
            && file.convert_check().is_some_and(|n| draw || n == 0);
    }
    if matches!(ext.as_str(), "epub" | "mobi" | "azw3" | "azw") {
        return file.convert_check().is_some();
    }
    matches!(ext.as_str(), "cbz" | "cbr" | "cb7" | "cbt")
        && kind.and_then(|k| k.comic).is_some_and(|c| c != "cbz")
}

/// The format a comic is made in: a CBR renumbered or made smaller stays
/// a CBR when the rule keeps CBRs (`keep`) and there is a RAR program;
/// else `t`.
pub fn kept_cbr(
    file: &crate::files::FileEntry,
    t: crate::comicbook::Format,
    keep: bool,
) -> crate::comicbook::Format {
    use crate::comicbook::Format;
    if t == Format::Cbz
        && keep
        && !file.is_dir
        && file.kind().and_then(|k| k.comic) == Some("cbr")
        && crate::rartool::program().is_some()
    {
        Format::Cbr
    } else {
        t
    }
}

/// The e-book format a comic rule's `ebook` names.
pub fn ebook_target(s: &str) -> Option<crate::comicbook::Format> {
    crate::comicbook::Format::from_name(s)
}

/// What a comic rule makes of the comics through the e-book path: the
/// `ebook` format; else a CBZ with its pictures made smaller (`reduce`);
/// else, with `convert`, a CBZ with its pages renumbered. `None`: the
/// plain conversion (or nothing).
pub fn comic_target(
    ebook: &str,
    convert: bool,
    reduce: bool,
    renumber: bool,
) -> Option<crate::comicbook::Format> {
    ebook_target(ebook)
        .or_else(|| (reduce || (convert && renumber)).then_some(crate::comicbook::Format::Cbz))
}

/// A comic the comic rule can make an e-book: a CBZ, or anything it can
/// make a CBZ of (CBR, CB7, CBT, a PDF of pictures); not a folder, nor a
/// comic that is an e-book already.
pub fn to_ebook(file: &crate::files::FileEntry, draw: bool) -> bool {
    if file.is_dir {
        return false;
    }
    let ext = file.ext.to_lowercase();
    if matches!(ext.as_str(), "epub" | "mobi" | "azw3" | "azw") {
        return false;
    }
    (ext == "cbz" && file.kind().and_then(|k| k.comic) == Some("cbz")) || converts(file, draw)
}

/// A book (or document) the book rule's "convert" turns into `t`: one in
/// another format that can be read and is not locked by DRM.
pub fn converts_book(file: &crate::files::FileEntry, t: crate::bookconv::Target) -> bool {
    if file.is_dir || !(crate::ebook::is_book(&file.ext) || crate::bookconv::is_document(&file.ext))
    {
        return false;
    }
    match file.book_source() {
        Some((s, locked)) => {
            !locked
                && crate::bookconv::takes_file(t, s, &file.path)
                && crate::bookconv::readable(s, t)
        }
        None => false,
    }
}

/// The comic a file is: the issue chosen for it, else what it says about
/// itself, its name being `stem` (what the rules above made of it).
fn comic_of(ctx: &Ctx, by_folder: bool, stem: &str) -> Option<comics::ComicMatch> {
    if !ctx.file.is_dir && !comics::is_comic(&ctx.file.ext) {
        return None;
    }
    ctx.comic
        .cloned()
        .or_else(|| comics::from_name(ctx.file, stem, by_folder))
}

/// The video's picture, read only when the template asks for it.
fn video_of<'a>(ctx: &Ctx<'a>, template: &str) -> Option<&'a crate::video::VideoInfo> {
    if ctx.as_folder || !crate::video::wanted(template) {
        return None;
    }
    ctx.video?.video_info()
}

fn folder_name(file: &FileEntry) -> String {
    file.dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A number of up to three digits at the start, with a disc before it
/// (`1-05`) and what separates it from the rest; not the whole name.
static LEADING_NUMBER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:\d{1,2}[-.])?\d{1,3}(?:\s*[-.)_]\s*|\s+)(?:[-–]\s*)?").expect("valid regex")
});

/// The movie with what its file's name tells (edition, source, group).
fn with_release_movie(m: &MovieMatch, file: &FileEntry) -> MovieMatch {
    let mut m = m.clone();
    crate::fields::add_release(&mut m.extra, &file.stem);
    m
}

/// The episode with what its file's name tells.
fn with_release_episode(m: &EpisodeMatch, file: &FileEntry) -> EpisodeMatch {
    let mut m = m.clone();
    crate::fields::add_release(&mut m.extra, &file.stem);
    m
}

/// A template key's value. `{a|b|c}` is the first of those keys with a
/// value (`{title|year}`: the title, else the year); empty when all of
/// them are, unknown when none is known. `{key:N}` writes its numbers
/// with N digits (`{episode:3}`: `001`; `{track:1}`: `1`).
pub(crate) fn key_value<'a>(
    value: &impl Fn(&str) -> Option<&'a str>,
    key: &str,
) -> Option<Cow<'a, str>> {
    if let Some((base, width)) = split_width(key) {
        return key_value(value, base).map(|v| Cow::Owned(digits(&v, width)));
    }
    if !key.contains('|') {
        return value(key).map(Cow::Borrowed);
    }
    let mut known = None;
    for k in key.split('|').map(str::trim) {
        if let Some(v) = value(k) {
            if !v.trim().is_empty() {
                return Some(Cow::Borrowed(v));
            }
            known.get_or_insert(Cow::Borrowed(v));
        }
    }
    known
}

/// `key:N` → (`key`, N), for N from 1 to 9.
fn split_width(key: &str) -> Option<(&str, usize)> {
    let (base, width) = key.rsplit_once(':')?;
    let width = width.trim().parse::<usize>().ok()?;
    (1..=9).contains(&width).then_some((base, width))
}

/// Writes each whole number in `s` with `width` digits (more when it has
/// them), leaving decimals (`12.1`) and a disc before a track (`1-05`) as
/// they are: `01-E02` → `001-E002` with 3.
fn digits(s: &str, width: usize) -> String {
    let b = s.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        if !b[i].is_ascii_digit() {
            let ch = s[i..].chars().next().unwrap_or_default();
            out.push(ch);
            i += ch.len_utf8().max(1);
            continue;
        }
        let start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        let run = &s[start..i];
        let decimal = start > 0 && b[start - 1] == b'.';
        let disc = b.get(i) == Some(&b'-') && b.get(i + 1).is_some_and(u8::is_ascii_digit);
        if decimal || disc {
            out.push_str(run);
        } else {
            let whole = run.trim_start_matches('0');
            let whole = if whole.is_empty() { "0" } else { whole };
            out.push_str(&format!("{whole:0>width$}"));
        }
    }
    out
}

/// Whether a template uses `key`, alone or among the choices of a
/// `{a|b}`.
pub(crate) fn uses_key(template: &str, key: &str) -> bool {
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}') else {
            return false;
        };
        let inner = &rest[open + 1..open + close];
        let inner = split_width(inner).map_or(inner, |(base, _)| base);
        if inner.split('|').any(|k| k.trim() == key) {
            return true;
        }
        rest = &rest[open + close + 1..];
    }
    false
}

/// Resolves the optional sections of a template: `<...>` is kept (without
/// the `<>`) when every key in it has a value, else dropped
/// (`{album}< - CD{disc}>`). A section without known keys, or a `<` with
/// no `>` after it, stays as written.
pub(crate) fn optional_sections<'a>(
    template: &str,
    value: impl Fn(&str) -> Option<&'a str>,
) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(open) = rest.find('<') {
        let tail = &rest[open..];
        let Some(close) = tail.find('>') else {
            break;
        };
        out.push_str(&rest[..open]);
        let inner = &tail[1..close];
        let mut keys = 0;
        let mut filled = true;
        let mut scan = inner;
        while let Some(start) = scan.find('{') {
            let Some(end) = scan[start..].find('}') else {
                break;
            };
            if let Some(v) = key_value(&value, &scan[start + 1..start + end]) {
                keys += 1;
                filled &= !v.trim().is_empty();
            }
            scan = &scan[start + end + 1..];
        }
        if keys == 0 {
            out.push_str(&tail[..=close]);
        } else if filled {
            out.push_str(inner);
        }
        rest = &tail[close + 1..];
    }
    out.push_str(rest);
    out
}

/// Replaces `{key}` in a single pass, so values that contain braces are
/// not expanded again. Unknown keys are kept as they are. Optional
/// sections (`<...>`) are resolved first.
pub(crate) fn expand<'a>(template: &str, value: impl Fn(&str) -> Option<&'a str>) -> String {
    let template = optional_sections(template, &value);
    let mut out = String::new();
    let mut rest = template.as_str();
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let tail = &rest[open..];
        match tail
            .find('}')
            .and_then(|close| Some((close, key_value(&value, &tail[1..close])?)))
        {
            Some((close, v)) => {
                out.push_str(&v);
                rest = &tail[close + 1..];
            }
            None => {
                out.push('{');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Piece of a rearrange `order`: a part number or literal text.
enum Piece<'a> {
    Part(usize),
    Text(&'a str),
}

fn parse_order(order: &str) -> Vec<Piece<'_>> {
    let mut pieces = Vec::new();
    let mut rest = order;
    while !rest.is_empty() {
        let digits = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        if digits > 0 {
            pieces.push(Piece::Part(rest[..digits].parse().unwrap_or(usize::MAX)));
            rest = &rest[digits..];
        } else {
            let text = rest
                .find(|c: char| c.is_ascii_digit())
                .unwrap_or(rest.len());
            pieces.push(Piece::Text(&rest[..text]));
            rest = &rest[text..];
        }
    }
    pieces
}

/// Splits at `separator` (parts are trimmed, empty ones dropped) and
/// rebuilds from `order`. `None` (name unchanged) when the order refers to
/// a part the name does not have, so names that do not fit are left alone.
pub fn rearrange(s: &str, separator: &str, order: &str) -> Option<String> {
    if separator.is_empty() {
        return None;
    }
    let parts: Vec<&str> = s
        .split(separator)
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    let pieces = parse_order(order);
    if !pieces.iter().any(|p| matches!(p, Piece::Part(_))) {
        return None;
    }
    let mut out = String::new();
    for piece in pieces {
        match piece {
            Piece::Text(t) => out.push_str(t),
            Piece::Part(n) => out.push_str(parts.get(n.checked_sub(1)?)?),
        }
    }
    Some(out)
}

#[allow(clippy::too_many_arguments)]
fn remove_range(
    s: &str,
    from: Bound,
    from_position: usize,
    from_text: &str,
    to: Bound,
    to_position: usize,
    to_text: &str,
    inclusive: bool,
) -> Option<String> {
    let g = text::graphemes(s);
    let start = match from {
        Bound::Start => 0,
        Bound::End => return None,
        Bound::Position => from_position.max(1) - 1,
        Bound::Text => {
            if from_text.is_empty() {
                return None;
            }
            let b = s.find(from_text)?;
            if inclusive {
                text::grapheme_index(s, b)
            } else {
                text::grapheme_index(s, b + from_text.len())
            }
        }
    };
    let end = match to {
        Bound::Start => return None,
        Bound::End => g.len(),
        Bound::Position => to_position.min(g.len()),
        Bound::Text => {
            if to_text.is_empty() {
                return None;
            }
            // Look for the end after the start (and after the opening delimiter).
            let from_byte: usize = g[..start.min(g.len())].iter().map(|x| x.len()).sum();
            let skip = if from == Bound::Text && inclusive {
                from_text.len()
            } else {
                0
            };
            let base = (from_byte + skip).min(s.len());
            let b = base + s[base..].find(to_text)?;
            if inclusive {
                text::grapheme_index(s, b + to_text.len())
            } else {
                text::grapheme_index(s, b)
            }
        }
    };
    if start >= end || start >= g.len() {
        return None;
    }
    Some(format!("{}{}", g[..start].concat(), g[end..].concat()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn file(name: &str) -> FileEntry {
        let (stem, ext) = split_name(name);
        FileEntry {
            path: PathBuf::from("/tmp").join(name),
            dir: PathBuf::from("/tmp"),
            stem: stem.into(),
            ext: ext.into(),
            size: 0,
            modified: Some(1_700_000_000),
            is_dir: false,
            base: PathBuf::from("/tmp"),
            taken: Default::default(),
            tags: Default::default(),
            comic: Default::default(),
            video: Default::default(),
            kind: Default::default(),
            convert_pages: Default::default(),
            book: Default::default(),
            photo: Default::default(),
            subtitle: Default::default(),
            sub_tracks: Default::default(),
            isbn_title: Default::default(),
        }
    }

    fn run(rules: Vec<Rule>, name: &str, index: usize) -> String {
        let steps: Vec<Step> = rules
            .into_iter()
            .map(|rule| Step {
                enabled: true,
                only: String::new(),
                rule,
            })
            .collect();
        let p = Pipeline::new(&steps);
        assert!(p.errors.is_empty(), "{:?}", p.errors);
        run_on(&p, &file(name), index)
    }

    fn run_on(p: &Pipeline, f: &FileEntry, index: usize) -> String {
        let (s, e) = p.run(&Ctx {
            index,
            folder_index: index,
            pair_index: index,
            pair_folder_index: index,
            step_places: None,
            file: f,
            now: Local::now(),
            movie: None,
            episode: None,
            song: None,
            book: None,
            comic: None,
            comic_folder: None,
            video: None,
            as_folder: false,
            photo: None,
            rom: None,
        });
        join_name(&s, &e)
    }

    fn replace(find: &str, rep: &str, cs: bool, first: bool) -> Rule {
        Rule::Replace {
            find: find.into(),
            replace: rep.into(),
            case_sensitive: cs,
            first_only: first,
            target: Target::Name,
        }
    }

    #[test]
    fn optional_sections() {
        let value = |key: &str| match key {
            "a" => Some("A"),
            "empty" => Some(""),
            _ => None,
        };
        assert_eq!(expand("{a}< - {a}>", value), "A - A");
        assert_eq!(expand("{a}< - {empty}>", value), "A");
        // Every key must have a value.
        assert_eq!(expand("<{a} {empty}>x", value), "x");
        // Without known keys, or unclosed, it stays as written.
        assert_eq!(expand("<b> <{zzz}> {a}", value), "<b> <{zzz}> A");
        assert_eq!(expand("{a} <{a}", value), "A <A");
        // Values are not read as sections.
        assert_eq!(expand("{a}<{a}>", |_| Some("<x>")), "<x><x>");
    }

    #[test]
    fn fallback_keys() {
        let value = |key: &str| match key {
            "a" => Some("A"),
            "empty" => Some(""),
            _ => None,
        };
        assert_eq!(expand("{empty|a}", value), "A");
        assert_eq!(expand("{a|empty}", value), "A");
        assert_eq!(expand("{ empty | a }", value), "A");
        assert_eq!(expand("x{empty|empty}y", value), "xy");
        // Unknown choices are skipped; none known stays as typed.
        assert_eq!(expand("{zzz|a}", value), "A");
        assert_eq!(expand("{zzz|yyy}", value), "{zzz|yyy}");
        assert_eq!(expand("<({empty|a})>", value), "(A)");
        assert_eq!(expand("<({empty|empty})>z", value), "z");
        assert!(uses_key("{title|year} - x", "year"));
        assert!(uses_key("{episode:3}", "episode"));
        let n = |key: &str| match key {
            "ep" => Some("01-E02"),
            "track" => Some("1-05"),
            "num" => Some("12.1"),
            "word" => Some("III"),
            "empty" => Some(""),
            _ => None,
        };
        assert_eq!(expand("{ep:3}", n), "001-E002");
        assert_eq!(expand("{ep:1}", n), "1-E2");
        assert_eq!(expand("{track:3}", n), "1-005");
        assert_eq!(expand("{num:3}", n), "012.1");
        assert_eq!(expand("{word:3}", n), "III");
        assert_eq!(expand("<#{empty:3}>x", n), "x");
        assert_eq!(expand("{empty|num:2}", n), "12.1");
        assert_eq!(expand("{x:3}", n), "{x:3}");
        assert!(!uses_key("{album artist}", "artist"));
    }

    #[test]
    fn replace_variants() {
        assert_eq!(
            run(vec![replace("a", "o", false, false)], "AaA.txt", 0),
            "ooo.txt"
        );
        assert_eq!(
            run(vec![replace("a", "o", true, false)], "AaA.txt", 0),
            "AoA.txt"
        );
        assert_eq!(
            run(vec![replace("a", "o", false, true)], "AaA.txt", 0),
            "oaA.txt"
        );
        // Literal replacement: `$1` is not expanded.
        assert_eq!(
            run(vec![replace(".", "$1", false, false)], "a.b.txt", 0),
            "a$1b.txt"
        );
    }

    #[test]
    fn rearrange_parts() {
        let r = |sep: &str, order: &str| Rule::Rearrange {
            separator: sep.into(),
            order: order.into(),
            target: Target::Name,
        };
        // Extra spaces around the separator are absorbed.
        assert_eq!(
            run(
                vec![r(" - ", "1 - 3 - 2")],
                "Heróis da Humanidade - Joana d’Arc  - S02E06.mkv",
                0
            ),
            "Heróis da Humanidade - S02E06 - Joana d’Arc.mkv"
        );
        assert_eq!(run(vec![r("-", "3 (1)")], "a -  b-c.txt", 0), "c (a).txt");
        assert_eq!(
            run(vec![r(", ", "2 1")], "Silva, Ana.txt", 0),
            "Ana Silva.txt"
        );
        // Missing part or no separator: unchanged.
        assert_eq!(run(vec![r(" - ", "1 - 3")], "a - b.txt", 0), "a - b.txt");
        assert_eq!(run(vec![r(" - ", "2 1")], "single.txt", 0), "single.txt");
        // Order without numbers or part 0: unchanged.
        assert_eq!(run(vec![r(" - ", "x")], "a - b.txt", 0), "a - b.txt");
        assert_eq!(run(vec![r(" - ", "0 1")], "a - b.txt", 0), "a - b.txt");
        // Two-digit part numbers.
        let many = (1..=12)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join("_");
        assert_eq!(
            run(vec![r("_", "12_1")], &format!("{many}.txt"), 0),
            "12_1.txt"
        );
    }

    #[test]
    fn regex_groups() {
        let r = Rule::Regex {
            pattern: r"(\d+)-(\w+)".into(),
            replace: "$2 $1".into(),
            case_sensitive: false,
            first_only: false,
            target: Target::Name,
        };
        assert_eq!(run(vec![r], "12-abc.mp4", 0), "abc 12.mp4");
    }

    #[test]
    fn invalid_regex_reported() {
        let steps = vec![Step {
            enabled: true,
            only: String::new(),
            rule: Rule::Regex {
                pattern: "(".into(),
                replace: "".into(),
                case_sensitive: false,
                first_only: false,
                target: Target::Name,
            },
        }];
        assert_eq!(Pipeline::new(&steps).errors.len(), 1);
    }

    #[test]
    fn numbering() {
        let r = || Rule::Number {
            template: "{nome} - {n}".into(),
            start: 1,
            step: 2,
            digits: 3,
            per_folder: false,
            pairs: false,
        };
        assert_eq!(run(vec![r()], "foto.jpg", 0), "foto - 001.jpg");
        assert_eq!(run(vec![r()], "foto.jpg", 4), "foto - 009.jpg");
    }

    #[test]
    fn insert_positions() {
        let ins = |at, position| Rule::Insert {
            source: InsertSource::Text,
            text: "X".into(),
            date_format: String::new(),
            fallback: false,
            at,
            position,
        };
        assert_eq!(run(vec![ins(Anchor::Start, 0)], "ação.txt", 0), "Xação.txt");
        assert_eq!(run(vec![ins(Anchor::End, 0)], "ação.txt", 0), "açãoX.txt");
        assert_eq!(run(vec![ins(Anchor::Index, 3)], "ação.txt", 0), "açXão.txt");
        assert_eq!(
            run(vec![ins(Anchor::FromEnd, 1)], "ação.txt", 0),
            "açãXo.txt"
        );
        assert_eq!(run(vec![ins(Anchor::Index, 99)], "ab", 0), "abX");
    }

    #[test]
    fn insert_modified_date() {
        let r = Rule::Insert {
            source: InsertSource::Modified,
            text: String::new(),
            date_format: "%Y_".into(),
            fallback: false,
            at: Anchor::Start,
            position: 0,
        };
        assert_eq!(run(vec![r], "a.txt", 0), "2023_a.txt");
    }

    /// Minimal JPEG whose EXIF holds only `DateTime`.
    fn jpeg_with_date(date: &str) -> Vec<u8> {
        let mut tiff = b"II*\0\x08\0\0\0\x01\0\x32\x01\x02\0\x14\0\0\0\x1a\0\0\0\0\0\0\0".to_vec();
        tiff.extend_from_slice(date.as_bytes());
        tiff.push(0);
        let mut app1 = b"Exif\0\0".to_vec();
        app1.extend(tiff);
        let mut jpg = vec![0xFF, 0xD8, 0xFF, 0xE1];
        jpg.extend(((app1.len() + 2) as u16).to_be_bytes());
        jpg.extend(app1);
        jpg.extend([0xFF, 0xD9]);
        jpg
    }

    #[test]
    fn extension_from_content() {
        let d = tempfile::tempdir().unwrap();
        let png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";
        let entry =
            |p: &std::path::Path| FileEntry::from_path(p, &std::fs::metadata(p).unwrap()).unwrap();
        let rule = Pipeline::new(&[Step {
            enabled: true,
            only: String::new(),
            rule: Rule::Extension {
                mode: ExtMode::Content,
                value: String::new(),
            },
        }]);
        for (name, want) in [
            ("photo.JPG", "photo.PNG"),
            ("photo.png", "photo.png"),
            ("photo", "photo.png"),
            ("tool_1.0_x86[0]", "tool_1.0_x86[0].png"),
            ("photo.png.jpg", "photo.png"),
            ("photo.gif.jpg", "photo.gif.png"),
            ("v1.2.jpg", "v1.2.png"),
            ("notes.txt", "notes.txt"),
        ] {
            let p = d.path().join(name);
            let bytes: &[u8] = if name == "notes.txt" {
                b"plain text"
            } else {
                png
            };
            std::fs::write(&p, bytes).unwrap();
            assert_eq!(run_on(&rule, &entry(&p), 0), want);
        }
    }

    #[test]
    fn insert_date_taken() {
        let d = tempfile::tempdir().unwrap();
        let photo = d.path().join("IMG_1.jpg");
        let plain = d.path().join("note.txt");
        std::fs::write(&photo, jpeg_with_date("2021:03:04 05:06:07")).unwrap();
        std::fs::write(&plain, "x").unwrap();
        let entry =
            |p: &std::path::Path| FileEntry::from_path(p, &std::fs::metadata(p).unwrap()).unwrap();
        let taken = |fallback| {
            Pipeline::new(&[Step {
                enabled: true,
                only: String::new(),
                rule: Rule::Insert {
                    source: InsertSource::Taken,
                    text: String::new(),
                    date_format: "%Y-%m-%d %H.%M.%S ".into(),
                    fallback,
                    at: Anchor::Start,
                    position: 0,
                },
            }])
        };
        assert_eq!(
            run_on(&taken(false), &entry(&photo), 0),
            "2021-03-04 05.06.07 IMG_1.jpg"
        );
        // No EXIF: unchanged, or the modification date as a fallback.
        assert_eq!(run_on(&taken(false), &entry(&plain), 0), "note.txt");
        let year = Local::now().format("%Y-").to_string();
        assert!(run_on(&taken(true), &entry(&plain), 0).starts_with(&year));
    }

    #[test]
    fn folder_name_and_template() {
        let r = Rule::Number {
            template: "{pasta} {n} {x} {name}".into(),
            start: 1,
            step: 1,
            digits: 2,
            per_folder: false,
            pairs: false,
        };
        // `{n}` inside the current name is not expanded again; unknown keys stay.
        assert_eq!(run(vec![r], "a{n}.txt", 0), "tmp 01 {x} a{n}.txt");
        let ins = Rule::Insert {
            source: InsertSource::Folder,
            text: String::new(),
            date_format: String::new(),
            fallback: false,
            at: Anchor::Start,
            position: 0,
        };
        assert_eq!(run(vec![ins], "a.txt", 0), "tmpa.txt");
    }

    #[test]
    fn folders_keep_dots() {
        let mut f = file("Show.2020");
        (f.stem, f.ext, f.is_dir) = ("Show.2020".into(), String::new(), true);
        let p = Pipeline::new(&[
            Step {
                enabled: true,
                only: String::new(),
                rule: Rule::Extension {
                    mode: ExtMode::Set,
                    value: "jpg".into(),
                },
            },
            Step {
                enabled: true,
                only: String::new(),
                rule: Rule::Replace {
                    find: "w.2".into(),
                    replace: "w (2".into(),
                    case_sensitive: false,
                    first_only: false,
                    target: Target::Full,
                },
            },
            Step {
                enabled: true,
                only: String::new(),
                rule: Rule::Insert {
                    source: InsertSource::Text,
                    text: ")".into(),
                    date_format: String::new(),
                    fallback: false,
                    at: Anchor::End,
                    position: 0,
                },
            },
        ]);
        assert_eq!(run_on(&p, &f, 0), "Show (2020)");
    }

    #[test]
    fn bad_date_format_reported() {
        let steps = vec![Step {
            enabled: true,
            only: String::new(),
            rule: Rule::Insert {
                source: InsertSource::Now,
                text: String::new(),
                date_format: "%Q".into(),
                fallback: false,
                at: Anchor::Start,
                position: 0,
            },
        }];
        assert_eq!(Pipeline::new(&steps).errors.len(), 1);
    }

    #[test]
    fn typed_punctuation_takes_its_stand_ins() {
        let remove = Rule::Remove {
            all_spaces: false,
            extra_spaces: true,
            accents: false,
            digits: false,
            chars: "?".into(),
            leading_number: false,
            max_length: 0,
            target: Target::Name,
        };
        assert_eq!(
            run(vec![remove], "Como lutar o bom combate？ ?.mkv", 0),
            "Como lutar o bom combate.mkv"
        );
        let replace = Rule::Replace {
            find: "Cultural:".into(),
            replace: "Cultural -".into(),
            case_sensitive: false,
            first_only: false,
            target: Target::Name,
        };
        assert_eq!(
            run(vec![replace.clone()], "Revolução Cultural： Visão.mkv", 0),
            "Revolução Cultural - Visão.mkv"
        );
        assert_eq!(
            run(vec![replace], "Revolução Cultural꞉ Visão.mkv", 0),
            "Revolução Cultural - Visão.mkv"
        );
    }

    #[test]
    fn typed_text_finds_every_form_of_it() {
        let replace = |find: &str, by: &str, case_sensitive| Rule::Replace {
            find: find.into(),
            replace: by.into(),
            case_sensitive,
            first_only: false,
            target: Target::Name,
        };
        // Accents written apart from the letter (as macOS keeps names).
        assert_eq!(
            run(
                vec![replace("ção", "cao", true)],
                "Revolu\u{63}\u{327}a\u{303}o.txt",
                0
            ),
            "Revolucao.txt"
        );
        // Full-width letters and ligatures, in any case.
        assert_eq!(
            run(
                vec![replace("file", "x", false)],
                "ＦＩＬＥ \u{fb01}le.txt",
                0
            ),
            "x x.txt"
        );
        // An invisible character in the middle does not hide the word.
        assert_eq!(
            run(
                vec![replace("Marxismo Cultural", "MC", true)],
                "Marxismo \u{200b}Cultural.txt",
                0
            ),
            "MC.txt"
        );
        // Typographic quotes and dashes.
        assert_eq!(
            run(
                vec![replace("don't - x", "ok", true)],
                "Don\u{2019}t \u{2013} x.txt",
                0
            ),
            "Don\u{2019}t \u{2013} x.txt"
        );
        assert_eq!(
            run(
                vec![replace("don't - x", "ok", false)],
                "Don\u{2019}t \u{2013} x.txt",
                0
            ),
            "ok.txt"
        );
        // A special form typed finds only itself.
        assert_eq!(
            run(
                vec![replace("\u{2013}", "-", true)],
                "a - b \u{2013} c.txt",
                0
            ),
            "a - b - c.txt"
        );
        let remove = |chars: &str| Rule::Remove {
            all_spaces: false,
            extra_spaces: true,
            accents: false,
            digits: false,
            chars: chars.into(),
            leading_number: false,
            max_length: 0,
            target: Target::Name,
        };
        assert_eq!(
            run(vec![remove("ç")], "Ac\u{327}a\u{303}o.txt", 0),
            "Aa\u{303}o.txt"
        );
        // Invisible characters go with the extra spaces.
        assert_eq!(
            run(vec![remove("")], "\u{feff}Nome\u{200b} .txt", 0),
            "Nome.txt"
        );
    }

    #[test]
    fn remove_stuff() {
        let r = Rule::Remove {
            all_spaces: false,
            extra_spaces: true,
            accents: true,
            digits: true,
            chars: "_".into(),
            leading_number: false,
            max_length: 0,
            target: Target::Name,
        };
        assert_eq!(
            run(vec![r], "  Canção_01   do  Mês .txt", 0),
            "Cancao do Mes.txt"
        );
        let r = |leading_number, max_length| Rule::Remove {
            all_spaces: false,
            extra_spaces: true,
            accents: false,
            digits: false,
            chars: String::new(),
            leading_number,
            max_length,
            target: Target::Name,
        };
        for (from, to) in [
            ("01 - Song.mp3", "Song.mp3"),
            ("01. Song.mp3", "Song.mp3"),
            ("1-05 Song.mp3", "Song.mp3"),
            ("05_Song.mp3", "Song.mp3"),
            ("3 - - Song.mp3", "Song.mp3"),
            // Not a date, a year or the whole name.
            ("2024-07-15 Trip.jpg", "2024-07-15 Trip.jpg"),
            ("1999 Song.mp3", "1999 Song.mp3"),
            ("01.mp3", "01.mp3"),
            ("Song 01.mp3", "Song 01.mp3"),
        ] {
            assert_eq!(run(vec![r(true, 0)], from, 0), to, "{from}");
        }
        // Cut at a length, without spaces or separators left at the end.
        assert_eq!(
            run(vec![r(false, 10)], "Música de Teste - Parte.flac", 0),
            "Música de.flac"
        );
        assert_eq!(
            run(vec![r(false, 12)], "Abc - Defghij.txt", 0),
            "Abc - Defghi.txt"
        );
        assert_eq!(run(vec![r(false, 6)], "Abc - Def.txt", 0), "Abc.txt");
    }

    #[test]
    fn names_from_a_list() {
        let list = Rule::List {
            names: "Primeiro\n\n  Segundo.mkv  \nTerceiro".into(),
            pairs: false,
        };
        assert_eq!(run(vec![list.clone()], "a.mkv", 0), "Primeiro.mkv");
        // Blank lines skipped; the file's own extension not doubled.
        assert_eq!(run(vec![list.clone()], "b.mkv", 1), "Segundo.mkv");
        // Another extension in the line is part of the name.
        assert_eq!(run(vec![list.clone()], "b.srt", 1), "Segundo.mkv.srt");
        // More files than names: the rest stay.
        assert_eq!(run(vec![list], "d.mkv", 3), "d.mkv");
    }

    #[test]
    fn case_keeps_listed_words() {
        let r = |mode| Rule::Case {
            mode,
            target: Target::Name,
            keep: "swat, dvd".into(),
        };
        assert_eq!(
            run(vec![r(CaseMode::Lower)], "SWAT Kats - S01E01.mkv", 0),
            "SWAT kats - s01e01.mkv"
        );
        assert_eq!(
            run(vec![r(CaseMode::TitleSmart)], "SWAT kats em Dvd.mkv", 0),
            "SWAT Kats em Dvd.mkv"
        );
        // A word only partly typed keeps nothing.
        let part = Rule::Case {
            mode: CaseMode::Lower,
            target: Target::Name,
            keep: "swa".into(),
        };
        assert_eq!(run(vec![part], "SWAT Kats.mkv", 0), "swat kats.mkv");
    }

    #[test]
    fn convert_characters() {
        let r = |mojibake, latin, web: &str| Rule::Convert {
            mojibake,
            latin,
            web: web.into(),
            split_words: false,
            target: Target::Name,
        };
        assert_eq!(
            run(
                vec![r(true, false, "")],
                "02 - CoraÃ§Ã£o de Estudante.mp3",
                0
            ),
            "02 - Coração de Estudante.mp3"
        );
        assert_eq!(
            run(vec![r(false, true, "")], "Кино - Звезда.mp3", 0),
            "Kino - Zvezda.mp3"
        );
        assert_eq!(
            run(
                vec![r(true, false, "-")],
                "Férias em SÃ£o Paulo (2024).JPG",
                0
            ),
            "Ferias-em-Sao-Paulo-2024.JPG"
        );
        let split = Rule::Convert {
            mojibake: false,
            latin: false,
            web: "-".into(),
            split_words: true,
            target: Target::Name,
        };
        assert_eq!(
            run(vec![split], "DougCantDance.mkv", 0),
            "Doug-Cant-Dance.mkv"
        );
    }

    #[test]
    fn remove_range_variants() {
        let rr = |from, fp, ft: &str, to, tp, tt: &str, inclusive| Rule::RemoveRange {
            from,
            from_position: fp,
            from_text: ft.into(),
            to,
            to_position: tp,
            to_text: tt.into(),
            inclusive,
        };
        assert_eq!(
            run(
                vec![rr(Bound::Position, 2, "", Bound::Position, 4, "", false)],
                "abcdef.x",
                0
            ),
            "aef.x"
        );
        assert_eq!(
            run(
                vec![rr(Bound::Text, 0, "[", Bound::Text, 0, "]", true)],
                "show [720p] s01.mkv",
                0
            ),
            "show  s01.mkv"
        );
        assert_eq!(
            run(
                vec![rr(Bound::Text, 0, "[", Bound::Text, 0, "]", false)],
                "show [720p].mkv",
                0
            ),
            "show [].mkv"
        );
        assert_eq!(
            run(
                vec![rr(Bound::Text, 0, " - ", Bound::End, 0, "", true)],
                "Autor - Titulo.txt",
                0
            ),
            "Autor.txt"
        );
        // Missing delimiter: nothing changes.
        assert_eq!(
            run(
                vec![rr(Bound::Text, 0, "{", Bound::End, 0, "", true)],
                "abc.x",
                0
            ),
            "abc.x"
        );
    }

    #[test]
    fn char_at() {
        let c = |position, from_end, only_if: &str, replace: &str| Rule::CharAt {
            position,
            from_end,
            only_if: only_if.into(),
            case_sensitive: false,
            replace: replace.into(),
        };
        assert_eq!(run(vec![c(1, false, "", "Z")], "abc", 0), "Zbc");
        assert_eq!(run(vec![c(1, true, "", "")], "abc", 0), "ab");
        assert_eq!(run(vec![c(2, false, "x", "")], "abc", 0), "abc");
        assert_eq!(run(vec![c(9, false, "", "")], "abc", 0), "abc");
        // "Only if" ignores case unless asked.
        assert_eq!(run(vec![c(1, false, "A", "x")], "abc", 0), "xbc");
        let strict = Rule::CharAt {
            position: 1,
            from_end: false,
            only_if: "A".into(),
            case_sensitive: true,
            replace: "x".into(),
        };
        assert_eq!(run(vec![strict], "abc", 0), "abc");
    }

    #[test]
    fn extension_and_targets() {
        assert_eq!(
            run(
                vec![Rule::Extension {
                    mode: ExtMode::Lower,
                    value: String::new()
                }],
                "A.JPG",
                0
            ),
            "A.jpg"
        );
        assert_eq!(
            run(
                vec![Rule::Extension {
                    mode: ExtMode::Set,
                    value: ".jpeg".into()
                }],
                "A.jpg",
                0
            ),
            "A.jpeg"
        );
        assert_eq!(
            run(
                vec![Rule::Extension {
                    mode: ExtMode::Remove,
                    value: String::new()
                }],
                "A.jpg",
                0
            ),
            "A"
        );
        let full = Rule::Replace {
            find: ".".into(),
            replace: "_".into(),
            case_sensitive: false,
            first_only: false,
            target: Target::Full,
        };
        assert_eq!(run(vec![full], "a.b.c", 0), "a_b_c");
    }

    #[test]
    fn disabled_steps_skipped() {
        let steps = vec![Step {
            enabled: false,
            only: String::new(),
            rule: replace("a", "b", false, false),
        }];
        let f = file("a.txt");
        let (s, _) = Pipeline::new(&steps).run(&Ctx {
            index: 0,
            folder_index: 0,
            pair_index: 0,
            pair_folder_index: 0,
            step_places: None,
            file: &f,
            now: Local::now(),
            movie: None,
            episode: None,
            song: None,
            book: None,
            comic: None,
            comic_folder: None,
            video: None,
            as_folder: false,
            photo: None,
            rom: None,
        });
        assert_eq!(s, "a");
    }

    #[test]
    fn json_roundtrip() {
        let json = r#"[{"enabled":true,"rule":{"type":"replace","find":"a","replace":"b","caseSensitive":true}},
                       {"rule":{"type":"case","mode":"titleSmart"}}]"#;
        let steps: Vec<Step> = serde_json::from_str(json).unwrap();
        assert_eq!(steps.len(), 2);
        assert!(steps[1].enabled);
    }

    #[test]
    fn only_if_is_one_character() {
        let step = |only_if: &str| Step {
            enabled: true,
            only: String::new(),
            rule: Rule::CharAt {
                position: 1,
                from_end: false,
                only_if: only_if.into(),
                case_sensitive: false,
                replace: String::new(),
            },
        };
        assert!(Pipeline::new(&[step("é")]).errors.is_empty());
        assert!(Pipeline::new(&[step("👍🏽")]).errors.is_empty());
        let e = Pipeline::new(&[step("ab")]).errors;
        assert_eq!(e[0].code, "onlyIfOne");
    }
}

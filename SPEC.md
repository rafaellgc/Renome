# Renome — functional specification

Batch file renamer for Linux, Windows and macOS (Rust + Tauri + Svelte).
On macOS it needs version 11 or newer with Safari 16.4 or newer (the
interface runs in the system's WebKit; older ones show a blank window), and
the installer says so (`minimumSystemVersion`).

This document describes **what** the program does, not **how**.

## 1. File list

- "Add" button with three options: files (multiple selection), folders
  (their contents, with subfolders) or folders as items (to rename the
  folders themselves); drag and drop adds files and folder contents.
- A folder's name has no extension: extension rules leave it alone and
  dots in it are kept as text. Folders and files inside them can be renamed
  in the same batch.
- Each file keeps the folder it was added with (its own folder when
  added by itself), for sending to another folder (see 4).
- Hidden files (`.file`, `.git/`; on Windows also files marked hidden or
  system, like `desktop.ini`, and folders marked hidden: Windows marks
  folders with a custom look as system) are left out unless enabled in
  Options; a folder added itself is never left out.
- Files already in the list are ignored.
- Newly added files are selected and the list scrolls to them.
- **List filter**: terms separated by commas/spaces; terms with `*`/`?` are
  patterns (`*.jpg`), the rest look for the text in the name (`holiday`);
  `"quoted words"` look for the phrase; a term starting with `-` hides
  the names it matches (`-*.srt`); case and accents are ignored; `[`,
  `{` and the like are literal. Terms starting with `>`, `<`, `>=`, `<=`
  or `=` are conditions on the file, all of which must hold besides the
  name: a size with its unit (`>700MB`, `<1.5GB`; B/KB/MB/GB/TB, powers
  of 1024, as the list shows sizes; folders never match one) or the
  modification date as a year, month or day (`>=2024`, `<2024-06`,
  `=2024-05-12`; local time; `>2024` is from 2025 on) or how long ago
  (`<7d`, `>2sem`, `>3mes`/`>3mo`, `>1a`/`>1y`; units spelled out in pt,
  en or es also taken; `=` refused; a lone `m`/`M` is neither months nor
  MB, so refused); `-` before one negates it; spaces inside a condition
  are allowed (`> 40 MB`); anything else after the sign is `invalidFilter`.
  `pasta:`/`folder:`/`carpeta:` terms (quoted
  when they have spaces) look in the names of the folders the file is in,
  from the folder it was added with down (`folders_of`): text anywhere in
  them or a wildcard pattern matching one; any of these must match, and
  none of the `-pasta:` ones. Only visible files are renamed, and numbering only counts them.
- Files can be passed on the command line (`renome file1 file2 folder/`).
- Columns: current name, new name, folder, size, modification date (size
  and date are hidden in narrow windows). The right edge of the current
  name, new name and folder headers can be dragged (or moved with the
  arrows when focused; Home or a double-click brings it back) to widen
  that column: at the first drag the three keep their width as their
  least (`minmax(width, fr)`), a widened one gets a fixed width, and the
  list scrolls sideways when they no longer fit. Never saved; dropped
  when the list is emptied (Clear) and on closing.
  Folders are marked with an icon. In changed rows, what was removed from
  the current name and what was added to the new one are highlighted,
  comparing whole words (letters only inside a word that barely changed,
  `Mario` → `Mário`); words that are on both sides but moved are marked
  apart (dotted underline), and the common start and end (the
  extension) are never marked.
- **Optional columns** (☰ button at the left of the header, shown only
  when a column fits the rules in the stack: the music rule's song columns,
  the movie or TV show rule's resolution and codec, Insert's photo date
  when it inserts the date taken; sorted by a column no longer shown, the
  order stays as a manual one; the choice is saved in the settings): a song's artist, album, title, track (`2-05` on
  albums of several discs), year, genre, length and format (`MP3 · 320
  kbps`, `FLAC · 24/96`), a video's resolution and codec, a photo's date
  taken (EXIF; only image formats are opened for it). They sit between
  folder and size; past their minimum widths the list (with its header)
  scrolls sideways. Values are read only for the rows in view, once per
  file (cached with the file; read again when its size or date change),
  and "Export list" adds the columns that are on.
- Sort by clicking a header (click again to reverse): **new name**
  (default; the list re-sorts as the rules change), current name (natural
  order, `2 < 10`), folder, size, date, or an optional column. Sorting by
  an optional column reads every file (in the background, with a "reading
  the files" notice); files without the value go last either way, and
  ties go by album, disc and track (by disc and track when sorting by
  album), so each album stays in order.
- Move items up/down (manual order; unavailable when sorting by new name),
  remove selected, clear all. What the lookups found (movie, episode,
  book, comic, album) goes with the files taken out, and clearing also
  forgets the shows and series picked, so files added again start fresh;
  Ctrl+Z brings it all back with the files.
- Numbering follows the list order (in "new name" mode, the current name order).

## 2. Rules (pipeline)

Transformations are **rules** stacked and applied in sequence to the name. Only one
rule by kind of file (movie, TV show, music, book, comic, photo: each makes
the whole name, and the photo one also names videos) may be in the stack:
with one there, on or off, the others are disabled in the "+ Rule" menu
until it is removed; the subtitle rule goes in once ("already in the
list") and not with music, book, comic or photo, either way ("does not go
with …"); a preset or remembered set with more keeps the first and says
which were left out (`blockedBy`/`oneLookup` in `rules.ts`).
Every rule type and option (name, kind, default by language, the old
name it is still read under, the keys of its label and hint in
`i18n.ts`) is listed in `renome_core::catalog`; saved rules, rule sets and
preset files are brought up to date when read (`migrate_steps`, applied by
`read_settings_file` and `load_preset`), so the page only sees the current
names.
Each rule can be turned on/off, reordered and removed; a rule turned off
is locked (no option changes, no searches) until turned on. The preview updates
live. Rule sets are kept by name in the settings (`ruleSets`: name and steps,
listed alphabetically with their rule count, in the "Sets" menu beside
"+ Rule"): save the current rules under a name (same name, case-insensitive:
asks before replacing), open one in place of the current rules, rename
(inline), delete (asks). A set can also be exported to and imported from a
*preset* (JSON) file.

By default rules act on the name without the extension; text rules can
optionally act only on the extension or on the full name.

Each text rule (not the rules by kind of file) has an "Only on files"
filter (`Step::only`, the list filter's syntax: `srt`, `*.mkv`,
`-trailer`), matched against the file's current name on disk, size and date: files it
does not take pass that rule by unchanged. An invalid one is the rule's
error (`invalidFilter`).

The lookup rules (movie, TV show, book, comic) read and look up the name
the rules above the first of them make, not the name on disk: a
"Replace text" above the comic rule turns an abbreviation into the series
before it is read. The preview sends that name to the app
(`lookupName`) when it differs from the file's.

| Rule | Parameters |
|---|---|
| Replace text | find, replace with, case-sensitive, first occurrence only; what is typed is found in any form it is written in (`text::find_typed`, grapheme by grapheme): a plain character typed finds its compatibility forms (NFKC: `？`, `Ａ`, `ﬁ` for `fi`), the lookalikes put in names instead of signs Windows refuses (`꞉`, `∶`; `text::stand_in`), typographic quotes and dashes, and accents stored apart (NFD); invisible characters (`text::is_invisible`) inside the name do not break a match; a special form typed finds only itself. Regex matches exactly |
| Regular expression | pattern, replacement (`$1`, `${name}`), case-sensitive, first occurrence only |
| Rearrange parts | separator; new order using part numbers and text (`1 - 3 - 2`); the parts of a sample file are shown and can be clicked to build the order. Parts are trimmed; parts left out are removed; names with fewer parts are unchanged |
| Names from a list | the names typed or pasted, one per line, given in the table's order to the files shown (blank lines skipped; more files than names: the rest unchanged); a button, while the box is empty, fills it with the names in the table (without extensions) to edit. The extension stays; a line ending with the file's own extension does not repeat it. Below the card: names for files; with `pairs` (as in Number) a video and its subtitles take one line, the fill-in button lists them once, and the count is of such groups |
| Case | lowercase; UPPERCASE; Sentence case; Title Case; Title Case except connectives (of, the, de, da…; a part after ` - `, `:`, `(`, `.` starts capitalized). Title Case keeps Roman numerals II–XXXIX in capitals (lowercase `vi`/`xi` are words) and leaves words with inner capitals (`iPhone`, `McDonald`) as they are; words to keep as written (comma-separated, typed in any case, empty by default): whole words matching one keep the case they had in the name, in every mode |
| Insert | text, current date, file modification date, date the photo was taken (EXIF; optionally the modification date when missing, otherwise the name is unchanged) or the name of the folder the file is in; configurable date format; at the start, at the end or at a position (from the start or the end) |
| Number | template with `{n}` (number), `{name}` (current name) and `{folder}` (folder name); start, step, minimum digits (zero padding); optionally restart in each folder; "same name with another extension counts as one" (`pairs`, on in rules added from now, off in saved ones): files of a folder with one name before the extension count once (`Ctx::pair_index`/`pair_folder_index`), a subtitle without its language, an edit without its photo's extension and a media server's picture without its kind (`-thumb`, `-poster`, `-fanart`, `-landscape`, `-banner`, `-clearlogo`, `-logo`, `-clearart`, `-disc`, `-backdrop` on JPEG/PNG/WebP/TBN) (`rules::pair_split`); those keep that part after the new name (`Ep 1.pt-BR.srt`, `Ep 1.CR2.xmp`, `Ep 1-thumb.jpg`) |
| Remove | spaces; repeated/leading/trailing spaces; accents (also letters written apart from their base: `ø` → `o`, `ß` → `ss`, `æ` → `ae`, `ł` → `l`, `đ`/`ð` → `d`, `þ` → `th`, `œ` → `oe`, `ı` → `i`, `ħ` → `h`); digits; custom characters (each also takes its other forms, as in Replace: `?` removes `？`, `ç` removes a decomposed `ç`); repeated spaces also drop invisible characters standing alone; the number at the start (up to three digits, an optional `1-` disc before it, and the separator after it: `01 - `, `01. `, `1-05 `; years, dates and a name that is only the number stay); a maximum length in characters (cut at the end, without spaces, dashes, dots or commas left there; 0: no limit) |
| Convert characters | fix broken accents: each run of non-ASCII characters is turned back into the Windows-1252/Latin-1 bytes it was read as and, when those are UTF-8, decoded (up to 3 times, for text broken more than once; `SÃ£o` → `São`, `â€™` → `’`); text that does not decode stays; other alphabets in Latin letters: Cyrillic (Russian, Ukrainian, Belarusian, Serbian, Macedonian letters; `щ` → `shch`, `ъ`/`ь` dropped) and Greek (accents dropped, `ου` → `ou`), a capital as `Sh`, or `SH` inside a word in capitals; a web-safe name: the name in plain Latin letters (as above and with the accents rule's letters), then only ASCII letters, digits and dots, every other run of characters becoming one `-` or `_` (the user's choice), none at the ends; split words run together: a space before a capital after a lowercase letter, or before the last capital of a run followed by a lowercase letter (`HTMLParser` → `HTML Parser`), digits stay with their word; applied before the web-safe name |
| Remove range | from: position N or first occurrence of a text; to: end, position N or occurrence of a text; include the delimiters or not |
| Character at position | position N; optionally only if the current character is X (case-insensitive unless asked); replace with Y or delete |
| Extension | set a new one; lowercase/uppercase; remove; from the content: the extension the file's first bytes call for (pictures, camera RAW, audio, video, PDF, books, archives, Office/OpenDocument, fonts; zips told apart by what they hold: EPUB, Office, pictures only = comic), kept when it already fits (`.nef` is TIFF inside, `.m4b` is MP4), comic extensions turned into the comic one of the real archive (`.cbz` that is RAR → `.cbr`), UPPERCASE kept, split parts (`.r00`, `.001`) never touched; text (UTF-8, UTF-16 with its mark, Windows-1252 without controls) replaces only the extension of a format that is not text (`.pdf` → `.txt`, or `.html`, `.xml`, `.svg`, `.json`, `.srt`, `.vtt`, `.ass`, `.m3u8` when the start tells), never a text one or none; after a dot that starts no extension (`v1.0_x86[0]`) the new one is added; a fitting extension already in the name before the wrong one (one of the content's; for text, a free text format's — `txt`, `nfo`, `csv`, `log`… — or a structured one's only when the content was told as it: `json` valid JSON, `xml`/`opf`/`ncx` XML, `html`, `srt`/`vtt`/`ass`, `m3u`) is kept and the wrong one only taken off (`movie.nfo.pdf` → `movie.nfo`, `photo.png.jpg` → `photo.png`) |
| Movie (TMDB) | template with `{title}`, `{original}`, `{year}`, `{id}`, `{resolution}`, `{video codec}` (default `{title} ({year}) [tmdbid-{id}]`); what `:` becomes (default ` - `); a folder for each movie; save `.nfo` and poster (optionally fanart and logo) next to renamed videos; show the collection's missing movies. See 2.1 |
| TV show (TMDB, AniList) | the source (TMDB, or AniList for anime); the show (name, TMDB or AniList id or link; empty: from the files); template with `{show}`, `{original}`, `{year}`, `{season}`, `{episode}`, `{title}`, `{id}`, `{resolution}`, `{video codec}` (as for movies, see 2.1; not in the show folder) (default `{show} ({year}) - S{season}E{episode} - {title}`); what `:` becomes; show and season folders (show folder template, default `{show} ({year}) [tmdbid-{id}]`); save `.nfo` files and images (optionally fanart and logo); show the missing episodes. See 2.2 |
| Music (tags) | template with `{track}`, `{title}`, `{artist}`, `{album artist}`, `{album}`, `{year}`, `{disc}`, `{genre}`, `{composer}`, `{total tracks}`, `{total discs}`, `{original year}`, `{label}`, `{catalog}`, `{artist sort}`, `{album artist sort}`, `{initial}`, `{format}`, `{bitrate}`, `{sample rate}`, `{bits}` (default `{track} - {title}`); what `:` becomes; disc number in the track on multi-disc albums; fill in from the file name; artist and album folders (default `{album artist}/{album} ({year})`); show the missing tracks. See 2.3 |
| Book (Open Library) | template with `{author}`, `{authors}`, `{author sort}`, `{initial}`, `{title}`, `{original}`, `{year}`, `{edition year}`, `{publisher}`, `{isbn}`, `{series}`, `{volume}`, `{narrator}`, `{part}`, `{id}` (default `{author} - {title} ({year})`); what `:` becomes; author and book folders (default `{author}/{title}`); save the cover and `metadata.opf`; write the details inside EPUBs; show the series' missing volumes; convert books and documents to EPUB, KEPUB, AZW3, FB2, PDF, TXT, Markdown, DOCX or ODT (original kept beside or trashed); audiobooks too (on). See 2.4, 2.4a and 2.4b |
| Comic (ComicInfo.xml, GCD, Metron, Comic Vine, MangaDex, AniList, MangaUpdates) | template with `{series}`, `{series year}`, `{number}`, `{volume}`, `{chapter}`, `{title}`, `{year}`, `{count}`, `{publisher}`, `{writer}`, `{artist}`, `{id}` (default `{series} v{volume} #{number} c{chapter} - {title} ({year})`); what `:` becomes; the series (empty: from the files); the catalogue; series folders (default `{series} ({series year})`); series from the folder; write `ComicInfo.xml` into CBZs (or clear it); publishers to leave out; details typed by hand; convert CBR, CB7, CBT and PDF to CBZ (the original kept beside or deleted); show the missing issues. See 2.5 |

Positions count **visible characters** (Unicode graphemes), starting at 1.

Templates (every rule above with one, file and folder templates alike)
can have **optional parts**: `<...>` is written without the `<>` when
every `{field}` in it has a value, and left out otherwise
(`{album artist}/{album}/<CD{disc}>`, `<{year} - >{title}`). Parts do
not nest and do not span a `/` folder level; a `<...>` with no known
field, or a `<` with no `>` after it, is kept as typed (Windows refuses
`<` and `>` in names anyway, so no name needed them).

A key may name **fallbacks**: `{a|b|c}` is the first of those keys with
a value (`{title|year}`: the title, else the year), empty when all are
empty; unknown choices are skipped, and one with no known key is kept as
typed. It works inside optional parts. `{key:N}` (N from 1 to 9) writes each
whole number in the value with N digits (`{episode:3}`: `001-E002`;
`{track:1}`: `5`), leaving decimals (`12.1`), a disc before a track
(`1-05`) and text without numbers as they are.

**What is already there** is read before searching:
- Movie: the `.nfo` beside the video (`<name>.nfo`, else the folder's
  `movie.nfo`; a movie folder's own `movie.nfo`): a `<movie>` document's
  `uniqueid type="tmdb"`/`tmdbid`, else its IMDb id (`uniqueid
  type="imdb"`, `imdbid`, `id` starting with `tt`), else TMDB movie or
  IMDb title links anywhere in the text (Kodi's link after the document,
  release notes). The TMDB id becomes the guess's id; an IMDb id is
  turned into one with TMDB's `/find` (kept like any answer).
- TV show, when no show is typed: the first `tvshow.nfo` (in a file's
  folder or the one above it) with a TMDB or IMDb id names the show.
- Book: `<name>.opf` beside the book, or `metadata.opf` when the folder
  holds no other book (under 1 MB, with a title or ISBN): its title,
  authors, year, publisher, language and series win over the file's own;
  its ISBNs come first.
- Comic: without a `ComicInfo.xml`, the `MetronInfo.xml` (series name,
  volume, issue count, format, number, stories joined by ` / ` or the
  collection title, cover date, publisher and imprint, credits by role:
  writer/script/story/plot, artist/penciller/illustrator/breakdowns/
  layouts, inker/embellisher/finishes, colorist, letterer, cover, editor,
  translator; arcs, first genre, pages, age rating, series language,
  alternative number, ISBN or UPC, the Comic Vine id); without either, a
  zip's comment with ComicBookInfo 1.x JSON (series, issue, volume,
  title, publisher, publication year and month, issue count, genre,
  language, credits by role).

**More fields** (`fields.rs`; each also in Portuguese and Spanish, an
empty one is empty, not unknown): dates give `{date}` (`2010-05-03`, or
the part known), `{month}` (two digits), `{day}` and the month's name in
the language of the key (`{month name}` May, `{nome do mês}` maio,
`{nombre del mes}` mayo).
- Movie (from the details the collections already fetch, one request per
  chosen movie, kept like any answer): `{genre}`, `{genres}` (three),
  `{country}`, `{language}` (original), `{runtime}` (minutes),
  `{certification}` (the titles' language's country's), `{director}`,
  `{studio}`, `{collection}`, release date.
- TV show (from the show and its episodes): `{network}`, `{genre}`,
  `{genres}`, `{language}`, `{country}`, the episode's air date,
  `{absolute}` (counted from the first episode, specials apart).
- Movie and TV show, from the file's name: `{edition}` (Director's Cut,
  Extended, Unrated, Uncut, Theatrical, Remastered, IMAX, Criterion,
  Special/Ultimate Edition, Final Cut, Anniversary), `{source}` (Remux,
  BluRay, WEB-DL, WEBRip, WEB, HDTV, DVDRip, DVD, HDRip, TVRip, VHSRip)
  and `{release group}` (`[Group]` at the start, or `-GROUP` at the end of
  a name with a source or resolution, not a codec).
- Music: the release date (tags' date, or the MusicBrainz release's).
- Book: `{language}` (two letters), `{pages}` (the edition's found by
  ISBN, else Open Library's median among editions).
- Comic (`ComicInfo.xml`): `{story arc}`, `{imprint}`, `{format}`,
  `{genre}`, `{inker}`, `{colorist}`, `{letterer}`, `{cover artist}`,
  `{editor}`, `{translator}`, `{pages}`, `{age rating}` (not "Unknown"),
  `{language}`, `{alternate series}`, `{alternate number}`, `{gtin}`,
  `{scan info}`, and the cover date (`Year`/`Month`/`Day`, replaced by the
  catalogue issue's cover date). From the name: the scanner is the last
  bracketed note that is not a year, a count, a volume or release words,
  or what follows `--`/`__` (never part of the series); `c2c` and `FCBD`
  are release words.

### 2.1 Movies (TMDB)

- Needs a TMDB API key (v3 key or v4 read token) in Options, plus the
  language of titles (default: the interface's). The key stays in the
  local settings; only the searched title and year (and, for collections,
  the chosen movies' ids) are sent to TMDB.
- Only videos, subtitles and folders take part (looked up and renamed);
  images, `.nfo` and other files stay as they are, even with a match
  kept from before.
- "Search TMDB" looks up the visible files without a movie yet. Title and
  year come from the name: dots and underscores become spaces; the year is
  the last plausible one (1900–next year) with text before it; without a
  year, the title stops at the first release tag (1080p, BluRay, x264…);
  bracketed parts are dropped. Files with the same guess (a movie and its
  subtitles) share one search and one choice.
- Each search asks TMDB by title, and also by title within the year.
  Candidates are ranked by title similarity (ignoring case, accents and
  punctuation, against the localized and the original title) minus a
  penalty for the year difference (±1 year is common and costs little).
  The first one is picked automatically only with (almost) the same title,
  the same year and no close second; otherwise the file waits for the
  user.
- Next to the new name, each file shows ✓ (picked), ? (choose) or ✕ (no
  movie); clicking it opens the review window: candidates with poster,
  title, original title, year and overview; click (or 1–9) to choose, a
  search field to try another title or year, "None of these".
- Files without a movie are left unchanged by the rule. Titles are made
  safe for file names: `:` becomes the chosen text, slashes become
  dashes, `? * < > |` are dropped; empty `()` or `[]` (no year) are
  removed.
- `{resolution}` and `{video codec}` come from the video's main track
  (the largest video track), read from its headers; the format is told
  by the first bytes, not the extension. Matroska/WebM: the segment's
  elements are walked by their headers to the track list (`PixelWidth`,
  `PixelHeight`, `CodecID`); MP4/QuickTime: the top-level boxes to
  `moov`, whose video tracks (`hdlr` `vide`) give the size of their
  first sample description (else the track header) and its format;
  AVI: the video stream's bitmap header (else the main header); MPEG
  program streams and video CDs (RIFF `CDXA`): the first sequence header
  (an extension marks MPEG-2); FLV: `onMetaData`'s `width`/`height` and
  the first video tag. The media data is skipped, not read, and only
  what is needed is parsed, so files cut short or with odd parts
  elsewhere are read; others (TS, WMV, RealMedia, ISO) give empty
  values. The
  resolution is named from the frame: `2160p` (width ≥ 3200 or height ≥
  1800), `1440p` (≥ 2200 or ≥ 1300), `1080p` (≥ 1700 or ≥ 1000), `720p`
  (≥ 1100 or ≥ 700), `576p` (height ≥ 540), `480p` (≥ 460), else the
  height (`360p`), so a film cropped wider keeps its width's name. The
  codec: `H.264`, `HEVC`, `AV1`, `VP9`, `VP8`, `VP6`, `H.263`, `MPEG-4`
  (also DivX/Xvid and Microsoft's), `MPEG-2`, `MPEG-1`, `MJPEG`,
  `ProRes`, else empty. A subtitle takes the video in its folder with the
  same movie (or episode), the one with its name (without the language)
  first, else the only one. A video is read only when the template asks
  for one of these. A dash left at either end of the name is removed.
- "Create a folder for each movie" moves each file with a movie (video
  and subtitles alike) into a folder named after its new name as the
  video's, without the subtitle's language and without the resolution
  and codec (so versions of a movie share it), inside its
  current folder; a file already in a folder with that name stays. When
  the current folder is the movie's own under another name, the new
  folder goes next to it instead. A folder is the movie's own when it is
  named after the movie (its name holds `tmdbid-<id>` of that movie, or its title, guessed like a
  file name, has similarity ≥ 0.8 with the title or original title and
  its year, if any, is within one of the movie's), when it is named like
  the movie's video in it (title guessed from both with similarity ≥ 0.9
  and the same year, if any: a release titled in another language), or
  when it holds, three levels down, only videos of that movie (at least
  one), subtitles, images (jpg, jpeg, png, webp, gif, bmp), `.nfo` and
  `.txt` files, extras and release advertisements (below); and
  in both cases it holds no other movie of the batch and is not one of
  the user's own folders (see 2.2: the home folder and its standard
  folders, a disk's top folder, the file system's). The preview shows the
  folder before the new name; the folder name is
  checked like a file name. Missing folders are created when renaming,
  recorded in the history entry, and removed by undo when left empty.
- Files with a movie, episode, book or comic (found in a catalogue)
  follow it: those named after it (its old stem, then `.`, `-` or a
  space: `Name.nfo`, `Name-poster.jpg`) get its new stem and go where it
  goes, even when a text rule changed their names (a video is never
  parted from its `.nfo` and pictures), and stay with it when it stays
  (a conflict, the same file already there); in a season's own folder
  (only episodes of one show and what goes with them), when its episodes
  go to one new folder the other files go there too (`season.nfo`), the
  show's own (`tvshow.nfo`, `fanart`, `logo`, `banner`, `clearart`,
  `landscape`, `seasonNN-*`) to the show's folder, and they stay when no
  episode moves; such files are never numbered by "number clashes"; and,
  when no rule changed them, in a movie's own folder (as above, with one
  movie), when that movie goes to a new folder (by its rule, or sent to
  another folder), the others go there too (`backdrop.jpg`, `movie.nfo`),
  with their subfolder (`extrafanart/`, two levels at most), when they
  were added with the movie (same folder added) and a player uses them:
  subtitles, `.nfo`, and pictures named as Jellyfin and Kodi read them
  (`poster`, `folder`, `cover`, `fanart`, `backdrop`, `background`,
  `logo`, `clearlogo`, `clearart`, `banner`, `disc`, `landscape`,
  `thumb`, `keyart`, `season…`, `…-poster` and the like, with a number
  after or not); the other texts and pictures in that folder (release
  notes, a "Blu-ray" badge) stay in it, also when the files are sent to
  another folder. Before "send to another folder" places what is left.
- Movie extras (with the movie rule, `extras.rs`): a video in a folder
  named `Making Of`, `Behind The Scenes`, `Bastidores`, `Trailers`,
  `Featurettes`, `Deleted Scenes`, `Cenas deletadas`, `Interviews`,
  `Entrevistas`, `Extras`, `Bonus`, `Special Features` (and the Spanish
  names), or named starting with "making of" followed by a word, or ending
  in Jellyfin's and Plex's suffixes (`-trailer`, `-behindthescenes`,
  `-featurette`, `-deleted`, `-deletedscene`, `-interview`, `-scene`,
  `-short`, `-extra`, `-other`), is a movie's extra: not looked up, not
  counted as a movie of its folder, tagged "extra" in the list. In a
  movie's own folder (above) that moves, it goes with its name to the
  extras folder Jellyfin and Plex read (`behind the scenes`, `trailers`,
  `featurettes`, `deleted scenes`, `interviews`, `scenes`, `shorts`,
  `extras`) inside the movie's new folder; one named after the movie
  (`Movie-trailer.mkv`) gets the movie's new name instead, next to it.
- Release advertisements (with the movie or series rule): `.url`, `.webloc`,
  `.website`; a `.txt` named after a site, or named as a read-me
  (`leia`, `leia-me`, `readme`, `info`, `leeme`…) with a link or a site
  in its first 64 KiB, or a how-to about torrents (named with `torrent`,
  `semear`, `seed`…, or saying "torrent" and seeding or upload in its
  first 64 KiB); an image named after a site; a video under 100 MB
  named after a site (a site's address with at most four words in all),
  not an extra and not matched to a movie or episode. Not looked up,
  tagged "advert" in the list, and they never follow the movie or the
  episodes: they stay in the old folder, renamed by the leftovers rule
  below. Nothing is deleted, unless "send the release's advertisements
  to the Trash" (`trashAds`, movie and series rules) is on: after the
  moves they go to the trash, the old folder whole when nothing else is
  left in it. Sent to another folder, an episode's release folder (not a
  user's own folder; holding, three levels down, only episodes of that
  show, subtitles, images, `.nfo`, `.txt` and advertisements) is handled
  like a movie's own folder: left with files, it is renamed after the
  show's new folder plus the leftovers suffix, where it is.
- With "save .nfo and poster", renaming also writes `<new name>.nfo` next
  to each renamed video, in Kodi format with every field Jellyfin's NFO
  reader takes that TMDB provides: title, originaltitle, year, premiered,
  releasedate, plot, tagline, runtime, rating, votes, mpaa (age rating of
  the language's country: `PG-13` in the US, `BR-12` elsewhere, like
  Jellyfin's own TMDB provider), genre, tag (keywords), country, studio,
  trailer (YouTube, Kodi plugin form), set with `tmdbcolid`, director,
  writer (writing department), tmdbid, imdbid, uniqueid (tmdb, imdb), and
  actor entries with `type` (20 actors with role and photo, 5 producers,
  composers). Images: poster, and optionally fanart (backdrop) and logo
  (PNG title logo in the language, else English); named `poster.jpg`,
  `fanart.jpg`, `logo.png` inside the movie's own folder, else
  `<new name>-poster.jpg` and so on. Existing files are never replaced
  (true of every file written beside others: `.nfo`, images, covers,
  `metadata.opf`, playlists; tags inside songs and details inside CBZ
  and EPUB files, unlike them, are rewritten when they differ, see 2.3,
  2.4 and 2.5).
  They are recorded in the rename's history entry and deleted by its undo.
- Movies whose names are already right (unchanged rows with a movie) get
  the metadata too when renaming: the Rename button counts them and the
  confirmation mentions them. Files that already exist are skipped
  without error (and not downloaded). Without any rename, the created
  files get a history entry of their own ("N metadata files"), undone by
  deleting them.
- A name with `tmdbid-N` (as in `[tmdbid-12345]`) is looked up by that id
  directly, and picked automatically.
- The About tab shows the TMDB logo and notice required by its terms.
- Subtitles (srt, ass, ssa, sub, idx, vtt, sup, smi) keep the language
  and flags at the end of their names (`.pt-BR`, `.eng.forced`: lowercase
  ISO codes, optionally with a region; flags forced, sdh, cc, default,
  full, foreign) after the movie or episode name, each after a dot, flags
  in lower case (`Movie.pt-BR.forced.srt`). The flags forced, sdh, cc and
  foreign are also read after a dash, an underscore or a space
  (`Movie-forced.srt` → `.forced`).

- "Show the collection's missing movies" (on by default; old saved rules
  get it on): for each chosen movie, TMDB is asked once for its
  collection (`/movie/{id}`) and once per collection for its movies
  (`/collection/{id}`); the released movies (release date known and not
  after today) of a collection that no listed video is matched to become
  faded rows like the missing episodes (`year · title`, release date),
  in release order (unknown dates last). The bottom bar counts them;
  clicking saves a CSV (collection, title, release date).

- "Download subtitles" (off; `subtitles`, languages in `subLangs`,
  default the interface's: `pt-BR`, `en` or `es`), for the movie rule and
  the TV show rule on TMDB (not AniList). Sources, each optional, with
  the user's own keys (Options → Subtitles): OpenSubtitles.com (REST API
  `api.opensubtitles.com/api/v1`, `Api-Key` header, `User-Agent: Renome
  v<version>`; with a user name and password it logs in once per
  session, `/login`, and then asks the server the answer names; about
  4 requests a second) and SubDL (`api.subdl.com/api/v1/subtitles`,
  `api_key`; downloads from `dl.subdl.com`, zips) and SubSource
  (`api.subsource.net/api/v1`, `X-API-Key`, 1 request a second; used
  only with a TMDB key too: the movie's or show's IMDb id from TMDB
  `/{movie|tv}/{id}/external_ids`, then `/movies/search?searchType=imdb`
  (`type`, `season`; the entry of the season), then `/subtitles?movieId=
  &language=` per language (`brazilian_portuguese`, `english`,
  `spanish_latin_america`…); `productionType` machine/forced and
  `foreignParts` left out; for an episode, those whose release names
  name another episode; `/subtitles/{id}/download` is a zip, read as
  SubDL's). Languages: typed as
  two-letter codes with an optional region or three-letter ones (`pt-BR`,
  `pob`, `en`, `eng`; unknown ones dropped); OpenSubtitles' codes in
  lower case (`pt-br`), SubDL's upper case (`EN`, `BR_PT`, `PT`,
  `ZH_BG` for Taiwan/Hong Kong).
  - "Search subtitles" (in the rule card, after the TMDB search) looks
    up each visible video matched to a movie (`tmdb_id`) or to one
    episode (`parent_tmdb_id`, `season_number`, `episode_number`; SubDL
    `type=tv`), for the languages it does not have: subtitles beside it
    named after it with a language (`Movie.pt-BR.srt`, `Movie.por.srt`;
    `Movie.srt` without one does not count). Languages found only as
    Matroska subtitle tracks (`Language`/`LanguageBCP47`, `eng` when
    missing; forced tracks left out) are still looked up but come
    unchosen ("has it inside the video", Don't download), to pick one
    for a file beside it all the same. The review opens even when
    nothing was found, to say why. A language without region counts for every
    region; `pob`/`ptb` are `pt-BR`. OpenSubtitles also gets the video's
    hash (size plus the 64-bit little-endian sums of its first and last
    64 KiB; files under 128 KiB have none) and excludes AI- and
    machine-translated subtitles and foreign-parts-only ones; subtitles
    in several files (CD1/CD2) are left out. Searching costs no quota.
    Videos searched for the same movie or episode and languages are not
    searched again.
  - Ranking (per language): same hash first (★, "made for this very
    file"); then the release group (`-GRP` at the end) +40, the same kind
    of source (Blu-ray, WEB, HDTV, DVD families) +30 or another −10, each
    resolution/codec/edition word in common +8, an extended, unrated,
    remastered or IMAX cut on one side only −60, words in common (share
    of the subtitle's) up to +20, trusted uploader +3, hearing impaired
    −12; then downloads up to +10 as ln(1+n)/ln(1+most), against the most
    downloaded of the same service and language (none known, as SubDL:
    +5), and an OpenSubtitles one not exact −0.5, so a tie goes to a
    service without its daily download cap. The best of each language is chosen; the review
    window lists every video with a select per language, labelled with
    the language's name in the interface's language (`Intl.DisplayNames`;
    the code as tooltip, and alone when it has no name), saying that a
    subtitle's name is its video's release (the others,
    "Don't download"), a link to the subtitle's page, the subtitles to
    download and, with an account, OpenSubtitles' downloads left today
    (`/infos/user`), warning when more are chosen than that.
  - Downloads happen after the rename (videos renamed, sent or copied,
    and those keeping their names, which the Rename button counts), with
    the video's new name: `<video name>.<lang>[.sdh].<ext>` (`srt` when
    the file's extension is not a subtitle one). Per language the chosen
    one is tried, then the next ones of that language in order (3 at
    most): a source out of quota or with a wrong key is skipped for the
    rest. Languages go in the order asked; when OpenSubtitles has fewer
    downloads left (`/infos/user`) than the subtitles that would come from
    it, the last ones (last videos, last languages) that SubDL or
    SubSource also has try those first (`spare_quota`). OpenSubtitles: `POST /download` with `file_id` (token when
    logged in) gives a link and the downloads left. SubDL: the zip's
    subtitle (`srt`, `ass`, `ssa`, `vtt`, `sub`; `__MACOSX` copies left
    out); with several, the episode's (number read as in file names,
    `tv::parse`: with the season first, then without it — `E02`,
    `- 02`), then the one sharing most words with the video's name, then
    the largest. A SubDL subtitle listed for several releases (also
    `a;b` in one) is labelled with the one ranking best for the video.
    A text subtitle whose last line (ads dropped) ends over 60 s after
    the video (`video::length`: Matroska segment duration, MP4 `mvhd`,
    AVI `avih`) or before its half is for another cut or frame rate:
    the next one is tried; when none fits, the first is written anyway
    with a warning (it cost a download). Text is saved as UTF-8 (a BOM dropped, UTF-16 with its mark
    decoded, else Windows-1252 when not valid UTF-8). A name that exists
    is never replaced. The files are recorded in the rename's history
    entry (or an entry of their own), so undo deletes them. Failures are
    listed per video and language.

### 2.2 TV shows (TMDB)

- A name made only of bracketed pieces (`[Group][Show (1987)][S03E22]
  [Title][1080p]`, also `【】`) reads the piece with the episode, the
  one before it as the show and the one after as the title (not a release
  tag). The show's year and a `[tmdbid-N]` in the names are kept: an id
  most files carry looks the show up directly (by name if it finds
  nothing).
- Only videos and subtitles take part (looked up and renamed); folders,
  images, `.nfo` and other files stay as they are.
- Same key and language as movies. "Find episodes" first finds the show:
  by id (digits, a `themoviedb.org/tv/N` link or `tmdbid-N`), else by name
  (with an optional year) on TMDB's show search, ranked like movies. An
  exact, unambiguous match is picked automatically; otherwise a window
  lists the shows (poster, name, original name, year, overview) with a
  search field. The same text reuses the show picked for it before.
- With the field empty, the files are first grouped by show, and each
  group is searched in turn (by the text before the episode number most
  of its names share, with their year; by the `[tmdbid-N]` most carry;
  for a folder group, by the folder's name, the one above for a season
  folder). Names go together when their shows are the same (see below)
  or carry the same id. A name without a show joins the group with more
  than half of the named files in its folder (the one above a season
  folder); in a folder without named files, the folder's files make a
  group; otherwise it is left out, and a notice says how many. A group
  whose show cannot be told, or whose window is closed, is skipped; the
  others go on. The rule card lists the shows found.
- Files of another show are left alone (no mark): a `[tmdbid-N]` of
  another id, or a show name that is not the show's. Names are the same
  show when (after dropping the year and tags) their similarity is
  ≥ 0.8, the file's words hold the show's in a row (`Site - Show`), or
  the show's start with the file's (`Show` for `Show: The Series`). The
  show's names: its name and original name, its name in each language
  fetched, its TMDB alternative titles (`append_to_response=
  alternative_titles`) and the text it was searched by (unless an id).
- A name without a show and without an id, outside the show's folder
  (named as for the folders option, or the one above a season folder),
  keeps the numbers' episode only when it has no title or its title
  scores ≥ 0.5 against that episode; otherwise it waits for the user,
  that episode suggested first.
- The show is fetched with all its seasons (`append_to_response`, 20
  seasons per request) in the user's language, in English and in the
  original language. Each episode is named in the first of those with a
  real title (TMDB fills untranslated ones with "Episode N"); all titles
  are kept for matching.
- Numbers read from each name (dots and underscores as spaces), first
  match wins: `S01E02`/`T1 E2` (up to four digits each, so `S2015E05`;
  with `E02`/`-02` for more episodes), `1x02`, `Season 1 Episode 2`
  (also Portuguese, Spanish, French and German words, and `6ª Temporada
  Ep. 2`), an air date `2024.03.15`, `Episode 5`/`Ep 05`/`E05`/`Part 2`,
  else a bare number before any release tag that is not a year. Without a
  season, the folder gives it (`Season 2`, `Temporada 02`, `S02`,
  `Specials` = 0); a bare number in a season folder is the episode (or,
  from 100 up with the folder's season in front, `205` = episode 5). The
  text after the numbers, up to the first release tag and without
  bracketed parts, is the title; the text before, the show.
- Matching: the numbers give candidate episodes that exist in the show:
  season and episode; an episode without season is from the only season,
  else counted straight through the regular seasons; a bare number is
  counted straight through and also read as season and episode (`201` =
  S02E01); for shows with seasons over 99 episodes, only counted straight
  through when that episode exists; with a title, a bare number under 100
  is also that episode of each season (every season in one folder, each
  numbered from 1); an
  air date gives the episodes aired that day. The title is compared with
  every episode's titles (same similarity as movies; the show's name in
  front is ignored).
- Title similarity, here and in the other rules, is the Dice coefficient
  of the letter pairs of both names' words joined (case, accents and
  punctuation ignored): 1 only for the same words, at most 0.99
  otherwise.
- Title similarity (movies, shows) reads Roman numerals up to 39 as
  numbers: `Part II` = `Part 2`.
  - Numbers, no title: one candidate is picked; several wait for the user.
  - Numbers and title: when the title's best episode scores ≥ 0.7, is not
    among the number's candidates and beats them by over 0.2, the file
    waits for the user (a conflict), suggesting the title's episode first.
    Otherwise one candidate is picked, or the best of several when it
    scores ≥ 0.6 and leads by 0.1, or is the very title (1.0) and the
    others are not.
  - Title only: picked when it scores ≥ 0.85 and leads by 0.1; otherwise
    the episodes scoring ≥ 0.4 are suggested.
- Marks and review as for movies (✓, ?, ✕). The review shows what was
  read from the name, the conflict, up to 9 suggestions (still image,
  code, title, air date, overview; 1–9 or Enter for the first) and every
  episode by season (specials last) with a filter by title or code.
  Ctrl+click marks several episodes of one season for a multi-episode
  file. Undecided files read the same way get the same choice.
- Two episodes in one video (`tv::check_length`): with TMDB's episode
  runtimes and the video's length from its headers (MKV, MP4, AVI; a
  subtitle takes its video's), a file found as one episode whose video
  lasts at least 1.6 times that episode's runtime and not within 20 % of
  it, while the runtimes of that episode plus the next one (or the one
  before plus it) are within 20 % of the video, is not settled: both
  pairs that fit come first among the suggestions, and the review says
  how long the video is. Cartoons whose half-hours TMDB lists as two
  segments.
- Each file keeps its show. Searching again skips files already settled
  for the same show.
- Names: two-digit season and episode; several episodes give `01-E02`;
  titles are joined with ` & `; titles are made safe like movie titles;
  a missing title or year leaves no dangling ` - ` or `()`.
- "Show and season folders" moves each file with an episode (not
  folders added as items) into `<root>/<show folder>/Season NN` (`Season
  00` for specials). The root: the parent of the show's current folder,
  when the file is in it or in a season folder inside it (a folder names
  the show when it holds `tmdbid-<id>`, or its title, without year and
  tags, has similarity ≥ 0.8 with the show's name or original name, or
  starts with its words); else the parent of a loose season folder; else
  the file's own folder. A folder also counts as the show's, whatever its
  name, when every video in it (four levels down) is a listed episode of
  that show; never the user's own folders (home, Downloads, Desktop,
  Documents, Videos, Music, Pictures, Public), a disk's top folder (another
  device than its parent) or one right under `/`. A file already there
  stays. The preview shows `<show folder>/Season NN` before the new name;
  each folder name is checked like a file name.
- An old folder that files leave for a new one next to it keeps the files
  that do not leave (extras, a file in conflict or hidden by the filter):
  it is then renamed `<new folder> (<suffix>)` next to the new one (suffix
  in the UI language: "arquivos adicionais", "additional files",
  "archivos adicionales"; skipped if that name exists). This applies to
  every rule that moves files into folders (movie, series, music, book,
  comic): for each moving file, the destination root is the destination
  without the folder levels the rule made; the old and new paths below it
  are compared level by level, and the first level where they differ
  gives the old folder and its new one. Not renamed: a folder differing
  only in case (the same folder where case is ignored); a folder whose
  files go to different new folders; a folder some file goes into or that
  is itself in the list; a folder with fewer levels below the root than
  the new path (`Title` → `Author/Title`), except for episodes (the season
  folder is the extra level); the user's own folders, a disk's top folder
  or one right under `/`. It is an operation of the rename, run after the
  files leave it (shallower), undone with it. The bottom bar shows "N
  folder(s) with leftovers" (tooltip: each folder), and applying always
  asks first, naming the folder and the count, even with confirmation
  off. The result counts files and those folders apart.
- After any rename, the folders files were moved out of are deleted when
  left empty, up to the folder the move happened within (inside a folder
  renamed in the same batch, under its new name). Undo makes them again
  when moving the files back.
- With "save .nfo and images", renaming also writes, for renamed episode
  videos and for unchanged ones with an episode (counted by the Rename
  button and the confirmation, like movies):
  - next to the video: `<name>.nfo` with one `<episodedetails>` per
    episode in the file (title as in the name, showtitle, season,
    episode, aired, premiered, plot, runtime, rating, votes, uniqueid
    tmdb, director, writer, thumb, guest stars as `GuestStar`), and
    `<name>-thumb.jpg` (the first episode's still);
  - in the show's folder (the one above the episode's season folder when
    the folders option moved it there, else the current show folder as
    above, never just whatever folder holds the file; none for loose
    files): `tvshow.nfo`
    (title, originaltitle, showtitle, year, premiered, plot, tagline,
    runtime, rating, votes, mpaa as for movies, status Continuing/Ended/
    Unreleased, genre, tag, studio (networks, then companies), credits
    (creators), trailer, tmdbid, imdb_id, tvdbid, uniqueid tmdb/imdb/tvdb,
    episodeguide in Kodi 20's JSON form, 20 actors from the aggregate
    credits), `poster.jpg`, `seasonNN-poster.jpg`
    (`season-specials-poster.jpg`), and optionally `fanart.jpg` and
    `logo.png`;
  - in a season folder of the same season: `season.nfo` (title, plot,
    premiered, releasedate, seasonnumber).
  Show details and seasons are fetched once per batch. Existing files are
  skipped; created ones are recorded in the rename's history entry (or an
  entry of their own) and deleted by undo.
- The missing rows of every rule (episodes, issues, tracks, movies,
  volumes) have a checkbox beside their count in the bottom bar (on by
  default, saved as `showMissing`): off, the rows leave the list (the
  count and the CSV stay; nothing is searched again).
- "Show the missing episodes" (on by default): the list shows, between
  the files, a faded row for each aired episode (air date known and not
  after today) that no listed video holds, in the seasons at least one
  listed video (after the filter) is matched to; seasons without one are
  skipped. A multi-episode file covers all its episodes; a subtitle alone
  does not. A file renamed by hand in the same folder covers the
  missing item its typed name names (episodes: `S01E05`/`1x05`; issues:
  `#7`, `v07`, `c007`; tracks: the number first; movies, books and issues
  or tracks with a title: the title), for every kind of missing row
  (`notTypedIn` in `missing.ts`). Each row sits before the video with the nearest later
  episode of its season, else after the one with the nearest earlier
  (swapped when sorted backwards); it shows `SxxEyy · title` and the air
  date. These rows cannot be selected (clicks, arrows and Shift ranges
  skip them) and are not counted, renamed or in the list's export; the
  bottom bar says how many episodes are missing. Clicking that count
  saves them to a CSV file (same separator and UTF-8 mark as the list
  export): show (with year), season, episode, code (`S02E04`), title and
  air date (`YYYY-MM-DD`), sorted by show, season and episode. The save
  window starts in the folder the videos share, above a season folder,
  as `Show (Year) - missing episodes.csv` (one show). No extra
  request is made.
- Only the show's name (or id) is sent to TMDB.

- Source (`source`, `tmdb` by default; old rules get it): `anilist`
  looks anime up on AniList with no key (GraphQL; `type: ANIME`,
  formats TV, TV_SHORT, ONA and OVA in the search; entries with a
  PREQUEL relation to a season left out, unless they are all there is).
  The typed text may be an AniList id or `anilist.co/anime/<id>` link
  (then the show is picked by itself). The show is built from the
  entry picked and the SEQUEL chain of seasons (TV, TV_SHORT, ONA; 12 at
  most), one AniList request each, 2 s apart: season n is the nth
  entry; its episodes 1 to `episodes` (while airing, the next airing
  episode minus one); titles from `streamingEpisodes`
  (`Episode N - Title`, by N), else none; air dates from
  `airingSchedule` (50 per entry); an episode it lacks takes the date
  of the one before it, the first one the start date. Name: the typed or guessed name (without a trailing
  `(year)`) when it is one of the first entry's titles or synonyms,
  else English, else romaji; original name native (else romaji);
  aliases every title of every season; extra `genre`, `genres`,
  `country`. The show carries `source: "anilist"`, as do its matches: a
  template's `tmdbid-{` / `tmdbid={` becomes `anilistid-{`, a folder is
  the show's by `anilistid-<id>`, and a `[tmdbid-…]` in a file's name
  does not exclude it. The UI keeps AniList shows under negative keys
  (TMDB's ids may be the same numbers) and the picked shows under
  `source:query`; posters are AniList's whole URLs. No `.nfo` files or
  images (the option is hidden and ignored). Answers kept 7 days at most.

### 2.3 Music (tags)

- With artist and album folders, a folder of loose songs (at least 3
  songs from at least 3 albums, and at least 4 in 5 of those albums with
  only one or two songs there; proportions here and below are exact, with
  no rounding) is a collection: its songs are renamed but stay in it.
- With artist and album folders, a folder whose songs are the folders'
  root (its own songs, or those of its disc folders) and where every
  audio file three levels down is a song of the batch from one album
  (same album artist and album, ignoring case) is that album's folder
  whatever its name (the same goes for a folder of one comic series,
  every comic file in it of that series, and a folder of one book, every
  book file in it that book, same authors and title): the new folders go in its parent instead, and it is
  deleted if left empty (else it keeps its name: it becomes two levels,
  see the leftovers rule). Never the user's own folders, a disk's top
  folder or one right under `/`; never a root reached by names (`Music`
  above `Artist/Album`).
- A song whose tags have no track number keeps the number its name starts
  with. An album (folder + album name) gets one year, its tracks' most
  common, so a reissue's bonus track does not get a folder of its own.
- Tags are read with `lofty` (no audio decoded, no cover art): MP3/MP2
  (ID3v2, ID3v1, APE), FLAC, OGG Vorbis, Opus, Speex, M4A/M4B/M4P/M4R,
  AAC, AIFF, WAV, WavPack, APE, Musepack. Video containers (`mp4`, `m4v`,
  `3gp`) are left out. Each field comes from the first tag that has it,
  the file's main tag first. Read once per file and cached.
- Fields: title, artist, album artist (the artist's when missing),
  album, year (from the date), track and total, disc and total, genre,
  composer, original year (the year of `ORIGINALDATE`/`ORIGINALYEAR`/
  `TDOR`; in templates, the year when missing, and left empty like the
  year beside an album named with one), label, catalog number, artist
  and album artist sort names (`ARTISTSORT`, `ALBUMARTISTSORT`; in
  templates, the name itself when missing, and the album artist's falls
  back to the artist's sort name when the album has no artist of its
  own); `{initial}` is the album artist sort name's first letter,
  capital and without accents (`#` for a digit or sign). From the file,
  not its tags: format (the extension in capitals), bitrate (kbit/s, as
  the reader measures it), sample rate (kHz, `44.1`) and bit depth
  (lossless formats only). A song without a title (after the name fallback, if on) is
  left unchanged and flagged (`untagged`, ✕ in the table, a count in the
  card).
- Names: track with two digits (three when the album or track number
  goes over 99); `disc-track` (`1-01`) when the option is on and the
  album has more than one disc (disc total over 1, or disc over 1;
  `{disc}` is empty on other albums);
  values made safe like movie titles, keeping final dots in file names
  (the extension follows; folder names lose them); empty `()`/`[]` dropped, repeated
  ` - ` separators collapsed, separators at the ends trimmed.
- Album-wide agreement (before naming): songs tagged `Single`/`Singles`
  as album take their title as album. In a folder (disc folders count as
  their parent) of at least 3 songs where more than half share an album
  tag, songs with another album tag whose track number is above that
  album's highest on the same disc (bonus tracks: a single, a soundtrack
  song) take its album, album artist, year and release id. Then songs
  with the same album tag in one folder share: the highest disc number
  as the disc total of those without one (or with a lower one); the most common
  year for those without one; the most common album artist for those
  without one; when none has one, the main artist (`feat.`, `ft.`,
  `featuring`, `with` guests left out) of more than half the songs, else
  `Various Artists`.
- Compilations: an album where fewer than 4 in 5 songs have the album
  artist as main artist is a compilation; there a file template without
  `{artist}` gets `{artist} - ` before `{title}`.
- `{year}` is left empty in a template that also has `{album}` when the
  album already contains a year (19xx/20xx) (`Show 12 (2025-05-04)`).
- Fill in from the name: `01 - Artist - Title`, `01. Title`, `1-05
  Title`, `Artist - Title`, `Title`; album, artist and year from the
  folder (`Artist - Album (1975)`, `Album`), the one above a disc folder
  (`CD2`, `Disc 2`, which gives the disc). Only empty fields are filled.
- Folders: one level per `/` in the folder template (empty levels left
  out). The root: going up from the file's folder past folders that are
  a disc folder, are named (similarity ≥ 0.8, also without year and
  release tags, on both sides) after a level, the album, the album
  artist, the artist, "artist - album" or "album - artist" (or start
  with one of them, also comparing the words without bracketed parts,
  years and dates: `1012 - Concert 2024` for "Show 1012 - Concert 2024
  (2024-10-27)"; or
  are, with similarity ≥ 0.85, a run of at least two of its words, like
  `1037 - Title` for
  "Show 1037 - Title (2025)"), or
  sit inside a folder named after the artist;
  at most one level more than the template has.
- Folders some songs are moved out of (old artist or album folders, below
  their root) are climbed past by other songs whose root they would be,
  so a side project in `Artist [restored]/Side Project` ends up next to
  `Artist`, not inside the emptied folder.
- Collections: when every song going into a root has at least two folder
  levels and more than half have an album name starting with the
  root folder's name (without years and brackets: `Show (1000 - ..)` for
  "Show 1037 - …"), that level is dropped and the albums go straight into
  the root (a song already in its album folder there stays).
- Companions (when the music rule is on, for files no rule changed):
  a file with a song's stem in the same folder (lyrics) gets the song's
  new stem and destination; with folders, other files in a folder whose
  songs (in the list, without conflicts) all go to one place go there
  too, keeping their names (a folder's place is where more than half
  its songs go); files in song-less subfolders of such a
  folder (`Artwork/`, up to two levels) keep their subfolder; files in a
  folder whose song folders are all disc folders going to one place go
  there. Followers that would share a name get ` (<their folder>)`.
- Folder levels that differ only in case across the batch (`artist name`,
  `Artist Name`) are unified, for every rule that moves files: an existing
  folder's spelling, else the most common one (the first on a tie).
- "Create a playlist for each album": after renaming, each folder a
  song went to (the one above, for a disc folder) gets
  `<folder name>.m3u8` (UTF-8, `#EXTM3U`, one
  `#EXTINF:<seconds or -1>,<artist> - <title>` per song, paths relative
  to it, with `/` on every system) listing its songs and those of its
  disc folders, by disc (the disc folder's number, else the tag), track
  number and file name; not when it has fewer than two songs or already
  has a `.m3u` or `.m3u8` (which follows the renames; the summary counts
  those albums); a `.cue` does not stop it. Folders of visible songs that keep
  their names get one too, and count in the Rename button. Recorded in
  the history and deleted by undo.
- MusicBrainz (no key; `User-Agent: Renome/<version> ( <repo> )`; one
  request at a time, at least 2 s apart; a 503, which it also sends when
  shedding load whatever the pace, is retried up to 3 times after its
  `Retry-After`, at least 3 s and at most 60 s): "Search
  MusicBrainz" groups the visible tagged songs in albums (as above, after
  the album-wide agreement), skipping albums already settled. An album
  whose songs all carry the same release id (`MUSICBRAINZ_ALBUMID` and
  its ID3/MP4 forms) is looked up by it and taken when every song
  matches one of its tracks (else it waits for review). Otherwise it is
  searched (`release:"<album>" AND artist:"<album artist>"`, the artist
  left out for Various Artists, 25 results; when nothing is found, once
  more with the album name without bracketed parts, "Album (20th
  Anniversary Edition)" → "Album") and ranked: title similarity
  + 0.6 × artist similarity + 0.3 for the same track count as the songs
  (0.1 when more, −0.2 when fewer) + 0.1 for the same year + 0.05 if
  official + MusicBrainz's score / 2000. The best one is fetched with
  its tracks and picked when every song matches a track and at least
  90 % of the songs with a length are within 5 s of it; otherwise the
  album waits for the user (review: cover from the Cover Art Archive,
  title, artist, date, country, format, label, type, track count
  highlighted when equal to the songs'; a search with artist and album;
  "None" keeps the tags). Songs are matched to tracks by disc (1 when
  missing) and number when the track has the song's title (similarity ≥
  0.6, or ≥ 0.8 without bracketed parts) or length (within 5 s), else by
  title (≥ 0.8), each track once; a song that fits no track keeps its
  tags. "Picked without doubt" also needs every song matched this way.
  A song heard on AcoustID (below) is matched first by its recording.
- Discogs (optional; the user's personal token, set in Options → Discogs
  with a Test button that runs a one-result search, kept in the settings
  and handed to the backend at start and on every change; requests carry
  `Authorization: Discogs token=…` and `User-Agent: Renome/<version>
  +<repo>`, at least 1.1 s apart; 429 is retried twice after 20 s;
  401/403 is "invalid token"). With a token, an album MusicBrainz finds
  nothing for (after the bracket-less retry) is searched on Discogs
  (`/database/search`, `type=release`, `release_title` and `artist`,
  the artist left out for Various Artists, 25 results; when nothing is
  found, once more as free text `q="<artist> <album>"`), ranked as
  above (the search gives no track counts) and the best fetched
  (`/releases/<id>`, and its master's year, `/masters/<id>`, as the
  original year; both kept for the session) and picked under the same
  rule. Releases are read as MusicBrainz's, with ids `discogs:<n>` (tracks
  `discogs:<n>:<disc>-<position>`): artists as credited (`anv`, else the
  name without Discogs' `(2)`; "Various" → Various Artists) joined as
  Discogs joins them; `released` with its zero parts dropped
  (`1987-07-00` → `1987-07`), else the year; headings left out; an index
  track's parts are tracks of their own (`Work: Part`) unless their
  positions end in a letter (`3a`, `3b`: one track, its length the sum);
  tracks whose positions are parts of one (`12.1`, `12.2`, or `3a`, `3b`
  outside an index) are one track, titled `Part / Part`, its length the
  sum; the disc from the position (`1-05`, `CD2-3`, `CD2.1`), else disc 1
  (vinyl sides `A1`, `B2` number on as one disc), positions renumbered
  1, 2, 3… per disc; durations `m:ss`/`h:mm:ss`; labels (without
  `(n)`) and catalog numbers (not "none"); the barcode's digits; styles
  then genres as genres; no country in the tags (Discogs names
  countries, not codes). The review offers MusicBrainz or Discogs for a
  typed search when a token is set (Discogs by default when the album's
  release is Discogs'); Discogs candidates show the search's thumbnail
  and a "Discogs" label, and no track count. The cover (`cover.jpg` and
  the embedded one) is the release's primary image (else its first), as
  Discogs serves it (about 600 px); the embedded one is made smaller to
  the cover size chosen (500 or 250 px, JPEG quality 90, with the `image`
  crate), never larger.
  Writing tags from a Discogs release writes no MusicBrainz ids, and a
  match from Discogs does not call for writing because the tags lack its
  id. Credited in Help with Discogs' notice (not affiliated, sponsored or
  endorsed; trademark of Zink Media, LLC). Identifying by sound uses only
  MusicBrainz. Only the artist and album name are sent.
- "Identify by sound (AcoustID)", on by default: after the search, the
  songs of albums without a release picked (none found, or in doubt) and
  the visible songs without a title in their tags (even with one taken
  from the file name, which is only a guess) are identified by their
  sound; for an album the search had candidates for, what was heard
  counts only when it picks a release for some of its songs, else the
  search's candidates stay. Each one's first 120 s are
  decoded (`symphonia`: MP3, FLAC, Ogg Vorbis, MP4/M4A with AAC or ALAC,
  WAV, AIFF; others, such as Opus, are not heard) and fingerprinted
  (`rusty-chromaprint`, Chromaprint's default algorithm, compressed and
  base64url-encoded as `fpcalc` does); fingerprint and length go to
  AcoustID (`/v2/lookup`, POST, Renome's application key, one request
  every 0.4 s; 429/503, a failed connection and a timeout retried 3
  times after 3 s; an invalid key, or a network error that lasts, stops
  the listening and is reported). Answers with a
  score ≥ 0.5 count; of their recordings, those linked by at least half
  as many submissions (`sources`) as the most linked one (a fingerprint
  is sometimes linked to other songs too), with the releases they are on.
  Each folder's songs (its disc folders' too) are then split among
  releases: again and again, the release preferred for the songs still
  without one takes those of them it has, preferring one with at least
  half of the folder's songs (and more than one), then an album of the
  artist's own (type Album, no secondary type), then more of the songs,
  then a track count nearest the folder's song count, then the earliest
  date, then the order AcoustID gave (so ties go the same way every
  time). The releases with all of an album's songs are its candidates.
  When the first release takes at least half of a folder's songs (of
  two or more), the folder is that album: its other songs join it when
  their tags fit one of its tracks (as in the matching above; a
  remaster is often heard as the original recording).
  The first is fetched from MusicBrainz and picked as above (every song
  matched, lengths agreeing); otherwise the album waits for review
  ("By sound" shows the release heard; songs nothing was heard for are
  "not recognised"). The recordings heard are kept for the session, so
  a release chosen in the review is matched by them too. A song without
  a title is named from its release once matched.
- A matched song takes the release's title (track), artist (the track's
  artist credit, else the release's), album artist (release credit),
  album, year (release date), track and disc numbers and totals, and,
  when the release has them, the original year (release group's first
  release), the first label and catalog number (not `[none]`) and the
  artist and album artist sort names (each credited artist's sort name
  with the join phrases; none when one lacks it), in place of its tags,
  before the album-wide agreement. Typographic
  punctuation is made plain (U+2010/2011 hyphens, curly quotes, `…`);
  dashes stay.
- "Save the album's cover": after renaming, `cover.jpg` (front, 1200 px)
  in the folder each album with a release ends up in (the one most of
  its renamed songs went to, so a song left behind by a conflict does not
  keep the cover in the old folder; `flow::music::cover_items`, shared by
  the window and renome-cli), unless it has a
  `cover.*`, `folder.*` or `front.*` file (an HTTP 5xx from the archive
  is retried once after 3 s); a release without artwork (a cassette
  edition, say) takes its release group's front; albums whose songs keep their
  names count in the Rename button too, when their folder has no cover yet
  (asked of the disk, `cover_dirs`). Recorded in the history and
  deleted by undo.
- "Write the tags into the files" (off by default), after renaming:
  each song matched to a release (moved or not; those keeping their
  names count in the Rename button when their tags differ in title,
  artist, album artist, album, year, track/disc numbers and totals or
  release id) gets title, artist, album artist, album, date (release
  date, else year), track and disc numbers and totals, and the
  MusicBrainz release, recording, release track, release group, artist
  and album artist ids; and, from the release looked up once more in
  full (labels, ISRCs, genres, recording, work and artist relationships):
  original date (release group's first release), labels, catalog
  numbers (not `[none]`), barcode, country, release type (primary and
  secondary, lower case), medium format, disc subtitle, ISRCs, genres
  (the recording's, else the release's, else the group's; the 3 most
  voted, first letter upper case), language (not `zxx`) and script,
  the works' composers, lyricists and writers, the recording's
  producers, arrangers, mixers and engineers, artist and album artist
  sort names, work ids, and each credited artist (`ARTISTS`,
  `ALBUMARTISTS`). The main tag (ID3v2, written as v2.3, for MP3, where
  several values of a field (genres, composers…) are joined into one,
  `Rock; Pop`, since v2.3 readers take one value a frame (the credits'
  pairs excepted),
  and the fields v2.3 has no frame of its own for (script, writer, artist
  sort, disc subtitle) go to `TXXX` frames `SCRIPT`, `WRITER`,
  `ARTISTSORT`, `DISCSUBTITLE`, read back as those fields; the label,
  written to `TPUB`, is read back from it;
  Vorbis comments for FLAC, Ogg Vorbis and Opus; ilst for M4A, with
  writer and arranger as freeform `----:com.apple.iTunes:WRITER` and
  `ARRANGER` atoms; other
  formats are reported as not writable) is split with `lofty` into the
  fields it knows and the rest, edited and merged back, so other fields
  and frames stay. A song whose fields (and cover) are already those is
  not written. "Delete the other tags" (on by default with it) rebuilds
  the tag from those fields and lyrics, ReplayGain, BPM, genre,
  composer, lyricist and the encoder (plus a Vorbis `CUESHEET`), and
  drops an MP3's ID3v1 and APE tags; the items removed are kept for
  undo (Vorbis comments whole; ID3v2 user texts `TXXX` and MP4 text
  atoms lofty does not map, by description or identifier; other such
  ID3v2 frames and MP4 atoms, and ID3v1/APE, are not). A matched song with anything else in its
  tags counts as pending in the Rename button. "Include the cover in the files" (on by default with it)
  removes every embedded picture and adds the release's front (as for
  `cover.jpg`, else the folder's `cover`/`folder`/`front` image), at
  the size chosen: 1200 px by default, or the archive's 500 or 250 px
  thumbnails (a folder image goes in as it is). The
  file is copied beside itself (`.<name>.renome-tags`), written, synced
  and renamed over the original; the modification date changes (media
  servers rescan by it). The fields' old values and the pictures removed
  (kept once each, by content hash, in the entry's `<id>.files/`) go to
  the rename's history entry (or one of their own); undo puts them back
  before moving files back, and keeps the entry pending if that fails.
  Each song is noted next to the entry before it is written and, with
  what it held, after; if the program stops in between, the next start
  deletes the copies left beside songs and puts the songs written into
  the entry, to undo (an undo of tags is noted the same way, for its
  copies).
- "Edit the details (N selected)" (`DetailsEdit.svelte`, shared with
  the comic rule): for the songs selected in the list, a window with
  title, artist, album artist, genre, album, year, track, total tracks,
  disc and total discs, prefilled from the release match, else the song's
  own tags as the rule reads them (`song_own_tags`, with "Fill in from the
  file name when a tag is missing" when on); with several, a field with
  different values shows empty and only the fields typed in are applied to all. The result goes
  into `Music.edits` (per path, for the session), which override the
  release matches in `view.songs` (naming, `retag`, tag writing). Changing
  album or album artist, or editing a song with no release, makes it
  `typed`: its release ids are cleared, writing removes the MusicBrainz
  ids from the tags, no release is fetched (the cover comes only from the
  folder) and `differs` ignores the release id. A typed genre is written
  (`Genre`) and counts over the release's genres. Clear and removing
  files forget them; Ctrl+Z after those brings them back with the rest.
- "Show the missing tracks" (on by default; old saved rules get it on):
  for each album with a release (picked or chosen), the release's tracks
  no listed song is matched to become faded rows like the missing
  episodes (`05 · title`, `2-05` with more than one disc), in the
  release's order. The track list comes with the lookup and the choice:
  no extra request. The bottom bar counts them; clicking saves a CSV
  (album as `album artist - album (year)`, disc, track, title).
- Only the album and artist names (and release ids) are sent to
  MusicBrainz; to AcoustID, only each song's fingerprint and length.
- The files' audio is never changed, nor their tags unless "Write the
  tags" is on (cue sheets and playlists that list them are updated,
  see 4).

### 2.4 Books (Open Library, Google Books, BrasilAPI)

- Applies to EPUB, KEPUB, MOBI, AZW, AZW3, PRC, PDF, FB2 and DjVu files.
  Each file's details are read: EPUB package document (EPUB 2/3, series
  from the `calibre:series` meta or `belongs-to-collection`), MOBI/AZW3
  header and EXTH records, PDF Info dictionary and XMP, FB2 description.
  Without an ISBN in the details, the text of the first and last pages
  (EPUB spine, PDF pages) is searched for one. Titles programs put in by
  themselves (`Microsoft Word - …`, `Untitled`) and placeholder authors
  are dropped; several authors in one field (`A;B;translation by C`) are
  split and roles left out; accents are composed (NFC).
- The file name is read too: `Author - Title`, `Title - Author` (both
  readings are tried), `Title by Author`, a year in brackets, a number in
  a series, ISBNs; site marks (`z-lib`, `libgen`…) are ignored and `_`
  stands for `:`.
- Searches, in order, until one is a safe pick: each ISBN on Open
  Library; `title:(…) author:(surname)` for the readings; plain words;
  then the author's best-known books (the author found with Open
  Library's author search: all name words, the same name before longer
  ones, then most works; the surname alone as a fallback). An ISBN Open
  Library does not know is looked up on Google Books (with the user's
  key; `q=isbn:…`), else on BrasilAPI; that edition is joined
  with the work Open Library has when the search finds it (first year,
  original title, cover).
- Google Books (optional; the user's API key, set with
  `google_books_key`, checked with `isbn:9780306406157`; `gbBadKey` for
  `keyInvalid`/400/401/403, `gbBusy` for a used-up daily quota or 429):
  `GET /books/v1/volumes` with `maxResults=10`, `printType=books`,
  requests 0.5 s apart, answers kept only for the session (Google's
  terms bind keeping to its cache headers, which allow none; nothing on
  disk). Without an ISBN, a book Open Library does not pick by itself
  (or one Open Library fails on) is searched as `intitle:<words>
  inauthor:<surname>` with `langRestrict` (the titles' language), then
  without it, for the first two readings, until one fits. A volume
  becomes a candidate (`source: google`): title (NFC), authors, publisher,
  edition year from `publishedDate`, ISBN (the one searched, else its
  ISBN-13, or its ISBN-10 made 13), language (`pt-BR` → `pt`), pages,
  cover (`imageLinks.thumbnail`, HTTPS, no `edge=curl`, `zoom=1`; saved
  at `zoom=0`, about 800 px wide), description. By ISBN it is the edition
  (`exact`, safe when plausible). By title it fits when the title fits
  (≥ 0.95) and the author does (≥ 0.5; with no author to compare, an
  exact title); one that is the same book as an Open Library candidate
  (title fit ≥ 0.9, author ≥ 0.5 or unknown) only fills that one's empty
  publisher, pages, ISBN, cover and description; the others, if they fit
  or are by the author with a title fit of 0.6 or more, follow Open
  Library's, best first, one per book. With nothing from Open Library,
  the best one is a safe pick when it fits, has an author and no other
  is within 0.1 (but the same book). The cover saved is Open Library's,
  else Google's; Google's description goes into `metadata.opf` when the
  work has none. A Google candidate found by title has no `year` (first
  publication), and, not being `exact`, its edition year, publisher and
  ISBN are not used in the name or `metadata.opf`. BrasilAPI candidates
  carry `source: brasilapi`.
- Ranking: title fit (also without subtitles), author fit (the surname
  and the first name must match, initials too: `C. S. X` is not
  `X Carroll`), popularity, Open Library's order. Results by someone else
  that match only a word or two of the title are left out. An edition
  found by ISBN is picked by itself only when its title and author are
  plausibly the file's (an ISBN read from the text may be another
  book's) and it has an author.
- The title is the file's own when it names the same book (its author,
  series and number in the series removed; a subtitle only it has goes),
  else the catalogue's (article moved to the end put back in front, the
  author's name in front removed, and short words the file's name writes
  in capitals among lowercase ones written so: `EUA`, `URSS`, `II`, not
  a run of capitals like `O SEGREDO DOS`); notes of the edition's language
  (`Portuguese Edition`) are dropped. The file's spelling of the author
  is kept, and across the batch each author gets one spelling (initial
  of the first name and surname; the most used one, not in capitals).
- A first-publication year after the edition stored in the file is
  dropped. The publisher, ISBN and edition year come from the edition
  only when it was found by ISBN.
- Template keys (also in Portuguese and Spanish): `{author}`,
  `{authors}`, `{author sort}` (`Surname, Name`), `{initial}`, `{title}`,
  `{original title}`, `{year}`, `{edition year}`, `{publisher}`,
  `{isbn}`, `{series}`, `{volume}` (two digits), `{id}`. Optional
  folders (default `{author}/{title}`, folder names without a final dot)
  reuse folders already named after the book or its author. Optionally
  `cover.jpg` and an OPF `metadata.opf` (or `<name>.jpg`/`.opf` without
  folders) are saved; existing files are kept; undo deletes them.
- "Show the series' missing volumes" (on by default; old saved rules get
  it on): no catalogue lists a series' books, so, as with MangaDex, for
  each series (name compared without case, accents or punctuation) with
  a looked-up book whose details give the series and whose details or
  name give a number, the whole
  numbers from 1 to the highest one held that no book has become faded
  rows (`3`); fractional numbers (`2.5`) neither fill nor open a gap.
  The bottom bar counts them; clicking saves a CSV (series, volume).
- "Write the details inside the EPUB" (off by default): for looked-up
  EPUB/KEPUB files (zips by content) the package document named by
  `META-INF/container.xml` is edited in place, by byte ranges, leaving
  everything else as written: the main `dc:title`, the authors
  (`dc:creator` with no role or `aut`; extra ones removed with their
  `refines` metas, a renamed one loses its `file-as`), the first
  non-modification `dc:date` (kept when it starts with the year), the
  first `dc:publisher` and `dc:language` (kept when the main subtag is the
  same), an ISBN (kept when any identifier is it; else a non-unique ISBN
  identifier is rewritten, else `urn:isbn:` is added; the package's
  unique identifier is never touched), and the series (`calibre:series`
  metas and/or EPUB 3 `belongs-to-collection` + `group-position`,
  updated where present, else added: the first form always, both in EPUB
  3). New elements use the document's prefix for Dublin Core (declaring
  it when absent), go before `</metadata>` with the children's
  indentation. Nothing changes → the file is not written. EPUBs with
  `META-INF/rights.xml` or content encrypted by anything but font
  obfuscation (DRM) are refused (`epubDrm`). Writing works like the
  comics' (see 2.5), with the same history, recovery and undo.
- The same option ("Write the details inside the book") also covers
  FB2 and Kindle files (`bookmeta`): Kindle (MOBI, AZW3, AZW, PRC; Palm
  database `BOOKMOBI`, unencrypted): each header record (record 0 and,
  in a combined book, the KF8 one EXTH 121 names) gets its EXTH records
  100 (one per author), 101, 104, 106 (year), 503 (title), 524
  (language) replaced, others kept, the full name rewritten in the
  header's text encoding (UTF-8 or Windows-1252), the bytes after the old
  name kept (or as much zero padding), the EXTH flag set; the database's
  record offsets are recomputed, every other record copied as it is.
  FB2: decoded in the encoding its XML declaration names, `title-info`
  rebuilt in schema order (genre, author, book-title, annotation,
  keywords, date, coverpage, lang, src-lang, translator, sequence; ours
  replace author — `first-name`/`last-name`, one word `nickname` —,
  book-title, date, lang, sequence with a whole-number `number`), the
  same for `publish-info` (publisher, year, isbn; added after
  `document-info` when absent), the result parsed again, encoded back in
  its encoding (characters it lacks as numeric references). Both are
  written whole to a temporary file that takes the book's place, the old
  file copied into the history entry's folder (`Backup.saved`, restored
  by copying it back the same way).
- "Upgrade EPUB 2 to EPUB 3" and "Shrink large EPUB pictures" (off by
  default; `bookmeta::polish`, for EPUBs renamed or already named right,
  with the details written in the same pass when that option is on too):
  the zip is written anew in the same entry order (raw copies, the OPF
  and replaced pictures written; `mimetype` stays first and stored).
  EPUB 3: only for `version="2.x"` packages with an NCX; `version`
  becomes `3.0`, a `nav.xhtml` (or `navN.xhtml`) beside the OPF is made
  from the NCX's `navMap` (nested `ol`, depth ≤ 8, links rebased from the
  NCX's folder) with `properties="nav"`, the cover item named by `meta
  name="cover"` gets `properties="cover-image"`, a `dcterms:modified` is
  added; the NCX and the spine's `toc` stay. Shrink: manifest JPEG/PNG
  items over 1600 px on the long side are resized (Lanczos3), JPEGs over
  300 KB re-encoded at quality 85 (on white), PNGs re-encoded at best
  compression; each kept only when ≥10% smaller, stored uncompressed in
  the zip. The written zip is opened again before it replaces the book;
  locked EPUBs (`drm::epub_locked`) refused; over 1 GB refused. Undo:
  `Backup.saved` (the whole old file). Undo restores an entry's
  backups last-written first, so a file changed twice gets its first
  state back. Real probe: 60 EPUBs polished (with details), 60 AZW3 and
  60 FB2 made from them and 26 MOBI given details: all read back with
  the details and the same text, all undone byte for byte.
- "Edit the details (N selected)" (`DetailsEdit.svelte`, shared with
  the comic and music rules): for the books selected in the list, a window
  with title, authors (`;`-separated), year, publisher, language, series,
  number in the series and ISBN, prefilled from the chosen book, else the
  file's own guess (`book_guesses`: its details and name, as a search
  would read them). The result goes into `Books.edits` (per path, for the
  session), which override the chosen books in `view.books` (naming) and
  count as a match for "Save the cover", "Save the book's details" and
  "Write the details inside the EPUB". A typed year sets `year` and clears
  `editionYear`. Changing title or authors clears `work`: no Open Library
  description, and the chosen book's cover and description are not used.
  Clear and removing files forget them; Ctrl+Z after those brings them
  back with the rest.
- Only the searched title, author and ISBN are sent to Open Library and
  Google Books, and only the ISBN to BrasilAPI. Without the option above the book files are
  never changed.

### 2.4a Audiobooks (`audiobook`)

The book rule's option `audiobooks` (TS only, default on) takes audio files
(`music::is_audio`, `.m4b` included) as audiobooks.

- `audiobook::group` (command `audiobook_groups`): files of a folder with
  the same album tag (or none) are one book; a disc folder (`CD1`,
  `Disc 2`, `music::disc_folder`) counts as its parent (`book_dir`); an
  `.m4b` without album is a book of its own. Order: disc (tag, else disc
  folder), track, natural name. Title: album (junk words such as
  `(Unabridged)`, `[64kbps]`, `audiobook` removed), else the folder name
  (the file's for one file) read like a book name (`books::guess_name`);
  author: album artist, artist, else the name; year: tags, else the name;
  narrator: `{Name}` or `narrated by`/`narrado por`/`read by` in the name,
  else the composer when it is not the author; series and index: the
  movement name and number (`MVNM`/`MVIN`, `©mvn`/`©mvi`).
- The page looks each book up once (its first file, with the name
  `Author - Title (Year)`), and gives every file of it the match plus
  `narrator`, `part` (from 1) and `parts` (0 for one file); series from
  the tags when the catalogue gives none. The details window edits a
  book's files together. Cover and `metadata.opf` only for the first
  file. Turning the option off drops the audio matches.
- `BookMatch.narrator/part/parts`; keys `{narrator}`/`{narrador}`,
  `{part}`/`{parte}` (two digits, more for 100+ parts). Without `{part}`
  in the template a multi-file book's names get ` - NN` appended; folder
  levels never get a part.
- Folders: the library root is computed from `book_dir`; with audio
  matches `place_own_folders` counts audio files as the kind and disc
  folders as sub-levels, so a folder holding only that book (and its disc
  folders) is left for `Author/Title`; `follow_works` moves the other
  files of an audiobook's own folder (cover, `.cue`, booklet) along.
- Options `audioTags`/`audioClean` (TS only, off): after the renames and
  the book sidecars, command `write_audiobook_tags` writes
  `tagwrite::audiobook_fields` into each audio file (`tagwrite::write`,
  backed up in the history like songs' tags): Title `Title - NN` (multi-
  file), Album, Artist and AlbumArtist (authors), Composer (narrator),
  Date (year), Genre `Audiobook`, Label (publisher), Language, Comment
  (synopsis: the choice's, else the Open Library work's), Movement and
  MovementNumber (series, whole numbers only), Track/TrackTotal (part).
  `Field::Comment/Movement/MovementNumber` are in `tagwrite::AUDIOBOOK`,
  not `ALL`: cleaning a song still drops comments; cleaning keeps any
  field the write itself sets. Cover: the catalogue's (once per book),
  else the folder's, through `embeddable_cover` (1200 px max, JPEG when
  resized). `.m4b` is writable (MP4).

### 2.4b Book conversion (`bookconv`)

- Rule option `convertTo` (`epub`, `kepub`, `azw3`, `fb2`, `pdf`, `txt`, `md`, `docx`, `odt`; empty: none) and
  `original` (`keep` | `delete`, app side). Optional `model` (window
  only, "Any" by default): the reader the books are for, from the comic
  rule's list (`readers.ts`, without sizes); formats it does not open as
  it comes are marked in the menu and warned about (not hidden),
  `otherReaderApps` takes that away; with PDF its screen sets the page size. Files taking part: book
  extensions plus `docx`, `odt`, `rtf`, `txt`, `html`, `htm`, `xhtml`,
  `htmlz`, `fbz`. `FileEntry::book_source` caches what the content is
  (`bookconv::source_of`: magic bytes, zip member names, XML root) and
  whether DRM locks it (`bookconv::drm`). `rules::converts_book`: readable
  source, not locked, `Target::takes` (not the same format; a KF8 file is
  not made AZW3 again). The plan names such files with the target's
  extension (`PreviewItem.book_to`); locked ones get `drm: true` (tag
  "DRM") and keep their extension. `model` and `otherReaderApps` are
  hidden for `txt`, `docx`, `odt` and `md` (a reader's screen means
  nothing to them); the window shows what each loses instead
  (`bookTxtLoses`, `bookDocxLoses`, `bookOdtLoses`, `bookMdLoses`; for
  KEPUB, what it is, `bookKepubHint`).
- After renaming, `write_inside` jobs with `bookTo` convert in place:
  `bookconv::convert` reads the file into a `Book` (chapters of clean
  XHTML, resources, CSS, table of contents, cover, details, fixed-layout
  flag), applies the chosen/typed details (`with_values`), fills an empty
  title from the name, drops links to missing ids, makes ids valid XML
  names (`id_…`, links and contents updated), guesses an empty language
  from the text (whatlang, reliable answers only; readers such as the
  Kindle refuse a book without one), takes chapter titles from the table
  of contents, writes `.name.renome-tags`, then the
  original steps aside with its real extension (`source_ext`) and the new
  file takes the name (`finish`, the comic converter's pattern; undo via
  `Backup.converted`; a trashed original makes undo give the old name the
  new extension). Errors: `bookFormat`, `bookDrm`, `bookBroken`,
  `convertTaken`, `pdfPrint`; a failed conversion takes its extension
  back (`History::retarget`).
- DRM (`drm.rs`), never opened: EPUB with `rights.xml`, `sinf.xml`,
  `license.lcpl` or an `encryption.xml` encrypting more than fonts (the
  IDPF/Adobe font obfuscation algorithms alone are not DRM; those fonts
  are left out); Kindle record 0 encryption type ≠ 0; KFX `\xeaDRMION`;
  PDF with `/Encrypt` anywhere in a file up to 4 MB, else its first and
  last megabyte.
- Readers: `xhtml.rs` (HTML read by html5ever's standard tree builder
  into our own tree, after XHTML's empty tags `<x/>` and MOBI's
  `<mbp:pagebreak>` are closed and stray-`</p>` empty paragraphs
  dropped; XML (FB2, Office) by our own forgiving builder; writer keeps a fixed
  element set, safe attributes, `epub:type`, styles limited to alignment,
  emphasis, indents in em/%, breaks; old `<font size>`, `<center>`,
  `<tt>`, MOBI `<p width|height>`, SVG-wrapped pictures; drops `hidden`
  and landmark/page-list navs; `tidy` splits inline elements holding
  blocks, wraps loose list/table content); `epub_in.rs` (one chapter per
  spine file, own CSS with `url()` rewritten, classes kept, nav/NCX,
  cover, fixed layout); `fb2.rs` (title-info/publish-info, sections →
  chapters and headings, epigraphs, poems, cites, tables, notes body →
  notes chapter with back links, base64 binaries; FBZ); `office.rs` (DOCX:
  styles with `basedOn`, heading names/outline levels, numbering →
  `ol`/`ul` nesting, runs b/i/u/strike/smallCaps/vertAlign, footnotes and
  endnotes, hyperlinks, bookmarks, drawings via relationships, tables with
  gridSpan/vMerge, page breaks, text boxes, content controls; ODT:
  automatic and common styles with parents, `text:h`, lists by list
  style, notes, frames, tables with spans; empty paragraphs as spacing);
  `text_in.rs` (encoding by BOM, declaration, UTF-8, else chardetng's
  guess; TXT paragraphs by blank lines, wrap width, indents; chapter
  headings by common names; `_italic_`/`*bold*`; HTML/HTMLZ with pictures;
  `add_document` cuts chapters at the highest heading level used twice,
  at page breaks when told, and at ~150 KB); `mobi.rs` (MOBI 6: text
  records PalmDOC/none/HUFF-CDIC, `filepos` targets and NCX index entries
  marked as anchors, NCX top entries start chapters, `recindex` pictures;
  KF8: FDST flows, SKEL/FRAG indexes reassembled, `kindle:pos:fid:off`
  targets marked, `kindle:embed`/`kindle:flow`, NCX index with depths;
  fonts left out; PalmDOC `.pdb` texts); `pdf_in.rs` (below).
- PDF → book (`pdf_in.rs`): hayro's interpreter with an own `Device`
  collects glyphs (unicode, origin, size from the transform, advance,
  bold/italic from the font's name/weight/flags) and raster pictures (JPEG
  kept unless CMYK, else PNG over white); vertical and rotated text
  skipped; ligatures/soft hyphens normalised. Glyphs without unicode get
  their code moved by the font's dominant code shift (subset fonts).
  Pages whose text is mostly not letters are drawn as pictures; a book
  with under 30 glyphs per page becomes fixed layout from
  `convert::pdf_pictures`. Invisible text counts only on pages without
  visible text (then the page picture is dropped). Lines by baseline;
  raised small glyphs are note marks; chunks split at gaps > 1.6 em;
  spacing accents composed; drop caps joined; blocks by overlap and
  spacing; reading order by XY cuts (vertical gutters first, then the
  first horizontal band). Headers/footers: ≤2-line blocks in the top or
  bottom 12% that are page numbers or repeat (digits ignored) on
  max(3, 1/5) of pages. Body size = most common size; heading levels from
  up to three larger sizes, a first line ≥4.5% bigger or bold over plain,
  short all-bold lines (lowest level) and outline titles (which also split
  a heading off a paragraph or are inserted when not found). Paragraph
  breaks: indent, short line ending a sentence in justified blocks, gap
  > 1.45× typical, centred line; continuation when the line does not end
  strongly and the next starts in lower case (also across blocks and
  pages); blocks of mostly short lines keep `<br/>`. Hyphen joins use the
  book's vocabulary. Footnotes: small blocks in the lower 45% starting
  with a mark the page raised, one per mark; linked both ways and placed
  at the end of the chapter. All-bold/italic books ignore that style.
- Writers: `epub_out.rs` (EPUB 3 + NCX, `nav.xhtml` with landmarks, OPF
  with refines for roles and series (also `calibre:series` metas), stable
  uuid from content, cover page and `cover-image`, fixed layout
  `rendition:layout`; all files flat in `OEBPS/`); `fb2.rs` (sections from
  headings, notes body, binaries); `txt_out.rs` and `docx_out.rs` (written
  from `flow.rs`, the book read as blocks: headings, paragraphs with
  bold/italic/underline/strike/sub/sup/monospace runs, quotes, list items,
  preformatted lines, tables, scene breaks, pictures, links to the web and
  anchors inside the book, footnotes numbered in order of mention; the
  first block is the cover when the first chapter does not show it);
  `azw3_out.rs` (KF8 only: one skeleton +
  one fragment per chapter, CSS as flow 1, `kindle:` addresses, text in
  4096-byte PalmDOC records with multibyte overlap, FDST, SKEL/FRAG/NCX
  INDX with TAGX and CNCX, FLIS/FCIS/EOF, EXTH 100/101/103–106/503/524/
  501 PDOC/113/201/129); `print.rs` (EPUB→PDF: one HTML page in a temp folder,
  ids prefixed per chapter, print CSS for A5 (margins 16/18/14 mm) or,
  when the rule names a reader (`model`; the job's `pdfPage` [w, h]
  mm from its screen's pixels and the model's usual density, 20–1000 mm,
  by `flow::after::pdf_page` from `src/lib/readers.ts`'s list, read by
  renome-services' build script), that page with 4% margins (3–8 mm) and pictures
  as tall as fit (`print::Page`), the GTK page setup following;
  pictures over 1400 px shrunk; the app loads it in a hidden web view and prints with WebKitGTK's print
  operation to the file printer, named by GTK's own translation of "Print
  to File"; then lopdf sets Info Title/Author/Creator and `/Lang`, and
  photo-like Flate images (>600 colours) are re-stored as JPEG; Linux
  only, `pdf_print_available`).
- TXT and DOCX are written from `flow.rs`. TXT: UTF-8 without a byte
  order mark, the title and authors first (a first heading repeating the
  title is not written twice), blocks parted by an empty line, list lines
  together (`•` or the number, nested lists indented), quotes indented 4
  spaces per level, a scene break `* * *`, a note `[n]` in the text and
  its words after the book, a web link followed by its address in
  parentheses; pictures, the cover and looks are lost (said in the
  window and the manual). DOCX: A4 with 2 cm side margins, Times New
  Roman 12 pt and the styles Title, Subtitle, Heading 1–6 (Heading 1
  starts a page), Quote, List Paragraph, Preformatted Text, footnote
  text/reference and Hyperlink; real lists (`numbering.xml`, one `w:num`
  per list, an ordered list restarting at its `start`), real footnotes
  (`footnotes.xml` with the separators `-1` and `0`), bookmarks and
  `w:hyperlink w:anchor` for links inside the book, pictures as JPEG, PNG
  or GIF as they are (other formats as PNG, SVG left out) fitted to the
  page and never enlarged, `docProps/core.xml` with title, authors
  (`; `), subject (series), keywords, description, identifier and
  language. DOC (the old binary format) is not a target: there is no
  mature writer for it and Word reads DOCX. `Target::takes` refuses TXT
  from TXT and DOCX from DOCX; DRM is refused as for every target.
  Checked by reading the DOCX back with the app's own reader
  (EPUB→DOCX→EPUB keeps text and chapters), by opening it in LibreOffice
  (PDF export, with lists, table, footnote, picture and links) and by
  Calibre's reader.
- ODT, Markdown and KEPUB are written from the same reading.
  `odt_out.rs`: `mimetype` first and stored, `content.xml` (automatic
  text styles `T1…`, nested `text:list` per list with the styles `LB` and
  `LN`, `text:note` footnotes where they are mentioned, `draw:frame`
  pictures as `Pictures/imageN.*` at 96 dpi shrunk to 17 × 24 cm,
  `text:bookmark` and `text:a`), `styles.xml` (A4, 2 cm margins, Times New
  Roman 12 pt, Title, Subtitle, Heading 1–6 with the page break before
  Heading 1, Quotations, Preformatted Text, Footnote), `meta.xml` and
  `META-INF/manifest.xml`; read back by the app's own ODT reader and
  opened in LibreOffice. `md_out.rs`: UTF-8, `#` headings, `**`/`*`/`~~`,
  `<u>`/`<sup>`/`<sub>`, `-` and numbered lists (three spaces per level),
  `>` quotes, fenced preformatted blocks, GitHub pipe tables, `---`,
  `[^n]` notes defined after the text, a break as a backslash and a line
  end; characters Markdown reads (`\ ` * _ [ ] < > ~ |`) are escaped, as
  are a block's first `#`, `+`, `-`, `=` or `1.`. Pictures go to
  `Name.assets/` beside the file (the links percent-encode spaces and
  parentheses); `bookconv::Done.made` lists them (files first, then the
  folder) and the services add them to the History entry's created files,
  so undo removes them (`apply::remove_created` removes a listed folder
  when empty, leaving one that holds something else); a taken
  `Name.assets` is `convertTaken`. `kepub_out.rs`: the EPUB writer with
  each chapter body inside `div#book-columns > div#book-inner` and its
  text cut into sentences, each in
  `<span class="koboSpan" id="kobo.P.S">` (P: the paragraph's number, S:
  the sentence's in it; `pre`, `code`, `script`, `style` and `svg` are not
  cut; fixed-layout pages are left as they are). The file is named
  `.kepub.epub`: the converted book's original takes `Name.epub`
  (`bookconv::left_of`), and a file already named so is not made again
  (`takes_file`; the convert step looks only at the content, the path
  being the new name). `Target::takes` refuses ODT from ODT and Markdown
  from plain text.
- Measured on copies of real files (not in the repo): 145 EPUB/DOCX/ODT/
  MOBI, 38 PDFs, 21 MOBI convert to EPUB, FB2 and AZW3 with every link and
  id resolving and the same words read back.

### 2.5 Comics (ComicInfo.xml, Comic Vine)

- Applies to CBZ, CBR, CB7, CBT, PDF, EPUB, MOBI, AZW3 and AZW files (and
  to folders of pictures listed as items, when "Convert" turns them into
  CBZ: named from the folder's whole name, its `ComicInfo.xml` read). The `ComicInfo.xml`
  (else `MetronInfo.xml`, else ComicBookInfo; see "What is already
  there")
  inside a CBZ/EPUB (zip), CBR (RAR 4 and 5, read with the copy of
  libarchive built into the program, `crates/renome-archive`; solid
  archives over 300 MB skipped, RAR 5 taken as solid), CB7 (7z; solid
  archives over 300 MB skipped) or CBT (tar) is read: series, number, count, volume (a number, or the
  series' first year when it is one), title, year, publisher, writer,
  penciller, web (a Comic Vine issue link gives its id). The archive type
  is told by the first bytes, not the extension (a `.cbz` that is a 7z is
  read).
- The file name is read for what that lacks: release notes in brackets
  are dropped (a year among them is the issue's, `(of N)` the count),
  dots and underscores stand for spaces (not in `12.1`); a name with no
  spaces left is split where a capital follows a small letter (not after
  `Mc`/`Mac` or a single first small letter) and where a digit follows a
  word of 3+ letters (`split_joined`; `v2`, `t03`, `c2c` stay), then a chapter
  (`Ch.`, `Cap.`, `Chapter`, `c045`), a volume (`v2`, `Vol.`, `Volume`,
  `Tome`, `Tomo`, `T05`, `Book`, `Livro`), an issue number (`#12`, `#12.1`,
  `nº`, `No.`, `Issue`, `Edição`), else the last bare number that is not
  a year; what is before is the series, what follows a dash the title.
  The folder gives the series for a name without one, the series' year
  (`Series (2012)`) and a volume (`Vol. 3`).
- Letters written as their code between underscores (`M_244_nica`,
  codes 192–255 of letters) are put back first.
- Offline, every comic with a series is named from that (one without a
  number is a one-shot: series and year); others are left alone.
- Volumes may be Roman (`Vol. III`) or in brackets (`(Vol.03)`); words
  between the volume and the number belong to the series (`Vol. 2 Annual
  #01`); a bare number followed by a word is part of the name; `#2 of 6`
  gives the count; folder years may be runs (`(1988-1998)`).
- A `ComicInfo.xml` whose series is not the file name's (a translation
  that kept the original's) gives only its writer and artist.
- Series folders: a comic already in a folder named after its series
  (another volume's form, a `Vol. 1` folder under it, a near spelling,
  or the series of a special included) stays. The batch's comics are
  arranged together: one spelling per series (the most common, those
  apart only in case counted together, and of them the one with the most
  capitalized words, then the first; case, accents and one letter apart
  in one word of five or more letters are the same series), in folders
  and names; a series of one file goes into the
  folder of the longest series in the batch its name starts with, or,
  when two such files share what comes before ` - `, into one named so;
  every other series gets its folder, even for one file.
- A name that starts with its number (`19 - Story`) takes that number;
  bare numbers after it are no issue. An option (off by default) takes
  the series from the file's folder (without brackets and year), and what
  the name had as its series becomes the title (none when it is the
  folder's series, or words of it: a shorter name for the same series).
- Ready-made templates: Renome's default (Komga takes each folder as a
  series) and Kavita's (`{series} v{volume} #{number} c{chapter}
  ({year})`, no title); both turn series folders on.
- Catalogues, chosen in the rule: the Grand Comics Database (default;
  HTTP Basic sign-in of the user's free account, from the options (checked
  there with Test; the first search without one in a session offers the
  options or going on without); a refused account offers the options;
  without one, anonymous access of about 30 requests an hour; requests
  2.5 s apart), Metron (the user's token, `Authorization: Bearer`;
  about 20 requests a minute and 5,000 a day; requests 3 s
  apart; `/api/series/?name=` with `year_began`, a series' page and its
  `issue_list/` pages, `/api/issue/?upc=` or `?isbn=` for barcodes; the
  year Metron shows after a name, `Name (2016)`, is dropped when it is the
  first year), Comic Vine (the user's key; about 200
  requests an hour; requests 1.1 s apart; a `ComicInfo.xml` link gives the
  series directly), and three catalogues of manga series (series only,
  the file's volume and chapter stay): MangaDex (no account; titled in the
  reader's language when it has one, else in English; fan works left
  out), AniList (no account; GraphQL, `type: MANGA`, novels left out, the
  year as `startDate_greater`/`startDate_lesser`; name, start year,
  volumes, country, format, cover, writer from the staff roles Story,
  Story & Art or Original Creator; requests 2 s apart, as its terms allow
  90 a minute, 30 while degraded) and MangaUpdates (no account;
  `POST /v1/series/search`, doujinshi, novels and artbooks left out;
  the series picked is asked again, `/v1/series/<id>`, for its authors
  (type Author), original publisher and the volumes in its status,
  `15 Volumes (Hiatus)`; requests 1 s apart; credited, as its terms ask).
  On AniList and MangaUpdates the series takes the file's name when it is
  one of its titles (synonyms, associated names), else the English title
  (AniList) or the main one. Answers are kept for the session, and on disk
  as the options say (see 7).
- On Metron, before the series: each file's barcode (`gtin` from its
  `ComicInfo.xml` GTIN or the GTIN/ISBN/UPC of its `MetronInfo.xml`,
  digits only), and, with "Read the barcode printed on the pages" (off;
  only shown for Metron), the barcode read in the pictures of the first
  page and the last two (natural order of names; a PDF gives none) with
  `rxing` (UPC-A, EAN-13, UPC-E; with the 2- or 5-digit add-on; pictures
  brought down to 2000 px on the long side and read in gray, the last page
  first; codes with a wrong check digit and EAN-8 left out), a few files
  at a time (up to 6 threads). A read code goes into the match's `gtin`
  (written into `ComicInfo.xml` with the rest). A UPC read as an EAN-13
  loses its leading 0; 10 digits or 13 starting 978/979 are an ISBN, 12
  to 17 a UPC. A code with exactly one issue gives its series (and the
  series' issues) and that issue, `auto`; the files found so are left out
  of the search by name.
- Files are grouped by the series typed, else by their own; loose
  chapters are not looked up (but on the manga catalogues). A search that finds
  nothing for `Series: Story` tries `Series`. Found series are ranked by
  name (equal, then starting alike, then similarity), the reader's
  language first; one with the name and the files' year (or the only one
  found) that can hold the highest number among the files is picked by
  itself (without a year a name alone does not tell runs apart), else a
  picker
  lists them, those that can hold the numbers first. The picker searches
  again with another name, narrowed by the year the series began and
  its publisher (part of the name, case and accents ignored; not on
  the manga catalogues; on Metron only when its list tells publishers; one of the names typed, split at `;`, `/` or `,`, holds the
  catalogue's whole words or is part of it: `Titan Comics` finds
  `Titan`); a progress bar shows while it searches. The rule's
  "Publishers to leave out" (`skipPublishers`, same matching) drops their
  series from every search, automatic or in the picker
  (`comics::skip_publishers`); a pasted link is not filtered; series
  without a publisher (MangaDex, AniList) always stay. The GCD asks the
  name as typed and without its punctuation (`:`, `,`, `;`, `.`, `!`,
  `?`, dashes; hyphens stay); with a year, it asks the name's longest word
  from that year instead (`/series/name/<word>/year/<year>/`), which
  finds the name however punctuated; for a publisher, it asks the
  publishers of what was found, the most frequent first (12 at most,
  cached). GCD variant covers (`1 [Variant Cover]`, listed as issues of
  their own) are left out: one issue a number, the plain one when there
  is one, in the count, the issues and the missing ones;
  Comic Vine takes 50 results instead of 20 when narrowed and filters
  them; MangaDex takes the year in the request. The series' issues
  (GCD: its issue descriptors, their first number; Comic Vine: 100 a
  page) are matched by number (`012` = `12`, `12.10` = `12.1`), or by
  volume for a book without a number, or, for a one-shot, the series' only
  issue (or its first, unnumbered, printing); two issues with one number,
  or none, open the review. The issue's title, when there is one, and its
  year replace the file's; otherwise the file's title stays, or what its
  series had after the catalogue's (`Series: Story`).
- **Covers in the reviews** (comic issues and books): the file's own
  cover is shown (`convert::cover`: an EPUB's cover item — manifest
  `cover-image`, else the `cover` meta's item, else an image item named
  cover —, a PDF's first page drawn at about 1000 px, else the first page
  of the archive, folder or picture-only Kindle book) and fingerprinted
  like similar pictures. Each catalogue cover is downloaded (four at a
  time, kept by address for the session) and fingerprinted; 12 bits or
  fewer apart is the "same cover" (measured: one volume's file vs its
  catalogue covers in several languages 0–14 bits, other volumes 22 and
  up). Book candidates (the first 12) are compared at once; comic issues
  at once when up to 60 have a cover, otherwise with "Compare covers"
  (the first 300). Issues with the same cover go first, nearest first,
  with a badge; books get the badge in place. Nothing is picked by the
  cover alone.
- **Covers in "Choose the series"**: the cover of the group's first file
  with a number or volume is shown and compared, one series after the
  other, with the first 9 candidates (`series_covers`): Metron and Comic
  Vine give the cover of the issue `find_issue` matches in the series'
  issue list (series of over 200 issues are skipped); MangaDex gives the
  covers of the file's volume, every language (`/cover?manga[]=`, once a
  session per manga), the nearest counting; AniList and MangaUpdates
  compare the series' own cover, only when the file is volume/number 1.
  Once all are compared, the matching series move first (keys 1–9 do not
  move while comparing), with the badge. The Grand Comics Database gives
  no covers: its series list has none and its picture server answers
  programs with a browser check (403), so it is not asked; the picker and
  the issue review say so. A catalogue picture the page cannot load by
  its address (MangaDex refuses other sites') is read by the program
  (`remote_image`, https only, images up to 4 MB) and shown as a data
  address. A series without a cover of its own (Metron's and Comic Vine's
  series lists have none) shows the issue cover it was compared with.
  Clicking a cover — the file's, a series', an issue's in the review —
  shows it large beside the file's (`CoverZoom`, MangaDex's 512 px copy);
  Esc or a click closes it without choosing.
- Template keys (also in Portuguese and Spanish): `{series}`,
  `{series year}`, `{number}` (three digits), `{volume}` (two),
  `{chapter}` (three), `{title}`, `{year}`, `{count}`, `{publisher}`,
  `{writer}`, `{artist}`, `{id}`. An empty key drops the label stuck to
  it (`v`, `#`, `c`) or ending in a dot (`Vol. `). Optional series
  folders (default `{series} ({series year})`) reuse folders already
  named after the series.
- "Show the missing issues" (on by default; old saved rules get it on):
  for each series (GCD or Comic Vine) with a listed file matched to an
  issue, the issues no listed file holds become faded rows, like the
  missing episodes (`#7 · title`, cover date), leaving out cover dates
  still to come. Issues are put in order by number (non-numbers last,
  then as the catalogue lists them); each row sits before the file with
  the nearest later issue, else after the nearest earlier one. The
  bottom bar counts them; clicking saves a CSV (series with start year,
  number, title, cover date) in the series' folder. With missing items
  of more than one kind (episodes, issues, tracks, movies, volumes), one
  count ("N missing") and a CSV with what they share: group (show,
  series, album, collection), code, title, date.
  The manga catalogues have no list of a manga's volumes (MangaDex only
  uploaded chapters, often taken down for licensed manga): for their series the rows are the
  numbers missing between the files, from 1 to the highest (by volume
  when every file has one, else by issue number, else by chapter;
  `v03`, `#3`, `c003`), without title or date.
- Only the series name and the series' and issues' ids go to the
  catalogues; the GCD sign-in only to comics.org.
  Files are never changed.

- "Write the details into the file (ComicInfo.xml)" (off by default):
  after renaming, each CBZ (a zip by content; other comic formats and
  broken zips are refused, `comicUnsupported` / `archiveBroken`) matched
  to a catalogue issue (or series, on a manga catalogue) gets a `ComicInfo.xml`:
  Title, Series, Number (else the chapter), Count, Volume, Year, Month,
  Day, Writer, Penciller, Publisher, Web (the issue's page: GCD
  `comics.org/issue/<id>/` or `/series/<id>/`, Comic Vine `4000-<id>` /
  `4050-<id>`, MangaDex `title/<id>`, AniList `anilist.co/manga/<id>`,
  MangaUpdates `series/<id in base 36>`; none for Metron, whose pages are
  named, not numbered), Manga `Yes` (the manga catalogues) and the
  match's extra fields (story arc, imprint, format, genre, inker,
  colorist, letterer, cover artist, editor, translator, age rating,
  language, alternate series/number, GTIN); empty values are not
  written. An existing `ComicInfo.xml` (the root one first, else one in a
  folder, any case) keeps every other element as it was (summary, page
  list); the changed and added ones join them, all in the schema's
  order. The same values already there → nothing is written. Unchanged
  rows count (in the Rename button) when their `ComicInfo.xml` (or other
  details read, see "What is already there") says something else
  (`retag`). A `MetronInfo.xml` is never updated.
- "Edit the details (N selected)" (`DetailsEdit.svelte`): for the comics
  selected in the list, a window with series, series year, volume,
  number, title, year, publisher, writer and artist, prefilled from the
  current match, else the file's own reading (`comic_guesses`); with
  several, a field with different values shows empty ("(several)") and
  only the fields typed in are applied to all. The result goes into
  `Comics.edits` (per path, for the session), which override the catalogue
  matches in `view.comics` (naming, `retag`); changing series or number
  clears the catalogue id. With "Write the details" they are written to
  `ComicInfo.xml` with no Web address and not as manga. Clear and removing
  files forget them; Ctrl+Z after those brings them back with the rest.
- CBR files take details too when there is a RAR program
  (`inside::comic_writable`, `inside::comic_takes_details` for the plan
  and the after-rename jobs): `comic_entry` reads the RAR with libarchive,
  and the entry is written or taken out by `rartool::put` (the program's
  `a`/`d` on a copy beside it; the other entries are not compressed again
  and a RAR 4 stays RAR 4; the copy is read back whole, every other file
  as it was, before it takes the file's place). Undo (`inside::restore`)
  first makes the archive again byte for byte: before the write,
  `rartool::recipe` keeps (in the entry's folder, `Entry.rar`) every
  block's header, small data areas (64 KiB or less) whole and larger ones
  by length and xxh3, and the whole file's length and hash;
  `rartool::rebuild` cuts the archive now into blocks (RAR 4 and RAR 5
  headers read for their sizes only), finds each large data area by
  length and hash, writes the old file beside it and keeps it only when
  its length and hash are the old ones. When it cannot (a solid archive,
  whose files the program compresses again), the entry alone is put back
  with the program, as before. `rartool::program` reads the option
  through `rartool::set_option_source` (set by
  `renome_services::init_sheet_index` at start), keeping the answer two
  seconds so a list of comics does not run the program for each.
- "Remove the ComicInfo.xml from CBZ files" (`cleanInfo`, off by
  default; core `clean_info` marks such rows `junk`): without "Write the
  details", after renaming, the `ComicInfo.xml` of each CBZ of the rule
  that has details is taken out (`inside::remove_comic`, kept in the
  history's folder; undo puts it back); unchanged rows count in the
  Rename button. With "Write the details" it reads "Write from scratch":
  a matched CBZ's `ComicInfo.xml` keeps only the elements written and its
  `Pages` (`comic_xml_with(fresh)`); unmatched ones are left alone (their
  details name them). Only `ComicInfo.xml` goes (`MetronInfo.xml` and the
  zip comment stay); a comic converted to CBZ is not cleared.
- "Convert to" (window only; one choice over the rule's two fields):
  "Do not convert" (`convert` off, `ebook` empty), "Lossless CBZ"
  (`convert` on, `ebook` empty) or "E-book" (`convert` off, `ebook` a
  format: "E-book format" shows only then). A rule saved or typed with
  both on makes the e-book only (`Pipeline::converts_comics` is none when
  `ebook` names a format, and `comic_rule` ignores `convert` then); the
  command line says so (`comicConvertAndEbook`). A hint tells that fitting
  the pictures to a device is the e-book conversion with the format CBZ.
  The PDF options below (original file, drawn pages, their size) are
  offered with either conversion.
  Two more choices go through the e-book path with the pictures kept
  (`EbookOptions.plain`: a page nothing is asked of stays byte for byte,
  in any format; the device is "Original"): "Reduced CBZ" (`reduce` on:
  `reduceSide` the longer side, 1600 by default, never enlarging;
  `pageQuality`, 85; `pageFormat` as is, `webp` or `avif`) and, under
  "Lossless CBZ", `renumber` (pages named `001…N`, `0001…` from a
  thousand, natural order of the old names, folders flattened,
  `Thumbs.db`, `.DS_Store` and `__MACOSX` dropped). `rules::comic_target`
  decides: the `ebook` format; else a CBZ when `reduce`; else a CBZ when
  `convert` and `renumber`. The e-book CBZ of a device takes `pageQuality`
  and `pageFormat` too. A reduced picture stays a JPEG (at the quality)
  or a PNG (lossless; a GIF too, and any with see-through parts), other
  formats become JPEG; WebP is lossy (libwebp), AVIF is made by ravif at
  speed 8 and cannot be read back here (a page already in the format
  asked for, or only renumbered, goes as it is when it cannot be read).
  Every CBZ the e-book path writes gets its `ComicInfo.xml` `<Pages>`
  made again (`Image`, `ImageSize`, `ImageWidth`, `ImageHeight`, the old
  marks by the old page index in natural order, `Type="FrontCover"` on
  the first when no page has it; none carried over for joined volumes)
  and the file is made when it had none. `keepCbr` (shown with "Reduced
  CBZ", or "Lossless CBZ" with `renumber`): `rules::kept_cbr` makes the
  target `comicbook::Format::Cbr` for a file whose content is RAR when
  there is a RAR program (`rartool::program`), so the name keeps `.cbr`
  and `comicbook::convert` writes it in place (`write_cbr`: the CBZ made
  as always, its files written into a RAR 5 by the program, read back and
  compared; the old file kept for undo); `is_plain_done` reads a RAR too.
  The e-book CBZ (`ebook` = `cbz`) is not kept. A plain run is done also for a
  comic the rule does not rename, and skipped when
  `comicbook::is_plain_done` finds the CBZ as asked (pages numbered, only
  `ComicInfo.xml` besides, a list of that many pages, none over the
  limit, all in the format). The command line says when `convert` and
  `reduce` are both on (`comicConvertAndReduce`). The lossless conversion is:
  "Convert CBR, CB7, CBT, PDF, EPUB, MOBI/AZW3 and picture folders to CBZ"
  (`convert`, off by default), with "The
  original file": keep beside (default) or delete; "PDF pages that are
  not just a picture": draw them (default) or leave such PDFs as they are
  (`drawPdfPages`; then only PDFs with no page to draw are offered, and one
  found to need drawing when converting fails with `pdfDrawn`); "Size of
  drawn pages": 1600, 2400 (default) or 3200 (`pageSize`, the long side
  of a drawn page with no picture). A converted PDF's row has `drawn`
  (pages that would be drawn, estimated without the pictures' data;
  `pdf_check`), shown as a tag; the conversion's notice says how many
  were drawn (`drawn` in `write_inside`'s report). In the preview, a comic
  file (`.cbz`/`.cbr`/`.cb7`/`.cbt`) whose content is a RAR, 7z or tar, or
  a `.pdf`, or an EPUB, MOBI, AZW3 or AZW of pictures only, or a folder
  of pictures only (its name gets `.cbz`), gets the extension `cbz`
  (`convert` on the row; a
  `.cbz` that is a RAR keeps its name and counts in the Rename button as
  unchanged). A PDF (checked once per file: it opens
  without a password, with lopdf or else hayro; `pdf_of_pictures`) is
  converted page by page, each in the way that keeps the most
  (`pdf_files`). A page's content is followed through form XObjects
  (their `Matrix`, their own resources else the page's, up to 8 deep)
  with `q`/`Q`, `cm`, fill color and text rendering mode tracked; it draws
  pictures (image XObjects, and inline images, read by lopdf only when
  not compressed) and shapes (path painting, `sh`, text in a mode other
  than 3 or 7). A page drawing nothing becomes a white 1-bit PNG the size
  most other pages' pictures have (as shown). The page's picture is taken
  out when the biggest picture (by pixels) is the last thing drawn
  (itself again is fine), with nothing before it or, before it,
  decoration only (anything) while it covers 85% of the page's crop box
  (else media box); no visible annotation with an appearance (not Link
  or Popup, not hidden); its orientation (matrix and inherited `Rotate`)
  a quarter turn and/or mirror; an image mask only painted black on
  nothing; no `Mask` or `SMaskInData`; a soft mask only when it hides
  nothing (every value the highest); `Decode` only when it changes
  nothing, or `[1 0]` for one value (inverted). Then: a JPEG
  (`DCTDecode` after plain layers — Flate, LZW, ASCII85, ASCIIHex,
  RunLength, Brotli —, gray or RGB, upright) is copied as `NNN.jpg`; a
  CMYK JPEG is decoded and made RGB (approximate colors, `1 - c` times
  `1 - k`) and written as a JPEG (quality 95); JPEG 2000 (hayro-jpeg2000;
  transparency laid on white, CMYK made RGB), JBIG2 (hayro-jbig2, with
  `JBIG2Globals`) and fax Group 4 (`fax`; others are drawn) are decoded
  and written as PNG; raw pixels (plain layers only; gray at 1, 2, 4, 8
  or 16 bits, RGB at 8 or 16, CMYK at 8 made RGB, indexed with a gray,
  RGB, CMYK or one-ink palette at 1, 2, 4 or 8, one ink — Separation or
  a one-colorant DeviceN — as gray the other way round) go as they are
  into a lossless `NNN.png` (indexed ones with the palette). Not upright,
  a JPEG is turned without decoding by libjpeg-turbo (built in by
  `turbojpeg-sys`, no system library; "perfect" transforms only, i.e.
  when the edges that move are whole blocks), else the pixels are turned
  back into a PNG (a JPEG decoded first, values below 8 bits widened to
  8). Anything else, or a picture that fails to
  decode, and a PDF lopdf cannot read: the page is drawn with hayro, on
  white, at the scale of its sharpest picture (pixels over the points it
  is shown at) or `pageSize` pixels on the long side, at most 6000 (and
  16000 in any case), several pages at once (one hayro reader per worker,
  up to 8, sharing the file's bytes, which are read once; batches of 16
  pages kept in order), as a PNG (gray when every pixel is within 8 of gray)
  unless a JPEG (quality 92) is under two thirds of it; `Done` counts the
  drawn pages. Pages are numbered `001`… in page order (more digits past
  999); with "Write the details" on, the PDF's own title and author (its
  Info) go into the `ComicInfo.xml` as Title and Writer when the values
  have none (an EPUB's or Kindle book's title and authors too, read as
  for books).
- An EPUB (a zip whose first entry `mimetype` says
  `application/epub+zip`, or holding `META-INF/container.xml`;
  `pages::epub`) is a comic when every spine item is a picture item
  (not SVG) or a page whose markup, without its head, scripts, styles and
  comments, shows at most 20 letters (entities count one; spaces not) and
  one picture (`img src`, `image href`/`xlink:href`, links resolved and
  `%`-decoded; a page with none and no letters is blank and left out);
  at least one picture; pictures JPEG, PNG, GIF, WebP, AVIF or JPEG XL.
  A cover item (`properties="cover-image"`, else `<meta name="cover">`)
  no page shows goes first. A page or picture listed in
  `META-INF/encryption.xml` → `archiveLocked`. Pictures are copied as
  `NNN.<ext>` (`.jpeg` → `.jpg`) with their zip dates; a `ComicInfo.xml`
  in the EPUB goes along.
- A Kindle book (`BOOKMOBI` at byte 60; `pages::kindle`): its first
  record's header gives the text records, compression (none or PalmDOC;
  the dictionary one → `comicUnsupported`), encryption (any →
  `archiveLocked`), first picture record, trailing-entry flags, version
  (8: KF8) and, from EXTH, the KF8 part's record (121) and the cover
  (201). The KF8 part, when there is one, is tried first, then the old
  one. The text (trailing entries stripped, decompressed, at most 64 MB)
  must show at most 20 letters per picture, as for EPUB; pictures are
  taken in the text's order from `kindle:embed:XXXX` (base 32) in KF8,
  `hirecindex`, else `recindex`, else `lorecindex` in the old kind, as
  records counted from the first picture (in a KF8 part after an old one,
  from the file's start or the part's: the count that lands every one on
  a picture); an unused cover first. A record is a picture when JPEG, PNG
  or GIF (inside a `CRES` record past its 12-byte head); copied as
  `NNN.<ext>`. The original kept beside is `.azw3` when the file holds a
  KF8 part only, else `.mobi`.
- A folder of pictures (`convert::folder_pages`): files JPEG, PNG, GIF,
  WebP, AVIF or JPEG XL and `ComicInfo.xml`, in subfolders up to 3 deep,
  hidden files, `Thumbs.db`, `desktop.ini` and `ehthumbs.db` left out;
  anything else (another file, a link, a deeper folder) → not a comic;
  at least one picture. Entries keep their paths under the folder, in
  natural order (digit runs by value, case ignored), with their dates.
  The rename names the folder `Name.cbz`; converting it writes the zip,
  renames the folder to `Name` beside and the zip to `Name.cbz` (no
  permissions copied); undo removes the CBZ before putting the folder
  back; with the folder in the trash, the rename that made it gets `.cbz`
  added to its old name (`Converted::folder`). After converting, the
  list's row is read again as a file. After renaming,
  each is converted (`convert::convert`): every file entry, in the
  archive's order, is written into `.<name>.renome-tags` beside it
  (pictures stored, other files deflated, dates kept; folders and links
  left out; names with `\` turned into `/`, leading `/`, `.` and `..`
  parts dropped; a name repeated keeps the first), with the
  `ComicInfo.xml` updated by the values above when "Write the details"
  is on and the issue matched (added last when there is none), else
  copied as it is. Synced and read back (as many entries as written);
  then the original is renamed beside to the comic's name with its own
  extension (`Name.cbr`, `Name.cb7`, `Name.cbt`) and the zip renamed to
  the comic's name. Delete then sends the original to the system's trash
  (`trash` crate; in a Flatpak, `FLATPAK_ID`, `gio trash`, which goes
  through the desktop's trash portal; on macOS through `NSFileManager`,
  not the Finder, which would make the system ask to let the program
  control it — so the Finder's Put Back does not show for those files); when the trash fails, it stays
  beside (`trashFailed: …` in the error list).
  Errors, the comic as it was: `archiveLocked` (a password),
  `archiveBroken: …` (damaged, or a RAR libarchive cannot decode),
  `convertTaken` (the original's name beside exists), `comicUnsupported`
  (not named `.cbz`, or a zip), `pdfLocked`. A RAR split in
  parts is read as a broken one. A comic the rename named `.cbz` that
  could not be converted takes its real extension back
  (`History::retarget`: the rename in the entry now ends there, or goes
  when that is its old name; an entry left empty goes). Recorded like written details (a backup with `converted`): undo
  renames a kept original back over the CBZ (`originalGone` when it is not
  there), before the renames take it back to its old name; with the
  original in the trash, the CBZ stays and the rename that made it gets
  `.cbz` as its old extension, so undo gives back the old name as a CBZ.
- Writing (comics and EPUBs): the archive is written again as
  `.<name>.renome-tags` beside it, every other entry raw-copied (no
  recompression; order, compression and the zip comment kept), the
  changed entry deflated in its place (new ones last), synced, given the
  original's permissions, then renamed over the file. The old entry's
  text is kept in the history entry's folder; undo writes it back the same
  way (or removes an added entry). Each file is noted in the entry's
  `.tagging` note like songs (see 2.3): a stop halfway removes the copy
  and keeps what was written for undo.

### 2.5e Comics as e-books (`comicbook`)

- Comic rule `ebook` (`""`, `epub`, `kepub`, `azw3`, `cbz`, `pdf`:
  `comicbook::Format`, extension `kepub.epub` for KEPUB), `device`
  (`Device`: `original`; Kindle `kindle` 1072×1448, `kindle-pw`
  1236×1648, `kindle-pw2024` 1272×1696, `kindle-oasis` 1264×1680,
  `kindle-pw-old` 758×1024, `kindle-basic` 600×800, `kindle-dx` 824×1000,
  `kindle-scribe` 1860×2480, `kindle-scribe2025` 1986×2648,
  `kindle-color` 1272×1696 colour, `kindle-scribe-color` 1986×2648 colour;
  Kobo `kobo` 1072×1448, `kobo-clara-color` 1072×1448 colour,
  `kobo-libra` 1264×1680, `kobo-color` 1264×1680 colour, `kobo-h2o`
  1080×1430, `kobo-sage` 1440×1920, `kobo-elipsa` 1404×1872, `kobo-nia`
  758×1024; `remarkable` 1404×1872, `remarkable-pro` 1620×2160 colour,
  `remarkable-move` 954×1696 colour; screens shared by other brands
  `eink480` 480×800, `eink528` 528×792, `eink824` and `colour824`
  824×1648, `colour1404` 1404×1872, `eink1650` 1650×2200, `eink1860` and
  `colour1860` 1860×2480, `eink1920` 1920×2560, `eink2400` and
  `colour2400` 2400×3200; lit colour screens `tablet` 1600×2560, `ipad`
  1640×2360, `ipad13` 2048×2732, `phone` 1080×2400; `custom` with
  `width`/`height` ≥ 100; UI default `kindle-pw`). The window lists
  models instead (`src/lib/readers.ts`: 127 readers of Boox, Kindle,
  Kobo, Nook, PocketBook, reMarkable, Supernote, tolino and Xteink, by
  brand in alphabetical order, then line in alphabetical order, newest
  first, with their screen and "colour"; then tablets and phones; custom
  and original last), each pointing at the `device` with its screen; the
  chosen one is kept as `model` (window only; a rule without one shows
  its device's first model). The format comes first (`ebook`, all five
  offered), then the reader (`readerFor`; a "most used" group first,
  then every brand). Formats the reader does not open as it comes (per
  brand, some models apart: Kindle AZW3, PDF; Kobo KEPUB, EPUB, CBZ,
  PDF; Nook EPUB, PDF; PocketBook EPUB, CBZ, PDF, AZW3, FB2; reMarkable
  PDF, EPUB; Supernote EPUB, CBZ, PDF, FB2; tolino EPUB, CBZ, PDF,
  without CBZ before 2024; Xteink X3/X4 EPUB; Boox, Android readers,
  tablets and phones EPUB, CBZ, PDF, AZW3, FB2) stay choosable, marked in
  the menu and with a warning naming the best one; `otherReaderApps` (window
  only: KOReader or an app on it) takes the marks away. Presets are saved and loaded as the window sends them (checked
  against `Step`), so options only the window reads stay. `crop`
  (default on), `cropPageNumbers`, `spread` (`keep`|`split`|`rotate`|`both`;
  older presets' `split: false` = keep, else split), `contrast` (UI
  default on), `upscale`, `sixteenGreys`, `reduceRainbow`, `webtoon`, `join`,
  `maxMb` (0, 50, 200, 400), `original` keep|delete. A comic file that
  is a CBZ or that the CBZ conversion can read (CBR, CB7, CBT, a PDF of
  pictures, or one it may draw) is named with the format's extension in
  the preview (`PreviewItem.comic_to`; over the CBZ conversion); folders
  and comics that are EPUB/MOBI/AZW3 already are not. After the rename,
  `write_inside` (`InsideJob.comic_to`, `ebook`, with the issue's
  details when there is a match or typed details, and `manga`) calls
  `comicbook::convert`, or, with `join`, `comicbook::join` per group.
- Pages: a CBZ is read directly; anything else is first made into a
  hidden CBZ beside it by the CBZ conversion's own reader
  (`convert::write_zip`), read, removed. Pictures in natural name order
  (`__MACOSX` out), `ComicInfo.xml` read for the details the values lack
  (Series, Number, Title, Writer, Publisher, LanguageISO, Year) and for
  `Manga` = `YesAndRightToLeft` (right to left, as is a match from a
  manga source).
- Each page, on up to 8 threads: decoded; a first page wider than 1.15 ×
  tall with spreads not kept → its front half (right; left when right to
  left); crop: on an 800 px grey copy, the edges' mean says the margin
  colour (≥200 white, ≤55 black, else no crop), rows with ≥ max(2,
  0.5%) pixels and columns (within those rows) differing by >48 are
  content; with `cropPageNumbers`, the last (and first) block of content rows,
  apart from the rest by ≥ 1% of margin rows, ≤ 4% tall and ≤ 1/6 wide,
  is dropped; 1% kept around; applied when it keeps ≥ ¼ each way and
  cuts something. Webtoon: an image taller than 1.5 pages (page = width ×
  screen ratio) is cut near each page height (−20%…+10%) at the row
  most even and white/black (spread + 100 when its mean is between 25
  and 230); spreads are then not handled. Else a page wider than 1.15 ×
  tall (not the first) is kept, split into halves (right first when
  right to left), turned 90° clockwise, or turned then split (3 pages).
  Fit: shrunk (Lanczos3) into the screen, or with `upscale` enlarged
  (Catmull-Rom) when smaller both ways. Grey devices: grey. `contrast`:
  levels from the 0.5% and 99.5% luma percentiles (skipped when < 32
  apart), gamma 1.2 on ink screens (1.0 else), one curve on every
  channel. `reduceRainbow` on colour ink screens: separable 1-4-6-4-1 blur. A
  JPEG with no change (geometry, tones) is kept byte for byte (unless a
  grey device gets a colour page); else JPEG q85, retried at q72 when it
  exceeds by 10% the page's share (by area) of the source bytes; with
  `sixteenGreys` on grey screens except Scribes/colour Kindles (blank PNG
  pages there), quantised to 16 levels (×17) as a 4-bit grey PNG, kept
  when smaller than the JPEG. Unreadable pages are left out.
- Book: fixed layout, one chapter per picture (`picture_page`, viewport
  of the picture's size), the first picture the cover, title `Series
  #Number - Title` (else the series, the title, the file name), authors
  from Writer, one table-of-contents entry (one per issue in a joined
  volume). EPUB 3 pre-paginated (and `page-progression-direction="rtl"`);
  KEPUB the same file; AZW3 with EXTH 122 `true`, 525 `horizontal-lr`
  (right to left: `horizontal-rl` and 527 `rtl`) and nothing more about
  the pages (as Kindle's own files);
  each KF8 page has its viewport, its picture sized in pixels, no body
  margin, and every element an `aid` (base 32, through the book). Every
  AZW3 has EXTH 125 (resource count), 131 (0), 501 `PDOC` (Kindles
  show the library cover only of personal documents) and 113 an
  identifier of its own (`uuid_of`: without one, Kindles freeze on the
  menu after the last page); records ordered text, FRAG/SKEL/guide/NCX
  indexes, pictures, thumbnail, FDST, FLIS (36 bytes), FCIS, EOF, and
  8192 bytes after the full name. SKEL entries as Kindles read them: key
  `SKEL` + 10 digits and each value twice (control byte 0x0A) — written
  once, other readers read the book but Kindles show a blank page.
  Contents entries run to the nearest later place of an entry not deeper.
  Tested on a Kindle Paperwhite (2024): comics and text books open, show
  their cover and go back to the library. The
  MOBI reader reads 122/527 back. CBZ: pages `001.jpg`… stored, the
  `ComicInfo.xml` kept (merged with the values when given). PDF 1.5: one
  page per picture sized at 300 dpi, JPEG as DCTDecode (grey or RGB),
  PNG decoded to 8-bit grey/RGB Flate; Info Title/Author in UTF-16;
  `ViewerPreferences/Direction R2L` for right to left. Written to a
  temporary file, then `bookconv::finish` (original beside with its
  kind's extension — `Name.cbz` for `Name.kepub.epub`: `original_of` —
  or trashed; `Backup.converted`); a CBZ made a CBZ, or a PDF a PDF, is
  replaced in place with the old file kept in the history's folder
  (`bookmeta::replace_keeping`, `Backup.saved`). A failure gives the
  comic its own extension back.
- `maxMb`: when the pages pass 95% of it, parts are cut greedily
  between pages (a page larger than the limit is a part of its own);
  part 1 at the renamed path, the others `Name (2).ext`… (refused when
  taken), titles `… (k/n)`, table of contents kept per part; the other
  parts are recorded as created files (`History::add_created`), deleted
  by undo; a failure removes what was written.
- `join` (app `volume_groups`): jobs with the same folder, lower-cased
  Series and Volume (from the match, else `comics::from_path`: the name
  and its `ComicInfo.xml`), two or more, form a volume; each comic first gets
  its own extension back (`History::retarget`, which renames it), the issues are
  sorted by numeric Number (else name), and `comicbook::join` writes
  `Series #first-last.ext` (`tmdb::safe_title`) as a new file (refused
  when taken; parts as above), one table-of-contents entry per issue,
  the first issue's details, every writer; recorded as created files,
  so undo deletes it and renames the comics back. A lone issue is
  converted on its own.
- Real copies (8 comics, CBR and CBZ, 23–187 pages, a manga): 0.1–1 s
  each, read back fixed, right to left for the manga, sizes from 0.27×
  (large colour scans for a grey Kindle) to about 1.05× (small scans
  cropped).

### 2.5b Photos (dates, offline)

- Rule `photo` (`photos.rs`): names photos, raw files, phone/camera videos
  and edits (`is_shot`: JPEG, HEIC/HEIF, AVIF, PNG, WebP, TIFF, GIF; DNG,
  CR2, CR3, NEF, ARW, RAF, ORF, RW2, PEF, SRW and other RAW; MP4, MOV, M4V,
  3GP, MTS, M2TS, AVI; XMP, AAE) by when they were taken. No network.
- Date, in order: inside the file (`photos::Inside`, cached on the
  `FileEntry`: EXIF `DateTimeOriginal`/`DateTimeDigitized`/`DateTime`, make
  and model, pixel size, else the picture header's size; videos:
  `video::recorded`, Apple's `com.apple.quicktime.creationdate` — local time
  — or the `mvhd` creation time, UTC, shown in this computer's zone, years
  before 1990 ignored); then the name (`date_in_name`, on by default:
  `YYYY[-_.]MM[-_.]DD` after a non-digit, optionally a time `HH MM SS`
  with `-_.:h m` and up to 3 more digits; years from 1970; a day alone
  leaves the time keys empty); then, when asked, the change date (not for
  edits). For videos, a name with date and time wins over the header
  (phones name the start of recording; the header often holds when the
  file was finished — measured 23 s and 58 s later — in UTC).
  `shift_hours` is added to the inside and name dates (not to a name's day
  without a time). Files with
  none stay; they are marked (`photo_date: none`) and counted on the card.
  Known limit, stated in the manual: messaging apps and social networks
  (WhatsApp first) strip EXIF, so a received photo's only dates are the
  name's (WhatsApp `IMG-YYYYMMDD-WA…` is the day it arrived) and the
  change date (the copy); the taken date cannot be recovered, and the
  manual points to filtering by `WA`, "Set the date", turning the name
  source off, or asking for the photo to be sent as a document.
- Place keys `{city}`/`{cidade}`/`{ciudad}`, `{state}`/`{estado}`,
  `{country}`/`{país}` (`photos::names_place`; looked up only when the name
  or folder template has one): the EXIF GPS position (`photos::gps`,
  degrees-minutes-seconds with N/S/E/W; zeros are no fix), or a phone
  video's ISO 6709 decimal position (`video::iso6709`, from Apple's
  `com.apple.quicktime.location.ISO6709` key or `moov/udta/©xyz`; not
  MTS/M2TS/AVI or action cameras' GPMF) goes to `geo::nearest`. Data: `crates/renome-core/data/places.tsv.gz`
  (2.6 MB, embedded), made by `scripts/places.js` from GeoNames `cities500`
  (places of 500 people or more) and `admin1CodesASCII` (CC BY 4.0,
  credited in About), countries named in Portuguese, English and Spanish
  by CLDR (Node's `Intl.DisplayNames`); historical, abandoned and
  destroyed places left out; a city's sections (PPLX) and towns named
  after it plus more (`Paris 16 Passy`) take its name, and in Brazil,
  Portugal and Japan every place of a municipality (second level) takes
  its main town's (a town lacking that level takes its nearest
  neighbour's); positions are deltas within each country/state group.
  Lookup: a one-degree grid, rings until the next cannot hold better; the
  score is the distance divided by the fourth root of the population (a
  big city's outskirts go to it, a village's centre still wins nearby);
  none beyond 150 km. The country is named in the UI's language
  (`View::lang`). Nothing is sent anywhere. Empty keys tidy away like
  `{camera}`.
- "Set the date (N selected)" (photo rule card): for the photos and
  videos the rule reads selected in the list, a window with day, month,
  year and optional hour and minute (`DetailsEdit.svelte`; empty start
  unless typed before; an impossible date is refused and the window
  stays). The result goes into `Photos.dates` (per path, `2018-03-27` or
  `2018-03-27 14:05`, for the session), sent as `view.dates`; every field
  cleared removes it. In the core (`photos::typed`) it counts over every
  other date (`photo_date: typed`, ranked first among a photo's files):
  without a typed time the file keeps its own time of day when it has one
  from inside or its name, else none; camera and size stay. It names the
  file, picks its date folder and, with "Set the file date", becomes its
  modified date; nothing is written inside the file. Marked "Date typed
  by hand" (✓). Clear and removing files forget it; Ctrl+Z after those
  brings it back; it follows renamed files.
- Reading (`photos::read_all`, up to 8 threads; the app runs it before
  the preview and emits `photos-progress`): only headers are read. JPEG
  and PNG EXIF come from `files::read_exif`, which walks segments/chunks
  up to the image data (the EXIF library reads a whole JPEG without EXIF
  looking for it); the pixel size from the JPEG frame header or PNG IHDR
  (`files::picture_size`; the image library reads a whole JPEG); MP4/MOV
  index read once for date and size (`video::clip`). Measured on an
  external HDD, 13,122 files: 201 s and ~6.5 GB read before, 62 s after.
- Concurrency (app): the preview reads on a copy of the list, outside the
  list's lock, and copies what it read back (`FileEntry::keep_read`, the
  photo cache included); `busy_disk` is held by each preview and by
  apply, and the searches for identical and similar files wait on it
  before each file. Commands that take the list's lock all run off the
  window's thread.
- Template keys (pt/en/es): `{year}`, `{month}`, `{day}`, `{hour}`,
  `{minute}`, `{second}`, `{date}`, `{month name}` (+ pt/es), `{camera}`
  (make before model unless the model starts with the make's first word),
  `{width}`, `{height}`, `{name}` (the current stem). Empty parts go with
  their brackets; runs of two or more separators left by empty keys become
  one space (or the first mark); ends are trimmed of separators.
- Groups (`photos::groups`): files in one folder with one stem (case
  ignored; an edit `X.CR2.xmp` counts as `X` and keeps `.CR2`) are one
  photo; all take the date of the lead (`lead_rank`: date inside, then
  name, then change date; a photo before a raw file before a video).
- Bursts (`plan::number_shots`): files whose new name (without the kept
  part and extension) in its destination is shared by more than one group,
  or is taken on disk by a file outside the list, get `-1`, `-2`… per
  group, in natural order of their current names, skipping numbers taken
  on disk; identical copies (`view.identical`) count as one group (alone
  they are not numbered) and take their original's number, so the
  duplicate check flags them. A file numbered back to its own name
  is unchanged (stable on a second run).
- Folders (`folders`, default `{year}/{year}-{month}`): made in
  `library_root(base, levels)`, the folder the file was added with, climbed
  above up to `levels` date-named folders (digits, separators, month names).
- "Set the file date" (`set_modified`): `PreviewItem::touch` (the shot's
  local time as Unix seconds; not for change-date shots); after apply the
  app calls `History::set_times` for each done operation's destination,
  which records the old date (seconds, nanoseconds) in the entry; undo
  sets it back before reversing the renames (copies' stamps are updated so
  undo still removes them).
- The list marks: date from the name (auto, tip), from the change date
  (choose, tip), none (none, tip). Identical copies and similar pictures
  work as for any files.

### 2.5d Details inside videos (`videotags`)

- Movie and TV show rules (TMDB source) `videoTags`: after the rename
  (renamed matched videos, and those already named right, counted on the
  button), the app's `write_video_tags` fetches each movie's details, each
  show's details and season once (and the movie's / season's, else
  show's, poster at `w780`) and writes, into MKV/WebM and MP4/M4V/MOV
  (told by their first bytes; anything else is reported
  `videoUnsupported`) what the `.nfo` holds (`tmdb::video_meta`,
  `tv::video_meta`): title, original title (when different), tagline,
  date, synopsis, genres, keywords, countries, studios, age rating in
  Jellyfin's form (`PG-13`, `BR-14`, from the options' country), TMDB
  average, directors, writers (Writing department), producers (5),
  composers, cast (20, with characters), collection with the movie's
  place in it (`/collection/{id}` parts by release date, undated last),
  YouTube trailer (`https://www.youtube.com/watch?v=`), IMDb and TMDB ids,
  the poster (`w780`) and the background (`w1280`); for episodes the show's
  original title, tagline, genres, keywords, age rating, studios, first
  network, main cast (aggregate credits, first role) and trailer, plus
  season, episode, the episodes' directors and writers, the first
  episode's guest stars (20) and score (several episodes: titles joined
  by ` / `, the first's number, date and synopsis).
- Options (rule fields `videoClean`, `videoTracks`; `videotags::Options`):
  `clean` drops, in Matroska, every Tag without a track/chapter/
  attachment UID and every attachment that is not a font (by MIME
  `font/*`, `application/x-font*`, `application/font-*`, TrueType/
  OpenType/EOT, or extension ttf/otf/ttc/woff/woff2/pfb/fon); in MP4,
  every old `ilst` item and the loose `udta` texts (`©…`, 3GPP `titl`,
  `dscp`, `perf`…, `name`, `Xtra`); chapters and track statistics stay.
  `tracks` renames audio and subtitle tracks (`tracknames`): the
  language's own name (table of 47) plus a region where it matters
  (pt BR/PT, es 419/ES, zh Hans/Hant, fr CA; from the tag, `pob`, or the
  old name), then details in that language (forced, signs & songs, SDH,
  commentary, audio description; from flags or old-name words, which
  also set the Matroska flags); an undetermined track takes the language
  its old name says (`Language` and `LanguageBCP47`, MP4 `mdhd`/`elng`).
  Tracks still sharing a name are told apart, step by step, by the rest
  of their old names (addresses, `@handles`, plain words: codec, channels,
  "subtitle", language and detail words dropped; joiners trimmed), then
  audio channels + codec / subtitle format, then a number. Video tracks
  lose their names. MP4: `udta/name` set and `hdlr` name set (default
  handler names when none; C or counted string kept).
- Never a rewrite. The plan is a set of same-length patches inside the
  file plus a new tail from a cut point. Everything changed (patched
  ranges, the part cut) is saved in one history file before any write;
  the tail is written and synced first, then the patches, then synced;
  a failure puts back what was written. `Backup.video` (`VideoEdit`:
  old/new length, patches with the hash of the written bytes, cut) lets
  undo restore them and cut back to the old length, only when the file
  still has the new length and the written bytes (`videoChanged`
  otherwise).
- Matroska: needs a known segment size ending at the end of the file and
  known element sizes; new Tags (Tags of tracks/chapters/attachments kept
  as they are; whole-file Tags kept without the simple tags written anew,
  or dropped with `clean`: movie level 70 COLLECTION TITLE, level 50
  TITLE, ORIGINAL_TITLE, TAGLINE, DATE_RELEASED, SYNOPSIS, GENRE,
  KEYWORDS, LAW_RATING, RATING (0–5: TMDB's / 2), PART_NUMBER (in the
  collection), COUNTRY, PRODUCTION_STUDIO, DIRECTOR, WRITTEN_BY, PRODUCER,
  COMPOSER (one simple tag each), ACTOR with a nested CHARACTER, TRAILER,
  IMDB, TMDB; episode level 70 the show's TITLE, ORIGINAL_TITLE, TAGLINE,
  GENRE, KEYWORDS, LAW_RATING, PRODUCTION_STUDIO (network first), ACTOR,
  TRAILER, IMDB, TMDB, 60 PART_NUMBER (season), 50 TITLE, PART_NUMBER,
  DATE_RELEASED, SYNOPSIS, RATING, DIRECTOR, WRITTEN_BY, ACTOR (guests))
  and, with a cover or `clean` finding a non-font, new Attachments
  (others kept, copied up to 64 MB; old `cover.*`, `small_cover.*`,
  `cover_land.*` replaced by `cover.jpg`/`.png` and the background as
  `cover_land.jpg`; none left: the element and its SeekHead entries go)
  are appended; the old elements become Void by rewriting only their
  header; SeekHead entries of moved elements updated in each SeekHead
  holding them, missing ones added to the first; a SeekHead is rebuilt in
  its place plus the Voids right after it (padded with a Void; a 1-byte
  gap absorbed by a longer size field); when it does not fit, the whole
  SeekHead is appended and the old place keeps one entry pointing to it
  (a SeekHead may point to another, as mkvpropedit writes them). Info (title:
  `Show - S01E02 - Title` for episodes) and, with `tracks`, Tracks are
  rewritten in a run from their own start over the following elements
  that are Void, old Tags/Attachments made Void, or each other (laid out
  one after another, Info and Tracks moving up within the run and their
  SeekHead entries following, the rest a Void header): choices tried
  fewest-compromises first (Info with the new title, without the old
  title, as it was; Tracks named, as they were); nothing fits → both
  left as they were. The segment size is rewritten in its own byte
  length. CRC-32 elements of rebuilt elements are dropped.
- MP4: the single `moov` (not fragmented: no `mvex`/`moof`; ≤ 256 MB) is
  rebuilt with `udta/meta/ilst` items `©nam`, `©day`, `desc` (≤255
  characters), `ldes`, `©gen`, `stik` (9 movie, 10 TV), `tvsh`, `tvnn`,
  `tven`, `tvsn`, `tves`, `covr` (13 JPEG / 14 PNG), free-form
  `----:com.apple.iTunes:` `iTunMOVI` (plist: cast incl. guests,
  directors, screenwriters, producers, studio), `iTunEXTC` (US only:
  `mpaa|PG-13|300|`, `us-tv|TV-14|500|`), ORIGINAL_TITLE, TAGLINE,
  LAW_RATING, RATING (0–10), KEYWORDS, COUNTRY, PRODUCTION_STUDIO,
  COLLECTION, COLLECTION_PART, TRAILER, IMDB, TMDB (free-form items told
  apart by name; ours replaced on a later write); other items kept; ISO
  (version/flags) or QuickTime `meta` kept as found, created ISO with an
  `mdir` handler. Placed in the old `moov` plus the `free`/`skip` boxes
  after it when it fits exactly or leaves ≥ 8 bytes (a `free` pads);
  rewritten from its start when it is the last box; else appended and
  the old one's kind patched to `free` (a last box sized "to the end"
  gets its 32-bit size, else `videoNoRoom`). Media data never moves, so
  chunk offsets stay right.
- Checked on copies of real files (MKV from mkvmerge and from FFmpeg,
  1.4 GB; MP4 from FFmpeg): FFprobe reads every tag and the cover,
  FFmpeg decodes without errors, undo gives byte-identical files;
  partial downloads (zero-filled) are refused. Cleaning and track names
  checked on FFmpeg- and mkvmerge-made MKVs (named tracks, font and junk
  attachments, site tags) and FFmpeg MP4s (index first and last):
  mkvmerge reads them without errors or warnings, names and forced flag
  as expected, font kept, junk gone; FFprobe reads the tags, handler
  names and `iTunMOVI`; undo byte-identical. On copies of 8 real
  episodes (5 MKV up to 2 GB, one with 41 subtitle tracks and one with an
  attached font; 3 MP4): written in 0.16 s in all, every track renamed
  in place, mkvmerge without errors, every packet read as before, undo
  byte-identical.

### 2.5c Subtitles (`subtext`, `mkvsubs`, offline)

- Rule `subtitle` { toSrt, utf8 (default on), ads, hearing, shiftMs,
  fpsFrom, fpsTo, extract, extractLangs } (+ UI-only `original`
  keep|delete for files made SubRip). It renames nothing except the
  extension: a text subtitle in another known format becomes `.srt` with
  `toSrt` (not a MicroDVD whose frame rate is unknown). Not a lookup rule.
- Formats, told by content (never by extension): SubRip, WebVTT,
  SubStation (SSA/ASS: `[Events]` `Format:` order, styles' Italic),
  MicroDVD (frames; rate from `{1}{1}23.976`, else from the video beside
  whose stem starts the subtitle's: MKV DefaultDuration, AVI strh
  rate/scale, MP4 mdhd scale over the first stts delta), SubViewer 2,
  SAMI (read only; first class with text). Picture subtitles (VobSub
  `00 00 01 BA`, PGS `PG`) and unknown content are never touched, not
  even recoded.
- A document keeps everything but its cues verbatim (SRT head, VTT
  NOTE/STYLE/REGION blocks and cue ids/settings, ASS sections and other
  fields, MicroDVD rate line, SubViewer header); editing rewrites only
  cue times and texts; a file unchanged by the edits is written as it was
  (no normalisation). Line end: the most used one. SRT reading is
  forgiving (BOM, `.` or `,` and 1–4 digit fractions, missing numbers, a
  cue's next number without a blank line, stray lines kept with the
  previous cue; whitespace-only lines kept).
- Encodings: UTF-8 (BOM kept), UTF-16 with BOM, else the legacy encoding
  of the language in the name (`.ru` 1251, `.pl` 1250, `.el` 1253, `.tr`
  1254, `.he` 1255, `.ar` 1256, Baltic 1257, `.vi` 1258, `.th` 874, `.ja`
  Shift_JIS, `.ko` EUC-KR, `.zh` GBK / Big5 for TW/HK/MO, Western 1252),
  else chardetng's guess (`text::guess_encoding`, the detector Firefox
  uses), else 1252. Output keeps
  the encoding unless `utf8`; a character the old encoding cannot hold
  makes it UTF-8. Invalid UTF-8 with no other reading: refused
  (`subEncoding`). Downloaded subtitles are decoded the same way, with
  their language.
- Ads (line level): subtitle sites' notices anywhere; at the edges (first
  or last 6 cues, first 2 min, last 3 min), lines ≤90 characters with a
  credit (`subtitles by`, `legendas por`, `tradução de`, `X:`…, the word
  then at most two more, then by/por/from/colon) or a web address alone
  (≤2 other words) or with selling words (visit, acesse, download,
  torrent…). A cue whose line is a credit heading alone (`Legendas:`)
  goes whole. Nothing left → refused (`subNothingLeft`), never an empty
  file.
- Hearing-impaired (line level): `[…]` always; `(…)` when in capitals
  (not in all-capitals files), alone on the line with ≤4 words, or
  before the speech with one word or a capitalised ≤3-word name; a
  speaker in capitals before a colon only when lower-case speech follows
  on the line (signs like `WANTED: OGRES` stay); lines of only music
  notes. Cuts take their spaces; empty `<i></i>` and `{\i1}{\i0}` are
  removed; a dialogue left with one line loses its dash. Cues emptied by
  the edit are removed, cues empty already stay.
- Timing: `t × fpsFrom/fpsTo + shiftMs`; cues ending ≤0 removed, starts
  clamped at 0; WebVTT inline timestamps follow.
- To SubRip: time order, CRLF, numbered from 1; VTT voices/classes/ruby/
  timestamps dropped, `line:` near the top → `{\an8}`; ASS `\N`, `\h`,
  `\i \b \u` (overrides with other letters, like `\iclip`, ignored),
  `\an7-9`/old `\a` on top → `{\an8}`, drawings (`\p1`) skipped,
  comments skipped, a style with Italic wrapped in `<i>`, identical
  layered lines once; MicroDVD `{y:…}`/`{Y:…}` styles. The original is
  left with its own extension (`.ssa` told by `[V4 Styles]` without
  `v4.00+`) or trashed (`bookconv::finish`); a name taken → `convertTaken`.
- Edited in place: old bytes saved in the history entry's folder
  (`sub-<name>`), new content written to the `.renome-tags` temp and
  renamed over; `Backup.saved` names the copy and undo writes it back
  the same way. Converted: `Backup.converted` as books.
- Extraction (MKV/WebM): tracks from `Tracks` (number, `S_TEXT/UTF8`,
  `S_TEXT/ASS|SSA`, `S_TEXT/WEBVTT`/`D_WEBVTT/*`; others counted as
  pictures), language BCP 47 else ISO 639-2 else `eng`, FlagForced,
  FlagHearingImpaired, CodecPrivate, ContentEncodings (zlib or header
  stripping for frames, zlib for the private data; encryption or others →
  unreadable). One sequential pass over the clusters (1 MiB buffer,
  others' blocks skipped by header; unknown-size clusters ended by the
  next non-child id; Xiph/EBML/fixed lacing; BlockDuration, else the
  track's default duration, else the next start capped at 5 s). Files:
  `<video stem>[.<lang>][.forced][.sdh].<srt|ass|vtt>` (unknown codes kept
  as written, `und` none, `.2`… for repeats), names taken skipped, written
  with create-new + sync, cleaned (ads, hearing, SRT) but never retimed;
  recorded as created files (undo deletes them). Checked against ffmpeg
  on 61 real tracks: same lines and times to the millisecond (ffmpeg
  trims leading spaces; Renome keeps them).
- Preview: `subFix` {convert, encoding, ads, hearing, retime, noFps}
  per subtitle (from a cached `Summary`), `subExtract` / `subPictures`
  per MKV; tags in the list. After the rename (after the shows' `.nfo`,
  before downloads) the app's `subtitle_tools` runs the jobs with
  progress (`subtools-progress`, with the part of the video read) and
  Stop; files already named right are included (confirm line).

### 2.6 Order of operations

- Preview: each file's name goes through the rules from top to bottom
  (lookup rules use their choices, made on the name the rules above give);
  then the folders: shared roots and folder levels unified, a show's, a
  movie's, a comic series', a book's and (with music folders) an album's
  own folder found, collections kept, songs' companion files following
  them; then, with the option "If two files end up with the same name,
  add (2), (3)…" (off by default; `View::number_clashes`), each later file
  whose target is another's or a file that stays gets ` (n)` before its
  extension, the first free n (identical copies left to be flagged);
  then the checks: names, repeated targets, characters the target
  disk refuses, targets that exist; last, the old folders that keep
  files.
- Rename: the renames (written down first, two phases, deepest first),
  then the cue sheets and playlists that cite them, then the folders left
  empty, then the history entry; after it, each recorded in that entry,
  the movies' `.nfo` and images, the albums' covers, the playlists, the
  songs' tags, the books' cover and `metadata.opf`, the comics converted
  to CBZ and the details inside comics and books (one pass), the shows'
  `.nfo` and images, the subtitles fixed and taken out of videos, the
  subtitles downloaded.

### 2.7 ROMs and disc images (`rom`)

*Phase 2 additions (see the end of this section): other DAT forms, a game
filter, the DAT of what is missing, a DAT from a folder, and the
comparison of two DATs.*

Identifies files by **content** against DAT files the user brings, names
them as the DAT does and reports what is complete, partial, absent or
unknown. The program ships no DAT and no game data: every name comes from
the user's DATs at run time. Examples here and in the manual use made-up
names. Phase 1 of `docs/ROM-PLAN.md`; the same code (`renome_core::rom`)
serves the window's rule and `renome-cli` (`rom` rule and `rom` command,
8.5).

- **DATs**: XML in the Logiqx form (`datafile`, `header`, `game` /
  `machine` / `resource`, `rom` / `disk` / `sample` with `size`, `crc`,
  `md5`, `sha1`, `status`, `merge`, `bios`; `cloneof`, `romof`). A folder
  of DATs is every `.dat` and `.xml` in it, with its subfolders. A file
  that is not XML is `datBroken`, XML of another kind `datNotDat`, a DAT
  over 700 MB `datTooBig`; the others are read. A file of the DAT with no
  hash (and not marked as without dump) is left out of it.
- **Which files**: the folders given, with their subfolders (hidden files
  and folders are not entered). Names matching the ignore list (`*`, `?`,
  case does not matter) and, when given, extensions outside the list are
  left out and counted as ignored.
- **Reading**: a file whose size no item of the DATs has is not opened.
  CRC-32 is always worked out; MD5 and SHA-1 only when the DAT has items
  with no CRC, or when two candidates differ only in them (then those
  files are read again). zip: the size and CRC come from the header (no
  unpacking); 7z and RAR: the content is read. Several files are read at
  once (up to 4, or `--threads`), with progress by bytes and Stop. What
  was read is kept in the cache folder (`roms/hashes.json`) while a file's
  size and modification time are the same; `--fresh` / "Read everything
  again" ignores it. A renaming done by the module moves what was kept to the
  new names, so the next scan does not read everything again. A file or
  archive that cannot be read is listed apart.
- **Matching**: size and CRC (or SHA-1, MD5 when the item has no CRC),
  confirmed by the other hashes when both sides have them. The name never
  matches; it only gives a hint to an unknown file named as an item: of
  another size or of its size with other content.
- **Per game** (`DatReport`): *complete* (every item that can be found,
  found), *partial*, *absent*, or *nothing to find* (all without dump).
  Items without dump never count as missing (listed, or hidden with
  `show_nodump` off: the window's rule option **List the no-dump items in
  the report** (`showNodump`, off by default; in the reading options),
  the CLI's `--no-nodump`); a found file that matches a bad dump is counted and
  flagged; per item: right name, other name, capitals only, bad dump,
  missing, no dump.
- **MIA** (`mia="yes"` on a DAT item, `Item::mia`): the item has hashes and
  is matched like any; when nothing is found for it its state is `mia`
  (`totals.mia`), it is not missing (not in `totals.missing`, the missing
  lists or the fix DAT), the game is judged without it (only MIA items left:
  *nothing to find*), and the rebuild does not count it among the files a
  set lacks. The report shows it with the label "MIA" in grey.
- **My collections** (`settings.romCollections`: id, name, the rule's step,
  DAT name and its `choiceKey`, folder, last exam: date, complete, games,
  partial, unknown): saved from the window of the DAT block (needs a DAT in
  use and a folder: the list's common folder, or one picked); opening one
  clears the list, loads the rule, adds the folder and examines. After each
  exam, the collection the list is of (when the DAT in use is of the same
  system, project and kind) keeps the rule as it is and the exam, with the
  DAT path it was made with (`exam.dat`). Saving takes the last exam only
  when the window says it was made with the DAT being saved (`examined`:
  the report kept in Rust may be of another DAT of the same folder); a
  collection replaced by name keeps its old exam only for the same
  `choiceKey`. The window lists them by name; a ring in the accent colour
  replaces the green/yellow dot when the step's DAT is not `exam.dat` (a
  newer version took its place: `remap_dats`). Clear keeps an open
  collection (and sending to its folder) while the Game rule still uses its
  DAT (`Roms.collectionInUse`). Exports are named after the open collection,
  else the DAT: `Name (missing).txt`, `Name (report).json` (the words in the
  interface's language).
- Changes of the options made in Rust (library, choices, collections) run
  one at a time in the window (`Roms.#serial`), and each takes back only the
  keys it changed: two at once used to restore each other's old library
  (lines left naming copies a newer DAT had replaced). At start
  (`migrate_library`), library lines inside the program's own folder whose
  copy is gone are dropped (`prune_library`).
- **Exam by set** (`arrangement` rule option: `split`, `merged`,
  `nonMerged`, `standalone`; empty: by file; the CLI's `--arrangement`; shown
  in the card only for a DAT whose games share files, `sharing`): after the
  scan, each container (an archive's name without extension, or the name of
  the folder of loose files) named like a game of a DAT it holds files of is
  compared with the set `rebuild::sets` gives for that arrangement. Report
  `sets` (`SetIssue`: DAT, game, path, state, missing, misplaced, surplus):
  *incomplete* (an item the set asks for is not in it), *surplus* (all there,
  plus files of another game of the DAT, `misplaced`, or of none,
  `surplus`), *repeated* (a second container for the same game), *unneeded*
  (a game with no set of its own, a clone in merged). Counts `totals.setsOk`
  / `setsBad`. Items are matched by size and hashes, never by name; sets
  under another name, and capitals-only differences, are not reported. The
  report window's **Sets** tab, `groups.sets` in JSON, a `sets` section in
  CSV and a text section carry it; nothing is changed (the rebuild fixes).
- **DAT swapped for a newer version** (same system, project and kind, the
  library's `choiceKey`): the choices stay and the DAT comparison window
  opens at once with the old and the new DAT, ahead of scanning again.
- **Checks**: always all on (missing items, name, capitals, size,
  content, leftovers); the names and capitals are put right in the plan,
  the rest only tell. They had been switchable one by one; the person
  asked to take that away, the preview being the control. A saved rule
  with the old `check…` fields still loads (they are ignored).
- **Names**: a loose file takes the item's name (`{file}`); an archive
  that holds every item of a game, and nothing the DATs do not know, takes
  the game's name (`{game}`) and keeps its extension. Fields: `{file}`,
  `{item}`, `{ext}`, `{game}`, `{description}`, `{year}`, `{maker}`,
  `{parent}`, `{system}` (the DAT's name); an unknown field is
  `romTemplateField`. Characters a file name cannot have are replaced by
  `_`. Of several clones that hold the same files, the one with the fewest
  files is the game; a file that fits several games with different names
  is not renamed (listed as ambiguous).
- **Plan**: the renames come out as ordinary operations (SPEC §4: History,
  undo, two-phase renaming). A name another file already has on the disk,
  or that an earlier operation takes, is left out with the reason (`exists`
  / `repeated`); of identical copies only the first is named. With a
  **destination** (copy or move; optionally in a folder named for the DAT)
  every identified file goes there with its right name, and files already
  named right but elsewhere are listed as misplaced. Nothing is ever
  deleted.
- **Report**: totals; the games by verdict (*complete*, *incomplete*,
  *absent*); unknown files (with hints); groups of the same content in
  several places; ambiguous; unreadable; ignored; the plan and what was
  left out. Everything is always checked (names and capitals, sizes,
  content, missing items, leftovers): there are no checks to switch on or
  off, the preview is the control. Each game is a block with its items
  (*present*, *missing* with the size and hashes to look for it by,
  *left over* in an archive); the file lists come **by folder** (the path
  once, then names: `Report::grouped`). The report is **exported** as
  text (blocks per game, files by folder), CSV (a row per file, the folder
  in a column of its own) or JSON (`rom::export`; `rom scan --format
  txt|csv|json -o FILE`, the window's *Export report*); the words come
  from the caller's translations (`rom::LABELS`). Lists of complete and of
  not-complete games, one per line (with the description when asked).
  The report is kept whole in memory, but **what is asked of it is cut**:
  `Report::overview` (the counts and the DATs that have a file of the list,
  with theirs), `games_page` (one DAT's games of the verdicts shown, with
  the words searched for, at most `PAGE_MAX` = 200 per call) and
  `list_page` (the lists of files, by folder) are what the window asks
  for; the window opens one DAT at a time, 100 games a page, 500 at most
  on screen. A DAT **no file of the list is a game of** is `idle`: its
  games are neither kept nor counted in the totals (`idle_dats`,
  `idle_games` say how many); of a game nothing was found of only the
  name, description and number of files are kept. Exports are written a
  DAT at a time to a writer (`rom::export_to`, with a progress callback;
  `export_capped` for the command line, which shows 500 games on the
  screen and says how many were left out: `-o FILE` writes all). After a
  scan the memory the DATs took is given back (`rom::trim_memory`).
  *Fast scan* is the cache: only changed files are read again.
- **The rule `rom`** ("Game"): the way in is the main list, like any
  other rule. The files are added as usual; the rule's card holds the
  DATs (one path per line: files or folders; the card lists them one by
  one, by name, with a search, a scroll of its own, a button per row and
  *Remove all*; a folder added goes in as its files; a missing file shows
  as *not found*: `rom::inspect`), `system`, `extensions` (comma
  separated), `ignore` (one pattern per line), `looseName`, `archiveName`,
  `byDat`, `fresh` and `pack`. A scan (the card's button; the command line
  does it before the preview) reads the DATs and the files of the list
  and gives each file a result (`FileResult`: *identified*, *partial* (an
  archive with some of a game and nothing else), *extras* (an archive
  with files the DAT does not know), *repeated*, *ambiguous*,
  *unreadable*, *unknown*, *ignored*, or *pending* when the list changed
  since), with `missing` (the game's files lacking: in the list for a
  loose or whole file, in the archive for one left alone) and `extra`
  (files in an archive that are not the game's); the preview
  (`View.roms`) names each file by it: an identified file takes the name
  the DAT gives it (nothing when the name is right), a repeated one keeps
  its own, the others are left alone, and each carries the state of its
  game as a tag (*incomplete game: N missing* beside the DAT's, *incomplete:
  N missing*, *leftovers: N*). **Discard:** the rule keeps at most the
  games the DAT lists that the selection leaves in; with the renames it
  discards (`flow::after::discarded`, `PreviewItem::rom_discarded`) the
  files *unknown*, the copies (*repeated*: the same content, or a second
  file of a game that already has one; which one stays is decided in
  `rom::scan::plan`, in this order: an archive over a loose file, one
  already named as the rule names it, the fewest folders below the folder
  all the files are under, then the path; the copy records the file that
  stays in `FileResult.copy_of`, which the report's repeated list groups
  by) and the identified versions
  *outside* the selection (`Pick::Outside`, not renamed first) and an archive
  with only part of a game, nothing else, when another file holds the game
  whole (the scan turns it *repeated*), unless the person said to send them
  anyway. Renaming in place with no folders asked for, the games kept (identified, not outside the selection) go up to the folder added with (`Move::Into` with no levels, from `Rule::Rom`; `move_target` leaves it to `send_rest` when sent elsewhere). Copying (`Preview::copy`) discards nothing. After the discard (`prune_empty_folders`) the folders the discarded files were in, up to and including the folder added with (`PreviewItem::root`, never above it), are removed when no file is left in them (only empty folders). Every
  file of the rule that is not kept (`rom::Lot`: `FileResult::lot`, kept
  = identified and not outside the selection) is held as it is before the
  renames (`plan::hold_rom`, no name, no folder, unless the person said to
  send it), so a copy never takes a template folder nor competes for the
  kept file's place, and `folder_moves` never counts the rule's files as
  a folder's leftovers. They go to the Trash, or, with the rule's one
  quarantine (`quarantine` and `quarantineDir`, read from the old
  `unknownQuarantine` and `unknownDir`; the old `backup` is dropped), are
  moved there in the folders they were in below the folder they were
  added with, whose own name is kept (`rebuild::quarantine_place`, the
  deepest root wins; `name (2)` only when that place is taken; undone by
  the History; the Trash is not); the originals a rewrite replaces and
  old sheets go the same way, and so does a rebuild's quarantine
  (`Options::quarantine_roots`: the window passes the list's roots, the
  command line its paths). What goes there leaves the window's list
  (`AfterReport::quarantined`), and after renaming in the same folder the
  window examines the list again. A renamed entry keeps its `base` while
  still under it (so `{letter}` is not applied from the new folder). What is discarded is out of `pairs`, so the
  packing and the rewriting of archives only see what is left; the old
  `dropUnknown` option no longer exists (always on). With `byDat` the file goes into a folder
  named for its DAT, inside the folder it was added with (with a
  destination, inside the destination); one already there stays.
  A loose file of an incomplete game of several files gets one more
  level, a folder of its own named as its archive would be
  (`FileResult::own_folder`), with or without a template.
- **Pack** (`pack`): after the renames, each game whose every file (that
  can be found) is among the files where they go becomes one zip named
  with `archiveName`, in the folder of its first file, the items inside
  under the DAT's names (a game of one file too). The zip is written the
  same way every time (names in a fixed order, one fixed date, deflate
  level 9, no extra fields), written to a part file, **read back whole and
  compared** with what went in, and only then renamed into place; the
  History entry gets the record (`packs`: the zip and, for each file, its
  place, size, sum and date) **before** the originals are taken away.
  Undo puts every file back where it was, with its date, checks it, and
  only then deletes the zip; a zip that changed since, or a place something
  else took, is left as it is and told (`romUndoPackChanged`,
  `romUndoPackTaken`). Incomplete games are not packed. The zip is not
  claimed to equal, byte for byte, the canonical zips of other tools.
- **Destination and not identified**: with "Move/Copy to another folder"
  (SPEC 4) the rule works as the movie rule does: a file that is not
  *identified* or *repeated* (also *pending*), and an archive that is
  *partial* or has *extras*, stays where it is, with its tag, until the
  person clicks it (or, on the command line, passes
  `--move-unidentified`); the bar and the confirmation count them (apart:
  archives that fall short, and the games of the list that are
  incomplete). A file already where it goes needs nothing. An archive that
  falls short is never renamed.
- **Window**: the card shows the DATs (see above), `Scan` (progress by
  bytes in the box over the list, with Stop) and `View report`. The report
  window has a summary on top, the games as blocks (the folder once, the
  items with an icon each, the missing ones with what to look for them
  by), the unknown, the repeated and the rest by folder, and *Export
  report* (TXT, CSV, JSON) beside the lists of present and missing games.
  It only shows, the renaming is the list's. What was found follows the
  files renamed and is forgotten with them, and Ctrl+Z restores it with
  the list.
- **Not in this phase**: rebuilding sets (split / merged / non-merged),
  recompressing, canonical zip, ROM headers, CHD, profiles, batch,
  quarantine, DATs in text form, DAT creation and update (phases 2 to 5).

## 3. Preview

- Table: original name → new name, with a status per row:
  unchanged, ok, conflict (with the reason). The Folder column shows the
  file's folder (home as `~`), or, in blue, `→ ` and the whole folder it
  moves to, written the same way.
- With a lookup rule on (movie, TV show, music, book, comic), a file none
  of them handles (movie: videos, subtitles, folders; TV: videos and
  subtitles; music: songs and their lyrics, cue sheets, playlists and
  covers; book: books; comic: comics) and that no other rule renames gets
  a grey "outside the rule" tag before its name, with why in a tooltip;
  the row is otherwise normal and can be named by hand.
- The new name can be edited by hand in the table (overrides the rules' name for that row; the folder the rules move it into still applies).
- Checks: empty name (including a name the rules emptied, leaving only
  the extension, which would make a hidden file), `/` or null character,
  longer than 255 bytes (on Windows, 255 UTF-16 units),
  two files with the same target, target already exists outside the batch.
  On Windows, `\ : * ? " < > |` and a trailing dot or space are errors;
  so they are on Linux when the target is on a disk that ignores case
  (FAT, exFAT, NTFS mounted so: formatted for Windows); elsewhere they
  are a non-blocking warning. Names that differ only in case count as
  the same name where the file system ignores case (see 4).
- Counters: total, changed, conflicts.
- While a long task runs (a search, reading added files, renaming and
  writing sidecar files, undoing), a box over the list says what it is
  doing, with a progress bar (moving when the total is not known yet);
  the list, the rules and the list's buttons and shortcuts wait. An
  online search (movie, TV show, music, book, comic) has a Stop button
  there: the request under way finishes, what was found is kept, the
  files not reached are left as they were (searching again goes on with
  them), and a note says the search was stopped.
- Pasted links (`links.rs`): the search field of each choice window also
  takes the item's page in its catalogue, and then fetches that one item
  instead of searching by name. Movie: TMDB movie link, `tmdbid-N`, IMDb
  link or `tt…` (TMDB `/find`). TV show: TMDB id or link, IMDb link or
  `tt…`, AniList id or link. Book (title field): an ISBN alone (10 or 13
  digits, dashes, spaces, an `ISBN` prefix; looked up like a file's
  ISBN), an Open Library work (`OL…W`, search `key:"/works/…"`) or
  edition (`OL…M`, search `edition_key:`). Album (album field): a
  MusicBrainz release or a Discogs release (needs the token). Comic
  series: a link in the catalogue the rule uses: Comic Vine volume
  (`4050-N`) or issue (`4000-N`, its volume), Metron series by number
  (`metron.cloud/series/N`; links by slug are not read), GCD series,
  MangaDex title, AniList manga, MangaUpdates series (the site's base-36
  id turned into the API's number). A link from another catalogue gives
  "not from the catalogue used here"; a number alone stays a title
  (except in the TV show field, where it is a TMDB or AniList id).


#### Phase 2 (`rom`)

- **Other DAT forms** (`rom::dattext`): besides Logiqx XML, the text with
  parentheses (`name ( key value … )`, with `game` / `machine` /
  `resource` / `set` holding `rom`, `file`, `disk` or `sample`; a `date`
  followed by a time is one value; the DOS-collection header is plain
  `Key: value` lines and its game names lose a trailing `.zip`), and the
  XML of the handheld scene lists (`<dat>` with `<games>`: `title`,
  `romSize`, `publisher`, and `romCRC` with its `extension` attribute; two
  releases with one title are told apart by `(releaseNumber)`). The
  same `Dat` comes out of all of them.
- **Filter** (`rom::Filter`, rule field `filter`, `--filter`): one term
  per line: text in the name; `/regex/` (case-insensitive); `region:X`
  (one of the comma-separated words inside a parenthesised tag of the name);
  a leading `-` leaves out. A game stays when it matches an including term
  (or there is none) and no excluding one. The games left out are removed
  from the DATs before the scan, so they are not missing and name no files.
  `romBadFilter` for an invalid expression.
  More terms (same file, `rom::filter`, used by the window, the profiles
  and the CLI alike): `lang:X` (a word of a tag made only of language
  codes, `(En,Pt)`); `category:K` with K one of `demo beta proto sample
  unlicensed homebrew aftermarket pirate debug program bios device
  baddump promo hack translation rerelease` (from the name's tags;
  `bios` and `device` also from the DAT's `romof`/device references;
  `baddump` also from the items' status); `only:retail` leaves out all of
  them but `rerelease`. Names are read by `rom::naming`, the one reader of
  names for the filter, the one-game choice and the name fields: it knows
  the three public conventions (full names `Title (USA, Europe) (En,Fr)
  (Rev 1) (Beta 2)`; dated names `Title v1.1 (demo-kiosk) (1994)(Pub)
  (EU-US)(en-ja)(beta)[h Hacker][a2]`; short codes `Title (JUE) (V1.1)
  [!] [b1] [T+Bra]`), reads every tag and, inside a tag, each part between
  commas and each word (split at spaces and `-`), so a status in any
  spelling counts (`Demo`, `Demo 12`, `Demo1`, `Trade Demo`, `Kiosk`,
  `Taikenban`, `Trial 3`, `demo-playable`, `[Demo]`) and a word inside
  another does not (`Demolition`). Regions come out under the full-name
  spelling whatever the convention (`(U)`, `(US)`, `(USA)` are `usa`;
  `UK` is `united kingdom`); short codes only in the first tag after the
  title. Languages: `En,Pt-BR`, `en-ja`, three-letter words, and a fan
  translation's language (`[T+Bra]` is `pt`). Versions: `Rev 2`, `Rev B`,
  `REV01`, `v1.10`, `V1.1`, `PRG1`, and the dated names' version after
  the title. Dump flags `[!]` (verified), `[a]`/`(Alt)` (alternative),
  `[b] [o] [u] [x]` (bad), `[h] [t] [f] [cr] [m]` (hack), `[p]`
  (pirate), `[T±…] [tr …]` (translation). Arcade sets with tagless names
  are read by their description (regions not taken from it). **One game per family**: the line
  `single` (or `1g1r`) keeps, after the terms, the best game of each
  parent and its clones; a DAT with no parent at all has the families told
  by the title (name before its first `(` or `[`). The best is the one
  with the greatest list of scores, one per `prefer:` line in the order
  written: `region:A,B` / `lang:A,B` (earlier wins), `newest` / `oldest`
  (`Rev N`, `Rev A`, `vX.Y` in the name; none is 0), `verified`, `good`,
  `retail`, `parent`, `/regex/`; a tie keeps the first in the DAT.
  `romBadFilter` also for an unknown category or preference.
- **Game selection** (`rom::select`, the card's "Game selection" window,
  rule fields `kinds`, `languages`, `oneGame`, `regions`,
  `outsideRegions`, `criteria`), made at each scan from the game's name
  in the DAT (the name the file gets), never from the file's own name.
  Two parts. For **any DAT**: kinds of version left out (`kind=never`
  lines; `yes` and the `fallback` of earlier rules keep it; every kind is
  kept by default) and the languages wanted (empty: all; a game whose
  languages are known, from a language tag or a region of one language,
  and none is in the list is left out; a name that says none is kept).
  **One game per family** (1G1R), only for a DAT with `cloneof` (shown
  disabled for any other): the regions in the order liked, the families
  only of other regions taken last when `outsideRegions`, and the order
  of the criteria (`goodDump, official, region, language, revision,
  primary, original, verified, parent`; the language criterion uses the
  order of the language list). `select::mark` marks the report: a game
  left out (or another version of a family) is `Pick::Outside`: not
  missing when absent (dropped from the report and the counts), held back
  from moving when owned (`romHeldOutside`, a click sends it); the totals
  say `oneGame`, `narrowed`, `upgrades`, `outside`; the fixDAT asks only
  for games of the selection. The choice is kept per DAT
  (`romChoices`), with a default to save and load.
- **DAT of what is missing** (`rom::fixdats`, `rom fixdat`): one DAT per
  scanned DAT with something missing, named `fix_<name>`; games complete
  or *nothing to find* are left out, a partial game keeps only its missing
  files, an absent one all its files; items without dump are never asked
  for. Written as Logiqx XML (`rom::datmake::to_xml`, through a partial
  file).
- **DAT from a folder** (`rom::from_folder`, `rom mkdat`): the files under
  a folder (hidden ones skipped, `ignore` globs) become games: `auto` (a
  zip, 7z or RAR is a game holding its files; any other file a game),
  `folders` (each folder just below the root a game, its files at any
  depth the items; archives plain files) or `whole` (every file, archives
  hashed whole, a game). CRC-32 always; MD5 and SHA-1 unless turned off.
  Names made lowercase on request; repeated game names get ` (2)`…;
  `clones` makes a game inside a folder named for another game its clone;
  `inherit` takes description, year and maker from a DAT for games of the
  same name; header fields from options (the date is the day it is made).
  The result is ready to use as a DAT. `romFolderEmpty` when there is
  nothing to list. Stop works; the hashes are the same cache as the scan's.
  **Picked games** (`rom::from_picks`): files and folders from anywhere,
  listed as if put in one folder (a file at its top, a folder picked a
  folder of it, under its own name); one folder alone is `from_folder`;
  the default DAT name is the first pick's parent folder. The window
  (**Make a DAT…**, in the DAT library and the Utilities menu) takes
  picks, mode, lowercase, clones, ignore lines, and in **DAT details**
  name, description, version, author, URL, MD5/SHA-1 on or off and the
  DAT to inherit from (read by the window's command, `inherit` path);
  `threads` stays CLI only.
- **Comparing DATs** (`rom::diff`, `rom diff OLD NEW`): games only in the
  new DAT (*added*), only in the old one (*removed*), under another name
  with the same files (*renamed*: matched by the sizes and hashes of all
  files, when every file has a hash), and in both but different
  (*changed*: files added, removed, corrected (same name, other size or
  hash) or renamed (same content, other name)). A repeated game name
  counts once (the first). `--json` gives the structure.


#### Phase 3 (`rom::rebuild`, `rom rebuild`)

Sets are built from files found in the folders given (loose, or inside
zip, 7z and RAR archives; the destination, replaced and quarantine folders
are skipped) and matched to the DAT items by size and CRC-32 (or SHA-1 /
MD5 when an item has no CRC), confirmed by the other hashes. Loose files
are preferred to archived ones.

- **Arrangements** (`Mode`), from the DAT's own `merge` / `cloneof` /
  `romof`: `split` (an item with `merge` belongs to the parent or the BIOS
  and is left out of the set), `merged` (a game without a known parent
  holds its own files and those of all its descendants; descendants have
  no set; two files of one name with different content are a `merged`
  conflict and the later one is left out), `nonMerged` (every item the
  game lists), `standalone` (non-merged plus the BIOS game's own items
  not already present; devices are not followed). Items without dump and
  disk images (CHD) are not built (the disks are counted).
- **Output** (`Output`): `zip` per game (the deterministic zip of phase 1,
  read back before it is put in place) or a `folders` per game, items at
  their relative paths (cleaned, `..` refused as a `path` conflict). Two
  games with one name in one folder (capitals aside): `name` conflict.
  `by_dat` adds a folder per DAT. Only complete sets unless `partial`.
- **Plan** (`rebuild::plan`): each set is `create`, `replace` (something
  else is at the place, and does not hold every item) or `same` (it holds
  them all: nothing is done). The destination may not be, or be inside,
  any source folder (`romRebuildDestInSource`).
- **Run** (`rebuild::run`): sets from 7z/RAR/zip sources are staged in
  a temporary folder in the destination; every set is written beside its
  place (`NAME.renome-new`) and checked; then, in one History entry, what
  is in the way moves to the replaced folder (default `_replaced` in the
  destination) and, with `quarantine`, the source files used move there
  (archives only when every file in them was used; not at all if some set
  was not made); then the sets are renamed into place and listed as created
  files of the entry. Stop works before the moves. Undo deletes the new
  sets (and the folders it made) and puts back what was replaced or
  moved. Nothing goes to the bin.
- **CLI**: `rom rebuild PATHS… --dat DAT… --to DIR [--mode
  split|merged|non-merged|standalone] [--format zip|zip-zstd|7z|folders|loose] [--by-dat]
  [--partial] [--quarantine DIR] [--replaced DIR] [-y]` plus the input
  options of 8.5; it prints the plan and asks (`--yes` required without a
  terminal; `--json` prints the plan, or the outcome with `--yes`).
- **Window**: *Rebuild sets…* in the rule card's tools (the sources are
  the files of the list): destination, format, arrangement, options, *Show
  the plan*, then *Build*; changing an option drops the plan shown.


#### Phase 4 (headers and CHD)

- **Headers** (`rom::headers`): for a loose file the DATs know nothing
  of, the first bytes and the size say whether it starts with a header
  the DATs do not count: `NES\x1a` or `FDS\x1a` (16 bytes), the Atari 7800
  signature after any version byte, or `ACTUAL CART DATA STARTS HERE` at
  100 (128), `LYNX` (64), and a 512-byte block when the size leaves
  512 over a multiple of 1 KiB or 8 KiB. If the size without it is one the
  DATs have, the rest is hashed too (`Inner::headerless`, kept in the
  cache) and, when the plain hashes match nothing, identifies the file.
  Identifying never changes the bytes. Since 2026-12-02 the header is
  taken off only for a DAT that says it is headerless
  (`headers::headerless_dat`: "headerless" in its name or description):
  renaming with the rule's `unheader` (on by default) writes the loose
  file without it, and a rebuild writes the item without it; for any other
  DAT a rebuild writes the whole file (header kept, size and CRC of the
  whole file: loose files are read, archive members from the zip/7z list;
  a RAR member falls back to the cut copy). The table is fixed (not
  user-editable).
- **CHD** (`rom::chd`, versions 3, 4, 5, big-endian): the header's SHA-1
  (and MD5 in version 3) is the file's hash; the content is not read. A
  version this reader does not know makes the file unreadable. A disk
  item's name takes `.chd` when it has none.
- Later additions to the rebuild (`rom::rebuild`):
  - **Outputs**: `Output::{Zip, ZipZstd, SevenZ, Folders}`. 7z is non-solid
    LZMA2 (one block per file, `sevenz-rust2` with its `compress`
    feature), read back and checked against size+CRC before it goes in
    place (`romRebuildVerify`); `ZipZstd` is the zip writer with method
    93 (zip crate's `zstd` feature), level 15, read back like a zip.
  - **Disk images (CHD)**: a source found by the SHA-1 of its header is
    copied as it is (`GamePlan.disk`, `copy_disk`): beside the archive in
    a folder named for the game, or inside the game's folder for the
    `Folders` output. Checked by size and by the header's SHA-1 in the
    copy; already in place is told by the same, never by hashing the
    whole file. `Totals.disks` now counts the disks no file was found for.
  - **Headers**: `Origin.skip` bytes; a loose file found through its
    headerless hashes is staged as a copy of what follows the header
    before it is written. Only the built-in rules exist
    (`headers::header_len`, `headers::may_have_header`); the person's
    table (`sig`/`size` lines, `--header-rule`) was removed on
    2026-12-01, and a kept reading made under it
    (`SavedContainer.rules` not 0) is read again.
  - **Standalone**: the BIOS chain (`romof` of a BIOS) and the
    `device_ref` machines, transitively, each once; `Entry.devices`.
    The `<mame>` listing root is read as a DAT.
  - `Options.gentle` / `Reading.gentle`: one reader at a time, lowered
    thread priority (`setpriority`; no effect on Windows besides the
    single thread).
- CLI: `rom empty-quarantine DIR [--older-than DAYS] [--dry-run]`
  (`rom::quarantine`, to the Trash); in the window, under the
  rebuild's quarantine folder (`RomQuarantineEmpty`, `rom_empty_quarantine`):
  a dry run counts what is already there as the folder or the days change
  and after each rebuild (nothing shown while the folder is missing or
  empty), the button sends; the folder last used by a rebuild is
  remembered on the computer (`renome.romQuarantine` in the page's
  storage) and offered; `rom batch FILE.json [--only NAME]
  [--stop-on-error]` (a list of profiles `{action, name, <long option
  names>, paths}`; each runs as the same `rom` command would);
  `--gentle`, `--format zip-zstd|7z`. The window has the
  Verify integrity button (`rom_verify`).
  - **Track sheets** (`rom::sheets`): a `.cue`/`.gdi` the DAT lists and
    no source matches is made from a loose sheet of the person's by
    replacing its track names (`FILE "x"` / the fifth column of a GDI)
    with the DAT's; kept only when size and codes equal the DAT item's
    (`Origin.text`, staged like a header-less copy). The scan alone does
    not rewrite sheets.
  - **Own library** (`rom::store`, commands `rom_dat_import`,
    `rom_sheets_import`, `rom_sheet_sets`, `rom_store_forget`,
    `rom_store_dir`): `<settings dir>/library/dats/<project>/<system>/` and
    `library/sheets/<project>/<system>/` (project and system from the DAT's
    header via `describe`; sheets from a Redump-named zip, else the
    folder's name). Import takes DAT files, folders and zips (the entries
    `.dat`/`.xml`), skips what is not a DAT (key), copies by content: the
    same bytes are reused, other bytes under the same name go to
    `name (2).ext`; a DAT of the same family (project, header name,
    parent/clone) with a later date/version deletes the older ones
    (`Imported.replaced`, rules remapped); `DatFile.versioned` (MAME,
    FinalBurn and kin, by header name/description/project) or `keep_all`
    puts the version in the family and in a subfolder, so nothing replaces
    it, and `choiceKey` adds the version and an older one is skipped
    (`romStoreOlder`). `forget` deletes only what `inside(library, path)` says
    and the folders it empties. `settings.romLibrary` lines are the copies;
    the page moves an old library once (`Roms#migrate`, after
    `settings.json.bak-<seconds>`) and rewrites the rules' `dats`. When a
    rule names no `sheets`, the scan and `rom_sheets_summary` use
    `library/sheets`.
  - **Sheet library** (`Rule::Rom.sheets`, `--sheets PATH` repeated, the
    Track sheets window `rom_sheets_summary`): folders of `.cue`/`.gdi`
    files (≤ 1 MiB, found by `rom::scan::walk`), looked up by what they
    hold: `sheets::Library::find(&Want)` takes the file whose size and
    every hash the DAT gives equal the item's (never by name; an item
    with no hash finds nothing). In the scan, each loose file of an
    identified game gets `FileResult.sheets` (name in the DAT, library
    file) for the game's sheet items nobody has as listed (an old
    version found is an unknown file, so the item counts as missing).
    Renaming (`flow::after`, `rom_sheet_jobs` → `Work::rom_sheets`)
    puts each beside the game as it is named, after the loose files'
    renames and before the packs: an existing file of that name goes to
    the quarantine folder (the trash without it) in its own History entry,
    then the sheet is copied (`Operation.copy`) and read back to check
    it equals the library's file. The question says how many
    (`confirmRomSheets`), the notice says how many were put
    (`romSheetsN`). Not done: sheets inside archives, a missing track,
    the rebuild (it still only rewrites the person's own sheet).
  - **Convert** (`rom::convert`): a `rebuild::Plan` built from the
    archives of a folder (items `Origin{path, inner}`, same names); the
    run is `rebuild::run` as it is (staging, write beside, read back,
    originals moved by `History::apply_with`). Same-place conversions
    are `Action::Replace`; a changed extension moves the old file
    through the quarantine slot of the options. CLI `rom convert`, window
    `RomConvert.svelte` (*Convert archives…*; `rom_convert_plan`, then
    `rom_rebuild_run`).
  - **Loose output** (`Output::Loose`, CLI `--format loose`, 2026-12-02):
    a game of one file is that file at `DIR/<item name>` (no folder); a
    game of several files is a folder (`GamePlan.output =
    Some(Folders)`). Already in place is told by size + CRC of the file
    (a CHD by its header). Links (`--link hard|soft`) work with folders
    and loose output, for whole loose sources only (not archive members,
    not files that need a header cut, untrimming or reordering). The
    window shows *Rebuild sets…* for every DAT (it was only for DATs of
    several files a game); loose is its default for those, and the
    arrangement is only offered for them.
  - **Fixes when renaming** (`headers::Fix`, 2026-12-02): the scan keeps
    how a file was found when not as it is (`Found.fix`: header length,
    byte order, fill byte and size; with the DAT's size and CRC). For a
    loose identified file, `FileResult.fix` is set when the rule says:
    `untrim` (on by default) for a trimmed ROM, `unswap` (off) for an N64
    image in another order (its name then takes the DAT's `.z64`), and
    `unheader` (on) for a header with a headerless DAT. The services treat
    such files like rewritten archives (`flow::after::rom_direct`): the
    renames leave them, `Work::rom_fix` makes a `rebuild::Plan` of one
    `Output::Loose` game per file with `Origin{skip, swap, pad}` and runs
    it through `Rewrite` (written straight where the file goes, checked by
    the DAT's size and CRC; the original goes to the quarantine folder or
    the trash, as a rewritten archive's). Packing runs after, on the fixed files.
    Members of archives are not fixed when renaming (the rebuild does).
    Row tags `romRowUntrim`, `romRowUnswap`, `romRowUnheader`; question
    line `confirmRomFix`; result `romFixedN`.
  - **Adjust ROMs** (`rom::adjust`, `renome_services::adjust`, window
    `RomAdjust.svelte`, CLI `rom adjust untrim|trim|n64|strip-header|
    add-header PATHS [--out-dir DIR | --replace]`, 2026-12-02): file by
    file, no DAT. Untrim: GBA (fixed byte 0x96 at 0xB2) to the next power
    of two, DS (logo CRC 0xCF56 at 0x15C) to `0x20000 << header[0x14]`,
    3DS (`NCSD` at 0x100) to the media size at 0x104 × 0x200; fill 00
    (GBA) or FF (DS, 3DS; measured on whole dumps) unless given. Trim: the run of the last byte
    (00 or FF) cut, never below the header's used size (DS 0x80, 3DS the
    partitions' end) and, for a power-of-two GBA, never to half or less
    (so untrim restores it). N64: z64/v64/n64 from the first word, to any.
    Strip: `headers::header_len` (`.lnx`→`.lyx`, `.smc/.swc/.fig`→`.sfc`).
    Insert: SNES 512 bytes (size in 8 KiB units), Lynx 64 bytes (`LYNX`,
    bank page sizes, version 1, the file's stem), or another file's header
    (a headered ROM, or a 16/64/128/512-byte header file); never for a
    file that has one; FDS 16 bytes (`FDS\x1a`, sides = size / 65,500);
    NES from the person's NES 2.0 database (`rom::nesdb`, `nes20db.xml`,
    never shipped): `<game>` keyed by `<rom sha1>` (the file without its
    header: trainer, PRG, CHR, misc ROMs, footer), the 16 bytes built in
    NES 2.0 layout from `prgrom`/`chrrom` sizes (exponent-multiplier form
    when not whole banks), `pcb` mapper/submapper/mirroring (H 0, V bit 0,
    4 and 1 bit 3, mapper 30's four-screen both)/battery, `trainer`,
    `prgram`/`prgnvram`/`chrram`/`chrnvram` shift counts, `console`
    type (above 2: extended, in byte 13)/region, `vs` ppu/hardware,
    `miscrom` count, `expansion`; the table is kept in memory while the
    file's size and date stay (CLI `--nes-db XML`, `--kind fds`). The
    same field takes a headered NES DAT instead (root `datafile`): every
    `<rom header="4E 45 53 1A …">` (16 bytes, hex, spaces allowed) is a
    candidate for ROMs of `size − 16` bytes, taken when the header plus
    the file give the DAT's CRC-32 and, when listed, SHA-1.
    Two matches with different headers: `romAdjustNesDbAmbiguous`. The new
    file is written as `NAME.renome-new`,
    size-checked, renamed in; when it would take the original's name the
    stem gets ` (trimmed)`, ` (untrimmed)`, ` (headerless)`, ` (headered)`
    or ` (reordered)`. `--replace` moves the original to `_replaced` in
    its folder first. One History entry (created files + moves).
  - **Names inside archives**: `FileResult.inside` lists, for an archive
    that holds a whole game, (name now, name in the DAT) of each file
    that differs (`scan::inner_renames`, one-to-one, plain paths only).
    Since 2026-12-01 an archive whose files no DAT knows sit beside a
    whole game (and nothing of another game) is `Identified` too: it is
    named for the game, `FileResult.extra` counts those files and
    `inside` lists each as (name now, empty), which `plan_inside` leaves
    out (tag `romRowDropped`; the old archive goes to the quarantine or the trash).
    Since 2026-12-01 the archives these after-rename rewrites touch
    (inside names, leftovers, format) are not moved by the renames
    (`flow::after::rom_direct`, left out by `flow::after::operations`):
    the new archive is written straight from the source to the place the
    preview gives it (`Rewrite::place`, one write for names and format
    together); one not rewritten after all is moved after
    (`Work::rom_left`). The original (`Rewrite.quarantine`): with the
    rule's quarantine folder, it goes there (in place, as what the new
    archive replaces, `rebuild::Options::replaced`; sent elsewhere, as a
    source used, `Options::quarantine`), undone by the History; without
    it, it goes to the trash once the new one is in place
    (`rebuild::Options::discard`: what the new archive replaces steps aside
    under its own name in a `.renome-old-PID` folder beside it, then goes
    to the trash; a source used goes straight there), and the History
    records the new archive as moved from the old place
    (`History::add_moved`), so undo brings it back there but not the
    original content (it is in the trash); copied, it is never touched.
    `convert::plan_inside` makes the plan (`GamePlan.output` keeps the
    archive's own format: zip, zip with Zstandard, 7z, and RAR when there
    is a RAR program, `rebuild::Output::Rar`: written by
    `rartool::write_files` from the staged files, read back and checked
    against the DAT's sizes and CRCs; never offered as a format; without a
    program a RAR is a conflict `rar`, left as it is) and
    `rebuild::run` rewrites each in place. CLI `rom rename-inside`; the
    card's button, shown after a scan only when there is something to fix,
    counts the archives and opens `RomInside.svelte`, which asks for the
    plan as it opens (`rom_inside_plan`).
  - **CHD tool** (`chdman` carried inside the program): the MAME 0.289
    `chdman` (BSD-3-Clause and permissive libraries; `crates/renome-core/
    assets/chdman/THIRD-PARTY-NOTICES.md`) is put into the executable by
    `crates/renome-core/build.rs` (`include_bytes!` of the file for the
    target system, none elsewhere), written to `cache/chdman/` on first
    use (`renome_core::chdman`) and run as a separate process. Linux x64
    and macOS (universal) copies are built by `tools/chdman/build.py`
    (Linux in an Ubuntu 22.04 container, glibc ≤ 2.34, static libstdc++);
    the Windows one is the official release's. `rom::chdtool` runs
    `createcd|createhd|createdvd`, `verify`, `info`, `extractcd|hd|dvd`,
    `copy`; outputs are written under `.renome-new`, read back with
    `verify` and only then renamed in place, never over a file; a run
    with 60 s of silence is ended (`chdStalled`; a damaged CD image makes
    chdman loop). `renome_services::chd::run` is the loop the window
    (`rom_chd`) and the CLI (`rom chd create|verify|info|extract|
    recompress`) share; the files made are one History entry.
- Not done: torrent-style (bit-exact) zips, cleaning zips, laserdisc CHD,
  CHD for Windows/Linux on ARM.


- **Name fields, kinds and families (2026-11-30)**: the name patterns also
  take `{title}` (name without its tags), `{letter}` (first letter of the
  title, `#` when it is not a letter), `{region}` (first parenthesised tag
  that is not a list of language codes) and `{languages}` (the codes,
  comma-joined). A DAT's `isbios="yes"` and `isdevice="yes"` are read
  (`Entry.is_bios`, `is_device`) and make `category:bios` / `category:device`
  true. The MAME DATs of the *merged*, *split* and *non-merged* forms
  carry no `cloneof`/`romof`, so `single` finds no families in them (each
  machine is its own); No-Intro parent-clone DATs do.
- **Folders and front-end models** (`rom::scan::folder_levels`,
  `rom::frontend`): the rule field `folders` (and `rename --to --folders`)
  is a pattern whose levels are apart by `/`, each filled in (`{folder}
  {system} {game} {title} {letter} {region} {languages}`) and made a fit
  folder name; it replaces `by_dat` when not empty (`romTemplateField` for
  another field). In a folder `{region}` is one region
  (`filter::folder_region`, 2026-12-01): a tag of one region as written; of
  several, the first of USA, Europe, Japan it has (as the name writes it,
  `US` in `EU-US`), else the first it names, so `(Japan, USA)` and
  `(USA, Europe, Korea)` share `USA/` instead of a folder per combination. In a *name* pattern the `/` is still made `_`, and
  `{folder}` there is only the folder's name. `{folder}` is the folder a
  model gives the DAT's system: the rule field `frontend` (`--frontend`) is
  `batocera`, `esde`, `minui` or the path of a JSON `{"extends"?:
  "batocera", "systems": {key: folder}}` (a key is a system of
  `frontend::SYSTEMS` or the beginning of a DAT name, longest wins;
  `romFrontendFile|Bad|Unknown`). The system of a DAT is told by the
  beginning of its name (`system_of`, longest beginning that is followed by a
  non-letter wins). A system a model lacks keeps the DAT's name. The three
  models come from Batocera's systems page (aliases `retrobat`, whose page
  lists the same folders, and `knulli`, made from Batocera), the ES-DE user
  guide (alias `retrodeck`), MinUI's skeleton `Roms` folders and Arch R's
  "System folders" table (a part of its systems); no others are included.
- **Patches** (`rom::patch`, `renome_services::patch`, window "Apply patches…",
  `rom patch ROMS --patch FILES [--out-dir DIR]`): IPS, IPS32, UPS and
  BPS, told by their first bytes (IPS: bytes after `EOF` other than the
  3-byte cut size are ignored, as old tools leave some). A new file `Name (patch).ext` is written
  (temp file, then rename; never over an existing one, `patchExists`);
  the original is not touched; one History entry. UPS/BPS: the patch's
  own CRC, the source's CRC (`patchSource`) and the result's CRC
  (`patchResult`) are checked, and such a patch is only used on the ROMs
  whose CRC it names (`patchNoRom` when none); IPS is applied to every
  ROM given. Whole file in memory, up to 1 GiB (`patchTooBig`). Also
  **PPF** 1/2/3 (records; the 1024-byte image block of 2/3 is compared,
  `patchSource`; a FILE_ID.DIZ trailer is not a record) and **xdelta**
  (`rom::vcdiff`, RFC 3284 with the default code table, whose ADD+COPY
  codes 163–234 run the add size slower than the copy size; checked against
  patches the real xdelta3 3.1.0 makes (default, `-S none`, `-n`, `-9`, several
  windows; three small ones are test fixtures) and, byte for byte against
  xdelta3, on real patches of GBA, N64, Mega Drive and DS games; a source
  segment past the end of the file is read as far as the file goes, and only
  a copy from beyond it is `patchSource`). LZMA-compressed sections:
  xdelta3 keeps one LZMA2 stream per kind of section through all the
  windows (only the first has the XZ headers and no index or footer), read
  with the LZMA2 reader of `lzma-rust2`; each window's
  Adler-32 checked, `patchResult`; DJW sections (`rom::djw`, xdelta3's
  Huffman coder, each section on its own; written from xdelta3's decoder,
  Apache-2.0, license in `crates/renome-core/third-party/xdelta3`) are
  read too; FGK and own code tables are `patchUnsupported`). `patch::fits` says whether a patch can
  tell the ROM is not its own (UPS/BPS CRC, PPF block): such a patch skips
  those ROMs. **Header sums** (`rom::fixsum`, on by default, `--no-fix`):
  after the patch, SNES (with or without a copier header), Mega Drive,
  Game Boy (header and global), GBA (complement), DS (header CRC-16) and
  N64 (z64, CIC 6101/6102/7101/7102/6103/6105/6106) sums are recomputed,
  each only when it was right in the unpatched ROM; what was fixed is
  reported (`Item.fixed`). A ROM that is an archive (`rom::inarchive`:
  zip, 7z, rar, by signature or extension) is read whole into memory (1 GB
  in all, `patchTooBig`); the file patched is `--inside NAME` /
  `rom_patch_inside` choice, else the only candidate (files that are not
  texts, pictures, sheets or patches), else the only one the first patch
  fits (UPS/BPS CRC, also after a 512-byte header), else
  `patchArchiveMany: names`. The copy is an archive of the same kind
  (zip: deflate 9, fixed date; 7z: the crate's default) with every file in
  the same order and the patched one renamed with the patches' tags. RAR is written
  only with the user's RAR program (`rartool`: option `rarProgram`,
  the program, its folder or WinRAR.exe beside Rar.exe; empty: the usual
  install places (on Linux also `~/.local/bin`, Homebrew's, and in a
  Flatpak the system's `/run/host/usr/bin` and `/run/host/usr/local/bin`,
  seen read only through `--filesystem=host-os:ro`; an option naming
  `/usr/...` is looked for there too), then `PATH`; only a file named `rar`/`Rar.exe` is run (on macOS, not one marked `com.apple.quarantine` without the user-approved flag 0x40: `rartool::blocked`, the Options' `rarBlocked`),
  and it must answer `-iver` within ten seconds): the files are put
  in a work folder beside the target (on Windows, for a path of 240
  characters or more, in the temporary folder, and the result copied
  back: `Rar.exe` cannot be started in such a folder nor update an
  archive there) and added with `a -idq -m5 -ma5 -scfl` from a UTF-8 list
  (names inside folders with `\` on Windows); without one it is written as zip
  (`patchRarAsZip` note). The window's Options show what was found
  (`rar_program`). Written to `.renome-new`, read
  back whole and compared before the rename (`patchArchiveVerify`).
  Password: `patchArchiveLocked`. Not done: FGK secondary compression; xdelta 1, RUP,
  APS, EBP.
  **SNES copier header** (`patch::apply_snes`, when the unpatched ROM has a
  SNES header with right sums, `fixsum::snes_header`): a UPS/BPS whose
  source CRC is the ROM's without its 512-byte header is applied after it;
  an IPS is applied the other way (over a blank header taken away after,
  or after the header, put back) when its result moves the size from one
  kind to the other (multiple of 1 KB, or 512 more), or when only the other
  way writes a new checksum/complement pair where the ROM's header is, or
  gives right sums. The copy keeps the ROM's form; `Item.notes` says
  `patchForHeadered`/`patchForHeaderless` with the patch's name. Otherwise
  an IPS is applied as it is (in the real-patch tests, 14 of 27 wrong-kind
  cases were told).
- **Links** (`rebuild::Link`, `Options.link`, `rebuild --link hard|soft`,
  the window's "Files in the sets"): only with `Output::Folders` and no
  quarantine (`romLinkFolders`, `romLinkQuarantine`). Loose whole files and
  CHD images are linked (checked by size, and by the header hash for a
  CHD); items from inside archives, with a header skipped or made text are
  copied, as is any link the system refuses. The undo removes the links.
- **Archive kind by signature** (`hash::archive_of`): the first bytes
  (`PK\3\4`/`PK\5\6`, `7z\xBC\xAF\x27\x1C`, `Rar!\x1A\x07`) decide, then the
  extension. A file that only looked like an archive (not by extension)
  and cannot be opened is hashed as a plain file. No extension is changed.
- **MAME forms by DAT**: the published split, merged and non-merged
  collections each come with a DAT that has no `cloneof`/`romof`/`merge`;
  the content of the DAT is the form. `rebuild` with such a DAT builds
  that form from files found by hash wherever they are, whatever form
  they are in; `Mode` changes nothing for it (test
  `a_dat_of_each_published_form_gives_that_form_from_the_same_files`).
  `Mode` only re-arranges a DAT that carries `cloneof`/`romof`/`merge`.
- **Playlists** (`rom::playlist`, `renome_services::playlist`, window
  button, `rom playlist PATHS`): for each folder and game with two or more
  discs named `(Disc N)`/`(Disk N)`/`(CD N)` in one of `.cue .chd .gdi .iso
  .cdi .ccd` (the first extension that has two or more), `Name.m3u` lists
  the file names in disc order. Never overwrites: the same text is `same`,
  other text `differs` (kept). One History entry.

#### Phase 5 (integrity)

- **Integrity check** (`rom::integrity::verify`, `rom verify PATHS…
  [--json]`): every file under the folders is read whole (MD5, SHA-1,
  CRC-32; archives by their contents) and compared with what the hash
  cache (2.7) kept for it. A file with nothing kept (or an archive file
  never read) is recorded; a file whose size and date are those kept but
  whose content now differs is *changed* (silent damage): it is listed
  and the old record is kept, so the next run says it again. Exit 1 when
  something changed, 130 when stopped. One file at a time.
- Profiles are the rule sets the window saves as presets (the Game rule
  holds its DATs, options and filter); the command line takes the same
  rules with `-r`. Not done: a batch of profiles in sequence, a default
  configuration for new profiles, a "gentle" low-priority mode, the
  CLI configuration file, and limits and assisted cleaning for the
  replaced and quarantine folders (they are plain folders to inspect).

#### The card and its windows

The Game card follows the order of the other cards: *Name* (the two
templates, packing into zips), *Folders* (by DAT, the folders pattern, the
front-end model: what applies when sending to another folder), *DATs*,
*Filters* (games to look at, system, extensions, names to ignore; under
them, folded unless one is set, the reading options: read again, gentle,
header rules), *Identification* (*Scan*; after it *View report* and, when
the scan found archives with other inner names, *Fix names inside the
archives (n)*) and *Tools*, in three groups: with the files of the list
(*Rebuild sets*, *Verify integrity*), with the files of a folder
(*Convert archives*, *CHD images*, *Multi-disc playlists*, *Apply
patches*) and with DATs (*Make a DAT from a folder*, *Compare two DATs*).
The tools hold nothing of the card: each opens its own window
(`Roms.tool`, one at a time; opening one clears what another showed),
built on `RomDialog.svelte`: the title, one paragraph on what it does, the
fields (`RomPath` for one path, `RomPicks` for files and folders added in
several picks), and at the foot the progress with *Stop* (the same stop as
the page's), *Close* and the tool's action. Plans (`RomPlan.svelte`) show
counts as chips, the list and what was left out and why. The DAT of what
is missing is written from the report, beside the other exports. Esc
closes a ROM window, and the list's shortcuts do not act behind one.

### Identical copies

- After the list changes, files with identical content are looked for in
  the background (a newer search replaces an older one). Nothing is
  deleted or changed.
- Stages, each ruling out most candidates before the next: same size; same
  physical file (hard links, without reading); a hash of the first and
  last 4 KB; a hash of the whole file (xxHash3, 128 bits) only for what is
  left. Hashes are cached per path while the file's size and modification
  time stay the same. Empty files, folders and symlinks are left out.
- Rows with a copy show a tag with the group number (same number =
  identical; hover: which files), and selecting a file highlights its
  copies. The footer shows how many files have a copy and the progress
  while whole files are read;
  clicking it shows only those files, grouped.
- A "same name" conflict between identical files says so.
- The same file already at the target (outside the batch): same size,
  not empty, not the same physical file, and the same bytes in 64 KiB at
  the start, middle and end (remembered per pair, size and dates) →
  conflict `sameThere`: it stays, is not numbered by "number clashes",
  gets no sidecars; counted apart ("already there") in the footer, the
  confirmation and renome-cli (not a conflict for the exit code).
- **Repeated songs**: after the identical files, the same search finds
  songs that are the same music in different files (an MP3 and a FLAC,
  an album track and its compilation copy), by their tags only: same
  title and main artist (artist, else album artist, without `feat.`/`ft.`/
  `featuring`/`with` and what follows), compared without accents, case,
  punctuation, bracketed parts or a trailing `- … Remaster(ed)/Remix/
  Mono/Stereo …`; and lengths within 3 s of the group's shortest. Songs
  without a title, artist or length are left out; a group made only of
  identical copies of one file is left out (they are copies already).
  The tags are read on a copy of the list, without holding it, and kept
  for the list afterwards. Rows get an outlined tag (♪ and the group
  number; hover: which files), selecting one highlights the others, and
  the footer shows how many songs are repeated; clicking it shows only
  those, grouped. Nothing is changed.
- **Repeated works** (`repeated`): in the same pass, the same movie,
  episode, comic or book in several files, offline, joined by keys
  (union-find; two files sharing any key are one work; movies and
  episodes never joined with books): movies by `[tmdbid-…]` and by
  title + year (+ what follows the year after a dash, so `Movie (2010) -
  Making Of` is apart; no year → no key; a TMDB id only when nothing
  follows the year); extras skipped (`-trailer`, `-sample`… suffixes,
  folders `Extras`, `Bonus`, `Trailers`…); episodes by show (name, else
  the folder, above a season folder) + season/episodes, date, or an
  absolute number that is not a year, + `Part N`; comics by series +
  volume + number from `ComicInfo.xml` (strong) or the name (for PDF/EPUB
  only when the series is in the file's own name, and weak); books by
  first ISBN + details' title (strong; cached per file) and by the sorted
  words of the name without bracketed notes and format words (weak).
  Book groups joined only by weak keys need two formats (same-name bills
  are not one book). Groups made only of identical copies are left out.
  Best (★, only when one stands out): videos by pixels then size; comics
  by size, a CBZ within 5% of the largest preferred; books by format
  (EPUB > AZW3 > MOBI > FB2 > PDF) then size. Returned with the songs
  (`Copies.works`); the footer filter shows both (`≡ N repeated
  files`), rows get ≡ or ★ and the group number; hover lists every file
  with picture, codec, size and why the best. Nothing is changed. Real
  probe (24 013 files of the user's libraries): no false group after the
  rules above (same-name bills, trailers and bonus files were the
  first-version false alarms).
- **Similar pictures**: then, pictures that look alike (the same photo
  resized, recompressed, in another format or lightly edited; shots taken
  a moment apart) are found by a 64-bit fingerprint of their shapes: the
  picture shrunk to 32×32 greys (cell averages; JPEGs decoded at 1/8,
  1/4 or 1/2 scale when that still gives 32 pixels a side), turned by its
  EXIF orientation, a discrete cosine transform of which the 8×8 lowest
  frequencies are kept, one bit per frequency but the average for being
  above their median. Pictures whose fingerprints differ in 8 bits or
  fewer are joined (transitively). JPEG, PNG, WebP, GIF (first frame),
  BMP, TIFF; HEIC and camera RAW (DNG, CR2, NEF, NRW, ARW, SRF, SR2, ORF,
  RW2, PEF) by the JPEG thumbnail in their EXIF data, when there is one.
  Files over 256 MB and pictures of one flat colour are left out; a group
  made only of identical copies of one file is left out. Read in parallel
  (half the processors, at most 6) after the copies and songs, stopped by
  a newer search; the footer shows the progress while new pictures are
  read. Fingerprints are kept by path, size and modification time in the
  cache folder (`pictures`, one line per picture; dropped when unused for
  90 days), apart from the catalogues' answers and their cache setting.
  Rows get an outlined tag (picture icon and group number; hover: which
  files), selecting one highlights the others, and the footer shows how
  many pictures look alike; clicking it shows only those, grouped.
  Nothing is changed.
- **Compare window**: with the similar-pictures or identical-copies filter
  on, the footer shows "Compare"; double-clicking a row's group tag opens
  it at that group. One group at a time, cards side by side: a smaller
  copy (JPEG, longest side 480 px, turned by EXIF orientation; JPEGs
  decoded at the smallest 1/8–1/2 scale that still gives that size; raw
  and HEIC by their EXIF thumbnail), name, folder, width × height as
  shown, size, date taken (EXIF) or else modified. Badges: "largest"
  (most pixels, then largest file; only when the group differs) and
  "oldest" (date taken, else modified; only when strictly oldest). A
  card opens big (1800 px copy); arrows go through the group's cards
  (big) or the groups; Esc goes back or closes (not while a question is
  open). Files are ticked for the trash across groups; "Keep only the
  largest" ticks all but the largest of the group. "Move to the Trash"
  asks first (warning when every file of a group is ticked), sends them
  to the system's trash (as converted originals are, Flatpak included),
  takes them out of the list and of the Ctrl+Z states, and searches for
  copies again; failures are listed (the file stays). Not recorded in
  the History.

- "Export list" (footer) saves the list as shown to a CSV file: folder,
  current name, new name, folder it moves into, status, problem; UTF-8
  with a byte order mark, `;` between fields in Portuguese and Spanish
  (`,` in English).

## 4. Apply

- Confirmation before renaming. Rows with conflicts are not applied.
- Safe two-phase renaming (source → temporary → target), which allows
  swaps (a↔b), cycles and case-only changes on case-insensitive file systems.
- Renames run by depth: deepest first, so a folder is renamed after the
  files inside it (undo runs the other way).
- Failure midway: whatever was done for that file is reverted.
- The target is taken only if free, checked and renamed in one step:
  `renameat2` with `RENAME_NOREPLACE` on Linux, `renamex_np` with
  `RENAME_EXCL` on macOS, `MoveFileExW` without replacing on Windows;
  where the file system cannot (or a Windows path is 260 characters or
  longer), a check right before.
- What is about to happen (each rename and its temporary name) is written
  to the history folder before starting and removed once the history
  entry is written. If the program stops in between, the next start puts
  files still under a temporary name back under their old one, records
  those already renamed as an entry that can be undone (with the folders
  they went into, removed by undo when empty), and lists the temporaries
  whose old name is taken. An undo is written down the same way; one
  stopped halfway takes what it had already undone out of its entry.
  History files are written through a copy that takes their place and
  synced to the disk, so a power cut leaves neither an empty entry nor a
  lost note.
- A move to another disk (the rename says so) is a copy: the file (a
  folder with everything in it, links as links on Linux and macOS) is
  copied to a passing name beside its target (`.renome-<pid>-<n>.part`,
  also noted before starting), with its modification date, and checked
  for size. Copies go to the disk in batches (100 files or 8 GB; Linux:
  `syncfs` once per file system, elsewhere each file and folder synced):
  the batch is synced, each copy renamed to its target only if that is
  free (as above), the names synced, and only then are the originals
  deleted — waiting for the disk after each file made a move between two
  hard disks about 1.75 times slower; a stop finishes the batch first. A
  file whose original cannot be deleted loses its copy again, a folder keeps it
  (the move counts) and what is left of the original gets its old name
  back and is reported ("partly left").
- **Send to another folder** (toolbar, next to Rename; "In the same
  folder", "Move to another folder…", "Copy to another folder…"; not
  saved, and back to "In the same folder" after each send, since the list
  then holds the files sent): the folders the rules make go inside the chosen
  folder instead of their root (no root is looked for, old folders are
  not taken for new ones nor renamed for leftovers); every other visible
  file (also one keeping its name) keeps the subfolders below the folder
  it was added with (`Photos/2024/x.jpg` → `<target>/2024/x.jpg`; a file
  or folder added by itself goes straight in), after the songs' companion
  files have followed their songs. Copies: made as for another disk,
  without the first phase (the originals stay, so a name another file of
  the batch has stays taken); metadata files, covers, playlists and tags
  go to the copies, and only lists copied along are rewritten (the
  folders the originals are in are not looked at). Each copy is
  recorded as it was left (size and date; for a folder its files' count,
  total size and latest date), updated when its tags are written; undo
  deletes the copies still so and keeps the others (out of the entry,
  listed), with their lists and tags untouched. Copies and moves to
  other disks report their progress (bytes, every 200 ms at most; the
  moves that cross disks are seen before starting — Unix: the device of
  the file's folder against that of the target's nearest existing
  folder; Windows: the drive — so the total holds them all from the
  start, and one missed joins it when its rename fails) and
  can be stopped between files: the files not reached keep their names.
  The next start after a stop halfway deletes passing copies, records
  whole copies in an entry, and, for a move to another disk whose
  original was still under its temporary name, deletes its copy when
  identical (size and date) and gives the original its name back.
  With the movie or the series rule, a video or subtitle TMDB did not
  identify (no match in `View.movies` or `View.episodes`, not an extra, not a release advert, not a folder)
  is not sent: `send_rest` leaves it where it is, with `unidentified` on
  its row (tag "not identified", counted in `Preview.unidentified`, said by
  `said::totals` (the Game rule's files are not in it: `Preview.rom`) and, before renaming, by `after::ask` as
  `confirmUnidentified`). The person sends it anyway by clicking the tag
  (`View.moveUnidentified`: its path; the row then has `unidentifiedOk`,
  tag "not identified · send"; clicking again undoes it); the command
  line's `--move-unidentified` (`View.move_all_unidentified`, needs
  `--to`) sends all. One already where it would go (its folder is the
  target) is no operation and asks nothing; subtitles and other files that
  go with an identified movie follow it as before. The choices are not
  saved and are forgotten after each send. Both rules do this the same
  way (an episode is identified when it has an entry in `View.episodes`;
  its subtitles and other files follow it).
- Renaming, undoing, adding folders and the preview run away from the
  window's thread; a preview that comes back after a newer one is dropped.
- Names are compared without case where the file system ignores it:
  always on Windows and macOS, and on Linux where looking an existing name
  up in the other case of its ASCII letters finds it (exFAT, FAT, NTFS
  mounted so; FAT mounted with `iocharset=ascii` tells `ç` from `Ç`, so
  only ASCII letters are swapped).
- When the history entry cannot be written, nothing more (metadata files,
  covers, playlists, tags) is written for that rename.
- Report at the end: successes and errors.
- Several files heading for one name are all blocked, except identical
  copies (by content, as found in the background): the first in the list
  goes ahead and the others stay, marked "copy".
- Folders files were moved out of are deleted when left empty (up to
  the folder the move happened within; for files sent to another folder,
  only below the folder they were added with, which stays); undo makes
  them again.
- Cue sheets and playlists (`.cue`, `.m3u`, `.m3u8`) in the folders
  renamed files left, or renamed/moved themselves, are rewritten so their
  references (`FILE "…"` lines in cue sheets, non-comment lines in
  playlists; relative or absolute, `/` or `\`, URLs left alone) point to
  the new names; references to files that stayed are adjusted when the
  list moved. A reference written with `\` keeps it; others get `/`,
  also on Windows (which takes it), so lists work on other systems.
  UTF-8 or Latin-1 is kept (a list whose new names Latin-1
  cannot hold is left alone), as are line endings. A cue sheet none of
  whose `FILE`s exist (a whole-disc image later split) is rebuilt: each
  `TRACK n` gets `FILE "<song>"` (`MP3` for .mp3, else `WAVE`) with the
  song in its folder tagged track `n` (and the cue's `REM DISCNUMBER`, if
  any) and `INDEX 01 00:00:00`; other `INDEX`, `PREGAP` and `POSTGAP`
  lines are dropped, the rest kept. When a track has no song or several,
  the cue is deleted. A playlist none of whose relative entries exist is
  deleted (with absolute entries, a missing drive is likelier, so it is
  only updated). The original content is saved next to the history entry
  (`<id>.files/`) before writing or deleting, and undo restores it
  (making its folder again if needed) before moving files back. Emptied
  folders are removed after the lists are handled.
- Each applied operation is recorded in a history (in the user's data
  folder, e.g. `~/.local/share/renome/history/`), allowing **undo** even
  after closing the program. If part of an undo fails (file moved or
  deleted), the entry shows the failure and can be retried once the files
  are back in place. While undoing, the list's progress bar shows the
  songs whose tags are going back ("Putting the tags back: n of total"),
  then the bytes moving back from another disk ("Undoing: p%"), from
  `undo-progress` events, with Stop: tags go back before any rename, so
  a stop among them renames nothing; a stop among the renames finishes
  the file under way and the batch of copies, puts the files not reached
  under their names again, and keeps them (with their dates) in the
  entry, which stays to be undone later; the note says it stopped. The
  note after an undo counts the files put back, the copies deleted and
  the files the entry had made that were deleted (sidecar files,
  conversions, rebuilt sets, ROM adjustments, patches, CHD images); an
  entry that only made files says "N created files deleted", not "0 files
  restored". Entries can be deleted from the history, one by one
  or all at once ("Clear history", confirmed); the files stay as they
  are. Entry ids come from the time (milliseconds) and the process,
  with `-2`, `-3`… if one is taken.
- When a rename (or undo) ends without errors, a short note in the
  bottom right corner says what was done and goes away after 4 s (or
  on a click); with errors, the error list is shown instead.
- Confirmations and error reports use the app's own dialogs; the confirm
  button is focused by default (Enter confirms), except in destructive
  dialogs (e.g. deleting a history entry), where Cancel is. Errors name the
  file and the reason (e.g. "file not found").

## 5. Keyboard shortcuts

| Keys | Action |
|---|---|
| Ctrl+Enter | Rename (also while typing in a rule) |
| Ctrl+Z | Undo the last change to the list: add, remove, clear, move or hand-edit a name (outside text fields; up to 100 steps; renames are undone in the History) |
| Ctrl+O | Add files |
| F2 | Edit the new name of the selected file |
| Delete | Remove the selected files from the list |
| Ctrl+A | Select all |
| F1 | Open the help |
| Esc | Close the open dialog or menu |

On macOS, ⌘ replaces Ctrl. The list is also shown in Options.

### Interface conventions

- Icons are inline SVG from one set (`src/lib/Icon.svelte`, shapes from
  Lucide, ISC licence, notice kept in the file); no emoji or text glyphs
  as icons.
- Theme tokens in `src/app.css`: colours (accent, accent fill for filled
  buttons, success, warn, danger and their soft backgrounds, per theme),
  type scale (`--fs-xs` 11 … `--fs-xl` 20 px), radii, easing.
- Counts in texts are written with their plural ending in brackets
  (`{n} arquivo(s)`); `t()` resolves them by the number before them
  (`1 arquivo`, `3 arquivos`), with the irregular words listed in
  `i18n.ts`; words whose plural is not an ending, and the verbs that agree
  with the count, as `[singular|plural]` (`que já [tem|têm]`).
- Every window (`.modal`) uses the `dialog` action (`src/lib/modal.ts`):
  role dialog, focus on open (autofocus or default button, else first
  field, else first button other than close), Tab kept inside, focus
  given back on close; Esc closes it. Title bar with a close button;
  short fade/scale-in, off with reduced motion. Sizes: default 520, `md`
  720, `lg` 980 px.
- Buttons show a focus ring for the keyboard (`:focus-visible`).
- The manual lists the rules in the menu's order (by kind of file, then
  name text, each alphabetical in the language), with the two group titles
  in its contents.
- The "+ Rule" menu has two groups (by kind of file, with the services
  below each name; name text), and says once why lookup rules are off.
- Rule cards: long rules split into titled blocks (Name, Lookup, Files
  beside, Inside the file, Convert, E-book, In the list, Subtitles; photo:
  Date, Folders; subtitle: Format, Clean-up, Timing, Take out of videos),
  the lookup button right after the name block (music: after "listen");
  hints clamped to two lines, a click opens them; a closed card shows a
  one-line summary in words for every rule (what is replaced, with spaces
  shown as ␣; the options on; the template and how many were found); the
  card opens with a short slide.
- The empty list shows buttons to add files or folders.
- Toolbar, left to right: add, filter, list actions (move, remove, clear),
  then the rename group (history, destination, Rename), a divider and the
  app's own buttons (options, help last). Below 1080 px of width (small
  window or large text) remove and clear keep only their icons and the bar
  does not wrap.
- Drop-down menus (`menu` action in `modal.ts`): first item focused on
  open, arrows/Home/End move, Esc closes and gives the focus back.
- Hint paragraphs in rule cards (not the template variables) are clamped
  too: two lines, the rule's intro three.

## 6. Help

A "?" button (or F1) opens a window with three tabs:

- **Manual**: a detailed guide in the interface language, with an index:
  getting started, file list, how rules work, each rule with examples,
  preview and conflicts, renaming and undoing, recipes, shortcuts, options.
- **About**: icon, version, description, author, credits (developed with
  the help of Claude, by Anthropic), license (a link to the Licenses tab)
  a link to the repository and an optional tip link (Ko-fi), which the
  status bar also shows at its right end, small. Nothing in the program
  depends on tipping.
- **Licenses**: Renome's MIT license in full, and the open source
  components built into the app, with a filter by name or license; each
  one opens to its link and license texts. The list is made when building
  (`scripts/licenses.js`, a Vite plugin): the Rust crates linked into the
  program (normal dependencies in `cargo metadata` for the target being
  built) and the npm packages whose code is in the interface bundle, with
  the license and notice files from each package. For "MIT OR …" only the
  MIT text is kept; packages without files get the standard text of their
  license from another package; identical texts are stored once
  (`licenses.json`, loaded when the tab opens).

## 7. Options

Saved in the user's config folder (e.g. `~/.config/renome/settings.json`).
The window has a side menu: General, Renaming, Online searches, Accounts
and keys (each service with a key or account typed in marked "set up";
the menu shows how many of the 7 are) and Shortcuts.

The secrets (TMDB, Google Books, Comic Vine, Discogs, Metron, OpenSubtitles, SubDL and media server keys, GCD and OpenSubtitles user names and passwords)
are not in that file: they go, as one JSON entry (service
`io.github.rafaellgc.Renome`, account `credentials`), to the system's
password store (Secret Service on Linux, Credential Manager on Windows,
Keychain on macOS; the `keyring` crate), encrypted there. Unchanged
secrets are not written again; when all are empty the entry is removed.
Secrets found in the file (from earlier versions) move to the store when
the settings load. When the store cannot be reached, the secrets stay in
the file, unencrypted, and the options say so. The store may wait to be
unlocked (the system asks for its password), so the settings load
without it (`load_settings`) and the secrets apart (`load_secrets`); until
they come, the options show them waiting and their fields are off.
`load_secrets` tells how the store answered: `stored`, `refused` (it
exists but did not answer: denied, as macOS asks after each new version,
locked, or failing) or `missing` (no store). A store not read in this
session is never written to nor its entry removed, so a refusal cannot
lose what it holds; the options then say so, with a "Try again" that
reads it once more, and keys typed meanwhile go to the file (newest:
they win over the store's when it next answers). Secrets are saved
apart too (`save_secrets`), and only when they changed from what was
loaded or last saved; `save_settings` keeps the file's secret fields as
they are. On macOS, an app not signed by Apple
may be asked about the Keychain again with each version.

- Language: English, Portuguese, Spanish. On first run, the system's.
- Theme: light, dark or system (default).
- Text size (`textSize`): normal (default), large or larger: the webview zoomed by 1, 1.15 or 1.3 (`setZoom`, permission `core:webview:allow-set-webview-zoom`), so everything grows in proportion.
- Remember the rules between sessions (on).
- Include hidden files when adding folders (off).
- Ask for confirmation before renaming (on).
- Turn the rules off after renaming (on).
- Warn about characters Windows does not accept (on).
- Look for new versions when opening (`checkUpdates`, on; hidden in the
  Flatpak and the Microsoft Store copy): 4 s after start, `update_check` (tauri-plugin-updater, endpoint
  `releases/latest/download/latest.json`, minisign public key in
  `tauri.conf.json`; the private key and its password are the CI secrets
  `TAURI_SIGNING_PRIVATE_KEY`/`_PASSWORD`, and `createUpdaterArtifacts`
  makes the `.sig` files and `latest.json`). `update::way`: Flatpak
  (`FLATPAK_ID`) and the Microsoft Store copy (`files::from_store`: the
  process has a package name, `GetCurrentPackageFullName`) never ask; AppImage (`APPIMAGE`), Windows and macOS
  install themselves (a confirmation in three short paragraphs: what
  happens, whether the rules come back (`rememberRules`) and that the
  file list starts empty, where the news is; then `update_install`: the update the check found, asked
  again only when none is kept; download with `update-progress` events,
  the footer without a percentage until the first bytes; signature check,
  install, restart; Windows installer passive);
  `.deb`/`.rpm` only show the footer button, which opens the release page.
  A bad signature is `updateSignature` and nothing is installed.
- Media servers (tab "Media server"; `servers`: id, kind jellyfin/plex,
  url, `folders` [{libraryId, library, server path, local path, on}];
  keys in the secret `serverKeys`, JSON by id; `src-tauri/src/mediaserver.rs`).
  "Read the libraries": Jellyfin `GET /Library/VirtualFolders`, Plex
  `GET /library/sections` (JSON); a server path that is a folder here is
  paired with itself, otherwise the user picks the local folder; folders
  already paired keep their pair and on/off. After a rename or an undo,
  `server_tell` gets the from/to paths of every operation:
  `mediaserver::plan` takes their parent folders (the nearest one still
  there), keeps those inside a paired folder that is on (the deepest
  one), maps them to the server's path (`\` when the server path is
  Windows-like), drops folders inside another one told about, groups
  them by library; Jellyfin `POST /Library/Media/Updated`
  {Updates:[{Path, UpdateType:"Modified"}]}, Plex
  `GET /library/sections/{key}/refresh?path=…`; on any other answer than
  success/401/403/no connection, the whole library (Jellyfin
  `POST /Items/{id}/Refresh?Recursive=true`, Plex
  `/library/sections/{key}/refresh`). Headers: Jellyfin
  `Authorization: MediaBrowser Token="…"` and `X-Emby-Token`, Plex
  `X-Plex-Token`. The notice says "<server>: told about N folder(s)" or
  why not (`srvOffline`, `srvTimeout`, `srvAddress`, `srvRefused`,
  `srvAnswer: <status>`); nothing when no folder was in a library.
- Online searches: keep the answers for 1 day, 7 days (default), 30
  days, 6 months, or not at all (`cacheDays`), with the space they take
  and Clear. The answers (raw response bodies of TMDB, MusicBrainz,
  AcoustID, Discogs, Open Library, the GCD, Comic Vine, Metron, MangaDex,
  AniList and MangaUpdates; not
  images, not failures, never the key and account checks) are kept one
  file each in the user's cache folder (`~/.cache/renome/answers/<service>/`;
  on Windows `%LOCALAPPDATA%\io.github.rafaellgc.Renome\cache\answers`, since
  the installer puts the program in `%LOCALAPPDATA%\Renome`, the same folder
  as `renome` there; the old `answers` and `pictures` are deleted at start),
  named by a hash of the question (path, query and language, without keys
  or passwords), written whole (`.part`, then renamed), and their age is
  the file's date. TMDB's are kept at most 6 months (its terms), AniList's
  at most 7 days (its terms forbid using it as a store of its data),
  Discogs' at most 6 hours, whatever the choice. Expired ones are deleted when
  read and at start, in the background.
- Services: TMDB key and title language, Google Books key, Comic Vine key, Metron token
  (checked against `/api/series_type/`), GCD account (email and
  password), Discogs token, OpenSubtitles key with user name and
  password (Test: `/infos/formats`, then the login and the downloads
  left today), SubDL key (Test: a search); each with a Test button. A line
  says whether they are in the system's password store or in the file.

## 8. Command line (`renome-cli`)

Status: built. `crates/renome-services` holds what the window and the
command line share (catalogues, keys, cache, data folders, the rename
lock, what runs after the renames; the window's work reports through a
`Host`; and `flow`, each lookup rule's decisions: which files are looked
up (by their names as they read, `text::plain`: `？` as `?`, no
invisible characters), what is picked by itself, the doubts and which
files share an answer,
the questions asked mid-search through `Host::ask`, and each file's match
as the rule names it — the window shows them in its review and pickers,
the command line in the terminal, neither decides on its own; and
`flow::after`, everything written once the files are renamed: which
files get `.nfo` and images, covers, playlists, tags, details inside,
conversions, the subtitle rule's fixes and the subtitles downloaded —
from the rules that are on, the list as it was renamed and what the
lookups chose — done in one order by `after::run`, which records it for
undo; the window's question before renaming, its Rename button and the
totals under the list count the same plan, `after::counts`, as the
command line's question and totals do. The Game rule's files of the
list are counted once each (`plan::RomCounts` in `Preview.rom`: by
`rom::Lot`, and how many are discarded and held), and the report counts
the same files the same way (`rom::Totals.lots`, recounted when the
selection changes; the repeated list is counted in copies, each set the
file kept and its copies). `said::sum` makes the totals
(`said::totals`: files, changed, other work `otherWorkN` = `Counts.besides`,
discarded `discardedN` = `Counts.rom_drop`, held `romHeldN`, conflicts…)
and the button's number (`said::work` = changed + other work +
discarded, the sum of those totals) from one look at the preview; the
window's preview command returns it with the preview (it takes what the
lookups chose), and `after_counts` returns it again, on the preview
last shown, when only those choices change; the
command line searches the subtitles before renaming, as the window's
review does; `flow::missing`, what is missing from the list — the
window's faded rows and `--missing`; `flow::edit`, details typed by hand
— the window's details windows and `--edit`; `mediaserver::callable` and
`tell_all`, which servers are told and how; `flow::comics::by_fit`, the
order of series found by a typed search), `renome_core::catalog` the
rules' options, their defaults (the window loads them, `rule_table`)
and which rules go together (`blocked_by`, `one_lookup`: the window's
menu and the sets it opens, the command line's check), the core's
preview each file's kinds and whether the lookup rule leaves it alone
(`PreviewItem::kinds`, `outside`, `pair`: the window's "outside the
rule" tag and its details windows), `text::csv` the CSV files of both,
`similar::picks` which similar picture stands out (the window's badges,
the command line's ★). Also shared since 2026-11-19 (nothing on files is
decided in the window's TypeScript any more): `catalog::complete_steps`
(saved rules made whole: old options migrated — a comic rule without a
catalogue was Comic Vine's, a list/number rule without `pairs` counts
files apart —, one lookup rule, a set saved all off comes back on),
`catalog::normalize_steps` (numbers as the core reads them, within each
option's bounds), `catalog::table` (defaults, rule groups, ready-made
templates, frame-rate pairs, the list's columns, `columns_for`),
`renome_services::options` (every setting, its default and label: the
window's settings load whole from it and `renome-cli options` lists it;
rule sets by name, `save_set`/`rename_set`), `flow::Status` and
`flow::same_answer` (how each file stands; an answer goes to the
undecided files of its group), `flow::typed` (searches typed in a review
or chooser: links, ids, `Title 1999`, `title / author`, `artist / album`,
`name 1999 / publisher` for a comic series, its year only when it can be
one: `renome_core::comics::is_year`),
`flow::series::typed` and `covers::issue_order` (episodes and issues a
text names), `covers` (a file's cover compared with the catalogue's: series
and issues with it first, in the window's pickers and the command line's
choosers), `flow::subtitles::wanted` (which languages, none on AniList;
no search for files in conflict), `flow::edit::{rows, *_start}` (which
rows a details window or `--edit` edits — an audiobook's files together —
and what each starts from), `flow::export` (the CSV of the list and of
the missing items: columns, order, folder and name; `--csv` adds the
optional columns chosen in the options, `--missing-csv FILE` saves the
missing), `apply::Follow` (where each file of the list went), the core's
`Hints` (the rule cards' counts and parts), `PreviewItem::editable`,
`Problem::DuplicateIdentical` and `identical::copies_among` (the command
line finds identical copies heading for one name, as the window does in
the background: the first goes, the others stay), `mediaserver::{keys_of,
with_key, paired, read}`. Since the later 2026-11-19 audit, also what
the window's fields and menus offer: `catalog::table`'s `limits` (each
whole-number option's bounds), `choices` (number menus: comic book size
up to 400 MB, cover and page sizes) and `menus` (every word option's
choices with their labels' keys, in the window's order; a range to remove
starts at the start, a position or a text and ends at the end, a position
or a text), `options::table`'s `menus` and `serverKinds`
(`mediaserver::KINDS`, also `--kind`), `flow::edit::{as_text, fits}`
(what a details window shows and takes: numbers up to four digits,
authors joined by `; `; `--edit` checks the same), the key checks inside
the flows (`tmdbNeedsKey`, `flow::comics::needs_key`),
`repeated::{by_group, repeated}` (the duplicates' order of search) and
the manual's order (each rule's chapter is `r-<type>`; `renome-cli
manual` lists them as the window does). The readers' screens, the
readers that get no PNG and the comic rule's reader choices
(`catalog::DEVICES`) are read from `src/lib/readers.ts` by the core's
build too. Since the 2026-11-19 re-audit, also: each chosen movie as the
rule names it (`flow::movies::named`), episode codes for the review
(`flow::series::code`), the lines said of the work besides the renames
before and after renaming (`flow::after::{Counts, Report}::lines`), the
options that do nothing as a rule is set (`catalog::inert`: AniList gets
no `.nfo`, video tags or subtitles, a barcode only on Metron, 16 greys
only on grey ink readers that take PNG, softening only on colour ink,
enlarging only for a screen; the window hides them, the flows take them
as off), what is chosen across subtitles and whether OpenSubtitles'
quota is passed (`flow::subtitles::tally`; the command line warns too),
the errors a key fixes and the GCD without an account
(`options::{KEY_ERRORS, gcd_few}`; the command line says so too), sizes
and home-relative paths as shown (`text::{size, home_short}`,
`similar::places`), and one `text::{fold, words, fold_words}`, base64
(`b64`, on the `base64` crate) and natural order for the whole core. A
character rule's "only if" is one character (`onlyIfOne` otherwise), and
the command line says a rule's error as the window's card does. Since
the 2026-11-20 re-audit, also: what is said before and after renaming
(`flow::after::{ask, renamed}`: the question, the conflicts apart from
the files already where they go (`Preview::same_there`), the adverts
to the trash and the old folders left behind, these two asked even with
the question turned off and told by the command line even with
`--yes`; after it, the files renamed apart from the old folders, and
the cue sheets and playlists updated or deleted), the "+ Rule" menu's
order and the manual's (`catalog::menu`, by the rules' names in the
language, accents and case aside), and the readers (`readers`: each
model's screen and the formats it opens, read from `src/lib/readers.ts`
by the core's build alone; the page a book is printed to PDF on, and
the format a comic or book rule makes that its reader does not open as
it comes, unless any reading program will do: the window marks it, the
command line warns). Since the later 2026-11-20 re-audit, also: a comic
rule's reader model brings its screen (`catalog::normalize_rule`, so
`comic:model=kobo-sage` alone is made for that screen; the window's menu
asks `readers::choose`), labels that follow another option
(`catalog::labels_of`/`LABELS_WHEN`: clearing the ComicInfo.xml reads
"write from scratch" while writing it is on; `rules comic` shows both),
what is said under the list and of its rows (`flow::said::{totals,
left, tags}`: files or files shown by the filter, changed, the real
conflicts (`Preview::real_conflicts`), already there, old folders left
with files and each one's line; each row's tags — outside the rule,
pages drawn, DRM, a movie's extra, an advert and whether it goes to the
Trash, what the subtitle rule does, subtitles extracted or pictures, by
hand, a name Windows does not take — shown by the window beside the
names and printed by the command line after them, also in `--json`),
the rules left out of saved ones (`said::dropped`, each named once),
what went wrong after the renames (`said::troubles`: the stage's title
and count for the window's notice, each file as `file — why`, a
subtitle saved out of time a warning) and the Test buttons of keys and
accounts (`checks::test`, also `keys test`: a GCD account "works", an
OpenSubtitles account says the downloads left). Since the 2026-11-20
audit made with the local model, also: what each rule card says under
it (`said::summaries`: songs without tags, photos without a date, a list
rule's names against the files; the command line prints them after the
totals and as `notes` in `--json`), the order rule sets are listed in
(`options::set_order`: by name, case and accents aside; also `sets`),
the interface's language for a system's (`options::ui_lang`), and, inside
Rust, one HTTP client builder (`renome_services::http`, `AGENT`), one
network error (`net_error`), one way to write a new file
(`files::write_new`) and one each of small helpers once copied
(`files::ext_of`, `tmdb::year_of`, `pages::{be16, be32}`,
`repeated::root`, `ebook::xml`, `bookconv::toc_titles`, the command
line's options file and lists). Plurals
in texts are written twice (TypeScript for the window, Rust for the
command line); both run the cases of `src/lib/plurals.json`. And
`crates/renome-cli` the program: every command below, the lookup rules
with their choices, `--edit`, `--missing`, Ctrl+C, the manual, man pages
and completions, in every package. Its texts are the page's (`i18n.ts`)
and the manual's (`src/lib/help`), read at build time, plus its own in
`text.rs`.

### 8.1 The program

- A separate executable, `renome-cli` (`renome-cli.exe`), shipped in every
  package next to the window's program: `/usr/bin` for `.deb`/`.rpm`,
  inside the AppImage (`Renome.AppImage cli …` runs it; the window's
  program hands over when its first argument is `cli`), in the Flatpak
  (`flatpak run --command=renome-cli io.github.rafaellgc.Renome`), the
  Windows install folder (a fresh install that shows its pages asks
  whether to add the folder to the user's `PATH`, in the system's
  language; silent and passive installs and updates do not ask and leave
  `PATH` as it was; uninstalling, not for an update, takes it out. The
  hook, `src-tauri/windows/hooks.nsh`, edits the registry value through
  PowerShell, keeping its kind and every other entry) and `Renome.app/Contents/MacOS/` (the manual
  gives the link to make in `/usr/local/bin`). The window's program on
  Windows has no console, hence the second executable. The package
  builds pass `src-tauri/tauri.cli.conf.json` (Tauri's `externalBin`;
  `scripts/cli-bin.js` builds it, lipo-joined for the universal Mac, and
  makes the man pages and bash/zsh/fish completions the `.deb`/`.rpm`
  install); plain `cargo build` and `tauri dev` do without it.
- `RENOME_DIR`: options, History and cache in that one folder instead of
  the system's places (the integration tests; a profile kept apart).
- Same data as the window: `settings.json` (options, saved rule sets,
  servers), the keys in the system's password store (same service), the
  history (undo works across both), the answers cache. A file lock
  (`renome.lock` in the data folder) is held while renaming or undoing, by
  either, so they never rename at the same time; the window reads the
  history again when it opens the History.
- A rename left halfway (`.pending`, `.tagging`) is recovered at the start
  of any command, as the window does.
- Parsing with `clap` (MIT/Apache); man pages and shell completions made
  from the same definitions (`clap_mangen`, `clap_complete`).

### 8.2 Pattern

`renome-cli <command> [paths…] [options]`. Commands are verbs or nouns of
the window's parts; options are long names in English with short forms for
the common ones; every command has `--help` with examples.

Global options: `--lang pt|en|es` (default: the options' language, else
the system's), `--json` (machine output on stdout, messages on stderr),
`--color auto|always|never` (also `NO_COLOR`), `-q/--quiet`,
`--no-server` (do not tell media servers). Help headings and the help and
version flags follow `--lang` too.

Exit codes: 0 done (or nothing to do), 1 failed (some files not renamed:
listed), 2 conflicts or doubtful matches left unresolved (`apply` renamed
what was certain; with `--strict` nothing), 3 wrong use (unknown rule,
option, value), 130 stopped (Ctrl+C: what was renamed stays in the
History).

### 8.3 Files

Paths are files or folders. A folder adds its files with subfolders, as
the window's "Folders"; `--no-recursive` only its own files;
`--folders` adds the given folders themselves, to rename them. `--hidden`
includes hidden files (default: the option). `--filter EXPR` is the list
filter (names, `>40MB`, `=2024`, `<7d`, `folder:…`): only what it shows is
renamed. `--sort name|new|dir|size|modified|<column> [--desc]` sets the
order numbering follows. `--name PATH=NEW` gives a file its name by hand
(the double-click edit), repeatable.

### 8.4 Rules

The rules, in the order given, come from:
- `--set NAME`: a saved rule set (the window's "Sets");
- `--rules FILE`: a JSON file, as the window exports a set (or a plain
  list of steps); `-` reads stdin;
- `--saved`: the rules the window remembered;
- `-r/--rule SPEC`, repeatable: `TYPE[:KEY=VALUE,…]`.

Rule specs use the rule's own option names (the JSON ones), in camelCase
or kebab-case, case ignored: `-r replace:find=_,replace=" "`,
`-r case:mode=titleSmart`, `-r number:template="{name} {n}",digits=3`,
`-r movie:folder=yes,sidecar=yes,subtitles=yes,sub-langs="pt-BR, en"`.
Values: text (quotes keep commas and spaces), numbers, `yes/no`
(`true/false`, `on/off`), the listed words for choices. A key alone means
yes (`-r remove:accents`). Two keys belong to every rule: `only=FILTER`
(the card's "Only in files") and `off` (kept but disabled). Options left
out take the window's defaults in the chosen language (templates
included). `renome-cli rules` lists the types; `renome-cli rules TYPE`
lists each option with its kind, default, choices and meaning, and the
template keys, in the chosen language. Defaults, descriptions and the
check of every value live in Rust (they leave `rules.ts`), shared with
the window.

Option names say what the option does. The unclear ones are renamed
everywhere (window, saved and exported sets, CLI, manual), and the old
names are still read (and written back with the new ones): `colon` →
`colonAs`, `latin` → `transliterate`, `web` → `webSafe`, `sidecar` →
`nfo`, `opf` → `metadataOpf`, `listen` → `identifyBySound`, `keep` →
`keepWords`, `audio` → `audiobooks`, `greys16` → `sixteenGreys`,
`soften` → `reduceRainbow`, `numbers` → `cropPageNumbers`, `drawPages`
→ `drawPdfPages`, `anyProgram` → `otherReaderApps`, `fanart` →
`backdrop`, `byFolder` → `seriesByFolder`. Command and option names are
English in every language; messages, help and descriptions follow
`--lang`.

### 8.5 Commands

- `preview PATHS… RULES`: the list as the window shows it: current name →
  new name, folder, tags (conflict and why, identical copy, advert →
  Trash, missing episodes/tracks/issues/volumes/movies with `--missing`),
  the totals; `--csv FILE` writes "Export list" (with the optional columns
  chosen in the options that fit the rules), `--missing-csv FILE` "Export what is
  missing" (implies `--missing`). Lookups run (8.6); nothing
  is written. Exit 2 when there are conflicts.
- `apply PATHS… RULES`: preview, then renames after a confirmation
  (`-y/--yes` skips it; required when stdin is not a terminal), with
  progress on stderr and the same notice as the window's footer.
  `--to DIR` moves into another folder, `--to DIR --copy` copies; with
  the movie or series rule, videos TMDB did not identify stay where they are (the
  output says how many, also with `--yes`; JSON `totals.unidentified`)
  unless `--move-unidentified` is given.
  Everything after the renames runs as in the window (sidecars, covers,
  playlists, tags, details inside files, conversions, subtitles, the
  Trash for adverts, the media servers). Conflicts are skipped as in the
  window; `--strict` renames nothing when any is left.
- `undo [ID|last]`: undoes an entry of the History (`last` by default),
  with progress; `--json` lists what came back.
- `history [list|show ID|delete ID|clear]`.
- `sets [list|show NAME|save NAME RULES|export NAME [FILE]|import FILE|delete NAME|rename OLD NEW]`.
- `rules [TYPE]` (8.4).
- `options [list|get KEY|set KEY VALUE|reset KEY]`: the window's Options
  (language, hidden files, Windows names, numbered clashes, cache days,
  TMDB language, look for updates…); interface-only ones (theme, text
  size, columns) are listed but marked as such.
- `keys [list|set NAME|delete NAME|test NAME]`: TMDB, Google Books, Comic
  Vine, Metron, Discogs, OpenSubtitles (key, user, password), SubDL,
  SubSource, GCD (email, password). `set` reads the value from the
  terminal without showing it, or from stdin (`--stdin`); values are
  never printed, `list` says only which are set and where.
- `servers [list|add jellyfin|plex URL|remove ID|libraries ID|pair ID SERVER-PATH LOCAL-PATH|on ID SERVER-PATH|off ID SERVER-PATH|test ID]`:
  `add` asks for the key without showing it (or `--stdin`), keeps it in
  the password store (`serverKeys`, as the window) and reads the
  libraries, pairing the folders that exist here; `libraries` reads them
  again keeping the pairs.
- `duplicates PATHS… [--identical] [--similar] [--repeated]`: the groups
  the window's footer filters show (identical copies, similar pictures,
  repeated songs and works), best marked; `--trash PATH…` sends chosen
  files to the Trash after a confirmation (not undoable, as in the
  window).
- `rom scan PATHS… --dat DAT…` / `rom rename PATHS… --dat DAT…` (2.7):
  the same identification is the `rom` rule of `preview` and `apply`
  (`-r rom:dats=FILE.dat`, with `--to`, `--copy`, `--move-unidentified`
  as for any rule; `pack=true` makes each whole game a zip after the
  renames; archives that fall short stay where they are, told even with
  `--yes`; the files are scanned before the preview, with Stop).
  `scan` reports without changing anything (`--list present|missing
  [--description]`, `--show complete,partial,absent`, `--json`; the report
  as `--format txt|csv|json`, to a file with `-o FILE`: text by folder,
  CSV with a row per file, JSON as it is; on the screen the text stops at
  500 games, JSON and CSV come out whole); `rename` is the `rom` rule
  made of its options, run by `apply`'s flow (the window's): it
  shows the plan and asks (`-y/--yes` skips it; required when stdin is
  not a terminal), then renames, recorded in the History, and does what
  the rule does after (headers off, trimmed ROMs completed, archives
  rewritten, each its own entry); every path the CLI takes is made
  absolute first, so its History entries undo from any folder; `--to DIR
  [--copy] [--by-dat]` sends the identified files. Shared options:
  `--system`, `--ignore GLOB`, `--ext EXT`,
  `--name`, `--archive-name`, `--fresh`, `--threads N`, `--no-nodump`,
  `--arrangement split|merged|non-merged|standalone` (scan, rename),
  `--filter TERM` (2.7, repeatable). `scan`, `rename`, `fixdat` and
  `rename-inside` build the window's Game rule from their options
  (`renome_core::rom::scan_files`, the same exam the window runs), so
  they take its choice of games (`--one-game`, `--region`,
  `--outside-regions`, `--only-region`, `--language`, `--leave-out KIND`,
  `--criteria LIST`), its repairs (`--no-untrim`, `--unswap`,
  `--no-unheader`) and `rename --pack [zip|zip-zstd|7z|folders]`; with no
  sheets named they read the program's sheet library, as the window
  does. The library, the choices and the collections are
  `renome_services::romlib`, shared with the window: without `--dat` the
  DAT is the library's that alone knows the files (several, or mixed
  systems: listed, exit 3); with no choice given, the one kept for that
  DAT (or the default) is used, unless `--no-saved-choice`;
  `--collection NAME` takes a saved collection's rule and folder, and
  `scan` keeps its exam with it. `rom library list|add|remove` and `rom
  collections` read and change the same options file. `rom fixdat PATHS… --dat DAT… [-o
  DIR]` writes the DATs of what is missing; `rom mkdat FOLDER -o FILE
  [--mode auto|folders|whole] [--name… --description… --version… --author…
  --url…] [--no-md5] [--no-sha1] [--lowercase] [--clones] [--inherit DAT]
  [--ignore GLOB]` writes a DAT from a folder; `rom diff OLD NEW` tells
  what changed between two DATs (`--json` too).
  Exit 3 on a usage error (no DAT, a file that is not a DAT, a bad
  option), 130 when stopped (what was renamed stays and can be undone).
- `cache [size|clear]`.
- `update [check|install]`: as the footer button (installs itself in the
  AppImage, Windows and macOS; points to the page for `.deb`/`.rpm`; the
  Flatpak and the Microsoft Store copy say Flatpak or the Store updates
  them). The signature is checked as in the
  window.
- `completions bash|zsh|fish|powershell` and `manual [TOPIC] [--all]`
  (the index, or a chapter by its code or the start of its title, as
  text wrapped to the terminal). Man pages: the hidden `manpages DIR`
  writes `renome-cli.1` and one page per command; the packages call it
  with `--lang en`.

### 8.6 Lookups and choices

The lookup rules (movie, series, music, book and audiobook, comic) search
as the window's search button does, then:
- `--choose ask` (default when stdin and stdout are terminals): every
  doubtful file opens the same choice the window's review shows, as a
  numbered list with the details the cards show (year, original title,
  author, editions, publisher…). Keys: a number picks, Enter the first,
  `s` skips the file, other text (or `/TEXT`, `l LINK`) searches again
  with those words or that link or id, `?` help, `q` stops (nothing
  renamed). Series and comics
  ask for the show or series first, then only the doubtful episodes or
  issues; music asks for the album and edition; books for the book.
- `--choose auto` (the default without a terminal): only what the window
  would pick by itself; doubtful files are left as they are and counted
  (exit 2).
- `--choose skip`: no lookups for doubtful files at all.
- `--pick PATH=ID`, repeatable: forces a match (`tmdb:4242`,
  `tmdb-tv:1399/S02E05`, `mb:<release id>`, `discogs:<id>`,
  `ol:OL123W`, `isbn:…`, `anilist:…`, `metron:…`, `gcd:…`,
  `comicvine:…`, `mangadex:…`), a catalogue link or a title; for a show
  the rule's own `show` option (`-r series:show=…`) applies to all its
  files, and a pick on a group's first file to the whole group.
- `--edit PATH:KEY=VALUE,…`, repeatable: the window's details editors
  (book, comic, song tags, photo date): fills or corrects fields of that
  file's match, or of what the file says about itself, with the window's
  rules (a retyped book or comic loses its catalogue id, a song moved to
  another album its release's, a typed year drops the edition's). The
  path ends at the last `:` before a field name and a comma starts a
  field only before `KEY=`, so paths and values keep theirs. Fields:
  music `title, artist, albumArtist, genre, album, year, track,
  trackTotal, disc, discTotal`; book `title, authors (; between), year,
  publisher, language, series, seriesIndex, isbn`; comic `series,
  seriesYear, volume, number, title, year, publisher, writer, artist`;
  photo `date` (`2018-03-27[ 14:30]`, empty clears) or `day, month,
  year, hour, minute`.
- Identifying songs by sound is the music rule's own option
  (`identifyBySound`).
- Searches print their progress on stderr. The first Ctrl+C stops them
  (the services ask the host's stop signal, as for the window's Stop
  button; what was found stays chosen, the remaining choices are
  skipped) and asks whether to go on with what was found; during the
  renames it stops there (what was renamed stays in the History, the
  later steps are not done). A second one, or one while a question waits,
  ends the program (130).

### 8.7 Output

Human output: one line per changed file (`old → new`, folders shortened
from the left like the window), grouped by folder, colours for added and
removed parts when the terminal has them, then the totals and notices.
`--all` also lists unchanged files. `--json`: one object with `items`
(path, newPath, status, problem, tags, match), `totals` (files, changed,
the real conflicts, already there, old folders left with files), `notices`,
`missing`; for `apply`/`undo` also `historyId` and `failed`, and for
`apply` `historyIds` (every entry it made, oldest first); `undo` gives
`restored`, `createdRemoved` (files the entry had made, deleted) and
`failed`. Messages
follow the language; JSON keys are English and stable.

### 8.8 Documentation and tests

`--help` on every command, `renome-cli manual`, man pages
(`renome-cli.1`, one per command), completions, a "Command line"
chapter in the manual (pt/en/es, with its limitations), README and this
section kept current. `crates/renome-cli/tests/cli.rs` runs the program
offline in a profile of its own (`RENOME_DIR`): preview/apply/undo, rule
order and names by hand, usage errors, sets, options, photo dates by
hand, identical copies, the manual and help in each language; CI runs it
on Linux, Windows and macOS. The lookups were tried by hand against the
fake services (`RENOME_*_API`) and real MusicBrainz; tests for them
against a fake server are still to come.

# Changelog

Release notes are written for each GitHub release. This file lists what
changed in the code between releases and is kept for the unreleased work.

## Unreleased

### Changes

- ROMs: a **header inside a zip, 7z or RAR** is now found too (before, only loose
  files were), so NES images with their header match a headerless DAT and a
  rebuild writes them without it. **Nintendo 64 images in another order of
  bytes** (`.v64`, `.n64`) are identified and renamed keeping their own
  extension; a rebuild writes them in the DAT's order. **Trimmed ROMs** (the
  end left off) are identified by filling them up to the next power of two
  with `FF` or `00`; a rebuild writes them whole. The hash cache is read
  again where it needs to be.
- ROMs: **patches** (IPS, IPS32, UPS, BPS, PPF and xdelta: window
  "Patches…" and `rom patch`) make new copies of ROMs and images, checking
  what each format carries (UPS/BPS checksums, the PPF image block, the
  xdelta window sums); the original is never touched. After the patch the
  **header checksums** of SNES, Mega Drive, Game Boy, GBA, DS and N64 ROMs
  are put right (only those that were right before; `--no-fix` turns it
  off).
- ROMs: sets as folders can **link** to the originals (`--link hard|soft`,
  "Files in the sets"; loose files and CHDs; copies where the system does
  not allow it); **archives are read by their first bytes**, so a `.zip`
  that is a 7z, or an archive with another extension, is opened.
- ROMs: **folders for front ends and devices**: the *Folders* pattern
  (`{folder}/{letter}`, `rename --to --folders`) and *Folders by system*
  (`--frontend`), with the models **batocera**, **esde** and **minui** or a
  JSON file of the person's (`{"extends": "batocera", "systems": {…}}`).
- ROMs: **name fields** `{title}`, `{letter}`, `{region}` and `{languages}`
  and a **Folders** pattern for where the files go (`{folder}/{letter}`, levels
  apart by `/`; `rename --to --folders`);
  the filter reads the MAME DATs' `isbios`/`isdevice`; **playlists** `.m3u`
  for games on several discs (window button, `rom playlist`), never
  overwriting one that says something else.
- ROMs: the game filter learns **kinds** (`category:demo|beta|proto|sample|
  unlicensed|homebrew|aftermarket|pirate|debug|program|bios|device|baddump`,
  `only:retail`), **languages** (`lang:Pt`) and **one game per family**
  (`single` with `prefer:region:…|lang:…|newest|oldest|verified|good|
  retail|parent|/expr/`, in the order written). Same lines in the window,
  the profiles and `--filter`.
- ROMs, the rest of the plan's leftovers: the rebuild also writes a **7z**
  per game (not solid, read back and checked) or a **zip with Zstandard**;
  **copies disk images (CHD)** into the sets; writes files **without the
  header** the DAT does not count; takes the **BIOS chain and the devices**
  of a machine in the standalone arrangement. New: headers of other
  systems the person adds (`sig`/`size` rules), a **gentle** mode (one file
  at a time, low priority), the **Verify integrity** button in the window,
  `rom empty-quarantine` (to the Trash) and `rom batch` (profiles in a
  JSON file). Torrent-style (bit-exact) zips are not made.
- ROMs: **Fix names inside the archives** (window, and `rom rename-inside`):
  a zip or 7z that holds a whole game but names its files differently from
  the DAT is written again in place with the DAT's names (new one beside,
  read back, the old one to `_replaced`; History, undo). A RAR is told to
  be converted first.
- ROMs: **CHD images** (window, and `rom chd create|verify|info|extract|
  recompress`): the program now carries MAME's `chdman` (BSD-3-Clause; the
  licenses are in `crates/renome-core/assets/chdman/THIRD-PARTY-NOTICES.md`)
  and uses it to make CHDs from `.cue`/`.gdi`/`.toc`/`.iso`/disk images,
  check them, take them apart and recompress them. Each image made is read
  back and checked before it is put in place; nothing is overwritten; the
  files made go into the History. The manual lists the preservation
  projects to get DATs from.
- ROMs: **Convert collection** (window and `rom convert DIR --format
  zip|zip-zstd|7z|folders`) changes the format of the zip/7z/RAR files of
  a folder in place, without a DAT: each new archive is written beside,
  read back and checked, the old one goes to a folder (one History entry,
  undone as a whole). A rebuild now also makes a disc's **track sheet**
  (`.cue`/`.gdi`) with the DAT's track names from the person's own, kept
  only when it is exactly the file the DAT lists.
- ROMs, phase 5 (the part that stands alone): `renome-cli rom verify
  PATHS…` checks a collection for **silent damage**: files whose content
  changed with no change of size or date since their hashes were kept.
  The first run records; later runs compare; exit 1 when something changed.
- ROMs, phase 4 of `docs/ROM-PLAN.md` (the part that is safe to do): files
  that start with a **header** the DATs do not count (NES/Famicom disk,
  Atari 7800, Lynx, 512-byte copier blocks) are identified without it and
  renamed as they are; **CHD** images (v3–v5) are identified from their
  header's SHA-1 without reading them. Recompressing zips in
  place is not done.
- ROMs, phase 3 of `docs/ROM-PLAN.md`: **Rebuild sets** (`rom rebuild`,
  and *Rebuild sets…* in the Game rule's DAT tools) builds a zip or folder
  per game from the files found in the folders (loose or inside zip, 7z
  and RAR), arranged split, merged, non-merged or standalone as the DAT's
  `merge`/`cloneof` say. Copies by default; a set already right is left; what
  is in the way goes to a `_replaced` folder; used files can go to a
  quarantine folder; the plan comes first; one History entry, undone as a
  whole.
- ROMs, phase 2 of `docs/ROM-PLAN.md`: the Game rule now reads **more DAT
  forms** (the text with parentheses that emulator libraries and the DOS
  collections publish, and the handheld scene lists, besides Logiqx XML);
  a **filter** narrows the games looked at (text, `/regex/`,
  `region:Europe`, `-` to leave out; `--filter`); **Save a DAT of what is
  missing** (`rom fixdat`) writes one DAT per DAT with only the files not
  found; **Make a DAT from a folder** (`rom mkdat`: archives, folders or
  whole files as games, MD5/SHA-1, lowercase, clones by folder, header
  fields, inherit description/year/maker) writes a DAT ready to use; and
  **Compare two DATs** (`rom diff`) lists new, removed, renamed and
  changed games. Window: the card's *DAT tools*. Rebuilding sets,
  recompressing, headers and CHD stay for later phases.
- ROMs and disc images (new, phase 1 of `docs/ROM-PLAN.md`): the **Game**
  rule gives ROMs and disc images the name a DAT file you bring gives them
  (XML, Logiqx form), identifying each file by size and hash (CRC-32,
  MD5, SHA-1), also inside zip, 7z and RAR archives. Files are added to
  the list like any other; the rule's card holds the DATs (listed by name
  with the count, a search, a scroll of its own, a button to take each off
  and *Remove all*; a folder goes in as its files; a missing file shows
  as not found), and `Scan` reads the files (progress, Stop; what was
  read is kept between runs). Everything is always checked, with no
  switches: the preview is the control. The list shows each file's new
  name and tags: the DAT it was identified in, unknown, repeated… and the
  state of its game (*incomplete game: N missing*; an archive with part of
  a game or with files the DAT does not know is *incomplete* or has
  *leftovers*, is **never renamed**, and with "Move/Copy to another
  folder" stays where it is until you click its tag, as a file no DAT
  identified does; the question before renaming counts them). A report
  window shows each game as a block (the folder once; present, missing
  with the size and hashes to look for it by, left over), the unknown, the
  repeated and the rest **by folder**, and **exports** the report as TXT,
  CSV or JSON (`rom scan --format txt|csv|json -o FILE` too). The option
  **Make each whole game into a zip** writes each complete game as one
  zip (always the same bytes, read back and compared before the files
  leave), recorded in the History: undo gives the files back with their
  dates and deletes the zip. Names and capitals are put right (an archive
  with a whole game takes the game's name); renaming goes into the History
  and can be undone. Also on the command line: `-r rom:dats=FILE.dat`
  (with `pack=true`) in `preview` and `apply`, and `renome-cli rom
  scan|rename`. Nothing is deleted but the files a zip now holds. Rebuilding
  sets, recompressing, headers and CHD come in later phases. No DAT or
  game data is included.
- The "not identified" text of the confirmation before sending files is
  now the same for every rule that holds files back (it no longer names
  TMDB).
- Book conversion: three more targets. KEPUB (`.kepub.epub`: the EPUB with
  its text cut into the sentences Kobo's reader counts reading time and
  marks words by), Markdown (headings, emphasis, lists, tables, links,
  notes; the pictures go to a `Name.assets` folder beside the file, which
  undo takes away) and ODT (the LibreOffice document, like the DOCX).
  A KEPUB is not made again from a KEPUB, a Markdown file is not made from
  plain text, an ODT not from an ODT.
- Comic rule: "Convert to" gains "Reduced CBZ": the pictures larger than a
  limit (longer side: 1200, 1600, 2048 or your own) are made smaller, the
  smaller ones stay byte for byte, JPEG stays JPEG (quality 85 by default)
  and PNG stays PNG; the pages can be written as WebP or AVIF (smaller, but
  not every reader opens them), also in the CBZ of "E-book". "Lossless
  CBZ" can rename the pages in sequence (`001.jpg`, `002.jpg`…, `0001` from
  a thousand pages, in the readers' order, folders flattened,
  `Thumbs.db` and the like dropped), so programs that show the picture
  names as an index show something sensible. Every CBZ made this way gets
  its `ComicInfo.xml` list of pages made again (sizes, cover, the old
  marks following their pages). A CBZ already as asked is not written
  again, and the work is done also for comics whose name does not change.
  Undo gives the old file back. The command line has the options
  (`comic:reduce=true,reduceSide=1600,pageQuality=85,pageFormat=webp`,
  `comic:convert=true,renumber=true`).
- Book conversion: two new targets, TXT (plain text, UTF-8) and DOCX (a
  Word document: headings with Word's heading styles, bold, italic, lists,
  tables, pictures, links, footnotes, the cover and the details). The
  window and the command line (`book:convertTo=txt` or `docx`) say what
  each loses: a TXT keeps only text, headings and paragraphs; a DOCX comes
  out on A4 with standard letters and sizes, less faithful for fixed-page
  books. The old DOC format is not offered. DRM books are still refused.
- Series rule: the same for episodes (see the movie rule below).
- Movie rule with "Move to / Copy to another folder": a video or subtitle
  TMDB did not identify is no longer sent to the target folder with its
  own name. It stays where it is, marked "not identified" (a click on the
  tag sends it anyway), and the question before renaming and the bar below
  the list say how many stay. A file already in the target folder asks
  nothing. The command line has `--move-unidentified` to send them all and
  says how many stayed, also with `--yes`.
- Comic rule: "Convert to" is one choice (do not convert, lossless CBZ,
  e-book) instead of two options that could be on together and silently
  cancel one another. Rules saved with both on make the e-book, as they
  did; the command line warns about them. The PDF options (original file,
  drawn pages) show with either conversion.

### Fixes
- ROM report with many DATs froze the window (and the computer for a few
  seconds): the report cloned and sent every game of every DAT on each
  click, and the window drew tens of thousands of them. It now holds a
  page: the DATs with a file of the list, each with its counts; one DAT's
  games open at a time, 100 per page (up to 500 on screen) with a search;
  the filters answer with a page, on a worker, once the clicks stop. DATs
  no file of the list is a game of are not listed or counted (one line says
  how many); games nothing was found of keep only their name; the memory
  the DATs took is given back after the scan (a scan against 150 DATs of
  3,000 games went from about 1.1 GB to about 0.1 GB held). Exports are
  whole and written a DAT at a time, with progress; the command line shows
  the first 500 games on the screen and says so (`-o FILE` writes all).
- PDF to e-book: pictures read from a page and then dropped (a background
  under a text layer, pages shown as a picture) no longer stay in the book
  as files nothing refers to.

### Tests
- Line coverage of the core, services and CLI crates is 80.7% (the CI floor
  is now 78%): the catalogue clients (TMDB, Open Library, SubDL, MusicBrainz,
  MangaDex, AniList) are tested against fake servers started inside the test,
  and the CLI's history, sets, options, rules, `--to`/`--copy`, conflicts and
  movie/series lookups through the real binary.
- `RENOME_NO_KEYRING` makes the secrets store skip the system keyring (tests
  of the CLI use it, so they never touch a real key).
- 60 seeds of the damaged-file robustness test ran clean.

### Documentation
- The command-line chapter of the manual (pt, en, es) is rewritten in four
  parts, for people who never used a terminal: a first walk-through, every
  rule and every `preview`/`apply` option with an example, every subcommand
  (history, sets, options, keys, servers, duplicates, update, manual, cache,
  completions), and scripts, exit codes and limitations. The examples are
  real runs, shown as command and output blocks in the window and in
  `renome-cli manual`.

## 0.39.0

### Fixes
- Moving a release's own folder into a library no longer leaves the empty
  folder behind: when nothing is left in it, it is removed (otherwise it is
  renamed beside with the "extras" suffix).
- Series: a file that carries the show's name but a title nothing like the
  episode's with that number (another edition of the cartoons) is no longer
  matched on its numbers alone; the options are offered to choose from.

### Security
- Fixed two vulnerable dependencies (`url` RUSTSEC-2026-0592, `cookie`
  RUSTSEC-2026-0594).
- A downloaded subtitle archive can no longer unpack to an unlimited size.
- The window now has a Content-Security-Policy.

### Robustness
- A damaged video (MKV/MP4) whose header claims a huge size no longer aborts
  the program.
- Release builds unwind on a panic, so the guards around third-party decoders
  work in the shipped program.
- A panic no longer leaves every later command failing on a poisoned lock.
- New test that damages every supported file format and checks no reader
  panics.

### Tests and tooling
- `cargo bench -p renome-core` (scan, preview, sort) and `docs/PERFORMANCE.md`.
- Coverage is measured (72% of lines) and CI keeps it from falling below 70%.

### Fixes found by the new golden tests
- A damaged Matroska file whose numbers overflowed the time of a subtitle
  block (a panic in debug builds, garbage in release) now saturates.

### Code
- All 92 functions of over 100 lines (up to 572) were split into steps, each
  with a golden test of its output written first (or the scenario tests
  that already pinned it): book writing and reading (AZW3, MOBI, PDF, EPUB,
  FB2, Word, OpenDocument), tags, names, comics, subtitles, the rename plan,
  undo, the lookups of every catalogue and the command line. The only long
  function left is the list of the window's commands (one macro, which
  cannot be cut), and 15 test scenarios that read from top to bottom.
- The lookups' network flows are pinned by tests that start a small fake
  catalogue in the test itself.
- The dependencies are optimised in the dev profile: the tests that decode
  pictures went from minutes to seconds.
- `unwrap()` is forbidden outside tests; every remaining invariant says why.
- The window's `lib.rs` (2,490 lines) is split into modules by subject.
- Documentation builds without warnings; CI checks it and a coverage floor.

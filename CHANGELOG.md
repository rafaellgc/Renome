# Changelog

Release notes are written for each GitHub release. This file lists what
changed in the code between releases and is kept for the unreleased work.

## Unreleased

### Changes
- ROMs and disc images (new, phase 1 of `docs/ROM-PLAN.md`): a window (the
  disc button) and `renome-cli rom scan|rename` identify files by size and
  hash (CRC-32, MD5, SHA-1) against DAT files you bring (XML, Logiqx
  form), also inside zip, 7z and RAR archives, and report what is
  complete, partial, absent, unknown or repeated, with checks that can be
  turned on, off or to fix one by one. Names and capitals can be put
  right (an archive with a whole game takes the game's name); the plan is
  shown first, goes into the History and can be undone, and the files can
  be copied or moved to a folder instead. Nothing is deleted. What was
  read is kept between runs. Rebuilding sets, recompressing, headers and
  CHD come in later phases. No DAT or game data is included.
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

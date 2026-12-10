# Changelog

Release notes are written for each GitHub release. This file lists what
changed in the code between releases and is kept for the unreleased work.

## Unreleased

- Microsoft Store: an MSIX package (`src-tauri/windows/msix/`: manifest, logos, `build.ps1`; identity from Partner Center in `identity.json`), made by CI from the Windows build as the `renome-msix` artifact (not in the release: the Store signs it and only the Store installs it). `renome-cli` comes in it as an execution alias of the one application (a second application without a Start menu entry is refused by the Store as "headless"), called by name from any terminal. The Store copy (`files::from_store`: the process has a package name) never looks for new versions, in the window or `renome-cli update`: the Store updates it. Tested on Windows 10 by registering the package folder: the window opens, the option is hidden, `renome-cli update` with a newer version says the Store updates it, the bundled chdman runs.
- `PRIVACY.md`: the privacy policy (English, Portuguese, Spanish), what is sent to online services and when.

## 0.41.1

- Flatpak: the RAR program installed in the system (`/usr/bin/rar`) is found: the Flatpak may read the system's programs (`--filesystem=host-os:ro`) and Renome looks under `/run/host`; also `~/.local/bin` and Homebrew's folder on Linux. The Flatpak's release list (shown as its version) stopped at 0.38.1: 0.39.0 to 0.41.0 added.
- Game rule, My collections: saving a collection took the last exam of its folder even when it was made with another DAT (the plain one, saving the parent/clone collection), so it showed another DAT's numbers; and a collection replaced by name kept its old exam. Now only an exam made with the collection's DAT counts.
- Game rule, My collections: a blue ring marks a collection whose DAT was replaced by a newer version and not examined with it yet; the list is in alphabetical order.
- Game rule: after Clear, an open collection stayed marked but its folder was no longer the destination, so files added for it were renamed where they were. Clear now keeps an open collection (and sending to its folder) while the rule uses its DAT.
- Game rule: library lines could be left naming DAT copies a newer version had replaced ("could not be read"): two changes of the options at once (adding DATs while an exam ended, say) each took back its own old copy of the library. They now run one at a time and take back only what they changed; lines of the program's own folder whose copy is gone are dropped at start.
- Game rule: exports are named after the open collection, else the DAT (`Name (missing).txt`, `Name (report).json`), instead of `missing.txt` or `game-report.json`.
- DAT library: the "N DATs of this system" mark says "N DATs with the same games" (the plain and parent/clone DATs of one set; Private and Aftermarket DATs of the same console are other sets).

## 0.41.0

- **RAR program used in more places** (Options › RAR program; without one, everything works as before):
  - Comics: the details (ComicInfo.xml) are written into CBR files too, typed in the details window or from a search; only that entry changes, the pages are not compressed again and a RAR 4 stays RAR 4. Undo gives the old file back byte for byte: the RAR program writes every header again (a RAR 5 made by another program came back with the same pages but other bytes), so the archive's headers are kept in the History (a few kilobytes) and the file is put together again from them and the pages; a solid archive, whose pages the program compresses again, gets the old entry back instead. Tested on 8 real CBRs (RAR 4 and RAR 5, up to 150 MB).
  - Comics: new option **Keep CBR files as CBR** for "Reduced CBZ" and for "Lossless CBZ" with the pages renumbered: a CBR stays a CBR (RAR 5), in place, undo gives the old file back.
  - Game rule: a RAR whose names inside differ from the DAT's, or with files no DAT knows, is written again as a RAR with the DAT's names and without those files (the old one goes to the quarantine or the trash, as for zip and 7z).
- **Patches, ROMs inside archives**: a zip, 7z or rar is no longer refused. The ROM inside is patched in memory and a new archive of the same kind is written (`Name (patch).zip`, the ROM inside renamed the same way, the other files along), read back and checked before it counts; a rar stays a rar when there is a RAR program (new option **RAR program**: WinRAR's Rar.exe on Windows, rar on Linux and macOS, also looked for where it is usually installed; nothing of it comes with Renome), else it becomes a zip, with a note. With several ROMs inside, the window offers a choice (command line: `--inside NAME`), and a UPS/BPS that fits only one picks it. Archives with a password are refused.
- **Patches, SNES copier header**: a patch made for the ROM with the 512-byte copier header, given the ROM without it (or the other way round), is applied the right way when it can be told, and the result says so: a UPS/BPS by its checksum; an IPS when it moves the ROM's size from one kind to the other, or when it writes the internal header's sums only where one kind has them. Tested on 27 real SNES patches applied to the wrong kind: 14 now come out right (the same bytes as the patch on the right ROM), the others cannot be told and are applied as before; on the right kind nothing changes.
- Command line: a patch error with a detail now has the colon before it.
- Command line: `history show` said "undone" for an entry that only made or changed files (a patch, a CHD, details written): it now lists what the entry renamed, made and changed, and says "undone" only when it was; with `--json`, an object with `undone`, `renamed`, `created` and `changed` (it was the list of renames).
- Comics: a comic none of whose pages can be read as a picture now says so ("no page in the file is a picture that can be read") instead of "details can only be written into CBZ files… or CBR files with a RAR program", which sent the user looking for a RAR program they already had.
- Command line: a comic rule with `writeInfo` on CBR files, without a RAR program and without conversion, now says how many CBR files keep their old details (the window's option hint already said it); before, they were only renamed, silently.
- RAR program on macOS: a `rar` downloaded with the browser (marked as from the internet) was started anyway, which brought up the system's warning (with "Move to Trash") each time it was checked and kept the check waiting; it is no longer started until the user allows it, and Options say so and how to allow it, instead of "not a RAR program that answers".
- RAR program option: only a file named as the program (`rar`, `Rar.exe`) is run to check it, and the check gives up after ten seconds; pointing it at another program (Notepad, on Windows) opened that program and left the check waiting for it to close.
- RAR program on Windows: names in a folder inside the archive (`sub/ComicInfo.xml`) were not found by `Rar.exe` (it wants a backslash in its list); in a folder whose path is 240 characters or longer, the program could not be started there and cannot update an archive there: its work is now done in the temporary folder and the result moved back.
- Undo of an entry that only changed files' content (details written, comics kept as CBR) said "0 files restored": it now says how many files got their content back.
- Patches, the window: the result of the last run goes away when the ROM, the patches or the options change (it stayed, as if it were for the new ones).
- **Patches, xdelta with DJW compression** (`xdelta3 -S djw`, used by some patching tools) are now read: a decoder of its own (`rom::djw`), checked byte for byte against xdelta3 on a real DS translation and on patches xdelta3 made with DJW (GBA, N64, DS).
- **Patches, xdelta**: real xdelta patches were refused as "cut or inconsistent": the default VCDIFF code table had its ADD+COPY instructions (codes 163–234) in the wrong order, so every patch that used them failed (tests made their patches with the same wrong table). Tested against xdelta3 on real patches (GBA, N64, Mega Drive, DS): the results are now byte for byte the same.
- Patches, xdelta: a window whose source segment goes past the end of the file (xdelta3 does this with its fixed-size windows) is read as far as the file goes instead of being refused as "for another file".
- Patches, IPS: bytes left after the `EOF` mark by old tools (other than the 3-byte size to cut to) are ignored instead of refusing the patch.
- Patches: a ROM inside a zip, 7z or rar is refused (the patch was applied to the archive's own bytes, making a broken archive and saying it was done).
- Patches, the window: the file dialogs of the ROM tools (patches, CHD, Adjust) show files whose extension is in capitals (`.IPS`, `.CUE`), which the Linux dialog hid; `.xdelta3` is in the list of patches.
- Patches: the "unknown format" text lists PPF and xdelta; the "for another file" and "the result is not what the patch says" texts say what usually causes them.
- Command line, **the window's Game rule**: `rom scan`, `rom fixdat`, `rom rename-inside` and `rom rename` now examine through the same rule as the window, so the choice of games works there too (`--one-game`, `--region`, `--outside-regions`, `--only-region`, `--language`, `--leave-out`, `--criteria`), with the repairs (`--no-untrim`, `--unswap`, `--no-unheader`) and `rom rename --pack`. With no track sheets named, the program's own sheet library is read, as in the window (an exam of disc games no longer differs between the two).
- Command line, **the DAT library and collections**: without `--dat`, the DAT is the library's that alone knows the files (as the Game card picks it); the choice kept in the window for that DAT is used when none is given (`--no-saved-choice` to skip it); `--collection NAME` uses a saved collection, and `rom scan` keeps its exam; new `rom library list|add|remove` and `rom collections`.
- The library, the choices kept per DAT, the collections and the move of old filter lines (`single`, `prefer:`) into the choice are decided in Rust, the same for the window and the command line; the window's lists of files to pick for adjusting, CHD and patches come from Rust too, and the quarantine's size is written the same way in both (KB/MB/GB, one decimal under 10).
- ROMs: the exam made after renaming in the same folder read the list from **before** the rename (switching the rules off after applying started another preview meanwhile, and the one waited for was dropped as old): the archives written again were left out and the totals said hundreds of games missing that were there. A preview waited for now waits for the newest one.
- ROMs: archives packed or written again after a rename are followed in the list to their final file.
- ROMs: the loose files of an incomplete game of several files (a `.cue` with only some of its `.bin`…) go together into a folder named for the game, inside the template's folder (`D/Game/`) or, with no template, inside the folder added; once the game is whole it is packed (with packing on) and the folder goes.
- **A game's cue sheet was deleted** when it was moved to another folder with its tracks renamed to the names it gives: the lists step pointed its tracks back to the old folder (where they never were with those names), found them missing and deleted the sheet as a useless list, and the game was then not packed. A reference is now only changed for a file that was there, and the sheet of a disc image (`BINARY`/`MOTOROLA` tracks) is never rebuilt nor deleted.
- ROMs: a game not packed because one of its files is gone is now said, instead of skipped in silence.
- ROMs: a loose file that is one part of a game an archive of the list holds whole (a game of two files, one of them loose) is now a copy of that archive, discarded with the others; before, it stayed as an incomplete game, renamed and moved but never packed.
- ROMs, quarantine **keeps the folders**: what goes there is put in the same folders it was in below the folder added (`Quarantine/Mega Drive/NEW BKP/game.zip`), so files of one name from different folders never clash; `name (2)` only when that same place is already taken. Rebuild sets and `rom rebuild --quarantine` do the same.
- ROMs: after renaming in the same folder, the list keeps only what is left (what went to the quarantine leaves it) and is examined again, so the totals, the Game card and the report speak of the folder as it is now, not as it was.
- After a rename, files keep the folder they were added with: a folder template (`{letter}`…) no longer proposes moving them again into `S/S`.
- ROMs, **copies no longer cause conflicts**: every file of the Game rule that is not kept (copies, unknown files, versions outside the selection, archives that fall short) stays as it is until it is discarded, without a new name or a template folder; before, a folder template (`{letter}`…) gave the copies the kept game's place, which made thousands of conflicts and could move a backup in place of the game.
- ROMs: which copy of a game stays is decided the same way every time: an archive over a loose file, then the one already named right, then the one in the fewest subfolders below the folder added (the collection over its backups), then the path. The report lists each game with the file that stays and its copies.
- ROMs: the Game rule's files no longer make an old folder "(more files)": that is for the video rules.
- **One count everywhere**: the Rename button, the totals under the list, the question before renaming, the Game card and the exam's report count each file of the Game rule once, by what renaming does with it. The totals now say *changed*, *with other changes*, *discarded* and *stay as they are*; the button's number is the sum of the first three (everything the click does), computed in one step with the preview, so the two never disagree, not even for a moment. The report and the card count files (kept, copies, unknown, outside the selection, stay as they are, not examined) instead of mixing files, files inside archives and groups; the repeated list is counted in copies. The command line's totals and `--json` say the same.
- ROMs, **one quarantine**: "Keep the original archives" and "Keep what is left over in a folder" are now one option, **Quarantine**, with one folder, for everything the rule takes away (copies, unknown files, versions outside the selection, original archives written again, old track sheets). Off, all of it goes to the Trash; nothing is deleted any more and no `_replaced` folder is made by renaming. Names are kept in the quarantine (`name (2)` on a clash). The card shows what is in it with the button to empty it, the Rebuild window starts with that folder, and `rom rename --quarantine DIR` does it on the command line. Saved rules keep their folder; the old "keep the originals" setting is dropped.
- The rebuild's "no copies kept" mode (used by renaming without the quarantine) sends the originals to the Trash with their names instead of deleting them.
- ROMs: the empty folders left behind are cleared at the very end (after packing and rewriting archives), not before.
- ROMs: renaming in the same folder with the Game rule (no folder template) brings the games kept up to the folder added; the subfolders they leave empty are removed.
- ROMs: the question before renaming also says how many games stay as they are (named right already), after the files it discards.
- ROMs: after the discard, the folder added (and the folders inside it) is removed when nothing but empty folders is left; nothing above it is touched.
- ROMs: after moving or copying with the Game rule, the list shows the folder the games went to (not only for collections).
- ROMs: an archive with only part of a game (and nothing else) is a copy, and is
  discarded, when another file holds the game whole; copying never discards
  anything from the source.
- ROMs, **discard by default**: the Game rule now discards (Trash, or the
  folder chosen under "Keep what is left over in a folder") what it does not
  keep: files no DAT knows, repeated copies of a game and versions outside the
  selection. The option "Delete unknown files when renaming" is gone (always
  on); only what is left is renamed, packed and sent. Saved rules that had it
  off now discard too.
- ROMs: of one game found both loose and in an archive, the archive is the copy
  kept (and sent to a collection), so a zip that is already right is not left
  behind while a loose file is packed.
- ROMs: after moving into a collection's folder, the list shows the collection
  (its folder, examined) and no longer what stayed behind in the source
  folders; those files are untouched on the disk.
- ROMs, **sending to a collection**: games go straight into the collection's
  folder, without the subfolders they came from; only a folder template (or
  "a folder with the DAT's name") makes folders. A game already inside the
  collection's folder stays where it is.
- ROMs, **sending to a collection**: a second copy of a game (same content,
  or a zip of a game already given to another file) stays where it is instead
  of going to its own subfolder, and a file held back is not renamed either.
  A saved Mega Drive folder with six copies of the set no longer offers every
  copy to move.
- ROMs: after renaming with the Game rule, files that were moved or deleted along the way leave the main list, which is then refreshed.
- ROMs, **sheets inside archives**: a zip or 7z that lacks only its `.cue` or
  `.gdi` (or has an old one), with the DAT's tracks, is made again with the
  library's sheet inside and the old one left out; the original goes to
  `_replaced`, the History undoes it, and the game counts as whole (it is
  renamed and sent to the collection like any other). Also in
  `rom rename-inside`.
- ROMs: a collection's folder is the destination only while the Game rule is
  on. After a run that turns the rules off, the files left in the list (not
  identified, incomplete, with leftovers) are no longer offered to move into
  the collection's folder by the button.
- ROMs, the exam no longer lists as incomplete a game that only shares tracks
  with one the list has whole (another region or revision of it), and every
  exam starts by dropping what the earlier one said.
- ROMs, **Game selection** has a **Regions** choice, between the kinds of
  version and the languages: the regions the DAT's names have, with their
  game counts, all ticked; a game whose name shows only unticked regions is
  left out for any DAT, one with at least one ticked region stays, and a
  name with no region stays. It comes before 1G1R. In the rule it is
  `onlyRegions`; the choice is kept per DAT and saved with the default.
- ROMs, **My collections** shows the exam of what lies in the collection's
  own folder only: an exam of files elsewhere is no longer written as the
  collection's, and a collection with an empty folder shows none.
### Changes

- ROMs, **MAME and its kin keep every version**: the DAT of MAME, FinalBurn
  Neo and the like never replaces another version (each emulator version
  needs the set of its own version); each is its own DAT in
  `library/dats/<project>/<system>/<version>/`, with choices and collections
  per version. "Keep several versions" does the same for any other project.
- ROMs, track sheets are looked up by an index: what each `.cue`/`.gdi` holds
  (size, CRC, MD5, SHA-1) is read once (when the sheet is copied into the
  library, while it is at hand) and kept in the cache (re-read only if
  the file's size or time changes), so a library of tens of thousands is
  searched by hash instead of read again at each scan.
- ROMs, **the library is the program's own**: a DAT added (a file, a zip as
  downloaded, or a folder) is copied into `library/dats/<project>/<system>/`
  beside the settings file, and read from the copy; the original can be
  deleted. Track sheets (folders, files, zips of `.cue`/`.gdi`) are copied
  into `library/sheets/<project>/<system>/` the same way, and the scan uses
  that library when the rule names none. Same content is not copied twice, a
  newer DAT (by header date/version, same project and kind) replaces the
  older one, so a whole new pack swaps the old ones; an older one is not
  taken; removing a DAT deletes only
  the copy (it asks when a collection uses it). A library of the old kind is
  copied on first opening (a `settings.json.bak-<seconds>` is made first) and
  the rules and collections are pointed at the copies.
- ROMs: with a DAT in use (a collection's, or the one chosen) the files of
  the list are read against that DAT only. The whole library was read each
  time files were added, which on a big collection took long for nothing; it
  is still read to find a DAT when none is chosen, and by "Look again" in the
  library window.
- ROMs: examining (or planning a rebuild) no longer waits, at 0%, for the
  library reading that starts by itself when files are added (which DATs
  know the list): that reading is told to give way. A scan of 60 real
  zips of a 531 GB disc collection measured 3 s with the percentage moving
  all along, so the exam itself was not what stood still.
- ROMs, **My collections**: opening a collection now makes its folder the
  destination of the rename ("Move to" shows it), as if chosen in the
  menu. A file added later that the collection's DAT knows goes to the
  collection's folder (with the rule's names and folders), even when it is
  already named right; what is in the folder, sub folders included, stays;
  what no DAT knows stays where it is. Choosing another destination (or
  "In the same folder"), or clearing the list, drops it.
- ROMs, **sheet library** (`sheets` option, `--sheets PATH`, "Track sheets"
  button in the DAT block): folders with the `.cue` and `.gdi` files the
  DAT's project publishes. A disc game that only lacks its sheet, or has
  an old version of it, gets on renaming the sheet the DAT lists, found by
  size and hashes (never by name) and checked after it is copied; an old
  one goes to `_replaced`; the History undoes it. The window lists the
  folders with their counts and how many of the sheets the DAT in use lists
  the library has. Not for sheets inside archives or a missing track; the
  rebuild does not use it yet.
- ROMs: a **Where to find DAT files?** link under the Game card's first
  paragraph opens a window that says what a DAT is and lists the projects
  that publish them (No-Intro, Redump, TOSEC, MAME, Progetto-SNAPS, FBNeo,
  libretro), with address and description. In **My collections**, a green
  dot marks a collection the last exam found complete and a yellow one a
  collection with ROMs missing.
- ROMs: new option **Delete unknown files when renaming** (`dropUnknown`).
  Files the scan found unknown (not unexamined, ignored, unreadable or an
  archive with a known part) go to the Trash as the list is renamed, or, with
  **quarantine** on (`unknownQuarantine`, `unknownDir`), are moved to that
  folder and the History undoes it. The question before renaming says how
  many.
- ROMs: the percentage of an exam moves file by file for zips too. A zip
  is read by the CRCs in its index, so none of its bytes were counted and a
  collection of zips never examined stayed at 0% and jumped to 100%; each
  file now counts for its size.
- ROMs, **exam by set**: for a DAT whose games share files, the rule's
  `arrangement` option (`--arrangement split|merged|non-merged|standalone`
  on `rom scan` and `rom rename`) makes the scan check each game's set (the
  archive or folder named for it) against what that arrangement asks, with
  the code the rebuild uses. The report lists the sets that are incomplete,
  have files of another game or of none, are repeated, or should not exist
  (merged), in a **Sets** tab, in the exports (`groups.sets`, a `sets` CSV
  section) and in `totals.setsOk`/`setsBad`. It changes nothing.
- ROMs, **MIA**: an item the DAT marks `mia="yes"` (hashes known, not in
  any public collection) that nobody has is shown as MIA, not counted as
  missing (`totals.mia`), left out of the missing lists and the fix DAT, and
  does not keep a rebuilt set from being whole; found, it is any other file.
- ROMs, **My collections**: a window (button in the DAT block) that saves
  each collection with its rule, folder and last exam (`settings`
  `romCollections`); opening one replaces the list and rules and examines
  the folder; each exam of the collection's own system updates it.
- ROMs: swapping the DAT in use for another version of the same system and
  project opens the comparison of the two DATs at once, with the choices
  kept.

## 0.40.0

### Changes

- ROMs, **fixes from the three-system test run of 2026-12-02**:
  the CLI keeps every path absolute (an undo run from another folder, or
  from the window's History, acted on paths relative to that folder and
  could delete the wrong file); `rom rename` runs the same flow as
  `apply` and the window (headers taken off, trimmed ROMs completed,
  archives rewritten), where it only renamed; the scan leaves out the
  `_replaced` folders (a second rename rewrote the backups and broke the
  undo of the first); an undo takes away a `_replaced` it empties,
  whichever entry made it; a game on a BIOS with only the BIOS's files
  found is absent, not partial; `apply --json` lists every entry it made
  (`historyIds`); `rom scan` writes JSON and CSV whole on the screen
  (text still stops at 500 games); the window's list follows an archive
  rewritten under a new name back to its original on undo; History
  entries made after the renames say what they are (archives rewritten,
  ROMs put right, archives converted, games packed) and entries that only
  made files say "files created", not "metadata files", and undoing
  them says "N created files deleted" instead of "0 files restored"
  (`createdRemoved` in `undo --json`); plurals of
  item/ruim/original/perfil/renomeação/library, and counts with a
  thousands separator ("1.931 ausentes"); the CLI ROM tests clean up
  their folders.
- ROMs, **CLI-only options brought to the window** (user's request of
  2026-12-02): emptying the quarantine right under the quarantine folder
  of the Rebuild window (what is already there counted first and after
  each rebuild, older-than days, the folder remembered);
  **Make a DAT…** also in Utilities, from a folder or from **games picked
  one by one** (`rom::from_picks`), with the DAT's name, description,
  version, author and URL, MD5/SHA-1 on or off, names left out and a DAT
  to inherit details from; rule option **List the no-dump items in the
  report** (off: they were always listed in the window before). Thread
  count, `--replaced` folder and `rom batch` stay CLI only.
- ROMs, **files put right as the DAT's when renaming** (user's request of
  2026-12-02): a loose ROM found trimmed is written whole (with the DAT's
  fill byte and size), an N64 image in another byte order can be written
  as `.z64`, and a header is taken off when the DAT says it is headerless.
  Three rule options: **Restore trimmed ROMs** (on), **N64 in the DAT's
  order** (off), **Remove the header when the DAT is headerless** (on).
  The file is written straight to its place and checked; the original
  follows **Keep the original archives**. A row tag tells beforehand.
- ROMs, **headers kept unless the DAT is headerless**: the rebuild wrote
  every headered file without its header, which leaves NES, Atari 7800
  and Lynx sets unplayable; it now keeps the header for any DAT that does
  not say it is headerless.
- ROMs, **rebuild for every DAT, with loose output**: *Rebuild sets…* is
  shown for console DATs too, with a new **Loose files** format (a game
  of one file is the file itself), so links (hard/soft), the quarantine
  and the fixes above reach console collections. CLI `--format loose`.
- ROMs, new utility **Adjust ROMs…** (CLI `rom adjust`): restore or trim
  GBA/DS/3DS ROMs, put N64 images in any byte order, remove a header or
  add one (SNES and Lynx made from the size; NES/FDS/7800 copied from
  another file), beside the originals or replacing them (originals to
  `_replaced`), undoable.
- ROMs, **NES headers from the NES 2.0 database**: *Adjust ROMs…* (CLI
  `rom adjust add-header --nes-db nes20db.xml`) builds the NES 2.0
  header of a headerless NES ROM from the community database the person
  downloads (not shipped), found by the ROM's SHA-1; the Famicom Disk
  header is made from the size (`--kind fds`). The same option takes a
  headered NES DAT that carries each ROM's header (`header="…"`). Atari 7800 headers of
  later versions, and those told only by their closing text, are now
  recognised.
- ROMs, **rewritten archives go straight to their place** (user's request
  of 2026-12-01): an archive rewritten after renaming (names inside, files
  no DAT knows, format) is no longer moved to the destination and its old
  copy sent back to `_replaced`: the renames leave it, and the new archive
  is written from the source straight where it goes (names and format in
  one write; one not rewritten after all is just moved). New option
  **Keep the original archives** (on by default): sent elsewhere, the
  original stays at the source; renamed in place, it goes to `_replaced`;
  off, it is deleted once the new one is checked and no `_replaced` is
  made (undo brings the new archive back to the old place, not the
  original content); copied, it is never touched.
- ROMs, **held back stays held back with folder patterns**: with the
  rule's folders (`{region}/{letter}`) and a destination folder, versions
  outside the game selection (1G1R, kinds of version, regions) and
  archives falling short were sent anyway, because every game got a
  folder; they now stay where they are unless sent by their mark.
- ROMs, **game selection** (user's request of 2026-12-01): the card's
  "Game selection" section is always there (off until a DAT is in use) and
  its window has two parts. Left, for any DAT: the kinds of version, each
  ticked to keep or unticked to leave out (the "only if nothing else"
  choice is gone: the `official` criterion already ranks a beta under a
  regular release), and the languages wanted, which now leave out games
  only in other languages. Right, one ROM per game (1G1R): regions and
  the order of the criteria, enabled only for a parent/clone DAT and
  otherwise shown off with a note on why. Everything is read from the
  game's name in the DAT, never from the file's name. A game left out is
  "outside the selection": not missing, held back when moving. Nothing is
  left out by default any more (BIOS, programs and pirate versions were).
- ROMs, DATs: names of the current Redump and FinalBurn Neo DATs read
  right (`(Press Kit)`, `(Press Disc)`, `(Hibaihin)` are promotional;
  `(Cheheompan)`, `(Evaluation …)` demos; `location test`, `review build`,
  `test version`, `pre-alpha` betas; `(HB, …)` homebrew; `GlobalHack` a
  hack, but not `Radio Shack`; `(Covermount)`, `(… the Best)`, `(Greatest
  Hits)`, `(Platinum Edition)`, `(Best Price)`, `(Players Choice)`
  re-releases). A DAT whose author line names its site (`Jackal |
  redump.org`) has that site as its project.
- ROMs: **names read by the naming conventions** (`rom::naming`). One reader
  of game names for the filter, the one-game choice and the name fields,
  for the three public conventions (full names, dated names, short codes)
  and their variations: every tag, every part between commas, every word.
  Fixes from the user's test: "never demos" left `(Auto Demo)`, `(Trade
  Demo)`, `(Kiosk)`, `(Taikenban)`, `(Trial)`… in (only a tag starting with
  "demo" counted); the same held for beta (`alpha`, `pre-release`,
  `preview` in dated names), proto (`Possible Proto`), pirate (`Bootleg`,
  `[p]`), unlicensed. Re-releases by whole words (`mini` no longer matches
  inside other words). Regions in short codes (`(U)`, `(JUE)`) and dated
  codes (`(EU-US)`) come out as the full names; `UK` and `United Kingdom`
  are one region. New kinds: promotional, hack/trainer/modified (`[h]`,
  `[t]`, `[f]`, `[cr]`, `(… Hack)`), fan translation (`[T+Bra]` brings
  Portuguese). New criterion: main dump before `(Alt)`/`[a]`; `[!]` counts
  as verified; versions also as `REV01`, `V1.1`, `PRG1` and the dated
  names' version after the title. The 1G1R window shows only the kinds the
  DAT's names have, each with how many games and an example.
- ROMs, second round of the user's test:
  - "System" and "Folders by system" (front-end folder models, `{folder}`,
    `--system`, `--frontend`) are gone: one DAT is in use at a time.
  - Regions start with World, the English-speaking countries, then Brazil
    and Portugal, then the Spanish-speaking ones.
  - **Scan checks integrity**: "Read everything again and check integrity"
    (`rom scan --fresh`) compares each file with its earlier reading and
    reports silent damage (warning chip, a section under "Other", the text
    report). The separate Verify window and `rom verify` are gone.
  - **Rebuild sets** only shows for a DAT where games of several files are
    common (at least 1 in 100); "sets share files" now needs that too (a
    console clone with its parent's very file is a copy, not a shared set).
  - The Utilities menu has the multi-disc playlists again.
  - The DAT library window did not open when a DAT was in the library
    twice (on a line of its own and through a folder line): the library
    keeps each DAT once, and a rule's DAT inside a folder already there is
    not added again.
  - **Pack each game** takes a format (zip, zip with Zstandard, 7z, a folder
    per game): loose games are packed and the identified archives in
    another format are converted after renaming (originals to `_replaced`,
    undo in the History). The "Convert archives" window is gone from the
    card (`rom convert` stays on the command line).
  - **Patches**: one ROM, one or more patches applied one after the other in
    the order of the list into one copy; a UPS/BPS patch for another file
    stops it before anything is written (`rom patch ROM --patch A --patch B`).
  - **CHD**: discs to CHD and back take folders (each `.cue`/`.gdi`/`.toc`/
    `.ccd`/`.iso` found by itself, `.bin` with its sheet), a CHD goes back
    beside itself by default, and "move the originals out of the way"
    (`--put-away`) sends the sources to `_replaced` in the same History
    entry.

- ROMs, after the first real test of the new card:
  - Moving or copying with **1G1R** sent every recognised version; the
    versions outside the choice now stay where they are (marked "outside
    1G1R", sent only on a click), and the question before moving counts
    them.
  - **Names inside the archives** are fixed when the files are renamed
    (a stage after the renames, with its progress; the originals go to
    `_replaced`, undo in the History). The card's button for it went away.
    Rebuilding sets now says its progress while the sets are written.
  - The **list** shows each file's state as an icon with its words in the
    tip (complete, incomplete, leftovers, better version in the DAT,
    outside 1G1R, repeated, unknown), and the games of the DAT of which no
    file was found as faded rows, like missing episodes.
  - The text report ends with the **missing games**, one per line; its
    "Other" tab no longer repeats the copies already under "Repeated".
  - The 1G1R window: named "one ROM per game"; regions start in the order
    a Western reader expects (World, USA and the English-speaking
    countries, Portuguese-speaking, then Spanish-speaking ones, Europe, Japan, the
    rest of Asia); regions, languages and criteria are dragged into order;
    the choice is kept per DAT (system, project and kind: a newer version
    of the DAT keeps it), with "save as default" and "use the default".
  - The filter field says what it does ("use only the DAT's games that
    have these terms"); the list fields are taller and not resized by
    hand. "System" and "Folders by system" only show for a rule that
    already uses them (one DAT at a time made them useless).
- ROMs: a **DAT library** and **one DAT in use**. DATs (files or folders)
  go into the library once; the Game card uses one at a time, found by
  content: the files of the list are read (an archive's CRC-32 without
  unpacking, loose files hashed with the cache) and each DAT counts those
  it knows. One DAT that knows them is taken by itself (green); several of
  one system ask for a choice (amber); files of several systems say so;
  nothing is changed behind the person's back. The rest of the card is off
  until a DAT is in use. The library window lists the DATs that know the
  list first, with system, project, date, parent/clone and "sets share
  files", and points out two DATs of one system and the newest one. Rules
  from before with several DATs put them in the library. Making a DAT and
  comparing two DATs moved into the library; CHD images, patches and
  converting archives went to a Utilities menu that works without a DAT.
- ROMs: **one game per family (1G1R)** made right, only for DATs with
  parent/clone. Regions are read from the DAT (alphabetical; take out,
  order), languages are optional (a name without a language tag takes the
  language of a region that has one: USA English, Japan Japanese; an
  explicit tag wins), each kind of version is taken, taken only if nothing
  else, or never, and versions are compared criterion by criterion in an
  order the person can change (good dump, official, region, language,
  revision, original release, verified, parent, then the DAT's order). The
  choice looks at what is owned: the best owned version stays, marked when
  the DAT has a better one ("can be better", in the list and the report);
  other versions are outside the choice but still known; families are
  counted once; the DAT of what is missing asks only for chosen games. The
  old `single`/`prefer:` filter lines become the new choice.
- ROMs: the **Game card and its windows reorganised**. The card follows the
  order of the work, like the other cards: Name, Folders (what applies when
  sending to another folder, the front-end model with it), DATs, Filters
  (the reading options folded below them, open when one is set),
  Identification (Scan, the report and the fixing of names inside archives,
  that last button only when there is something to fix) and Tools in three
  groups (with the files of the list, with the files of a folder, with
  DATs). Making a DAT, comparing two DATs and checking integrity left their
  options and results out of the card for windows of their own; the DAT of
  what is missing moved to the report, with the other exports. Every ROM
  window now shares one frame (what it does on top, Close and its action at
  the foot, progress with Stop while it works), labelled pickers (the patch
  window had two unlabelled "Choose folder" buttons) and verbs on the
  buttons instead of "Run". Fixed on the way: a plan shown stayed after its
  options changed (Build ran the old plan); a plan or result of one window
  showed in the next one opened; Esc closed only the report, and the list's
  shortcuts (Ctrl+Enter renames) worked behind the other ROM windows; the
  progress said "Scanning" while making CHDs or sets; the conversion
  window defaulted to Zstandard zips while the rebuild defaulted to plain
  zips (both plain zip now); the patch window's text left out PPF and
  xdelta. The manual's section follows the card.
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

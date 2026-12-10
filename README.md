<p align="center">
  <img src="src-tauri/icons/128x128.png" width="96" height="96" alt="Renome icon">
</p>

<h1 align="center">Renome</h1>

<p align="center">
  Organize your photos, movies, TV shows, music, books, comics and games:
  the right names, tidy folders, details and covers from the best
  catalogues, subtitles, conversions and duplicate copies found.<br>
  You see everything before anything changes, and you can undo it
  afterwards.<br>
  Free and open source, for Linux, Windows and macOS.
</p>

<p align="center">
  <b>English</b> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.es.md">Español</a>
</p>

<p align="center">
  <a href="https://github.com/rafaellgc/Renome/releases/latest"><b>Download</b></a> ·
  <a href="#features">Features</a> ·
  <a href="#screenshots">Screenshots</a>
</p>

![Renome tidying file names: underscores become spaces, extra spaces go and each word gets a capital letter, with the changes highlighted](docs/screenshots/en/main.png)

## How it works

1. **Add your files**: drag files or folders into the window.
2. **Choose the rules**: there are rules for each kind of file (Photo,
   Movie, TV show, Subtitle, Music, Book, Comic and Game), which read the
   details from the file itself or look them up in catalogues, and rules for
   the name's text (replace text, number, rearrange parts…). Rules stack:
   each one works on the result of the one above it.
3. **Check the preview**: the new names and folders appear as you adjust
   the rules, with the changes highlighted. When a lookup is in doubt, you
   choose; problems, such as two files ending up with the same name, are
   flagged before anything happens.
4. **Apply**: besides renaming and moving, Renome does what you turned on
   in the rules' options, such as saving covers and `.nfo` files,
   downloading subtitles, writing tags and converting formats. Nothing is
   ever overwritten, and everything can be undone from the History, even
   after closing the app.

The built-in manual (F1) explains every rule with examples.

## Features

### Rules for the name

- **Replace text** and **Regular expression**.
- **Rearrange parts**: `Show - Title - S01E01` → `Show - S01E01 - Title`.
- **Names from a list**: each line of a text becomes a file's name, in the
  order of the table.
- **Upper / lower case**.
- **Insert** text, a date (including the date a photo was taken, read from
  EXIF) or the folder name.
- **Number**, optionally restarting the count in each folder.
- **Remove characters**, **Remove range**, **Character at position** and
  **Extension**.
- **Convert characters**: fixes broken accents (`CafÃ©` → `Café`), turns
  Cyrillic and Greek into Latin letters, splits words run together
  (`MyTripHome` → `My Trip Home`) and makes web-safe names.
- Renames folders too, even together with the files inside them.
- Movie, TV show, book and comic lookups read the name as the rules above
  them leave it, so a "Replace text" can fix an abbreviation before the
  lookup.

### Preview and list

- The preview highlights what is removed and added in each name.
- Any new name can be edited by hand right in the preview (double-click or
  F2).
- List filter: only the visible files are renamed. Besides names, it takes
  sizes (`>40MB`), dates (`=2024`, `<7d`) and folders (`folder:"Season 2"`).
- Sort by new name (default) or by any column.
- Export the list (current name, new name, folder, status) to CSV, to check
  a big batch in a spreadsheet.
- Rule sets saved as JSON.
- Works from the keyboard: Ctrl+Enter renames, Ctrl+Z undoes the last
  change to the list, the arrows move through the list, F2 edits a name and
  F1 opens the manual.

### Safety

- Conflicts are caught before renaming: duplicate names, existing files,
  invalid names and characters Windows does not accept.
- Two-phase renaming: swaps between files (a↔b) work and no file is ever
  overwritten. If the program or the computer stops halfway through a
  rename or an undo, the next start puts every file back under a real name.
- Persistent History with **undo**, even after closing the app.

### Duplicates

- Finds files with identical content in the list, even with different
  names, and shows them grouped.
- Finds the same movie, episode, comic or book in several files (a movie in
  4K and 1080p, an issue as CBR and CBZ, a book as EPUB and PDF) and marks
  the one worth keeping.
- Finds pictures that look alike (the same photo resized, recompressed or
  lightly edited, and shots taken one after another) and shows them
  grouped.
- Pictures in either kind of group can be compared side by side (size,
  pixels, date taken, with the largest pointed out), and the ones you mark
  go to the Trash only when you confirm.

### Photos

- Names photos, raw files, edits and phone videos by when they were taken
  (from the date stored in the file or, failing that, the one in its name),
  offline.
- Uses keys such as year, month, camera, size and the city, state and
  country where the photo was taken. The place comes from the GPS of photos
  and phone videos, looked up in a list of the world's places (GeoNames)
  kept inside the app; nothing is sent anywhere.
- Can sort photos into `Year/Year-Month` folders.
- A photo's files (JPEG, raw, `.xmp` and the Live Photo video) stay
  together, and shots taken in the same second are numbered.
- Can set each file's date to when it was taken (undone with the rename).
  Nothing is written inside the files.

### Movies and TV shows

- **Movies**: names files from TMDB (`Title (Year) [tmdbid-12345]`, the
  format Jellyfin recognizes). Picks the movie automatically when sure and
  lets you choose when not.
- Optionally saves the `.nfo` and poster next to each movie, for Jellyfin,
  Kodi and Emby.
- **TV shows**: names episodes from TMDB (`Show (Year) - S01E02 - Title`).
  Reads the episode number in many forms (`S01E02`, `1x02`, `T1 E2`,
  `Season 1 Episode 2`, absolute numbering) and checks it against the title
  in the name; when they disagree, you decide.
- A folder mixing several shows is looked up show by show.
- Optionally organizes episodes into `Show (Year) [tmdbid-…]/Season 01` and
  saves `tvshow.nfo`, one `.nfo` per episode and the images, for Jellyfin,
  Kodi and Emby.
- Aired episodes missing from the seasons you have show up as faded rows
  and can be exported to CSV.
- Anime can be looked up on AniList instead, with no key, its seasons
  joined into one show.
- When moving to a library folder, a file the lookup did not identify stays
  where it is until you decide.
- **Details inside the video**: writes what the `.nfo` holds (title,
  original title, date, synopsis, genres, age rating, score, cast with
  characters, directors, writers, studios, collection, trailer, show,
  season, episode, poster and background) inside MKV and MP4 videos, in
  seconds and without rewriting the video.
- Before that, can remove the junk that came with the file (sites' titles,
  comments, old covers) and name the audio and subtitle tracks by language
  (`Português (Brasil)`, `English – SDH`), telling apart two dubs or two
  subtitles in the same language.
- Undo restores the file byte for byte.

### Subtitles

- Downloads subtitles for movies and episodes in the languages you choose,
  from OpenSubtitles.com, SubDL and SubSource (with your own free keys),
  preferring those made for that very file.
- Converts ASS/SSA, VTT, SUB and SMI to SRT and rewrites subtitles in old
  encodings as UTF-8.
- Removes ads, credits and hearing-impaired marks.
- Delays or advances subtitles and fixes the drift caused by different
  frame rates.
- Takes the text subtitles out of MKV videos into files beside them.
- All offline, and undone with the rename.

### Music

- Names songs from their tags (`01 - Title`, artist, album, year, disc…;
  on compilations, the artist too) and optionally organizes them into
  `Artist/Album (Year)` folders, taking covers, lyrics and bonus tracks
  along.
- Optionally identifies each album on MusicBrainz (by track count and
  lengths, letting you choose the edition when unsure) to fix titles and
  names, and saves the album's cover.
- Songs without tags, and albums the search cannot find, are identified by
  their sound (AcoustID).
- Can write a `.m3u8` playlist for each album, and the release's tags and
  cover into the songs themselves (undoable).

### Books and audiobooks

- Names EPUB, MOBI, AZW3, PDF, FB2 and DjVu files from Open Library
  (`Author - Title (Year)`), using the ISBN, title and author stored in the
  file or found in its name.
- ISBNs Open Library does not know are looked up on Google Books (with your
  own free key) and BrasilAPI (Brazilian editions). Google Books also fills
  in and widens the title search.
- Picks the book automatically when sure and lets you choose when not.
- Optionally organizes books into `Author/Title` folders and saves
  `cover.jpg` and a `metadata.opf` (read by Audiobookshelf and e-book
  managers).
- Can write the details inside EPUB, AZW3, MOBI and FB2 books, bring EPUB 2
  books up to EPUB 3 and shrink their large pictures, all undone like any
  rename.
- **Audiobooks** (in the book rule): the files of a folder (with its `CD1`,
  `CD2`… subfolders) or an `.m4b` are one book, looked up once by their tags
  and folder name. They are named with part numbers and narrator and sorted
  into `Author/Title` with their cover, the way Audiobookshelf, Jellyfin and
  Plex read them.

### Book conversion

- After renaming, turns EPUB, MOBI/AZW3, PDF, FB2/FBZ, Word (DOCX),
  LibreOffice (ODT), text and HTML files into EPUB, Kobo KEPUB, AZW3
  (Kindle), FB2, PDF, Word (DOCX), LibreOffice (ODT), Markdown or plain
  text, with the details found or typed in.
- Headings, emphasis, lists, tables, footnotes (linked both ways), pictures
  and the cover go along.
- PDFs are rebuilt into flowing text: columns, repeated headers and page
  numbers, broken words, paragraphs split across pages, and bookmarks
  turned into chapters. Scanned PDFs become fixed-page books.
- PDF output uses the system's web view (Linux only, for now).
- The original stays beside the new file or goes to the Trash; undo puts it
  back.
- Books locked by DRM are never converted, and the lock is never broken.
- Written from scratch, with no converter or new library added.

### Comics

- Names CBZ, CBR, CB7, CBT, PDF, EPUB and MOBI/AZW3 files by series and
  number (`Series #012 (2019)`, or `Series v03` for manga volumes), from
  the `ComicInfo.xml` inside the file or from its name (issue numbers,
  volumes, tomes, chapters and years, ignoring release notes), offline.
- Optionally looks the series up on the Grand Comics Database (editions
  from many countries; a free account, signed in for the session only),
  Metron (with your own token; also finds the exact issue by the barcode
  stored in the file or printed on its cover), Comic Vine (with your own
  key) or, for manga, MangaDex, AniList and MangaUpdates (no account). The
  file's cover is shown beside each catalogue's cover to help you choose.
- Organizes series folders, with ready-made templates for Komga and Kavita.
- Issues missing from your series show up as faded rows and can be
  exported to CSV.
- Optionally writes the details into each CBZ's `ComicInfo.xml`, leaving
  the pages untouched.
- Converts to CBZ: CBR (RAR), CB7, CBT and PDF files (pictures taken out as
  they are; other pages drawn), EPUB and Kindle (MOBI/AZW3) comics whose
  pages are all pictures, and folders of pictures. The original can be kept
  or deleted, and everything is undone like any rename.
- The CBZ can be lossless (optionally renumbering pages 001…N, flattening
  folders and dropping junk files) or reduced (pages shrunk to the size and
  quality you choose, as JPEG, WebP or AVIF).
- RAR files are read with libarchive, built into the app. With your own
  WinRAR (Windows) or command-line `rar` (Linux, macOS), the details are
  written into CBR files too, and a renumbered or reduced CBR can stay a
  CBR; undo gives the old file back byte for byte. Renome does not come
  with a RAR program.

### Comics for e-readers

- Makes comics into fixed-page books for e-readers: AZW3 for Kindle, EPUB,
  Kobo KEPUB, a fitted CBZ (KOReader) or PDF (reMarkable, Kindle Scribe).
- Fits pages to the screens of 127 Boox, Kindle, Kobo, Nook, PocketBook,
  reMarkable, Supernote, tolino and Xteink readers, to tablets, phones or
  any size, offering only the formats each reader opens (all of them, with
  KOReader or an app).
- Can cut empty margins and page numbers, split or rotate double pages,
  narrow a wraparound cover to its front, cut webtoon strips between panels
  and enlarge small scans.
- For e-ink screens, can stretch the tones, keep only the 16 greys they
  show and soften halftone dots on colour screens.
- Joins a series' issues into one volume with a table of contents and
  splits large books into parts. Manga reads right to left.

### Games (ROMs and disc images)

- Identifies games by their content, not their names, against the DAT
  files of the preservation projects (No-Intro, Redump, MAME, FinalBurn
  Neo…), loose or inside zip, 7z and RAR, even when a ROM has a header, is
  trimmed or has its bytes swapped. Then names them as the DAT does.
- Archives with missing or unknown files are never renamed as they are. A
  game packed together with junk is rewritten without it, and the original
  is kept for the undo.
- A report by state (complete, incomplete, missing) and a list of missing
  games.
- Game selection by kind, language and region, with one game per family
  for parent/clone DATs, and folder patterns.
- **Tools**:
  - rebuild sets (split, merged, non-merged, standalone) as zip, Zstandard
    zip, 7z, folders or loose files, optionally with links instead of
    copies and a quarantine for what was not used;
  - convert a collection between archive kinds and fix the names inside
    archives;
  - CHD images: create, verify, extract and recompress, with MAME's chdman
    built in;
  - patches (IPS, UPS, BPS, PPF, xdelta) applied to copies, with header
    checksums put right, also on ROMs inside a zip, 7z or rar (rar through
    your own WinRAR/rar, when there is one; else the copy is a zip);
  - adjust ROMs: trim, untrim, N64 byte order and headers;
  - make a DAT from your files or of what is missing, and compare two DATs;
  - `.m3u` playlists for games on several discs.
- No DAT is shipped; the manual says where to get them.

### Media servers

- Tells Jellyfin, Emby or Plex servers to look again at the library folders
  where files were renamed, moved or put back. It is optional: folders are
  read from the server and paired with this computer's, also for servers in
  a container, and only the request and the folder paths are sent.

### Interface

- In English, Portuguese and Spanish, with a light, dark or system theme.

## Screenshots

| | |
|---|---|
| ![A TV show's episodes named from TMDB into show and season folders, with the missing episodes as faded rows](docs/screenshots/en/tv-missing.png) | ![Choosing between movies with the same title, with posters](docs/screenshots/en/movies.png) |
| TV shows: episodes named and sorted into `Show (Year)/Season 01`, with missing ones shown | Movies: when several have the same title, you choose |
| ![Subtitles found per language for a movie, the best of each already chosen](docs/screenshots/en/subtitles.png) | ![Songs named and sorted into artist and album folders from their tags](docs/screenshots/en/music.png) |
| Subtitles: the best per language, from OpenSubtitles, SubDL and SubSource | Music: names and `Artist/Album (Year)` folders from the tags |
| ![Messy comic file names turned into series and number, in series folders, dark theme](docs/screenshots/en/comics.png) | ![Comics made into Kindle books, with the reader chosen from a list of models](docs/screenshots/en/comic-ebook.png) |
| Comics: series, number and series folders, offline (dark theme) | Comics into e-books, fitted to the screens of 127 readers |
| ![Phone photos named by the date in their names and sorted into year and month folders](docs/screenshots/en/photos.png) | ![The + Rule menu, with rules by kind of file and rules for the name's text](docs/screenshots/en/rules-menu.png) |
| Photos: named by when they were taken, in `Year/Year-Month` folders | Rules by kind of file, and for the name's text |
| ![Built-in manual](docs/screenshots/en/help.png) | ![About window, with the data sources](docs/screenshots/en/about.png) |
| Built-in manual, in English, Portuguese and Spanish | About window, with the data sources |
| ![Game files named by a DAT, recognised by their content, with the games the DAT lists that are missing as faded rows](docs/screenshots/en/games.png) | ![Movies named from TMDB, with title, year and TMDB id](docs/screenshots/en/movies-list.png) |
| Games: ROMs named by a DAT, by their content, with the missing ones shown | Movies: title, year and TMDB id, ready for Jellyfin, Plex and Kodi |

All names in the screenshots are made up.

The functional specification is in [SPEC.md](SPEC.md).

## Download

Installers are attached to each [release](https://github.com/rafaellgc/Renome/releases):

| System | Files |
|---|---|
| Linux | `.AppImage` (any distro), `.flatpak`, `.deb`, `.rpm` |
| Windows | `-setup.exe` or `.msi` |
| macOS | `.dmg` (Intel and Apple Silicon; macOS 11 Big Sur or newer, with Safari 16.4 or newer) |

The installers are not signed, so Windows (SmartScreen) and macOS
(Gatekeeper) show a warning the first time. On macOS, right-click the app
and choose *Open*.

The Flatpak is not on Flathub but has its own repository, so updates arrive
through `flatpak update` or the software center:

```
flatpak install --user https://rafaellgc.github.io/Renome/io.github.rafaellgc.Renome.flatpakref
```

The downloaded `.flatpak` file (double-click, or `flatpak install --user
Renome_<version>_x86_64.flatpak`) also takes updates from that repository.
The GNOME runtime it needs comes from Flathub.

The AppImage, Windows and macOS versions look for a new release when they
open (an option) and can download and install it themselves; each update is
checked against the project's signature before it is installed. The `.deb`
and `.rpm` packages only point to the release page.

## Command line

Everything the window does is also in `renome-cli`, a second program
included in every package. It shares the window's rules, lookups, options,
keys, saved sets and History (a rename made in the terminal can be undone
in the window):

```sh
renome-cli preview ~/Videos/Shows -r series            # look first, nothing changes
renome-cli apply ~/Music/new -r music --yes            # tags, covers and playlists as in the window
renome-cli apply . -r 'replace:find=_,replace= ' -r case
renome-cli apply ~/Books --set "My library" --choose auto --json
renome-cli rom scan --dat ~/DATs ~/Games/GBA           # which games you have, by hash
renome-cli rom scan ~/Games/GBA                        # the DAT picked from the library, as in the window
renome-cli rom rebuild --dat ~/DATs ~/Games --to ~/Sets --format 7z
renome-cli undo
renome-cli rules number                                # a rule's options and defaults
renome-cli manual cli                                  # the manual's chapter, in the terminal
```

The command is `renome-cli` with the `.deb` and `.rpm` packages (with man
pages and bash, zsh and fish completions), `./Renome.AppImage cli …` with
the AppImage, `flatpak run --command=renome-cli io.github.rafaellgc.Renome …`
with the Flatpak, `renome-cli.exe` in the Windows install folder and
`Renome.app/Contents/MacOS/renome-cli` on macOS.

When a lookup is in doubt, the program asks in the terminal
(`--choose ask|auto|skip`, `--pick PATH=ID`). `--json` and the exit codes
(0 done, 1 failed, 2 doubts or conflicts left, 3 wrong use, 130 stopped)
are for scripts. Messages follow `--lang pt|en|es`; command and option
names are in English. See [SPEC.md §8](SPEC.md) and the manual's "Command
line" chapter.

The window's program also takes paths, which go into its initial list:

```sh
renome ~/Pictures/trip file1.txt file2.txt
```

## Code layout

```
crates/renome-core/      pure Rust core (rules, preview, apply, history, ROMs, conversions) + tests
crates/renome-archive/   RAR reading with a built-in copy of libarchive
crates/renome-services/  what the window and the command line share: catalogues, keys, cache, after-rename steps
crates/renome-cli/       the command line (renome-cli) + integration tests
src-tauri/               Tauri app: commands that expose the core to the UI
src/                     SvelteKit UI (SPA)
```

## Development

The core builds and runs its tests anywhere:

```sh
cargo test -p renome-core
```

The app needs Node 22 and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```sh
npm install
npm run tauri dev      # development mode
npm run tauri build    # installers in target/release/bundle/
```

On immutable distros (Fedora Silverblue, Bazzite…), build inside a
distrobox:

```sh
distrobox create --name renome-dev --image registry.fedoraproject.org/fedora-toolbox:44
distrobox enter renome-dev -- sudo dnf install -y webkit2gtk4.1-devel openssl-devel \
  libappindicator-gtk3-devel librsvg2-devel libxdo-devel gcc gcc-c++ nodejs npm rpm-build
distrobox enter renome-dev
```

## Builds and releases

`.github/workflows/build.yml` builds for all three systems on GitHub:

- on every push to `main`, the installers are under
  *Actions → run → Artifacts*;
- pushing a tag (`git tag v0.2.0 && git push --tags`) creates a draft
  *Release* with all of them attached, plus a Flatpak bundle built from
  `flatpak/io.github.rafaellgc.Renome.yml` (also made when the workflow is
  run by hand). The tag also refreshes the signed Flatpak repository on the
  `gh-pages` branch (`flatpak/publish-repo.sh`), signed with the GPG key in
  the `FLATPAK_GPG_KEY` secret;
- the installers' updates are signed with the key in the
  `TAURI_SIGNING_PRIVATE_KEY` secret (password in
  `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`), and the release gets a
  `latest.json` that the programs read. A local `npm run tauri build` needs
  the same two variables, or `-- --no-bundle`.

## Credits

Created by Rafael Luciano Gonçalves Correia and developed with the help of
Claude (Anthropic).

Renome is and will stay free. If it helps you and you would like to give
something back, you can [leave a tip on Ko-fi](https://ko-fi.com/rafaellgc).

## License

[MIT](LICENSE). The licenses of the open source components built into the
app are listed in its Licenses tab (Help → Licenses), generated at build
time.

<p align="center">
  <img src="src-tauri/icons/128x128.png" width="96" height="96" alt="Renome icon">
</p>

<h1 align="center">Renome</h1>

<p align="center">
  Rename hundreds of files at once, see every new name before anything
  changes, and undo it all if you change your mind.<br>
  Free and open source, for Linux, Windows and macOS.
</p>

<p align="center">
  <a href="https://github.com/rafaellgc/Renome/releases/latest"><b>Download</b></a> ·
  <a href="#features">Features</a> ·
  <a href="#screenshots">Screenshots</a>
</p>

![Renome cleaning up episode names: dots become spaces, the release tags are removed and the parts are rearranged, with what changes highlighted](docs/screenshots/main.png)

## How it works

1. **Add your files**: drag files or folders into the window.
2. **Stack a few rules**: replace text, number, insert the date a photo was
   taken, rearrange parts of the name… Each rule works on the result of the
   one above it.
3. **Check the preview**: the new names update as you type, with what changes
   highlighted. Problems such as two files ending up with the same name are
   flagged before anything happens.
4. **Rename**: nothing is ever overwritten, and every rename can be undone
   from the History, even after closing the app.

A built-in manual (F1) explains every rule with examples.

## Features

- Rules: replace text, regular expression, rearrange parts
  (`Show - Title - S01E01` → `Show - S01E01 - Title`), upper/lower case,
  insert text, date (including the date a photo was taken, from EXIF) or
  folder name, numbering (optionally restarting in each folder), remove
  characters, remove range, character at position, extension.
- Renames folders too, even together with the files inside them.
- The preview highlights what is removed and added in each name.
- Finds files with identical content in the list (even with different
  names) and shows them grouped.
- Finds the same movie, episode, comic or book in several files (a film
  in 4K and 1080p, an issue as CBR and CBZ, a book as EPUB and PDF) and
  marks the one worth keeping.
- Finds pictures that look alike (the same photo resized, recompressed or
  lightly edited, and shots taken one after another) and shows them
  grouped. Pictures in either kind of group can be compared side by side
  (size, pixels, date taken; the largest is pointed out), and the ones
  you mark go to the Trash only when you confirm.
- Photos: names photos, raw files, edits and phone videos by when they
  were taken (from the date inside the file, else the one in its name),
  offline, with keys such as year, month, camera, size and the city, state
  and country where they were taken (from the GPS of photos and phone videos, looked up in a
  list of the world's places kept inside the app, GeoNames; nothing is
  sent anywhere), and optionally sorts them into `Year/Year-Month` folders. A photo's files (JPEG, raw,
  `.xmp`, Live Photo video) stay together; shots from the same second are
  numbered. Can also set each file's date to when it was taken (undone
  with the rename). Nothing is written inside the files.
- Subtitles: converts ASS/SSA, VTT, SUB and SMI to SRT, rewrites old
  encodings as UTF-8, removes ads and credits and hearing-impaired marks,
  delays or advances them and fixes frame-rate drift, and takes the text
  subtitles out of MKV videos into files beside them. Offline; undone with
  the rename.
- Movies: names files from TMDB (`Title (Year) [tmdbid-12345]`, the format
  Jellyfin recognizes), picking the movie automatically when sure and
  letting you choose when not; optionally saves `.nfo` and poster next
  to each movie for Jellyfin, Kodi and Emby, and downloads subtitles in
  the languages you choose from OpenSubtitles.com, SubDL and SubSource
  (your own free keys), preferring those made for that very file. When
  moving to a library folder, a file the lookup did not identify stays
  where it is until you say so (TV shows too).
- Movies and TV shows: can write what the `.nfo` holds (title, original
  title, date, synopsis, genres, age rating, score, cast with characters,
  directors, writers, studios, collection, trailer, show, season,
  episode, poster and background) inside MKV and MP4 videos, in seconds
  and without rewriting the video; can first remove the junk that came
  with the file (sites' titles, comments, old covers) and name the audio
  and subtitle tracks by language (`Português (Brasil)`, `English – SDH`),
  telling apart two dubs or subtitles of the same language; undo
  restores the file byte for byte.
- TV shows: names episodes from TMDB (`Show (Year) - S01E02 - Title`),
  reading the number in many forms (`S01E02`, `1x02`, `T1 E2`,
  `Season 1 Episode 2`, absolute numbering) and checking it against the
  title in the name; when they disagree, you choose. A folder mixing
  several shows is looked up show by show. Optionally organizes
  them into `Show (Year) [tmdbid-…]/Season 01` and saves `tvshow.nfo`,
  episode `.nfo` files and images for Jellyfin, Kodi and Emby, and
  downloads each episode's subtitles like the movies'. Aired
  episodes missing from the seasons you have show up as faded rows, and
  can be exported to a CSV file. Anime can be looked up on AniList
  instead, with no key, its seasons joined into one show.
- Music: names songs from their tags (`01 - Title`, artist, album, year,
  disc…; the artist too on compilations), optionally organizing them
  into `Artist/Album (Year)` folders, with covers, lyrics and bonus
  tracks going along. Optionally identifies each album
  on MusicBrainz (by track count and lengths, choosing the edition when
  unsure) to fix titles and names, and saves the album's cover. Songs
  without tags, and albums the search cannot find, are identified by
  their sound (AcoustID). Can also write a `.m3u8` playlist for each
  album, and the release's tags and cover into the songs themselves
  (undoable).
- Books: names EPUB, MOBI, AZW3, PDF, FB2 and DjVu files from Open Library
  (`Author - Title (Year)`), using the ISBN, title and author stored in
  the file or its name; ISBNs Open Library does not know are looked up on
  Google Books (with your own free key) and BrasilAPI (Brazilian
  editions), and Google Books also fills in and widens the title search. Picks the book automatically when sure
  and lets you choose when not; optionally organizes them into
  `Author/Title` folders and saves `cover.jpg` and a `metadata.opf`
  (read by Audiobookshelf and e-book managers), and can write the details
  inside EPUB, AZW3, MOBI and FB2 books, bring EPUB 2 books to EPUB 3 and
  shrink their large pictures (all undone like any rename).
- Audiobooks (in the book rule): the files of a folder (and its `CD1`,
  `CD2` folders) or an `.m4b` are one book, looked up once by their tags
  and folder name, named with part numbers and narrator, and sorted into
  `Author/Title` with their cover, as Audiobookshelf, Jellyfin and Plex
  read them.
- Book conversion: turns EPUB, MOBI/AZW3, PDF, FB2/FBZ, Word (DOCX),
  LibreOffice (ODT), text and HTML files into EPUB, Kobo KEPUB, AZW3
  (Kindle), FB2, PDF, Word (DOCX), LibreOffice (ODT), Markdown or plain
  text after renaming, with the details found or typed in; headings,
  emphasis, lists, tables, footnotes (linked both ways), pictures and the
  cover go along. PDFs are rebuilt into flowing text (columns, repeated
  headers and page numbers, broken words, paragraphs across pages,
  bookmarks as chapters); scanned PDFs become fixed-page books. Printing
  to PDF uses the system's web view (Linux for now). The original stays
  beside or goes to the trash; undo puts it back. Books locked by DRM are
  never converted, and the lock is never opened. Written from scratch,
  with no converter or new library added.
- Comics: names CBZ, CBR, CB7, CBT, PDF, EPUB and MOBI/AZW3 files by series and
  number (`Series #012 (2019)`, `Series v03` for manga volumes), from the
  `ComicInfo.xml` inside the file or from its name (issue numbers,
  volumes, tomes, chapters, years; release notes ignored), offline.
  Optionally looks the series up on the Grand Comics Database (editions
  from many countries; a free account, signed in for the session only),
  Metron (your own token; also finds the exact issue by the barcode
  recorded in the file or printed on its covers), Comic Vine (your own
  key), or MangaDex, AniList and MangaUpdates (manga, no account), showing the
  file's cover beside each catalogue's cover to choose by, and organizes
  series folders (with ready-made templates for Komga and Kavita). Issues
  missing from your series show up as faded rows, and can be exported to
  a CSV file. Optionally writes the details into each CBZ's
  `ComicInfo.xml`, pages untouched, and converts CBR (RAR), CB7, CBT and
  PDF files to CBZ (pictures taken out as they are; other pages drawn),
  as well as EPUB and Kindle (MOBI/AZW3) comics whose pages are all
  pictures, and folders of pictures, keeping or deleting the original (undone like any
  rename). The CBZ can be lossless (pages can be renumbered 001…N, folders
  flattened and junk files dropped) or reduced (pages shrunk to a size and
  quality you choose, as JPEG, WebP or AVIF). RAR files are read with
  libarchive, built into the app.
  Can also make comics into fixed-page books for readers — Kindle AZW3,
  EPUB, Kobo KEPUB, a fitted CBZ (KOReader) or PDF (reMarkable, Kindle
  Scribe) — fit to the screens of 127 Boox, Kindle, Kobo, Nook,
  PocketBook, reMarkable, Supernote, tolino and Xteink readers, tablets,
  phones or any size, offering only the formats each reader opens (all,
  with KOReader or an app): cutting empty margins and page numbers, splitting or turning
  double pages, narrowing a wraparound cover to its front, cutting
  webtoon strips between panels, enlarging small scans, stretching the
  tones for ink screens, keeping only the 16 greys they show, softening
  halftone dots on colour ink screens, joining a series' issues into one
  volume with a table of contents, and making large books in parts;
  manga right to left.
- Games (ROMs and disc images): identifies games by their content, not
  their names, against the DAT files of the preservation projects
  (No-Intro, Redump, MAME, FinalBurn Neo…), loose or inside zip, 7z and
  RAR, also when a ROM has a header, is trimmed or has its bytes swapped,
  and names them as the DAT does. Archives with missing or unknown files
  are never renamed as they are; a game packed with junk is rewritten
  without it, the original kept for the undo. A report by state (complete,
  incomplete, missing) and a list of missing games; game selection by
  kind, language and region, with one game per family for parent/clone
  DATs; folder patterns. Tools: rebuild sets (split, merged, non-merged,
  standalone; zip, Zstandard zip, 7z, folders or loose files, links
  instead of copies, a quarantine for what was not used), convert a
  collection between archive kinds, fix the names inside archives, CHD
  images (create, verify, extract, recompress, with MAME's chdman built
  in), patches (IPS, UPS, BPS, PPF, xdelta) on copies with header
  checksums put right, adjust ROMs (trim, untrim, N64 byte order, headers),
  make a DAT from your files or of what is missing, compare two DATs, and
  `.m3u` playlists for games on several discs. No DAT is shipped; the
  manual says where to get them.
- Movie, TV show, book and comic lookups read the name as the rules above
  them leave it, so a "Replace text" can fix an abbreviation first.
- Edit any new name by hand right in the preview (double-click or F2).
- List filter: only the visible files are renamed. Besides names, it takes
  sizes (`>40MB`), dates (`=2024`, `<7d`) and folders (`folder:"Season 2"`).
- Sort by new name (default) or by any column.
- Conflicts are caught before renaming (duplicate names, existing files,
  invalid names, characters Windows does not accept).
- Safe two-phase renaming: swaps (a↔b) work and files are never overwritten.
  If the program or the computer stops halfway through a rename or an
  undo, the next start puts every file back under a real name.
- Persistent history with **undo**, even after closing the app.
- Tells Jellyfin, Emby or Plex servers to look again at the library folders
  where files were renamed, moved or put back (optional; folders read from
  the server and paired with this computer's, also for servers in a
  container; only the request and the folder paths are sent).
- Export the list (current name, new name, folder, status) to CSV, to
  check a big batch in a spreadsheet.
- Rule presets saved as JSON.
- Works from the keyboard: Ctrl+Enter renames, Ctrl+Z undoes the last
  change to the list, arrows move through the list, F2 edits a name, F1
  opens the manual.
- Interface in English, Portuguese and Spanish; light, dark or system theme.

## Screenshots

| | |
|---|---|
| ![A TV show's episodes named from TMDB into show and season folders, with the missing episodes as faded rows](docs/screenshots/tv-missing.png) | ![Choosing between movies with the same title, with posters](docs/screenshots/movies.png) |
| TV shows: episodes named and sorted into `Show (Year)/Season 01`, missing ones shown | Movies: when several have the same title, you choose |
| ![Subtitles found per language for a movie, the best of each already chosen](docs/screenshots/subtitles.png) | ![Songs named and sorted into artist and album folders from their tags](docs/screenshots/music.png) |
| Subtitles: the best per language, from OpenSubtitles, SubDL and SubSource | Music: named and sorted into `Artist/Album (Year)` from the tags |
| ![Messy comic file names turned into series and number, in series folders, dark theme](docs/screenshots/comics.png) | ![Comics made into Kindle books, with the reader chosen from a list of models](docs/screenshots/comic-ebook.png) |
| Comics: series, number and series folders, offline (dark theme) | Comics into e-books, fit to the screen of 127 readers |
| ![Photos from two folders, numbered per folder with the folder name](docs/screenshots/photos.png) | ![The + Rule menu, rules by kind of file and rules for the name's text](docs/screenshots/rules-menu.png) |
| Photos numbered per folder, with the folder name | Rules by kind of file, and for the name's text |
| ![Built-in manual](docs/screenshots/help.png) | ![About, with the data sources](docs/screenshots/about.png) |
| Built-in manual, in English, Portuguese and Spanish | About, with the data sources |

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
(Gatekeeper) will show a warning the first time. On macOS, right-click the
app and choose *Open*.

The Flatpak is not on Flathub but has its own repository, so updates arrive
through `flatpak update` or the software center:

```
flatpak install --user https://rafaellgc.github.io/Renome/io.github.rafaellgc.Renome.flatpakref
```

The downloaded `.flatpak` file (double click, or `flatpak install --user
Renome_<version>_x86_64.flatpak`) also takes updates from that repository.
The GNOME runtime it needs comes from Flathub.

The AppImage, Windows and macOS versions look for a new release when they
open (an option) and can download and install it themselves; each update is
checked against the project's signature before it is installed. The `.deb`
and `.rpm` only point to the release page.

## Layout

```
crates/renome-core/   pure Rust core (rules, preview, apply, history, ROMs, conversions) + tests
crates/renome-archive/   RAR reading with a built-in copy of libarchive
crates/renome-services/  what the window and the command line share: catalogues, keys, cache, after-rename steps
crates/renome-cli/    the command line (renome-cli) + integration tests
src-tauri/            Tauri app: commands that expose the core to the UI
src/                  SvelteKit UI (SPA)
```

## Development

The core builds and tests anywhere:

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

On immutable distros (Fedora Silverblue, Bazzite…), build inside a distrobox:

```sh
distrobox create --name renome-dev --image registry.fedoraproject.org/fedora-toolbox:44
distrobox enter renome-dev -- sudo dnf install -y webkit2gtk4.1-devel openssl-devel \
  libappindicator-gtk3-devel librsvg2-devel libxdo-devel gcc gcc-c++ nodejs npm rpm-build
distrobox enter renome-dev
```

## Command line

Everything the window does is also in `renome-cli`, a second program in
every package that shares the window's rules, lookups, options, keys,
saved sets and History (a rename made in the terminal can be undone in
the window):

```sh
renome-cli preview ~/Videos/Shows -r series            # look first, nothing changes
renome-cli apply ~/Music/new -r music --yes            # tags, covers, playlists as in the window
renome-cli apply . -r 'replace:find=_,replace= ' -r case
renome-cli apply ~/Books --set "My library" --choose auto --json
renome-cli rom scan --dat ~/DATs ~/Games/GBA             # which games you have, by hash
renome-cli rom rebuild --dat ~/DATs ~/Games --to ~/Sets --format 7z
renome-cli undo
renome-cli rules number                               # a rule's options and defaults
renome-cli manual cli                                 # the manual's chapter, in the terminal
```

It is `renome-cli` with the `.deb` and `.rpm` (with man pages and
bash/zsh/fish completions), `./Renome.AppImage cli …`, `flatpak run
--command=renome-cli io.github.rafaellgc.Renome …`, `renome-cli.exe` in the
Windows install folder and `Renome.app/Contents/MacOS/renome-cli` on macOS.
Doubtful lookups ask in the terminal (`--choose ask|auto|skip`, `--pick
PATH=ID`); `--json` and exit codes (0 done, 1 failed, 2 doubts or
conflicts left, 3 wrong use, 130 stopped) are for scripts. Messages
follow `--lang pt|en|es`; command and option names are English. See
[SPEC.md §8](SPEC.md) and the manual's "Command line" chapter.

The window's program also takes paths, which go into its initial list:

```sh
renome ~/Pictures/trip file1.txt file2.txt
```

## Builds and releases

`.github/workflows/build.yml` builds for all three systems on GitHub:

- on every push to `main`, the installers are under *Actions → run → Artifacts*;
- pushing a tag (`git tag v0.2.0 && git push --tags`) creates a draft
  *Release* with all of them attached, and a Flatpak bundle built from
  `flatpak/io.github.rafaellgc.Renome.yml` (also made when the workflow is
  run by hand). The tag also refreshes the signed Flatpak repository on the
  `gh-pages` branch (`flatpak/publish-repo.sh`), signed with the GPG key in
  the `FLATPAK_GPG_KEY` secret.
- the installers' updates are signed with the key in the
  `TAURI_SIGNING_PRIVATE_KEY` secret (password in
  `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`); the release gets a `latest.json`
  the programs read. A local `npm run tauri build` needs the same two
  variables, or `-- --no-bundle`.

## Credits

Created by Rafael Luciano Gonçalves Correia, developed with the help of
Claude (Anthropic).

Renome is and will stay free. If it helps you and you would like to give
something back, you can [leave a tip on Ko-fi](https://ko-fi.com/rafaellgc).

## License

[MIT](LICENSE). The licenses of the open source components built into the
app are listed in its Licenses tab (Help → Licenses), generated when
building.

// Mirrors the types serialized by the Rust core (renome-core).

export type Target = "name" | "ext" | "full";
export type CaseMode = "lower" | "upper" | "sentence" | "title" | "titleSmart";
export type Anchor = "start" | "end" | "index" | "fromEnd";
export type Bound = "start" | "end" | "position" | "text";

/** The formats the book rule converts to (empty: none). */
export type BookTarget = "" | "epub" | "kepub" | "azw3" | "fb2" | "pdf" | "txt" | "md" | "docx" | "odt";

export type Rule =
  | { type: "replace"; find: string; replace: string; caseSensitive: boolean; firstOnly: boolean; target: Target }
  | { type: "regex"; pattern: string; replace: string; caseSensitive: boolean; firstOnly: boolean; target: Target }
  | { type: "case"; mode: CaseMode; target: Target; keepWords: string }
  | {
      type: "insert";
      source: "text" | "now" | "modified" | "taken" | "folder";
      text: string; dateFormat: string; fallback: boolean;
      at: Anchor; position: number;
    }
  | { type: "number"; template: string; start: number; step: number; digits: number; perFolder: boolean; pairs: boolean }
  | { type: "remove"; allSpaces: boolean; extraSpaces: boolean; accents: boolean; digits: boolean; chars: string; leadingNumber: boolean; maxLength: number; target: Target }
  | { type: "convert"; mojibake: boolean; transliterate: boolean; webSafe: "" | "-" | "_"; splitWords: boolean; target: Target }
  | {
      type: "removeRange";
      from: Bound; fromPosition: number; fromText: string;
      to: Bound; toPosition: number; toText: string;
      inclusive: boolean;
    }
  | { type: "charAt"; position: number; fromEnd: boolean; onlyIf: string; caseSensitive: boolean; replace: string }
  | { type: "extension"; mode: "set" | "lower" | "upper" | "remove" | "content"; value: string }
  | { type: "rearrange"; separator: string; order: string; target: Target }
  | { type: "list"; names: string; pairs: boolean }
  | {
      type: "movie"; template: string; colonAs: string; nfo: boolean; backdrop: boolean; folder: boolean; missing: boolean;
      /** Download subtitles in `subLangs` (`pt-BR, en`) with the rename. */
      subtitles: boolean; subLangs: string;
      /** Title, date and cover written inside MKV and MP4 videos. */
      videoTags: boolean;
      /** The release's advertisements go to the trash (with their old
       *  folder when nothing else is left in it). */
      trashAds: boolean;
      /** What came inside the video taken out first. */
      videoClean: boolean;
      /** The audio and subtitle tracks named by language. */
      videoTracks: boolean;
    }
  | {
      type: "series"; template: string; colonAs: string; show: string;
      folders: boolean; folderTemplate: string; nfo: boolean; backdrop: boolean; missing: boolean;
      /** As the movie rule's. */
      trashAds: boolean;
      subtitles: boolean; subLangs: string;
      videoTags: boolean; videoClean: boolean; videoTracks: boolean;
      /** Where shows are looked up. */
      source: "tmdb" | "anilist";
    }
  | {
      type: "music"; template: string; colonAs: string; discPrefix: boolean; fromName: boolean;
      folders: boolean; folderTemplate: string; cover: boolean; playlist: boolean; identifyBySound: boolean; writeTags: boolean; embedCover: boolean; coverSize: number; cleanTags: boolean; missing: boolean;
    }
  | {
      type: "book"; template: string; colonAs: string; folders: boolean; folderTemplate: string; cover: boolean; metadataOpf: boolean; writeEpub: boolean; missing: boolean; convertTo: BookTarget; original: "keep" | "delete";
      /** The reader the books are for (window only: marks formats it does not open; PDF pages its screen's size). */
      model: string; otherReaderApps: boolean;
      /** EPUB 2 brought to EPUB 3; large pictures made smaller. */
      epub3: boolean; shrinkImages: boolean;
      /** Audiobooks too (audio files; off: books only). */
      audiobooks: boolean;
      /** The book's details and cover written inside audiobooks' files;
       *  with `audioClean`, their other tags go. */
      audioTags: boolean; audioClean: boolean;
    }
  | { type: "comic"; template: string; colonAs: string; series: string; source: ComicSource; folders: boolean; folderTemplate: string; seriesByFolder: boolean; writeInfo: boolean; cleanInfo: boolean; convert: boolean; original: "keep" | "delete"; drawPdfPages: boolean; pageSize: number; missing: boolean; barcode: boolean; skipPublishers: string; ebook: ComicFormat; device: ComicDevice; model: string;
      /** CBZ with the pictures made smaller (longer side `reduceSide`, `pageQuality`, `pageFormat`); `renumber`: pages named 001, 002… with the lossless CBZ. */
      reduce: boolean; renumber: boolean; keepCbr: boolean; reduceSide: number; pageQuality: number; pageFormat: "" | "webp" | "avif";
      /** The reader opens more formats with another reading program on it (KOReader, an app). */
      otherReaderApps: boolean; crop: boolean;
      /** Screen of a custom reader. */
      width: number; height: number;
      cropPageNumbers: boolean; spread: ComicSpread; contrast: boolean; upscale: boolean; sixteenGreys: boolean; reduceRainbow: boolean; webtoon: boolean;
      /** One series' comics in one folder joined into a volume. */
      join: boolean;
      /** Books larger than this (MB) made in parts; 0: no limit. */
      maxMb: number }
  | {
      type: "photo"; template: string; fromName: boolean; modified: boolean; shiftHours: number;
      folders: boolean; folderTemplate: string; setModified: boolean;
    }
  | {
      /** ROMs and disc images named by the DATs (one path per line in `dats`). */
      type: "rom"; dats: string; looseName: string; archiveName: string;
      ignore: string; extensions: string; byDat: boolean; folders: string; fresh: boolean; pack: boolean; filter: string; gentle: boolean; packAs: string; untrim: boolean; unswap: boolean; unheader: boolean; showNodump: boolean; arrangement: string; sheets: string; quarantine: boolean; quarantineDir: string;
      /** One game per family, and how it is chosen (see Rust's `rom::select`). */
      oneGame: boolean; regions: string; outsideRegions: boolean; onlyRegions: string; languages: string; kinds: string; criteria: string;
    }
  | {
      type: "subtitle"; toSrt: boolean; utf8: boolean; ads: boolean; hearing: boolean;
      /** Milliseconds added to every time; frame rates to retime from and to (0: not). */
      shiftMs: number; fpsFrom: number; fpsTo: number;
      /** Text tracks of MKV videos written beside them, in `extractLangs` (empty: all). */
      extract: boolean; extractLangs: string;
      /** What becomes of a subtitle made SubRip. */
      original: "keep" | "delete";
    };

/** What the subtitle rule does to a subtitle. */
export interface SubFix {
  /** Made into SubRip (named `.srt` already). */
  convert: boolean;
  /** Written as UTF-8, read from this encoding. */
  encoding?: string;
  ads: number;
  hearing: number;
  retime: boolean;
  /** MicroDVD whose times cannot be known: left as it is. */
  noFps: boolean;
}

/** The reader a comic e-book is made for. */
export type ComicDevice =
  | "original" | "kindle" | "kindle-pw" | "kindle-pw2024" | "kindle-oasis" | "kindle-pw-old" | "kindle-basic" | "kindle-dx"
  | "kindle-scribe" | "kindle-scribe2025" | "kindle-color" | "kindle-scribe-color"
  | "kobo" | "kobo-clara-color" | "kobo-libra" | "kobo-color" | "kobo-h2o" | "kobo-sage" | "kobo-elipsa" | "kobo-nia"
  | "remarkable" | "remarkable-pro" | "remarkable-move"
  | "eink480" | "eink528" | "eink824" | "colour824" | "colour1404" | "eink1650" | "eink1860" | "colour1860" | "eink1920" | "eink2400" | "colour2400"
  | "tablet" | "ipad" | "ipad13" | "phone" | "custom";
/** What a comic is made into for a reader. */
export type ComicFormat = "" | "epub" | "kepub" | "azw3" | "cbz" | "pdf";
/** What a double page becomes. */
export type ComicSpread = "keep" | "split" | "rotate" | "both";

export type RuleType = Rule["type"];

export interface Step {
  id: string;
  enabled: boolean;
  rule: Rule;
  /** Only the files this filter takes (as the list's filter); empty: all. */
  only?: string;
}

export type Status = "unchanged" | "ok" | "conflict";
export type Problem = "empty" | "slash" | "tooLong" | "windowsChars" | "diskChars" | "duplicate" | "duplicateIdentical" | "copy" | "exists" | "sameThere";

export interface PreviewItem {
  /** The details window of the rules on edits it (the core says). */
  editable?: boolean;
  /** What the file is, by its extension, as the rules tell files apart. */
  kinds?: ("video" | "subtitle" | "audio" | "book" | "comic")[];
  /** Its name for files counted as one (a video and its subtitles), as the core counts them. */
  pair: string;
  /** The lookup rule on leaves it alone: that rule's type. */
  outside?: "movie" | "series" | "music" | "book" | "comic";
  path: string;
  dir: string;
  size: number;
  /** The size as shown (`12 MB`, Rust's). */
  sizeText: string;
  /** Its folder and where it goes as people read them (`~/…`, Rust's). */
  dirShown: string;
  destShown?: string | null;
  modified: number | null;
  isDir: boolean;
  original: string;
  newName: string;
  /** Folder (inside dir) the file moves into. */
  folder: string | null;
  /** The folder it ends up in, when it moves. */
  dest: string | null;
  status: Status;
  problem: Problem | null;
  windowsUnsafe: boolean;
  manual: boolean;
  /** A song the music rule cannot name (no title in its tags). */
  untagged: boolean;
  /** Matched to a release whose details its tags do not have yet. */
  retag: boolean;
  /** Matched, with tags that cleaning would take away. */
  junk: boolean;
  /** A comic the comic rule converts to CBZ (a RAR, 7z or tar inside, or a PDF). */
  convert: boolean;
  /** A PDF converted: how many of its pages would be drawn. */
  drawn?: number;
  /** A book the book rule converts, to this format. */
  bookTo?: BookTarget;
  /** A book locked by DRM: never converted. */
  drm?: boolean;
  /** A comic the comic rule makes an e-book, in this format. */
  comicTo?: ComicFormat;
  /** What the subtitle rule does to this subtitle. */
  subFix?: SubFix;
  /** Text subtitle tracks the subtitle rule takes out of this video. */
  subExtract?: number;
  /** Its picture subtitle tracks, which are not taken out. */
  subPictures?: number;
  /** A movie's extra: the extras folder it goes to. */
  extra?: string;
  /** What a release added to advertise itself: stays in the old folder. */
  releaseJunk?: boolean;
  /** An advertisement that goes to the trash after the moves. */
  toTrash?: boolean;
  /** TMDB did not identify it: it stays where it is, not sent to the other
   *  folder, until the person says so (`unidentifiedOk`: said). */
  unidentified?: boolean;
  unidentifiedOk?: boolean;
  /** With the ROM rule: what the scan made of this file. */
  rom?: RomFile;
  /** With a photo rule, where a photo's date came from ("none": it has none). */
  photoDate?: "typed" | "inside" | "name" | "modified" | "none";
  /** The name the lookups read, when the rules above the first lookup rule
   *  change it (else the original). */
  lookupName?: string;
}

export interface Preview {
  items: PreviewItem[];
  ruleErrors: { index: number; code: "invalidRegex" | "invalidDateFormat"; detail: string }[];
  filterError: string | null;
  total: number;
  changed: number;
  conflicts: number;
  /** Of the conflicts, files already where they go (the same file is there). */
  sameThere: number;
  /** Files TMDB did not identify that stay where they are, not sent (the Game rule's are in `rom`). */
  unidentified: number;
  /** With the Game rule: its files, each counted once (the core's `RomCounts`). */
  rom?: RomCounts;
  /** A show's old folders renamed for the files that stay in them. */
  leftFolders: { from: string; to: string; files: number }[];
  /** Advertisements sent to the trash after the moves (where they are
   *  then), and old folders left with nothing else, sent whole. */
  trash: string[];
  trashFolders: string[];
  /** The totals under the list, the old folders left with files and each
   *  row's tags, as Rust says them (`flow::said`, the command line's too). */
  totals: SaidLine[];
  /** The number on the Rename button: the parts of `totals` that say what
   *  it does, added up (`said::work`). */
  work: number;
  /** The work after the renames (`flow::after::counts`). */
  counts: AfterCounts;
  left: SaidLine[];
  tags: Record<string, RowTag[]>;
  /** What each step's card says under it (`said::summaries`). */
  summaries: (SaidLine | null)[];
  /** What the rule cards show of the list (see the core's `Hints`). */
  hints: {
    sample: string;
    files: number;
    pairs: number;
    names: string[];
    pairNames: string[];
    steps: { names?: number; parts?: string[] }[];
  };
}

export interface ScanOptions {
  recursive: boolean;
  includeHidden: boolean;
  /** Adds folders themselves (to rename them) instead of their contents. */
  foldersAsItems: boolean;
}

export interface View {
  filter: string;
  sortByNewName: boolean;
  descending: boolean;
  identicalOnly: boolean;
  /** Only songs that are the same music as another, grouped. */
  alikeOnly: boolean;
  /** Only pictures that look like another, grouped. */
  similarOnly: boolean;
  /** The movie chosen for each file, for the movie rule. */
  movies: Record<string, MovieMatch>;
  /** The episode chosen for each file, for the series rule. */
  episodes: Record<string, EpisodeMatch>;
  /** Each song's details from its MusicBrainz release, for the music rule. */
  songs: Record<string, SongMatch>;
  /** The book chosen for each file, for the book rule. */
  books: Record<string, BookMatch>;
  /** The issue chosen for each file (Comic Vine), for the comic rule. */
  comics: Record<string, ComicMatch>;
  /** Dates typed in for photos (`2018-03-27`, `2018-03-27 14:05`), by path. */
  dates?: Record<string, string>;
  /** What the last scan made of each file, for the ROM rule. */
  roms?: Record<string, RomFile>;
  /** What a show's old folder is called after when files stay in it. */
  leftoverSuffix: string;
  /** The UI's language: countries' names. */
  lang?: string;
  /** Clashing names get " (2)", " (3)"… */
  numberClashes?: boolean;
  /** Another folder the files go to, moved or copied. */
  sendTo: { dir: string; copy: boolean } | null;
  /** Videos TMDB did not identify that are sent anyway (otherwise they stay). */
  moveUnidentified?: string[];
}

/** A MusicBrainz release offered for an album, best first. */
export interface MbCandidate {
  id: string;
  title: string;
  artist: string;
  date: string;
  country: string;
  format: string;
  label: string;
  tracks: number;
  kind: string;
  score: number;
  /** A small cover from the search (Discogs); else the Cover Art Archive's. */
  image?: string;
  /** The small cover the reviews show (Rust fills it). */
  thumb?: string;
  /** Found on Discogs (Rust says). */
  discogs?: boolean;
}

/** A field of the details window: its key, its label (already
 *  translated), whether only digits go in it and whether it takes the
 *  whole row. */
export interface EditField {
  key: string;
  label: string;
  numeric: boolean;
  wide: boolean;
  /** The most characters it takes (null: any). */
  maxLength: number | null;
}

export interface SongMatch {
  release: string;
  title: string;
  artist: string;
  albumArtist: string;
  album: string;
  year: number | null;
  track: number;
  trackTotal: number;
  disc: number;
  discTotal: number;
  date?: string;
  recording?: string;
  trackId?: string;
  releaseGroup?: string;
  artistIds?: string[];
  albumArtistIds?: string[];
  /** Typed in by hand. */
  genre?: string;
  /** Typed in by hand, not from a release (no catalogue ids). */
  typed?: boolean;
}

export interface AlbumQuery {
  artist: string;
  album: string;
  year: number | null;
  tracks: number;
}

export interface AlbumLookup {
  files: string[];
  dir: string;
  query: AlbumQuery;
  candidates: MbCandidate[];
  choice: MbCandidate | null;
  matches: [string, SongMatch][];
  /** The chosen release's tracks. */
  tracks: ListedTrack[];
  error: string | null;
  /** Identified by the songs' sound (AcoustID), not their tags. */
  heard: boolean;
  status: MovieStatus;
}

/** A release's track, for those missing from an album. */
export interface ListedTrack {
  id: string;
  disc: number;
  position: number;
  title: string;
  /** Seconds. */
  length: number | null;
}

/** A TMDB collection of movies (a trilogy, say). */
export interface MovieSet {
  id: number;
  name: string;
  parts: { id: number; title: string; releaseDate: string }[];
}

export interface AlbumState {
  files: string[];
  dir: string;
  query: AlbumQuery;
  candidates: MbCandidate[];
  choice: MbCandidate | null;
  matches: Record<string, SongMatch>;
  /** The chosen release's tracks (empty without one). */
  tracks: ListedTrack[];
  status: MovieStatus;
  error: string | null;
  heard: boolean;
}

/** A TMDB movie offered for a file, best first. */
export interface Candidate {
  id: number;
  title: string;
  originalTitle: string;
  year: number | null;
  overview: string;
  posterPath: string | null;
  score: number;
}

export type MovieMatch = Pick<Candidate, "id" | "title" | "originalTitle" | "year"> & {
  /** Template fields from TMDB (genre, director…), by field. */
  extra?: Record<string, string>;
};

export interface Guess {
  title: string;
  year: number | null;
}

/** auto: picked with confidence; chosen: by the user; choose: waiting for
 *  the user; none: no movie (no results, or the user said none fits). */
export type MovieStatus = "auto" | "chosen" | "choose" | "none";

export interface MovieState {
  guess: Guess;
  candidates: Candidate[];
  choice: Candidate | null;
  status: MovieStatus;
  error: string | null;
  /** Files of one group share the answer given to one of them. */
  group: string;
}

/** What the movie search found for a file: `choice` when sure; doubts of
 *  one `group` share one answer. */
export interface MovieFound {
  path: string;
  guess: Guess;
  candidates: Candidate[];
  choice: Candidate | null;
  error: string | null;
  group: string;
  status: MovieStatus;
}

/** What a book is thought to be, from its details or its name. */
export interface BookGuess {
  title: string;
  author: string;
  year: number | null;
  isbns: string[];
  fromFile: boolean;
  series: string;
  seriesIndex: string;
  publisher: string;
  language: string;
}

/** An Open Library book offered for a file, best first. */
export interface BookCandidate {
  work: string;
  edition: string;
  title: string;
  originalTitle: string;
  authors: string[];
  year: number | null;
  editionYear: number | null;
  publisher: string;
  isbn: string;
  language: string;
  pages: number | null;
  cover: number | null;
  /** Where it was found besides Open Library: `google`, `brasilapi`. */
  source?: string;
  /** A cover elsewhere (Google Books). */
  coverUrl?: string;
  /** The cover the reviews show (Rust fills it). */
  thumb?: string;
  /** A description elsewhere (Google Books). */
  description?: string;
  editions: number;
  /** Found by the file's ISBN: edition, publisher and ISBN are its own. */
  exact: boolean;
  score: number;
}

export interface BookMatch {
  work: string;
  title: string;
  originalTitle: string;
  authors: string[];
  year: number | null;
  editionYear: number | null;
  publisher: string;
  isbn: string;
  series: string;
  seriesIndex: string;
  /** Template fields (language, pages), by field. */
  extra?: Record<string, string>;
  /** An audiobook's narrator, and a part's place among its files (from 1)
   *  and how many there are (0: one file). */
  narrator?: string;
  part?: number;
  parts?: number;
}

export interface BookLookup {
  path: string;
  guess: BookGuess;
  candidates: BookCandidate[];
  auto: boolean;
  error: string | null;
}

export interface BookState {
  guess: BookGuess;
  candidates: BookCandidate[];
  choice: BookCandidate | null;
  status: MovieStatus;
  error: string | null;
  /** Files of one group share the answer given to one of them. */
  group: string;
}

/** What the book search found for a book (`choice` when sure). */
export interface BookFound {
  path: string;
  guess: BookGuess;
  candidates: BookCandidate[];
  choice: BookCandidate | null;
  error: string | null;
  group: string;
  status: MovieStatus;
}

/** An audiobook's file: its book's first file, its place and its tags. */
export interface BookPart {
  leader: string;
  part: number;
  parts: number;
  narrator: string;
  series: string;
  seriesIndex: string;
}

/** Season and episode. */
export type EpKey = [number, number];

export interface Episode {
  season: number;
  number: number;
  name: string;
  /** The title in other languages (for matching). */
  names: string[];
  airDate: string | null;
  overview: string;
  stillPath: string | null;
}

export interface Show {
  /** Empty for TMDB; `anilist`. */
  source?: string;
  id: number;
  name: string;
  originalName: string;
  year: number | null;
  overview: string;
  posterPath: string | null;
  episodes: Episode[];
  /** Its other titles. */
  aliases: string[];
  /** Template fields (network, genre…), by field. */
  extra?: Record<string, string>;
}

export interface EpisodeGuess {
  show: string;
  season: number | null;
  episodes: number[];
  number: number | null;
  date: string | null;
  title: string;
}

export interface EpisodeLookup {
  path: string;
  guess: EpisodeGuess;
  /** Picked with confidence; empty when the user has to choose. */
  choice: EpKey[];
  /** The numbers in the name point to another episode than its title. */
  conflict: boolean;
  /** Likely episodes, best first. */
  alternatives: EpKey[][];
  /** The video lasts about as long as two episodes: its minutes. */
  doubled?: number;
}

export interface EpisodeState {
  showId: number;
  guess: EpisodeGuess;
  alternatives: EpKey[][];
  conflict: boolean;
  doubled?: number;
  choice: EpKey[] | null;
  status: MovieStatus;
  /** What was read of the file, for the review's header. */
  read?: string;
  /** Files of one group share the answer given to one of them. */
  group: string;
}

/** What the series search found for a file (the show's id as its source
 *  has it): `choice` empty when in doubt. */
export interface EpisodeFound {
  path: string;
  showId: number;
  guess: EpisodeGuess;
  alternatives: EpKey[][];
  conflict: boolean;
  doubled?: number;
  choice: EpKey[];
  group: string;
  status: MovieStatus;
  /** What was read from the name (`S01E02 · “Title”`). */
  read: string;
}

/** What the series search came to (see the services' `flow::series`). */
export interface SeriesOutcome {
  empty: boolean;
  shows: Show[];
  files: EpisodeFound[];
  found: Candidate[];
  searched: boolean;
  loose: number;
  picked: Record<string, Candidate>;
}

/** A subtitle found for a video (see the core's `subtitles::Candidate`). */
export interface SubCandidate {
  source: "openSubtitles" | "subdl" | "subsource";
  id: string;
  lang: string;
  release: string;
  downloads: number;
  /** Made for this very file. */
  exact: boolean;
  hearingImpaired: boolean;
  trusted: boolean;
  url: string;
}

/** The keys and account for the subtitle services. */
/** An audiobook: its files in order and what their tags and folder say. */
export interface AudioBook { paths: string[]; title: string; author: string; year: number | null; narrator: string; series: string; seriesIndex: string }

/** A newer version, and how this copy gets it: by itself, or from the
 *  release page (a .deb or .rpm). */
export interface UpdateFound { version: string; way: "itself" | "page" }

/** A library folder of a media server (its own path) and the same
 *  folder on this computer (empty: not paired yet). */
export interface ServerFolder { libraryId: string; library: string; server: string; local: string; on: boolean }

/** A media server told about the folders where files were renamed. Its
 *  key is kept apart, with the other secrets. */
export interface MediaServer { id: string; kind: "jellyfin" | "plex"; url: string; folders: ServerFolder[] }

/** A media server as the program is given it. */
export interface ServerCall { kind: "jellyfin" | "plex"; url: string; key: string; folders: ServerFolder[] }

/** A server's library and its folders (`here`: the same path is a folder
 *  on this computer). */
export interface ServerLibrary { id: string; name: string; paths: { path: string; here: boolean }[] }

export interface SubsAuth { osKey: string; osUser: string; osPassword: string; subdlKey: string; subsourceKey?: string; tmdbKey?: string }

export interface EpisodeMatch {
  /** Empty for TMDB; `anilist`. */
  source?: string;
  id: number;
  show: string;
  originalShow: string;
  year: number | null;
  season: number;
  episodes: number[];
  titles: string[];
  /** Template fields: the show's, the first episode's air date and
   *  absolute number. */
  extra?: Record<string, string>;
}

export type ErrorKind = "tempExists" | "targetExists" | "notFound" | "permissionDenied" | "otherDisk" | "io" | "restoreFailed" | "history" | "tags";
export interface OpError { from: string; to: string; kind: ErrorKind; detail: string }

export interface ApplyReport {
  /** `copy`: a copy made (or, on undo, deleted: from the copy to its original). */
  done: { from: string; to: string; copy?: boolean }[];
  errors: OpError[];
  historyId: string | null;
  /** Cue sheets and playlists updated to the new names (or rebuilt). */
  lists: number;
  /** Useless cue sheets and playlists deleted. */
  listsRemoved: number;
  /** Copies undo left because they changed after they were made. */
  kept?: string[];
  /** Copies undo deleted. */
  copiesRemoved?: number;
  /** Files the entry made that undo deleted. */
  createdRemoved?: number;
  /** Files whose content (tags, details, a conversion) undo put back. */
  contentsRestored?: number;
  /** Stopped before the end. */
  stopped?: boolean;
  /** Where each file of the list went (old path, new path). */
  moved?: [string, string][];
  /** What is said of the renames or the undo, and of each file that failed (Rust's lines). */
  said?: SaidLine[];
  failed?: SaidLine[];
}

/** What renaming would write besides the renames (see `flow::after`). */
export interface AfterCounts {
  sidecars: number;
  bookMeta: number;
  covers: number;
  playlists: number;
  tags: number;
  inside: number;
  videoTags: number;
  subTools: number;
  /** Subtitle files to download, for every file. */
  subtitles: number;
  /** Work on files that keep their names: counted on the Rename button. */
  besides: number;
  /** Files the Game rule discards: counted on the Rename button. */
  romDrop: number;
  /** The Game rule's quarantine folder (none: the trash). */
  quarantine?: string;
  /** What the question before renaming says of this work (Rust's lines: a text's key and its count). */
  lines: SaidLine[];
}

/** A line Rust says of the work: a text's key, its count and, for some,
 *  the text's other fields (`dir`, `folders`). */
export type { SaidLine } from "./i18n";
import type { SaidLine } from "./i18n";

/** A tag a row of the list carries (Rust's `flow::said::tags`): where it
 *  shows (beside the current name, beside the new one, or as the new
 *  name's note), its few words and its longer why. */
export interface RowTag {
  at: "name" | "new" | "note";
  text: SaidLine[];
  tip: SaidLine[];
}

/** What the question before renaming says (Rust's: `flow::after::ask`). */
export interface RenameAsk {
  /** Renaming, or moving or copying to a folder; null when nothing is renamed. */
  question: SaidLine | null;
  lines: SaidLine[];
  /** Old folders left with files that do not go to the new one, one line each. */
  left: SaidLine[];
  /** What is said before them. */
  leftHead: SaidLine | null;
  /** Asked even when the options say not to. */
  always: boolean;
  /** The files that stay where they are (also among `lines`). */
  held: SaidLine[];
}

/** What was written after the renames; `troubles`: per stage, how much it did and each file's reason. */
export interface AfterReport {
  adsTrashed: number;
  adsFailed: number;
  sidecars: number;
  keptLists: number;
  tags: number;
  audioTags: number;
  inside: number;
  drawn: number;
  subFixed: number;
  subExtracted: number;
  subtitles: number;
  remaining: number | null;
  /** What is said of each stage that went wrong (Rust's `said::troubles`). */
  told: { title: string; text: SaidLine[]; errors: SaidLine[]; warnings: SaidLine[] }[];
  /** Where each file of the list went with conversions. */
  followed?: [string, string][];
  /** What was done, as the notice says it (Rust's lines). */
  lines: SaidLine[];
}

export interface HistoryEntry {
  id: string;
  created: string;
  count: number;
  undone: boolean;
  /** Undone so far, when an undo was partial. */
  reverted: number;
  /** Failed on the last undo attempt. */
  failed: number;
  /** Files created with it (.nfo, images). */
  extra: number;
  /** Songs whose tags were written. */
  tagged: number;
  /** What the History says of it (Rust's lines): what it holds, how it
   *  stands, and whether an undo can be tried again. */
  said: { counts: SaidLine[]; state: SaidLine | null; retry: boolean };
}

/** A file's identical copies in the list: its group number (from 0) and
 *  the other files in the group. */
export interface Copies {
  group: number;
  others: string[];
}

/** The optional columns of the list: what the files hold. */
/** The list's optional columns (their order: the Rust catalog's `COLUMNS`). */
export type DetailColumn = "artist" | "album" | "title" | "track" | "year" | "genre" | "length" | "quality" | "resolution" | "codec" | "taken";

/** What the optional columns show about a file (empty: it has none). */
export interface Details {
  artist: string;
  album: string;
  title: string;
  track: string;
  year: number | null;
  genre: string;
  /** Seconds. */
  length: number | null;
  quality: string;
  resolution: string;
  codec: string;
  /** Unix seconds of the photo's local time. */
  taken: number | null;
}

/** File list sort orders (done in Rust). */
export type SortKey = "name" | "ext" | "dir" | "modified" | "size" | DetailColumn;
/** Displayed order: a column, the new name or the manual order. */
export type ViewSort = SortKey | "newName" | "manual";

/** A comic as the comic rule names it: what the file says, or its issue on Comic Vine. */
export interface ComicMatch {
  series: string;
  seriesYear: number | null;
  number: string;
  volume: number | null;
  chapter: string;
  title: string;
  year: number | null;
  count: number | null;
  publisher: string;
  writer: string;
  artist: string;
  /** The issue on Comic Vine. */
  id: string;
  /** Template fields (cover date, story arc, colorist…), by field. */
  extra?: Record<string, string>;
}

/** Where comics are looked up. */
export type ComicSource = "gcd" | "comicvine" | "metron" | "mangadex" | "anilist" | "mangaupdates";

/** A series in a catalogue (a "volume" on Comic Vine). */
export interface ComicVolume {
  id: string;
  name: string;
  startYear: number | null;
  publisher: string;
  count: number;
  cover: string;
  country: string;
  language: string;
  format: string;
  writer: string;
}

export interface ComicIssue {
  id: string;
  number: string;
  name: string;
  coverDate: string;
  cover: string;
}

/** A comic file's series and issue in a catalogue. */
export interface ComicState {
  /** `source:id` of its series in `comicVolumes`. */
  volumeKey: string;
  /** What the file says about itself. */
  own: ComicMatch;
  /** The issue chosen; "" for the series alone (the manga catalogues); null for none. */
  choice: string | null;
  status: MovieStatus;
  /** What was read of the file, for the review's header. */
  read?: string;
}

// ROMs and disc images (Rust's `renome_core::rom`).
/** What a scan made of a file (Rust's `rom::FileResult`): `partial` is an archive with some of a game, `extras` one with files the DAT does not know. */
export type RomFate = "unknown" | "identified" | "partial" | "extras" | "repeated" | "ambiguous" | "unreadable" | "ignored" | "pending";
export interface RomFile {
  fate: RomFate;
  /** The whole name it is to have, when it is not that already. */
  name?: string | null;
  dat: string;
  game: string;
  /** How many of the game's files are missing, and how many in an archive are not its own. */
  missing?: number;
  extra?: number;
  /** For an archive that holds a whole game: the files inside with other names than the DAT's, (now, in the DAT). */
  inside?: [string, string][];
  /** For a loose file: what it needs to be the DAT's file, written so when renamed (Rust's `headers::Fix`). */
  fix?: { skip: number; swap: "Pairs" | "Words" | null; pad: [number, number] | null; size: number; crc32: number } | null;
  /** With one ROM per game: what became of its game in the choice. */
  pick?: RomPick;
}
/** A DAT file of the rule's list (Rust's `rom::DatFile`). */
export interface RomDatFile {
  line: number;
  path: string;
  inFolder: boolean;
  name: string;
  description: string;
  version: string;
  games: number;
  /** Why it is not a DAT: a text key. */
  error: string | null;
  /** The system it is for (its name without the project's suffixes). */
  system: string;
  /** Who made it, short. */
  project: string;
  date: string;
  /** Some game is a clone of another: one game per family can be chosen. */
  parentClone: boolean;
  /** Sets share files: how they are stored matters. */
  sharing: boolean;
  /** Some game has more than one file: putting sets together means something. */
  multi: boolean;
  /** MAME and its kin: each version of the set is its own DAT. */
  versioned: boolean;
  /** The key its choice and collections are kept under (Rust's): a newer
   *  version of the DAT has the same one. */
  choiceKey: string;
}
/** What the DAT library makes of the files of the list (Rust's
 *  `rom::library::Recognition`). */
export interface RomRecognition {
  files: number;
  known: number;
  hits: { path: string; files: number }[];
  verdict: { one: string } | "choose" | "mixed" | "none";
  candidates: string[];
}
export interface RomExpected {
  size: number | null;
  crc32: string;
  md5: string;
  sha1: string;
}
export interface RomGroupFile {
  name: string;
  inner: string | null;
  size: number | null;
  hint: "none" | "otherSize" | "otherContent" | null;
  /** For a set: what it lacks (`- name`), what is another game's (`~`) and what no game has (`+`). */
  detail?: string[];
  named: string | null;
  why: string;
}
export interface RomGroup {
  dir: string;
  files: RomGroupFile[];
}
export interface RomPlace {
  path: string;
  inner: string | null;
}
export type RomState = "ok" | "wrongName" | "caseOnly" | "badDump" | "missing" | "noDump" | "mia";
export type RomVerdict = "complete" | "partial" | "absent" | "empty";
export interface RomItem {
  name: string;
  status: string;
  state: RomState;
  found: RomPlace[];
  /** What to look for a missing file by. */
  expect?: RomExpected;
}
export interface RomEntry {
  name: string;
  description: string;
  verdict: RomVerdict;
  /** How many files the game has (the items of a game nothing was found of are not kept). */
  files: number;
  items: RomItem[];
  /** Files in archives of this game that the DAT does not know. */
  extras?: RomPlace[];
  /** With one game per family: what became of it (Rust's `select::Pick`). */
  pick?: RomPick;
}
export type RomPick = "keep" | "wanted" | "outside" | { better: string };
export interface RomTotals {
  files: number;
  bytes: number;
  identified: number;
  unknown: number;
  repeated: number;
  unreadable: number;
  ignored: number;
  games: number;
  complete: number;
  partial: number;
  absent: number;
  empty: number;
  missing: number;
  nodump: number;
  /** Not found and in no public collection (MIA): not counted as missing. */
  mia: number;
  badDumps: number;
  renames: number;
  notRenamed: number;
  /** DATs no file of the list is a game of, and their games (not in the counts above). */
  idleDats: number;
  idleGames: number;
  /** The files by what the Game rule does with them (`identified`, `unknown` and `repeated` are its `kept`, `unknown` and `repeated`). */
  lots: RomTally;
  /** One game per family was chosen: the counts of games are of the chosen ones. */
  oneGame: boolean;
  /** The game selection left kinds or languages out (not in the counts). */
  narrowed: boolean;
  /** Kept versions with a better one in the DAT. */
  upgrades: number;
  /** Versions owned outside the choice. */
  outside: number;
  /** With an arrangement: the sets as it asks, and those that are not. */
  setsOk: number;
  setsBad: number;
}
/** One DAT a file of the list is a game of, with how its games came out. */
export interface RomDatSummary {
  /** What `romGames` asks for. */
  index: number;
  name: string;
  version: string;
  games: number;
  complete: number;
  partial: number;
  absent: number;
}
/** The last scan's report at a glance (Rust's `rom::Overview`). */
/** The Game rule's files by what it does with them (the core's `rom::Tally`). */
export interface RomTally {
  files: number;
  kept: number;
  repeated: number;
  outside: number;
  unknown: number;
  held: number;
  pending: number;
}
/** The Game rule's files of the list (the core's `plan::RomCounts`). */
export interface RomCounts {
  lots: RomTally;
  /** Discarded once renamed (to the quarantine folder, or the trash). */
  discarded: number;
  /** Left as they are, not kept. */
  held: number;
}
/** The list's totals and the Rename button's number, from one look (`said::Sum`). */
export interface Sum {
  totals: SaidLine[];
  work: number;
  counts: AfterCounts;
}

export interface RomOverview {
  totals: RomTotals;
  dats: RomDatSummary[];
  unknown: number;
  repeated: number;
  ambiguous: number;
  /** Read from scratch: files whose content changed with no change of size or date. */
  changed: number;
  unreadable: number;
  ignored: number;
  left: number;
  /** With an arrangement: the sets that are not as it asks. */
  sets: number;
}
/** A page of the games of one DAT. */
export interface RomGamesPage {
  total: number;
  offset: number;
  entries: RomEntry[];
}
export type RomListKind = "unknown" | "repeated" | "ambiguous" | "unreadable" | "ignored" | "left" | "changed" | "sets";
/** A page of a list of files, by folder (the repeated come in sets). */
export interface RomListPage {
  total: number;
  offset: number;
  groups: RomGroup[];
  sets: RomGroup[][];
}
export interface RomShow {
  complete: boolean;
  partial: boolean;
  absent: boolean;
}

/** A set a rebuild would make (or replace). */
export interface RomPlanGame {
  dat: string; name: string; target: string; action: "create" | "replace" | "same"; complete: boolean;
  items: { name: string; size: number; crc32: number }[]; missing: string[];
}

/** A rebuild plan at a glance: the counts and the first sets. */
/** A change made to ROM files one by one (Rust's `rom::adjust::Action`). */
export type RomAdjustAction =
  | { kind: "untrim"; fill: number | null }
  | { kind: "trim" }
  | { kind: "n64"; to: "z64" | "v64" | "n64" }
  | { kind: "strip" }
  | { kind: "insert"; header: { kind: "snes" } | { kind: "lynx" } | { kind: "fds" } | { kind: "nesDb"; file: string } | { kind: "from"; file: string } };
/** What it made (Rust's `adjust::Outcome`). */
export interface RomAdjustOutcome {
  items: { from: string; path: string; ok: boolean; text: string }[];
  made: number;
  replaced: number;
  historyId: string | null;
  stopped: boolean;
}
/** How a DAT is written from files (Rust's `datmake::FolderOptions`, less `inherit`, sent apart). */
export interface RomMakeDatOptions {
  name: string;
  description: string;
  version: string;
  author: string;
  url: string;
  mode: string;
  md5: boolean;
  sha1: boolean;
  lowercase: boolean;
  clonesFromFolders: boolean;
  ignore: string[];
}
/** What emptying a quarantine did, or would do (Rust's `quarantine::Cleaned`). */
export interface RomQuarantineCleaned {
  files: number;
  bytes: number;
  /** The bytes as Rust writes a size. */
  size: string;
  kept: number;
  errors: [string, string][];
}
export interface RomChdOutcome {
  items: { path: string; ok: boolean; text: string; damaged: boolean }[];
  made: number;
  stopped: boolean;
  historyId: string | null;
  /** Files put away in `_replaced` after the conversion. */
  putAway: number;
}

export interface RomPatchOutcome {
  items: { path: string; ok: boolean; text: string; fixed: string[]; notes: string[] }[];
  made: number;
  historyId: string | null;
}

export interface RomPlaylistOutcome {
  items: { path: string; state: "made" | "same" | "differs" | "error"; text: string }[];
  made: number;
  historyId: string | null;
}

export interface RomPlanView {
  totals: { files: number; complete: number; partial: number; absent: number; same: number; replaced: number; bytes: number; disks: number; conflicts: number };
  todo: number; games: RomPlanGame[]; movable: number;
  conflicts: { dat: string; game: string; item: string; why: string }[];
}

/** What a rebuild did. */
export interface RomRebuilt {
  historyId: string | null; made: number; replaced: number; same: number; moved: number;
  errors: [string, string][]; stopped: boolean;
}

/** The options of a rebuild (the Rust ones). */
export interface RomRebuildOptions {
  dest: string; mode: "split" | "merged" | "nonMerged" | "standalone"; output: "zip" | "zipZstd" | "sevenZ" | "folders" | "loose";
  byDat: boolean; partial: boolean; quarantine: string | null; link?: "copy" | "hard" | "soft";
}

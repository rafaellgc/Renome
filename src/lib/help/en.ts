import { cmd, ex, type Section } from "./types";

export const en: Section[] = [
  {
    id: "start",
    title: "Getting started",
    html: `
<p>Renome renames many files at once. The work has three steps:</p>
<ol>
  <li><b>Add the files</b>: drag files or folders onto the window, or use the <b>+ Add</b> button.</li>
  <li><b>Build the rules</b>: in <b>+ Rule</b>, choose what to do with the names (replace some text, number, insert a date…). The <b>New name</b> column shows the result right away, before anything changes on disk.</li>
  <li><b>Rename</b>: click <b>Rename</b> (or press <kbd>Ctrl</kbd>+<kbd>Enter</kbd>). If something goes wrong, you can undo it all from the <b>History</b>.</li>
</ol>
<p>Nothing changes on disk until you click Rename, so feel free to experiment.</p>`,
  },
  {
    id: "files",
    title: "File list",
    html: `
<h4>Adding</h4>
<p>The <b>+ Add</b> button has three options:</p>
<ul>
  <li><b>Files…</b>: choose one or more files.</li>
  <li><b>Folders (with subfolders)…</b>: adds every file inside the chosen folders, including those in subfolders.</li>
  <li><b>Folders (rename the folders themselves)…</b>: adds the folders themselves, to change their names. They appear in the list with a folder icon.</li>
</ul>
<p>Dragging items onto the window works like "Files" and "Folders (with subfolders)". Files already in the list are not added again, and the ones just added are selected.</p>
<p>When folders are added, hidden files are left out: those whose names start with a dot, like <code>.config</code>, and, on Windows, those marked as hidden or system files, like <code>desktop.ini</code> and <code>Thumbs.db</code>. To include them, turn on the matching setting in the Options. A hidden folder you add yourself comes in with everything inside it.</p>
<p>You can also open the program with files already in the list: <code>renome photo1.jpg photo2.jpg folder/</code>.</p>

<h4>Filtering</h4>
<p>The <b>Filter</b> field shows only the files that match what you type. <b>Only visible files are renamed</b>, and numbering counts only them as well.</p>
<ul>
  <li>Terms separated by commas or spaces: <code>jpg, holiday</code> shows the names that contain "jpg" <i>or</i> "holiday".</li>
  <li><code>*</code> and <code>?</code> are wildcards: <code>*.png</code> matches names ending in .png, and <code>IMG_????.jpg</code> takes any four characters in place of the question marks.</li>
  <li>In quotes, the whole phrase is searched for: <code>"breaking bad"</code>.</li>
  <li>With a <code>-</code> in front, a term hides what it matches: <code>-*.srt</code> hides the subtitles, and <code>*.mkv -sample</code> shows the .mkv files except the samples.</li>
  <li>Case and accents make no difference: <code>cafe</code> finds "Café".</li>
  <li><b>Size</b>: <code>&gt;700MB</code> shows files larger than 700 MB, and <code>&lt;100MB</code> those smaller than 100 MB. The units are B, KB, MB, GB and TB, the same as in the Size column. For decimals, use a dot: <code>&lt;1.5GB</code>. Spaces do no harm: <code>&gt; 40 MB</code> works just the same.</li>
  <li><b>Modification date</b> (the one in the Modified column), given as a year, month or day, always with the year first: <code>=2024</code> (modified in 2024), <code>&gt;=2024-06</code> (from June 2024 on), <code>&lt;2024-05-12</code> (before 12 May 2024). Note that <code>&gt;2024</code> means "from 2025 on".</li>
  <li><b>How long ago</b> the file was modified: <code>&lt;7d</code> (in the last 7 days), <code>&gt;3mo</code> (more than 3 months ago), <code>&gt;1y</code> (more than a year ago). The units are <code>d</code> (days), <code>w</code> (weeks), <code>mo</code> (months) and <code>y</code> (years), and they can also be written out: <code>&lt; 2 weeks</code>.</li>
  <li><b>Folder</b>: with <code>folder:</code> before the text, the search looks at the names of the folders the file is in, starting from the folder you added. Examples: <code>folder:"Season 2"</code> (in quotes when the name has a space), <code>-folder:extras</code> (hides what is in an Extras folder) and <code>folder:S0?</code> (with a wildcard). With several folder terms, one match is enough.</li>
  <li>Size and date terms add to the others, and all of them must hold: <code>*.mkv &gt;1GB</code> shows only the .mkv files over 1 GB, and <code>&gt;=2024-01 &lt;2024-07</code> the files from the first half of 2024. With a <code>-</code> in front, the meaning is reversed: <code>-&lt;100MB</code> hides the small files.</li>
  <li>Folders in the list have no size, so any size filter hides them. The date used is the file's modification date, not the date a photo was taken.</li>
</ul>

<h4>Sorting and arranging</h4>
<ul>
  <li>Click a column title to sort the list by it; click again to reverse the order.</li>
  <li>To read long names, drag the right edge of the <b>Current name</b>, <b>New name</b> or <b>Folder</b> column title to widen the column (if it does not fit, the list scrolls sideways). The column never gets narrower than normal, and a double click on the edge puts it back to its standard width. The width lasts until you clear the list or close the program; it is not saved.</li>
  <li>The default order is by <b>New name</b>, so the list rearranges itself as you change the rules.</li>
  <li>To select, use a click, <kbd>Ctrl</kbd>+click (to pick several) and <kbd>Shift</kbd>+click (to pick a range).</li>
  <li>The <b>⤒ ⤓</b> buttons move the selected items up or down, which helps get the numbering right. They do not work while the list is sorted by New name.</li>
  <li><b>Remove</b> (or the <kbd>Delete</kbd> key) takes the selected items out of the list, and <b>Clear</b> empties the whole list. The files on disk are not touched. What the online lookups found for those files is dropped too, and a file added again starts from scratch (<kbd>Ctrl</kbd>+<kbd>Z</kbd> brings everything back).</li>
  <li><kbd>Ctrl</kbd>+<kbd>Z</kbd> undoes the last change made to the list.</li>
</ul>

<h4>Information columns</h4>
<p>The <b>☰</b> button, at the left end of the list header, appears according to the rules in use and turns on columns with information stored in the files themselves. With the music rule, there are <b>Artist</b>, <b>Album</b>, <b>Title</b>, <b>Track</b>, <b>Year</b>, <b>Genre</b>, <b>Length</b> and <b>Format</b> (such as <code>MP3 · 320 kbps</code> or <code>FLAC · 24/96</code>); with the movie or TV show rule, <b>Resolution</b> and <b>Codec</b>; with the Insert rule using the date the photo was taken, <b>Date taken</b>. Without any of these rules, the button does not appear. Your choice is saved and comes back with the rule. Click the title of one of these columns to sort the list by it: when sorting by artist or year, the tracks of each album stay in disc and track order. Files without the information go to the end. <b>Export list</b> includes the columns that are on as well.</p>
<p><b>Limitations:</b> the information is read from the file itself, and only while the column is on. In large folders or on slow disks, the first sort by one of these columns takes a while, because every file has to be read. Resolution and codec only come from the video formats Renome can read (MKV, WebM, MP4, MOV, AVI, MPEG and FLV), and the date taken only from photos with EXIF data. With many columns on in a narrow window, the list scrolls sideways.</p>`,
  },
  {
    id: "rules",
    title: "How rules work",
    html: `
<p>Rules are applied <b>from top to bottom</b>, and each one works on the result of the one before. That is why the order matters: numbering and then changing the case does not give the same result as doing it the other way round.</p>
<ul>
  <li>The <b>checkbox</b> in the card's title turns the rule on and off without deleting it. While it is off, the rule is locked: to change its options or run a lookup, turn it on first.</li>
  <li>The up and down arrows move the rule, and the <b>×</b> removes it. Clicking the title collapses the card, which then shows a summary of what the rule does (the text replaced, the pattern used, how many items were found).</li>
  <li>The longer rules (movie, TV show, music, book, comic, photo and subtitle) are split into blocks with titles, such as <b>Name</b>, <b>Lookup</b>, <b>Files beside</b> and <b>Inside the file</b>. A long explanation shows only its first two lines; click it to read the rest.</li>
  <li>A rule with an error (an invalid expression, for example) gets a red border and is ignored until it is fixed.</li>
  <li><b>One rule by kind of file at a time</b>: the movie, TV show, music, book, comic and photo rules cannot be used together, because each one builds the whole name (the photo rule also renames videos by date) and one would undo the other's work. The subtitle rule can only be added once and only works with the movie or the TV show rule (or on its own, to fix stray subtitles); next to music, book, comic or photo, it is disabled. While one of these rules is in the list, the ones that do not go with it are unavailable in the <b>+ Rule</b> menu until it is removed (turning it off is not enough). The other rules (replace, number, insert…) work with any of them. A set saved before this restriction, with more than one of these rules, opens with only the first, and a notice says which ones were left out. For a folder with movies and TV shows mixed together, rename in two passes.</li>
  <li>An online lookup (movie, TV show, music, book or comic) can be interrupted with the <b>Stop</b> button in the progress box. What was already found is kept, and a new lookup carries on from where it stopped. The query under way finishes before stopping, which can take a few seconds.</li>
  <li><b>Pasting a link</b>: when looking up by name does not find the right item, paste the link to its page in the catalogue into the search field of the choice window, and Renome brings exactly that item. For a movie, the TMDB or IMDb link or the <code>tt…</code> code works; for a TV show, the TMDB ID or link, the IMDb link, or the AniList ID or link; for a book, an ISBN or the Open Library link; for an album (in the album field), the release's link on MusicBrainz or Discogs; for a comic, the series' link in the catalogue chosen in the rule (Comic Vine, which also takes an issue's link, GCD, MangaDex, AniList or MangaUpdates). Limitations: on Metron, only the address with the series' number works (not the one with its name); a link from a catalogue other than the rule's is refused; and a number on its own is taken as a title (only in the TV show rule does it count as an ID).</li>
</ul>
<h4>Only on files</h4>
<p>At the end of each text rule (replace, number, case, list…) there is the <b>Only on files</b> field. Left empty, the rule applies to every file. Filled in the same way as the list's filter (<code>srt</code>, <code>*.mkv</code>, <code>holiday</code>, <code>-trailer</code>, <code>&gt;700MB</code>, <code>&gt;=2024</code>), it makes the rule act only on the files that match; the others go through it unchanged. For example, to put only the subtitles in capitals, write <code>srt</code>. The rules for one kind of file (movie, TV show, music…) do not have this field, because they already choose the files they work with.</p>
<h4>Apply to</h4>
<p>Several rules ask which part of the name to act on:</p>
<ul>
  <li><b>Name (without extension)</b>: the default. In <code>photo.jpg</code>, it acts only on <code>photo</code>.</li>
  <li><b>Extension</b>: it acts only on <code>jpg</code>.</li>
  <li><b>Full name</b>: it acts on the whole <code>photo.jpg</code>.</li>
</ul>
<p>Folders have no extension: in <code>Show.2020</code>, the <code>.2020</code> is part of the name.</p>
<h4>Saving and opening rules</h4>
<p>The <b>Sets</b> button, next to <b>+ Rule</b>, keeps named sets of rules inside the program. <b>Save the current rules…</b> asks for a name and saves the set. The saved sets appear in the list in alphabetical order, with the number of rules in each, and clicking one opens it in place of the current rules. The pencil renames a set, and the bin deletes it (deleting does not touch the rules that are open). When you save with the name of a set that already exists, the program asks before replacing it. To take a set to another computer, use <b>Export to a file…</b> and <b>Import from a file…</b> (<code>.json</code> files). By default, the program also remembers the rules when it is closed.</p>
<h4>Positions</h4>
<p>When a rule asks for a position, it is counted in visible characters, starting from 1. Accented letters and emoji count as one character each.</p>`,
  },
  {
    id: "r-replace",
    title: "Replace text",
    sub: true,
    html: `
<p>Replaces one piece of text with another.</p>
${ex("holiday_photo.jpg", "holiday photo.jpg")}
<ul>
  <li><b>Find</b> and <b>Replace with</b>: to delete the text, leave "Replace with" empty. The text you type is found in whatever form it is stored in the name: <code>?</code> finds <code>？</code> and the other wide or look-alike forms some programs use in place of the characters Windows does not accept; <code>ção</code> also finds letters stored with the accent as a separate character (as macOS does); <code>fi</code> finds the ligature <code>ﬁ</code>; <code>'</code> and <code>-</code> find <code>’</code> and <code>–</code>; and invisible characters in the middle do not get in the way. If you type one of those special forms (<code>？</code>, <code>–</code>), only that form is found. The Regular expression rule, on the other hand, looks for exactly what is written.</li>
  <li><b>Match case</b>: with this option unticked, "Photo" also finds "photo" and "PHOTO".</li>
  <li><b>Only the first occurrence in each name</b>: replaces only the first time the text appears <i>in each name</i>. In <code>a_b_c</code>, replacing <code>_</code> with a space gives <code>a b_c</code>. If the text appears only once, the result is the same with or without the option.</li>
</ul>`,
  },
  {
    id: "r-regex",
    title: "Regular expression",
    sub: true,
    html: `
<p>For patterns that "Replace text" cannot reach. Groups in parentheses can be reused in the replacement with <code>$1</code>, <code>$2</code>…</p>
${ex("01 - Opening.mp3", "Opening (01).mp3")}
<p>Expression <code>(\\d+) - (.*)</code>, replaced with <code>$2 ($1)</code>.</p>
<table>
  <tr><td><code>.</code></td><td>any character</td></tr>
  <tr><td><code>\\d</code> <code>\\s</code> <code>\\w</code></td><td>a digit; a space; a letter, a digit or _</td></tr>
  <tr><td><code>*</code> <code>+</code> <code>?</code></td><td>zero or more times; one or more times; optional</td></tr>
  <tr><td><code>{2}</code> <code>{1,3}</code></td><td>exactly 2 times; from 1 to 3 times</td></tr>
  <tr><td><code>[abc]</code> <code>[^abc]</code></td><td>one of these characters; any character except these</td></tr>
  <tr><td><code>^</code> <code>$</code></td><td>the start and the end of the text</td></tr>
  <tr><td><code>( )</code></td><td>a group, reused as <code>$1</code>, <code>$2</code>…</td></tr>
  <tr><td><code>\\.</code> <code>\\(</code></td><td>a literal dot; a literal parenthesis</td></tr>
</table>
<p class="tip">If a group is followed by letters or digits, use braces: <code>\${1}a</code>. Written as <code>$1a</code>, the program looks for a group named "1a", which does not exist.</p>
<p>Named groups work too: <code>(?P&lt;year&gt;\\d{4})</code> and, in the replacement, <code>\${year}</code>.</p>`,
  },
  {
    id: "r-rearrange",
    title: "Rearrange parts",
    sub: true,
    html: `
<p>Splits the name at each separator and puts the parts back together in another order, with no need for regular expressions.</p>
${ex("Show - Episode - S01E02.mkv", "Show - S01E02 - Episode.mkv")}
<ul>
  <li><b>Separator</b>: the text that divides the parts (in the example, <code> - </code>). Spaces around each part are removed, and empty parts are dropped.</li>
  <li>The card shows the parts of the first file in the list, numbered. <b>Click a part</b> to add it to the new order.</li>
  <li><b>New order</b>: numbers stand for the parts, and everything else is kept as text. In the example, the order is <code>1 - 3 - 2</code>.</li>
  <li>Parts that do not appear in the order are removed. The order <code>2 (1)</code> applied to <code>Smith - Ann</code> gives <code>Ann (Smith)</code>.</li>
  <li>A name with fewer parts than the order asks for stays as it is.</li>
</ul>`,
  },
  {
    id: "r-list",
    title: "Names from a list",
    sub: true,
    html: `
<p>Gives each file a name taken from a list you type or paste. It is useful when no database has the work, or when the one that has it is wrong: copy the list of episodes or tracks from a website and apply it all at once.</p>
<ul>
  <li>One name per line: the 1st line goes to the 1st file in the table, the 2nd to the 2nd, and so on. The table's current order is what counts (arrange it first, by clicking the column titles or moving the files), and only the files visible with the filter are counted. Blank lines are ignored.</li>
  <li><b>Same name with another extension counts as one</b> (on in new rules): a video and its subtitles, or a photo and its RAW, take up a single line and get the same name. Each file keeps its extension, the subtitle keeps its language (<code>Name.en.srt</code>) and the editing file keeps the photo's extension (<code>Name.CR2.xmp</code>).</li>
  <li><b>Fill in with the current names</b> (shown when the box is empty): copies the names in the table into the box, in the table's order. Then just edit the ones that should change; those left as they are do not change.</li>
</ul>
${ex("File 01.mkv", "First Episode.mkv")}
<p>Each file keeps its extension. If a line ends with the same extension as the file (<code>First Episode.mkv</code>), it is not repeated. Below the card you see how many names there are for how many files; with fewer names, the last files stay as they are.</p>
<p>With <b>Only on files</b> filled in, the order counts only the files that match. In that case, the fill-in button goes away and the card shows only how many names there are.</p>
<p><b>Limitations</b>: one file more or less in the table shifts all the names after it, so check the preview before renaming. With subtitles next to the videos, turn on <b>Same name with another extension counts as one</b> or write <code>mkv</code> in <b>Only on files</b>.</p>`,
  },
  {
    id: "r-case",
    title: "Upper / lower case",
    sub: true,
    html: `
<ul>
  <li><b>lowercase</b>: <code>A Day at the Beach</code> → <code>a day at the beach</code></li>
  <li><b>UPPERCASE</b>: → <code>A DAY AT THE BEACH</code></li>
  <li><b>Sentence case</b>: → <code>A day at the beach</code></li>
  <li><b>Title Case Every Word</b>: → <code>A Day At The Beach</code></li>
  <li><b>Title Case, except of/the/and…</b>: → <code>A Day at the Beach</code>. Short linking words (of, the, and, a, at, in, de, da, del, la, y…) stay in lowercase, unless they start the name or a part of it (after <code> - </code>, <code>:</code> or <code>(</code>).</li>
</ul>
<p>In both "Title Case" modes, Roman numerals stay in capitals (<code>Fase III</code>, <code>Part II</code>), and words with capitals in the middle stay as they are (<code>iPhone</code>, <code>McDonald's</code>).</p>
<p><b>Keep as written</b> (works in any mode): words, separated by commas, that stay exactly as they are in the name. You can type them in any case: with <code>swat</code>, <b>lowercase</b> turns <code>SWAT Kats - S01E01</code> into <code>SWAT kats - s01e01</code>. Only whole words count (<code>swa</code> does not catch <code>SWAT</code>). The field starts empty.</p>
<p>To change only the extension, use "Apply to: Extension".</p>`,
  },
  {
    id: "r-insert",
    title: "Insert",
    sub: true,
    html: `
<p>Adds something to the name.</p>
<h4>What</h4>
<ul>
  <li><b>Text</b>: a fixed text.</li>
  <li><b>Current date</b>: today's date.</li>
  <li><b>File modification date</b>.</li>
  <li><b>Date the photo was taken</b>: read from the photo's EXIF data (JPEG, HEIC, PNG, WebP, TIFF and RAW formats). Photos without that date stay as they are, unless the option <b>"Without that date, use the modification date"</b> is ticked. Videos are not read yet.</li>
  <li><b>Folder name</b>: the name of the folder the file is in.</li>
</ul>
${ex("IMG_1234.jpg", "2024-07-15 IMG_1234.jpg")}
<h4>Date format</h4>
<table>
  <tr><td><code>%Y</code> <code>%y</code></td><td>the year with 4 or 2 digits (2024, 24)</td></tr>
  <tr><td><code>%m</code> <code>%d</code></td><td>the month and the day (07, 15)</td></tr>
  <tr><td><code>%H</code> <code>%M</code> <code>%S</code></td><td>the hour, minutes and seconds</td></tr>
  <tr><td><code>%j</code></td><td>the day of the year (001–366)</td></tr>
</table>
<p>For example, <code>%Y-%m-%d %H.%M.%S</code> gives <code>2024-07-15 14.32.10</code>. A <code>/</code> in the format becomes <code>-</code>, because file names cannot contain slashes.</p>
<h4>Where</h4>
<ul>
  <li><b>At the start</b> or <b>At the end</b> of the name (before the extension).</li>
  <li><b>At position</b> N: before the Nth character (1 = at the start).</li>
  <li><b>At position (counting from the end)</b> N: N characters before the end (0 = at the end; 1 = before the last character).</li>
</ul>`,
  },
  {
    id: "r-number",
    title: "Number",
    sub: true,
    html: `
<p>Numbers the files in the order of the list.</p>
${ex("beach.jpg", "Trip 01.jpg")}
<ul>
  <li><b>Template</b>: the new name, which can use these variables:
    <ul>
      <li><code>{n}</code>: the number;</li>
      <li><code>{name}</code>: the current name (without the extension);</li>
      <li><code>{folder}</code>: the name of the folder the file is in.</li>
    </ul>
    Examples: <code>Trip {n}</code>, <code>{name} - {n}</code>, <code>{folder} {n}</code>.</li>
  <li><b>Start</b> and <b>Step</b>: 1 and 1 give 1, 2, 3…; 10 and 10 give 10, 20, 30…; a negative step counts backwards.</li>
  <li><b>Digits</b>: pads the number with leading zeros (with 2 digits: 01, 02… 10).</li>
  <li><b>Restart numbering in each folder</b>: the count starts over in each folder.</li>
  <li><b>Same name with another extension counts as one</b> (on in new rules): in the same folder, <code>movie.mkv</code> and its subtitles (<code>movie.srt</code>, <code>movie.en.srt</code>), or a photo with its RAW and its edits (<code>IMG_1.jpg</code>, <code>IMG_1.CR2</code>, <code>IMG_1.CR2.xmp</code>), get the same number. The <code>.nfo</code> and the images that Jellyfin, Plex and Kodi keep next to the video (<code>movie-thumb.jpg</code>, <code>-poster</code>, <code>-fanart</code>…) go along with it too. The subtitle keeps its language, the image keeps its <code>-thumb</code> and the editing file keeps the photo's extension.</li>
</ul>
<p>Numbering follows the order of the list and counts only the files visible with the filter. When the list is sorted by New name, numbering follows the order of the current names. To control the order, sort by another column or use the ⤒ ⤓ buttons.</p>`,
  },
  {
    id: "r-remove",
    title: "Remove characters",
    sub: true,
    html: `
<ul>
  <li><b>Repeated and leading/trailing spaces</b>: <code>  my   holiday  photo </code> → <code>my holiday photo</code>. It also removes invisible characters (zero-width space, invisible hyphen, text direction marks).</li>
  <li><b>All spaces</b>: → <code>myholidayphoto</code></li>
  <li><b>Accents</b>: <code>Café</code> → <code>Cafe</code>. It also works on special letters, as in <code>Ørsted</code> → <code>Orsted</code>, <code>Straße</code> → <code>Strasse</code> and <code>Łódź</code> → <code>Lodz</code>.</li>
  <li><b>Digits</b>: <code>photo123</code> → <code>photo</code></li>
  <li><b>Number at the start</b>: removes the track number at the beginning of the name and the separator after it: <code>01 - Song</code>, <code>01. Song</code> and <code>1-05 Song</code> become <code>Song</code>. Only numbers of up to three digits are removed, so years (<code>1999 Trip</code>) and dates (<code>2024-07-15 Beach</code>) stay, as does a name that is just the number.</li>
  <li><b>Characters</b>: each character you type is removed wherever it appears; <code>_#</code> removes every <code>_</code> and <code>#</code>. Each one also removes its other forms, as in Replace text (<code>?</code> removes <code>？</code>, and <code>ç</code> removes a ç stored with the accent as a separate character).</li>
  <li><b>Limit to</b> N characters: cuts the name (without the extension) after N characters and removes any spaces and dashes left at the end. Useful for car stereos, USB sticks and old programs that do not accept long names. With 0, there is no limit. Careful: two long names that differ only at the end can become the same, and the conflict shows in the list.</li>
</ul>`,
  },
  {
    id: "r-convert",
    title: "Convert characters",
    sub: true,
    html: `
<p>Swaps characters for others, without deleting anything.</p>
<ul>
  <li><b>Fix broken accents</b>: names created on one system and read with another encoding end up with their accents replaced by pairs of symbols, such as <code>CoraÃ§Ã£o</code>, <code>SÃ£o JoÃ£o</code> and <code>donâ€™t</code>. This option brings back the right text: <code>Coração</code>, <code>São João</code>, <code>don’t</code>. A name that is already right stays as it is.</li>
  <li><b>Other alphabets in Latin letters</b>: Cyrillic (Russian, Ukrainian, Serbian…) and Greek become Latin letters, according to how they are pronounced: <code>Кино</code> → <code>Kino</code>, <code>Щедрик</code> → <code>Shchedrik</code>, <code>Ελλάδα</code> → <code>Ellada</code>. The rest of the name does not change. Japanese, Chinese, Arabic and other writing systems are not converted.</li>
  <li><b>Split words run together</b>: puts a space before each capital letter that starts a new word: <code>MySummerTrip</code> → <code>My Summer Trip</code>, <code>HTMLForBeginners</code> → <code>HTML For Beginners</code>. Numbers stay with their word (<code>S01E02</code> does not change). Names with capitals in the middle on purpose are split too (<code>McDonald</code> → <code>Mc Donald</code>, <code>iPhone</code> → <code>i Phone</code>), so check the preview.</li>
  <li><b>Web-safe name</b>: keeps only unaccented letters, numbers and dots, with <code>-</code> or <code>_</code> between the words: <code>Férias em São Paulo (2024)</code> → <code>Ferias-em-Sao-Paulo-2024</code>. Useful for uploading files to websites, FTP servers and old devices. It also converts Cyrillic and Greek; letters from other writing systems are removed. If nothing is left, the name becomes empty and the list shows the error.</li>
</ul>
<p><b>Limitations</b>: only the most common fault is fixed (UTF-8 text read as Latin-1 or Windows-1252). Names whose accents turned into <code>?</code> or <code>�</code> have lost the letter for good and cannot be fixed. A name that mixes right and broken letters in the same word may stay as it is.</p>
<p>To fix names that came from tags, put this rule below the Music rule.</p>`,
  },
  {
    id: "r-removeRange",
    title: "Remove range",
    sub: true,
    html: `
<p>Deletes a stretch of the name, defined by where it starts and where it ends.</p>
<ul>
  <li><b>From</b>: the start of the name, a position, or the first time a text appears.</li>
  <li><b>To</b>: the end of the name, a position, or a text (searched for after the starting point).</li>
  <li><b>Also remove the delimiter texts</b>: whether the start and end texts themselves are deleted too.</li>
</ul>
${ex("Movie [1080p] (2020).mkv", "Movie  (2020).mkv")}
<p>In the example: from the text <code>[</code> to the text <code>]</code>, removing the delimiters. The texts are case-sensitive. If one of them does not appear in the name, the name stays as it is.</p>`,
  },
  {
    id: "r-charAt",
    title: "Character at position",
    sub: true,
    html: `
<p>Replaces or deletes the character at a position.</p>
<ul>
  <li><b>Position</b>: counted from 1. With <b>Count from end</b>, 1 is the last character.</li>
  <li><b>Only if it is</b>: the name only changes if the character at that position is this one (empty = any character). Upper and lower case are treated as the same, unless <b>Match case</b> is ticked.</li>
  <li><b>Replace with</b>: the new character. Left empty, the character is deleted.</li>
</ul>
${ex("_photo.jpg", "photo.jpg")}
<p>In the example: position 1, only if it is <code>_</code>, replace with nothing.</p>`,
  },
  {
    id: "r-extension",
    title: "Extension",
    sub: true,
    html: `
<ul>
  <li><b>lowercase</b> / <b>UPPERCASE</b>: <code>photo.JPG</code> → <code>photo.jpg</code></li>
  <li><b>Set</b>: changes the extension to another one (<code>jpeg</code> → <code>jpg</code>). The file is not converted; only the name changes.</li>
  <li><b>Remove</b>: takes the extension off.</li>
  <li><b>From the content</b>: looks at the first bytes of each file and gives it the extension of what it really is. A <code>.jpg</code> that is actually a PNG becomes <code>.png</code>; a <code>.cbz</code> that is a RAR becomes <code>.cbr</code> (and a <code>.rar</code> with only images becomes <code>.cbz</code> when it is a zip); a file without an extension gets one. Extensions that already suit that content are kept: a camera RAW (<code>.nef</code>, <code>.cr2</code>) is TIFF inside but does not become <code>.tif</code>; a <code>.m4b</code> does not become <code>.m4a</code>; and what is in UPPERCASE stays in UPPERCASE. In a name like <code>tool_1.0_x86[0]</code>, what comes after the last dot is not an extension, so the new extension is added at the end. When the name already has, before the wrong extension, another one that suits the content, the wrong one is simply removed: <code>movie.nfo.pdf</code> that is text becomes <code>movie.nfo</code>, and <code>photo.png.jpg</code> that is a PNG becomes <code>photo.png</code>. The inner extension is kept only if the file really is of that type: <code>data.json.pdf</code> only becomes <code>data.json</code> if the content is valid JSON, and the same goes for XML, HTML, subtitles and playlists; free-text formats (<code>.txt</code>, <code>.nfo</code>, <code>.csv</code>, <code>.log</code>) accept any text.</li>
</ul>
<p>Text files are handled separately: they only change when the name says they are of a format that is not text (<code>.pdf</code>, <code>.jpg</code>, <code>.mp3</code>…). In that case, they become <code>.txt</code>, or <code>.html</code>, <code>.xml</code>, <code>.svg</code>, <code>.json</code>, <code>.srt</code>, <code>.vtt</code>, <code>.ass</code> or <code>.m3u8</code> when the beginning of the file shows which one it is. A <code>.csv</code>, a <code>.md</code>, a <code>.log</code> or a text file without an extension (<code>README</code>) stays as it is.</p>
<p><b>Limitations:</b> Renome recognises images, audio, video, PDF, books (EPUB, MOBI, FB2, DjVu), archives, Office and LibreOffice documents, fonts and text. Old Office documents (<code>.doc</code>, <code>.xls</code>), programs and databases are not recognised and stay as they are. Among text files, only the types listed above are told apart: a CSV named <code>.pdf</code> becomes <code>.txt</code>. Nothing is converted: the rule only fixes the name.</p>
<p>This rule does not affect folders.</p>`,
  },
  {
    id: "r-movie",
    title: "Movie (TMDB)",
    sub: true,
    html: `
<p>Gives each movie the official name it has on <b>TMDB</b> (themoviedb.org), in the format Jellyfin recognises. To use it, you need a <b>TMDB API key</b>, which is free and is entered in the Options.</p>
${ex("Movie.Name.2001.1080p.BluRay.x264.mkv", "Movie Name (2001) [tmdbid-12345].mkv")}
<div class="notice">
<p><b>Before using it: file names matter</b></p>
<p>The movie is looked up by the <b>title</b> and the <b>year</b> in the file's name. Names full of release marks (<code>Movie.Name.2001.1080p.BluRay</code>) work well, because those marks are dropped. But a name without the title (<code>movie1.mkv</code>), with only initials or abbreviations, or with the title in a language other than TMDB's, is not found or goes to review; and without the year, movies with the same name get mixed up.</p>
<p>If your files are far from that, put the rules that fix the name above this one (<b>Replace text</b>, <b>Remove range</b>, <b>Regular expression</b>): the lookup uses the name as it comes out of them, and the <b>New name</b> column shows the result before you rename.</p>
</div>
<ol>
  <li>Add the rule and click <b>Search TMDB</b>. The program takes the title and year from each file's name (dots become spaces, and brackets, parentheses and marks such as 1080p, BluRay and x264 are dropped) and searches TMDB.</li>
  <li>When the title and year match beyond doubt, the movie is chosen automatically (a <b>✓</b> appears next to the new name). When there is doubt (<b>?</b>), the review window opens: click the right movie (or press 1 to 9). The file's year may be one year before or after the year on TMDB; the program takes that into account.</li>
  <li>If no result fits, correct the title or the year in the window's search field, or pick <b>None of these</b> (<b>✕</b>: the file stays as it is).</li>
</ol>
<ul>
  <li><b>Template</b>: can use <code>{title}</code>, <code>{original}</code> (the original title), <code>{year}</code> and <code>{id}</code>. The default is <code>{title} ({year}) [tmdbid-{id}]</code>.</li>
  <li>There are also fields read from inside the video: <code>{resolution}</code> (<code>2160p</code>, <code>1080p</code>, <code>720p</code>, <code>576p</code>, <code>480p</code>; a movie cropped wider, such as 1920×800, is still <code>1080p</code>) and <code>{video codec}</code> (<code>H.264</code>, <code>HEVC</code>, <code>AV1</code>, <code>VP9</code>, <code>MPEG-4</code>). They are read from MKV, WebM, MP4, MOV, M4V, AVI, MPG, VOB and FLV (by content, even with the wrong extension), without reading the whole video, and also from half-downloaded files; in other formats (TS, WMV, RealMedia, ISO) they are left empty. Subtitles get the values of the video they belong to. Use them inside an optional part: <code>{title} ({year})&lt; - {resolution}&gt;</code> gives <code>Movie (2010) - 1080p.mkv</code>, the name Jellyfin uses to keep several versions of the same movie (with <b>Create a folder for each movie</b>, the versions stay together in a folder without the resolution in its name).</li>
  <li><b>More fields</b> from TMDB: <code>{genre}</code>, <code>{genres}</code> (up to three), <code>{country}</code>, <code>{language}</code> (the original one, such as <code>en</code>), <code>{runtime}</code> (in minutes), <code>{certification}</code> (the age rating of the country of the language chosen for titles: <code>en-GB</code> gives the British one), <code>{director}</code>, <code>{studio}</code>, <code>{collection}</code> and the release date. For dates there are <code>{date}</code> (<code>2010-05-03</code>), <code>{month}</code> (<code>05</code>), <code>{day}</code> and the month's name, in the language the field is written in: <code>{month name}</code> gives <code>May</code>, <code>{nome do mês}</code> gives <code>maio</code> and <code>{nombre del mes}</code> gives <code>mayo</code>. From the file's name come <code>{edition}</code> (Director's Cut, Extended, Unrated, IMAX…), <code>{source}</code> (BluRay, Remux, WEB-DL, WEBRip, HDTV, DVD…) and <code>{release group}</code> (the release group: the <code>-GROUP</code> at the end of a name that has the source or the resolution). Limitation: the TMDB fields only arrive right after the lookup (one more query per movie), and country and studio come written as on TMDB, usually in English.</li>
  <li><b>What is already beside it</b>: if the video has a <code>.nfo</code> with the same name (or the folder has a <code>movie.nfo</code>), like the ones Renome, Jellyfin, Kodi and Emby write, the TMDB ID in it says which movie it is, with no lookup by name. If there is only the IMDb ID, or a TMDB or IMDb link in the text (as in a release's notes), TMDB is queried with it.</li>
  <li><b>Optional parts</b>: a part between <code>&lt; &gt;</code> appears only when every field inside it has a value (the <code>&lt; &gt;</code> signs do not go into the name). <code>&lt;{year} - &gt;{title}</code> gives <code>2010 - Title</code>, or just <code>Title</code> when the year is not known.</li>
  <li><b>Fallback</b>: <code>{a|b}</code> uses the first field that has a value. <code>{title|year}</code> gives the title, or the year when there is no title. There can be more than two options (<code>{a|b|c}</code>), and the fallback also works inside an optional part.</li>
  <li><b>Digits</b>: <code>{field:N}</code> writes numbers with N digits. <code>{a:3}</code> gives <code>005</code> instead of <code>05</code>, and <code>{a:1}</code> gives <code>5</code>, with no leading zeros. Numbers with decimals (<code>12.1</code>) and with the disc before the track (<code>1-05</code>) stay as they are, and text without a number does not change.</li>
  <li><b>Replace ":" with</b>: Windows does not accept colons in names; by default they become <code> - </code>. Slashes become hyphens, and <code>? * &lt; &gt; |</code> are removed.</li>
  <li>Only videos, subtitles and folders are looked up and renamed. Images, <code>.nfo</code> files and other files in the list keep their names, except those with the movie's name or that go along with it to the new folder (see below). Subtitles with the same name as the movie get the same choice. They keep their language and the <b>forced</b> (only lines in another language), <b>sdh</b>/<b>cc</b> (for the deaf and hard of hearing) and <b>foreign</b> marks at the end of the name, in the format Jellyfin, Plex and Kodi recognise: <code>Movie Name (1999) [tmdbid-12345].pt-BR.forced.srt</code>. A mark written with a dash, underscore or space (<code>Movie-forced.srt</code>) becomes <code>.forced</code>.</li>
  <li><b>Create a folder for each movie</b>: the movie and its subtitles go into a folder with the new name, as Jellyfin recommends: <code>Movies/Movie Name (1999) [tmdbid-12345]/Movie Name (1999) [tmdbid-12345].mkv</code>. A movie already in the right folder is not moved again. The new folder is created next to the old one, not inside it, when the movie is in a folder with its name in another format (<code>Movie.Name.1999.1080p</code>), in a folder with the same name as the video (a release with the title in another language, such as <code>Movie.Name.1999.1080p/Movie.Name.1999.1080p.mkv</code>), or in a folder of any name that holds only the movie and what usually comes with one (subtitles, images, <code>.nfo</code>, <code>.txt</code>, extras and release adverts; see below and also <b>Old folders that keep files</b>, in Preview and conflicts). Undoing brings the files back and deletes the folder if it ends up empty.</li>
  <li>What a media server left in the movie's folder (<code>backdrop.jpg</code>, <code>poster.jpg</code>, <code>movie.nfo</code>, <code>extrafanart/</code>) goes along to the new folder, also when sending to another folder. Only what a player uses goes: subtitles, <code>.nfo</code> and images with the names Jellyfin and Kodi read (<code>poster</code>, <code>folder</code>, <code>fanart</code>, <code>backdrop</code>, <code>logo</code>, <code>landscape</code>, <code>banner</code>, <code>clearart</code>, <code>disc</code>, <code>thumb</code>…); other texts and images (the release's notes, a "Blu-ray" badge) stay in the old folder. Files with the movie's name (<code>Name.nfo</code>, <code>Name-poster.jpg</code>) get the new name. Limitation: this only applies to files in the list and to a folder that belongs to the movie alone (with its name, or with only the movie and what usually comes with it); in a folder with other things, only the files with the movie's name go along.</li>
  <li><b>Extras</b>: videos in a subfolder such as <code>Making Of</code>, <code>Behind The Scenes</code>, <code>Trailers</code>, <code>Featurettes</code>, <code>Deleted Scenes</code>, <code>Interviews</code> or <code>Extras</code>, or whose name starts with <code>Making of</code> followed by the title, or ends the way Jellyfin and Plex ask (<code>-trailer</code>, <code>-behindthescenes</code>, <code>-featurette</code>, <code>-deleted</code>, <code>-interview</code>), are not looked up as movies. They go, with the name they have, to the matching extras folder inside the movie's new folder: <code>behind the scenes</code>, <code>trailers</code>, <code>featurettes</code>, <code>deleted scenes</code>, <code>interviews</code> or <code>extras</code>. Jellyfin and Plex show these videos as the movie's extras; Kodi only reads the <code>extras</code> folder. In the list, they show the <b>extra</b> tag.</li>
  <li><b>Release adverts</b>: link shortcuts (<code>.url</code>), a "read me" with links (<code>README.txt</code>, <code>INFO.txt</code>), texts that teach how to use torrents or to seed (<code>How to seed.txt</code>) and videos under 100 MB or images named after a website (<code>SITE.COM.mp4</code>) are not looked up and do not go along with the movie. In the list, they show the <b>advert</b> tag and stay in the old folder, which is renamed <code>Movie Name (1999) [tmdbid-12345] (additional files)</code>. With <b>Move to another folder</b>, that folder stays where it was, with that name, and the adverts never reach your library. Nothing is deleted unless you turn on <b>Send the release's advertisements to the Trash</b>: then, after the movie is moved, those files go to the system Trash, and the old folder goes whole when only they are left in it (if any other file remains, it keeps "(additional files)" in its name). In the list, the tag becomes <b>advert → Trash</b>, and the confirmation always mentions it. Before sending anything to the Trash, Renome checks each file again, and a folder with anything else in it never goes whole. Limitations: <b>undo</b> brings the movie back but does not take anything out of the Trash (restore the files from there); the option does not apply to <b>Copy to</b>; a <code>.txt</code> of yours with one of those names and with links is treated as an advert too; and an advert video over 100 MB, or with a name that is not a website's, is treated as any other video, and the folder no longer counts as belonging to the movie alone.</li>
  <li>To remove accents, add the <b>Remove characters → Accents</b> rule after this one.</li>
</ul>
<h4>Metadata (.nfo and poster)</h4>
<p>With <b>Save .nfo and poster next to the movie</b>, when renaming, the program creates the file <code>Name (year) [tmdbid-…].nfo</code> and the poster next to each video and, if you want, the background image (fanart) and the movie's logo too. Inside the movie's folder, the images are called <code>poster.jpg</code>, <code>fanart.jpg</code> and <code>logo.png</code>; outside a folder of its own, they carry the movie's name in front (<code>…-poster.jpg</code>). Jellyfin, Kodi and Emby read these files.</p>
<p>The <code>.nfo</code> holds everything TMDB has and Jellyfin can read: title and original title, year and release date, plot and tagline, runtime, rating and number of votes, the age rating of the country of the chosen language (for example, GB-12A), genres, keywords (as tags), countries, studios, collection (for example, "Collection Name"), YouTube trailer, directors, writers, cast with characters and photos, producers, composer, and the TMDB and IMDb IDs. The movie file is not changed, existing files are not replaced, and <b>undoing</b> the rename deletes what was created.</p>
<p>Movies whose <b>names are already right</b> get the metadata too: the Rename button includes them in its count, and the confirmation says so. If the name already has <code>[tmdbid-…]</code>, the movie is recognised directly by its ID, with no lookup. This way you can complete an already organised library with .nfo files and images.</p>
<h4>Details inside the video</h4>
<p>With <b>Write the details and cover inside the video</b>, when renaming, the program writes into <b>MKV</b> and <b>MP4</b> videos the same information as the <code>.nfo</code>: title, original title, tagline, release date, plot, genres, keywords, countries, studios, age rating, TMDB rating, directors, writers, producers, composers, up to 20 actors with their characters, the collection and the movie's place in it, the trailer link, the IMDb and TMDB codes, the poster as the cover and the background image, in the way players (VLC, Kodi, Infuse, the one on your phone) and media servers read them. Videos whose names are already right get the details too.</p>
<p>Two options come with it:</p>
<ul>
  <li><b>Remove the details that came in the video first</b>: removes what the file already had (titles with a website's name, comments, adverts, old covers and images, the names of whoever encoded it). The <b>fonts</b> used by styled subtitles (ASS, common in anime), each track's technical data (bit rate, duration) and the <b>chapters</b> are kept.</li>
  <li><b>Name the audio and subtitle tracks</b>: each track gets the name of its language, written in that language, with the region when it matters, and what the track is: <code>Português (Brasil)</code>, <code>English – SDH</code>, <code>Español (Latinoamérica) – Forzada</code>, <code>English – Commentary</code>. The language comes from the track itself; when the track does not say ("und"), it comes from the track's old name, and the track then says it. Forced subtitles, subtitles for the deaf and commentary tracks marked only in the old name also get the right flag in the MKV. When two tracks would end up with the same name (two Portuguese dubs, two English subtitles), they are told apart by what the old name said besides the language (<code>Português – Dublagem clássica</code> and <code>Português – Redublagem</code>; or who made the subtitle), then by channels and format (<code>English – 5.1 DTS</code>, <code>English – ASS</code>) and, if nothing tells them apart, by a number (<code>Español – 1</code>, <code>Español – 2</code>). Website addresses and @handles are always removed. The video track is left without a name.</li>
</ul>
<p>The video is <b>not rewritten</b>: only the details change, in seconds, even for a 20 GB movie. In MKV, the new details (and the fonts and attachments that stay) go to the end of the file, and the old ones become empty space; the track names are replaced where they are. In MP4, the video's index is rewritten in the same place when it fits, or else at the end of the file. Before changing anything, the program saves every byte it alters, and undoing puts the file back exactly as it was.</p>
<p><b>Limitations:</b> it only works with complete MKV, WebM and MP4 files (including M4V and MOV); AVI, MPEG, TS and other formats stay as they are, with a notice. <b>The actors' photos do not go</b> inside the video, only their names. <b>Jellyfin, Kodi and Emby prefer the <code>.nfo</code> and their own lookups</b>: the details inside the video are more useful to players such as VLC and Infuse and to a video copied somewhere on its own. MP4 has no place for the background image or for the characters; the cast, directors and writers go in the field Apple TV and Infuse read, and the original title, tagline, collection, trailer and keywords go in fields of their own that few players show. In MKV, the rating goes from 0 to 5 (TMDB's divided by 2), as the format asks. In an MKV with no room at the start to point to the new details, the file's index goes to the end as well, and only the path to it stays at the start (as mkvpropedit does). The title shown at the top of some players (the MKV's "segment title") and the track names are only replaced if they fit where they are: if the title does not fit, the old one is erased and the player shows the title from the tags; if the names do not fit, the tracks stay as they were and the rest is written. When there is only one track of a language, what the old name said besides the language is not kept (there is nothing to tell apart); from a track of unknown language, the words that are not a website's are kept. The clean-up does not touch chapter names. With the clean-up or a new cover, the attached fonts are copied to the end of the file, which grows by their size (the old ones become empty space). An MP4 whose index went to the end no longer starts playing before it has finished downloading when streamed over the internet (on the computer, nothing changes). Undo only works as long as the video has not been changed by another program. The details come from TMDB in the language chosen in the Options; if TMDB has no poster, the video gets no cover.</p>
<h4>Subtitles</h4>
<p>With <b>Download subtitles</b>, the program searches <b>OpenSubtitles.com</b>, <b>SubDL</b> and <b>SubSource</b> for subtitles for the movies already identified, and downloads the chosen ones <b>when renaming</b>, already with the video's new name and in the format Jellyfin, Plex and Kodi recognise: <code>Movie Name (1999).en.srt</code> (or <code>.sdh.srt</code> when it is for the deaf and hard of hearing).</p>
<ol>
  <li>In <b>Options → Subtitles</b>, enter the OpenSubtitles API key (and, to download more subtitles a day, your account's username and password), the SubDL key and/or the SubSource key. They are all free. SubSource searches by the movie's IMDb number, which the program asks TMDB for; so it is only used when the TMDB key is entered too.</li>
  <li>In <b>Languages</b>, write the languages in the order you prefer, separated by commas: <code>en, pt-BR</code>. A two-letter code with or without the country (<code>pt-BR</code>, <code>pt-PT</code>, <code>es</code>, <code>es-MX</code>) or a three-letter one (<code>por</code>, <code>eng</code>) works.</li>
  <li>After <b>Search TMDB</b>, click <b>Search subtitles</b>. Searching does not use up the download quota. The review window shows, for each video and each language (with the language's full name), the chosen subtitle and the alternatives. Each subtitle's name is that of the video it was made for, so it is often in English even for a subtitle in another language. Change the choice if you like, or select <b>Don't download</b>.</li>
  <li>Click <b>Rename</b>. Videos whose names are already right get the subtitles too (the button includes them in its count).</li>
</ol>
<ul>
  <li><b>Which comes first</b>: the one marked with <b>★</b>, made for this very file (OpenSubtitles recognises the video by a "fingerprint" taken from its beginning and end, without uploading the file); then those of the same release indicated by the file's name (group, WEB or Blu-ray, resolution, codec); an extended or uncut version, when only one side is, drops back. Finally come the most downloaded, compared only with those from the same service (OpenSubtitles' numbers are much larger, and SubDL gives none). On a tie, the OpenSubtitles one without ★ goes later, to spare its few daily downloads. Subtitles for the deaf rank a little behind the others.</li>
  <li><b>What it has</b>: a language that already has a subtitle next to the video, with its name (<code>Movie.en.srt</code>, <code>Movie.eng.srt</code>), is skipped. A language that exists only as a subtitle track inside the MKV (forced ones do not count) appears in the review as <b>has it inside the video</b>, with <b>Don't download</b> chosen; if you also want the subtitle in a file next to it, pick one from the list. A subtitle marked only as <code>pt</code> counts for both <code>pt-BR</code> and <code>pt-PT</code>.</li>
  <li><b>Length</b>: after downloading, the program compares the end of the last line with the video's length. If the subtitle ends more than a minute after the video ends, or before its halfway point, it belongs to another version (another cut or another speed), and the next one in the list is tried; if none matches, the first is saved anyway, with a notice. In a pack with several subtitles (like SubDL's), the one for the right episode is chosen and, among the rest, the one whose name is closest to the video's.</li>
  <li><b>Quota</b>: if the OpenSubtitles quota runs out partway, the missing subtitles are searched for on SubDL, in the same language. When the downloads left for the day are not enough for all of them, the languages are downloaded in the order they were asked for (the first is the most important) and, for the last ones, SubDL's comes first when it exists, to save the quota for subtitles only OpenSubtitles has; those that cannot be downloaded are listed in a notice. The review window shows how many downloads are left for the day (with an account).</li>
  <li>Subtitles are saved in UTF-8 (those in Windows-1252, common in Portuguese, are converted). A subtitle that already exists with the same name is never replaced. <b>Undoing</b> the rename deletes the downloaded subtitles.</li>
</ul>
<p><b>Limitations:</b> OpenSubtitles limits daily downloads: 5 without an account and from 10 with a free account (more with a VIP account); the SubDL and SubSource limits are set by them. Without the ★, the subtitle may be ahead of or behind your file, especially if it is from another release, and the quality of the translation depends on whoever uploaded it. Subtitles split into more than one file (CD1, CD2) and machine-translated subtitles are left out. Only the subtitle tracks of MKV files are considered, not those of MP4. Only the movie's TMDB number, the languages and the video's fingerprint are sent (to SubSource, the IMDb number; to OpenSubtitles, the username and password), never the file's name.</p>
<h4>Missing movies of the collection</h4>
<p>With <b>Show the collection's missing movies</b> (on by default), when a chosen movie belongs to a collection on TMDB (a trilogy, a franchise), the list gets faded rows for the collection's other released movies that are not in it, like <code>1999 · Title</code>, with the release date and in the order they came out. These rows are only a notice, like missing episodes: they do not count and are not renamed. <b>Click the total</b> in the bottom bar to save the list to a CSV file (collection, title and release). To find out the collection, the program makes one more TMDB query per movie and one per collection.</p>
<p>TMDB decides what belongs to a collection: sometimes spin-offs are left out, and sometimes movies you would not consider part of it are included.</p>
<h4>Limitations</h4>
<ul>
  <li>The movie is looked up by the title and year in the file's name. Heavily abbreviated names, names with only initials or with the title in another language may not be found; in that case, correct the title in the review.</li>
  <li>Movies with the same name (remakes, for example) are only told apart by the year; without the year in the name, the choice usually goes to review.</li>
  <li>Rare, regional or very recent movies may not be on TMDB, or may be there without a translation, plot or poster.</li>
</ul>
<p class="tip">Only the title and year searched for (and, for collections, the movie's TMDB number) are sent to TMDB, never the file's full name or its folders.</p>`,
  },
  {
    id: "r-series",
    title: "TV show (TMDB, AniList)",
    sub: true,
    html: `
<p>Gives each episode the official name it has on <b>TMDB</b>, with the season, the number and the title, in the format Jellyfin recognises. It uses the same API key as the movie rule.</p>
${ex("Show.Name.S01E03.720p.WEB-DL.mkv", "Show Name (2008) - S01E03 - Episode Title.mkv")}
<div class="notice">
<p><b>Before using it: file names matter</b></p>
<p>Each file is matched to an episode by what its name says. The show's name can come from the <b>Show</b> field, but the episode cannot: the file's name must have <b>the season and episode numbers</b> (<code>S01E03</code>, <code>1x03</code>; the season can also come from the folder) <b>or the episode's title</b>. A name with neither (<code>Series Name - part A.mkv</code>, <code>video_0042.mkv</code>) is not found and goes to review, where the choice is made by hand.</p>
<p>If your files are far from that, put the rules that fix the name above this one (<b>Replace text</b>, <b>Rearrange parts</b>, <b>Regular expression</b>, <b>Number</b>): the lookup uses the name as it comes out of them.</p>
</div>
<ol>
  <li>In the <b>Show</b> field, type the name or the TMDB ID, or paste the link to the show's page (<code>themoviedb.org/tv/1396-…</code>). Then only that show's files are looked up; those whose names point to another show (or carry another show's <code>[tmdbid-…]</code>) stay as they are. <b>Left empty</b>, the program groups the files by the show each name points to (with the year, when the names have it, and by number, when they have <code>[tmdbid-…]</code>) and looks up one show at a time, asking when in doubt. A file without the show's name goes with the show of most files in the same folder; in a folder with no show name at all, the folder's name counts; and in a folder with several shows and no majority, it is left out (the program says how many were).</li>
  <li>Click <b>Find episodes</b>. If more than one show looks alike, choose the right one. The program downloads the full episode list and looks for the episode of each visible file.</li>
  <li>Episodes found with certainty get a <b>✓</b>. Doubtful ones (<b>?</b>) and those not found (<b>✕</b>) go to the review window.</li>
</ol>
<h4>How each episode is found</h4>
<ul>
  <li><b>By number</b>, in many formats: <code>S01E02</code>, <code>s1e2</code>, <code>1x02</code>, <code>Season 1 Episode 2</code>, <code>Ep 02</code> (with the season taken from the folder, such as <code>Season 2</code>), running numbers (<code>Show Name - 125</code>), <code>201</code> (season 2, episode 1) and air date (<code>2024.03.15</code>). Files with two episodes (<code>S01E01E02</code>, <code>S01E01-02</code>) become <code>S01E01-E02</code>. Names made only of bracketed blocks (<code>[Group][Show Name][S03E22][Title][1080p]</code>, or with <code>【】</code>) are read too: the block with the number, the show before it and the title after it.</li>
  <li><b>By title</b>: the text after the number is compared with the titles of every episode, in your language, in English and in the original language, ignoring accents, case and small spelling mistakes; Roman numerals count as numbers (<code>Part II</code> = <code>Part 2</code>). When all the seasons are in a single folder, each starting from 1 (<code>02 - Title.mkv</code>), the title decides the season. With no number at all, the title alone is enough, as long as it leaves no doubt.</li>
  <li><b>When the number and the title disagree</b> (the name says S02E08, but the title is that of S01E03), the file gets a <b>?</b>, and the review shows both options, suggesting the title's.</li>
  <li><b>Files without the show's name</b> (<code>06 - Title.mkv</code>) outside the show's folder only get the episode of their number if the title matches too (or if there is no title); otherwise, they go to review.</li>
  <li><b>Videos with two episodes</b>: in some cartoons, TMDB lists the two segments of each half hour separately (two 12-minute episodes), but the file has both together. When the video lasts about as long as two episodes (the one found and the next, or the previous one), it gets a <b>?</b>, and the review says so and suggests the pairs first (<code>S01E02-E03</code>). Limitations: this only works when TMDB gives the episodes' runtime (not with AniList), only with MKV, MP4 and AVI videos (whose length can be read) and only with pairs from the same season. An old <code>.nfo</code> for a single episode is not replaced: delete it first so the program writes a new one.</li>
</ul>
<h4>Review</h4>
<p>The review window shows what was read from the name, the suggestions (click one, press 1 to 9, or <b>Enter</b> for the first) and all the show's episodes by season, with a filter by title or number (<code>s01e03</code>). <b>Ctrl+click</b> marks more than one episode of the same season, for a file that has several episodes together. Subtitles whose names read the same way get the same choice. Only videos and subtitles are looked up; images, <code>.nfo</code> files and other files in the list stay as they are.</p>
<ul>
  <li><b>Template</b>: can use <code>{show}</code>, <code>{original}</code> (the original name), <code>{year}</code> (of the premiere), <code>{season}</code>, <code>{episode}</code> (with two digits), <code>{title}</code> and <code>{id}</code>. The default is <code>{show} ({year}) - S{season}E{episode} - {title}</code>.</li>
  <li>There are also fields read from inside the video: <code>{resolution}</code> and <code>{video codec}</code>, as in the Movie (TMDB) rule. They do not go into the names of the show's folders.</li>
  <li><b>More fields</b> from TMDB: <code>{network}</code>, <code>{genre}</code>, <code>{genres}</code>, <code>{language}</code>, <code>{country}</code>, the episode's air date and <code>{absolute}</code>, the episode's number counted from the first, without the specials (useful for anime: <code>{show} - {absolute:3}</code>). For dates there are <code>{date}</code> (<code>2010-05-03</code>), <code>{month}</code> (<code>05</code>), <code>{day}</code> and the month's name, in the language the field is written in: <code>{month name}</code> gives <code>May</code>, <code>{nome do mês}</code> gives <code>maio</code> and <code>{nombre del mes}</code> gives <code>mayo</code>. From the file's name come <code>{edition}</code>, <code>{source}</code> and <code>{release group}</code> (including the <code>[Group]</code> at the start, common in anime).</li>
  <li><b>What is already beside it</b>: a <code>tvshow.nfo</code> in the episodes' folder (or in the folder above, when they are in a season folder) says which show it is by its TMDB or IMDb ID, with no lookup by name. If you type the show in the rule, what you typed wins.</li>
  <li><b>Optional parts</b>: a part between <code>&lt; &gt;</code> appears only when every field inside it has a value (the <code>&lt; &gt;</code> signs do not go into the name). <code>{show} - S{season}E{episode}&lt; - {title}&gt;</code> only adds the dash when the episode has a title. It also works in the show folder's template.</li>
  <li><b>Fallback</b>: <code>{a|b}</code> uses the first field that has a value. <code>{title|year}</code> gives the title, or the year when there is no title. There can be more than two options (<code>{a|b|c}</code>), and the fallback also works inside an optional part.</li>
  <li><b>Digits</b>: <code>{field:N}</code> writes numbers with N digits. <code>{a:3}</code> gives <code>005</code> instead of <code>05</code>, and <code>{a:1}</code> gives <code>5</code>, with no leading zeros. Numbers with decimals (<code>12.1</code>) and with the disc before the track (<code>1-05</code>) stay as they are, and text without a number does not change.</li>
  <li>Episodes without a translation get the English title (or the original-language one), instead of something like "Episode 4".</li>
  <li>Subtitles keep their language at the end of the name: <code>….pt-BR.srt</code>.</li>
  <li>Files that do not belong to the chosen show stay as they are. Each file keeps its show, and a new lookup does not touch the ones already settled.</li>
</ul>
<h4>Show and season folders</h4>
<p>With <b>Organize into show and season folders</b>, each episode goes into the structure Jellyfin recommends: <code>Shows/Show Name (2008) [tmdbid-12345]/Season 01/…</code>. The show's folder is created next to the folder the show is already in (if the files are in <code>Show Name/Season 1</code>, the new folder goes next to <code>Show Name</code>, not inside it); with loose files, it is created inside the folder they are in. A folder counts as the show's when it has the show's name or when every video in it is an episode of that show, even under another name (<code>Show Name Complete 1080p</code>); the home folder, Downloads, Videos and the root of a disk never count. The show folder's name has a template of its own, with the same fields (the default is <code>{show} ({year}) [tmdbid-{id}]</code>; use <code>{original}</code> for the original name). Old folders left empty are deleted. If the show's old folder still has other files (extras, images, a file in conflict), it stays next to the new one and is renamed <code>Show Name (2008) [tmdbid-12345] (additional files)</code>, so the two appear together. Before renaming, the bottom bar shows <b>folder(s) with leftovers</b>, and the confirmation says which folder it is and how many files stay in it. After renaming, the old folder may seem to have disappeared (<code>Cartoons/Show Name</code>), but the files are in the new one, next to it (<code>Cartoons/Show Name (2008) [tmdbid-12345]/Season 01/…</code>): <b>nothing was deleted, only moved</b>. <b>Undo</b> puts everything back and recreates the old folders.</p>
<p>With <b>Move to another folder</b> (to a library on another disk, for example), the release folder the episodes leave behind (<code>Show.S06E01-02-03.1080p.WEB-DL</code>, holding only episodes of that show and what comes with them) stays where it was; if it still has files, it is renamed <code>Show Name (2008) [tmdbid-12345] (additional files)</code>. The <b>release's advertisements</b> (<code>.url</code> shortcuts, read-me files with links, short videos or images named after a website) do not go along with the episodes, just as with movies. With <b>Send the release's advertisements to the Trash</b>, they go to the Trash after the episodes are moved, and the old folder goes whole when only the adverts are left in it. Undo does not take those files out of the Trash.</p>
<h4>Metadata (.nfo and images)</h4>
<p>With <b>Save .nfo and images for Jellyfin</b>, when renaming, the program creates:</p>
<ul>
  <li>in the <b>show's folder</b>: <code>tvshow.nfo</code> (title, original title, year, plot, status, runtime, rating, age rating, genres, keywords, networks and studios, creators, trailer, cast with characters, and the TMDB, IMDb and TVDB IDs), <code>poster.jpg</code> and each season's poster (<code>season01-poster.jpg</code>) and, if you want, <code>fanart.jpg</code> and <code>logo.png</code>;</li>
  <li>in the <b>season's folder</b>: <code>season.nfo</code>, with the season's name and plot;</li>
  <li>next to <b>each episode</b>: a <code>….nfo</code> (title, season and number, air date, plot, runtime, rating, directors, writers and guest actors) and the thumbnail <code>…-thumb.jpg</code>.</li>
</ul>
<p>The show and season files are only created when the episodes are in a show folder (with its name, or with <code>[tmdbid-…]</code>), whether the one from before or the one the folder option creates. Episodes whose names are already right get the metadata too. Existing files are not replaced, and undo deletes what was created.</p>
<h4>Details inside the video</h4>
<p>With <b>Write the details and cover inside the video</b>, each MKV or MP4 episode gets the show's details (with the original title, genres, keywords, network, studios, age rating, cast with characters and trailer), the season, the episode's number and title, the date it aired, the plot, the rating, the directors, the writers, the guest actors, the season's poster (or the show's) and the show's background image. The options to remove the old details and to name the tracks work as for movies, with the same limitations. This does not apply to shows looked up on AniList.</p>
<h4>Subtitles</h4>
<p><b>Download subtitles</b> works as in the movie rule (see <b>Movie (TMDB)</b>), for the episodes already identified: the search is by show, season and episode, and the subtitle gets the episode's new name (<code>Show (2008) - S01E03 - Title.en.srt</code>). Limitations: it only works with TMDB (with AniList, the option goes away); a file with several episodes gets no subtitle; and a SubDL season pack is opened, but only the episode's subtitle is used, when its name says which one it is (<code>S01E03</code>).</p>
<h4>Missing episodes</h4>
<p>With <b>Show the missing episodes</b> (on by default), after the lookup the list gets faded rows for the episodes already aired that no video in the list has, like <code>S01E16 · Title</code>, with the air date. These rows appear in the episode's place, between its neighbours, and the bottom bar shows how many are missing. They are only a notice: they cannot be selected and are not counted, renamed or exported with the list. <b>Click that count</b> to save the missing episodes to a CSV file (show, season, episode, code, title and air date), which a spreadsheet can open. The window opens in the show's folder, with the show's name in the file, but you can pick another place.</p>
<p>Only seasons of which the list has at least one video are included; whole seasons you do not have do not appear. Episodes not aired yet, or without a date, do not appear either. An episode of which you only have the subtitle counts as missing.</p>
<h4>Anime on AniList</h4>
<p>In <b>Where to look</b>, the <b>AniList</b> option looks the anime up on AniList (anilist.co), with no account or key needed; TMDB and its key are not used. In the <b>Show</b> field, the AniList ID or the page's link (<code>anilist.co/anime/…</code>) works too. On AniList, each season is a separate entry, linked to the next: the program starts from the first season and joins the ones after it, in order (season 1, 2…), and the lookup does not offer the later seasons as separate shows. Movies and specials are not included. Running numbers (<code>Show - 30</code>) are counted across the seasons, as with TMDB.</p>
<ul>
  <li><b>Episode titles</b> come from the streaming services' list that AniList keeps (<code>Episode 3 - Title</code>), in English; when that list does not exist, the episode gets no title, and the title in the file's name does not help find it.</li>
  <li>The <b>air date</b> comes from AniList's airing schedule (only the last 50 dates of each season); an episode missing from it gets the date of the one before (several premiere on the same day), and the first one gets the premiere date.</li>
  <li>The show gets the name in the file when it is one of its names on AniList (a translation, for example); otherwise, it gets the English name or, failing that, the main one, in romanised Japanese.</li>
  <li><code>{id}</code> is the AniList one, and the template's <code>[tmdbid-{id}]</code> becomes <code>[anilistid-…]</code>, which the AniList plugin for Jellyfin understands. There are also the fields <code>{genre}</code>, <code>{genres}</code> and <code>{country}</code>.</li>
  <li>The <b>.nfo files and images</b> only exist with TMDB: with AniList, the option goes away.</li>
</ul>
<h4>Limitations</h4>
<ul>
  <li><b>AniList</b>: the split into seasons follows its entries, linked as sequels; a second part listed as something else (a special, a separate ONA) is not included, and its files go to review. Use is allowed only for non-commercial purposes and at about 30 queries a minute (the program waits 2 seconds between them, so a show with 6 seasons takes about 12 seconds on its first lookup). Answers are kept for at most 7 days.</li>
  <li>A show is only recognised in a file's name by the names it has on TMDB (in any language or country) or by what you typed. A nickname or acronym TMDB does not know makes the file be treated as another show's: type the show in the field, or use that name in it.</li>
  <li>The split into seasons is TMDB's. Anime and shows with running numbers are sometimes split differently there, and the file's numbers do not match; check in the review.</li>
  <li>Specials (season 0) often have numbers different from the ones used in releases and almost always need review.</li>
  <li>A file with several episodes is only recognised when they are from the same season.</li>
  <li>Missing episodes follow TMDB's numbering: if your files use another (the DVD's, or anime's running numbers), the list of what is missing may come out wrong. Episodes hidden by the filter also count as missing.</li>
</ul>
<p class="tip">Only the show's name is sent to TMDB (or AniList), never the files' names or their folders.</p>`,
  },
  {
    id: "r-music",
    title: "Music (tags)",
    sub: true,
    html: `
<p>Gives each song the name that comes from the <b>tags</b> stored in the file itself (ID3 in MP3, Vorbis in FLAC and OGG, MP4 in M4A and others), with no need for the internet.</p>
${ex("01.mp3", "01 - Song Title.mp3")}
<ul>
  <li><b>Template</b>: can use <code>{track}</code>, <code>{title}</code>, <code>{artist}</code>, <code>{album artist}</code>, <code>{album}</code>, <code>{year}</code>, <code>{disc}</code>, <code>{genre}</code> and <code>{composer}</code>. The default is <code>{track} - {title}</code>. The track has two digits (three on albums with more than 99 tracks). <code>{disc}</code> only has a value on albums with more than one disc; on a single-disc album, it is empty.</li>
  <li>There are also <code>{total tracks}</code>, <code>{total discs}</code>, <code>{original year}</code> (the album's first release; without it, <code>{year}</code> is used), <code>{label}</code>, <code>{catalog}</code> (the catalogue number), <code>{artist sort}</code> and <code>{album artist sort}</code> (the form used to sort the artist, such as <i>Imaginaries, The</i>; without that tag, the name itself) and <code>{initial}</code> (the first letter of the album artist sort, for folders like <code>{initial}/{album artist sort}</code>). These values come from the tags or, when the album is found on MusicBrainz, from the release. From the file itself come <code>{format}</code> (<code>FLAC</code>, <code>MP3</code>…), <code>{bitrate}</code> (in kbit/s), <code>{sample rate}</code> (in kHz: <code>44.1</code>, <code>96</code>) and <code>{bits}</code> (<code>16</code>, <code>24</code>; lossy formats such as MP3 have none). For example, <code>{album} &lt;[{format} {bits}-{sample rate}]&gt;</code> gives <code>Album [FLAC 24-96]</code>.</li>
  <li><b>Release date</b>, taken from the tags (or from MusicBrainz, when the album is identified). For dates there are <code>{date}</code> (<code>2010-05-03</code>), <code>{month}</code> (<code>05</code>), <code>{day}</code> and the month's name, in the language the field is written in: <code>{month name}</code> gives <code>May</code>, <code>{nome do mês}</code> gives <code>maio</code> and <code>{nombre del mes}</code> gives <code>mayo</code>. Limitation: many files only have the year, and then the month and day are empty.</li>
  <li><b>Optional parts</b>: a part between <code>&lt; &gt;</code> appears only when every field inside it has a value (the <code>&lt; &gt;</code> signs do not go into the name). In the folder template, <code>{album artist}/{album}/&lt;CD{disc}&gt;</code> creates the <code>CD1</code>, <code>CD2</code>… folders only on albums with more than one disc.</li>
  <li><b>Fallback</b>: <code>{a|b}</code> uses the first field that has a value. <code>{title|year}</code> gives the title, or the year when there is no title. There can be more than two options (<code>{a|b|c}</code>), and the fallback also works inside an optional part.</li>
  <li><b>Digits</b>: <code>{field:N}</code> writes numbers with N digits. <code>{a:3}</code> gives <code>005</code> instead of <code>05</code>, and <code>{a:1}</code> gives <code>5</code>, with no leading zeros. Numbers with decimals (<code>12.1</code>) and with the disc before the track (<code>1-05</code>) stay as they are, and text without a number does not change.</li>
  <li>When the tags have no track number, the number the file's name starts with is used (<code>07. Title.flac</code>), so the order is not lost. An album keeps a single year, the most common among its tracks, so a bonus track from a reissue does not end up in a folder of its own.</li>
  <li>Empty tags leave no traces in the name: with <code>{track} - {artist} - {title}</code>, a song without an artist becomes <code>01 - Title</code>.</li>
  <li><b>Disc number in the track</b>: on albums with more than one disc, the track becomes <code>1-01</code>, <code>2-01</code>…, so the discs do not get mixed up.</li>
  <li><b>The album as a whole</b>: the tracks of the same album (in the same folder, or in <code>CD 01</code>/<code>CD 02</code> discs, and with the same album name) share the album's details. A track without a year gets the others'. If the tags have no "album artist", the artist of most tracks is used (not counting guests, such as <code>feat.</code>); if there is no majority, the album is treated as a compilation: <code>Various Artists</code>, as Jellyfin recognises. This way, an album's tracks never get scattered across different folders.</li>
  <li><b>Bonus tracks</b>: in a folder where most songs are from one album, tracks with another album in their tags (a single, a soundtrack) that are numbered after the album's (<code>15</code>, <code>16</code> after <code>01</code>–<code>14</code>) stay with that album.</li>
  <li><b>Singles</b>: a song with <code>Single</code> as its album in the tags gets its own title as the album.</li>
  <li><b>Compilations</b>: on an album where most tracks are by artists other than the album artist, each track's artist goes into the name before the title, when the template does not already include it: <code>03 - Track Artist - Title</code>.</li>
  <li>If the album's name already has a year (<code>Show 12 (2025-05-04)</code>), the template's <code>({year})</code> is left out.</li>
  <li>Songs <b>without a title in their tags</b> stay as they are and get an <b>✕</b> (unless the lookup identifies them by sound; see below), and the card shows how many there are. With <b>Fill in from the file name</b>, the program reads <code>01 - Artist - Title</code>, <code>01. Title</code> or <code>1-05 Title</code> from the file's name, and the album and year from the folder (<code>Artist - Album (1975)</code>, or just <code>Album</code>; a <code>CD2</code> folder gives the disc). Existing tags take priority.</li>
</ul>
<h4>Artist and album folders</h4>
<p>With <b>Organize into artist and album folders</b>, each song goes into <code>{album artist}/{album} ({year})</code> (the folder template can be changed; each <code>/</code> is a level). So <code>Music/Artist/Album/CD1/01.mp3</code> becomes <code>Music/Artist/Album (1975)/01 - Song Title.mp3</code>: folders that already have the artist's, album's or disc's name (or that are inside the artist's folder) are replaced, instead of getting new folders inside them. Loose files get the folders inside the folder they are in, unless it only has songs from one album: in that case, it counts as the album's folder, whatever its name (<code>Music/New folder/01.flac</code> becomes <code>Music/Artist/Album (1975)/01 - Song Title.flac</code>), and it is deleted if it ends up empty. The home folder, Music, Downloads and the other system folders never count. Small spelling differences between the folder and the tag (<code>Сказка об</code> and <code>Сказка о</code>) do no harm. A folder that already gathers albums with its name (<code>Show (1000 - ..)</code> for the albums "Show 1037 - …") is treated as a collection: the albums go straight into it, with no artist folders in between.</p>
<div class="notice">
<p><b>Folders of loose songs stay together</b></p>
<p>A folder where almost every song is from a different album, with one or two tracks from each (such as a <code>Loose</code>, <code>Misc</code> or <code>Singles</code> folder), is treated as a compilation you put together yourself. Its songs are renamed as usual, but they <b>stay in it</b>: they do not each go to their album's folder. Each song's album is still recorded in its tags.</p>
<p>The exact criterion is this: at least 3 songs, from at least 3 albums, and at least 4 in every 5 of those albums with only one or two tracks in the folder. A real album folder, with several tracks from the same disc, is organised as usual. If you want to separate the loose songs anyway, move them by hand to the folders you prefer.</p>
</div>
<p><b>Copies</b>: if two identical copies of an album (found by the program, as in <b>Identical copies</b>) would go to the same place, the first one goes ahead and the other stays where it is, marked as a copy.</p>
<ul>
  <li>Lyrics (<code>.lrc</code>) with the same name as a song get its new name and go along with it.</li>
  <li>Covers, <code>.cue</code>, <code>.log</code> and other files in the album's folder go along with most of the folder's songs (songs from other albums that are not bonus tracks follow their own album). Subfolders without songs (<code>Artwork</code>, <code>Scans</code>) go along, with the same name, and so do the files in the folder above <code>CD 01</code>/<code>CD 02</code>. If two of these files have the same name (a <code>log.txt</code> on each disc), they get the name of the folder they came from: <code>log (CD 01).txt</code>.</li>
  <li>Artist or album names that differ only in case (<code>artist name</code> and <code>Artist Name</code>, from the tags of different albums) become a single folder: the one that already exists on disk or, if none does, the most used spelling.</li>
  <li>Old folders left empty are deleted, and undo puts everything back.</li>
  <li><b>Create a playlist for each album</b>: after renaming, it writes <code>&lt;folder name&gt;.m3u8</code> in each album's folder, with the songs (from all discs) in disc and track order. It also applies to albums whose names are already right (they are included in the <b>Rename</b> button's count). The playlist is not created if the album already has one (<code>.m3u</code> or <code>.m3u8</code>): in that case, the existing one is updated with the new names, and the final summary says so. A <code>.cue</code> does not prevent it, because it describes the disc and does not work as a playlist in most players. It is not created for a lone song either. Undo deletes the playlist it created.</li>
  <li><code>.cue</code> files and <code>.m3u</code> lists are updated to the songs' new names (see <b>Renaming and undoing</b>).</li>
</ul>
<h4>Fixing with MusicBrainz</h4>
<p>For wrong or incomplete tags, <b>Search MusicBrainz</b> identifies each album on <b>MusicBrainz</b> (musicbrainz.org), an open music database. No key is needed.</p>
<ul>
  <li>The visible songs are grouped by album. If the tags already have the MusicBrainz ID, the album is recognised directly (when all the songs are on it; otherwise, it goes to the check); if not, the program searches by artist and album name.</li>
  <li>The same album often has several releases (original, remastered, deluxe, from another country). The program checks the <b>number of tracks</b>, <b>each one's title</b> and <b>length</b> (a track with the same number but a different title and length does not count). If the best release found matches the songs, it is chosen automatically (<b>✓</b>). If not, the review opens, with cover, date, country, format, label and number of tracks (in green when it matches the folder's), for you to choose the right release or pick <b>None</b> to keep the tags.</li>
  <li>Once the album is chosen, names and folders use MusicBrainz's details, with the official spelling: each track's title, the artist, the album artist, the album's name and the year. Each song is matched to its track by disc and number (or by title).</li>
  <li><b>Save the album's cover</b>: writes <code>cover.jpg</code> (from the Cover Art Archive) in the album's folder, if it has no cover yet. If the chosen release has no image (a cassette, for example), the album's cover is used. Undo deletes the cover it created.</li>
  <li><b>Write the tags into the files</b>: after renaming, it writes into the identified songs everything MusicBrainz knows about them: title, artists (also each one separately), album artist, album, date and original date, track and disc (with the totals), label, catalogue number, barcode, country, release type, media, ISRC, genres, language, composer, lyricist, producer, arranger, mix and the MusicBrainz IDs, which Jellyfin, Navidrome and Plex use. For that, each album is queried once more (about 2 seconds). It also applies to songs whose names are already right (they are included in the <b>Rename</b> button's count). A song that already has all of this is not rewritten. It works with MP3 (written as ID3v2.3), FLAC, OGG, Opus and M4A.</li>
  <li><b>Delete the other tags</b>: removes what does not come from MusicBrainz (comments, website addresses, details of whoever ripped the disc, "encoded by") and, in MP3, also the secondary tags (ID3v1 and APE). Lyrics, ReplayGain, BPM, the embedded cue sheet (CUESHEET), and the genre and composer when MusicBrainz does not have them, are kept. With the option unticked, the other tags stay as they are.</li>
  <li><b>Include the cover in the files</b>: removes the images already inside each song and puts in the album's cover (from the Cover Art Archive or, if there is none, the folder's <code>cover.jpg</code>). In <b>Cover size</b>, choose 500 or 250 px for car stereos and old players that freeze or do not show large covers; the songs get smaller too. The <code>cover.jpg</code> saved in the folder stays large. Limitation: a cover taken from the folder (when the Cover Art Archive has none) goes in at whatever size it is, without being reduced.</li>
  <li>The writing is done on a copy, which only replaces the file at the end, so an interruption halfway does not ruin the song. If the program is closed or the computer shuts down during the writing, the next time Renome opens, the songs already written go to the <b>History</b>, so you can undo them, and the copy being written is deleted. Undo brings back the old tags and images (in MP3 and M4A, rare non-text fields the clean-up removed, such as other programs' binary data, and the ID3v1 and APE tags do not come back). The modification date changes, so that players re-read the tags. Since the content changes, a torrent no longer recognises these files.</li>
  <li>The queries are spaced out (one every 2 seconds), as MusicBrainz asks, and each album takes about 4 seconds.</li>
</ul>
<h4>Discogs (optional)</h4>
<p>Many regional, independent and vinyl releases are on <b>Discogs</b> (discogs.com) and not on MusicBrainz. To use it, create a free Discogs account, generate a <b>personal token</b> in Settings → Developers and paste it into <b>Options → Discogs</b>.</p>
<ul>
  <li>With the token, when MusicBrainz finds nothing for an album, the program searches Discogs by artist and album name. The release is checked the same way (number of tracks, titles and lengths): if it matches, it is chosen automatically; if not, it goes to review. Candidates from Discogs have the <b>Discogs</b> tag.</li>
  <li>In the review, next to <b>Search</b>, choose <b>MusicBrainz</b> or <b>Discogs</b> to search the other source, even if the first one has already found something.</li>
  <li>Names, folders, the cover (<code>cover.jpg</code>), missing tracks and tag writing work the same way, with Discogs' details. Discs come from the tracks' positions (<code>1-05</code>, <code>CD2-3</code>); the sides of a vinyl record (<code>A1</code>, <code>B2</code>) are numbered as a single disc. The parts of a work (<code>Sonata: I. Allegro</code>) count as tracks.</li>
  <li>Only the artist and the album's name are sent to Discogs, with your token. The token is saved only on this computer, in the system's password vault.</li>
</ul>
<p><b>Discogs limitations:</b> it is only queried when MusicBrainz finds nothing (or when you choose it in the review), and identification by sound does not use it. Tags written from Discogs have fewer fields: title, artists, album, dates, track, disc, label, catalogue number, barcode and genres (Discogs' styles come first); there are no IDs, composers, producers or ISRC, so a later lookup searches everything again. The cover is Discogs', usually about 600 pixels: <b>Cover size</b> can reduce it (500 or 250), but the Large option stays at 600. The country and year shown in the review are those of the search, and the number of tracks only appears after you open the release. Discogs accepts about 60 queries a minute, and each album uses 2 or 3.</p>
<h4>Identify by sound (AcoustID)</h4>
<p>With <b>Identify by sound</b> ticked (the default), the lookup also handles songs <b>without a title in their tags</b> (even with <b>Fill in from the file name</b>, since the name is only a guess) and albums the search by name did not find or left in doubt. For an album in doubt, the result by sound only counts if it identifies a release with certainty; otherwise, the search's candidates stay. The program listens to the first 2 minutes of each song, computes the sound's <b>fingerprint</b> and asks <b>AcoustID</b> (acoustid.org), an open fingerprint database linked to MusicBrainz, which recording it is.</p>
<ul>
  <li>The songs of a folder are spread among the albums the recordings appear on: if most are on the same album, the folder is that album; loose songs go to the artist's studio album, not to a compilation.</li>
  <li>Among the releases, the one with the number of tracks closest to the folder's is kept and, after that, the oldest. If tracks and lengths match, the album is chosen automatically; if not, it goes to review, which shows <b>By sound:</b> with the recognised album.</li>
  <li>A song without a title gets the name of the matching track on the chosen album. A song AcoustID does not know appears as <b>not recognised</b> and stays as it is.</li>
  <li>MP3, FLAC, OGG, M4A (AAC and ALAC), WAV and AIFF are read. Other formats, such as Opus and WMA, are not listened to.</li>
  <li>Each song takes about half a second to be listened to and looked up.</li>
</ul>
<p class="tip">Only the sound's fingerprint and each song's length are sent to AcoustID, never the file.</p>
<h4>Edit the tags by hand</h4>
<p>For what MusicBrainz and Discogs do not find or get wrong (home recordings, compilations you made, rare releases), select the songs in the list and click <b>Edit the details</b> in the rule. In the window, type the title, artist, album artist, genre, album, year, track, total tracks, disc and total discs. What you type replaces what the song and the catalogue say: the new name is built from it and, with <b>Write the tags into the files</b>, it goes into the tags (the cover can only come from the folder). With several songs selected, only the fields you change apply to all of them (useful to set the same album, year or genre at once); a field with different values appears empty and stays as each song has it. Changing the album or the album artist, or editing a song that was not found, removes the MusicBrainz identifiers from the tags, since they would belong to another release; changing only the title, track or genre of a found song keeps them. Limitations: the typed details last while the program is open and the files are in the list (like the lookups); <b>Clear</b> discards them, and Ctrl+Z does not undo them; other fields (composer, label, lyrics) cannot be edited here; and without <b>Write the tags into the files</b>, only the name changes.</p>
<h4>Missing tracks</h4>
<p>With <b>Show the missing tracks</b> (on by default), on albums identified on MusicBrainz the list gets faded rows for the tracks of the chosen release that no song in the list has, like <code>05 · Title</code> (<code>2-05</code> on albums with more than one disc), in their place, between their neighbours. These rows are only a notice: they are not counted or renamed. <b>Click the total</b> in the bottom bar to save the list to a CSV file (album, disc, track and title). There is no extra query: the track list is the same one already used to identify the album.</p>
<p>The list is the <b>chosen release's</b>: a release with bonus tracks shows the bonus tracks you do not have, and another release of the same album may not have them. In the review, you can choose the release that matches yours. A song not matched to any track of the release makes its track show as missing.</p>
<h4>Limitations</h4>
<ul>
  <li>Without the MusicBrainz lookup, the name depends only on the tags: wrong tags make wrong names.</li>
  <li>Regional, independent, bootleg or very recent releases may not be on MusicBrainz; in that case, the tags are used, unless Discogs (with your token) has them.</li>
  <li>When identifying by sound, very similar recordings (a remaster, a re-recording by the artist) can be mixed up. When the album is in doubt, it goes to review.</li>
  <li>Songs in Opus, WMA and other formats not listed above are not listened to.</li>
  <li>In MP3 and M4A, undoing the tag writing does not bring back rare non-text fields or the ID3v1 and APE tags.</li>
  <li>In MP3, multiple values of a field (genres, composers…) are joined into one (<code>Rock; Pop</code>), because the format used so that Windows can read the tags (ID3v2.3) only keeps one value per field.</li>
</ul>
<p class="tip">Without <b>Write the tags into the files</b>, Renome only reads the tags, and the songs' content is not changed. Only the artist and the album's name are sent to MusicBrainz.</p>`,
  },
  {
    id: "r-book",
    title: "Book (Open Library, Google Books)",
    sub: true,
    html: `
<p>Gives each book the name that comes from <b>Open Library</b> (openlibrary.org), an open catalogue of books run by the Internet Archive. When Open Library does not know the ISBN, the book is looked up on <b>BrasilAPI</b> (brasilapi.com.br), which gathers the records of Brazilian publishers at the CBL. Neither needs a key. With a free <b>Google Books</b> key, entered in <b>Options → Google Books</b>, the books Open Library cannot settle are looked up there too (see below).</p>
${ex("book_title_author.pdf", "Author Name - Book Title (1937).pdf")}
<ol>
  <li>Add the rule and click <b>Search Open Library</b>. For each book (EPUB, MOBI, AZW3, PDF, FB2 and DjVu), the program reads the details stored in the file itself: title, author, ISBN, publisher and series. Whatever is missing is taken from the file's name.</li>
  <li>With the <b>ISBN</b>, the book is found directly, in the exact edition (<b>✓</b>), on Open Library or BrasilAPI. Without it, the program searches by title and author: if they match beyond doubt, the book is chosen automatically; if not (<b>?</b>), the review opens, with cover, authors, original title and number of editions, for you to choose (click, or press 1 to 9).</li>
  <li>The review shows the <b>file's cover</b> in the corner (the EPUB's cover, or the PDF's first page) and compares it with each candidate's cover: those with a cover of the same design get the <b>same cover</b> badge. An edition with another cover (other artwork, another publisher) does not get the badge, even if it is the right book.</li>
  <li>If no result fits, correct the title or the author in the window and search again. You can also search by author only, with the title empty, and see their books. Or pick <b>None of these</b> (<b>✕</b>: the file stays as it is).</li>
</ol>
<h4>Google Books</h4>
<p>Google Books is optional and needs a free key: create a project on Google Cloud, enable the <b>Books API</b> and create an API key. The order matters: enable the Books API first (in <b>APIs &amp; Services → Library</b>, search for "Books API" and click <b>Enable</b>), because the key's <b>API restrictions</b> field only lists the APIs already enabled in the project. Then, in <b>Credentials → Create credentials → API key</b>, choose the Books API in the restrictions and leave <b>Application restrictions</b> at <b>None</b> (the other options are for websites, IP addresses and mobile apps). No service account or credit card is needed. With the key:</p>
<ul>
  <li>an ISBN Open Library does not know is looked up first on Google Books and then on BrasilAPI; the edition found comes with publisher, year, number of pages, language, cover and description;</li>
  <li>a book without an ISBN that Open Library cannot choose on its own is also searched for by title and the author's surname, starting with editions in the language of titles. When Google finds the same book as Open Library (with title and author matching), it only fills in what is missing: publisher, number of pages, ISBN, cover and description; the rest comes from Open Library. The other books Google finds go into the review after Open Library's, marked <b>Google Books</b>. If Open Library finds nothing, a Google book that matches beyond doubt is chosen automatically;</li>
  <li>the cover saved comes from Open Library; only when it has none does the cover come from Google Books, at the largest size it offers (about 800 points wide). Google's description goes into <code>metadata.opf</code> when Open Library has none.</li>
</ul>
<h4>Audiobooks</h4>
<p>With <b>Audiobooks too</b> ticked (the default), the rule also handles audio files (MP3, M4B, M4A, FLAC, OGG, Opus…), in the layout Audiobookshelf, Jellyfin and Plex read: <code>Author/Title/</code>.</p>
<ul>
  <li><b>Which files are one book</b>: those in a folder with the same album in their tags (or with no album) form a single book, and disc folders (<code>CD1</code>, <code>Disc 2</code>) count as the book's folder. A <code>.m4b</code> without an album is a book on its own, as it usually is.</li>
  <li><b>Where the details come from</b>: the title comes from the album; the author, from the album artist (or the artist); the year, from the date; the narrator, from the composer (where audiobook programs keep it); and the series, from the "movement" (<code>MVNM</code>/<code>©mvn</code>, which Mp3tag uses for audiobooks). Without tags, the details come from the folder's name: <code>Author - Title (Year)</code>, with the narrator in braces (<code>{Name}</code>) or after "narrated by"; words such as <code>(Unabridged)</code>, <code>[64kbps]</code> and <code>audiobook</code> are ignored.</li>
  <li>Each book is looked up <b>once</b> on Open Library and Google Books, and the choice applies to all its files.</li>
  <li><b>Parts</b>: with several files, each gets the number of its part at the end of the name (<code>Author - Title - 03.mp3</code>), in disc, track and name order. To put that number somewhere else, use <code>{part}</code> in the template (<code>{part} - {title}</code>). <code>{narrator}</code> gives the narrator (<code>{title} &lt;{{narrator}}&gt;</code>, in Audiobookshelf's style).</li>
  <li>With <b>Organize into author and book folders</b>, the book goes into <code>Author/Title</code> and leaves the old folder and the disc folders; the cover, the <code>.cue</code> and anything else in the book's folder go along. The cover and <code>metadata.opf</code>, if asked for, are written only once, in the book's folder.</li>
  <li><b>Write the details and cover inside audiobooks</b> (under Inside the file, off by default): after renaming, each MP3, M4B, M4A, FLAC, OGG or Opus file gets the book as the album, the title with the part as the track title (<code>Title - 03</code>), the author as artist and album artist, the narrator as composer, the part as the track (3 of 12), the year, the publisher, the language, the series and its number (in the "movement", where Audiobookshelf reads them), the description as a comment, the genre <code>Audiobook</code> and the catalogue's cover, reduced to 1200 pixels (with no cover in the catalogue, the one in the book's folder is used). What the book does not say stays as it was. The audio is not rewritten, and <b>undo</b> puts the tags and covers back as they were. With <b>Delete the other tags</b>, comments, website addresses and old covers go too.</li>
  <li><b>Limitations</b>: without the option above, nothing is written inside the audio files; with it, WAV, bare AAC and WMA are left out, and the cover goes into every file (100 to 300 KB more in each); the number in the series is only written when it is a whole number; the chapters inside a <code>.m4b</code> are not read; a book split into folders that are not disc folders (<code>Part 1</code>, <code>Part 2</code>) becomes one book per folder; and the series is only read from the tags when it is in the movement field.</li>
</ul>
<h4>Where the details come from</h4>
<ul>
  <li><b>EPUB</b>: title, authors, ISBN, publisher, language and series (from the EPUB 2 or 3 details). When the details have no ISBN, the program looks for it in the text of the first and last pages, where the copyright page is.</li>
  <li><b>MOBI and AZW3</b> (Kindle): title, author, ISBN, publisher and date, taken from the file's header.</li>
  <li><b>PDF</b>: title and author, from the document's details, and the ISBN, looked for in the text of the first and last pages. Titles that programs fill in on their own (<code>Microsoft Word - final.docx</code>, <code>Untitled</code>) are ignored.</li>
  <li><b>FB2</b>: title, authors, series, publisher, year and ISBN.</li>
  <li><b>DjVu</b>: only the file's name.</li>
  <li><b>File name</b>: the program understands <code>Author - Title</code> and <code>Title - Author</code> (the lookup works out which is which), <code>Title by Author</code>, the year in parentheses (<code>(1899)</code>, <code>(2015, Publisher)</code>), the number in the series (<code>Author - 03 - …</code>) and the ISBN. Marks such as <code>z-lib.org</code>, <code>libgen</code>, <code>epub</code> and <code>retail</code> are ignored, and <code>_</code> becomes a space.</li>
</ul>
<ul>
  <li><b>Template</b>: can use <code>{author}</code> (the first one), <code>{authors}</code> (all of them, separated by &amp;), <code>{author sort}</code> (by surname: <i>Surname, Name</i>), <code>{initial}</code> (the first letter of the surname), <code>{title}</code>, <code>{original title}</code>, <code>{year}</code> (of the work's first publication), <code>{edition year}</code>, <code>{publisher}</code>, <code>{isbn}</code>, <code>{series}</code>, <code>{volume}</code> (the number in the series, with two digits, such as <code>03</code>, so the books stay in order) and <code>{id}</code> (Open Library's). The default is <code>{author} - {title} ({year})</code>. Missing values leave no traces: without a series, <code>{series} {volume} - {title}</code> becomes just the title.</li>
  <li><b>More fields</b>: <code>{language}</code> (<code>pt</code>, <code>en</code>) and <code>{pages}</code> (from Open Library: those of the edition found by ISBN or, without it, the most common number among the editions). Limitation: there is no field for the translator, because Open Library does not say who it is.</li>
  <li><b>What is already beside it</b>: a <code>.opf</code> with the same name as the book, or the <code>metadata.opf</code> of a folder holding only that book (like the ones Renome and library managers write), counts for more than the details inside the file: title, authors, ISBN, year, publisher, language and series come from it.</li>
  <li><b>Optional parts</b>: a part between <code>&lt; &gt;</code> appears only when every field inside it has a value (the <code>&lt; &gt;</code> signs do not go into the name). <code>{author} - &lt;{series} {volume} - &gt;{title}</code> gives <code>Author - Series 03 - Title</code> for books in a series and <code>Author - Title</code> for the others. It also works in the folder template.</li>
  <li><b>Fallback</b>: <code>{a|b}</code> uses the first field that has a value. <code>{title|year}</code> gives the title, or the year when there is no title. There can be more than two options (<code>{a|b|c}</code>), and the fallback also works inside an optional part.</li>
  <li><b>Digits</b>: <code>{field:N}</code> writes numbers with N digits. <code>{a:3}</code> gives <code>005</code> instead of <code>05</code>, and <code>{a:1}</code> gives <code>5</code>, with no leading zeros. Numbers with decimals (<code>12.1</code>) and with the disc before the track (<code>1-05</code>) stay as they are, and text without a number does not change.</li>
  <li><b>Swap title and author</b>: the ⇄ button in the review swaps the two fields, for names read the wrong way round.</li>
  <li>The <b>title</b> is that of the edition in the language chosen in the Options (<b>Language of titles</b>). When the file has another title, from another translation, the file's is kept. The original title appears in the review and in <code>{original title}</code>.</li>
  <li>The same book in several formats (<code>.epub</code>, <code>.pdf</code>, <code>.mobi</code>) and with the same details is looked up only once and gets the same choice.</li>
</ul>
<h4>Folders, cover and details</h4>
<ul>
  <li><b>Organize into author and book folders</b>: each book goes into <code>{author}/{title}</code> (the folder template can be changed; each <code>/</code> is a level), as Audiobookshelf expects. In large libraries, <code>{initial}/{author sort}/{title}</code> gives <code>S/Surname, Name/Book Title</code>. A dot at the end of a folder's name (<i>Surname, C. S.</i>) is removed, because Windows does not accept folders ending in a dot. Folders that already have the author's or the book's name are reused, without getting new folders inside them. A folder that holds only one book (in one or more formats) counts as that book's folder, whatever its name: the new folders go next to it, not inside. Folders left empty are deleted, and undo puts everything back.</li>
  <li><b>Save the cover</b>: writes Open Library's cover (or, if it has none, Google Books') as <code>cover.jpg</code> in the book's folder; without the folder option, it gets the book file's name (<code>….jpg</code>).</li>
  <li><b>Save the book's details</b>: writes <code>metadata.opf</code> (or <code>….opf</code>, without the folder option), in OPF format, with title, authors, description, subjects, publisher, year, language, ISBN and series. Audiobookshelf and e-book managers read this file.</li>
  <li>Books whose names are already right get the cover and details too (they are included in the <b>Rename</b> button's count). Existing files are not replaced, and undo deletes what was created. Without the option below, the book file itself is never changed.</li>
  <li><b>Write the details inside the book</b>, in <b>EPUB</b>, <b>AZW3</b>, <b>MOBI</b> and <b>FB2</b>. In EPUB, the title, authors, year, publisher, language, ISBN and series go into the details inside the EPUB itself (the OPF file it carries), which e-book readers and managers show. Only the details that change are replaced, and the rest stays as it was: the description, subjects, illustrators, translators, the cover and the book's own identifier (which readers such as Kobo use to recognise it). A new ISBN is added next to that identifier, without taking its place. The series is written in the two most read forms (the old one and, in EPUB 3 books, the EPUB 3 one). The text, images and the rest of the book are copied as they are. Books whose names are already right get the details too, and those that already have the same details are skipped.</li>
  <li>In <b>AZW3</b> and <b>MOBI</b>, the same details go into the book's header (the EXTH records and the book's name), which the Kindle and managers read; in a book with both versions together (MOBI and KF8), they go into both. The text and images do not change. These formats have no place for the series. In <b>FB2</b>, the authors, title, date, language and series go into <code>title-info</code>, and the publisher, year and ISBN into <code>publish-info</code>, in the order the format asks; the description, genres, cover and the rest stay, and the file keeps the encoding it was in (such as Windows-1251). In these three formats, the book is written out again in full (they are small files), and the original is kept in the History until you undo. Books with DRM are never changed.</li>
  <li><b>Upgrade EPUB 2 to EPUB 3</b>: the old EPUB gets the EPUB 3 navigation page, made from the table of contents (NCX) it already has, the modification date and the cover marked as EPUB 3 asks; the old table of contents stays, for older readers. Text, styles, fonts and images do not change. An EPUB that is already version 3 stays as it is.</li>
  <li><b>Shrink large EPUB pictures</b>: JPEG and PNG images over 1600 pixels on their longer side are brought down to 1600, and JPEGs over 300 KB are compressed again (quality 85); each image is only replaced if it ends up at least 10% smaller. The images' names do not change, so the book still points to them. Useful for sending the book to a Kindle by e-mail (which has a size limit) or for readers with little space.</li>
  <li><b>Limitations</b> of these three options: a reduced image loses detail (maps and fine illustrations may become less legible); GIFs, SVGs and images in rare formats are not changed; an EPUB 3 made this way is not checked by an official validator; the original of a rewritten book is kept in the History (and takes up the same space until the entry is deleted); and a book over 1 GB stays as it is.</li>
  <li>The writing is done on a copy, which only replaces the book at the end; if the program is closed halfway, what was already written goes to the <b>History</b>. Undo puts the old details back exactly as they were. Since the content changes, a torrent no longer recognises these files.</li>
</ul>
<h4>Edit the details by hand</h4>
<p>For what no catalogue finds or gets wrong (independent editions, course notes, fan translations), select the books in the list and click <b>Edit the details</b> in the rule. In the window, type the title, the authors (separated by <code>;</code>), the year, the publisher, the language (<code>pt</code>, <code>en</code>…), the series, the number in the series and the ISBN. The window comes already filled in with what the catalogue found or, without a lookup, with what the book says about itself (the details inside the file and its name). What you type replaces those values: the new name is built from them and, with <b>Write the details inside the book</b>, they go inside the EPUB, AZW3, MOBI or FB2; with <b>Save the book's details</b>, they go into <code>metadata.opf</code>. With several books selected, only the fields you change apply to all of them; a field with different values appears empty and stays as each book has it. Changing the title or the authors makes the program stop using the catalogue's book: its cover and description are not saved. Limitations: the typed details last while the program is open and the files are in the list (like the lookups); <b>Clear</b> discards them, and Ctrl+Z does not undo them; there is a single year (the edition's and the original one become the same); other fields (description, translator, subjects) cannot be edited here; and in PDF, DjVu and audiobooks, only the name and <code>metadata.opf</code> change.</p>
<h4>Missing volumes</h4>
<p>With <b>Show the series' missing volumes</b> (on by default), after the lookup, for books in a series, the list gets faded rows for the volumes missing <b>between yours</b>, from 1 up to the highest number you have, such as <code>3</code>, in their place. These rows are only a notice: they are not counted or renamed. <b>Click the total</b> in the bottom bar to save the list to a CSV file (series and volume).</p>
<p>No catalogue has a reliable list of the books in each series, so the program only sees the gaps between your files: what comes after your last volume does not appear. The series comes from the book's details (EPUB, FB2), and the number from those details or from the file's name (<code>Author - 03 - Title</code>). Books without a series in their details are not included. Volumes such as <code>2.5</code> (stories between two books) neither fill nor open gaps.</p>
<h4>Converting to another format</h4>
<p>In <b>Convert to</b>, choose <b>EPUB</b>, <b>AZW3</b> (for Kindle), <b>FB2</b>, <b>PDF</b>, <b>KEPUB</b> (Kobo), <b>TXT</b> (plain text), <b>Markdown</b>, <b>DOCX</b> (Word) or <b>ODT</b> (LibreOffice). After renaming, each book in another format is converted. EPUB, MOBI, AZW, AZW3, PRC, PDF, FB2 and FBZ can be converted, and so can Word (DOCX) and LibreOffice (ODT) documents, texts (TXT) and pages (HTML, HTMLZ), which the rule takes on when the option is chosen. The list already shows the name with the new extension. The original stays next to it, with its own extension (<code>Name.docx</code>), or goes to the Trash, according to <b>The original file</b>; undo brings the original back when it stayed next to it. The details found in the catalogue, or typed by you, go inside the new book. A book already in the chosen format stays as it is; so a TXT is not converted to TXT, nor a DOCX to DOCX.</p>
<p>What is kept: headings become chapters and the table of contents (the book's own, when it has one); italics, bold, underline, small caps and superscript; lists, tables, quotations, poems and epigraphs; footnotes, with links from the reference to the note and back; images and the cover; and centred and right-aligned paragraphs. Fonts, font sizes in points and fixed margins are left out, so the reader can adjust them. When converting from EPUB to another format, the book's own style is kept too.</p>
<p><b>From PDF</b>: a PDF only stores where each letter sits on the page, so the text has to be rebuilt. Letters become words and lines, lines become blocks, and columns are put in reading order. Repeated headers, footers and page numbers are removed. Paragraphs are rebuilt from the indent, the short last line and the space between them; a word split by a hyphen at the end of a line is joined, and a paragraph cut by a page break carries on. Headings come from the font size and the PDF's bookmarks, which also split the chapters. A scanned PDF, without text, becomes a fixed-page book, in which each page is an image. A page whose text cannot be read because of its fonts (with symbols in place of letters) goes in as an image.</p>
<p><b>To PDF</b>: the book is laid out on A5 pages, or at the size of the chosen reader's screen (with justified text and each chapter on a new page), and printed by the system's own browser, in a window that does not show. The PDF gets the title, authors and language.</p>
<p><b>For the reader (optional)</b>: leave it at <b>Any</b> just to standardise the books in one format. If you choose your device (the most used are at the top, followed by all of them, by brand), the formats it does not open out of the box are marked in the menu, with a note on which to use; they can still be chosen. <b>I use another reading program on it</b> (KOReader on an unlocked Kindle or Kobo, or an app) removes that note. With PDF, the pages come out at the size of the device's screen.</p>
<h4>DRM</h4>
<p><b>Renome never converts books locked by DRM, and never tries to open or get around that lock</b>, because the law forbids it (in Brazil, Law 9,610/98, art. 107; in the United States, the DMCA). A book with DRM gets the <b>DRM</b> mark in the list and is not converted, but its name can still change. These are recognised: EPUB with encrypted content (Adobe, Apple, Readium LCP and others), encrypted Kindle books (MOBI, AZW, AZW3) and KFX, and locked PDFs, including one that opens without a password but limits what can be done with it. Obfuscated fonts in an EPUB are not DRM: the book is converted, without them. Converting a book without DRM to read on your own device is personal use; what you do with the files is your responsibility.</p>
<h4>Limitations</h4>
<ul>
  <li><b>PDF</b>: many PDFs have empty or wrong document details (the Word file's name, the name of the computer of whoever made it). A <b>scanned</b> PDF is just a sequence of images, with no text in which to look for the ISBN. In these cases, only the file's name is left: a clear name, such as <code>Author - Title</code>, helps a lot, and a confusing one leads to review. It is worth fixing these files' names with other rules, placed above this one: the lookup uses the name as it comes out of them.</li>
  <li><b>Without an ISBN</b>, the book is found by title and author, but which edition it is remains unknown: the name uses the file's own publisher and ISBN, when it has them, and <code>{edition year}</code> stays empty.</li>
  <li><b>Open Library</b> is run by volunteers. Recent Brazilian books, or books from small publishers, may not be there, or may be there without a cover or year, or repeated, with slightly different details in each copy. Many translations are missing: when the title is not found, the review shows the author's other books, among which the work may be under its original title, or not at all. In that case, pick <b>None of these</b> and rename by hand.</li>
  <li><b>BrasilAPI</b> only helps books with an ISBN, almost always from Brazilian publishers, and usually comes without a cover or year. The year of first publication and the cover come from Open Library when it has the work; if it does not, <code>{year}</code> stays empty and there is no cover. The translator or illustrator may come among the authors: when the file says who the author is, only that author stays.</li>
  <li><b>Google Books</b> needs your key and accepts about 1,000 queries a day; each book uses one to four. When the quota runs out, the program carries on with Open Library and BrasilAPI only until the next day. Google's answers are kept only while the program is open, because its terms do not allow storing them on disk. It does not give the series or the year of first publication, sometimes merges different editions into one record, with mixed-up details, and covers may be missing or small. A book found only there, by title, gets no <code>{year}</code>, and its publisher and ISBN are not used, because it is not known whether the file is that edition.</li>
  <li>Sometimes the <b>ISBN stored in the file belongs to another book</b> (one from an advert at the end, or a collection's box set), or the catalogue has a mistake. When the title and author found do not match the file's, the book is not chosen automatically: it goes to review.</li>
  <li><code>{year}</code> is that of the work's first publication: a book first published in 1937 keeps 1937, even in a 2019 edition. When the catalogue gives a year later than the edition stored in the file, which is the catalogue's mistake, <code>{year}</code> stays empty. The year of your edition (<code>{edition year}</code>) is only known when the book is found by ISBN.</li>
  <li>The <b>series</b> and <b>volume</b> come only from the file's details (from the EPUB or FB2) or from the number in the name; Open Library almost never gives them.</li>
  <li>Comics (CBZ, CBR) and magazines are not handled by this rule.</li>
  <li>Details are only <b>written inside</b> EPUB, AZW3, MOBI and FB2. PDF and DjVu stay as they are (the <code>metadata.opf</code> next to them serves for those). A damaged book is not changed and appears in the list of errors. A book with DRM is also skipped, because the reader could reject the changed book.</li>
  <li><b>Converting PDF</b>: the text is rebuilt from the letters' positions, so columns, tables, formulas, captions and text around images may come out in the wrong order or mixed up. Tables become lines of text. A footnote is only recognised when its reference is raised in the text and the note sits at the foot of the same page; notes at the end of the book stay as ordinary text. A word with a real hyphen split at the end of a line (<code>well-</code> / <code>known</code>) loses its hyphen when the book does not have that whole word elsewhere. Vertical or right-to-left text is not handled. There is no text recognition (OCR): a scanned PDF becomes a fixed-page book, which does not adjust to the screen.</li>
  <li><b>To AZW3</b>: the file follows the KF8 format and is checked by reading it back. It was tested on a Kindle Paperwhite (text books and comics), but not on every Kindle model. Newer Kindles also accept EPUB through Amazon's sending service.</li>
  <li><b>From Kindle books</b>: fonts embedded in AZW3 are left out. Books with dictionary compression (HUFF/CDIC) are read, but that path has seen little testing.</li>
  <li><b>To FB2</b>: the format does not store styles, so colours, alignment and sizes are lost; italics, bold, headings, notes, poems, quotations, simple tables and images (except SVG) stay.</li>
  <li><b>From DOCX and ODT</b>: text boxes go after their paragraph; comments and text deleted with change tracking are left out; equations and vector drawings (WMF, EMF) do not appear.</li>
  <li><b>From TXT</b>: chapters are recognised by their usual names (<code>Chapter 1</code>, <code>Part I</code>, <code>Prologue</code>…), and italics only when marked as <code>_this_</code>.</li>
  <li><b>To PDF</b>: for now, it only works on Linux. Hyphenation depends on the system's dictionaries; without them, justified text may have wide gaps. The pages are A5 (or the size of the reader's screen), without page numbers. The screen's size in millimetres is worked out from the resolution and the model's typical density; on 10.3″ screens that share their resolution with 7.8″ ones, the text comes out a little larger. Each book takes a few seconds.</li>
  <li><b>To TXT</b>: only the text stays, in UTF-8: headings and paragraphs (separated by a blank line), lists (with <code>•</code> or the number), indented quotations and scene breaks (<code>* * *</code>). Images, the cover, bold, italics, underline and colours are lost; tables become lines with <code>|</code> between the cells; a web link's address goes in parentheses after the link's text; and footnotes become <code>[1]</code>, <code>[2]</code>… in the text and go to the end of the file.</li>
  <li><b>To DOCX</b>: headings (with Word's heading styles, which build the navigation pane and the table of contents), paragraphs, bold, italics, underline, numbered and bulleted lists, quotations, tables, images (fitted to the page), links, real footnotes, the cover and the book's details go across. The document comes out in <b>A4</b>, in Times New Roman 12 and standard sizes: the source book's fonts, font sizes, margins, colours and spacing do not go, so you can adjust them in Word. Each chapter (level-1 heading) starts on a new page. Books with complex layouts (fixed pages, comics, columns) come out less faithfully, and SVG images are left out. The conversion was checked by opening the files in LibreOffice and reading them back, but not in every version of Word.</li>
  <li><b>To ODT</b>: the same as DOCX, in LibreOffice's format (and that of almost every word processor): real headings (with navigation pane and table of contents), paragraphs, bold, italics, underline, lists, quotations, tables, images fitted to the page, links, footnotes, the cover and the book's details. It comes out in <b>A4</b>, with the default font: the source book's fonts, sizes, margins and colours do not go. The conversion was checked by opening the files in LibreOffice and reading them back.</li>
  <li><b>To Markdown</b>: plain UTF-8 text with headings (<code>#</code>), bold, italics, lists, quotations, tables, links and footnotes (<code>[^1]</code>). Images (and the cover, which is the first one) go into a folder next to it, <code>Name.assets</code>, and the text points to them; undo takes the folder away. Colours, fonts, sizes, alignment and the cover as a page are lost; underline, superscript and subscript come out as HTML tags, which most Markdown readers accept.</li>
  <li><b>To KEPUB</b>: this is the EPUB that Kobo's reader prefers (a <code>.kepub.epub</code> file). The text is split into marked sentences, so the reader can work out reading time, show progress through the chapter and let you highlight words; the text itself does not change. On other readers, the file opens as an ordinary EPUB. Fixed pages (comics, scanned books) have no text and stay as they are. The original (<code>Name.epub</code>) stays next to it or goes to the Trash. The conversion was tested by opening the file back as an EPUB; reading on a real Kobo was not tested.</li>
  <li>The <b>DOC</b> format (Word's old one) is not offered: it is a closed binary format, hard to write without corrupting the file, and Word opens DOCX. To get a DOC, open the DOCX and save it as DOC.</li>
  <li>DjVu and KFX are not converted.</li>
</ul>
<p class="tip">Only the title, author and ISBN searched for are sent to Open Library and Google Books, and only the ISBN to BrasilAPI, never the file's full name, its folders or the book's content.</p>`,
  },
  {
    id: "r-comic",
    title: "Comic",
    sub: true,
    html: `
<p>Names each comic by series and number. It works two ways: <b>offline</b>, with what the file itself says, and, if you want, <b>looking the series up in a catalog</b> to fill in each issue's name, year, publisher and title.</p>
${ex("Series_Name_012_(2019)_(Digital)_(group).cbz", "Series Name #012 (2019).cbz")}
<div class="notice">
<p><b>Before using it: file names matter</b></p>
<p>Offline, this rule only knows what each file says about itself: its <code>ComicInfo.xml</code>, when there is one, and its name. It understands the usual ways of writing series, volume and number, but it cannot guess what the name does not say. An abbreviation (<code>SrNm 12</code>) or a numbered story without the series' name (<code>07 - Story Name</code>) cannot become <code>Series Name #007</code>.</p>
<p>For a good result, each file needs at least:</p>
<ul>
  <li>the <b>series' name</b> in full, always spelled the same way;</li>
  <li>the issue's <b>number</b> (<code>#12</code>, <code>012</code>) and, if the series had more than one run, the <b>volume</b> (<code>Vol. 2</code>);</li>
  <li>the title or year, if you want to keep them, after " - " or in brackets.</li>
</ul>
<p>Names like these work well: <code>Series Name #012</code>, <code>Series Name Vol. 2 #005</code>, <code>Series Name - Album Name (1990)</code>.</p>
<p>If your files are far from that, put the rules that fix the name above this one in the list: <b>Replace text</b> to turn abbreviations into the full name, <b>Rearrange parts</b> or <b>Regular expression</b> to change the order, <b>Remove range</b> to take out leftovers. The <b>Comic</b> rule and the search read the name as those rules leave it, and the <b>New name</b> column shows the result before renaming.</p>
<p>Two shortcuts: for a folder holding a single series, the <b>The series is the folder's name</b> option needs no other rules; and, when looking it up in a catalog, the <b>Series to look for</b> field finds the right series even from an abbreviated name.</p>
</div>
<h4>Offline</h4>
<ul>
  <li>In <b>CBZ, CBR, CB7 and CBT</b> files, the program reads the <code>ComicInfo.xml</code> inside, when there is one: series, number, volume, title, year, publisher, writer and penciller. It is the most reliable data, with one exception: if the <code>ComicInfo.xml</code>'s series is another than the file name's (the English original of a translated edition, for instance), the name's series and title count, since that is what you called the file.</li>
  <li>Without it (and always for <b>PDF, EPUB and Kindle books</b>), it uses the file name. It understands issue numbers (<code>Series 012</code>, <code>#12</code>, <code>No. 12</code>, <code>Issue 12</code>, <code>#12.1</code>), volumes or tomes (<code>v02</code>, <code>Vol. 3</code>, <code>Vol. III</code>, <code>(Vol.03)</code>, <code>Tome 5</code>, <code>T05</code>, <code>Book 3</code>), manga chapters (<code>Ch. 21</code>, <code>Chapter 21</code>, <code>c045</code>), the year in brackets and the count (<code>(of 6)</code>, <code>#2 of 6</code>). What comes between the volume and the number belongs to the series (<code>Series Vol. 2 Annual #01</code> is the annual, not issue 1). A number followed by a word is part of the name (<code>Name with 714 Words</code>, <code>10 Years</code>), and a leading number followed by a dash is the issue's (<code>19 - Story Name</code>). Marks like <code>(Digital)</code>, <code>(c2c)</code> and group names in brackets are ignored.</li>
  <li>A file with just a number (<code>012.cbz</code>) takes its series from its folder; a folder named <code>Series Name (2012)</code> also gives the series' year, and a folder <code>Vol. 3</code>, the volume.</li>
  <li>A name with no spaces, words run together (<code>CaptainAuroraSpecial012.cbz</code>), is split where a capital follows a small letter and where a number follows a word: <code>Captain Aurora Special 012</code>. Names like <code>McLane</code> and a small first letter (<code>iHero</code>) stay together. Limitation: run-together acronyms (<code>XMenAnnual</code>) may be split in the wrong place; fix it in the choice window or with <b>Edit the details</b>.</li>
  <li>In a name that starts with its number (<code>19 - Story Name</code>), the number is the leading one: numbers inside the title do not count.</li>
  <li><b>The series is the folder's name</b>: for a folder of one series, with files that carry the story's number and title (<code>Series Name (Complete)/01 - Story Name</code>). Each file gets the folder's series (without the year and what is in brackets), and what its name had becomes the title: <code>Series Name #001 - Story Name</code>. When the name only repeats the series, or part of it (<code>SERIES v01</code> in a folder with the original and the translated name), there is no title. It is off by default, because in a folder that is not a series' (<code>Downloads</code>) its name would become everyone's series.</li>
  <li>A one-shot or collection without a number gets the series and year (<code>Album Name (2024)</code>), without the marks of the original name.</li>
  <li>Some programs write accented letters as their code between underscores (<code>M_244_nica</code> for <i>Mônica</i>); the program puts them back.</li>
  <li>Files without even a series to be found are left as they are.</li>
</ul>
<h4>Looking it up in a catalog</h4>
<p>In <b>Where to look</b>, choose the catalog:</p>
<ul>
  <li><b>Grand Comics Database</b> (comics.org): made by volunteers, with editions from many countries. It gives the series' name as published, the year, the publisher and the issues' numbers. It works best with a <b>free comics.org account</b>, entered in <b>Options → Grand Comics Database</b>. Without an account, the GCD takes only about 30 requests an hour, and may stop taking them; the first search without one says so.</li>
  <li><b>Metron</b> (metron.cloud): made by volunteers, strong in American comics, with every issue and its barcode. It asks for the <b>token</b> of a free Metron account, pasted in <b>Options → Metron</b>. Only there can an issue be found by its <b>barcode</b> (see below).</li>
  <li><b>Comic Vine</b> (comicvine.gamespot.com): strong in American comics, with each issue's title. It asks for a free key, pasted in <b>Options</b>.</li>
  <li><b>MangaDex</b> (mangadex.org): manga, with no account or key. It gives the series' name and year (in your language, when there is one, or in English) and the author; the volume and chapter stay the file's.</li>
  <li><b>AniList</b> (anilist.co): manga, with no account or key. It gives the series' name, year, author and number of volumes; the volume and chapter stay the file's.</li>
  <li><b>MangaUpdates</b> (mangaupdates.com): manga, with no account or key. It gives the series' name, year, author, original publisher and number of volumes; the volume and chapter stay the file's. The data comes from MangaUpdates.</li>
</ul>
<p>On AniList and MangaUpdates, when the file's name is one of the series' names (a translation, say), the series keeps that name; otherwise it takes the English name (AniList) or the main one, often romanized Japanese.</p>
<ol>
  <li>Click <b>Look up the series</b>. Files are grouped by series (or use <b>Series to look for</b> for all of them at once). When only one series has that name and the files' year (or is the only one found) and enough issues for their numbers, it is picked by itself; without the year the name is not enough (a translation of a new series may carry an old one's name), and you choose; otherwise you choose among the publications, shown with country, language, starting year and number of issues. If the full name finds nothing (<i>Series: Story</i>), the search tries the series alone.</li>
  <li>In the picker you can search again with another name and narrow the list by the <b>Year</b> the series began and the <b>Publisher</b> (part of the name will do; the manga catalogues are not searched by publisher). Series with fewer issues than the files' numbers go last. The GCD compares names letter by letter: case and accents do not count, but punctuation does, so the program searches the name as typed and also without its punctuation (<i>Series: Name</i> also finds <i>Series Name</i>). With the year, the GCD is asked for the name's longest word, and punctuation no longer gets in the way: <i>Series Name</i> also finds <i>Series: Name</i>. For the publisher, the short name the catalogue uses will do (<i>Titan</i> is found with <i>Titan Comics</i>), and several can be given, separated by <code>;</code>. On the GCD, the publisher costs one more request for each different publisher found (up to 12, the most frequent first): add the year to keep them few, above all without an account.</li>
  <li><b>Publishers to leave out</b> (in the rule): series from these publishers never come up in searches, the automatic one or the choice window's; only by a pasted link. Useful when a publisher with series of the same name keeps coming up instead of the right one. Separate with <code>;</code>; part of the name is enough, as in the Publisher field. Limitation: MangaDex and AniList do not tell the publisher, so nothing is left out of them.</li>
  <li>Each file is matched to its issue by number (or by volume, for manga numbered by volumes; a one-shot, with the series' only issue). Those that do not match get the series' name with their own number, in the same folder as the others, and open the review, with the series' list of issues, to choose the exact issue. <b>None of these</b> brings back the name the file says.</li>
  <li>The review shows the <b>file's cover</b> (its first page; in a PDF, the first page drawn) and compares it with each issue's cover: those with the same cover move to the top with the <b>same cover</b> badge, which also counts the same art in another language. With up to 60 issues with a cover, they are compared at once; with more, press <b>Compare covers</b> (the first 300; each cover is downloaded once a session). A variant cover, or an opening page before the cover, does not match.</li>
  <li>In <b>Choose the series</b>, the file's cover shows in the corner and is compared with the same issue's (or volume's) cover in each of the first 9 series: those that match move up with the <b>same cover</b> badge, once all are compared. This tells the right publication from another of the same name. It works with Metron, Comic Vine and MangaDex (one or two more requests a series; series with over 200 issues are left out); with AniList and MangaUpdates, which only have the series' cover, only for volume 1. <b>The Grand Comics Database does not give its covers to programs</b> (neither in the series list nor in the issues): with it there is no cover comparison. Click a cover (the file's, a series' or an issue's) to see it large, beside the file's cover; Esc or a click closes it. Covers show up gradually: each series asks the catalogue for its issue list and then downloads the cover, so the time depends on how fast the site answers and on the gap it requires between requests (the program waits 3 seconds between Metron's, about 1 second on Comic Vine and half a second on MangaDex). With Metron, comparing the 9 series can take half a minute; you can choose meanwhile.</li>
</ol>
<ul>
  <li><b>Ready-made template</b>: <b>Renome default</b> (which also works for Komga, which takes each folder as a series) or <b>Kavita</b> (without the title after " - ", which Kavita does not read). Both fill in the template and folders and turn series folders on, since both servers want each series in its own folder. You can change them freely afterwards.</li>
  <li><b>Template</b>: <code>{series}</code>, <code>{series year}</code>, <code>{number}</code> (three digits: <code>012</code>), <code>{volume}</code> (two), <code>{chapter}</code> (three), <code>{title}</code> (the issue's), <code>{year}</code> (the issue's), <code>{count}</code>, <code>{publisher}</code>, <code>{writer}</code>, <code>{artist}</code> and <code>{id}</code> (the catalog's). The default is <code>{series} v{volume} #{number} c{chapter} - {title} ({year})</code>: a missing value goes along with the mark stuck to it (<code>v</code>, <code>#</code>, <code>c</code>), ending in a dot (<code>Vol. </code>) or the dash before it. So an American issue becomes <code>Series #012 (2019)</code>, a manga volume, <code>Series v03</code>, and a collection with a title, <code>Series v01 - Title (2018)</code>.</li>
  <li><b>More fields</b>, from the <code>ComicInfo.xml</code>: <code>{story arc}</code>, <code>{imprint}</code>, <code>{format}</code>, <code>{genre}</code>, <code>{inker}</code>, <code>{colorist}</code>, <code>{letterer}</code>, <code>{cover artist}</code>, <code>{editor}</code>, <code>{translator}</code>, <code>{pages}</code>, <code>{age rating}</code>, <code>{language}</code>, <code>{alternate series}</code>, <code>{alternate number}</code>, <code>{gtin}</code>, and the cover date (the catalogue's, when the issue is found there). Dates: <code>{date}</code> (<code>2010-05-03</code>), <code>{month}</code> (<code>05</code>), <code>{day}</code> and the month's name in the field's language: <code>{month name}</code> gives <code>May</code>, <code>{nome do mês}</code> gives <code>maio</code> and <code>{nombre del mes}</code> gives <code>mayo</code>. <code>{scan info}</code> is who scanned it: the <code>ComicInfo.xml</code>'s, else the last note in brackets in the name that is no year or known word (<code>(Group)</code>), or what follows <code>--</code>. What follows <code>--</code> or <code>__</code> never goes into the series, and <code>c2c</code> and <code>FCBD</code> are ignored.</li>
  <li><b>Other formats of details</b>: without a <code>ComicInfo.xml</code>, the <code>MetronInfo.xml</code> inside the file is read (series, number, volume, stories, cover date, publisher and imprint, creators by role, arc, pages, age rating, language, GTIN and the Comic Vine id); without both, the details some programs keep in the zip's comment (ComicBookInfo).</li>
  <li><b>Optional parts</b>: a part between <code>&lt; &gt;</code> only shows when every variable in it has a value (the <code>&lt; &gt;</code> signs do not go into the name). <code>{series} #{number}&lt; - {writer}&gt;</code> only adds the writer when it is known. It also works in the folder template.</li>
  <li><b>Fallback</b>: <code>{a|b}</code> puts in the first of those fields that has a value. <code>{title|year}</code> gives the title, or the year when there is no title. It may have more than two (<code>{a|b|c}</code>) and works inside an optional part.</li>
  <li><b>Digits</b>: <code>{field:N}</code> writes the numbers with N digits. <code>{a:3}</code> gives <code>005</code> instead of <code>05</code>, and <code>{a:1}</code> gives <code>5</code>, with no zeros in front. Decimals (<code>12.1</code>) and the disc before the track (<code>1-05</code>) stay as they are; text without a number does not change.</li>
  <li><b>Organize into series folders</b>: each comic goes into <code>{series} ({series year})</code> (the folder template can be changed; each <code>/</code> is a level). A comic already in a folder named after its series stays where it is, even if the folder is named another way (<code>Series Name Vol. 2 (1988-1998)</code>, <code>Series Name/Vol. 1</code>, <code>Series Name</code> for a special <code>Series Name - Special</code>, or a slightly different spelling). A folder where every comic is from one series counts as that series' folder, whatever its name (<code>My comics</code>): the new folder goes next to it, not inside, and whatever stays in it follows the leftovers rule (see Preview and conflicts). The comics in the list are arranged together, as a library:<ul><li>each series gets one spelling, the most common in the list (case, accents and one letter apart in a word, as in <code>Apocalipse</code> and <code>Apocalypse</code>, count as the same series), in the folder's name and the files';</li><li>a special or one-shot goes into the folder of the series its name starts with (<code>Series Name - Special</code> into <code>Series Name</code>; when there are several, the one with the longest name);</li><li>one-shots that share what comes before " - " (<code>Series Name - Album One</code>, <code>Series Name - Album Two</code>) go together into a folder named after it;</li><li>the others each go into their series' folder, even with a single file.</li></ul>Undo puts everything back.</li>
</ul>
<h4>Barcode (Metron)</h4>
<p>With <b>Metron</b>, a comic with its barcode recorded in the <code>ComicInfo.xml</code> (the GTIN field) or the <code>MetronInfo.xml</code> is found straight by it, with the exact issue, without picking the series. With <b>Read the barcode printed on the pages</b>, the program also looks for the code in the picture of the first and the last two pages (the cover and the back cover) of the comics that do not have it recorded: the UPC of American comics, with the 5 extra digits that tell the issue and cover, or the ISBN of a collected edition. A code read this way also goes into the <code>ComicInfo.xml</code> when the details are written. Those not found by their code go on to the search by name.</p>
<h4>Writing the details into the file</h4>
<p>With <b>Write the details into the file (ComicInfo.xml)</b>, after renaming, each CBZ matched to an issue in the catalogue gets a <code>ComicInfo.xml</code> inside it with series, number, title, issue count, volume, cover date, writer, artist, publisher, the issue's web page in the catalogue and whatever else the file already told (story arc, imprint, colorist…). Komga, Kavita and comic readers read this file. If the CBZ already had one, only the fields that change are replaced: the summary, the page list and the rest stay. The pages are copied as they are, losing no quality. Comics whose names are already right get the details too (they count in the <b>Rename</b> button), and those that already have the same details are skipped. Those found on MangaDex, AniList and MangaUpdates are marked as manga.</p>
<p>The writing is done in a copy that takes the file's place only at the end; if the program is closed halfway, what was already written goes to the <b>History</b>. Undo puts the old <code>ComicInfo.xml</code> back, or takes out the one added. As the content changes, torrents no longer recognise these files.</p>
<h4>Editing the details by hand</h4>
<p>For what no catalogue finds (local editions, fanzines, rare scans), select the comics in the list and click <b>Edit the details</b>, in the rule. In the window, type series, series year, volume, number, title, year, publisher, writer and artist. What you type counts instead of what the file and the catalogue say: the new name is made from it and, with <b>Write the details</b>, it goes into the <code>ComicInfo.xml</code> (with no catalogue address). With several selected, only the fields you change count for all (useful to fix the series or publisher at once); a field with different values shows empty and stays as each one has it. Limitations: typed details last while the program is open and the files are in the list (like searches); <b>Clear</b> forgets them and Ctrl+Z does not undo them; other fields (story arc, colorist, summary) are not edited here.</p>
<h4>Removing the ComicInfo.xml</h4>
<p>With <b>Remove the ComicInfo.xml from CBZ files</b> (and <b>Write the details</b> off), each CBZ of the rule that has a <code>ComicInfo.xml</code> is left without it after renaming. It serves to clear wrong details another program wrote. The new name is made first, still from what it said. With <b>Write the details</b> on, the option becomes <b>Write from scratch</b>: the <code>ComicInfo.xml</code> of comics found in the catalogue keeps only what the catalogue tells (the page list stays); those not found are left as they are, since what they say is what names them. Undo puts the old one back. Limitations: only the <code>ComicInfo.xml</code> goes; the <code>MetronInfo.xml</code> and details in the zip's comment (ComicBookLover) stay; a comic converted to CBZ does not go through this clearing.</p>
<h4>Converting to CBZ</h4>
<p>In <b>Convert to</b>, <b>Lossless CBZ</b> converts CBR, CB7, CBT, PDF, EPUB, MOBI/AZW3 and picture folders: each comic in RAR, 7z or TAR becomes a CBZ, the format every reader opens. The extension changes in the preview already (<code>Name.cbr</code> → <code>Name.cbz</code>), and <code>.cbz</code> files that are really RAR or 7z are converted too, even without a new name (they count in the <b>Rename</b> button). The pages are copied as they are, in the same order and without losing quality. A <b>PDF</b> is converted page by page, always in the way that keeps the most. When the page is a single picture, as in a scanned comic, the picture comes out as it is: JPEG stays JPEG; others become PNG, losslessly. That also goes for pictures in JPEG 2000, JBIG2 and fax, which are decoded losslessly and written as PNG. CMYK pictures (print) become RGB, with approximate colors. What is drawn under the picture, such as the background and frame of a web page printed to PDF, is left out, as long as the picture covers nearly the whole page. A page the PDF shows turned or mirrored comes out upright: a JPEG is turned losslessly when its size allows (nearly always); otherwise it becomes a PNG, bigger but also lossless, and an empty page becomes a white page as big as the others. Only when none of that fits (real text and drawing, layered pages, several pictures on a page, stamps and comments over it) is the page <b>drawn</b> as a reader shows it, at the resolution of its sharpest picture (or, when it has none, at <b>Size of drawn pages</b>: 1600, 2400 or 3200 pixels on the long side), and written as a PNG or, when much smaller, a JPEG. Several pages are drawn at once, one per processor core. In the preview, a PDF that will have drawn pages gets the tag <b>N page(s) drawn</b>, and the notice at the end says how many were. In <b>PDF pages that are not just a picture</b>, <b>Do not draw</b> leaves such PDFs as they are: only those that can be converted without drawing anything are. </p>
<p>An <b>EPUB</b> or <b>Kindle</b> book (MOBI, AZW3) is converted when every page of it is a picture, as in comics sold in these formats: the pictures come out as they are, in reading order, cover first. A book with text (a page with more than a number, or with no picture) is not a comic and stays as it is, since the text would be lost; so does an EPUB or Kindle book with DRM. A <b>folder of pictures only</b>, added with <b>Folders (rename the folders themselves)</b>, gets the comic's name and becomes a CBZ with its pictures (and those of its subfolders, as chapters), in number order; a <code>ComicInfo.xml</code> in it goes along. A folder with any other kind of file (video, document) stays as it is.</p>
<p>With <b>Write the details into the file</b> on, the PDF's, EPUB's or Kindle book's own title and author go into the <code>ComicInfo.xml</code> when the catalogue does not give them. With <b>Write the details into the file</b> on too, the <code>ComicInfo.xml</code> goes into the new CBZ; without it, what the original had goes as it was.</p>
<p>The CBZ is written in a copy beside and takes the original's place only when complete and checked. In <b>The original file</b> you choose what happens to it. <b>Keep beside</b> leaves the original in the same folder, with the new name and its own extension (<code>Name.cbr</code>; a folder takes the new name, with no extension); undo puts it back and deletes the CBZ. <b>Delete</b> sends the original to the system's Trash, where it can be recovered; undo only gives the CBZ its old name back, as a CBZ.</p>
<p><b>Convert to</b> is a single choice: <b>Do not convert</b>, <b>Lossless CBZ</b>, <b>Reduced CBZ</b> or <b>E-book</b>. The lossless conversion only swaps the file and leaves the pictures alone; to fit them to a device (contrast, cropping, double pages…), choose <b>E-book</b> and, in <b>E-book format</b>, <b>CBZ</b>. A rule that asks for both at once (the command line allows it) makes only the e-book.</p>
<p><b>Rename the pages in sequence</b> (with <b>Lossless CBZ</b>): inside a CBZ the pictures often have meaningless names (web addresses, <code>p-10.jpg</code>), and many programs show those names as the index. With the option, the pages are named <code>001.jpg</code>, <code>002.jpg</code>… (<code>0001</code> in volumes of a thousand pages or more), in the order the reader shows them (the natural order of the names: <code>p2</code> before <code>p10</code>). Folders inside the CBZ are flattened into one sequence. Only the names change: the pictures stay as they were, byte for byte, in any format (JPEG, PNG, WebP). Files that are not pages (<code>Thumbs.db</code>, <code>.DS_Store</code>, <code>__MACOSX</code>) go; the <code>ComicInfo.xml</code> stays and its list of pages is <b>made again</b> (number, size in bytes and in pixels, cover on the first); the marks of the old list (cover, double page, bookmark) follow their pages. A CBZ already like this, with the right list, is not written again. <b>Undo</b> gives the old file back.</p>
<p><b>Reduced CBZ</b>: makes a CBZ of pages in sequence (as above) with the pictures larger than the limit made smaller: <b>Largest page size</b> is the longer side, in pixels (1200 for a phone, 1600, 2048 for a tablet, or another value). Smaller pages stay untouched, byte for byte, and nothing is enlarged. A reduced picture stays in the format it had (JPEG, with the chosen <b>quality</b>, 85 by default; a PNG stays a lossless PNG); a GIF becomes a PNG, and other formats become JPEG. Writing a JPEG again loses a little sharpness. With <b>Format of the pages</b> on <b>WebP</b> or <b>AVIF</b>, every page is made again in that format (the quality applies to them) and the file gets much smaller; but not every reader opens WebP and AVIF (many devices and older comic programs do not), and AVIF takes long to make: check your reader with one file before converting the collection. It also applies to the CBZ of <b>E-book</b> with format <b>CBZ</b>. The reduced CBZ (and the renumbering) is made even for comics the rule does not rename; one that is already as asked stays as it is. A page Renome cannot read (an AVIF, for instance) is not lost when only renumbering. Undo gives the old file back.</p>
<h4>E-book for readers, tablets and phones</h4>
<p>In <b>Convert to</b>, choose <b>E-book</b> and, in <b>E-book format</b>, the format; after renaming, each comic (CBZ, CBR, CB7, CBT or PDF of pictures) becomes a <b>fixed-page</b> book, one page per picture. In <b>For the reader</b>, choose your device, for pages the size of its screen: the most used come first, then 127 Boox, Kindle, Kobo, Nook, PocketBook, reMarkable, Supernote, tolino and Xteink models, plus iPad, Android tablet and phone, grouped by brand and line, newest first, each with its screen size and whether it is colour. The formats the device does not open as it comes are marked in the menu, with a word on which to use (a Kindle, for instance, opens only AZW3 and PDF); they can still be chosen. If you use another reading program on it, such as KOReader on a jailbroken Kindle or Kobo, or an app, turn on <b>I use another reading program on it</b> and the warning goes. The formats:</p>
<ul>
  <li><b>AZW3</b>, for Kindle (copy it over the cable to the <code>documents</code> folder).</li>
  <li><b>EPUB</b>, for reading apps and tablets; <b>KEPUB</b> is the same book named as Kobo's own reader uses (<code>Name.kepub.epub</code>), faster there.</li>
  <li><b>Fitted CBZ</b>: a CBZ with the pages already cut, split and sized to the screen, for KOReader and older Kindles. A CBZ made into a CBZ is remade in place, and the old one is kept in the history.</li>
  <li><b>PDF</b>, for reMarkable and the Kindle Scribe (which shows PDF better than AZW3). A PDF of pictures made into a PDF is remade in place too.</li>
</ul>
<p>The book carries the details of the issue found or typed in the details editor (series, number, title, writer, publisher, year), or those of the <code>ComicInfo.xml</code>, and a manga (from a manga source, or with <code>Manga</code> set to <code>YesAndRightToLeft</code>) opens right to left. The original stays beside, with its own extension, or goes to the Trash, and undo brings it back.</p>
<ul>
  <li><b>Size</b>: pages are shrunk to fit the chosen device's screen (or <b>Another size</b>, typed in); on grey-screen readers they are saved in grey, which makes the file smaller without changing what is seen. <b>Original size</b> leaves the size alone.</li>
  <li><b>Limits</b>: makers do not always give the exact resolution; some screens (the 2026 Kindle Paperwhite and Colorsoft, the Xteink X3) come from third-party measurements or from the same earlier model. tolino readers from before 2024 do not open CBZ. The Xteink X3 and X4 as they come read only simple EPUB, on a small screen with few greys: comics may look poor on them.</li>
  <li><b>Cut the empty margins</b>: removes the even white or black borders scanning leaves, keeping a little room. With <b>Cut the page number too</b>, a number or small mark alone at the top or bottom, apart from the drawing by margin, goes with them.</li>
  <li><b>Double pages</b> (wider than tall): <b>split in two</b>, in reading order (in a manga, the right one first); <b>turn whole</b>, to read with the reader sideways; <b>turn, then split</b> (the whole one and both halves); or leave them. A wide cover, scanned together with its back, keeps only the front (the right half; in a manga, the left).</li>
  <li><b>Improve contrast</b> (on by default): stretches the tones so a scan's greyish black becomes black and a yellowed background white; on ink screens, it darkens the middle tones a little, which they show too light.</li>
  <li><b>Enlarge small pages</b>: a page smaller than the screen is enlarged to fill it.</li>
  <li><b>Use only the screen's 16 greys</b> (grey screens): the page is reduced to the 16 tones the screen shows and saved as PNG when that is smaller than JPEG, which nearly always happens with line drawings.</li>
  <li><b>Soften dot patterns</b> (colour ink screens such as Colorsoft and Kobo Libra Colour): a light blur reduces the "rainbow" that fine halftone dots make on those screens.</li>
  <li><b>Webtoon</b>: a very long vertical strip is cut into pages as tall as the screen, in the white (or black) gaps between panels.</li>
  <li><b>Join the issues into a volume</b>: issues of the same series (and volume) in the same folder become one book, <code>Series #1-5</code>, with one table of contents entry per issue, in number order. The comics stay in the folder, renamed in their own format, and undo deletes the volume and brings the names back. A lone issue becomes a book on its own.</li>
  <li><b>Largest book size</b>: above it, the book is made in parts (<code>Name.azw3</code>, <code>Name (2).azw3</code>…), each titled to say which it is (<code>(2/3)</code>); undo deletes the parts. Sending to a Kindle by e-mail takes up to 50 MB, and the app and site up to 200 MB.</li>
</ul>
<p>A page that needs no change (no cut, split, shrink or tone change) goes as it was, without losing quality. The others are saved as good-quality JPEG; when the original scan was heavily compressed already, a little more, so the book does not grow.</p>
<p><b>Limitations:</b> folders of pictures and comics that are EPUB or MOBI already are not made into e-books (convert them to CBZ first); the book is made of pictures (the text in the balloons cannot be searched or enlarged as letters); a double page that is not clearly wider than tall is not split, and a very wide single page (a poster) is; margin cutting does not recognise textured or graded borders, and the page number is only recognised when apart from the drawing by margin; the contrast change applies to the whole page (it does not lighten just one dark part); webtoons are cut where a row is even and white or black, and a strip without such gaps is cut through a panel; on the Kindle Scribe and colour Kindles PNG is not used (they show PNG pages blank), and there PDF tends to work better than AZW3; to join issues, all of them must have their series found or typed, and the volume takes the first one's details; a book made in parts is cut between pages, without looking at where each issue ends. fixed-page AZW3 has been tried on a Kindle Paperwhite, but not on every Kindle model; to send it to a Kindle, copy it over the cable to the <code>documents</code> folder (the Kindle's e-mail takes EPUB, but converts it again).</p>
<h4>Missing issues</h4>
<p>With <b>Show the missing issues</b> (on by default), after the lookup the list gets faded rows for the series' published issues that no file in the list holds, such as <code>#7 · Title</code>, with the cover date. They sit where the issue belongs, between its neighbours, and the bottom bar says how many are missing. They are only a notice: they cannot be selected and are left out of counts and renaming. <b>Click that count</b> to save the missing issues to a CSV file (series, number, title and cover date); the window opens in the series' folder. Only series with some file matched to an issue count.</p>
<h4>Limitations</h4>
<ul>
  <li><b>CBR</b> (RAR) files are read with libarchive, an open source library built into the program. It opens almost all of them, but a few old RAR files fail (the official RAR program opens them): those stay as they are and show up in the error list. RAR files with a password and RAR files split into parts (<code>.part1.rar</code>) are not converted. RAR files cannot be written: to write details into a CBR, it has to be converted.</li>
  <li>Very unusual file names may be read wrong (a number that is part of the series' name, for instance). Check the <b>New name</b> column before renaming.</li>
  <li>Catalogs have gaps: Brazilian and other countries' editions may be missing on Comic Vine, and the GCD, made by volunteers, may be incomplete. When the right series is not there, skip it: the files keep the name they say themselves. The search does not always find a series by a translated name; in the picker, you can search again with another name (the original, for instance).</li>
  <li>On the GCD, the review shows only the issues' numbers, without titles or covers: fetching them would take one request per issue. A series with the same name in another language (the French edition, when there is one in yours) is not picked by itself.</li>
  <li>The GCD and Comic Vine count <b>issues and volumes</b>, not chapters: loose manga chapters are not looked up and keep the name read from the file. So does Metron. MangaDex, AniList and MangaUpdates give the series only.</li>
  <li><b>Request limits</b>: the GCD takes about 25 a minute with an account (about 30 an hour without one); Comic Vine, about 200 an hour, for non-commercial use only; Metron, about 20 a minute and 5,000 a day (a series with many issues takes one more request for each 100 issues, and the program waits 3 seconds between them); AniList, non-commercial use only and about 30 a minute. The program uses few per series and keeps the answers while it is open; if you reach a limit, wait a little and search again.</li>
  <li>The <b>missing issues</b> follow the catalogue's list: annuals, specials and oddly numbered issues (<code>#1.5</code>, <code>#0</code>) show up as missing if you lack them, and a series with hundreds of issues, of which you have a few, floods the list. Turn the option off then. The GCD's list has no cover dates.</li>
  <li>The <b>barcode</b> only helps on Metron, and only when Metron has that issue's code (many old ones and Brazilian ones do not). Many files have no back cover, or have it with the code cropped, blurred or too small; PDFs are not read (their pages would have to be drawn). A code shared by many issues (the UPC without the 5 extra digits, used on newsstand copies) does not tell the issue and is ignored. Reading the pages takes from half a second to a few seconds per file, so a large collection takes long. Rarely, a mark in the picture may be read as a valid code of another issue: check the preview.</li>
  <li><b>MangaDex</b>, <b>AniList</b> and <b>MangaUpdates</b> have no list of a manga's volumes (only of the chapters readers uploaded, and those of licensed manga have usually been taken down). So there the missing ones are only those missing <b>between your files</b>, from 1 to the highest number you have (by volume when every file has one, else by number or chapter): what comes after the last does not show.</li>
  <li>The <b>GCD</b> lists each variant cover as an issue of its own with the same number; the program keeps one a number (the regular cover, when there is one), in the count, the review and the missing issues.</li>
  <li>Details are only <b>written into CBZ</b> files (that are ZIPs inside). CBR, CB7, CBT, PDF, EPUB and Kindle files get them only when converted; EPUBs that are not comics can get them through the book rule. A damaged file is not changed and shows up in the error list. With the options off, the file is never changed.</li>
  <li><b>Converting</b> reads and writes each whole file: a large collection takes time and needs free space for one copy at a time. The CBZ is about the size of the original (sometimes a little bigger, since the pages are not compressed again). With <b>Keep beside</b>, both stay in the folder, and Komga and Kavita show both until you delete the originals. With <b>Delete</b>, undo does not bring the original back: it stays in the Trash until you empty it. A file that could not be converted (damaged, with a password) goes back to the extension it really has (<code>Name.cbr</code>).</li>
  <li>A <b>drawn</b> page is a picture of the page: text stops being text, the resolution is fixed and the file is much bigger than the PDF (a 1 MB text book can become a 90 MB CBZ). Layered pages lose a little when merged. Drawing is done by <code>hayro</code>, an open source library built into the program, which does not yet reproduce everything in PDFs (some color blending and transparency modes), and takes a few seconds per book. Password-protected PDFs are not converted. Pictures kept inside the page's content are taken out as they are only when not compressed (the others are drawn).</li>
  <li>An <b>EPUB</b> or <b>Kindle</b> book with text is not converted, not even an illustrated book or a comic that carries the balloons' text over its pictures: a CBZ holds only pictures, and there is no way to draw the book's text on them. Neither are those with several pictures on a page (where each one goes would be lost), those with DRM (nearly all bought in stores) and Kindle books with the format's stronger compression (some made by Amazon's program). Internet Archive EPUBs, made by text recognition, have pages without pictures and are not converted. An AZW3 kept beside keeps that extension; a MOBI, or an AZW3 with both versions of the format, becomes <code>.mobi</code>.</li>
  <li>A <b>folder of pictures</b> is only converted if it holds nothing but pictures (JPEG, PNG, GIF, WebP, AVIF, JPEG XL), the <code>ComicInfo.xml</code> and the files the system makes by itself (<code>Thumbs.db</code>, hidden files), up to three levels of subfolders. A photo folder is pictures only too: if it is in the list with the rule on, it becomes a CBZ, so check the preview.</li>
  <li>Only what the catalogue (or the file itself) tells is written: on the GCD, issues come without titles, and the manga catalogues only give the series. A <code>MetronInfo.xml</code> the file has is not updated.</li>
</ul>
<p class="tip">Only the searched series name and the series' and issues' numbers are sent to the catalogs, never the full file name, the folders or the content. The GCD sign-in goes only to comics.org.</p>`,
  },
  {
    id: "r-photo",
    title: "Photo",
    sub: true,
    html: `
<p>Names phone and camera <b>photos and videos</b> by <b>when they were taken</b> and, if you want, organizes them in folders by date. Works offline: everything is read from the files themselves.</p>
${ex("IMG_4821.JPG", "2019-05-12 14.30.22.JPG")}
${ex("IMG-20190513-WA0001.jpg", "2019-05-13.jpg")}
<h4>Where the date comes from</h4>
<ol>
  <li><b>From inside the file</b>: in photos, the EXIF date (JPEG, HEIC, PNG, WebP, TIFF and TIFF-based RAW files such as DNG, CR2, NEF, ARW, PEF and SRW); in MP4, MOV, M4V and 3GP videos, the recording date.</li>
  <li><b>From the file name</b> (on by default): <code>IMG_20190512_143022</code>, <code>PXL_20190512_143022123</code>, <code>VID_20190512_143022</code>, <code>IMG-20190512-WA0001</code> (WhatsApp: the day the photo arrived, see the limitations), <code>Screenshot_2019-05-12-14-30-22</code>, <code>WhatsApp Image 2019-05-12 at 14.30.22</code>, <code>2019-05-12 14.30.22</code>. A name with the day alone leaves the time empty. For <b>videos</b>, a name with date and time (<code>20260913_185946</code>, <code>VID_…</code>) wins over the date inside: the phone puts the start of the recording in the name, while the video usually holds when the file was closed, seconds or minutes later.</li>
  <li><b>From the change date</b>, only if you turn the option on. On a copied, downloaded or received photo it is usually when it was copied.</li>
</ol>
<p>With none of them, the file <b>stays as it is</b> and gets a mark in the list; the card says how many did. A date taken from the name or the change date gets a mark too (hover to see where it came from).</p>
<h4>Set the date by hand</h4>
<p>When a photo's date is wrong or missing (a photo received through WhatsApp loses the date it was taken and only keeps, in its name, the day it arrived), select the photos and videos in the list and click <b>Set the date</b> in the rule. Type day, month and year and, if you like, hour and minute. The typed date counts over every other: the file is named by it, goes to that date's folder and, with <b>Set the file date</b>, gets it as its modified date. Without a time, each photo keeps the time it had (from inside it or its name), or none. With several selected, all of them get the fields you change. Clearing every field goes back to the file's date. The mark in the list says <b>Date typed by hand</b>. Limitations: the date is not written inside the photo (in the EXIF), only in its name, folder and modified date; it lasts while the program is open and the files are in the list; <b>Clear</b> forgets it.</p>
<h4>Template</h4>
<p>Use <code>{year}</code>, <code>{month}</code>, <code>{day}</code>, <code>{hour}</code>, <code>{minute}</code>, <code>{second}</code>, <code>{date}</code> (2019-05-12), <code>{month name}</code>, <code>{camera}</code> (make and model, like <code>Apple iPhone 12</code>), <code>{width}</code>, <code>{height}</code> and <code>{name}</code> (the current name). The ready templates give <code>2019-05-12 14.30.22</code>, <code>20190512_143022</code>, with the camera in brackets, or the date before the current name. What is left empty (a time not known, a camera the photo does not tell) goes, with the separators and brackets around it.</p>
<h4>Where the photo was taken</h4>
<p><code>{city}</code>, <code>{state}</code> and <code>{country}</code> say where the photo was taken, from the GPS position stored in it (phones store it when location is on, in photos and videos). They work in the name and in the folders: <code>{year}/{country}/{city}</code>, <code>{year}-{month}-{day} - {city}</code>. The place comes from a list of the world's cities kept inside Renome (GeoNames, places of 500 people or more): <b>nothing is sent to the internet</b>. The country comes in the program's language; the city and state as GeoNames writes them (usually in the country's language or in English: <code>São Paulo</code>, <code>Munich</code>, <code>State of Berlin</code>). A photo without GPS leaves them empty; the marks around them go, as with <code>{camera}</code>.</p>
<p><b>Limitations</b>: it is the nearest city, weighed by size (an outlying district of a big city gets the city, not the small town next to it), not a map with borders. Near a border, the photo may land in the town next door. In Brazil, Portugal and Japan districts give the municipality's name; elsewhere, a large district may show instead of the city (<code>Brooklyn</code>, <code>Manhattan</code>). Far from any place (over 150 km, at sea), it stays empty. Photos only: videos' positions are not read.</p>
<h4>Files that go together</h4>
<p>In one folder, files with the <b>same name before the extension</b> are one photo and get the same new name: the JPEG and the RAW (<code>IMG_0001.JPG</code> and <code>IMG_0001.CR2</code>), the edits (<code>IMG_0001.xmp</code>, <code>IMG_0001.CR2.xmp</code>, the iPhone's <code>.AAE</code>) and a Live Photo's photo and video (<code>IMG_0001.HEIC</code> and <code>IMG_0001.MOV</code>). The date is that of the file that has it inside (the photo before the RAW and the video).</p>
<h4>Photos of the same second</h4>
<p>Photos in a burst, and photos whose new name the folder already has, get <code>-1</code>, <code>-2</code>… instead of a conflict, in the order of their current names; files that go together get the same number. Named so, they stay so the next time. Identical copies get no number: the conflict says they are the same. Two versions of one photo that are not exact copies (a 15 MB original and a recompressed 500 KB JPG), though, <b>are both taken</b>, each with its number. To keep only the better one, open <b>Compare</b> on the similar pictures before renaming and use <b>Keep only the largest</b>.</p>
<h4>Options</h4>
<ul>
  <li><b>Fix the clock</b>: hours added to the camera's date and the name's (not the change date, nor a name with the day alone), for a camera with its clock wrong or travel photos in another time zone. It applies to every file in the list: to fix one camera's only, filter the list first.</li>
  <li><b>Organize in folders by date</b>: a folder template with <code>/</code> between levels (<code>{year}/{year}-{month}</code>, <code>{year}/{month} - {month name}</code>…). The folders are made in the folder you added; if it is a date folder already (<code>Photos/2019/2019-05</code>), in the folder above them. Folders left empty are deleted.</li>
  <li><b>Set the file date</b>: the change date of the files renamed or moved becomes the photo's, which helps galleries and phones that sort by it. The file's content is not changed, and undo puts the old date back.</li>
</ul>
<p><b>Identical copies</b> and <b>similar photos</b> keep working with the rule: they show in the footer, and double-clicking one's mark opens the side-by-side comparison, from where the extra ones go to the Trash (see <b>Identical copies</b>).</p>
<p><b>Limitations:</b></p>
<ul>
  <li><b>Photos without the date they were taken.</b> WhatsApp and many other messaging apps and social networks remove the EXIF data when a photo is sent or saved, and so do many photos downloaded from the web or edited. In them, all that is left is the date in the name, which for WhatsApp (<code>IMG-20190513-WA0001</code>) is the day the photo <b>arrived</b>, not the day it was taken, or the modified date, which is the day of the copy or download. Renome has no way of finding the real date: a photo taken in 2015 and received in 2019 is named and goes to the 2019 folder. Before renaming, filter the list by <code>WA</code> or hover over the marks of dates taken from the name, and fix those photos with <b>Set the date</b>; or turn off <b>From the file name</b> so they stay as they are. To receive a photo with its date, ask for it to be sent through WhatsApp <b>as a document</b>: the file then arrives unchanged, with its EXIF.</li>
  <li>The first time, the start of each photo and video is read to find its date: on an external hard disk, about a minute for 13,000 files, with the progress at the bottom (<b>Reading the photos' dates…</b>). The list appears when the reading ends; after that, the preview is instant. The window keeps responding, and the searches for copies and similar pictures wait for this reading. Copying a large collection to another folder takes the time of copying all the data.</li>
  <li>Some RAW files may have no date read (such as CR3, RAF, ORF, RW2, X3F, CRW and MRW): they take the date of the JPEG with the same name, or the name's. MTS, M2TS and AVI videos only have the name's date or the change date.</li>
  <li>A video's recording date is, by the format's rule, in universal time (UTC), and is shown in this computer's time zone; a video recorded in another zone gets the time here. iPhone videos tell their zone and come out right. Some cameras write local time as if it were UTC: fix it with <b>Fix the clock</b>.</li>
  <li>Two different files with one name and different extensions in one folder (<code>photo.jpg</code> and <code>photo.png</code>) are taken as one photo.</li>
  <li>With folders by date, a photo in a subfolder (<code>Photos/Trip</code>) leaves it for the date's folder.</li>
  <li><b>Set the file date</b> applies only to files renamed or moved; one already named right is not touched. The creation date is not changed.</li>
  <li>Nothing is written inside the photos.</li>
  <li>A video's place is read only from phones' MP4 and MOV files (iPhone and Android). Camera videos (MTS, M2TS, AVI) and action cameras, which store the position another way, get no place.</li>
</ul>`,
  },
  {
    id: "r-subtitle",
    title: "Subtitle",
    sub: true,
    html: `
<p>Fixes <b>text subtitles</b> and takes out those <b>inside MKV videos</b>. Works offline and does not change file names: only the extension, when a subtitle becomes SRT. It can be used along with the Movie or TV show rule, which give the names. Everything can be undone from the History: the subtitle comes back exactly as it was, and those extracted are deleted.</p>
${ex("Movie.en.ass", "Movie.en.srt")}
<p>Formats read: <b>SRT</b> (SubRip), <b>ASS</b> and <b>SSA</b> (SubStation), <b>VTT</b> (WebVTT), text <b>SUB</b> (MicroDVD and SubViewer) and <b>SMI</b> (SAMI). The format is told by the content, not the extension. A file that is not a known text subtitle (a VobSub picture <code>.sub</code>, a <code>.sub</code> that is something else) <b>is not touched</b>. In the list, each subtitle that will change gets a tag with what will be done (hover it for the details).</p>
<h4>Options</h4>
<ul>
  <li><b>Convert to SRT</b>: subtitles in other formats become SRT, which almost every device, TV and program reads. Italics, bold, underline and lines placed on top (<code>{\\an8}</code>) go along; in SubStation, an italic style too. Colours, fonts, sizes, exact positions, karaoke and drawings are lost. The original stays beside, with its own extension, or goes to the Trash, as you choose.</li>
  <li><b>Write as UTF-8</b> (on by default): old subtitles in other encodings become UTF-8, and accents stop turning into odd symbols. The encoding is told by the language in the file name (<code>.ru</code> is Windows-1251, <code>.pl</code> is Windows-1250…) or, without one, by the text itself, the way browsers tell it (Western, Central European, Cyrillic, Greek, Turkish, Hebrew, Arabic, Japanese, Chinese, Korean…). Without this option, an edited subtitle keeps the encoding it had.</li>
  <li><b>Remove ads and credits</b>: removes lines with subtitle sites' notices (anywhere in the film) and, only at the start and the end, web addresses and credits of who made, synced or translated the subtitle (<code>Subtitles by…</code>, <code>Translation:</code> with the names under it). A sentence that only mentions a site, in the middle of a line, stays.</li>
  <li><b>Remove hearing-impaired marks</b>: removes sounds and descriptions in brackets (<code>[music]</code>, <code>[laughs]</code>); in parentheses when in capitals, short and alone on the line, or before the speech (<code>(Sighs)</code>); speakers' names in capitals before a colon (<code>JOHN: Where were you?</code>); and lines of only music notes. When only one line of a dialogue is left, its dash goes too.</li>
  <li><b>Delay or advance</b>: seconds added to every time (positive delays, negative brings forward; tenths are fine, like <code>-1.5</code>). Lines that would fall before the start of the video are removed.</li>
  <li><b>Frame rate</b>: for a subtitle that starts right and slowly drifts later or earlier. It was made for another version of the video (cinema and Blu-ray at 23.976 frames per second, European TV at 25). Choose from which rate to which: times are stretched or shrunk in the same proportion.</li>
  <li><b>Extract subtitles from MKV videos</b>: the text subtitles (SRT, ASS, VTT) inside the video become files beside it, with the video's name, the track's language and the <code>.forced</code> and <code>.sdh</code> marks when the track says so (<code>Movie.en.forced.srt</code>). In <b>Languages</b>, choose which (<code>pt-BR, en</code>); empty, all of them. With <b>Convert to SRT</b> they come out as SRT; the cleanings apply to them too, but times do not change, since the track is already in time with the video. The video is not changed.</li>
</ul>
<p><b>Limitations:</b></p>
<ul>
  <li><b>Picture subtitles</b> (Blu-ray PGS, DVD VobSub, DVB) are not text: they cannot be extracted or converted, since the letters of each picture would have to be recognised. The list tells how many of them each video has.</li>
  <li>Extracting reads the <b>whole video</b> (the subtitle is spread through the file): on an external disk, a 20 GB film takes a few minutes. There is progress and the Stop button. MKV and WebM videos only: subtitles inside MP4 and AVI are not extracted.</li>
  <li>Converting to SRT loses what SRT does not have: colours, fonts, exact positions, effects and karaoke. An ASS subtitle full of placed signs gets all of them as ordinary lines, at the bottom.</li>
  <li>The <b>encoding</b> of an old subtitle without a language in its name is a guess from its text: a very short subtitle, or one in an encoding close to another (like Turkish and Western), may come out wrong. Undo brings the original file back.</li>
  <li>The cleanings follow patterns, they do not understand the text: a whole short line in parentheses, or a name in capitals before a colon, is removed too; a sound described in lower case in the middle of a line stays. Subtitles written all in capitals only lose what is in brackets or alone in parentheses. Credits are looked for in Portuguese, English and Spanish.</li>
  <li>A subtitle that has only ads or credits is not emptied: it stays as it is, with a warning.</li>
  <li>A <b>MicroDVD</b> subtitle counts times in frames: without the frame rate in it (<code>{1}{1}23.976</code>) or in a video beside whose name starts the same, it cannot be converted or retimed, and gets the <b>no frame rate</b> tag.</li>
  <li>SAMI (<code>.smi</code>) with several languages: only the first is converted. A SAMI is only cleaned or retimed when converted to SRT.</li>
  <li>An edited subtitle is written again in full, in the format's standard form: the line numbering, extra blank lines and mixed line ends may change, without changing what is shown on screen.</li>
</ul>`,
  },
  {
    id: "preview",
    title: "Preview and conflicts",
    html: `
<p>The <b>New name</b> column shows the result of the rules right away. In rows that change:</p>
<ul>
  <li>in <b>Current name</b>, what goes away is shown <span class="del">in red, struck through</span>;</li>
  <li>in <b>New name</b>, what comes in is shown <span class="ins">in blue</span>;</li>
  <li>what only moved (the author now before the title, for instance) is shown <span class="mov">in purple, with a dotted underline</span>, on both sides.</li>
  <li>a file that moves to another folder gets a folder icon in its new name, and the <b>Folder</b> column shows, in blue, the whole folder it goes to (<code>→ ~/Music/Artist/Album (2019)</code>), written like the other files' current folder.</li>
  <li>with a lookup rule on (movie, TV show, music, book, comic), a file it does not handle (a <code>.zip</code> in a show's folder, say) gets the grey tag <b>outside the rule</b>; hover over it to see why. The row stays as it is: you can rename it by hand, but the lookup will not touch it.</li>
</ul>
<p>In the first column, ● means the file will be renamed, a red <span class="bad">!</span> is a conflict and a yellow <span class="warn">!</span> is a warning. Hover to see why.</p>
<h4>Editing by hand</h4>
<p>Double-click the new name (or select a file and press <kbd>F2</kbd>) to type any name you want. <kbd>Enter</kbd> confirms and <kbd>Esc</kbd> cancels. A name edited by hand ignores the rules, but the folder they move the file into (the show's, the movie's) still applies; ↺ goes back to the rules.</p>
<h4>Old folders that keep files</h4>
<p>When the rules give a new name to the folder of a show, a movie, an album, an author or a comic series, the new folder is created <b>next to</b> the old one and the files move into it. An old folder left empty is deleted. If files remain in it (extras, images, a file in conflict, a file not in the list), it is not deleted: it takes the new folder's name with <code>(additional files)</code> at the end, so the two show up together. For example, <code>Movie Name.1999.1080p.BluRay</code> with a <code>sample.mkv</code> becomes <code>Movie Name (1999) [tmdbid-12345] (additional files)</code>, next to <code>Movie Name (1999) [tmdbid-12345]</code>.</p>
<ul>
  <li>Before renaming, the bottom bar shows, in yellow, <b>folder(s) with leftovers</b> (hover to see which), and the confirmation names the folder and how many files stay in it, even with confirmation turned off.</li>
  <li><b>Undo</b> puts the files back and gives the folder its old name.</li>
  <li>The home folder, Downloads, Documents, Videos, Music, Pictures, the Desktop and a disk's top folder are never renamed.</li>
  <li>A folder that becomes two (<code>Book Title</code> → <code>Author/Book Title</code>) keeps its name: there is no single new folder next to it. The same goes for a folder whose files go to different places (a folder with songs by several artists).</li>
  <li>A movie only gets its new folder next to the old one when the folder it is in is named after it (with or without tags like 1080p) or the video, or holds only the movie and what goes with it: subtitles, images, <code>.nfo</code>, <code>.txt</code>, extras and the release's advertisements. A folder with another video, a document or a spreadsheet does not count: the movie's folder is created inside it.</li>
</ul>
<h4>Conflicts</h4>
<p>Files with a conflict are not renamed. The reasons are:</p>
<ul>
  <li>an empty name, or one containing <code>/</code>;</li>
  <li>a name longer than 255 bytes (on Windows, 255 characters);</li>
  <li>two files would get the same name in the same folder;</li>
  <li>a file with that name already exists outside the list (nothing is overwritten);</li>
  <li>on Windows: the characters <code>\\ : * ? " &lt; &gt; |</code>, or a dot or space at the end of the name.</li>
</ul>
<p>On other systems, those Windows characters only cause a yellow warning, which can be turned off in Options. On Windows, macOS and disks that ignore case (exFAT, FAT, NTFS, as on USB sticks), names that differ only in case count as the same.</p>
<p><b>Export list</b>, in the footer, saves the list as shown (folder, current name, new name, folder it moves into, status and problem) to a CSV file, which opens in any spreadsheet. It helps check a large batch calmly before renaming.</p>
<p>When something is missing (episodes, issues, tracks, movies or volumes), the footer shows the total, with a box beside it: <b>unticked</b>, the faded rows leave the list, to see only your files; <b>ticked</b>, they come back. Nothing is searched again, and the total and the export stay the same. The choice is saved.</p>
`,
  },
  {
    id: "identical",
    title: "Identical copies",
    html: `
<p>After you add files, the program looks, in the background, for files in the list with <b>identical content</b>, even if their names differ. Nothing is deleted or changed: it is only a notice.</p>
<ul>
  <li>Files with a copy get a tag with a <b>group number</b> next to the name: files with the same number are identical to each other, even with different names.</li>
  <li><b>Select a file</b> and its copies are highlighted in the list. Hovering over the tag shows the names of the other copies.</li>
  <li>The footer shows how many files have a copy. <b>Click it</b> to see only those files, with the copies side by side; click again to see all. From there you can remove them from the list or rename them separately.</li>
  <li>When two copies would get the same name, the conflict says the files are identical.</li>
  <li>When the <b>same file is already where it goes</b> under the new name (an episode copied to the library again, for example), it is not moved or copied, does not get <code>(2)</code> and gets no <code>.nfo</code> or pictures: it stays where it is, marked <b>already there</b>. The program compares the size and pieces from the start, middle and end of both files, without reading them whole.</li>
</ul>
<p>The search runs in stages to be fast: only files of the same size are compared; then only their start and end; a whole file is read only when all of that matches. With large files, the footer shows the progress. Empty files, folders and symbolic links are left out.</p>
<h4>Repeated songs</h4>
<p>Besides identical copies, the program finds the <b>same song in different files</b>: an MP3 and a FLAC of one track, or a song on its album and again on a compilation. They get an outlined tag, <b>♪</b> and the group number (hover to see the others), and the footer shows <b>N repeated song(s)</b>: click it to see only them, grouped. Nothing is deleted or changed.</p>
<ul>
  <li>They count as the same song when the tags have the same <b>title</b> and <b>artist</b>, regardless of case, accents and punctuation, and without what is in brackets (<code>(Remaster 2011)</code>); guests (<code>feat.</code>) do not count. The <b>length</b> must be the same, within 3 seconds.</li>
  <li>Identical copies of one file already show as copies; they come in here only when another file of the same song is there too.</li>
</ul>
<p><b>Limitations:</b> only the tags count, not the sound. Songs without a title, an artist or a length are left out; wrong tags give false alarms or let repeats through. A live or remixed version with the same title and nearly the same length counts as the same song, and the same recording with titles written differently (<code>Pt. 1</code> and <code>Part One</code>) is not recognized. The first time, the tags of every song in the list are read, which takes a while in big folders.</p>
<h4>Repeated movies, episodes, comics and books</h4>
<p>In the same search, the program finds the <b>same movie, episode, comic or book in different files</b>: a film in 4K and in 1080p, an issue as CBR and as CBZ, a book as EPUB and as PDF. They get a <b>≡</b> tag with the group number, and the one worth keeping gets <b>★</b>. Hover to see the other files, each video's resolution and codec, each one's size and why that one is the best. The footer adds them up as <b>N repeated file(s)</b> (with the songs): click it to see only them, grouped. Nothing is deleted or changed; to keep only the best, select the others and remove or delete them yourself.</p>
<ul>
  <li><b>Movies</b>: same title and year in the name (<code>Movie.2010.1080p…</code> and <code>Movie (2010)</code>), or the same <code>[tmdbid-…]</code>. Without a year in the name it is left out, since it could be another version. Trailers, samples and extras (<code>-trailer</code>, <code>-sample</code>, folders <code>Extras</code>, <code>Bonus</code>…) and what follows the year after a dash (<code>Movie (2010) - Making Of</code>) do not count as the film. The best is the highest resolution and, with the same, the largest file.</li>
  <li><b>Episodes</b>: same show (in the name, or the folder above the season's), same season and episode (or date, or absolute number); the parts of an episode (<code>Part 1</code>, <code>Part 2</code>) stay apart. The best, as for movies.</li>
  <li><b>Comics</b>: same series, volume and number, from <code>ComicInfo.xml</code> or the name. The best is the largest, usually with the sharpest pages; with a similar size, the CBZ.</li>
  <li><b>Books</b>: same ISBN and title in the book's details, or the same words in the name (in any order: <code>Author - Title</code> and <code>Title - Author</code>) in <b>different formats</b>. The best is the handiest format: EPUB, then AZW3, MOBI, FB2 and PDF.</li>
</ul>
<p><b>Limitations:</b> everything comes from names and the details inside the files, not from the content: misleading names give false alarms or let repeats through. Two files of the same format with the same name in different folders only count as the same book when ISBN and title match (documents like monthly bills often share a name). Resolution is only read from MKV, MP4, AVI and other common video formats; without it, size decides. "Best" is a simple rule: a larger file is not always better, and two different versions of one film (an extended edition, for example) show as repeated.</p>
<h4>Similar pictures</h4>
<p>After that, the program compares the <b>pictures</b> in the list and finds those that look alike: the same photo in another size or format, recompressed or lightly edited (brightness, text on top), and shots taken one after another. They get an outlined tag, a picture icon and the group number (hover to see which the others are), and the footer shows <b>N similar picture(s)</b>: click it to see only them, grouped. Nothing is deleted or changed.</p>
<ul>
  <li>Each picture becomes a "fingerprint" of its shapes, taken from a very small grey copy, already turned the way the photo is shown. Pictures with nearly the same fingerprint are put in one group; a picture that looks like two others joins all three.</li>
  <li>Formats: JPEG, PNG, WebP, GIF (the first frame), BMP and TIFF. HEIC and camera RAW files only take part when they carry a JPEG thumbnail inside (nearly every RAW does; HEIC hardly ever).</li>
  <li>Identical copies of one file are already shown as copies; they only come in here when there is also another picture that looks like them.</li>
  <li>The fingerprints are kept in the program's cache folder: next time, only new or changed pictures are read. A fingerprint not used for 90 days is forgotten.</li>
</ul>
<p><b>Limitations:</b> only the overall shape of the picture counts, not what it shows. A <b>cropped</b> photo, or one turned by hand or mirrored, is not recognized, and two different pictures laid out alike (screenshots of the same program, pages of text, skies) may be taken as similar. Pictures of a single colour are left out. The first time, every picture is read whole: on an external hard disk, a few thousand photos take minutes (about 2 minutes for 3,700 photos), with the progress in the footer.</p>
<h4>Compare and send to the Trash</h4>
<p>With the <b>similar pictures</b> or the <b>identical copies</b> filter on, the footer shows <b>Compare</b>; double-clicking a row's group tag also opens the comparison at that group. The window shows one group at a time, side by side:</p>
<ul>
  <li>Each file shows its picture, name, folder, size in pixels and in bytes, and the date the photo was taken (or, without it, when it was last modified). The one with most pixels (or, on a tie, the largest file) gets the <b>★ largest</b> badge, and the oldest one <b>oldest</b>.</li>
  <li>Click a picture to see it big; the arrow keys go through the group's pictures (while big) or through the groups. <b>Esc</b> goes back or closes.</li>
  <li>Tick <b>Send to the Trash</b> on the files you don't want, in as many groups as you like. <b>Keep only the largest</b> ticks every file of the group but the largest.</li>
  <li>Nothing moves until you click <b>Move to the Trash</b> and confirm. If every file of some group is ticked, the confirmation says so. The files go to the <b>system's Trash</b> (where they can be recovered until it is emptied) and leave the list; the groups are made again.</li>
</ul>
<p><b>Limitations:</b> sending to the Trash is not in the History: to bring a file back, use the system's Trash (on macOS, drag it from the Trash to a folder: the Finder's <b>Put Back</b> does not show for it). Files that are not pictures (identical copies of videos, songs) show without a picture, only their details. On a disk without a Trash (some USB sticks and network disks), the file stays where it is and the program says so.</p>`,
  },
  {
    id: "r-rom",
    title: "Game",
    sub: true,
    html: `
<p>Gives <b>ROMs and disc images</b> the name the preservation project gives each one, <b>identifying the file by its content</b>. It works with <b>DATs</b>: .dat or .xml files (Logiqx format) that list a system's games, with each file's size and codes (CRC32, MD5 and SHA-1). Renome <b>ships no DATs and no games</b>: you download the DATs of the project you use. It is for organizing files you already have.</p>
<h4>How to use</h4>
<ol>
  <li>Add the files (or the folder of ROMs) to the list as usual: by dragging, the folder or the add icon.</li>
  <li>Choose the <b>Game</b> rule in the <b>+ Rule</b> menu and, in the card, <b>add the DATs</b> (one file, several, or a folder of them).</li>
  <li>Click <b>Scan</b>. Renome reads the files (with progress and a <b>Stop</b> button) and the list shows, for each, the new name and the tags of what it is: the DAT it was identified in, <b>unknown</b>, <b>repeated</b>, the state of the game…</li>
  <li>Check the preview and click <b>Rename</b>. Everything goes into the <b>History</b> and can be undone. If the list changes (new files), scan again: what was already read is kept and not read again.</li>
</ol>
<h4>The card</h4>
<p>The card follows the order of the work: <b>Name</b> (the name templates and the option to pack into a zip), <b>Folders</b> (where each game goes when moving or copying to another folder), <b>DATs</b>, <b>Filters</b> (which games and files count; below them, folded, the <b>Reading options</b>), <b>Identification</b> (the <b>Scan</b> button and, after it, <b>View report</b>) and <b>Tools</b>, which open windows of their own and do not change the rule. Each tool window says at the top what it does, has the fields in the middle and, at the bottom, <b>Close</b> and the button of its action; while it works it shows the progress and a <b>Stop</b> button. <kbd>Esc</kbd> closes the window.</p>
<h4>The list of DATs</h4>
<p>The card shows the DATs by name (the full path is in the tip), with how many games each has and the total on top. The list scrolls on its own and has a <b>search</b> by name. Each row has a button to <b>take it off the list</b>, and <b>Remove all</b> clears everything. When you add a <b>folder</b>, the DATs in it go in one by one (the notice says how many), so you can take off those you do not want. A file that went missing shows as <b>not found</b>, and one that is not a DAT says why.</p>
<h4>Where to get DATs</h4>
<p>The DATs are made and kept by the preservation projects, not by Renome, and Renome does not download them: get them from the project and add the file or folder to the card. Each site has its own rules of use, so read them. Some starting points:</p>
<ul>
<li><b>No-Intro</b> (cartridge and handheld consoles): <code>https://no-intro.org</code>, the DATs come from <code>https://datomatic.no-intro.org</code></li>
<li><b>Redump</b> (discs): <code>http://redump.org/</code></li>
<li><b>TOSEC</b> (computers and more): <code>https://www.tosecdev.org/downloads</code></li>
<li><b>MAME</b> (arcade): <code>https://www.mamedev.org</code> and <code>https://github.com/mamedev/mame</code>; the DAT packs of <b>progetto-SNAPS</b>: <code>https://www.progettosnaps.net/dats/</code>; <b>Pleasuredome</b>: <code>https://www.pleasuredome.org.uk</code></li>
<li><b>FinalBurn Neo</b>: <code>https://github.com/finalburnneo/FBNeo</code> (the <code>dats</code> folder)</li>
<li><b>libretro-database</b> (many systems, free to fetch in bulk): <code>https://github.com/libretro/libretro-database</code> (the <code>dat</code> and <code>metadat</code> folders)</li>
<li><b>Total DOS Collection</b> (DOS): <code>http://www.totaldoscollection.org/nugnugnug/</code></li>
<li><b>ADVANsCEne</b> (handheld scene lists): <code>https://www.advanscene.com</code></li>
</ul>
<h4>How it identifies</h4>
<p>Only the <b>content</b> identifies: the file's size and codes are compared with the DAT's. The file's name never decides (it only serves as a hint, in the report, to say that an unknown file has the name of an item but another size or content). Files inside <b>zip, 7z and RAR</b> are read inside; an archive that has <b>all</b> the files of a game, and nothing else, gets the game's name (the names of the files inside are checked: if they differ from the DAT's, the <b>Fix names inside the archives</b> button rewrites them). Only what can match is read: a file whose size no item has is not even opened. What was read is kept while the file's size and date do not change; <b>Read everything again</b> ignores it.</p>
<h4>The state of each game</h4>
<p>Everything is always checked: names (and capitals), sizes, content, missing items and leftover files. There is nothing to switch on or off: the <b>preview</b> is the control. Each file shows, besides the DAT, the state of the game:</p>
<ul>
  <li><b>Identified</b>: gets the DAT's name (the <code>{file}</code> template is the item's name; there are also <code>{game}</code>, <code>{description}</code>, <code>{year}</code>, <code>{maker}</code>, <code>{parent}</code>, <code>{system}</code>, <code>{title}</code> (the name without its tags), <code>{letter}</code> (its first letter, <code>#</code> for a digit), <code>{region}</code> (the first tag that is not a language list) and <code>{languages}</code>; in a <i>name</i> a <code>/</code> is turned into <code>_</code>: for <b>folders</b> use the <i>Folders</i> field below; <code>{item}</code> and <code>{ext}</code>). If the game has other files that are not in the list, the tag <b>incomplete game: N missing</b> says so.</li>
  <li><b>Incomplete: N missing</b> (an archive with part of a game) and <b>leftovers: N</b> (an archive with files the DAT does not know): <b>they are not renamed</b> and, when sending to another folder, <b>they stay where they are</b> until you click the tag. The question before renaming says how many there are.</li>
  <li><b>Unknown</b>, <b>more than one game</b> (no name decides) or <b>unreadable</b>: not renamed.</li>
  <li><b>Repeated</b>: has the same content as another file of the list, which gets the name; this one stays as it is.</li>
  <li><b>Ignored</b> files (the ignored-names list, like <code>*.nfo</code>, or the chosen extensions) are left out. Without scanning, nothing changes.</li>
</ul>
<p>Items nobody managed to copy (<b>no dump</b>) never count as missing, and a file that matches an item marked <b>bad dump</b> is warned of. You can filter by <b>system</b> (part of the DAT's name).</p>
<h4>Which games to look at (filter)</h4>
<p>The card's <b>Games to look at</b> field narrows the DATs to some of their games, one term per line: a <b>text</b> in the name, a <b>/expression/</b> (regular expression) or <code>region:Europe</code> (the tag in parentheses in the name, as in <code>(Europe, USA)</code>). A leading <code>-</code> <b>leaves out</b> what the term matches. A game stays if it matches some term that includes (or there is none) and none that leaves out. The games that do not pass <b>stop counting</b>: they do not show as missing and <b>name no files</b> (a file of theirs stays unknown, where it is). On the command line: <code>--filter</code>, as many times as you like.</p>
<p>More terms: <code>lang:Pt</code> (a language code in a tag such as <code>(En,Pt)</code>), <code>category:demo</code> (also <code>beta</code>, <code>proto</code>, <code>sample</code>, <code>unlicensed</code>, <code>homebrew</code>, <code>aftermarket</code>, <code>pirate</code>, <code>debug</code>, <code>program</code>, <code>bios</code>, <code>device</code>, <code>baddump</code>, <code>promo</code>, <code>hack</code>, <code>translation</code>, <code>rerelease</code>) and <code>only:retail</code>, which leaves out all of those kinds at once. <b>One game of each family</b>: a line <code>single</code> keeps only the best game of each parent and its clones (a DAT with no parents has the families told by the title). The best is the one the <code>prefer:</code> lines like most, in the order written: <code>prefer:region:Europe,USA</code> (earlier is better), <code>prefer:lang:Pt,En</code>, <code>prefer:newest</code>, <code>prefer:oldest</code>, <code>prefer:verified</code>, <code>prefer:good</code> (no bad dump), <code>prefer:retail</code>, <code>prefer:parent</code> and <code>prefer:/expression/</code>. A tie keeps the first in the DAT. Kinds are read from the tags as the preservation projects write them, in all three conventions (full names, dated names and short codes) and with each one's variations: <code>demo</code> takes <code>(Demo)</code>, <code>(Demo 2)</code>, <code>(Trade Demo)</code>, <code>(Kiosk)</code>, <code>(Taikenban)</code>, <code>(Trial)</code>, <code>(demo-kiosk)</code> and <code>[Demo]</code>, but not <i>Demolition</i>, because only the whole word inside a tag counts. <b>Limitation:</b> a tag that is another title and holds one of those words (a bonus disc called “… Taikenban”, say) counts as that kind too.</p>
<h4>Make each game into a zip</h4>
<p>With <b>Pack each game</b> in the zip format, after renaming, each game that has <b>all</b> its files in the list becomes a zip named for the game (the archive template), with the items inside under the DAT's names; a game of a single file also becomes a zip. The zip is always written the same way (same order, same date, no extras), written and <b>checked end to end</b> before the files leave the folder, and goes into the <b>History</b>: <b>undo gives the files back</b> as they were (with their date) and deletes the zip. If the zip changed afterwards, or another file is where one of the files goes, undo touches nothing and says so. Incomplete games do not become zips. The zip is not byte for byte the same as other preservation programs'. In the other formats (zip with Zstandard, 7z, folder), the zip is made and then converted, like the archives (see below).</p>
<h4>Folders: another folder, by DAT and by a pattern</h4>
<p>With <b>Move</b> or <b>Copy to another folder</b> (beside the Rename button), identified files go to the destination, and the option <b>In a folder named for the DAT</b> separates each system into a folder. A file the DAT <b>did not identify</b> (or that has not been scanned yet), and an <b>incomplete or leftover</b> archive, <b>do not go on their own</b>: they stay where they are, with the tag of what they are, and the question counts how many. Click the tag to send them anyway, with the name they have. A file that is already right and in place needs nothing.</p>
<p><b>Folders by a pattern.</b> The rule's <i>Folders</i> field (<code>rename --to DIR --folders PATTERN</code>) puts each game in the folders the pattern says, levels apart by <code>/</code>, instead of the DAT's folder: <code>{region}/{letter}</code> gives, for example, <code>USA/A/…</code>. Fields: <code>{system}</code>, <code>{game}</code>, <code>{title}</code>, <code>{letter}</code>, <code>{region}</code> and <code>{languages}</code>.</p>
<h4>Report</h4>
<p>The <b>View report</b> button, in the card, opens what the last scan found, with a summary on top (complete, incomplete, absent, unknown, repeated). Each <b>game</b> is a block: the name, the situation, the folder (only once) and the items, each <b>present</b>, <b>missing</b> (with the size and codes to look for it) or <b>left over</b> in the archive. The <b>unknown</b>, the <b>repeated</b> and <b>others</b> (those that fit more than one game, those that could not be read, the ignored) come <b>grouped by folder</b>: the path shows once and, below it, only the names. The <b>Export report</b> button writes what is on screen as <b>TXT</b> (a block per game, files by folder), <b>CSV</b> (a row per file, with the folder in a column) or <b>JSON</b>. The lists of present and missing games can also be written, with or without the description. The report only shows: renaming is done from the list. The report shows only the <b>DATs with at least one game that has a file in the list</b>, each with its numbers; <b>open a DAT</b> (one at a time) to see its games, <b>100 at a time</b> (<b>Show more</b>, up to 500 on screen), with a <b>search</b> by name. DATs with no file in the list are neither listed nor counted (only a line says how many); ticked by default: <b>Complete</b> and <b>Incomplete</b>. <b>Absent</b> games show only the name and how many files they have; the size and codes to look for a file appear only for the files missing from an <b>incomplete</b> game. The export is <b>whole</b> (not just the page) and is written a DAT at a time, with its progress.</p>
<p><b>Save a DAT of what is missing</b> (in the report): writes, into a folder you pick, one DAT for each DAT with something missing, with only the incomplete or absent games and, in them, only the files that were not found (those without dump are left out: nobody has them). It is for looking for the rest in other sources, or to use as a DAT in Renome itself. On the command line: <code>rom fixdat</code>.</p>
<h4>ROM headers and CHD images</h4>
<p>Some ROMs start with a <b>header</b> the DATs do not count (the iNES one of the NES and the Famicom disk's, the Atari 7800's and the Lynx's, and the 512-byte blocks of old copiers, like those of the Super Nintendo and PC Engine). If a file matches no item, Renome tries again <b>without the header</b>; if the rest matches, the file is identified and <b>renamed</b> as usual, and a <b>rebuild</b> writes the set with the file <b>without the header</b>, as the DAT counts it (from a copy: the original is never changed). For other systems, the card's <b>Headers of other systems</b> field (in the <i>Reading options</i>) takes one rule per line besides the ones the program knows: <code>sig 4e45531a 16</code> (the file starts with those bytes; the header is 16 bytes long) or <code>size 1024 512 512</code> (the size leaves 512 when divided by 1024; the header is 512 long); <code>#</code> starts a comment. On the command line: <code>--header-rule</code>.</p>
<p>This also holds for ROMs <b>inside zip, 7z and RAR</b> archives. Two other ways a ROM can differ from the DAT are treated the same: a <b>Nintendo 64</b> image with its bytes in another order (<code>.v64</code>, with the pairs swapped, or <code>.n64</code>, with each word reversed) is told by its first bytes and identified as the DAT's one (which has the <code>.z64</code> order); it is <b>renamed keeping its own extension</b> (its content is not a <code>.z64</code>'s), and a <b>rebuild</b> writes the set with the image in the DAT's order. And a ROM <b>cut at the end</b> (DS and GBA ones with the empty space removed, called <i>trimmed</i>) is identified when, filled up to the next power of two with <code>FF</code> or <code>00</code>, it becomes the DAT's: the file stays as it is when renamed, and a rebuild writes it whole. <b>Limits</b>: filling is only tried up to the powers of two the DAT has, up to eight times the file's size, and only with <code>FF</code> and <code>00</code>; the order of bytes is only recognised for the Nintendo 64.</p>
<p><b>CHD</b> disk images (versions 3, 4 and 5) are identified from their <b>header</b> alone, which holds the SHA-1 the DATs list: no reading gigabytes. A CHD of an older version is told as unreadable. The name comes from the DAT's item, with <code>.chd</code>. Rebuilt sets <b>copy</b> the CHDs they find. To <b>make</b>, <b>check</b>, <b>take apart</b> and <b>recompress</b> CHDs, see <i>CHD images</i> below.</p>
<p><b>Archives with the wrong extension.</b> An archive is read as what its <b>first bytes</b> say, not its extension: a <code>.zip</code> that is a 7z, or a ZIP, 7z or RAR with another extension, is opened and identified. A plain file that only starts like an archive is read as a plain file. The archive keeps its name: Renome does not change extensions.</p>
<h4>Reading options</h4>
<p>They are folded below the filters, and open by themselves when one is in use: <b>Read everything again and check integrity</b> does not use what was kept from earlier readings (slower) and reports silent damage (see below); <b>Spare the computer</b> (<code>--gentle</code>) reads one file at a time, at low priority, and the computer stays free for other things; and <b>Headers of other systems</b>, explained above.</p>
<h4>Tools</h4>
<p>The tools are at the end of the card. <b>Rebuild sets</b> only shows when the DAT in use has games of several files or sets that share files (arcade, discs of several tracks): with one file a game, renaming and sending to another folder already makes the collection. The <b>Utilities</b> menu has what works without a DAT, with files picked in the window: <b>CHD images</b>, <b>Multi-disc playlists</b> and <b>Apply patches</b>. Making and comparing DATs are in the DAT library window. The ones that build sets first show a <b>plan</b> (<b>Show the plan</b>) and only write on the second click; changing an option drops the plan shown.</p>
<h4>Rebuild sets</h4>
<p>The <b>Rebuild sets…</b> button builds, from the files of the list <b>and what is inside the archives</b> (zip, 7z, RAR), <b>a zip, a 7z or a folder per game</b> in the destination folder. A file can serve several games, and a game can come from several places. You choose:</p>
<ul>
  <li>the <b>arrangement</b>, as the DAT's <code>merge</code> and <code>cloneof</code> fields say: <b>split</b> (a clone holds only what the parent lacks), <b>merged</b> (the parent also holds its clones' files; if two clones have a file of the same name and different content, the conflict is told and that file is left out), <b>non-merged</b> (every game holds everything it lists) and <b>standalone</b> (like non-merged, with the files of the BIOS the game needs). In a DAT with no clones or <code>merge</code> (consoles) all give the same;</li>
  <li>the <b>output</b>: a zip per game (always written the same way, read back whole before it goes in place), a <b>zip with Zstandard</b> (smaller and faster, but few programs read it), a 7z per game (each file compressed on its own, so one can be taken out without opening the others; checked by reading it back; slower, and fewer programs read it than a zip) or a folder per game; and a folder per DAT, if you like;</li>
  <li>whether to also build the <b>incomplete</b> sets (by default only the complete ones);</li>
  <li>whether to send the files used to a <b>quarantine folder</b> (archives only when everything in them was used; nothing is deleted).</li>
</ul>
<p>The <b>Show the plan</b> button tells what would be done, touching nothing: how many sets, how many would <b>replace</b> what is in place, how many are right already (they are not made again) and the conflicts. Only then <b>Build</b>. <b>The originals stay where they are</b> (copying is the default); whatever is in the way of a new set goes to the destination's <code>_replaced</code> folder, never to the bin; everything goes into the <b>History</b>, and undo deletes the new sets and gives back what was replaced and moved. The destination <b>cannot be inside</b> the folders of the source files. On the command line: <code>rom rebuild</code>.</p>
<p><b>Limitations</b>: <b>disk images (CHD)</b> are only copied as they are (never created or recompressed): beside the zip or 7z, in a folder named for the game, or inside the game's folder when the output is a folder; the copy is checked by its size and the code in its header. A DAT that is already "split" cannot become "non-merged" (the parent's files are not listed in the clone). The files of 7z and RAR archives are taken out to a temporary folder in the destination before building. Zips are not byte for byte the same as other preservation programs' (no torrent-style zips).</p>
<p>In the <b>standalone</b> arrangement a machine also gets the files of its <b>BIOS chain</b> (a BIOS can have another BIOS) and of the <b>devices</b> it uses (<code>device_ref</code>). A file that starts with a <b>header</b> the DAT does not count is written <b>without it</b>, as the DAT counts it; the original is never touched.</p>
<p><b>Links instead of copies.</b> When the sets are made as <b>folders</b>, <i>Files in the sets</i> can be a <b>hard link</b> (the same data under two names: no extra room, but both in one volume) or a <b>symbolic link</b> (can be on another volume, but it breaks if the original moves). Loose files and CHD disk images are linked; files that come from inside an archive, or have a header cut off, are copied, and so is anything the system does not let be linked. It does not go with the quarantine (which moves the originals) nor with sets as archives. The undo takes the links away and leaves the originals. On the command line: <code>--link hard|soft</code>.</p>
<p><b>MAME sets in their three forms</b> (split, merged and non-merged). The collections are published with <b>one DAT for each form</b>, and what the DAT lists <b>is</b> the form: the split DAT gives a clone only what differs from its parent, the merged one puts the clones' files in the parent, the non-merged one makes every set whole. So, to <b>change a collection from one form to another</b>, use <b>Rebuild sets</b> with the <b>DAT of the form you want</b>, and point it at the files you have, in whatever form they are (zips are read inside, files are found by size and hash, not by name). Nothing to choose beyond the DAT. The <i>arrangement</i> option of Rebuild only matters for a DAT that has <code>cloneof</code>/<code>romof</code> (such as the one MAME itself writes); the published DATs have none. Limits: a game whose files you do not have is not made (unless you ask for partial sets), and the BIOS and device sets are separate sets in the split and merged forms, as the DAT says.</p>
<p><b>Track sheets</b> (<code>.cue</code>, <code>.gdi</code>): when the DAT lists the sheet of a disc and you only have your own, naming the tracks as they were called before, a rebuild <b>puts the DAT's track names</b> into your sheet, and uses the result <b>only if it is exactly the file the DAT lists</b> (size and codes). Nothing else is ever invented. The scan alone renames a sheet only when it already is the DAT's file; one of your own stays unknown and keeps the old track names, so use Rebuild for those discs.</p>
<h4>Checking integrity (silent damage)</h4>
<p>Tick <b>Read everything again and check integrity</b> (in the card's reading options; on the command line, <code>rom scan --fresh</code>) and click <b>Scan</b>: every file is read again, not using what was kept, and each is compared with the earlier reading. A file that <b>changed with no change of size or date</b> (the mark of a file that went bad by itself on the disk) shows in the report, with a warning at the top and a section in the <i>Other</i> tab. Only what was read before can be compared: the first reading has nothing to compare with. A file you really edited changes its date and is not reported.</p>
<h4>Pack each game and the collection's format</h4>
<p>Tick <b>Pack each game</b> and pick the <b>format</b>: a zip per game, a zip with Zstandard (smaller; fewer programs read it), a 7z per game (fewer programs read it) or a folder per game. On renaming, the loose files of a whole game go into a package named for the game, and the identified archives in another format (zip, 7z, RAR) are converted. Each new package is written beside, <b>read back and checked</b>, and only then does the old one go to the <code>_replaced</code> folder beside it (never the Trash); undo in the History brings it back. An archive that cannot be read whole, or whose inner names do not fit the new format, stays as it is and is reported. A RAR is read but cannot be written: it becomes the format chosen. To convert any folder without a DAT, the command line has <code>renome-cli rom convert DIR --format zip|zip-zstd|7z|folders</code>.</p>
<h4>Names inside the archives</h4>
<p>An archive with the whole game, but with the files inside under other names, has those names fixed <b>when renaming</b>, with no separate step: renaming the game renames what it holds too. Each zip or 7z is written again in the same format with the DAT's names, checked by reading it back, and only then does the old one go to the <code>_replaced</code> folder beside it; undo in the History brings it back. A RAR cannot be written again: with <b>Pack each game</b> it is converted. On the command line: <code>rom rename-inside</code>.</p>
<h4>CHD images: make, check, take apart, recompress</h4>
<p>The <b>CHD images…</b> button, or <code>renome-cli rom chd create|verify|info|extract|recompress</code>, works on CHD disk images with the <b>chdman</b> that comes <b>inside the program</b>: nothing to install, and it works offline. It is the CHD tool of the MAME project (versions 0.289), carried as a separate program; its license (BSD and others, all permissive) is in <code>THIRD-PARTY-NOTICES.md</code> of the sources.</p>
<ul>
<li><b>Convert discs to CHD</b>: pick files or <b>folders</b>; from each <code>.cue</code>, <code>.gdi</code>, <code>.toc</code>, <code>.ccd</code> or <code>.iso</code> comes a CHD (the <code>.bin</code> files go with their <code>.cue</code>). An <code>.iso</code> becomes a CD, or a DVD when over about 900 MB; a hard disk image (<code>.img</code>) only when picked as a file. Compression is chdman's own unless you name it (<code>lzma,zlib,huff,flac</code>). The new image is written beside, <b>read back whole and checked</b>, and only then put in place; <b>nothing that exists is overwritten</b>. With <b>Move the originals out of the way</b> (<code>--put-away</code>), what each CHD came from goes to the <code>_replaced</code> folder beside it: the space is saved with no second step, and undo brings it back.</li>
<li><b>Check</b>: reads CHDs whole and says whether they are sound; <b>See</b> shows version, kind, size, compression and the SHA-1 the DATs list.</li>
<li><b>Convert CHD back to disc</b>: a CD's <code>.cue</code> and <code>.bin</code>, a DVD's <code>.iso</code>, a hard disk's <code>.img</code>, beside the CHD or in the folder you pick; it takes folders too, and moves the CHDs out of the way if asked. <b>Limit</b>: a CHD does not keep which file it came from, so a small <code>.iso</code> converted as a CD comes back as <code>.cue</code> and <code>.bin</code> (the same content, in another format). For it to come back as an <code>.iso</code>, convert it picking the <b>DVD</b> kind, if your emulator takes it.</li>
<li><b>Recompress</b>: writes the image again with other compression, or in the current version of the format, into another folder.</li>
</ul>
<p>Everything created goes into one <b>History</b> entry: undo deletes it. A damaged CD image can make chdman loop; Renome ends it after a minute without an answer and says so. <b>Limitations</b>: laserdisc images are not handled; the Windows and Linux copies are for 64-bit Intel/AMD processors, and the macOS one holds both Intel and Apple Silicon.</p>
<h4>Multi-disc playlists</h4>
<p>The <b>Multi-disc playlists…</b> button, or <code>renome-cli rom playlist FOLDERS</code>, makes <b>.m3u playlists</b> for games on several discs: <code>Name (Disc 1).cue</code> and <code>Name (Disc 2).cue</code> become <code>Name.m3u</code> in the same folder (also for <code>.chd</code>, <code>.gdi</code>, <code>.iso</code>, <code>.cdi</code> and <code>.ccd</code>). A playlist that already says the same is left alone, and <b>one that says something else is never overwritten</b>. What is made goes into the History (undo deletes it). Limit: the discs are found by the <code>(Disc N)</code>, <code>(Disk N)</code> or <code>(CD N)</code> tag in the file name, so name the files with the DAT first.</p>
<h4>Apply patches</h4>
<p><b>Apply patches…</b>, or <code>renome-cli rom patch ROM --patch FILE --patch FILE…</code>, applies one or more <b>IPS, IPS32, UPS, BPS, PPF and xdelta</b> patches to <b>one ROM or image</b>, <b>one after the other, in the order of the list</b> (each on what the one before made: a translation, then a fix made for the translated game), making <b>one new copy</b> (<code>Name (patch 1) (patch 2).ext</code>) beside it or in the output folder. The original is <b>never touched</b> and nothing is overwritten; undo in the History deletes the copy. Patches do not always go together: when in doubt, apply one, test it in the emulator, and apply the next to the copy. <b>Checksums.</b> UPS and BPS carry the checksums of the file they are for, of the result and of themselves: all are checked, and a patch that says it is for another file (also because a patch before it changed the file in a way it does not expect) stops everything before anything is written. PPF 2 and 3 keep a block of the original image, compared before use; xdelta keeps the sum of each piece it makes, and a wrong source file shows there. An IPS patch has none of this, and that is how many patched ROMs end up with a <b>wrong header checksum</b>. So, at the end, the checksums the ROM keeps in its header are <b>made again</b> (box in the window; <code>--no-fix</code> turns it off) for <b>SNES, Mega Drive, Game Boy and Color, Game Boy Advance, DS and Nintendo 64</b> (z64 only) — but <b>only those that were right in the original ROM</b>: a ROM whose sums were already wrong, or a system I do not recognise, stays as the patch left it. What was made again is shown. The Nintendo 64 sums were not tested with a real ROM. Limits: one ROM at a time, no batch; the file is read whole into memory (up to 1 GB); ROMs inside a zip must be extracted first; xdelta patches with a compression other than LZMA, or with a code table of their own, are not read.</p>
<h4>Make and compare DATs</h4>
<ul>
  <li><b>Make a DAT from a folder</b>: reads the files of a folder and writes a DAT ready to use, with name, size, CRC32, MD5 and SHA-1. You choose how the files become games (each archive a game with its files inside, each folder a game, or each whole file a game), whether names are lowercased and whether a game in a folder named for another is its <b>clone</b>. On the command line: <code>rom mkdat</code>, which also fills the header (<code>--name</code>, <code>--description</code>, <code>--version</code>, <code>--author</code>, <code>--url</code>) and takes description, year and maker from another DAT (<code>--inherit</code>).</li>
  <li><b>Compare two DATs</b>: shows what changed from one version to another: <b>new</b> games, <b>removed</b> ones, <b>renamed</b> ones (the same content under another name) and <b>changed</b> ones (files added, taken out, corrected or renamed). To rename a collection to the new names, swap the DAT in the rule and scan: the content identifies the files and the new names show in the preview. On the command line: <code>rom diff OLD NEW</code>.</li>
</ul>
<h4>On the command line: quarantine and batches</h4>
<p><code>renome-cli rom empty-quarantine FOLDER</code> sends what a rebuild left in its quarantine folder to the <b>Trash</b> (<code>--older-than DAYS</code> keeps the younger ones; <code>--dry-run</code> only counts). Sending those files away means that rebuild's undo can no longer give them back.</p>
<p><code>renome-cli rom batch FILE.json</code> runs, one after the other, the profiles of a JSON file: a list where each profile has <code>"action"</code> (<code>scan</code>, <code>rename</code>, <code>rebuild</code>, <code>fixdat</code>, <code>verify</code> or <code>empty-quarantine</code>), an optional <code>"name"</code>, the options by their long names without the dashes (<code>"dat"</code>, <code>"to"</code>, <code>"format"</code>, <code>"filter"</code>…; a list repeats the option; <code>true</code> turns a switch on) and <code>"paths"</code>. <code>--only NAME</code> runs just some; <code>--stop-on-error</code> stops at the first failure.</p>
<p><b>Limitations</b>: reads XML DATs (Logiqx, what MAME writes, handheld scene lists) and the text form with parentheses (<code>game ( … )</code>, which emulator libraries and DOS collections publish); it does not recompress existing zips in place or make torrent-style zips; the names of files <i>inside</i> an archive are not changed by the Rename button (the <b>Fix names inside the archives</b> button, or <code>rom rename-inside</code>, does it, for zip and 7z; a RAR must be converted first); a file that serves several games with different names is not renamed. On the command line the same rule works with <code>-r rom:dats=FILE.dat</code> (and <code>pack=true</code> for zips); <code>rom scan --format txt|csv|json -o FILE</code> writes the report.</p>
`,
  },
  {
    id: "apply",
    title: "Renaming and undoing",
    html: `
<p><b>Rename</b> (<kbd>Ctrl</kbd>+<kbd>Enter</kbd>) applies the new names of the visible files that change and have no conflict. The program asks for confirmation first (can be turned off in Options).</p>
<ul>
  <li>Renaming happens in two steps, through a temporary name. That is why names can be swapped (a ↔ b), and no file is ever overwritten.</li>
  <li>Folders and the files inside them can be renamed together: the contents first, then the folder.</li>
  <li>Cue sheets and playlists (<code>.cue</code>, <code>.m3u</code>, <code>.m3u8</code>) that list renamed or moved files are updated with the new names. A <code>.cue</code> listing only files that do not exist (a whole-disc file later split into tracks) is rebuilt with one track per file, matching each <code>TRACK</code> with the song in the folder tagged with that number; if that is not possible, it is deleted. <code>.m3u</code> playlists in which no song exists are deleted too. These are the only changes Renome makes to files; the original content is kept in the history, and undo puts it back.</li>
  <li>When it finishes, a note in the bottom right corner tells how many files were renamed, and goes away by itself.</li>
  <li>If a file fails (no permission, deleted by another program…), the others still go ahead, and at the end you get a list of what failed and why.</li>
  <li>After renaming, the rules are turned off (can be changed in Options), so they are not applied twice.</li>
</ul>
<h4>Sending to another folder</h4>
<p>Next to the Rename button, the picker says where the files go: <b>In the same folder</b> (the usual: only renames), <b>Move to another folder…</b> or <b>Copy to another folder…</b>. It is for sorting a downloads folder straight into your library, also on another disk. The choice is not saved and goes back to "In the same folder" after each send: the list then shows the files in their new place, and sending them again would send them once more.</p>
<ul>
  <li>The folders the rules make (artist and album, movie, show and season, author, comic series) go inside the chosen folder: <code>Target/Artist/Album (1999)/01 - Song.flac</code>.</li>
  <li>Other files keep their subfolders from the folder you added: with <code>Photos</code> added, <code>Photos/2024/Beach/x.jpg</code> goes to <code>Target/2024/Beach/x.jpg</code>. Files added one by one go straight into the target.</li>
  <li>Every visible file goes, even those keeping their names. The Folder column shows where each will be.</li>
  <li>With the movie or series rule, a video (or subtitle) TMDB <b>did not identify</b> does not go to the target folder on its own: it stays where it is, with the <b>not identified</b> tag in the list, and the bar below counts them. Click the tag to send it anyway, with the name it has (it becomes <b>not identified · send</b>; click again to undo). A video already in the target folder needs nothing. On the command line, <code>--move-unidentified</code> sends them all.</li>
  <li><b>Copy</b>: the originals stay exactly as they are, and the copies get the new names. Covers, <code>.nfo</code> files, playlists and written tags go to the copies. <code>.cue</code>/<code>.m3u</code> lists copied along name the copies; the originals do not change. Each file's modification date is kept on its copy.</li>
  <li>Folders left empty at the source are deleted, but only those inside the folder you added: it, and those outside it, stay.</li>
  <li><b>Move</b> to another disk: the file is copied and only deleted from the source disk once the copy is complete and checked.</li>
  <li>While copying, the progress and a <b>Stop</b> button show: what was copied stays (and can be undone), the rest is left as it was.</li>
  <li>Each copy is made under a passing name and only gets its final name when whole; if the program closes halfway, the half copy is deleted at the next start. Nothing is overwritten: a name that already exists in the target shows as a conflict.</li>
  <li><b>Undo</b> of a copy deletes the copies made, but only those still as Renome left them. A copy you edited afterwards stays, and the notice says which. Undoing a move brings the files back, even from another disk.</li>
</ul>
<p><b>Limitations</b>: free space in the target is not checked first; if it runs out, the files that do not fit fail (leaving nothing halfway) and show in the error list. Copying many large files takes the disk's time: Renome does not make copying faster. Folders added as items are copied or moved whole.</p>
<h4>History</h4>
<p>Each rename is recorded in the <b>History</b>, even after closing the program. There you can:</p>
<ul>
  <li><b>Undo</b>: brings back the previous names. While undoing, a bar shows how far it is (the songs whose tags are going back, then the files coming back from another disk), with a <b>Stop</b> button. Once stopped, what is back stays so and the rest remains in the History, to undo later. Limitation: a large file coming back from another disk finishes before it stops.</li>
  <li><b>Try again</b>: shown when part of an undo failed (for example, a file was moved afterwards). Put the file back and try again.</li>
  <li><b>✕</b>: deletes the entry from the history. The files do not change, but that rename can no longer be undone.</li>
  <li><b>Clear history</b>: deletes all entries at once, with the same effect.</li>
</ul>
<p class="tip"><kbd>Ctrl</kbd>+<kbd>Z</kbd> undoes changes to the <i>list</i> (add, remove, move, edit name). To undo a rename that was already done, use the History.</p>
<p>If the program is closed or the computer goes off in the middle of a rename (or an undo), the next time Renome opens it finishes safely: files still under a temporary name get their name from before back, those already renamed go into the <b>History</b>, for you to undo if you want, and those an undo had already taken back leave it. No file is lost.</p>
`,
  },
  {
    id: "recipes",
    title: "Recipes",
    html: `
<h4>Photos with the date they were taken</h4>
<p>Insert → Date the photo was taken, format <code>%Y-%m-%d %H.%M.%S </code>, at the start.</p>
${ex("IMG_1234.jpg", "2024-07-15 14.32.10 IMG_1234.jpg")}
<h4>Number photos from several folders</h4>
<p>Add the folders (with subfolders). Number → template <code>{folder} {n}</code>, 3 digits, restart in each folder.</p>
${ex("Beach/IMG_0001.jpg", "Beach/Beach 001.jpg")}
<h4>Clean up episode names</h4>
<p>Replace text <code>.</code> with a space (Name without extension), then Remove range from text <code> 720p</code> to the end.</p>
${ex("Show.S01E02.720p.WEB.mkv", "Show S01E02.mkv")}
<h4>Consistent extensions</h4>
<p>Extension → lowercase. Add Extension → Set <code>jpg</code> with the filter <code>*.jpeg</code> to unify them.</p>`,
  },
  {
    id: "shortcuts",
    title: "Keyboard shortcuts",
    html: `
<table>
  <tr><td><kbd>Ctrl</kbd>+<kbd>Enter</kbd></td><td>Rename (works even while typing in a rule)</td></tr>
  <tr><td><kbd>Ctrl</kbd>+<kbd>Z</kbd></td><td>Undo the last change to the list</td></tr>
  <tr><td><kbd>Ctrl</kbd>+<kbd>O</kbd></td><td>Add files</td></tr>
  <tr><td><kbd>F2</kbd></td><td>Edit the new name of the selected file</td></tr>
  <tr><td><kbd>↑</kbd> <kbd>↓</kbd> <kbd>Home</kbd> <kbd>End</kbd></td><td>Move through the file list and select (reach it with <kbd>Tab</kbd> or a click); with <kbd>Shift</kbd>, extend the selection</td></tr>
  <tr><td><kbd>Delete</kbd></td><td>Remove the selected files from the list</td></tr>
  <tr><td><kbd>Ctrl</kbd>+<kbd>A</kbd></td><td>Select all</td></tr>
  <tr><td><kbd>F1</kbd></td><td>Open this help</td></tr>
  <tr><td><kbd>Esc</kbd></td><td>Close window or menu</td></tr>
</table>
<p>On macOS, use <kbd>⌘</kbd> instead of <kbd>Ctrl</kbd>.</p>`,
  },
  {
    id: "options",
    title: "Options",
    html: `
<p>The gear opens the options, split into <b>General</b>, <b>Renaming</b>, <b>Online searches</b>, <b>Accounts and keys</b> (each service with a key shows <b>set up</b>, and the menu counts how many are ready) and <b>Shortcuts</b>:</p>
<ul>
  <li><b>Language</b> and <b>Theme</b> (light, dark or system).</li>
  <li><b>Text size</b>: <b>Normal</b>, <b>Large</b> (15% bigger) or <b>Larger</b> (30% bigger). The whole window grows in proportion, like a browser's zoom; on a small screen, make the window bigger too.</li>
  <li><b>Remember rules when closing the app</b>.</li>
  <li><b>Include hidden files when adding folders</b>.</li>
  <li><b>Look for new versions when opening</b> (on by default): Renome checks its page on GitHub and, when there is a new version, shows <b>Version … available</b> in the footer. In the AppImage, on Windows and on macOS, the button downloads it, checks the project's signature (a file changed on the way is thrown away and nothing is installed), installs it and reopens the program. With a <code>.deb</code> or <code>.rpm</code>, the button opens the version's page to download the package. In the Flatpak the option does not show: Flatpak updates it. Limitation: on Windows and macOS Renome is not signed by Microsoft or Apple, so the system may show a warning as on the first install; and on macOS, with keys saved in Options, the first start of each new version asks for the Mac's password so Renome can read the keys (choose <b>Always Allow</b>).</li>
  <li><b>Ask for confirmation before renaming</b>.</li>
  <li><b>If two files end up with the same name, add (2), (3)…</b> (off by default): instead of both showing as a problem and not being renamed, the first keeps the name and the others get <code> (2)</code>, <code> (3)</code>… before the extension. It also applies to a name another file in the folder already has and keeps. Identical copies found by <b>Identical files</b> are still marked as copies.</li>
  <li><b>Turn rules off after renaming</b>.</li>
  <li><b>Warn about names Windows does not accept</b>: characters such as <code>:</code> and <code>?</code>, a dot or space at the end, and reserved names such as <code>CON</code> and <code>NUL</code>. Useful for files headed to Windows. On a USB stick or disk formatted for Windows (FAT, exFAT), such names are not accepted at all: there they are an error, with or without this option.</li>
  <li><b>Online searches: keep the answers for</b> 1 day, 7 days (the default), 30 days, 6 months, or do not keep. The answers of TMDB, MusicBrainz, AcoustID, Discogs, Open Library, the Grand Comics Database, Comic Vine, Metron, MangaDex, AniList and MangaUpdates are kept on disk; looking up the same files again is instant and does not use up the services' limits (the GCD without an account takes only about 30 requests an hour). TMDB allows keeping them up to 6 months only, AniList's are kept 7 days at most (its terms do not allow making a copy of its data) and Discogs' last only 6 hours, whatever the choice. Keys and passwords are not kept with them. <b>Clear</b> deletes them all and shows how much they take. Limitation: a show still airing, a comic series still running or a fix made in a catalogue shows up only after the kept answer expires; to see it now, clear.</li>
  <li><b>TMDB</b>, <b>Google Books</b>, <b>Comic Vine</b>, <b>Metron</b>, <b>Grand Comics Database</b> and <b>Discogs</b>: the keys, the tokens and the account the movie, series, book, comic and music rules use; each has a <b>Test</b> button.</li>
  <li><b>Media server</b> (its own tab; Jellyfin, Emby or Plex, one or more): with the address and the key (in Plex, the token), <b>Read the libraries</b> brings each library's folders from the server (the collections and playlists the server builds itself are left out: they are not folders of files). When the same path exists on this computer, the folder is ready; when the server sees it under another path (in a container or on another computer), pick the same folder here. Untick the folders you don't want it told about. After renaming or undoing, Renome takes the folders the files left and went to and, of those inside these libraries, tells the server only about them, by the path it uses; it looks through them again and the files show up with their new names. Files outside the libraries don't make it tell anything. The footer says how many folders were told about. Only the request and the folders' paths are sent. Limitations: if the server refuses a folder, the whole library is looked through; and a server with a self-made certificate (home-made https) is not accepted: use its local network <code>http://</code> address. A library made later on the server only comes in with <b>Read again</b>.</li>
  <li>The keys, the token and the password stay only on this computer, <b>encrypted in the system's password store</b> (GNOME Keyring or KDE Wallet on Linux, Credential Manager on Windows, Keychain on macOS), not in the options file. Limitation: a system without a password store (some minimal Linux installs) has nowhere to encrypt them; then they stay in the options file, unencrypted, and the Options say so. The store protects them from whoever reads the disk's files, not from another program running in your own session.</li>
  <li>When the store is locked (for example, with automatic login on Linux), the system asks for its password; the program opens anyway, and the keys appear once it is unlocked. On macOS, as Renome is not signed by Apple, the system may ask whether it can use the Keychain, again with each new version; choose <b>Always Allow</b>. If access is denied (or the store is not unlocked), the keys kept there are neither deleted nor replaced: the Options say so and have a <b>Try again</b> button.</li>
</ul>
<p>Options are stored in <code>~/.config/renome</code> (Linux), <code>%APPDATA%\\renome</code> (Windows) or <code>~/Library/Application Support/renome</code> (macOS). The history is in <code>~/.local/share/renome/history</code> on Linux and in the same folder as the options on the other systems. The kept answers of the searches are in <code>~/.cache/renome/answers</code> (Linux), <code>%LOCALAPPDATA%\\io.github.rafaellgc.Renome\\cache\\answers</code> (Windows) or <code>~/Library/Caches/renome/answers</code> (macOS).</p>`,
  },
  {
    id: "cli",
    title: "Command line",
    html: `
<p>Everything the window does can also be done from the terminal, with <code>renome-cli</code>: the same rules, the same lookups, the same Options, keys, saved sets and the same History. A rename made in the terminal can be undone in the window, and the other way round.</p>
<p>This chapter is also for people who have never used a terminal. It has four parts: this one (how to open the program and take the first steps), <b>Command line: renaming</b> (the rules and every option of <code>preview</code> and <code>apply</code>, each with an example), <b>Command line: the other commands</b> (History, sets, Options, keys and the rest, with every subcommand) and <b>Command line: scripts and limitations</b>.</p>
<h4>Where it is</h4>
<ul>
  <li><b>Linux, .deb or .rpm package</b>: <code>renome-cli</code>, already on the system path.</li>
  <li><b>AppImage</b>: <code>./Renome.AppImage cli …</code> (the word <code>cli</code> before the command).</li>
  <li><b>Flatpak</b>: <code>flatpak run --command=renome-cli io.github.rafaellgc.Renome …</code></li>
  <li><b>Windows</b>: <code>renome-cli.exe</code>, in the folder Renome was installed to (usually <code>%LOCALAPPDATA%\\Renome</code>). When installing, the installer asks whether to add that folder to the user's <code>PATH</code>, to call it from any folder (for terminals opened afterwards); updates keep the answer and uninstalling takes the folder out again. To change your mind, install again and answer again.</li>
  <li><b>macOS</b>: <code>/Applications/Renome.app/Contents/MacOS/renome-cli</code>. To call it by name alone: <code>sudo mkdir -p /usr/local/bin &amp;&amp; sudo ln -s /Applications/Renome.app/Contents/MacOS/renome-cli /usr/local/bin/renome-cli</code>.</li>
</ul>
<h4>How to read the examples</h4>
<ul>
  <li>The line that starts with <code>$</code> is what you type (without the <code>$</code>), finished with <kbd>Enter</kbd>. The indented lines below it are the program's answer, copied from a real run.</li>
  <li>In the examples the program is called <code>renome-cli</code>. If yours is the AppImage, the Flatpak or the macOS one, replace that name with the form from the list above.</li>
  <li><code>.</code> means "the folder the terminal is in". To go to a folder, use <code>cd</code>: <code>cd ~/Photos</code> (in Windows PowerShell: <code>cd $HOME\\Photos</code>). A name with a space goes in quotes: <code>cd "My Photos"</code>. Tip: type the start of a name and press <kbd>Tab</kbd> to let the terminal finish it; <kbd>↑</kbd> brings back the previous command.</li>
  <li>Rules go in single quotes (<code>-r 'replace:find=_,replace= '</code>) so the terminal leaves <code>$</code>, <code>*</code> and <code>\\</code> alone. On Windows, use <b>PowerShell</b>, where single quotes work too (the old Command Prompt does not).</li>
  <li>To keep them short, the examples use a few test files and show the whole list the program wrote. Yours will have your own files.</li>
</ul>
<h4>First walk-through: look, rename, undo</h4>
<p><b>1. See what would happen.</b> <code>preview</code> shows the current name and the new one and <b>changes nothing</b>. Here the rule turns <code>_</code> into a space:</p>
${cmd("renome-cli preview . -r 'replace:find=_,replace= '", "~/Photos\n  IMG_0001.jpg → IMG 0001.jpg\n  IMG_0002.jpg → IMG 0002.jpg\n  final_report_v2.txt → final report v2.txt\n4 files · 3 changed · 1 unchanged")}
<p>The last line counts: 4 files in the folder, 3 would change and 1 is already right. The ones that do not change are hidden; <code>--all</code> shows them all:</p>
${cmd("renome-cli preview . -r 'replace:find=_,replace= ' --all", "~/Photos\n  IMG_0001.jpg → IMG 0001.jpg\n  IMG_0002.jpg → IMG 0002.jpg\n  final_report_v2.txt → final report v2.txt\n  sheet.pdf\n4 files · 3 changed")}
<p><b>2. Rename for real.</b> <code>apply</code> takes the same arguments, shows the list and <b>asks</b> first. Answer <code>y</code> and <kbd>Enter</kbd> to rename; just <kbd>Enter</kbd> (or <code>n</code>) cancels:</p>
${cmd("renome-cli apply . -r 'replace:find=_,replace= '", "~/Photos\n  IMG_0001.jpg → IMG 0001.jpg\n  IMG_0002.jpg → IMG 0002.jpg\n  final_report_v2.txt → final report v2.txt\n4 files · 3 changed · 1 unchanged\nRename? [y/N] y\n3 files renamed")}
<p><b>3. Check the History.</b> Every rename is recorded. The first number is the entry's <b>ID</b>; then come the date, how many files and, when it applies, <code>undone</code>:</p>
${cmd("renome-cli history", "20261127-093015-482-31207  2026-11-27 09:30:15  3 files  ")}
<p><b>4. Undo.</b> <code>undo</code> on its own undoes the last rename:</p>
${cmd("renome-cli undo", "3 files restored")}
${cmd("renome-cli history", "20261127-093015-482-31207  2026-11-27 09:30:15  3 files  undone")}
<p>That is it: you know the essentials. The rest of the chapter explains every rule, every option and every command.</p>
<h4>Tips for beginners</h4>
<ul>
  <li><b>Only four commands touch your files</b>: <code>apply</code>, <code>undo</code>, <code>rom rename</code> and <code>duplicates --trash</code> (which sends to the Trash). All the others only read or change Renome's own settings. <code>preview</code> is always safe: use it freely until the list looks the way you want.</li>
  <li>Typed something wrong? The program says what, and nothing is renamed. See <b>When the command gives an error</b>, in the "renaming" part.</li>
  <li><code>renome-cli --help</code> lists the commands; <code>renome-cli COMMAND --help</code> (for example <code>renome-cli history --help</code>) lists the command's options; <code>renome-cli history show --help</code> those of the subcommand.</li>
  <li><kbd>Ctrl</kbd>+<kbd>C</kbd> stops whatever is running (see "Online searches" in the next part).</li>
  <li><code>renome-cli manual</code> shows this manual's index in the terminal; <code>renome-cli manual cli</code> opens this chapter; <code>renome-cli manual r-number</code> (or <code>number</code>), the numbering rule.</li>
</ul>
<h4>The commands at a glance</h4>
<table>
  <tr><td><code>preview</code>, <code>apply</code></td><td>show / do the rename, move or copy. "Renaming" part.</td></tr>
  <tr><td><code>rules</code></td><td>lists the rule types and the options of each</td></tr>
  <tr><td><code>undo [ID]</code></td><td>undoes the last rename, or the one with that ID</td></tr>
  <tr><td><code>history</code></td><td>lists (<code>list</code>), shows (<code>show ID</code>), deletes one (<code>delete ID</code>) or all (<code>clear</code>) of the History entries</td></tr>
  <tr><td><code>sets</code></td><td>saved rule sets: <code>list</code>, <code>show</code>, <code>save</code>, <code>export</code>, <code>import</code>, <code>rename</code>, <code>delete</code></td></tr>
  <tr><td><code>options</code></td><td>reads and changes the Options: <code>list</code>, <code>get</code>, <code>set</code>, <code>reset</code></td></tr>
  <tr><td><code>keys</code></td><td>the services' keys and accounts, in the password store: <code>list</code>, <code>set</code>, <code>delete</code>, <code>test</code></td></tr>
  <tr><td><code>servers</code></td><td>media servers: <code>list</code>, <code>add</code>, <code>remove</code>, <code>libraries</code>, <code>pair</code>, <code>on</code>, <code>off</code>, <code>test</code></td></tr>
  <tr><td><code>duplicates FOLDERS</code></td><td>identical copies, the same song or work repeated, similar photos</td></tr>
  <tr><td><code>rom scan|rename FOLDERS</code></td><td>ROMs and disc images: identifies by content with your DATs and renames</td></tr>
  <tr><td><code>rom rebuild FOLDERS --to DEST | verify FOLDERS | fixdat FOLDERS | mkdat FOLDER | diff OLD NEW</code></td><td>DAT of what is missing, DAT from a folder, what changed between two DATs (the card's tools).</td></tr>
  <tr><td><code>update</code></td><td>looks for the new version (<code>check</code>) or installs it (<code>install</code>)</td></tr>
  <tr><td><code>manual [CHAPTER]</code></td><td>this manual, in the terminal</td></tr>
  <tr><td><code>cache</code></td><td>size (<code>size</code>) and cleaning (<code>clear</code>) of the stored answers</td></tr>
  <tr><td><code>completions SHELL</code></td><td>Tab completion for bash, zsh, fish, PowerShell or elvish</td></tr>
</table>
<p>Messages follow the language set in the Options; <code>--lang pt</code> (or <code>en</code>, <code>es</code>) changes it for one run only.</p>`,
  },
  {
    id: "cli-rename",
    title: "Command line: renaming",
    sub: true,
    html: `
<p>This is what the window does with its file list and rules: <code>renome-cli preview PATHS… -r RULE</code> shows, <code>renome-cli apply PATHS… -r RULE</code> renames. The <b>paths</b> are files and folders (a folder comes in with its subfolders). <code>apply</code> shows the list and asks first; <code>--yes</code> does not ask but warns, as the window does, about old folders left with leftovers and about adverts going to the Trash (and also when the chosen reader cannot open the e-book's format).</p>
<h4>Writing a rule</h4>
<p>Each <code>-r</code> is one rule: <code>-r TYPE:option=value,option=value</code>. The <b>type</b> comes first, then a colon, then the options separated by commas. See the types with <code>renome-cli rules</code>:</p>
${cmd("renome-cli rules", "Rules (renome-cli rules TYPE shows the options):\n  replace      Replace text\n  regex        Regular expression\n  rearrange    Rearrange parts\n  list         Names from a list\n  case         Upper / lower case\n  insert       Insert\n  number       Number\n  remove       Remove characters\n  convert      Convert characters\n  removeRange  Remove range\n  charAt       Character at position\n  extension    Extension\n  movie        Movie\n  series       TV show\n  music        Music\n  book         Book\n  comic        Comic\n  photo        Photo\n  subtitle     Subtitle")}
<p>And the options of a type with <code>renome-cli rules TYPE</code>; each option shows its name (in English, the same in any language), what it does, the accepted values and the <b>default</b>, which applies when you do not write it:</p>
${cmd("renome-cli rules number", "Number (number)\n\nOptions:\n  template\n      Template\n      {n} number · {name} current name · {folder} folder name\n      template with {keys} · default: {name} {n}\n  start\n      Start\n      whole number · default: 1\n  step\n      Step\n      whole number · default: 1\n  digits\n      Digits\n      whole number 0…12 · default: 2\n  perFolder\n      Restart numbering in each folder\n      yes/no · default: no\n  pairs\n      Same name with another extension counts as one\n      A video and its subtitles (movie.mkv, movie.en.srt) or a photo and its RAW get the same number or the same line.\n      yes/no · default: yes\n\nEvery rule also takes only=FILTER (only in files) and off (turned off).")}
<ul>
  <li><b>Just the type</b> uses everything at its default: <code>-r case</code> is "upper / lower case" in the default mode (Smart Title).</li>
  <li><b>Yes/no</b>: write <code>yes</code> or <code>no</code> (<code>true</code>, <code>false</code>, <code>1</code> and <code>0</code> work too).</li>
  <li><b>Text with a comma, or with a space at the start or end</b>: put it in double quotes <i>inside</i> the rule, like <code>find="a,b"</code>. A space in the middle of the text needs no quotes.</li>
</ul>
${cmd("renome-cli preview . -r 'replace:find=\"a,b\",replace=x'", "~/Photos\n  a,b.txt → x.txt\n1 file · 1 changed")}
${cmd("renome-cli preview . -r 'replace:find=\" \",replace=_'", "~/Photos\n  one two three.txt → one_two_three.txt\n1 file · 1 changed")}
<p>Several rules: repeat <code>-r</code>. They run <b>in the order you write them</b>, and each one sees the result of the one before. Here the first turns <code>_</code> into a space and the second fixes the capitals:</p>
${cmd("renome-cli preview . -r 'replace:find=_,replace= ' -r case", "~/Photos\n  IMG_0001.jpg → Img 0001.jpg\n  IMG_0002.jpg → Img 0002.jpg\n  final_report_v2.txt → Final Report V2.txt\n  sheet.pdf → Sheet.pdf\n4 files · 4 changed")}
<p>Every rule type also takes two extra options:</p>
<ul>
  <li><code>only=FILTER</code>: the rule acts only on the files that match the filter (the same as the window's list filter: <code>*.mp4</code>, <code>&gt;40MB</code>, <code>-trailer</code>…). The others pass through it unchanged.</li>
  <li><code>off</code>: leaves the rule turned off, like the window's switch. Useful to keep a rule in a set without using it.</li>
</ul>
${cmd("renome-cli preview . -r 'replace:find=Lesson,replace=Class,only=*.mp4'", "~/Lessons\n  Lesson 01 - Intro.mp4 → Class 01 - Intro.mp4\n  Lesson 02 - Basics.mp4 → Class 02 - Basics.mp4\n  Lesson 03 - Final.mp4 → Class 03 - Final.mp4\n4 files · 3 changed · 1 unchanged")}
${cmd("renome-cli preview . -r replace:find=Lesson,replace=Class,off", "3 files · 0 changed")}
<p>Where rules come from (use one form or combine them; they apply in the order they appear):</p>
<table>
  <tr><td><code>-r 'replace:find=_,replace= '</code></td><td>a rule written on the spot (repeatable)</td></tr>
  <tr><td><code>--set "My series"</code></td><td>a saved set (see <code>sets</code>, in the next part)</td></tr>
  <tr><td><code>--rules rules.json</code></td><td>a rules file exported by the window; <code>-</code> reads from the terminal's input</td></tr>
  <tr><td><code>--saved</code></td><td>the rules the window remembered when it closed</td></tr>
</table>
<h4>When the command gives an error</h4>
<p>A typing mistake never renames anything: the program says what it did not understand and exits with code <code>3</code>.</p>
${cmd("renome-cli preview . -r replace_text:find=a", "Error: Unknown rule: replace_text (see renome-cli rules)")}
${cmd("renome-cli preview . -r replace:search=a", "Error: The replace rule has no option search (see renome-cli rules replace)")}
${cmd("renome-cli preview . -r number:digits=many", "Error: Invalid value for number.digits: many (expected: whole number 0…12)")}
${cmd("renome-cli preview .", "Error: No rules: use -r, --set, --rules or --saved.")}
<h4>The text rules, one by one</h4>
<p>Each rule below has an example; the rule's own chapter (<code>renome-cli manual replace</code>, for instance) explains the options more calmly. All of them accept <code>target=name</code> (the name only, the default), <code>target=ext</code> (the extension only) or <code>target=full</code> (name and extension), when the rule has that option.</p>
<p><b>Replace text</b> (<code>replace</code>): <code>find</code> is what to look for, <code>replace</code> what to put instead, <code>caseSensitive=yes</code> tells capitals apart, <code>firstOnly=yes</code> replaces only the first occurrence.</p>
${cmd("renome-cli preview . -r 'replace:find=_,replace= '", "~/Photos\n  final_report_v2.txt → final report v2.txt\n2 files · 1 changed · 1 unchanged")}
${cmd("renome-cli preview . -r replace:find=jpg,replace=jpeg,target=ext", "~/Photos\n  Beach Photo.jpg → Beach Photo.jpeg\n1 file · 1 changed")}
${cmd("renome-cli preview . -r replace:find=A,replace=x,caseSensitive=yes,firstOnly=yes", "~/Photos\n  ARQ2.txt → xRQ2.txt\n2 files · 1 changed · 1 unchanged")}
<p><b>Regular expression</b> (<code>regex</code>): like the one above, but <code>pattern</code> is a pattern. In the new text, <code>$1</code>, <code>$2</code>… are the parts in parentheses (not <code>\\1</code>). In single quotes, the terminal leaves the <code>$</code> alone.</p>
${cmd("renome-cli preview . -r 'regex:pattern=^Lesson (\\d+) - (.*)$,replace=$2 ($1)'", "~/Lessons\n  Lesson 01 - Intro.mp4 → Intro (01).mp4\n  Lesson 02 - Basics.mp4 → Basics (02).mp4\n  Lesson 03 - Final.mp4 → Final (03).mp4\n3 files · 3 changed")}
${cmd("renome-cli preview . -r 'regex:pattern=\\d+,replace=#'", "~/Lessons\n  Lesson 01 - Intro.mp4 → Lesson # - Intro.mp4\n  Lesson 02 - Basics.mp4 → Lesson # - Basics.mp4\n  Lesson 03 - Final.mp4 → Lesson # - Final.mp4\n3 files · 3 changed")}
<p><b>Rearrange parts</b> (<code>rearrange</code>): cuts the name into the parts split by <code>separator</code> and puts them together in the order of <code>order</code> (the parts' numbers).</p>
${cmd("renome-cli preview . -r 'rearrange:separator= - ,order=2 1'", "~/Lessons\n  Lesson 01 - Intro.mp4 → Intro Lesson 01.mp4\n  Lesson 02 - Basics.mp4 → Basics Lesson 02.mp4\n  Lesson 03 - Final.mp4 → Final Lesson 03.mp4\n3 files · 3 changed")}
<p><b>Names from a list</b> (<code>list</code>): the 1st file gets the 1st line of <code>names</code>, the 2nd the 2nd, and so on. Separate the lines with <code>\\n</code>. The list's order applies (see <code>--sort</code>).</p>
${cmd("renome-cli preview . -r 'list:names=Introduction\\nFirst steps\\nWrap-up'", "~/Lessons\n  Lesson 01 - Intro.mp4 → Introduction.mp4\n  Lesson 02 - Basics.mp4 → First steps.mp4\n  Lesson 03 - Final.mp4 → Wrap-up.mp4\n3 files · 3 changed\n3 names for 3 files")}
<p><b>Upper / lower case</b> (<code>case</code>), with <code>mode</code>: <code>lower</code>, <code>upper</code>, <code>sentence</code> (first letter only), <code>title</code> (every word) or <code>titleSmart</code> (the default: like <code>title</code>, but short linking words — of, the, and, de… — stay in lower case, except at the start of the name). In any mode, <code>keepWords=SWAT,USA</code> keeps those words as written.</p>
${cmd("renome-cli preview . -r case:mode=upper", "~/Photos\n  café menu.txt → CAFÉ MENU.txt\n1 file · 1 changed")}
${cmd("renome-cli preview . -r case:mode=lower", "~/Photos\n  CAFÉ MENU.TXT → café menu.TXT\n1 file · 1 changed")}
${cmd("renome-cli preview . -r case:mode=sentence", "~/Photos\n  one two three.txt → One two three.txt\n1 file · 1 changed")}
${cmd("renome-cli preview . -r case:mode=title", "~/Photos\n  one two three.txt → One Two Three.txt\n1 file · 1 changed")}
${cmd("renome-cli preview . -r case:mode=upper,target=ext", "~/Photos\n  Beach Photo.jpg → Beach Photo.JPG\n1 file · 1 changed")}
<p><b>Insert</b> (<code>insert</code>): puts a text (<code>source=text</code>, with <code>text=</code>) or a date/name (<code>source=now</code> today's date, <code>modified</code> the file's modification date, <code>taken</code> the date the photo was taken, <code>folder</code> the folder's name) at the place given by <code>at</code>: <code>start</code>, <code>end</code> (before the extension), <code>index</code> (at position <code>position</code>, counting from the start) or <code>fromEnd</code> (counting from the end). <code>dateFormat</code> picks the date's format (<code>%Y</code> year, <code>%m</code> month, <code>%d</code> day, <code>%H</code> hour, <code>%M</code> minute, <code>%S</code> second).</p>
${cmd("renome-cli preview . -r 'insert:text=Course ,at=start'", "~/Lessons\n  Lesson 01 - Intro.mp4 → Course Lesson 01 - Intro.mp4\n  Lesson 02 - Basics.mp4 → Course Lesson 02 - Basics.mp4\n  Lesson 03 - Final.mp4 → Course Lesson 03 - Final.mp4\n3 files · 3 changed")}
${cmd("renome-cli preview . -r insert:text=_v2,at=end", "~/Photos\n  a1.txt → a1_v2.txt\n1 file · 1 changed")}
${cmd("renome-cli preview . -r insert:text=X,at=index,position=2", "~/Photos\n  a1.txt → aX1.txt\n1 file · 1 changed")}
${cmd("renome-cli preview . -r insert:text=-,at=fromEnd,position=2", "~/Photos\n  one two three.txt → one two thr-ee.txt\n1 file · 1 changed")}
${cmd("renome-cli preview . -r 'insert:source=now,dateFormat=%Y-%m-%d ,at=start'", "~/Photos\n  a1.txt → 2026-11-27 a1.txt\n1 file · 1 changed")}
<p><b>Number</b> (<code>number</code>): <code>template</code> uses <code>{n}</code> (the number), <code>{name}</code> (the current name) and <code>{folder}</code>; <code>start</code>, <code>step</code> and <code>digits</code> (how many digits, with leading zeros); <code>perFolder=yes</code> restarts the count in each folder. Numbering follows the list's order (<code>--sort</code>, <code>--desc</code>).</p>
${cmd("renome-cli preview . -r 'number:template={n}. {name}'", "~/Lessons\n  Lesson 01 - Intro.mp4 → 01. Lesson 01 - Intro.mp4\n  Lesson 02 - Basics.mp4 → 02. Lesson 02 - Basics.mp4\n  Lesson 03 - Final.mp4 → 03. Lesson 03 - Final.mp4\n3 files · 3 changed")}
${cmd("renome-cli preview . -r 'number:template=Lesson {n},start=10,step=5,digits=3'", "~/Lessons\n  Lesson 01 - Intro.mp4 → Lesson 010.mp4\n  Lesson 02 - Basics.mp4 → Lesson 015.mp4\n  Lesson 03 - Final.mp4 → Lesson 020.mp4\n3 files · 3 changed")}
<p><b>Remove characters</b> (<code>remove</code>): <code>extraSpaces</code> (repeated spaces and those at the ends), <code>allSpaces</code>, <code>accents</code>, <code>digits</code>, <code>leadingNumber</code> (the track number at the start), <code>chars</code> (a list of characters to take out) and <code>maxLength</code> (cuts the name to that length).</p>
${cmd("renome-cli preview . -r remove:extraSpaces=yes", "~/Photos\n    extra   spaces .txt → extra spaces.txt\n1 file · 1 changed")}
${cmd("renome-cli preview . -r remove:accents=yes", "~/Photos\n  café menu.txt → cafe menu.txt\n1 file · 1 changed")}
${cmd("renome-cli preview . -r remove:chars=-", "~/Lessons\n  Lesson 01 - Intro.mp4 → Lesson 01 Intro.mp4\n  Lesson 02 - Basics.mp4 → Lesson 02 Basics.mp4\n  Lesson 03 - Final.mp4 → Lesson 03 Final.mp4\n3 files · 3 changed")}
${cmd("renome-cli preview . -r remove:digits=yes", "~/Lessons\n  Lesson 01 - Intro.mp4 → Lesson - Intro.mp4\n  Lesson 02 - Basics.mp4 → Lesson - Basics.mp4\n  Lesson 03 - Final.mp4 → Lesson - Final.mp4\n3 files · 3 changed")}
${cmd("renome-cli preview . -r remove:maxLength=12", "~/Photos\n  a very long name that goes on and on.txt → a very long.txt\n1 file · 1 changed")}
<p><b>Convert characters</b> (<code>convert</code>): <code>mojibake</code> (fixes broken accents; on by default), <code>transliterate</code> (other alphabets into Latin letters), <code>splitWords</code> (splits words stuck together) and <code>webSafe</code> (<code>dash</code> or <code>underscore</code>: only unaccented letters, digits and dots).</p>
${cmd("renome-cli preview . -r convert:mojibake=yes", "~/Photos\n  SÃ£o Paulo.txt → São Paulo.txt\n1 file · 1 changed")}
${cmd("renome-cli preview . -r convert:webSafe=dash", "~/Photos\n  Black Coffee.txt → Black-Coffee.txt\n1 file · 1 changed")}
${cmd("renome-cli preview . -r convert:splitWords=yes", "~/Photos\n  MyHolidayTrip.txt → My Holiday Trip.txt\n1 file · 1 changed")}
<p><b>Remove range</b> (<code>removeRange</code>): from the point <code>from</code> (<code>start</code>, <code>position</code> with <code>fromPosition</code>, or <code>text</code> with <code>fromText</code>) to the point <code>to</code> (<code>end</code>, <code>position</code> with <code>toPosition</code>, or <code>text</code> with <code>toText</code>); <code>inclusive=yes</code> takes the delimiting texts along.</p>
${cmd("renome-cli preview . -r 'removeRange:from=text,fromText=Lesson ,to=text,toText= - ,inclusive=yes'", "~/Lessons\n  Lesson 01 - Intro.mp4 → Intro.mp4\n  Lesson 02 - Basics.mp4 → Basics.mp4\n  Lesson 03 - Final.mp4 → Final.mp4\n3 files · 3 changed")}
${cmd("renome-cli preview . -r removeRange:from=start,to=position,toPosition=7", "~/Lessons\n  Lesson 01 - Intro.mp4 → 01 - Intro.mp4\n  Lesson 02 - Basics.mp4 → 02 - Basics.mp4\n  Lesson 03 - Final.mp4 → 03 - Final.mp4\n3 files · 3 changed")}
<p><b>Character at position</b> (<code>charAt</code>): replaces (<code>replace</code>), or removes if <code>replace</code> is empty, the character at <code>position</code> (<code>fromEnd=yes</code> counts from the end); <code>onlyIf</code> does it only if the character is that one.</p>
${cmd("renome-cli preview . -r 'charAt:position=1,replace=#'", "~/Photos\n  a1.txt → #1.txt\n1 file · 1 changed")}
${cmd("renome-cli preview . -r charAt:position=1,fromEnd=yes", "~/Photos\n  one two three.txt → one two thre.txt\n1 file · 1 changed")}
<p><b>Extension</b> (<code>extension</code>), with <code>mode</code>: <code>lower</code>, <code>upper</code>, <code>set</code> (the extension in <code>value</code>), <code>remove</code> or <code>content</code> (what the file really is: a <code>.jpg</code> that is a PNG becomes <code>.png</code>).</p>
${cmd("renome-cli preview . -r extension:mode=lower", "~/Photos\n  Note.TXT → Note.txt\n  Photo.JPG → Photo.jpg\n2 files · 2 changed")}
${cmd("renome-cli preview . -r extension:mode=set,value=jpg", "~/Photos\n  other.JPG → other.jpg\n  photo.jpeg → photo.jpg\n2 files · 2 changed")}
${cmd("renome-cli preview . -r extension:mode=remove", "~/Photos\n  read-me.txt → read-me\n1 file · 1 changed")}
${cmd("renome-cli preview . -r extension:mode=content", "~/Photos\n  figura.jpg → figura.png\n1 file · 1 changed")}
<h4>The rules that search online or read the file</h4>
<p>The <b>movie, series, music, book and comic</b> rules search the catalogs (TMDB, MusicBrainz, Open Library, Grand Comics Database…) and need the keys the window asks for too (<code>renome-cli keys</code>, in the next part). <b>Photo</b> and <b>subtitle</b> work only with what is in the file and its name, with no internet. For all of them, <code>renome-cli rules TYPE</code> lists the options with their default, and <code>renome-cli manual TYPE</code> brings the rule's chapter. Starting points:</p>
<ul>
  <li><code>renome-cli preview . -r movie</code>: movies, in the template <code>{title} ({year}) [tmdbid-{id}]</code>. Change the template with <code>-r 'movie:template={title} ({year})'</code> (the names in braces follow the language; <code>renome-cli rules movie</code> shows which there are).</li>
  <li><code>renome-cli preview . -r 'series:folders=yes'</code>: TV episodes, with the show's folders arranged.</li>
  <li><code>renome-cli preview . -r music</code>: songs, from their tags (and, if the file has none, by sound).</li>
  <li><code>renome-cli preview . -r book</code>, <code>-r comic</code>: books and comics.</li>
  <li><code>renome-cli preview . -r subtitle</code>: subtitles (convert, remove adverts, fix the timing).</li>
</ul>
<p>The photo rule names photos by the date they were taken (the file's, else the name's) and works without internet:</p>
${cmd("renome-cli preview . -r photo", "~/Photos\n  IMG_20240315_101530.jpg → 2024-03-15 10.15.30.jpg\n  Screenshot_2023-12-01-08-05-00.png → 2023-12-01 08.05.00.png\n2 files · 2 changed")}
<h4>Every option of preview and apply</h4>
<p>The options work for both commands. Each one has an example showing its effect.</p>
<p><b><code>--filter EXPRESSION</code></b>: the window's list filter; only what it shows is renamed. It takes names (<code>*.mp4</code>), size (<code>&gt;40MB</code>), date (<code>=2024</code>, <code>&gt;=2024-06</code>), age (<code>&lt;7d</code>), folder (<code>folder:Season</code>) and <code>-</code> in front to hide (<code>-trailer</code>). See the "File list" chapter. The last line says how many files the filter let in.</p>
${cmd("renome-cli preview . -r case:mode=upper --filter '>1MB'", "~/Photos\n  big.bin → BIG.bin\n1 of 2 files (filtered) · 1 changed")}
${cmd("renome-cli preview . -r case:mode=upper --filter '*.mp4 -notes'", "~/Photos\n  Lesson 01.mp4 → LESSON 01.mp4\n1 of 3 files (filtered) · 1 changed")}
<p><b><code>--sort ORDER</code></b> and <b><code>--desc</code></b>: the order of the files (<code>name</code>, <code>new</code>, <code>ext</code>, <code>dir</code>, <code>size</code>, <code>modified</code>), which numbering and the list rule follow; <code>--desc</code> reverses it.</p>
${cmd("renome-cli preview . -r 'number:template={n} {name}' --sort name --desc", "~/Lessons\n  Lesson 03 - Final.mp4 → 01 Lesson 03 - Final.mp4\n  Lesson 02 - Basics.mp4 → 02 Lesson 02 - Basics.mp4\n  Lesson 01 - Intro.mp4 → 03 Lesson 01 - Intro.mp4\n3 files · 3 changed")}
<p><b><code>--hidden</code></b> includes hidden files (names starting with a dot). <b><code>--no-recursive</code></b> does not go into subfolders. Without it, the subfolders of the given folders come in:</p>
${cmd("renome-cli preview . -r case:mode=upper", "~/Photos\n  a.txt → A.txt\n~/Photos/sub\n  b.txt → B.txt\n2 files · 2 changed")}
${cmd("renome-cli preview . -r case:mode=upper --no-recursive", "~/Photos\n  a.txt → A.txt\n1 file · 1 changed")}
${cmd("renome-cli preview . -r case:mode=upper --hidden", "~/Photos\n  .secret.txt → .SECRET.txt\n  a.txt → A.txt\n2 files · 2 changed")}
<p><b><code>--folders</code></b>: the given folders themselves come in, to be renamed (instead of what is inside them).</p>
${cmd("renome-cli preview holidays --folders -r case:mode=upper", "~/Photos\n  holidays → HOLIDAYS\n1 file · 1 changed")}
<p><b><code>--name PATH=NAME</code></b>: gives a file a name by hand, like typing in the New name column. Repeatable. It needs at least one rule (use <code>off</code> if you only want the hand-typed name).</p>
${cmd("renome-cli preview . -r case:mode=upper --name a1.txt=first.txt", "~/Photos\n  a1.txt → first.txt  (by hand)\n  a2.txt → A2.txt\n2 files · 2 changed")}
<p><b><code>--to FOLDER</code></b> moves the files (already with the new name) to the folder; <b><code>--copy</code></b>, with it, copies instead of moving. The folder is created if it does not exist. With the movie or series rule, videos TMDB did not identify stay where they are (and the output says how many); <b><code>--move-unidentified</code></b>, with it, sends those too.</p>
${cmd("renome-cli preview . -r case:mode=upper --to ~/Organized", "~/Photos\n  a.txt → ~/Organized/A.txt\n  b.txt → ~/Organized/B.txt\n2 files · 2 changed")}
${cmd("renome-cli apply a.txt --to ~/Copies --copy -r case:mode=upper --yes", "~/Photos\n  a.txt → ~/Copies/A.txt\n1 file · 1 changed\n1 file copied")}
<p><b><code>--all</code></b> also lists the files that do not change (normally hidden):</p>
${cmd("renome-cli preview . -r case:mode=upper --all", "~/Photos\n  B.txt\n  a.txt → A.txt\n2 files · 1 changed")}
<p><b><code>--csv FILE</code></b> saves the list in a CSV file (the window's <b>Export list</b>), which opens in any spreadsheet. <b><code>--missing</code></b> also lists what is missing (episodes, issues, tracks, collection movies, volumes) and <b><code>--missing-csv FILE</code></b> saves that in a CSV.</p>
${cmd("renome-cli preview . -r case:mode=upper --csv list.csv", "~/Photos\n  a.txt → A.txt\nList exported\n2 files · 1 changed · 1 unchanged")}
<p><b><code>--yes</code></b> (<code>-y</code>) does not ask before renaming. In a script, with no terminal to answer, <code>apply</code> requires <code>--yes</code>:</p>
${cmd("renome-cli apply . -r case:mode=upper", "~/Photos\n  a.txt → A.txt\n1 file · 1 changed\nError: No terminal to ask: use --yes to rename.")}
<p><b><code>--strict</code></b>: if any conflict is left (two files with the same name, a name that already exists…), renames <b>nothing</b>. Without it, it renames what is right and leaves only the conflicts. Here <code>a1.txt</code> collides with the <code>arq.txt</code> that already exists:</p>
${cmd("renome-cli apply . -r replace:find=a1,replace=arq -r 'insert:text=_,at=end,only=b1*' --yes", "~/Photos\n  a1.txt → arq.txt  (A file with this name already exists)\n  b1.txt → b1_.txt\n3 files · 1 changed · 1 conflict · 1 unchanged\n1 file renamed")}
${cmd("renome-cli apply . -r replace:find=a1,replace=arq -r 'insert:text=_,at=end,only=b1*' --strict --yes", "~/Photos\n  a1.txt → arq.txt  (A file with this name already exists)\n  b1.txt → b1_.txt\n3 files · 1 changed · 1 conflict · 1 unchanged\n1 conflict: nothing was renamed (--strict).")}
<p><b>Doubtful searches</b>: <code>--choose ask</code> (the default in the terminal) shows the candidates numbered and waits for the number; <code>auto</code> keeps only what is certain; <code>skip</code> does not even look up the doubtful ones. Instead of the number you can type another search, as in the window's choice dialogs: a catalog link or ID, or the name, with <code>Title 1999</code> for a movie, <code>title / author</code> for a book, <code>artist / album</code> for an album and <code>name 1999 / publisher</code> for a comic series. <code>--pick PATH=ID</code> forces a choice (<code>tmdb:603</code>, a catalog link or a title).</p>
<p><b><code>--edit PATH:FIELD=VALUE,…</code></b> does what the window's <b>Edit the data</b> does: fixes by hand the data a rule reads from a file. The fields change with the rule (<code>renome-cli preview --help</code> lists them all): music <code>title</code>, <code>artist</code>, <code>album</code>, <code>year</code>, <code>track</code>…; book <code>title</code>, <code>authors</code>, <code>year</code>, <code>isbn</code>…; comic <code>series</code>, <code>volume</code>, <code>number</code>…; photo <code>date</code>, <code>day</code>, <code>month</code>, <code>year</code>, <code>hour</code>, <code>minute</code>. Example for a book: <code>--edit "book.epub:title=The Title,authors=Jane Doe; John Roe"</code>. A photo with the wrong date:</p>
${cmd("renome-cli preview . -r photo --edit 'IMG_20240315_101530.jpg:date=2018-03-27 14:30'", "~/Photos\n  IMG_20240315_101530.jpg → 2018-03-27 14.30.00.jpg\n1 file · 1 changed")}
<p><b>Stopping with <kbd>Ctrl</kbd>+<kbd>C</kbd></b>: during the searches it works as the Stop button: what was already found stays chosen, and the program asks whether to go on with that. During the rename, it stops where it is: what was already renamed stays in the History (and can be undone), and the following steps are not done. A second <kbd>Ctrl</kbd>+<kbd>C</kbd>, or one while a question waits for an answer, ends it at once.</p>
<p>After renaming, the rest happens as in the window: tags and covers written, <code>.nfo</code> files, playlists, downloaded subtitles, converted books and the media servers told (<code>--no-server</code> does not tell them).</p>
<h4>Options that work for every command</h4>
<table>
  <tr><td><code>--lang pt|en|es</code></td><td>the messages' language, for this run only (the default is the Options')</td></tr>
  <tr><td><code>--json</code></td><td>writes the result as JSON, for scripts ("scripts and limitations" part)</td></tr>
  <tr><td><code>--color auto|always|never</code></td><td>colors; <code>never</code> (or the <code>NO_COLOR</code> variable) removes them all</td></tr>
  <tr><td><code>-q</code>, <code>--quiet</code></td><td>fewer messages: only the errors</td></tr>
  <tr><td><code>--no-server</code></td><td>does not tell the media servers after renaming</td></tr>
  <tr><td><code>-h</code>, <code>--help</code></td><td>the command's help</td></tr>
  <tr><td><code>-V</code>, <code>--version</code></td><td>the program's version</td></tr>
</table>`,
  },
  {
    id: "cli-commands",
    title: "Command line: the other commands",
    sub: true,
    html: `
<p>The examples in this part were run for real, in a test folder. The History IDs and times are only examples: yours will be different.</p>
<h4>undo and history: the History</h4>
<p>Every rename made by <code>apply</code> (or by the window) becomes an <b>entry</b> in the History, with an <b>ID</b> like <code>20261127-093015-482-31207</code> (date, time and a suffix). With it you can see what was done and undo it. For the examples, two renames in a row in the same folder:</p>
${cmd("renome-cli apply . -r 'replace:find=_,replace= ' --yes", "~/Photos\n  IMG_0001.jpg → IMG 0001.jpg\n  IMG_0002.jpg → IMG 0002.jpg\n  final_report_v2.txt → final report v2.txt\n4 files · 3 changed · 1 unchanged\n3 files renamed")}
${cmd("renome-cli apply . -r case:mode=upper,target=ext --yes", "~/Photos\n  IMG 0001.jpg → IMG 0001.JPG\n  IMG 0002.jpg → IMG 0002.JPG\n  final report v2.txt → final report v2.TXT\n  sheet.pdf → sheet.PDF\n4 files · 4 changed\n4 files renamed")}
<p><b><code>renome-cli history</code></b> (or <code>history list</code>, the same thing): lists the entries, newest first. Each line has the ID, the date, how many files and, when it applies, <code>undone</code>. It is where you copy the ID from for the other commands.</p>
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 files  \n20261127-093015-482-31207  2026-11-27 09:30:15  3 files  ")}
${cmd("renome-cli history list", "20261127-101244-097-31544  2026-11-27 10:12:44  4 files  \n20261127-093015-482-31207  2026-11-27 09:30:15  3 files  ")}
<p><b><code>renome-cli history show ID</code></b>: shows what that entry renamed, old name → new. <b>The ID must be whole</b>, as it appears in the list: select it with the mouse, copy it and paste it into the command. A number like <code>1</code> does not work:</p>
${cmd("renome-cli history show 20261127-093015-482-31207", "~/Photos\n  IMG_0001.jpg → IMG 0001.jpg\n  IMG_0002.jpg → IMG 0002.jpg\n  final_report_v2.txt → final report v2.txt")}
${cmd("renome-cli history show 1", "Error: There is no entry 1 in the History.")}
<p><b><code>renome-cli undo</code></b>: undoes the <b>last</b> rename not yet undone, bringing the old names back (and moving back what was moved).</p>
${cmd("renome-cli undo", "4 files restored")}
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 files  undone\n20261127-093015-482-31207  2026-11-27 09:30:15  3 files  ")}
<p><b><code>renome-cli undo ID</code></b>: undoes a specific entry (copy the ID from the list). Here, the older one, after the newer one was already undone:</p>
${cmd("renome-cli undo 20261127-093015-482-31207", "3 files restored")}
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 files  undone\n20261127-093015-482-31207  2026-11-27 09:30:15  3 files  undone")}
<p>With nothing left to undo, <code>undo</code> just says so:</p>
${cmd("renome-cli undo", "Nothing to undo")}
<p><b>Mind the order.</b> Undo the newest first and then the older ones. If a newer entry touched the same files and has not been undone yet, undoing the older one fails, because the files no longer have the name it expects. Here, two renames in a row again (as at the start of this section), none undone:</p>
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 files  \n20261127-093015-482-31207  2026-11-27 09:30:15  3 files  ")}
${cmd("renome-cli undo 20261127-093015-482-31207", "0 files restored\nError: IMG 0001.jpg — file not found (moved or deleted?)\nError: IMG 0002.jpg — file not found (moved or deleted?)\nError: final report v2.txt — file not found (moved or deleted?)")}
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 files  \n20261127-093015-482-31207  2026-11-27 09:30:15  3 files  Could not undo")}
<p>When something could not come back (a file was moved, deleted or already has another name), the program counts how many came back, lists the ones that failed and ends with code <code>1</code>; the entry is marked <b>Could not undo</b> in the History.</p>
<p><b><code>renome-cli history delete ID</code></b>: deletes <b>only the entry</b> from the History. <b>The files stay as they are</b> (with the new name) and, without the entry, that rename can no longer be undone by the program. Use it to clean up entries you will not undo any more.</p>
${cmd("renome-cli history delete 20261127-093015-482-31207", "Entry 20261127-093015-482-31207 deleted.")}
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 files  undone")}
<p><b><code>renome-cli history clear</code></b>: deletes <b>all</b> the entries. It does not touch the files either. It does not ask, so use it with care.</p>
${cmd("renome-cli history clear", "1 entry deleted.")}
${cmd("renome-cli history", "The History is empty.")}
<h4>sets: saved rule sets</h4>
<p>A set is a named list of rules, the same <b>Sets</b> as in the window. To save one, write the rules as in <code>apply</code> (with <code>-r</code>, <code>--set</code>, <code>--rules</code> or <code>--saved</code>) and give it a name:</p>
${cmd("renome-cli sets save 'Course lessons' -r 'removeRange:from=text,fromText=Lesson ,to=text,toText= - ,inclusive=yes' -r case", "Set Course lessons saved, with 2 rules.")}
<p><code>sets list</code> lists the sets with how many rules each has; <code>sets show NAME</code> shows the rules in the same format as <code>-r</code> (you can copy and use them again):</p>
${cmd("renome-cli sets list", "Course lessons  2 rules")}
${cmd("renome-cli sets show 'Course lessons'", "-r 'removeRange:fromText=\"Lesson \",toText=\" - \"'\n-r case")}
<p>To use a set, <code>--set NAME</code> in <code>preview</code> or <code>apply</code>:</p>
${cmd("renome-cli preview . --set 'Course lessons'", "~/Lessons\n  Lesson 01 - Intro.mp4 → Intro.mp4\n  Lesson 02 - Basics.mp4 → Basics.mp4\n  Lesson 03 - Final.mp4 → Final.mp4\n3 files · 3 changed")}
<p><code>sets export NAME FILE</code> writes the set to a JSON file, the same format the window exports; without the file (or with <code>-</code>) it writes to the screen, to look at or redirect (<code>… &gt; lessons.json</code>). <code>sets import FILE</code> reads such a file and saves it as a set, named after the file (<code>lessons.json</code> becomes the set <code>lessons</code>). A rules file can also be used directly, without importing, with <code>--rules</code>:</p>
${cmd("renome-cli sets export 'Course lessons' lessons.json")}
${cmd("renome-cli sets export 'Course lessons'", "[\n  {\n    \"enabled\": true,\n    \"id\": \"s1a21b2c13b800\",\n    \"rule\": {\n      \"from\": \"text\",\n      \"fromPosition\": 1,\n      \"fromText\": \"Lesson \",\n      \"inclusive\": true,\n      \"to\": \"text\",\n      \"toPosition\": 1,\n      \"toText\": \" - \",\n      \"type\": \"removeRange\"\n    }\n  },\n  {\n    \"enabled\": true,\n    \"id\": \"s1a21b2c13b810\",\n    \"rule\": {\n      \"keepWords\": \"\",\n      \"mode\": \"titleSmart\",\n      \"target\": \"name\",\n      \"type\": \"case\"\n    }\n  }\n]")}
${cmd("renome-cli sets import lessons.json", "Set lessons saved, with 2 rules.")}
${cmd("renome-cli preview . --rules lessons.json --filter '*.mp4'", "~/Lessons\n  Lesson 01 - Intro.mp4 → Intro.mp4\n  Lesson 02 - Basics.mp4 → Basics.mp4\n  Lesson 03 - Final.mp4 → Final.mp4\n3 of 4 files (filtered) · 3 changed")}
<p><code>sets rename NAME NEW</code> changes the name and <code>sets delete NAME</code> deletes (only the saved set; none of your files):</p>
${cmd("renome-cli sets rename 'Course lessons' 'Clean lessons'", "Set Course lessons is now called Clean lessons.")}
${cmd("renome-cli sets list", "Clean lessons  2 rules\nlessons  2 rules")}
${cmd("renome-cli sets delete 'Clean lessons'", "Set Clean lessons deleted.")}
${cmd("renome-cli sets list", "lessons  2 rules")}
<h4>options: the program's Options</h4>
<p>The same Options as the window's gear. <code>options list</code> shows all of them, with the current value and what each does. The ones marked "window only" do not affect the terminal (theme, text size…), but can be read and changed.</p>
${cmd("renome-cli options list", "lang = en\n    Language · one of pt, en, es\nincludeHidden = false\n    Include hidden files when adding folders · yes/no\nwarnWindows = true\n    Warn about names Windows does not accept · yes/no\nnumberClashes = false\n    If two files end up with the same name, add (2), (3)… · yes/no\ntmdbLang = \n    Language of titles · one of auto, pt-BR, pt-PT, en-US, en-GB, es-ES, es-MX, fr-FR, it-IT, de-DE, ja-JP\ncacheDays = 7\n    Keep the answers for · one of 0, 1, 7, 30, 180\ncheckUpdates = true\n    Look for new versions when opening · yes/no\ntheme = system (window only)\n    Theme · one of light, dark, system\ntextSize = normal (window only)\n    Text size · one of normal, large, larger\nconfirmApply = true (window only)\n    Ask for confirmation before renaming · yes/no\ndisableRulesAfterApply = true (window only)\n    Turn rules off after renaming · yes/no\nrememberRules = true (window only)\n    Remember rules when closing the app · yes/no\nshowMissing = true (window only)\n    Show the faded rows of what is missing in the list. Unticked, they go away, but are still counted here and in the export. · yes/no")}
<p><code>options get NAME</code> shows one's value; <code>options set NAME VALUE</code> changes it; <code>options reset NAME</code> returns it to the default. The accepted values appear in the list (<code>one of …</code>, <code>yes/no</code>, a number); a value outside the list gives an error and nothing changes:</p>
${cmd("renome-cli options get lang", "en")}
${cmd("renome-cli options set cacheDays 30", "cacheDays = 30. With the window open, it may write over this when it closes.")}
${cmd("renome-cli options set warnWindows no", "warnWindows = false. With the window open, it may write over this when it closes.")}
${cmd("renome-cli options set cacheDays 5", "Error: Invalid value for options.cacheDays: 5 (expected: one of 0, 1, 7, 30, 180)")}
${cmd("renome-cli options get language", "Error: Unknown option: language (see renome-cli options list)")}
${cmd("renome-cli options reset cacheDays", "cacheDays = —. With the window open, it may write over this when it closes.")}
<p>For yes/no, write <code>yes</code> or <code>no</code> (<code>true</code> and <code>false</code> work too). After <code>reset</code> the program shows <code>—</code>: the option no longer has a stored value and the default applies. <b>Note</b>: change the Options with the window closed. If it is open, it writes the Options it has when it closes and may undo your change (the warning the program repeats).</p>
<h4>cache: the stored search answers</h4>
<p>The catalogs' answers are stored on disk (the Options say for how long). <code>cache size</code> says how much they take; <code>cache clear</code> deletes everything (keys and passwords are not there), so a new search shows what changed in the catalog:</p>
${cmd("renome-cli cache size", "The kept answers take 0 B.")}
${cmd("renome-cli cache clear", "Kept answers deleted.")}
<h4>keys: the services' keys and accounts</h4>
<p>Online searches need API keys or free accounts. <code>keys</code> stores them in the <b>system's password store</b>, like the window, and never shows the values.</p>
<ul>
  <li><code>renome-cli keys list</code>: lists the keys and whether they are set (never the values). The names are: <code>tmdb</code>, <code>google-books</code>, <code>comicvine</code>, <code>metron</code>, <code>discogs</code>, <code>opensubtitles-key</code>, <code>opensubtitles-user</code>, <code>opensubtitles-password</code>, <code>subdl</code>, <code>subsource</code>, <code>gcd-email</code>, <code>gcd-password</code>.</li>
  <li><code>renome-cli keys set tmdb</code>: asks for the value and you type it <b>without it showing</b> on screen. In a script, <code>--stdin</code> reads the value from the input, so the key does not end up in the terminal's history: <code>printf '%s' "$KEY" | renome-cli keys set tmdb --stdin</code>. <b>Careful</b>: an empty value erases the key.</li>
  <li><code>renome-cli keys test tmdb</code>: tests the key or account, like the Options' <b>Test</b> button, and says whether the service answered and accepted it.</li>
  <li><code>renome-cli keys delete tmdb</code>: deletes the key from the store.</li>
</ul>
<p>On systems without a password store, the key goes to the options file, unencrypted, and the program says so.</p>
<h4>servers: telling the media servers</h4>
<p>After renaming, Renome can tell Jellyfin, Emby or Plex that those folders changed, as in the <b>Media server</b> tab of the Options. Each server has an <b>ID</b>, which you see in <code>servers list</code>.</p>
<ol>
  <li><code>renome-cli servers add jellyfin http://192.168.0.10:8096</code> (use <code>jellyfin</code> for Emby too; for Plex, <code>plex</code>): adds the server, <b>asks for the key</b> (in Plex, the token; <code>--stdin</code> reads it from the input) and reads the libraries right away.</li>
  <li><code>renome-cli servers list</code>: lists the servers and each library's folders, saying which is being told and which has no folder on this computer.</li>
  <li><code>renome-cli servers pair ID SERVER_FOLDER LOCAL_FOLDER</code>: when the server sees the folder under another path (in a container, or on another computer), says which folder here is the same. Example: <code>renome-cli servers pair ID /media/movies ~/Movies</code>.</li>
  <li><code>renome-cli servers on ID SERVER_FOLDER</code> tells about that folder; <code>servers off ID SERVER_FOLDER</code> stops telling.</li>
  <li><code>renome-cli servers libraries ID</code>: reads the libraries again (for a library created on the server later); the pairs stay.</li>
  <li><code>renome-cli servers test ID</code>: tests the address and the key.</li>
  <li><code>renome-cli servers remove ID</code>: removes the server.</li>
</ol>
<p>To rename without telling anyone: <code>--no-server</code> on any command that renames.</p>
<h4>duplicates: repeated files</h4>
<p><code>renome-cli duplicates FOLDERS</code> looks for repeats (folders come in with their subfolders) and <b>deletes nothing</b>. Choose what to look for:</p>
<ul>
  <li><code>--identical</code>: identical copies, byte by byte, even with different names.</li>
  <li><code>--repeated</code>: the same song, movie, episode, comic or book in several files (different formats or qualities); the best of each group is marked with ★.</li>
  <li><code>--similar</code>: similar photos (slower, as it compares the images).</li>
  <li>With none of the three, it looks for identical copies and repeated works.</li>
</ul>
${cmd("renome-cli duplicates . --identical", "2 files with an identical copy\n  1\n    ~/Photos/copy of photo2.jpg (14 B)\n    ~/Photos/photo2.jpg (14 B)")}
<p>The groups are numbered, and the program does not choose for you (only <code>--repeated</code> marks the best with ★). To keep just one of each, send the others to the <b>Trash</b> with <code>--trash FILE…</code>, which takes the files to send and <b>searches nothing</b>. The program lists the files and asks first (<code>--yes</code> does not ask). This <b>cannot</b> be undone from the History, but the system's Trash keeps the files and you can restore them from there:</p>
<p><code>renome-cli duplicates --trash "copy of photo2.jpg"</code></p>
<p>They also take <code>--hidden</code> (includes hidden files) and <code>--no-recursive</code> (no subfolders).</p>
<h4>rom: ROMs and disc images</h4>
<p><code>renome-cli rom scan FOLDERS --dat DAT</code> scans the folders and tells what is complete, partial, absent or unknown, <b>changing nothing</b>; <code>renome-cli rom rename FOLDERS --dat DAT</code> gives the identified files the DAT's names: it shows the plan and asks first (<code>--yes</code> does not ask). It is the window's module (see the <b>Game</b> rule). In <code>preview</code> and <code>apply</code> the same identification is the <code>rom</code> rule: <code>renome-cli apply FOLDER -r rom:dats=system.dat</code> gives the identified files the DAT's name (with <code>--to</code>, those no DAT knows stay where they are, and <code>--move-unidentified</code> sends them anyway).</p>
<ul>
  <li><code>--dat DAT</code> (required; may be repeated): a DAT file or a folder of DATs.</li>
  <li><code>--ignore GLOB</code>, <code>--ext EXT</code>: ignore names (<code>*</code> and <code>?</code> work) or keep only these extensions; may be repeated.</li>
  <li><code>--check NAME=off|verify|fix</code>: each check (<code>missing</code>, <code>name</code>, <code>case</code>, <code>size</code>, <code>hash</code>, <code>unneeded</code>). In <code>rename</code>, names and capitals already fix.</li>
  <li><code>--name TEMPLATE</code> and <code>--archive-name TEMPLATE</code>: the name of a loose file (default <code>{file}</code>) and of an archive with a whole game (default <code>{game}</code>); fields <code>{file} {item} {ext} {game} {description} {year} {maker} {parent} {system}</code>.</li>
  <li><code>--fresh</code> reads everything again; <code>--threads N</code>; <code>--no-nodump</code>.</li>
  <li><code>scan --list present|missing [--description]</code>: only the list of games, one per line; <code>scan --show complete,partial,absent</code>: which games to detail (default: partial).</li>
  <li><code>rename --to FOLDER [--copy] [--by-dat]</code>: sends the identified files to the folder, copying or moving, with the DAT's name.</li>
</ul>
${cmd("renome-cli rom scan ~/roms --dat system.dat --show partial", "24 files scanned · 20 identified · 4 unknown · 18 complete games · 2 partial · 5 absent · 7 items missing")}
<p>Only <code>rom rename</code> touches the files, and it goes into the History (<code>renome-cli undo</code> undoes it). Stopping with <kbd>Ctrl</kbd>+<kbd>C</kbd> leaves everything consistent.</p>
<h4>update: the new version</h4>
<ul>
  <li><code>renome-cli update check</code>: only looks, and says whether there is a new version and the address of its page. (<code>renome-cli update</code> alone only shows the help.)</li>
  <li><code>renome-cli update install</code>: downloads the new version, checks the project's signature (a file altered on the way is discarded) and installs it, in the AppImage, on Windows and on macOS. With <code>.deb</code> or <code>.rpm</code>, download the package from the version's page; with Flatpak, Flatpak itself updates.</li>
</ul>
<h4>manual: this manual</h4>
<p><code>renome-cli manual</code> shows the index, with each chapter's code; <code>renome-cli manual CODE</code> shows a chapter (the start of the title works too: <code>renome-cli manual number</code>); <code>--all</code> shows the whole manual, which you can read bit by bit: <code>renome-cli manual --all | less</code>. With <code>--json</code>, the output is for a program to read.</p>
${cmd("renome-cli manual", "  start          Getting started\n  files          File list\n  rules          How rules work\n  By kind of file\n    r-book         Book (Open Library, Google Books)\n    r-comic        Comic\n    r-movie        Movie (TMDB)\n    r-music        Music (tags)\n    r-photo        Photo\n    r-subtitle     Subtitle\n    r-series       TV show (TMDB, AniList)\n  Name text\n    r-charAt       Character at position\n    r-convert      Convert characters\n    r-extension    Extension\n    r-insert       Insert\n    r-list         Names from a list\n    r-number       Number\n    r-rearrange    Rearrange parts\n    r-regex        Regular expression\n    r-remove       Remove characters\n    r-removeRange  Remove range\n    r-replace      Replace text\n    r-case         Upper / lower case\n  preview        Preview and conflicts\n  identical      Identical copies\n  apply          Renaming and undoing\n  recipes        Recipes\n  shortcuts      Keyboard shortcuts\n  options        Options\n  cli            Command line\n\nTo read a chapter: renome-cli manual CODE")}
<h4>completions: Tab completes the commands</h4>
<p><code>renome-cli completions SHELL</code> writes the completion script, and you save it where your terminal reads it. Afterwards, <kbd>Tab</kbd> completes commands, options and even rule types. Reopen the terminal after installing.</p>
<table>
  <tr><td>bash</td><td><code>renome-cli completions bash &gt; ~/.local/share/bash-completion/completions/renome-cli</code></td></tr>
  <tr><td>zsh</td><td><code>mkdir -p ~/.zfunc &amp;&amp; renome-cli completions zsh &gt; ~/.zfunc/_renome-cli</code>, and in <code>~/.zshrc</code>: <code>fpath+=(~/.zfunc)</code> and <code>autoload -U compinit &amp;&amp; compinit</code></td></tr>
  <tr><td>fish</td><td><code>renome-cli completions fish &gt; ~/.config/fish/completions/renome-cli.fish</code></td></tr>
  <tr><td>PowerShell</td><td><code>renome-cli completions powershell | Out-File -Append $PROFILE</code></td></tr>
  <tr><td>elvish</td><td><code>renome-cli completions elvish</code> (save it where your elvish reads)</td></tr>
</table>`,
  },
  {
    id: "cli-scripts",
    title: "Command line: scripts and limitations",
    sub: true,
    html: `
<h4>Output for programs: --json</h4>
<p><code>--json</code> writes the result as JSON (the field names are in English and do not change, in any language). <code>preview</code> brings each file (<code>path</code>, <code>newPath</code>, <code>status</code>, <code>problem</code>) and the totals:</p>
${cmd("renome-cli preview . -r case:mode=upper --json", "{\n  \"items\": [\n    {\n      \"isDir\": false,\n      \"manual\": false,\n      \"newPath\": \"/home/ana/Photos/A.txt\",\n      \"path\": \"/home/ana/Photos/a.txt\",\n      \"problem\": null,\n      \"status\": \"ok\",\n      \"tags\": []\n    }\n  ],\n  \"missing\": [],\n  \"notes\": [],\n  \"totals\": {\n    \"changed\": 1,\n    \"conflicts\": 0,\n    \"files\": 1,\n    \"leftFolders\": 0,\n    \"sameThere\": 0\n  },\n  \"trash\": [],\n  \"trashFolders\": []\n}")}
<p>The other commands too: <code>history --json</code> lists the entries (<code>failed</code> above zero is an entry that could not be undone), <code>undo --json</code> says how many came back and which failed, <code>duplicates --json</code> brings the groups.</p>
${cmd("renome-cli history --json", "[\n  {\n    \"id\": \"20261127-101244-097-31544\",\n    \"created\": \"2026-11-27T10:12:44.482911037-03:00\",\n    \"count\": 4,\n    \"undone\": false,\n    \"reverted\": 0,\n    \"failed\": 0,\n    \"extra\": 0,\n    \"tagged\": 0\n  },\n  {\n    \"id\": \"20261127-093015-482-31207\",\n    \"created\": \"2026-11-27T09:30:15.482911037-03:00\",\n    \"count\": 3,\n    \"undone\": false,\n    \"reverted\": 0,\n    \"failed\": 3,\n    \"extra\": 0,\n    \"tagged\": 0\n  }\n]")}
${cmd("renome-cli undo --json", "{\"failed\":[],\"restored\":4}")}
${cmd("renome-cli duplicates . --identical --json", "{\n  \"identical\": [\n    [\n      \"/home/ana/Photos/copy of photo2.jpg\",\n      \"/home/ana/Photos/photo2.jpg\"\n    ]\n  ],\n  \"similar\": [],\n  \"songs\": [],\n  \"works\": []\n}")}
<p>With <code>jq</code> (a terminal program for reading JSON): <code>renome-cli history --json | jq -r '.[0].id'</code> prints the newest entry's ID.</p>
<h4>Exit codes</h4>
<p>The exit code says how it ended; in bash, <code>echo $?</code> shows the last command's (in PowerShell, <code>$LASTEXITCODE</code>).</p>
<table>
  <tr><td><code>0</code></td><td>it worked</td></tr>
  <tr><td><code>1</code></td><td>some file failed (could not be renamed, or could not come back)</td></tr>
  <tr><td><code>2</code></td><td>conflicts were left, or doubtful cases with no choice. What was right got renamed (with <code>--strict</code>, nothing)</td></tr>
  <tr><td><code>3</code></td><td>wrong command, rule, option or value (nothing was done)</td></tr>
  <tr><td><code>130</code></td><td>stopped with <kbd>Ctrl</kbd>+<kbd>C</kbd></td></tr>
</table>
<p>A bash script example: renames and prints the final message only if there was no problem.</p>
<p><code>if renome-cli apply ~/Photos -r 'case:mode=lower' --yes --strict; then echo "all good"; else echo "stopped, code $?"; fi</code></p>
<h4>In scripts and scheduled tasks</h4>
<ul>
  <li>With no terminal to ask, <code>apply</code> requires <code>--yes</code> and, without <code>--choose</code>, doubtful cases are treated as <code>auto</code> (only what is certain).</li>
  <li><code>--color never</code> (or the <code>NO_COLOR</code> variable) removes the colors from what goes to a log file.</li>
  <li>Use <code>--strict</code> when you would rather rename nothing than rename half.</li>
  <li>Keep the entry's ID (<code>history --json</code>) if you want to undo later.</li>
</ul>
<h4>Limitations</h4>
<ul>
  <li>Converting a book to <b>PDF</b> needs the window (it is the window that prints the pages); from the terminal, conversion to PDF says so and the book stays as it is.</li>
  <li>The window and the terminal never rename at the same time: one waits for the other to finish.</li>
  <li>An Option changed from the terminal while the window is open may be undone when the window closes, because it writes the Options it has; change Options with the window closed.</li>
  <li>Choices in the terminal show text, not the covers the window compares.</li>
  <li>On Windows, keys cannot be read or stored over SSH (Windows does not open the Credential Manager to such a session): use a terminal in the desktop session.</li>
  <li>On macOS, over SSH keys can be read but not stored (the keychain refuses): the key goes to the options file, and renome-cli says so. The first time renome-cli reads the keys the window stored, macOS asks for the login password: choose <b>Always Allow</b>.</li>
  <li><code>history show</code> and <code>undo ID</code> need the whole ID, and <code>history clear</code> and <code>duplicates --trash</code> cannot be undone by the program.</li>
</ul>`,
  },
];

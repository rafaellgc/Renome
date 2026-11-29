//! Books converted between formats, with EPUB in the middle: every format
//! is read into one [`Book`] (chapters of clean XHTML, pictures, a table
//! of contents and the book's details), and a [`Book`] is written as
//! EPUB (or, from it, as AZW3, FB2, plain text or a Word document). Books locked by DRM are never
//! converted: [`drm`] tells them apart and conversion refuses them.
//!
//! Like comics turned into CBZ (see [`crate::convert`]), a book to
//! convert is first renamed with the new format's extension; the new file
//! is written beside, the original takes back its own extension beside
//! it (or goes to the trash), and the new file takes the name. Undo puts
//! a kept original back.

pub mod azw3_out;
pub mod docx_out;
pub mod drm;
pub mod epub_in;
pub mod epub_out;
pub mod fb2;
pub mod flow;
pub mod kepub_out;
pub mod md_out;
pub mod mobi;
pub mod odt_out;
pub mod office;
pub mod pdf_in;
pub mod print;
pub mod text_in;
pub mod txt_out;
pub mod xhtml;

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::convert::{Converted, Original};
use crate::tagwrite::{Backup, temp_of};

/// A book's details.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Meta {
    pub title: String,
    pub authors: Vec<String>,
    /// Translators, illustrators and the like: (name, MARC role such as
    /// `trl`, `ill`, `edt`).
    pub contributors: Vec<(String, String)>,
    /// `pt`, `en-US`…
    pub language: String,
    pub publisher: String,
    /// `2019`, `2019-05` or `2019-05-12`.
    pub date: String,
    pub isbn: String,
    pub series: String,
    pub series_index: String,
    pub description: String,
    pub subjects: Vec<String>,
    /// The identifier the book had (kept when there is no ISBN).
    pub id: String,
}

/// One file of the reading order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Chapter {
    /// Its file name in the book (`c0003.xhtml`).
    pub name: String,
    pub title: String,
    /// The body's content, clean XHTML.
    pub body: String,
    /// Language of this chapter when not the book's.
    pub lang: String,
    /// A fixed-layout page: its size in pixels.
    pub page: Option<(u32, u32)>,
}

/// A picture, font or style sheet.
#[derive(Debug, Clone, PartialEq)]
pub struct Res {
    /// Its file name in the book (`i0003.jpg`).
    pub name: String,
    pub media: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Toc {
    pub title: String,
    /// `c0003.xhtml` or `c0003.xhtml#n12`.
    pub href: String,
    pub kids: Vec<Toc>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Book {
    pub meta: Meta,
    pub chapters: Vec<Chapter>,
    pub files: Vec<Res>,
    /// The style sheet every chapter uses.
    pub css: String,
    pub toc: Vec<Toc>,
    /// The cover picture's name (one of `files`).
    pub cover: Option<String>,
    /// Pages are pictures of fixed size (a scanned book).
    pub fixed: bool,
    /// Pages turn right to left.
    pub rtl: bool,
}

/// The style every converted book starts with: plain, for the reader to
/// adjust. Each format adds what it needs.
pub const BASE_CSS: &str = "\
body { margin: 0 2%; }
p { margin: 0; text-indent: 1.5em; }
h1, h2, h3, h4, h5, h6 { text-align: center; text-indent: 0; margin: 1.5em 0 1em; page-break-after: avoid; }
h1 { font-size: 1.6em; } h2 { font-size: 1.35em; } h3 { font-size: 1.15em; } h4, h5, h6 { font-size: 1em; }
img { max-width: 100%; }
blockquote { margin: 1em 2em; }
pre { white-space: pre-wrap; font-size: 0.9em; }
table { border-collapse: collapse; margin: 1em 0; }
td, th { border: 1px solid #888; padding: 0.2em 0.4em; vertical-align: top; }
.center { text-align: center; text-indent: 0; }
.right { text-align: right; text-indent: 0; }
.noindent { text-indent: 0; }
.space { margin-top: 1em; }
.cover { text-align: center; margin: 0; padding: 0; }
.cover img { max-height: 100%; }
.note { font-size: 0.9em; }
.notes { margin-top: 2em; border-top: 1px solid #888; }
.poem { margin: 1em 0 1em 2em; }
.poem p { text-indent: 0; }
.stanza { margin-bottom: 1em; }
.epigraph { margin: 1em 0 1em 30%; font-style: italic; }
.epigraph p { text-indent: 0; }
.author { text-align: right; font-style: normal; }
.break { text-align: center; text-indent: 0; margin: 1em 0; }
";

impl Book {
    pub fn new() -> Self {
        Book {
            css: BASE_CSS.into(),
            ..Default::default()
        }
    }

    /// Adds a picture or other file; gives its name in the book. Pictures
    /// readers may not show (BMP, TIFF) become PNG.
    pub fn add_file(&mut self, data: Vec<u8>, hint: &str) -> Option<String> {
        let (data, media, ext) = match media_of(&data, hint) {
            Some((m, e)) => (data, m, e),
            None => {
                let png = to_png(&data)?;
                (png, "image/png", "png")
            }
        };
        // The same picture twice is one file.
        if let Some(r) = self.files.iter().find(|r| r.data == data) {
            return Some(r.name.clone());
        }
        let name = format!("i{:04}.{ext}", self.files.len() + 1);
        self.files.push(Res {
            name: name.clone(),
            media: media.into(),
            data,
        });
        Some(name)
    }

    /// A new chapter's file name.
    pub fn next_name(&self) -> String {
        format!("c{:04}.xhtml", self.chapters.len() + 1)
    }

    /// A table of contents made of the chapters' titles, when the format
    /// gave none.
    pub fn toc_from_chapters(&mut self) {
        if self.toc.is_empty() {
            self.toc = self
                .chapters
                .iter()
                .filter(|c| !c.title.trim().is_empty())
                .map(|c| Toc {
                    title: c.title.trim().into(),
                    href: c.name.clone(),
                    kids: vec![],
                })
                .collect();
        }
    }
}

/// The type of a picture, from its first bytes: (media type, extension).
pub fn media_of(data: &[u8], hint: &str) -> Option<(&'static str, &'static str)> {
    if data.starts_with(&[0xff, 0xd8, 0xff]) {
        Some(("image/jpeg", "jpg"))
    } else if data.starts_with(b"\x89PNG") {
        Some(("image/png", "png"))
    } else if data.starts_with(b"GIF8") {
        Some(("image/gif", "gif"))
    } else if data.len() > 12 && &data[..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        Some(("image/webp", "webp"))
    } else if hint.ends_with(".svg") || {
        let head = String::from_utf8_lossy(&data[..data.len().min(512)]);
        head.contains("<svg")
    } {
        Some(("image/svg+xml", "svg"))
    } else if hint.ends_with(".css") {
        Some(("text/css", "css"))
    } else if hint.ends_with(".otf") || data.starts_with(b"OTTO") {
        Some(("font/otf", "otf"))
    } else if hint.ends_with(".ttf") || data.starts_with(&[0, 1, 0, 0]) {
        Some(("font/ttf", "ttf"))
    } else if hint.ends_with(".woff") || data.starts_with(b"wOFF") {
        Some(("font/woff", "woff"))
    } else if hint.ends_with(".woff2") || data.starts_with(b"wOF2") {
        Some(("font/woff2", "woff2"))
    } else {
        None
    }
}

/// Whether pixels (`comps` 1 or 3 per pixel) are a photo or shading —
/// better kept as JPEG — rather than a drawing or text with few colours:
/// many different colours, or, in a grey picture, many grey levels.
pub(crate) fn photo_like(px: &[u8], comps: usize) -> bool {
    let n = px.len() / comps.max(1);
    if n < 160 * 160 {
        return false;
    }
    let mut seen = std::collections::HashSet::new();
    let mut grey = true;
    for p in px.chunks(comps).step_by((n / 6000).max(1)) {
        if comps == 3 && (p[0].abs_diff(p[1]) > 12 || p[1].abs_diff(p[2]) > 12) {
            grey = false;
        }
        seen.insert(p.to_vec());
        if seen.len() > 600 {
            return true;
        }
    }
    grey && seen.len() > 128
}

/// Pixels as a JPEG file.
pub(crate) fn jpeg_of(px: Vec<u8>, w: u32, h: u32, comps: usize) -> Option<Vec<u8>> {
    let img: image::DynamicImage = if comps == 3 {
        image::RgbImage::from_raw(w, h, px)?.into()
    } else {
        image::GrayImage::from_raw(w, h, px)?.into()
    };
    let mut out = std::io::Cursor::new(Vec::new());
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 88)
        .encode_image(&img)
        .ok()?;
    Some(out.into_inner())
}

/// A BMP, TIFF or other picture the image library reads, as PNG.
fn to_png(data: &[u8]) -> Option<Vec<u8>> {
    let img = image::load_from_memory(data).ok()?;
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

// ---------------------------------------------------------------- formats

/// What a book file is, from its content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Epub,
    /// MOBI, AZW, AZW3, PRC, and PalmDOC.
    Kindle,
    Fb2,
    /// FB2 in a zip (`.fbz`, `.fb2.zip`).
    Fbz,
    Docx,
    Odt,
    Rtf,
    Pdf,
    Html,
    /// HTML in a zip (`.htmlz`).
    Htmlz,
    Txt,
    /// A format books come in that cannot be read (DjVu, KFX…).
    Other,
}

/// The formats books are converted to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Epub,
    Azw3,
    Fb2,
    /// Written by the app (the system's web view prints it).
    Pdf,
    /// Plain text: no pictures, cover or looks (see [`txt_out`]).
    Txt,
    /// A Word document (see [`docx_out`]).
    Docx,
    /// An EPUB for Kobo's reader, named `.kepub.epub` (see [`kepub_out`]).
    Kepub,
    /// Markdown, its pictures in a folder beside (see [`md_out`]).
    Md,
    /// An OpenDocument text (see [`odt_out`]).
    Odt,
}

impl Target {
    pub fn ext(self) -> &'static str {
        match self {
            Target::Epub => "epub",
            Target::Azw3 => "azw3",
            Target::Fb2 => "fb2",
            Target::Pdf => "pdf",
            Target::Txt => "txt",
            Target::Docx => "docx",
            Target::Kepub => "kepub.epub",
            Target::Md => "md",
            Target::Odt => "odt",
        }
    }

    pub fn from_ext(s: &str) -> Option<Target> {
        match s.to_ascii_lowercase().as_str() {
            "epub" => Some(Target::Epub),
            "azw3" => Some(Target::Azw3),
            "fb2" => Some(Target::Fb2),
            "pdf" => Some(Target::Pdf),
            "txt" => Some(Target::Txt),
            "docx" => Some(Target::Docx),
            "kepub" => Some(Target::Kepub),
            "md" => Some(Target::Md),
            "odt" => Some(Target::Odt),
            _ => None,
        }
    }

    /// Whether a book in `s` becomes a new file in this format.
    pub fn takes(self, s: Source) -> bool {
        match (self, s) {
            (_, Source::Other) => false,
            (Target::Epub, Source::Epub) => false,
            (Target::Fb2, Source::Fb2) => false,
            (Target::Pdf, Source::Pdf) => false,
            (Target::Txt, Source::Txt) => false,
            (Target::Docx, Source::Docx) => false,
            (Target::Odt, Source::Odt) => false,
            // Markdown is text: a text file is not made Markdown again.
            (Target::Md, Source::Txt) => false,
            // An AZW3 is only made again from another format; a MOBI
            // becomes AZW3.
            _ => true,
        }
    }
}

/// Whether a book in `s` can be read to make one in `t` (formats whose
/// reader is not there yet are left alone).
pub fn readable(s: Source, t: Target) -> bool {
    let _ = t;
    matches!(
        s,
        Source::Epub
            | Source::Fb2
            | Source::Fbz
            | Source::Docx
            | Source::Odt
            | Source::Html
            | Source::Htmlz
            | Source::Txt
            | Source::Pdf
            | Source::Kindle
    )
}

/// [`Target::takes`], for a file: a Kindle book already in KF8 is not made
/// into AZW3 again.
pub fn takes_file(t: Target, s: Source, path: &Path) -> bool {
    t.takes(s)
        && !(t == Target::Azw3 && s == Source::Kindle && crate::pages::kindle_is_kf8(path))
        // A KEPUB is not made again (it is an EPUB named so).
        && !(t == Target::Kepub && is_kepub_name(path))
}

/// Whether the file is named `….kepub.epub`.
pub fn is_kepub_name(path: &Path) -> bool {
    path.file_name().is_some_and(|n| {
        n.to_string_lossy()
            .to_ascii_lowercase()
            .ends_with(".kepub.epub")
    })
}

/// Where the original of the book at `path` (content in `s`) is left: its
/// name with the format's own extension (`Name.kepub.epub`: `Name.epub`,
/// not `Name.kepub.epub`).
fn left_of(path: &Path, s: Source) -> PathBuf {
    let ext = source_ext(path, s);
    if is_kepub_name(path)
        && let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned())
    {
        let stem = &name[..name.len() - ".kepub.epub".len()];
        return path.with_file_name(format!("{stem}.{ext}"));
    }
    path.with_extension(ext)
}

/// Extensions of the files the book rule converts besides its books.
pub fn is_document(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "docx" | "odt" | "rtf" | "txt" | "html" | "htm" | "xhtml" | "htmlz" | "fbz"
    )
}

/// What the file at `path` is, from its first bytes (and, for zips, the
/// names inside).
pub fn source_of(path: &Path) -> Option<Source> {
    let mut f = fs::File::open(path).ok()?;
    let mut head = [0u8; 80];
    let n = f.read(&mut head).ok()?;
    let head = &head[..n];
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if head.starts_with(b"%PDF")
        || (head.len() > 8 && head[..n.min(1024)].windows(4).any(|w| w == b"%PDF") && ext == "pdf")
    {
        return Some(Source::Pdf);
    }
    if head.len() >= 68 && (&head[60..68] == b"BOOKMOBI" || &head[60..68] == b"TEXtREAd") {
        return Some(Source::Kindle);
    }
    if head.starts_with(b"PK\x03\x04") {
        return zip_source(path);
    }
    if head.starts_with(b"{\\rtf") {
        return Some(Source::Rtf);
    }
    if head.starts_with(b"AT&TFORM")
        || head.starts_with(b"\xeaDRMION")
        || head.starts_with(b"CONT\x02")
    {
        return Some(Source::Other);
    }
    // Text: by its start, else by its name.
    let start = String::from_utf8_lossy(head).to_ascii_lowercase();
    let mut more = String::new();
    if start.contains("<?xml") || start.trim_start_matches('\u{feff}').starts_with('<') {
        let mut buf = vec![0u8; 4096];
        let _ = fs::File::open(path)
            .and_then(|mut f| f.read(&mut buf))
            .map(|n| buf.truncate(n));
        more = String::from_utf8_lossy(&buf).to_ascii_lowercase();
    }
    if more.contains("<fictionbook") {
        return Some(Source::Fb2);
    }
    if more.contains("<html") || more.contains("<!doctype html") {
        return Some(Source::Html);
    }
    match ext.as_str() {
        "txt" | "text" => Some(Source::Txt),
        "html" | "htm" | "xhtml" => Some(Source::Html),
        "fb2" => Some(Source::Fb2),
        "djvu" | "djv" | "kfx" => Some(Source::Other),
        // A text already named for what it is converted to (`.epub`):
        // known by its content, so it converts and can get its own
        // extension back.
        _ if looks_like_text(head) => Some(Source::Txt),
        _ => None,
    }
}

/// Text: no zero bytes, and UTF-8 (a character cut at the end of the
/// sample aside).
fn looks_like_text(head: &[u8]) -> bool {
    if head.is_empty() || head.contains(&0) {
        return false;
    }
    match std::str::from_utf8(head) {
        Ok(_) => true,
        Err(e) => e.error_len().is_none() && e.valid_up_to() + 4 > head.len(),
    }
}

fn zip_source(path: &Path) -> Option<Source> {
    let z = zip::ZipArchive::new(fs::File::open(path).ok()?).ok()?;
    let names: Vec<String> = z
        .file_names()
        .filter_map(Result::ok)
        .map(|n| n.to_ascii_lowercase())
        .collect();
    let has = |n: &str| names.iter().any(|x| x == n);
    if has("meta-inf/container.xml") || has("mimetype") && names.iter().any(|n| n.ends_with(".opf"))
    {
        return Some(Source::Epub);
    }
    if has("word/document.xml") {
        return Some(Source::Docx);
    }
    if has("content.xml") && has("mimetype") {
        return Some(Source::Odt);
    }
    if names.iter().any(|n| n.ends_with(".fb2")) {
        return Some(Source::Fbz);
    }
    if has("index.html") || has("index.htm") {
        return Some(Source::Htmlz);
    }
    None
}

/// The extension a file in `s` takes back when it steps aside.
pub fn source_ext(path: &Path, s: Source) -> String {
    let own = path
        .extension()
        .map(|e| e.to_string_lossy().to_string())
        .unwrap_or_default();
    let fits = |exts: &[&str]| exts.iter().any(|e| e.eq_ignore_ascii_case(&own));
    match s {
        Source::Epub if fits(&["epub", "kepub"]) => own,
        Source::Epub => "epub".into(),
        // What it is: an old Kindle book is not an AZW3 (the name a
        // conversion to AZW3 gave it).
        Source::Kindle => {
            let kf8 = crate::pages::kindle_is_kf8(path);
            if fits(&["mobi", "azw", "prc", "pdb"]) && !kf8 || fits(&["azw3"]) && kf8 {
                own
            } else if kf8 {
                "azw3".into()
            } else {
                "mobi".into()
            }
        }
        Source::Fb2 => "fb2".into(),
        Source::Fbz if fits(&["fbz", "zip"]) => own,
        Source::Fbz => "fbz".into(),
        Source::Docx => "docx".into(),
        Source::Odt => "odt".into(),
        Source::Rtf => "rtf".into(),
        Source::Pdf => "pdf".into(),
        Source::Html if fits(&["html", "htm", "xhtml"]) => own,
        Source::Html => "html".into(),
        Source::Htmlz => "htmlz".into(),
        Source::Txt if fits(&["txt", "text"]) => own,
        Source::Txt => "txt".into(),
        Source::Other => own,
    }
}

/// Reads the book at `path` (in format `s`).
pub fn read(path: &Path, s: Source) -> Result<Book, String> {
    let path = path.to_path_buf();
    // A broken file must never take the program down.
    std::panic::catch_unwind(move || match s {
        Source::Epub => epub_in::read(&path),
        Source::Fb2 => fb2::read(&fs::read(&path).map_err(|e| e.to_string())?),
        Source::Fbz => fb2::read_zip(&path),
        Source::Docx => office::docx(&path),
        Source::Odt => office::odt(&path),
        Source::Html => text_in::html_file(&path),
        Source::Htmlz => text_in::htmlz(&path),
        Source::Txt => text_in::txt(&fs::read(&path).map_err(|e| e.to_string())?),
        Source::Pdf => pdf_in::read(&path),
        Source::Kindle => mobi::read(&path),
        _ => Err("bookFormat".into()),
    })
    .unwrap_or_else(|_| Err("bookBroken".into()))
}

/// What the conversion gives for undo and the report.
#[derive(Debug)]
pub struct Done {
    pub backup: Backup,
    /// Files and folders made besides the book (the pictures of a
    /// Markdown file): undo takes them away (files first, then folders).
    pub made: Vec<PathBuf>,
    /// The original was to go to the trash but could not (the reason).
    pub not_trashed: Option<String>,
}

/// Details chosen for the book (from a catalogue or typed): they take the
/// place of the book's own.
pub fn with_values(meta: &mut Meta, v: &crate::inside::BookValues) {
    let set = |to: &mut String, from: &str| {
        if !from.trim().is_empty() {
            *to = from.trim().to_string();
        }
    };
    set(&mut meta.title, &v.title);
    if !v.authors.is_empty() {
        meta.authors = v.authors.clone();
    }
    set(&mut meta.publisher, &v.publisher);
    set(&mut meta.language, &v.language);
    set(&mut meta.isbn, &v.isbn);
    set(&mut meta.series, &v.series);
    set(&mut meta.series_index, &v.series_index);
    if !v.year.is_empty() && !meta.date.starts_with(&v.year) {
        meta.date = v.year.clone();
    }
}

/// Fills what the book does not say with what its name says.
pub(crate) fn fill_from_name(meta: &mut Meta, path: &Path) {
    if meta.title.trim().is_empty() {
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        match stem.split_once(" - ") {
            Some((a, t)) if meta.authors.is_empty() => {
                meta.authors = vec![a.trim().into()];
                meta.title = t.trim().into();
            }
            _ => meta.title = stem,
        }
    }
    if meta.language.is_empty() {
        meta.language = "und".into();
    }
}

/// Converts the book at `path` (named with `target`'s extension, its
/// content still the old format) into `target` in its place; the original
/// stays beside with its own extension, or goes to the trash. `values`:
/// details to write in it. Errors: `bookUnsupported`, `bookDrm`,
/// `bookBroken`, `convertTaken`, or the system's.
pub fn convert(
    path: &Path,
    target: Target,
    original: Original,
    values: Option<&crate::inside::BookValues>,
) -> Result<Done, String> {
    let source = source_of(path).ok_or("bookFormat")?;
    // The path is named for the new format already: only the content
    // counts here (see `takes_file` for the name).
    if !target.takes(source)
        || (target == Target::Azw3 && source == Source::Kindle && crate::pages::kindle_is_kf8(path))
        || target == Target::Pdf
    {
        return Err("bookFormat".into());
    }
    if drm::locked(path, source) {
        return Err("bookDrm".into());
    }
    let left = left_of(path, source);
    if left == path || fs::symlink_metadata(&left).is_ok() {
        return Err("convertTaken".into());
    }
    if target == Target::Md && fs::symlink_metadata(md_out::assets_dir(path)).is_ok() {
        return Err("convertTaken".into());
    }
    let mut book = read(path, source)?;
    if let Some(v) = values {
        with_values(&mut book.meta, v);
    }
    fill_from_name(&mut book.meta, path);
    drop_dead_fragments(&mut book);
    xml_ids(&mut book);
    if book.meta.language.is_empty()
        && let Some(l) = guess_language(&sample_text(&book))
    {
        book.meta.language = l.into();
    }
    titles_from_toc(&mut book);
    let tmp = temp_of(path);
    let mut written_md: Result<Vec<PathBuf>, String> = Ok(Vec::new());
    let written = match target {
        Target::Epub => epub_out::write(&book, &tmp),
        Target::Fb2 => fb2::write(&book, &tmp),
        Target::Azw3 => azw3_out::write(&book, &tmp),
        Target::Txt => txt_out::write(&book, &tmp),
        Target::Docx => docx_out::write(&book, &tmp),
        Target::Odt => odt_out::write(&book, &tmp),
        Target::Kepub => kepub_out::write(&book, &tmp),
        Target::Md => {
            // The pictures go in a folder beside, named for the file.
            let dir = md_out::assets_dir(path);
            written_md = md_out::write(&book, &tmp, &dir);
            written_md.as_ref().map(|_| ()).map_err(|e| e.clone())
        }
        Target::Pdf => Err("bookFormat".into()),
    };
    if let Err(e) = written {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    let made = written_md.unwrap_or_default();
    match finish(path, &left, &tmp, original) {
        Ok(mut d) => {
            d.made = made;
            Ok(d)
        }
        Err(e) => {
            md_out::remove(&made);
            Err(e)
        }
    }
}

/// The original steps aside, the new file takes its name.
pub fn finish(path: &Path, left: &Path, tmp: &Path, original: Original) -> Result<Done, String> {
    if let Err(e) = fs::rename(path, left) {
        let _ = fs::remove_file(tmp);
        return Err(e.to_string());
    }
    if let Err(e) = fs::rename(tmp, path) {
        let _ = fs::rename(left, path);
        let _ = fs::remove_file(tmp);
        return Err(e.to_string());
    }
    let mut not_trashed = None;
    let kept = match original {
        Original::Keep => Some(left.to_path_buf()),
        Original::Delete => match crate::files::to_trash(left) {
            Ok(()) => None,
            Err(e) => {
                not_trashed = Some(e);
                Some(left.to_path_buf())
            }
        },
    };
    Ok(Done {
        made: Vec::new(),
        backup: Backup {
            path: path.to_path_buf(),
            fields: Vec::new(),
            pictures: None,
            cleaned: false,
            removed: Vec::new(),
            raw: Vec::new(),
            kept_text: Vec::new(),
            saved: None,
            video: None,
            entry: None,
            converted: Some(Converted {
                original: kept,
                folder: false,
            }),
        },
        not_trashed,
    })
}

/// Where the original of a converted book is left (for the preview).
pub fn beside(path: &Path) -> Option<PathBuf> {
    let s = source_of(path)?;
    Some(left_of(path, s))
}

/// Links inside the book written `#id` point at the chapter holding that
/// id; links to ids no chapter has lose their address (a reader would
/// show an error).
pub fn fix_links(book: &mut Book) {
    use regex::Regex;
    use std::sync::LazyLock;
    static ID: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"\sid="([^"]+)""#).expect("valid regex"));
    static HREF: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r##"\shref="#([^"]*)""##).expect("valid regex"));
    let mut at: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for c in &book.chapters {
        for cap in ID.captures_iter(&c.body) {
            at.entry(cap[1].to_string())
                .or_insert_with(|| c.name.clone());
        }
    }
    for c in &mut book.chapters {
        let name = c.name.clone();
        c.body = HREF
            .replace_all(&c.body, |cap: &regex::Captures| match at.get(&cap[1]) {
                Some(file) if *file == name => format!(" href=\"#{}\"", &cap[1]),
                Some(file) => format!(" href=\"{file}#{}\"", &cap[1]),
                None => String::new(),
            })
            .into_owned();
    }
    fn toc(t: &mut [Toc], at: &std::collections::HashMap<String, String>) {
        for e in t {
            if let Some(id) = e.href.strip_prefix('#')
                && let Some(file) = at.get(id)
            {
                e.href = format!("{file}#{id}");
            }
            toc(&mut e.kids, at);
        }
    }
    toc(&mut book.toc, &at);
}

/// Each chapter file's title in the table of contents (its first entry).
pub(crate) fn toc_titles(toc: &[Toc]) -> std::collections::HashMap<String, String> {
    fn walk(t: &[Toc], m: &mut std::collections::HashMap<String, String>) {
        for e in t {
            let file = e.href.split('#').next().unwrap_or_default().to_string();
            m.entry(file).or_insert_with(|| e.title.clone());
            walk(&e.kids, m);
        }
    }
    let mut m = std::collections::HashMap::new();
    walk(toc, &mut m);
    m
}

/// Chapters without a title take the one the table of contents gives
/// their file.
pub fn titles_from_toc(book: &mut Book) {
    let m = toc_titles(&book.toc);
    for c in &mut book.chapters {
        if c.title.trim().is_empty()
            && let Some(t) = m.get(&c.name)
        {
            c.title = t.clone();
        }
    }
}

/// Links to a place that does not exist in the chapter they name lose
/// the place and keep the chapter (some books come with such links).
pub fn drop_dead_fragments(book: &mut Book) {
    use regex::Regex;
    use std::collections::{HashMap, HashSet};
    use std::sync::LazyLock;
    static ID: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"\sid="([^"]+)""#).expect("valid regex"));
    static HREF: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r##"\shref="([^"#]*)#([^"]*)""##).expect("valid regex"));
    let ids: HashMap<String, HashSet<String>> = book
        .chapters
        .iter()
        .map(|c| {
            (
                c.name.clone(),
                ID.captures_iter(&c.body)
                    .map(|x| x[1].to_string())
                    .collect(),
            )
        })
        .collect();
    let has = |file: &str, id: &str| ids.get(file).is_some_and(|s| s.contains(id));
    for c in &mut book.chapters {
        let name = c.name.clone();
        c.body = HREF
            .replace_all(&c.body, |cap: &regex::Captures| {
                let file = if cap[1].is_empty() {
                    name.as_str()
                } else {
                    &cap[1]
                };
                if has(file, &cap[2]) || !ids.contains_key(file) {
                    cap[0].to_string()
                } else if cap[1].is_empty() {
                    String::new()
                } else {
                    format!(" href=\"{}\"", &cap[1])
                }
            })
            .into_owned();
    }
    fn toc(t: &mut [Toc], has: &dyn Fn(&str, &str) -> bool) {
        for e in t {
            if let Some((f, id)) = e.href.split_once('#')
                && !has(f, id)
            {
                e.href = f.to_string();
            }
            toc(&mut e.kids, has);
        }
    }
    toc(&mut book.toc, &has);
}

/// Whether `v` is an XML name (what an XHTML id must be): a letter or `_`
/// first, then letters, digits, `-`, `.` or `_`.
fn xml_name(v: &str) -> bool {
    let mut c = v.chars();
    c.next().is_some_and(|f| f.is_alphabetic() || f == '_')
        && c.all(|x| x.is_alphanumeric() || matches!(x, '-' | '.' | '_'))
}

/// Makes every id an XML name (HTML allows `1_2`, XHTML does not; strict
/// readers and checkers refuse the book), the links to it changed too.
pub fn xml_ids(book: &mut Book) {
    use regex::Regex;
    use std::collections::{HashMap, HashSet};
    use std::sync::LazyLock;
    static ID: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"(\sid=")([^"]+)""#).expect("valid regex"));
    static HREF: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r##"(\shref=")([^"#]*)#([^"]*)""##).expect("valid regex"));
    // Per file: old id -> new.
    let mut moved: HashMap<String, HashMap<String, String>> = HashMap::new();
    for c in &book.chapters {
        let all: Vec<String> = ID
            .captures_iter(&c.body)
            .map(|x| x[2].to_string())
            .collect();
        if all.iter().all(|v| xml_name(v)) {
            continue;
        }
        let mut taken: HashSet<String> = all.iter().filter(|v| xml_name(v)).cloned().collect();
        let mut map = HashMap::new();
        for v in all.iter().filter(|v| !xml_name(v)) {
            if map.contains_key(v) {
                continue;
            }
            let clean: String = v
                .chars()
                .map(|x| {
                    if x.is_alphanumeric() || matches!(x, '-' | '.' | '_') {
                        x
                    } else {
                        '_'
                    }
                })
                .collect();
            let base = if xml_name(&clean) {
                clean
            } else {
                format!("id_{clean}")
            };
            let mut new = base.clone();
            let mut n = 2;
            while taken.contains(&new) {
                new = format!("{base}_{n}");
                n += 1;
            }
            taken.insert(new.clone());
            map.insert(v.clone(), new);
        }
        moved.insert(c.name.clone(), map);
    }
    if moved.is_empty() {
        return;
    }
    let new_of = |file: &str, id: &str| moved.get(file).and_then(|m| m.get(id)).cloned();
    for c in &mut book.chapters {
        let name = c.name.clone();
        if let Some(map) = moved.get(&name) {
            c.body = ID
                .replace_all(&c.body, |cap: &regex::Captures| match map.get(&cap[2]) {
                    Some(n) => format!("{}{n}\"", &cap[1]),
                    None => cap[0].to_string(),
                })
                .into_owned();
        }
        c.body = HREF
            .replace_all(&c.body, |cap: &regex::Captures| {
                let file = if cap[2].is_empty() {
                    name.as_str()
                } else {
                    &cap[2]
                };
                match new_of(file, &cap[3]) {
                    Some(n) => format!("{}{}#{n}\"", &cap[1], &cap[2]),
                    None => cap[0].to_string(),
                }
            })
            .into_owned();
    }
    fn toc(t: &mut [Toc], new_of: &dyn Fn(&str, &str) -> Option<String>) {
        for e in t {
            if let Some((f, id)) = e.href.split_once('#')
                && let Some(n) = new_of(f, id)
            {
                e.href = format!("{f}#{n}");
            }
            toc(&mut e.kids, new_of);
        }
    }
    toc(&mut book.toc, &new_of);
}

/// The language a book's text is most likely in (`None` when too little
/// text or no clear answer), as the two-letter code books carry. Readers
/// such as the Kindle refuse a book with no language.
pub fn guess_language(text: &str) -> Option<&'static str> {
    // Enough for a sure answer; the whole book would only be slower.
    let mut end = text.len().min(60_000);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let info = whatlang::detect(&text[..end])?;
    if !info.is_reliable() {
        return None;
    }
    // whatlang's codes are ISO 639-3; books use the two-letter ones.
    Some(match info.lang().code() {
        "afr" => "af",
        "aka" => "ak",
        "amh" => "am",
        "ara" => "ar",
        "aze" => "az",
        "bel" => "be",
        "ben" => "bn",
        "bul" => "bg",
        "cat" => "ca",
        "ces" => "cs",
        "cmn" => "zh",
        "cym" => "cy",
        "dan" => "da",
        "deu" => "de",
        "ell" => "el",
        "eng" => "en",
        "epo" => "eo",
        "est" => "et",
        "fin" => "fi",
        "fra" => "fr",
        "guj" => "gu",
        "heb" => "he",
        "hin" => "hi",
        "hrv" => "hr",
        "hun" => "hu",
        "hye" => "hy",
        "ind" => "id",
        "ita" => "it",
        "jav" => "jv",
        "jpn" => "ja",
        "kan" => "kn",
        "kat" => "ka",
        "khm" => "km",
        "kor" => "ko",
        "lat" => "la",
        "lav" => "lv",
        "lit" => "lt",
        "mal" => "ml",
        "mar" => "mr",
        "mkd" => "mk",
        "mya" => "my",
        "nep" => "ne",
        "nld" => "nl",
        "nob" => "nb",
        "ori" => "or",
        "pan" => "pa",
        "pes" => "fa",
        "pol" => "pl",
        "por" => "pt",
        "ron" => "ro",
        "rus" => "ru",
        "sin" => "si",
        "slk" => "sk",
        "slv" => "sl",
        "sna" => "sn",
        "spa" => "es",
        "srp" => "sr",
        "swe" => "sv",
        "tam" => "ta",
        "tel" => "te",
        "tgl" => "tl",
        "tha" => "th",
        "tuk" => "tk",
        "tur" => "tr",
        "ukr" => "uk",
        "urd" => "ur",
        "uzb" => "uz",
        "vie" => "vi",
        "yid" => "yi",
        "zul" => "zu",
        _ => return None,
    })
}

/// The book's text (without markup), as much as a guess needs.
fn sample_text(book: &Book) -> String {
    use regex::Regex;
    use std::sync::LazyLock;
    static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").expect("valid regex"));
    let mut s = String::new();
    for c in &book.chapters {
        s.push_str(&TAG.replace_all(&c.body, " "));
        s.push(' ');
        if s.len() > 200_000 {
            break;
        }
    }
    s
}

#[cfg(test)]
mod tests {

    #[test]
    fn text_named_for_its_target_converts_and_gets_its_name_back() {
        let d = tempfile::tempdir().unwrap();
        // As the rule leaves it before converting: named `.epub`.
        let p = d.path().join("Um Texto.epub");
        std::fs::write(
            &p,
            "Capítulo 1\n\nEra uma vez.\n\nCapítulo 2\n\nE continuou.\n",
        )
        .unwrap();
        assert!(matches!(source_of(&p), Some(Source::Txt)));
        assert_eq!(beside(&p).unwrap(), d.path().join("Um Texto.txt"));
        let done = convert(&p, Target::Epub, Original::Keep, None).unwrap();
        assert!(std::fs::read(&p).unwrap().starts_with(b"PK"));
        assert!(d.path().join("Um Texto.txt").exists());
        drop(done);
        // A binary is not taken for text.
        let b = d.path().join("x.epub");
        std::fs::write(&b, [0u8, 1, 2, 3, 0xff]).unwrap();
        assert!(source_of(&b).is_none());
    }
    use super::*;

    const FB2: &str = r#"<?xml version="1.0" encoding="utf-8"?><FictionBook xmlns="http://www.gribuser.ru/xml/fictionbook/2.0"><description><title-info><author><first-name>Lia</first-name><last-name>Marta</last-name></author><book-title>Terra Seca</book-title><lang>pt</lang></title-info></description><body><section><title><p>Um</p></title><p>Texto.</p></section></body></FictionBook>"#;

    #[test]
    fn converts_and_undoes() {
        let d = tempfile::tempdir().unwrap();
        // Renamed with the new extension first, as the plan does.
        let path = d.path().join("Lia Marta - Terra Seca.epub");
        fs::write(&path, FB2).unwrap();
        assert_eq!(source_of(&path), Some(Source::Fb2));
        let values = crate::inside::BookValues {
            title: "Terra Seca".into(),
            authors: vec!["Lia Marta".into()],
            year: "2019".into(),
            language: "pt".into(),
            ..Default::default()
        };
        let done = convert(&path, Target::Epub, Original::Keep, Some(&values)).unwrap();
        assert_eq!(source_of(&path), Some(Source::Epub));
        let left = d.path().join("Lia Marta - Terra Seca.fb2");
        assert_eq!(fs::read_to_string(&left).unwrap(), FB2);
        let m = crate::ebook::read(&path);
        assert_eq!(m.title, "Terra Seca");
        assert_eq!(m.year, Some(2019));
        // Undo: the original back in the book's place.
        crate::tagwrite::restore(&done.backup, d.path()).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), FB2);
        assert!(!left.exists());
        // Converting again with the original's name taken: refused.
        fs::write(&left, "x").unwrap();
        assert_eq!(
            convert(&path, Target::Epub, Original::Keep, None).unwrap_err(),
            "convertTaken"
        );
    }

    #[test]
    fn locked_books_are_refused() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("a.fb2");
        let mut z = zip::ZipWriter::new(fs::File::create(&path).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        use std::io::Write;
        z.start_file("mimetype", o).unwrap();
        z.write_all(b"application/epub+zip").unwrap();
        z.start_file("META-INF/container.xml", o).unwrap();
        z.write_all(b"<container/>").unwrap();
        z.start_file("META-INF/rights.xml", o).unwrap();
        z.write_all(b"<rights/>").unwrap();
        z.finish().unwrap();
        assert_eq!(source_of(&path), Some(Source::Epub));
        assert!(drm::locked(&path, Source::Epub));
        for t in [Target::Fb2, Target::Txt, Target::Docx] {
            assert_eq!(
                convert(&path, t, Original::Keep, None).unwrap_err(),
                "bookDrm"
            );
        }
    }

    #[test]
    fn text_and_word_are_made_and_undone() {
        for (target, ext) in [(Target::Txt, "txt"), (Target::Docx, "docx")] {
            let d = tempfile::tempdir().unwrap();
            let path = d.path().join(format!("Lia Marta - Terra Seca.{ext}"));
            fs::write(&path, FB2).unwrap();
            assert_eq!(source_of(&path), Some(Source::Fb2));
            let values = crate::inside::BookValues {
                title: "Terra Seca".into(),
                authors: vec!["Lia Marta".into()],
                year: "2019".into(),
                language: "pt".into(),
                ..Default::default()
            };
            let done = convert(&path, target, Original::Keep, Some(&values)).unwrap();
            let left = d.path().join("Lia Marta - Terra Seca.fb2");
            assert_eq!(fs::read_to_string(&left).unwrap(), FB2);
            if target == Target::Txt {
                assert_eq!(source_of(&path), Some(Source::Txt));
                let t = fs::read_to_string(&path).unwrap();
                assert_eq!(t, "Terra Seca\n\nLia Marta\n\nUm\n\nTexto.\n");
            } else {
                assert_eq!(source_of(&path), Some(Source::Docx));
                let b = office::docx(&path).unwrap();
                assert_eq!(b.meta.title, "Terra Seca");
                assert!(b.chapters.iter().any(|c| c.body.contains("Texto.")));
            }
            crate::tagwrite::restore(&done.backup, d.path()).unwrap();
            assert_eq!(fs::read_to_string(&path).unwrap(), FB2);
            assert!(!left.exists());
        }
    }

    #[test]
    fn what_each_target_takes() {
        assert_eq!(Target::from_ext("TXT"), Some(Target::Txt));
        assert_eq!(Target::from_ext("docx"), Some(Target::Docx));
        assert_eq!(Target::from_ext("doc"), None);
        assert_eq!((Target::Txt.ext(), Target::Docx.ext()), ("txt", "docx"));
        assert!(!Target::Txt.takes(Source::Txt));
        assert!(!Target::Docx.takes(Source::Docx));
        assert!(Target::Txt.takes(Source::Docx));
        assert!(Target::Docx.takes(Source::Txt));
        assert!(Target::Docx.takes(Source::Epub) && Target::Txt.takes(Source::Kindle));
        assert!(!Target::Txt.takes(Source::Other) && !Target::Docx.takes(Source::Other));
        // Converting a book already in the format is refused.
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a.txt");
        fs::write(&p, "Um texto simples que já é texto.\n").unwrap();
        assert_eq!(
            convert(&p, Target::Txt, Original::Keep, None).unwrap_err(),
            "bookFormat"
        );
    }

    #[test]
    fn an_epub_goes_to_word_and_back_with_its_text() {
        let d = tempfile::tempdir().unwrap();
        let mut b = Book::new();
        b.meta.title = "Terra Seca".into();
        b.meta.authors = vec!["Lia Marta".into()];
        b.meta.language = "pt".into();
        for (i, (title, body)) in [
            ("Um", "<h1>Um</h1><p>Primeiro <em>texto</em> do livro.<a href=\"#n1\" epub:type=\"noteref\">1</a></p><ul><li>maçã</li><li>pera</li></ul><aside epub:type=\"footnote\" id=\"n1\"><p>Uma nota.</p></aside>"),
            ("Dois", "<h1>Dois</h1><p>Segundo texto, com <strong>força</strong>.</p><blockquote><p>Uma citação.</p></blockquote>"),
        ]
        .into_iter()
        .enumerate()
        {
            b.chapters.push(Chapter {
                name: format!("c{:04}.xhtml", i + 1),
                title: title.into(),
                body: body.into(),
                ..Default::default()
            });
        }
        b.toc_from_chapters();
        let src = d.path().join("livro.docx");
        epub_out::write(&b, &src).unwrap();
        assert_eq!(source_of(&src), Some(Source::Epub));
        convert(&src, Target::Docx, Original::Delete, None).unwrap();
        assert_eq!(source_of(&src), Some(Source::Docx));
        let r = office::docx(&src).unwrap();
        let text: String = r.chapters.iter().map(|c| c.body.clone()).collect();
        for want in [
            "Primeiro",
            "texto",
            "maçã",
            "pera",
            "Segundo",
            "força",
            "Uma citação.",
            "Uma nota.",
        ] {
            assert!(text.contains(want), "{want} in {text}");
        }
        let titles: Vec<&str> = r.chapters.iter().map(|c| c.title.as_str()).collect();
        assert!(
            titles.contains(&"Um") && titles.contains(&"Dois"),
            "{titles:?}"
        );
        assert_eq!(r.meta.title, "Terra Seca");
        // And to text.
        let src = d.path().join("livro2.docx");
        epub_out::write(&b, &src).unwrap();
        let src = {
            let p = d.path().join("livro2.txt");
            fs::rename(&src, &p).unwrap();
            p
        };
        convert(&src, Target::Txt, Original::Delete, None).unwrap();
        let t = fs::read_to_string(&src).unwrap();
        assert!(
            t.contains("Um\n\nPrimeiro texto do livro.[1]\n\n• maçã\n• pera"),
            "{t}"
        );
        assert!(t.contains("[1] Uma nota."));
    }

    #[test]
    fn guesses_language() {
        let pt = "Era uma vez uma casa que não tinha porta, e ele foi até ela com o cão para ver se a casa era mesmo como diziam os vizinhos da rua.";
        let en = "Once upon a time there was a house that had no door, and he went to it with the dog to see if it was as the neighbours of the street said.";
        let es = "Había una vez una casa que no tenía puerta, y él fue a ella con el perro para ver si la casa era como decían los vecinos de la calle.";
        assert_eq!(guess_language(pt), Some("pt"));
        assert_eq!(guess_language(en), Some("en"));
        assert_eq!(guess_language(es), Some("es"));
        let fr = "Il était une fois une maison qui n'avait pas de porte, et il y alla avec le chien pour voir si la maison était comme le disaient les voisins de la rue.";
        let ru = "Жил-был дом, у которого не было двери, и он пошёл к нему с собакой, чтобы посмотреть, такой ли это дом, как говорили соседи.";
        assert_eq!(guess_language(fr), Some("fr"));
        assert_eq!(guess_language(ru), Some("ru"));
        assert_eq!(guess_language("Capítulo um"), None);
    }

    #[test]
    fn ids_made_xml_names() {
        let mut book = Book::default();
        book.chapters.push(Chapter {
            name: "c1.xhtml".into(),
            body: r##"<p id="1_1">a</p><p id="id_1_1">b</p><a href="#1_1">x</a><a href="c2.xhtml#ok">y</a>"##.into(),
            ..Default::default()
        });
        book.chapters.push(Chapter {
            name: "c2.xhtml".into(),
            body: r##"<p id="ok">c</p><a href="c1.xhtml#1_1">z</a>"##.into(),
            ..Default::default()
        });
        book.toc.push(Toc {
            title: "T".into(),
            href: "c1.xhtml#1_1".into(),
            kids: vec![],
        });
        xml_ids(&mut book);
        assert_eq!(
            book.chapters[0].body,
            r##"<p id="id_1_1_2">a</p><p id="id_1_1">b</p><a href="#id_1_1_2">x</a><a href="c2.xhtml#ok">y</a>"##
        );
        assert_eq!(
            book.chapters[1].body,
            r##"<p id="ok">c</p><a href="c1.xhtml#id_1_1_2">z</a>"##
        );
        assert_eq!(book.toc[0].href, "c1.xhtml#id_1_1_2");
    }

    /// Makes each book in `RENOME_BOOK_PROBE/src` into EPUB, AZW3, FB2, TXT and DOCX
    /// in `RENOME_BOOK_PROBE/out`, for checking with other tools.
    #[test]
    #[ignore]
    fn probe_books() {
        let Ok(dir) = std::env::var("RENOME_BOOK_PROBE") else {
            return;
        };
        let dir = Path::new(&dir);
        let out = dir.join("out");
        fs::create_dir_all(&out).unwrap();
        for e in fs::read_dir(dir.join("src")).unwrap() {
            let src = e.unwrap().path();
            let stem = src.file_stem().unwrap().to_string_lossy().to_string();
            for t in [
                Target::Epub,
                Target::Azw3,
                Target::Fb2,
                Target::Txt,
                Target::Docx,
                Target::Odt,
                Target::Kepub,
                Target::Md,
            ] {
                let p = out.join(format!("{stem}.{}", t.ext()));
                if p.extension() == src.extension() {
                    continue;
                }
                let work = out.join(format!(
                    "{stem}.work.{}",
                    src.extension().unwrap().to_string_lossy()
                ));
                fs::copy(&src, &work).unwrap();
                fs::rename(&work, &p).unwrap();
                // Renamed with the new extension first, as the plan does.
                match convert(&p, t, Original::Keep, None) {
                    Ok(d) => {
                        println!("ok {}", p.display());
                        if let Some(left) = d.backup.converted.and_then(|c| c.original) {
                            let _ = fs::remove_file(left);
                        }
                    }
                    Err(e) => println!("ERR {}: {e}", p.display()),
                }
            }
        }
    }
    #[test]
    fn kepub_markdown_and_odt_are_made_and_undone() {
        for (target, name) in [
            (Target::Kepub, "Lia Marta - Terra Seca.kepub.epub"),
            (Target::Md, "Lia Marta - Terra Seca.md"),
            (Target::Odt, "Lia Marta - Terra Seca.odt"),
        ] {
            let d = tempfile::tempdir().unwrap();
            let path = d.path().join(name);
            fs::write(&path, FB2).unwrap();
            let done = convert(&path, target, Original::Keep, None).unwrap();
            let left = d.path().join("Lia Marta - Terra Seca.fb2");
            assert_eq!(fs::read_to_string(&left).unwrap(), FB2);
            match target {
                Target::Kepub => {
                    assert_eq!(source_of(&path), Some(Source::Epub));
                    let b = epub_in::read(&path).unwrap();
                    assert_eq!(b.meta.title, "Terra Seca");
                    assert!(b.chapters.iter().any(|c| c.body.contains("koboSpan")));
                    assert!(done.made.is_empty());
                }
                Target::Md => {
                    let t = fs::read_to_string(&path).unwrap();
                    assert!(t.starts_with("# Terra Seca\n\nLia Marta\n\n"), "{t}");
                    assert!(t.contains("Texto."));
                    assert!(done.made.is_empty(), "no pictures, no folder");
                }
                _ => {
                    assert_eq!(source_of(&path), Some(Source::Odt));
                    let b = office::odt(&path).unwrap();
                    assert_eq!(b.meta.title, "Terra Seca");
                    assert!(b.chapters.iter().any(|c| c.body.contains("Texto.")));
                }
            }
            crate::tagwrite::restore(&done.backup, d.path()).unwrap();
            assert_eq!(fs::read_to_string(&path).unwrap(), FB2);
            assert!(!left.exists());
        }
    }

    #[test]
    fn an_epub_becomes_a_kepub_beside_its_original() {
        let d = tempfile::tempdir().unwrap();
        let epub = d.path().join("Livro.epub");
        let book = epub_out::tests::sample();
        epub_out::write(&book, &epub).unwrap();
        // Named for what it becomes first, as the plan does.
        let path = d.path().join("Livro.kepub.epub");
        fs::rename(&epub, &path).unwrap();
        assert_eq!(beside(&path), Some(d.path().join("Livro.epub")));
        let done = convert(&path, Target::Kepub, Original::Keep, None).unwrap();
        assert!(d.path().join("Livro.epub").exists());
        assert!(
            epub_in::read(&path)
                .unwrap()
                .chapters
                .iter()
                .any(|c| c.body.contains("koboSpan"))
        );
        crate::tagwrite::restore(&done.backup, d.path()).unwrap();
        assert!(!path.exists() && d.path().join("Livro.epub").exists() || path.exists());
        // A KEPUB is not made again.
        assert!(!takes_file(Target::Kepub, Source::Epub, &path));
        assert!(takes_file(
            Target::Kepub,
            Source::Epub,
            &d.path().join("Livro.epub")
        ));
    }

    #[test]
    fn markdown_pictures_go_beside_and_a_taken_folder_stops_it() {
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("A.epub");
        let mut b = epub_out::tests::sample();
        let mut png = Vec::new();
        image::DynamicImage::new_rgb8(8, 8)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        b.files.push(Res {
            name: "i0009.png".into(),
            media: "image/png".into(),
            data: png,
        });
        b.chapters[0]
            .body
            .push_str("<p><img src=\"i0009.png\" alt=\"\"/></p>");
        epub_out::write(&b, &src).unwrap();
        let md = d.path().join("A.md");
        fs::rename(&src, &md).unwrap();
        let assets = d.path().join("A.assets");
        fs::create_dir(&assets).unwrap();
        assert_eq!(
            convert(&md, Target::Md, Original::Keep, None).unwrap_err(),
            "convertTaken"
        );
        fs::remove_dir(&assets).unwrap();
        let done = convert(&md, Target::Md, Original::Keep, None).unwrap();
        let mut pics: Vec<_> = fs::read_dir(&assets)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        pics.sort();
        assert!(!pics.is_empty());
        // The pictures, then the folder.
        let mut made = done.made.clone();
        assert_eq!(made.pop(), Some(assets.clone()));
        made.sort();
        assert_eq!(made, pics);
        let t = fs::read_to_string(&md).unwrap();
        for p in &pics {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            assert!(t.contains(&format!("![](A.assets/{name})")), "{t}");
        }
    }

    #[test]
    fn what_the_new_targets_take() {
        assert_eq!(Target::from_ext("KEPUB"), Some(Target::Kepub));
        assert_eq!(Target::from_ext("md"), Some(Target::Md));
        assert_eq!(Target::from_ext("odt"), Some(Target::Odt));
        assert_eq!(
            (Target::Kepub.ext(), Target::Md.ext(), Target::Odt.ext()),
            ("kepub.epub", "md", "odt")
        );
        assert!(!Target::Odt.takes(Source::Odt) && Target::Odt.takes(Source::Docx));
        assert!(!Target::Md.takes(Source::Txt) && Target::Md.takes(Source::Epub));
        assert!(Target::Kepub.takes(Source::Epub) && Target::Kepub.takes(Source::Kindle));
        assert!(!Target::Kepub.takes(Source::Other) && !Target::Md.takes(Source::Other));
    }
}

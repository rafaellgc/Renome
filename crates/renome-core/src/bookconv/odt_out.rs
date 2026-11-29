//! A book written as an OpenDocument text (`.odt`, what LibreOffice and
//! most word processors open). The zip and its XML are written here, from
//! the book's blocks (see [`super::flow`]), like the Word document (see
//! [`super::docx_out`]):
//!
//! - the title and authors on a title page (styles `Title` and `Subtitle`),
//!   the cover before them;
//! - headings as `Heading 1`…`Heading 6` (a chapter starts a page), so
//!   the navigator and tables of contents work;
//! - paragraphs with bold, italic, underline, strike-through, sub- and
//!   superscript and monospace text; quotes; real numbered and bulleted
//!   lists; tables; pictures (JPEG, PNG and GIF as they are, other
//!   formats as PNG), each fitted to the page; links to the web and inside
//!   the book; real footnotes;
//! - the details in `meta.xml`.
//!
//! Fonts, sizes and margins of the book's style sheet are not carried
//! over: the document has the page (A4), the fonts and the sizes of a
//! plain manuscript, for the writer to adjust.

use std::collections::HashMap;
use std::io::{Cursor, Write};
use std::path::Path;

use zip::write::SimpleFileOptions;

use super::Book;
use super::flow::{self, Align, Block, Flow, Link, Run, Style, What};
use super::xhtml::{esc, esc_attr};

const HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";
const MIME: &str = "application/vnd.oasis.opendocument.text";
const NS: &str = "xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" xmlns:draw=\"urn:oasis:names:tc:opendocument:xmlns:drawing:1.0\" xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:meta=\"urn:oasis:names:tc:opendocument:xmlns:meta:1.0\" xmlns:svg=\"urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0\" xmlns:loext=\"urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0\"";

/// The text area of the page in centimetres (A4, 2 cm margins).
const MAX_W_CM: f64 = 17.0;
const MAX_H_CM: f64 = 24.0;

/// Writes `book` as an OpenDocument text.
pub fn write(book: &Book, to: &Path) -> Result<(), String> {
    let bytes = to_odt(book)?;
    let mut f = std::fs::File::create(to).map_err(|e| e.to_string())?;
    f.write_all(&bytes).map_err(|e| e.to_string())?;
    f.sync_all().map_err(|e| e.to_string())
}

struct W<'a> {
    book: &'a Book,
    /// Text styles in use: the look → its style name (`T1`…).
    spans: Vec<(Style, String)>,
    /// Pictures: their path in the zip, media type and bytes.
    media: Vec<(String, String, Vec<u8>)>,
    images: HashMap<String, Option<(String, f64, f64)>>,
    next_id: usize,
    in_note: bool,
    notes: Vec<Vec<Block>>,
}

pub fn to_odt(book: &Book) -> Result<Vec<u8>, String> {
    let flow = flow::flow_of(book);
    let mut w = W {
        book,
        spans: Vec::new(),
        media: Vec::new(),
        images: HashMap::new(),
        next_id: 0,
        in_note: false,
        notes: flow.notes.clone(),
    };
    let body = w.body(&flow);
    let content = w.content(&body);

    let mut out = Cursor::new(Vec::new());
    {
        let mut z = zip::ZipWriter::new(&mut out);
        let deflated =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let stored =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        let mut put = |name: &str, data: &[u8], o: SimpleFileOptions| -> Result<(), String> {
            z.start_file(name, o).map_err(|e| e.to_string())?;
            z.write_all(data).map_err(|e| e.to_string())
        };
        // The type comes first and is not compressed.
        put("mimetype", MIME.as_bytes(), stored)?;
        put("content.xml", content.as_bytes(), deflated)?;
        put("styles.xml", styles(book).as_bytes(), deflated)?;
        put("meta.xml", meta(book).as_bytes(), deflated)?;
        put("META-INF/manifest.xml", w.manifest().as_bytes(), deflated)?;
        for (name, _, data) in &w.media {
            put(name, data, stored)?;
        }
        z.finish().map_err(|e| e.to_string())?;
    }
    Ok(out.into_inner())
}

/// `language` and `country` of a tag (`pt-BR`).
fn lang_parts(book: &Book) -> Option<(String, Option<String>)> {
    let l = book.meta.language.trim();
    if l.is_empty() || l.len() > 16 || !l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return None;
    }
    let mut it = l.split('-');
    let lang = it.next()?.to_string();
    let country = it
        .find(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_alphabetic()))
        .map(|c| c.to_ascii_uppercase());
    Some((lang, country))
}

fn meta(book: &Book) -> String {
    let m = &book.meta;
    let now = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S");
    let mut s = format!(
        "{HEAD}<office:document-meta {NS} office:version=\"1.3\"><office:meta><meta:generator>Renome</meta:generator>"
    );
    let mut put = |tag: &str, v: &str| {
        if !v.trim().is_empty() {
            s.push_str(&format!("<{tag}>{}</{tag}>", esc(v.trim())));
        }
    };
    put("dc:title", &m.title);
    let series = if m.series.is_empty() {
        String::new()
    } else if m.series_index.is_empty() {
        m.series.clone()
    } else {
        format!("{} #{}", m.series, m.series_index)
    };
    put("dc:subject", &series);
    put("meta:initial-creator", &m.authors.join("; "));
    put("dc:creator", &m.authors.join("; "));
    put("dc:description", &m.description);
    put("dc:language", &m.language);
    for k in &m.subjects {
        put("meta:keyword", k);
    }
    s.push_str(&format!(
        "<meta:creation-date>{now}</meta:creation-date><dc:date>{now}</dc:date></office:meta></office:document-meta>"
    ));
    s
}

// ---------------------------------------------------------------- styles

fn heading_style(n: u8) -> String {
    let (size, before, after, brk) = match n {
        1 => ("18pt", "0.7cm", "0.4cm", " fo:break-before=\"page\""),
        2 => ("15pt", "0.6cm", "0.2cm", ""),
        3 => ("13pt", "0.5cm", "0.2cm", ""),
        _ => ("12pt", "0.4cm", "0.2cm", ""),
    };
    let italic = if n >= 5 {
        " fo:font-style=\"italic\""
    } else {
        ""
    };
    format!(
        "<style:style style:name=\"Heading_20_{n}\" style:display-name=\"Heading {n}\" style:family=\"paragraph\" style:parent-style-name=\"Standard\" style:next-style-name=\"Standard\" style:default-outline-level=\"{n}\" style:class=\"text\"><style:paragraph-properties fo:margin-top=\"{before}\" fo:margin-bottom=\"{after}\" fo:keep-with-next=\"always\"{brk}/><style:text-properties fo:font-size=\"{size}\" fo:font-weight=\"bold\"{italic}/></style:style>"
    )
}

fn styles(book: &Book) -> String {
    let lang = lang_parts(book)
        .map(|(l, c)| {
            format!(
                " fo:language=\"{}\"{}",
                esc_attr(&l),
                c.map(|c| format!(" fo:country=\"{}\"", esc_attr(&c)))
                    .unwrap_or_default()
            )
        })
        .unwrap_or_default();
    let mut s = format!(
        "{HEAD}<office:document-styles {NS} office:version=\"1.3\"><office:font-face-decls><style:font-face style:name=\"Times New Roman\" svg:font-family=\"'Times New Roman'\"/><style:font-face style:name=\"Courier New\" svg:font-family=\"'Courier New'\" style:font-family-generic=\"modern\" style:font-pitch=\"fixed\"/></office:font-face-decls><office:styles><style:default-style style:family=\"paragraph\"><style:paragraph-properties fo:margin-bottom=\"0.2cm\" fo:line-height=\"115%\"/><style:text-properties style:font-name=\"Times New Roman\" fo:font-size=\"12pt\"{lang}/></style:default-style>"
    );
    s.push_str(
        "<style:style style:name=\"Standard\" style:family=\"paragraph\" style:class=\"text\"/>",
    );
    s.push_str("<style:style style:name=\"Title\" style:family=\"paragraph\" style:parent-style-name=\"Standard\" style:next-style-name=\"Subtitle\" style:class=\"chapter\"><style:paragraph-properties fo:text-align=\"center\" fo:margin-top=\"5cm\" fo:margin-bottom=\"0.6cm\"/><style:text-properties fo:font-size=\"28pt\" fo:font-weight=\"bold\"/></style:style>");
    s.push_str("<style:style style:name=\"Subtitle\" style:family=\"paragraph\" style:parent-style-name=\"Standard\" style:next-style-name=\"Standard\" style:class=\"chapter\"><style:paragraph-properties fo:text-align=\"center\" fo:margin-bottom=\"1cm\"/><style:text-properties fo:font-size=\"16pt\"/></style:style>");
    for n in 1..=6 {
        s.push_str(&heading_style(n));
    }
    s.push_str("<style:style style:name=\"Quotations\" style:display-name=\"Quotations\" style:family=\"paragraph\" style:parent-style-name=\"Standard\" style:class=\"html\"><style:paragraph-properties fo:margin-left=\"1.27cm\" fo:margin-right=\"1.27cm\"/><style:text-properties fo:font-style=\"italic\"/></style:style>");
    s.push_str("<style:style style:name=\"Preformatted_20_Text\" style:display-name=\"Preformatted Text\" style:family=\"paragraph\" style:parent-style-name=\"Standard\" style:class=\"html\"><style:paragraph-properties fo:margin-top=\"0cm\" fo:margin-bottom=\"0cm\"/><style:text-properties style:font-name=\"Courier New\" fo:font-size=\"10pt\"/></style:style>");
    s.push_str("<style:style style:name=\"List_20_Paragraph\" style:display-name=\"List Paragraph\" style:family=\"paragraph\" style:parent-style-name=\"Standard\" style:class=\"list\"><style:paragraph-properties fo:margin-bottom=\"0.1cm\"/></style:style>");
    s.push_str("<style:style style:name=\"Footnote\" style:family=\"paragraph\" style:parent-style-name=\"Standard\" style:class=\"extra\"><style:paragraph-properties fo:margin-left=\"0.5cm\" fo:text-indent=\"-0.5cm\" fo:margin-bottom=\"0cm\"/><style:text-properties fo:font-size=\"10pt\"/></style:style>");
    s.push_str("<style:style style:name=\"Internet_20_link\" style:display-name=\"Internet link\" style:family=\"text\"><style:text-properties fo:color=\"#0563c1\" style:text-underline-style=\"solid\" style:text-underline-width=\"auto\" style:text-underline-color=\"font-color\"/></style:style>");
    s.push_str("<style:style style:name=\"Footnote_20_Symbol\" style:display-name=\"Footnote Symbol\" style:family=\"text\"/>");
    // Lists: bullets and numbers, ten levels each.
    for (name, ordered) in [("LB", false), ("LN", true)] {
        s.push_str(&format!("<text:list-style style:name=\"{name}\">"));
        for i in 1..=10u32 {
            let indent = 0.63 * f64::from(i);
            let pos = format!(
                "<style:list-level-properties text:list-level-position-and-space-mode=\"label-alignment\"><style:list-level-label-alignment text:label-followed-by=\"listtab\" text:list-tab-stop-position=\"{indent:.2}cm\" fo:text-indent=\"-0.63cm\" fo:margin-left=\"{indent:.2}cm\"/></style:list-level-properties>"
            );
            if ordered {
                let fmt = ["1", "a", "i"][(i as usize - 1) % 3];
                s.push_str(&format!(
                    "<text:list-level-style-number text:level=\"{i}\" style:num-suffix=\".\" style:num-format=\"{fmt}\">{pos}</text:list-level-style-number>"
                ));
            } else {
                s.push_str(&format!(
                    "<text:list-level-style-bullet text:level=\"{i}\" text:bullet-char=\"•\">{pos}</text:list-level-style-bullet>"
                ));
            }
        }
        s.push_str("</text:list-style>");
    }
    s.push_str("</office:styles><office:automatic-styles><style:page-layout style:name=\"pm1\"><style:page-layout-properties fo:page-width=\"21cm\" fo:page-height=\"29.7cm\" fo:margin-top=\"2cm\" fo:margin-bottom=\"2cm\" fo:margin-left=\"2cm\" fo:margin-right=\"2cm\" style:print-orientation=\"portrait\"/></style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name=\"Standard\" style:page-layout-name=\"pm1\"/></office:master-styles></office:document-styles>");
    s
}

// ---------------------------------------------------------------- body

impl W<'_> {
    fn id(&mut self) -> usize {
        self.next_id += 1;
        self.next_id
    }

    /// `content.xml`: the automatic styles used, then the body.
    fn content(&self, body: &str) -> String {
        let mut auto = String::new();
        for (st, name) in &self.spans {
            let mut p = String::new();
            if st.mono {
                p.push_str(" style:font-name=\"Courier New\"");
            }
            if st.bold {
                p.push_str(" fo:font-weight=\"bold\"");
            }
            if st.italic {
                p.push_str(" fo:font-style=\"italic\"");
            }
            if st.underline {
                p.push_str(" style:text-underline-style=\"solid\" style:text-underline-width=\"auto\" style:text-underline-color=\"font-color\"");
            }
            if st.strike {
                p.push_str(" style:text-line-through-style=\"solid\"");
            }
            if st.sup {
                p.push_str(" style:text-position=\"super 58%\"");
            } else if st.sub {
                p.push_str(" style:text-position=\"sub 58%\"");
            }
            auto.push_str(&format!(
                "<style:style style:name=\"{name}\" style:family=\"text\"><style:text-properties{p}/></style:style>"
            ));
        }
        auto.push_str("<style:style style:name=\"Center\" style:family=\"paragraph\" style:parent-style-name=\"Standard\"><style:paragraph-properties fo:text-align=\"center\"/></style:style>");
        auto.push_str("<style:style style:name=\"Right\" style:family=\"paragraph\" style:parent-style-name=\"Standard\"><style:paragraph-properties fo:text-align=\"end\"/></style:style>");
        auto.push_str("<style:style style:name=\"Quote2\" style:family=\"paragraph\" style:parent-style-name=\"Quotations\"><style:paragraph-properties fo:margin-left=\"2.54cm\"/></style:style>");
        auto.push_str("<style:style style:name=\"Frame\" style:family=\"graphic\"><style:graphic-properties style:wrap=\"none\" style:vertical-pos=\"top\" style:vertical-rel=\"baseline\" style:horizontal-pos=\"center\" style:horizontal-rel=\"paragraph\"/></style:style>");
        auto.push_str("<style:style style:name=\"Tbl\" style:family=\"table\"><style:table-properties style:width=\"17cm\" table:align=\"margins\"/></style:style>");
        auto.push_str("<style:style style:name=\"Cell\" style:family=\"table-cell\"><style:table-cell-properties fo:padding=\"0.1cm\" fo:border=\"0.5pt solid #000000\"/></style:style>");
        format!(
            "{HEAD}<office:document-content {NS} office:version=\"1.3\"><office:font-face-decls><style:font-face style:name=\"Courier New\" svg:font-family=\"'Courier New'\" style:font-family-generic=\"modern\" style:font-pitch=\"fixed\"/></office:font-face-decls><office:automatic-styles>{auto}</office:automatic-styles><office:body><office:text>{body}</office:text></office:body></office:document-content>"
        )
    }

    fn manifest(&self) -> String {
        let mut s = format!(
            "{HEAD}<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.3\"><manifest:file-entry manifest:full-path=\"/\" manifest:version=\"1.3\" manifest:media-type=\"{MIME}\"/><manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/><manifest:file-entry manifest:full-path=\"styles.xml\" manifest:media-type=\"text/xml\"/><manifest:file-entry manifest:full-path=\"meta.xml\" manifest:media-type=\"text/xml\"/>"
        );
        for (name, media, _) in &self.media {
            s.push_str(&format!(
                "<manifest:file-entry manifest:full-path=\"{}\" manifest:media-type=\"{}\"/>",
                esc_attr(name),
                esc_attr(media)
            ));
        }
        s.push_str("</manifest:manifest>");
        s
    }

    fn body(&mut self, flow: &Flow) -> String {
        let mut s = String::new();
        let mut blocks = flow.blocks.iter().peekable();
        // The cover (a first block that is a picture) goes before the
        // title page.
        if let Some(Block::Para { runs, .. }) = blocks.peek()
            && runs.len() == 1
            && matches!(runs[0].what, What::Image(_))
            && self.book.cover.is_some()
        {
            let b = blocks.next().expect("peeked");
            s.push_str(&self.block(b));
        }
        let m = &self.book.meta;
        if !m.title.trim().is_empty() {
            s.push_str(&format!(
                "<text:p text:style-name=\"Title\">{}</text:p>",
                text(m.title.trim())
            ));
        }
        let authors = m
            .authors
            .iter()
            .map(|a| a.trim())
            .filter(|a| !a.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        if !authors.is_empty() {
            s.push_str(&format!(
                "<text:p text:style-name=\"Subtitle\">{}</text:p>",
                text(&authors)
            ));
        }
        let rest: Vec<&Block> = blocks.collect();
        s.push_str(&self.blocks(&rest));
        s
    }

    /// Blocks as XML; the items of a list are nested lists.
    fn blocks(&mut self, blocks: &[&Block]) -> String {
        let mut s = String::new();
        // The lists open: ordered or not, from the outside in; and which
        // top list it is.
        let mut open: Vec<bool> = Vec::new();
        let mut top: Option<usize> = None;
        let close = |s: &mut String, open: &mut Vec<bool>, to: usize| {
            while open.len() > to {
                s.push_str("</text:list-item></text:list>");
                open.pop();
            }
        };
        for b in blocks {
            if let Block::Item {
                ordered,
                level,
                list,
                number,
                runs,
            } = b
            {
                if *level == 0 && top != Some(*list) {
                    close(&mut s, &mut open, 0);
                    top = Some(*list);
                }
                let l = (*level as usize).min(open.len());
                close(&mut s, &mut open, l + 1);
                if open.len() == l + 1 {
                    s.push_str("</text:list-item>");
                } else {
                    let style = if *ordered { "LN" } else { "LB" };
                    s.push_str(&format!("<text:list text:style-name=\"{style}\">"));
                    open.push(*ordered);
                }
                let start = if *ordered && *number > 1 && open.len() == 1 {
                    format!(" text:start-value=\"{number}\"")
                } else {
                    String::new()
                };
                s.push_str(&format!(
                    "<text:list-item{start}><text:p text:style-name=\"List_20_Paragraph\">{}</text:p>",
                    self.runs(runs)
                ));
                continue;
            }
            close(&mut s, &mut open, 0);
            top = None;
            s.push_str(&self.block(b));
        }
        close(&mut s, &mut open, 0);
        s
    }

    fn block(&mut self, b: &Block) -> String {
        match b {
            Block::Heading { level, runs } => {
                let n = (*level).clamp(1, 6);
                format!(
                    "<text:h text:style-name=\"Heading_20_{n}\" text:outline-level=\"{n}\">{}</text:h>",
                    self.runs(runs)
                )
            }
            Block::Para { runs, align, quote } => {
                let style = match (*quote, align) {
                    (0, Align::Center) => "Center",
                    (0, Align::Right) => "Right",
                    (0, Align::Left) => "Standard",
                    (1, _) => "Quotations",
                    _ => "Quote2",
                };
                format!(
                    "<text:p text:style-name=\"{style}\">{}</text:p>",
                    self.runs(runs)
                )
            }
            Block::Item { runs, .. } => format!(
                "<text:p text:style-name=\"List_20_Paragraph\">{}</text:p>",
                self.runs(runs)
            ),
            Block::Pre(l) => format!(
                "<text:p text:style-name=\"Preformatted_20_Text\">{}</text:p>",
                text(l)
            ),
            Block::Table(rows) => self.table(rows),
            Block::Rule => "<text:p text:style-name=\"Center\">* * *</text:p>".into(),
        }
    }

    fn table(&mut self, rows: &[Vec<Vec<Run>>]) -> String {
        let cols = rows.iter().map(Vec::len).max().unwrap_or(1).max(1);
        let n = self.id();
        let mut s = format!(
            "<table:table table:name=\"Table{n}\" table:style-name=\"Tbl\"><table:table-column table:number-columns-repeated=\"{cols}\"/>"
        );
        for r in rows {
            s.push_str("<table:table-row>");
            for c in 0..cols {
                let runs = r.get(c).map(Vec::as_slice).unwrap_or_default();
                s.push_str(&format!(
                    "<table:table-cell table:style-name=\"Cell\" office:value-type=\"string\"><text:p text:style-name=\"Standard\">{}</text:p></table:table-cell>",
                    self.runs(runs)
                ));
            }
            s.push_str("</table:table-row>");
        }
        s.push_str("</table:table>");
        s
    }

    /// The name of the text style for a look (`T1`…); none for the plain.
    fn span(&mut self, st: &Style) -> Option<String> {
        if *st == Style::default() {
            return None;
        }
        if let Some((_, n)) = self.spans.iter().find(|(s, _)| s == st) {
            return Some(n.clone());
        }
        let name = format!("T{}", self.spans.len() + 1);
        self.spans.push((*st, name.clone()));
        Some(name)
    }

    /// Runs as XML; those of one link are inside one `<text:a>`.
    fn runs(&mut self, runs: &[Run]) -> String {
        let mut s = String::new();
        let mut i = 0;
        while i < runs.len() {
            let link = runs[i].link.clone();
            let mut j = i + 1;
            while j < runs.len() && runs[j].link == link {
                j += 1;
            }
            let inner: String = runs[i..j].iter().map(|r| self.run(r)).collect();
            match &link {
                Some(Link::Url(u)) => s.push_str(&format!(
                    "<text:a xlink:type=\"simple\" xlink:href=\"{}\" text:style-name=\"Internet_20_link\" text:visited-style-name=\"Internet_20_link\">{inner}</text:a>",
                    esc_attr(u)
                )),
                Some(Link::Anchor(a)) => s.push_str(&format!(
                    "<text:a xlink:type=\"simple\" xlink:href=\"#{}\" text:style-name=\"Internet_20_link\" text:visited-style-name=\"Internet_20_link\">{inner}</text:a>",
                    esc_attr(a)
                )),
                None => s.push_str(&inner),
            }
            i = j;
        }
        s
    }

    fn run(&mut self, r: &Run) -> String {
        match &r.what {
            What::Text(t) => match self.span(&r.style) {
                Some(n) => format!("<text:span text:style-name=\"{n}\">{}</text:span>", text(t)),
                None => text(t),
            },
            What::Break => "<text:line-break/>".into(),
            What::Note(n) => {
                if self.in_note || *n == 0 || *n > self.notes.len() {
                    return text(&format!("[{n}]"));
                }
                self.note(*n)
            }
            What::Anchor(name) => format!("<text:bookmark text:name=\"{}\"/>", esc_attr(name)),
            What::Image(name) => self.image(name),
        }
    }

    /// A footnote, in the text where it is mentioned.
    fn note(&mut self, n: usize) -> String {
        let blocks = self.notes[n - 1].clone();
        self.in_note = true;
        let mut body = String::new();
        for b in &blocks {
            for runs in note_paragraphs(b) {
                body.push_str(&format!(
                    "<text:p text:style-name=\"Footnote\">{}</text:p>",
                    self.runs(&runs)
                ));
            }
        }
        self.in_note = false;
        if body.is_empty() {
            body.push_str("<text:p text:style-name=\"Footnote\"/>");
        }
        format!(
            "<text:note text:id=\"ftn{n}\" text:note-class=\"footnote\"><text:note-citation>{n}</text:note-citation><text:note-body>{body}</text:note-body></text:note>"
        )
    }

    /// A picture in a run (nothing for one that cannot be shown).
    fn image(&mut self, name: &str) -> String {
        if !self.images.contains_key(name) {
            let img = self.add_image(name);
            self.images.insert(name.to_string(), img);
        }
        let Some(Some((path, w, h))) = self.images.get(name).cloned() else {
            return String::new();
        };
        let id = self.id();
        format!(
            "<draw:frame draw:style-name=\"Frame\" draw:name=\"Picture{id}\" text:anchor-type=\"as-char\" svg:width=\"{w:.3}cm\" svg:height=\"{h:.3}cm\"><draw:image xlink:href=\"{}\" xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\"/></draw:frame>",
            esc_attr(&path)
        )
    }

    fn add_image(&mut self, name: &str) -> Option<(String, f64, f64)> {
        let res = self.book.files.iter().find(|r| r.name == name)?;
        let (data, ext, media) = match res.media.as_str() {
            "image/jpeg" => (res.data.clone(), "jpg", "image/jpeg"),
            "image/png" => (res.data.clone(), "png", "image/png"),
            "image/gif" => (res.data.clone(), "gif", "image/gif"),
            _ => (super::to_png(&res.data)?, "png", "image/png"),
        };
        let (w, h) = image::ImageReader::new(Cursor::new(&data))
            .with_guessed_format()
            .ok()?
            .into_dimensions()
            .ok()?;
        if w == 0 || h == 0 {
            return None;
        }
        // 96 dots per inch, shrunk to the page, never enlarged.
        let (mut cx, mut cy) = (f64::from(w) * 2.54 / 96.0, f64::from(h) * 2.54 / 96.0);
        if cx > MAX_W_CM {
            cy *= MAX_W_CM / cx;
            cx = MAX_W_CM;
        }
        if cy > MAX_H_CM {
            cx *= MAX_H_CM / cy;
            cy = MAX_H_CM;
        }
        let path = format!("Pictures/image{}.{ext}", self.media.len() + 1);
        self.media.push((path.clone(), media.into(), data));
        Some((path, cx.max(0.01), cy.max(0.01)))
    }
}

/// A note's blocks as paragraphs (lists and headings inside a note are
/// paragraphs too).
fn note_paragraphs(b: &Block) -> Vec<Vec<Run>> {
    match b {
        Block::Heading { runs, .. } | Block::Para { runs, .. } | Block::Item { runs, .. } => {
            vec![runs.clone()]
        }
        Block::Pre(l) => vec![vec![Run {
            what: What::Text(l.clone()),
            style: Style::default(),
            link: None,
        }]],
        Block::Table(rows) => rows
            .iter()
            .map(|r| {
                let mut v = Vec::new();
                for (i, c) in r.iter().enumerate() {
                    if i > 0 {
                        v.push(Run {
                            what: What::Text(" | ".into()),
                            style: Style::default(),
                            link: None,
                        });
                    }
                    v.extend(c.iter().cloned());
                }
                v
            })
            .collect(),
        Block::Rule => Vec::new(),
    }
}

/// Text as XML: the spaces and tabs OpenDocument would collapse are its
/// own elements.
fn text(t: &str) -> String {
    let mut s = String::new();
    let mut run = String::new();
    let mut spaces = 0usize;
    let flush = |s: &mut String, run: &mut String| {
        if !run.is_empty() {
            s.push_str(&esc(run));
            run.clear();
        }
    };
    let mut first = true;
    for c in t.chars() {
        if c == ' ' {
            spaces += 1;
            continue;
        }
        if spaces > 0 {
            // A single space between words is one; more (and a first one)
            // are `text:s`.
            if spaces == 1 && !first {
                run.push(' ');
            } else {
                flush(&mut s, &mut run);
                s.push_str(&format!("<text:s text:c=\"{spaces}\"/>"));
            }
            spaces = 0;
        }
        first = false;
        if c == '\t' {
            flush(&mut s, &mut run);
            s.push_str("<text:tab/>");
        } else if c == '\n' {
            flush(&mut s, &mut run);
            s.push_str("<text:line-break/>");
        } else if !super::xhtml::is_xml_char(c) {
            // Not allowed in XML: left out.
        } else {
            run.push(c);
        }
    }
    flush(&mut s, &mut run);
    if spaces > 0 {
        s.push_str(&format!("<text:s text:c=\"{spaces}\"/>"));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bookconv::{Chapter, Res};
    use std::io::Read;

    fn book(body: &str) -> Book {
        let mut b = Book::new();
        b.meta.title = "Terra Seca".into();
        b.meta.authors = vec!["Lia Marta".into(), "Rui Prado".into()];
        b.meta.language = "pt-BR".into();
        b.chapters.push(Chapter {
            name: "c0001.xhtml".into(),
            title: "Um".into(),
            body: body.into(),
            ..Default::default()
        });
        b
    }

    fn entry(bytes: &[u8], name: &str) -> String {
        let mut z = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut s = String::new();
        z.by_name(name).unwrap().read_to_string(&mut s).unwrap();
        s
    }

    #[test]
    fn the_package_is_well_formed() {
        let b = to_odt(&book(
            "<h1>Capítulo</h1><p>Era <em>uma</em> <strong>vez</strong> <a href=\"https://example.org\">aqui</a>.</p>",
        ))
        .unwrap();
        // The type is the first file, stored.
        let mut z = zip::ZipArchive::new(Cursor::new(&b[..])).unwrap();
        {
            let f = z.by_index(0).unwrap();
            assert_eq!(f.name().unwrap(), "mimetype");
            assert_eq!(f.compression(), zip::CompressionMethod::Stored);
        }
        assert_eq!(entry(&b, "mimetype"), MIME);
        for name in [
            "content.xml",
            "styles.xml",
            "meta.xml",
            "META-INF/manifest.xml",
        ] {
            let x = entry(&b, name);
            roxmltree::Document::parse(&x).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
        assert!(entry(&b, "meta.xml").contains("<dc:title>Terra Seca</dc:title>"));
        assert!(entry(&b, "styles.xml").contains("fo:language=\"pt\" fo:country=\"BR\""));
    }

    #[test]
    fn what_the_book_has_is_in_the_document() {
        let b = to_odt(&book(
            "<h1>Capítulo</h1><p>Era <em>uma</em> vez<a href=\"#n1\" epub:type=\"noteref\">1</a>.</p><ul><li>a<ul><li>b</li></ul></li><li>c</li></ul><ol><li>x</li><li>y</li></ol><blockquote><p>Citação.</p></blockquote><pre>l1\n  l2</pre><table><tr><td>A</td><td>B</td></tr></table><aside epub:type=\"footnote\" id=\"n1\"><p>Nota.</p></aside>",
        ))
        .unwrap();
        let c = entry(&b, "content.xml");
        roxmltree::Document::parse(&c).unwrap();
        assert!(c.contains("<text:p text:style-name=\"Title\">Terra Seca</text:p>"));
        assert!(
            c.contains("text:outline-level=\"1\">Capítulo</text:h>"),
            "{c}"
        );
        assert!(c.contains("<text:span text:style-name=\"T1\">uma</text:span>"));
        assert!(
            c.contains("<text:note-citation>1</text:note-citation>"),
            "{c}"
        );
        assert!(c.contains(">Nota.</text:p>"));
        assert!(c.contains("<text:list text:style-name=\"LB\"><text:list-item><text:p text:style-name=\"List_20_Paragraph\">a</text:p><text:list text:style-name=\"LB\"><text:list-item><text:p text:style-name=\"List_20_Paragraph\">b</text:p></text:list-item></text:list></text:list-item><text:list-item><text:p text:style-name=\"List_20_Paragraph\">c</text:p></text:list-item></text:list>"), "{c}");
        assert!(c.contains("<text:list text:style-name=\"LN\">"));
        assert!(c.contains("text:style-name=\"Quotations\">Citação."));
        assert!(
            c.contains("l1</text:p>") && c.contains("<text:s text:c=\"2\"/>l2"),
            "{c}"
        );
        assert!(c.contains("<table:table-cell"));
    }

    #[test]
    fn pictures_are_embedded_and_listed() {
        let mut bk = book("<p>Veja <img src=\"i0001.png\" alt=\"\"/>.</p>");
        let mut png = Vec::new();
        image::DynamicImage::new_rgb8(40, 20)
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        bk.files.push(Res {
            name: "i0001.png".into(),
            media: "image/png".into(),
            data: png.clone(),
        });
        let b = to_odt(&bk).unwrap();
        assert!(entry(&b, "content.xml").contains("xlink:href=\"Pictures/image1.png\""));
        assert!(entry(&b, "META-INF/manifest.xml").contains("Pictures/image1.png"));
        let mut z = zip::ZipArchive::new(Cursor::new(&b[..])).unwrap();
        let mut got = Vec::new();
        z.by_name("Pictures/image1.png")
            .unwrap()
            .read_to_end(&mut got)
            .unwrap();
        assert_eq!(got, png);
    }

    #[test]
    fn read_back_by_the_documents_reader() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a.odt");
        write(
            &book("<h1>Capítulo</h1><p>Era uma vez.</p><ol><li>x</li><li>y</li></ol>"),
            &p,
        )
        .unwrap();
        let back = crate::bookconv::office::odt(&p).unwrap();
        assert_eq!(back.meta.title, "Terra Seca");
        let all: String = back.chapters.iter().map(|c| c.body.as_str()).collect();
        assert!(all.contains("Era uma vez."), "{all}");
        assert!(
            all.contains("<li>x</li>") || all.contains("x</li>"),
            "{all}"
        );
    }

    #[test]
    fn spaces_and_tabs_are_kept() {
        assert_eq!(text("a  b"), "a<text:s text:c=\"2\"/>b");
        assert_eq!(text("a b"), "a b");
        assert_eq!(text("  a"), "<text:s text:c=\"2\"/>a");
        assert_eq!(text("a\tb"), "a<text:tab/>b");
        assert_eq!(text("a<b"), "a&lt;b");
    }
}

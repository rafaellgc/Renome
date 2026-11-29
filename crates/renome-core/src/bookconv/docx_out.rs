//! A book written as a Word document (`.docx`, the Office Open XML format
//! Word, LibreOffice and most word processors open). The zip and its XML
//! are written here, from the book's blocks (see [`super::flow`]):
//!
//! - the title and authors on a title page (styles `Title` and
//!   `Subtitle`), the cover before them;
//! - headings as `Heading 1`…`Heading 6` (a chapter starts a page), so
//!   Word's navigation pane and table of contents work;
//! - paragraphs with bold, italic, underline, strike-through, sub- and
//!   superscript and monospace text; quotes; real numbered and bulleted
//!   lists; tables; pictures (JPEG, PNG and GIF as they are, other
//!   formats as PNG), each fitted to the page; links to the web and
//!   inside the book; real footnotes;
//! - the details in `docProps/core.xml`.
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

const NS: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"";
const HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// The text area of the page in twentieths of a point (A4, 2 cm margins on
/// the sides) and in EMUs (what pictures are sized in).
const TEXT_TWIPS: u64 = 9638;
const MAX_W: u64 = 6_120_000;
const MAX_H: u64 = 8_800_000;

/// Writes `book` as a Word document.
pub fn write(book: &Book, to: &Path) -> Result<(), String> {
    let bytes = to_docx(book)?;
    let mut f = std::fs::File::create(to).map_err(|e| e.to_string())?;
    f.write_all(&bytes).map_err(|e| e.to_string())?;
    f.sync_all().map_err(|e| e.to_string())
}

/// A picture ready for the document.
struct Img {
    rid: String,
    cx: u64,
    cy: u64,
}

struct W<'a> {
    book: &'a Book,
    /// Relationships of `word/document.xml`: (id, type, target, outside).
    rels: Vec<(String, String, String, bool)>,
    urls: HashMap<String, String>,
    images: HashMap<String, Option<Img>>,
    /// Pictures: their path in the zip and bytes.
    media: Vec<(String, Vec<u8>)>,
    next_id: usize,
    in_note: bool,
}

pub fn to_docx(book: &Book) -> Result<Vec<u8>, String> {
    let flow = flow::flow_of(book);
    let mut w = W {
        book,
        rels: Vec::new(),
        urls: HashMap::new(),
        images: HashMap::new(),
        media: Vec::new(),
        next_id: 1,
        in_note: false,
    };
    let body = w.body(&flow);
    let notes = w.notes(&flow);
    let lists = lists_of(&flow);
    let has_notes = !flow.notes.is_empty();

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
        put(
            "[Content_Types].xml",
            content_types(has_notes).as_bytes(),
            deflated,
        )?;
        put("_rels/.rels", ROOT_RELS.as_bytes(), deflated)?;
        put("docProps/core.xml", core(book).as_bytes(), deflated)?;
        put("docProps/app.xml", APP.as_bytes(), deflated)?;
        put(
            "word/document.xml",
            format!(
                "{HEAD}<w:document {NS}><w:body>{body}{}</w:body></w:document>",
                sect()
            )
            .as_bytes(),
            deflated,
        )?;
        put(
            "word/_rels/document.xml.rels",
            w.rels_xml(has_notes).as_bytes(),
            deflated,
        )?;
        put("word/styles.xml", styles(book).as_bytes(), deflated)?;
        put("word/numbering.xml", numbering(&lists).as_bytes(), deflated)?;
        put(
            "word/settings.xml",
            settings(has_notes).as_bytes(),
            deflated,
        )?;
        if has_notes {
            put("word/footnotes.xml", notes.as_bytes(), deflated)?;
        }
        for (name, data) in &w.media {
            put(name, data, stored)?;
        }
        z.finish().map_err(|e| e.to_string())?;
    }
    Ok(out.into_inner())
}

fn sect() -> String {
    "<w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:top=\"1417\" w:right=\"1134\" w:bottom=\"1417\" w:left=\"1134\" w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/></w:sectPr>".into()
}

const ROOT_RELS: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/><Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties\" Target=\"docProps/core.xml\"/><Relationship Id=\"rId3\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties\" Target=\"docProps/app.xml\"/></Relationships>";

const APP: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/extended-properties\"><Application>Renome</Application></Properties>";

fn content_types(has_notes: bool) -> String {
    let main = "application/vnd.openxmlformats-officedocument.wordprocessingml";
    let mut s = format!(
        "{HEAD}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Default Extension=\"png\" ContentType=\"image/png\"/><Default Extension=\"jpg\" ContentType=\"image/jpeg\"/><Default Extension=\"gif\" ContentType=\"image/gif\"/><Override PartName=\"/word/document.xml\" ContentType=\"{main}.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"{main}.styles+xml\"/><Override PartName=\"/word/numbering.xml\" ContentType=\"{main}.numbering+xml\"/><Override PartName=\"/word/settings.xml\" ContentType=\"{main}.settings+xml\"/><Override PartName=\"/docProps/core.xml\" ContentType=\"application/vnd.openxmlformats-package.core-properties+xml\"/><Override PartName=\"/docProps/app.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.extended-properties+xml\"/>"
    );
    if has_notes {
        s.push_str(&format!(
            "<Override PartName=\"/word/footnotes.xml\" ContentType=\"{main}.footnotes+xml\"/>"
        ));
    }
    s.push_str("</Types>");
    s
}

/// A language tag Word accepts, or nothing.
fn lang_of(book: &Book) -> Option<String> {
    let l = book.meta.language.trim();
    (!l.is_empty() && l.len() <= 16 && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        .then(|| l.to_string())
}

fn core(book: &Book) -> String {
    let m = &book.meta;
    let now = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ");
    let mut s = format!(
        "{HEAD}<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:dcterms=\"http://purl.org/dc/terms/\" xmlns:dcmitype=\"http://purl.org/dc/dcmitype/\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">"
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
    put("dc:creator", &m.authors.join("; "));
    put("cp:keywords", &m.subjects.join("; "));
    put("dc:description", &m.description);
    put(
        "dc:identifier",
        if m.isbn.is_empty() { &m.id } else { &m.isbn },
    );
    put("dc:language", &m.language);
    put("cp:lastModifiedBy", "Renome");
    s.push_str(&format!(
        "<dcterms:created xsi:type=\"dcterms:W3CDTF\">{now}</dcterms:created><dcterms:modified xsi:type=\"dcterms:W3CDTF\">{now}</dcterms:modified></cp:coreProperties>"
    ));
    s
}

fn settings(has_notes: bool) -> String {
    let foot = if has_notes {
        "<w:footnotePr><w:footnote w:id=\"-1\"/><w:footnote w:id=\"0\"/></w:footnotePr>"
    } else {
        ""
    };
    format!(
        "{HEAD}<w:settings {NS}><w:zoom w:percent=\"100\"/><w:defaultTabStop w:val=\"720\"/><w:characterSpacingControl w:val=\"doNotCompress\"/>{foot}<w:compat><w:compatSetting w:name=\"compatibilityMode\" w:uri=\"http://schemas.microsoft.com/office/word\" w:val=\"15\"/></w:compat></w:settings>"
    )
}

// ---------------------------------------------------------------- styles

fn heading_style(n: u8) -> String {
    let (size, extra) = match n {
        1 => (36, "<w:pageBreakBefore/>"),
        2 => (30, ""),
        3 => (26, ""),
        _ => (24, ""),
    };
    let italic = if n >= 5 { "<w:i/>" } else { "" };
    format!(
        "<w:style w:type=\"paragraph\" w:styleId=\"Heading{n}\"><w:name w:val=\"heading {n}\"/><w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:uiPriority w:val=\"9\"/><w:qFormat/><w:pPr><w:keepNext/><w:keepLines/>{extra}<w:spacing w:before=\"{}\" w:after=\"{}\"/><w:outlineLvl w:val=\"{}\"/></w:pPr><w:rPr><w:b/>{italic}<w:sz w:val=\"{size}\"/><w:szCs w:val=\"{size}\"/></w:rPr></w:style>",
        if n == 1 { 480 } else { 360 },
        if n == 1 { 240 } else { 120 },
        n - 1
    )
}

fn styles(book: &Book) -> String {
    let lang = lang_of(book)
        .map(|l| format!("<w:lang w:val=\"{}\"/>", esc_attr(&l)))
        .unwrap_or_default();
    let mut s = format!(
        "{HEAD}<w:styles {NS}><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"Times New Roman\" w:hAnsi=\"Times New Roman\" w:eastAsia=\"Times New Roman\" w:cs=\"Times New Roman\"/><w:sz w:val=\"24\"/><w:szCs w:val=\"24\"/>{lang}</w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after=\"120\" w:line=\"276\" w:lineRule=\"auto\"/></w:pPr></w:pPrDefault></w:docDefaults>"
    );
    s.push_str("<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/><w:qFormat/></w:style>");
    s.push_str("<w:style w:type=\"character\" w:default=\"1\" w:styleId=\"DefaultParagraphFont\"><w:name w:val=\"Default Paragraph Font\"/><w:uiPriority w:val=\"1\"/><w:semiHidden/><w:unhideWhenUsed/></w:style>");
    s.push_str("<w:style w:type=\"table\" w:default=\"1\" w:styleId=\"TableNormal\"><w:name w:val=\"Normal Table\"/><w:uiPriority w:val=\"99\"/><w:semiHidden/><w:unhideWhenUsed/><w:tblPr><w:tblInd w:w=\"0\" w:type=\"dxa\"/><w:tblCellMar><w:top w:w=\"0\" w:type=\"dxa\"/><w:left w:w=\"108\" w:type=\"dxa\"/><w:bottom w:w=\"0\" w:type=\"dxa\"/><w:right w:w=\"108\" w:type=\"dxa\"/></w:tblCellMar></w:tblPr></w:style>");
    s.push_str("<w:style w:type=\"numbering\" w:default=\"1\" w:styleId=\"NoList\"><w:name w:val=\"No List\"/><w:uiPriority w:val=\"99\"/><w:semiHidden/><w:unhideWhenUsed/></w:style>");
    s.push_str("<w:style w:type=\"paragraph\" w:styleId=\"Title\"><w:name w:val=\"Title\"/><w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:uiPriority w:val=\"10\"/><w:qFormat/><w:pPr><w:spacing w:before=\"2400\" w:after=\"240\"/><w:jc w:val=\"center\"/></w:pPr><w:rPr><w:b/><w:sz w:val=\"56\"/><w:szCs w:val=\"56\"/></w:rPr></w:style>");
    s.push_str("<w:style w:type=\"paragraph\" w:styleId=\"Subtitle\"><w:name w:val=\"Subtitle\"/><w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:uiPriority w:val=\"11\"/><w:qFormat/><w:pPr><w:spacing w:after=\"240\"/><w:jc w:val=\"center\"/></w:pPr><w:rPr><w:sz w:val=\"32\"/><w:szCs w:val=\"32\"/></w:rPr></w:style>");
    for n in 1..=6 {
        s.push_str(&heading_style(n));
    }
    s.push_str("<w:style w:type=\"paragraph\" w:styleId=\"Quote\"><w:name w:val=\"Quote\"/><w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:uiPriority w:val=\"29\"/><w:qFormat/><w:pPr><w:ind w:left=\"720\" w:right=\"720\"/></w:pPr><w:rPr><w:i/></w:rPr></w:style>");
    s.push_str("<w:style w:type=\"paragraph\" w:styleId=\"Preformatted\"><w:name w:val=\"Preformatted Text\"/><w:basedOn w:val=\"Normal\"/><w:uiPriority w:val=\"99\"/><w:pPr><w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr><w:rPr><w:rFonts w:ascii=\"Courier New\" w:hAnsi=\"Courier New\" w:cs=\"Courier New\"/><w:sz w:val=\"20\"/><w:szCs w:val=\"20\"/></w:rPr></w:style>");
    s.push_str("<w:style w:type=\"paragraph\" w:styleId=\"ListParagraph\"><w:name w:val=\"List Paragraph\"/><w:basedOn w:val=\"Normal\"/><w:uiPriority w:val=\"34\"/><w:qFormat/><w:pPr><w:spacing w:after=\"60\"/><w:ind w:left=\"720\"/></w:pPr></w:style>");
    s.push_str("<w:style w:type=\"paragraph\" w:styleId=\"FootnoteText\"><w:name w:val=\"footnote text\"/><w:basedOn w:val=\"Normal\"/><w:uiPriority w:val=\"99\"/><w:pPr><w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr><w:rPr><w:sz w:val=\"20\"/><w:szCs w:val=\"20\"/></w:rPr></w:style>");
    s.push_str("<w:style w:type=\"character\" w:styleId=\"FootnoteReference\"><w:name w:val=\"footnote reference\"/><w:basedOn w:val=\"DefaultParagraphFont\"/><w:uiPriority w:val=\"99\"/><w:rPr><w:vertAlign w:val=\"superscript\"/></w:rPr></w:style>");
    s.push_str("<w:style w:type=\"character\" w:styleId=\"Hyperlink\"><w:name w:val=\"Hyperlink\"/><w:basedOn w:val=\"DefaultParagraphFont\"/><w:uiPriority w:val=\"99\"/><w:rPr><w:color w:val=\"0563C1\"/><w:u w:val=\"single\"/></w:rPr></w:style>");
    s.push_str("<w:style w:type=\"table\" w:styleId=\"TableGrid\"><w:name w:val=\"Table Grid\"/><w:basedOn w:val=\"TableNormal\"/><w:uiPriority w:val=\"39\"/><w:tblPr><w:tblBorders><w:top w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/><w:left w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/><w:bottom w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/><w:right w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/><w:insideH w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/><w:insideV w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/></w:tblBorders></w:tblPr></w:style>");
    s.push_str("</w:styles>");
    s
}

// ---------------------------------------------------------------- lists

/// The lists the blocks use: (number, whether ordered, first number).
fn lists_of(flow: &Flow) -> Vec<(usize, bool, usize)> {
    let mut v: Vec<(usize, bool, usize)> = Vec::new();
    for b in &flow.blocks {
        if let Block::Item {
            list,
            ordered,
            number,
            ..
        } = b
            && !v.iter().any(|(l, ..)| l == list)
        {
            v.push((*list, *ordered, *number));
        }
    }
    v
}

fn numbering(lists: &[(usize, bool, usize)]) -> String {
    let mut s = format!("{HEAD}<w:numbering {NS}>");
    for (id, ordered) in [(0, false), (1, true)] {
        s.push_str(&format!(
            "<w:abstractNum w:abstractNumId=\"{id}\"><w:multiLevelType w:val=\"hybridMultilevel\"/>"
        ));
        for i in 0..9u32 {
            let (fmt, text) = if ordered {
                (
                    ["decimal", "lowerLetter", "lowerRoman"][(i % 3) as usize],
                    format!("%{}.", i + 1),
                )
            } else {
                ("bullet", "•".to_string())
            };
            s.push_str(&format!(
                "<w:lvl w:ilvl=\"{i}\"><w:start w:val=\"1\"/><w:numFmt w:val=\"{fmt}\"/><w:lvlText w:val=\"{text}\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"{}\" w:hanging=\"360\"/></w:pPr></w:lvl>",
                720 + 360 * i
            ));
        }
        s.push_str("</w:abstractNum>");
    }
    for (list, ordered, start) in lists {
        s.push_str(&format!(
            "<w:num w:numId=\"{list}\"><w:abstractNumId w:val=\"{}\"/>",
            u8::from(*ordered)
        ));
        if *ordered && *start != 1 {
            s.push_str(&format!(
                "<w:lvlOverride w:ilvl=\"0\"><w:startOverride w:val=\"{start}\"/></w:lvlOverride>"
            ));
        }
        s.push_str("</w:num>");
    }
    s.push_str("</w:numbering>");
    s
}

// ---------------------------------------------------------------- body

impl W<'_> {
    fn id(&mut self) -> usize {
        self.next_id += 1;
        self.next_id
    }

    fn rels_xml(&self, has_notes: bool) -> String {
        let mut s = format!(
            "{HEAD}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{REL}/styles\" Target=\"styles.xml\"/><Relationship Id=\"rId2\" Type=\"{REL}/numbering\" Target=\"numbering.xml\"/><Relationship Id=\"rId3\" Type=\"{REL}/settings\" Target=\"settings.xml\"/>"
        );
        if has_notes {
            s.push_str(&format!(
                "<Relationship Id=\"rId4\" Type=\"{REL}/footnotes\" Target=\"footnotes.xml\"/>"
            ));
        }
        for (id, ty, target, outside) in &self.rels {
            s.push_str(&format!(
                "<Relationship Id=\"{id}\" Type=\"{REL}/{ty}\" Target=\"{}\"{}/>",
                esc_attr(target),
                if *outside {
                    " TargetMode=\"External\""
                } else {
                    ""
                }
            ));
        }
        s.push_str("</Relationships>");
        s
    }

    fn body(&mut self, flow: &Flow) -> String {
        let mut s = String::new();
        // The cover (a first block that is a picture) goes before the
        // title page.
        let mut blocks = flow.blocks.iter().peekable();
        if let Some(Block::Para { runs, .. }) = blocks.peek()
            && runs.len() == 1
            && matches!(runs[0].what, What::Image(_))
            && self.book.cover.is_some()
        {
            s.push_str(&self.block(blocks.next().expect("peeked")));
        }
        let m = &self.book.meta;
        if !m.title.trim().is_empty() {
            s.push_str(&format!(
                "<w:p><w:pPr><w:pStyle w:val=\"Title\"/></w:pPr>{}</w:p>",
                text_run(m.title.trim(), &Style::default(), None)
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
                "<w:p><w:pPr><w:pStyle w:val=\"Subtitle\"/></w:pPr>{}</w:p>",
                text_run(&authors, &Style::default(), None)
            ));
        }
        for b in blocks {
            s.push_str(&self.block(b));
        }
        // Word wants a paragraph before the section's end.
        if !s.ends_with("</w:p>") && !s.ends_with("<w:p/>") {
            s.push_str("<w:p/>");
        }
        s
    }

    fn notes(&mut self, flow: &Flow) -> String {
        if flow.notes.is_empty() {
            return String::new();
        }
        let mut s = format!(
            "{HEAD}<w:footnotes {NS}><w:footnote w:type=\"separator\" w:id=\"-1\"><w:p><w:pPr><w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr><w:r><w:separator/></w:r></w:p></w:footnote><w:footnote w:type=\"continuationSeparator\" w:id=\"0\"><w:p><w:pPr><w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr><w:r><w:continuationSeparator/></w:r></w:p></w:footnote>"
        );
        self.in_note = true;
        for (i, blocks) in flow.notes.iter().enumerate() {
            s.push_str(&format!("<w:footnote w:id=\"{}\">", i + 1));
            let mut first = true;
            for b in blocks {
                for runs in note_paragraphs(b) {
                    let mark = if first {
                        first = false;
                        "<w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/></w:rPr><w:footnoteRef/></w:r><w:r><w:t xml:space=\"preserve\"> </w:t></w:r>"
                    } else {
                        ""
                    };
                    s.push_str(&format!(
                        "<w:p><w:pPr><w:pStyle w:val=\"FootnoteText\"/></w:pPr>{mark}{}</w:p>",
                        self.runs(&runs)
                    ));
                }
            }
            if first {
                s.push_str("<w:p><w:pPr><w:pStyle w:val=\"FootnoteText\"/></w:pPr><w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/></w:rPr><w:footnoteRef/></w:r></w:p>");
            }
            s.push_str("</w:footnote>");
        }
        self.in_note = false;
        s.push_str("</w:footnotes>");
        s
    }

    fn block(&mut self, b: &Block) -> String {
        match b {
            Block::Heading { level, runs } => format!(
                "<w:p><w:pPr><w:pStyle w:val=\"Heading{}\"/></w:pPr>{}</w:p>",
                (*level).clamp(1, 6),
                self.runs(runs)
            ),
            Block::Para {
                runs,
                align,
                quote,
            } => {
                let mut ppr = String::new();
                if *quote > 0 {
                    ppr.push_str("<w:pStyle w:val=\"Quote\"/>");
                    if *quote > 1 {
                        ppr.push_str(&format!(
                            "<w:ind w:left=\"{}\" w:right=\"720\"/>",
                            720 * u32::from(*quote)
                        ));
                    }
                }
                match align {
                    Align::Center => ppr.push_str("<w:jc w:val=\"center\"/>"),
                    Align::Right => ppr.push_str("<w:jc w:val=\"right\"/>"),
                    Align::Left => {}
                }
                self.para(&ppr, runs)
            }
            Block::Item {
                level, list, runs, ..
            } => self.para(
                &format!(
                    "<w:pStyle w:val=\"ListParagraph\"/><w:numPr><w:ilvl w:val=\"{level}\"/><w:numId w:val=\"{list}\"/></w:numPr>"
                ),
                runs,
            ),
            Block::Pre(l) => format!(
                "<w:p><w:pPr><w:pStyle w:val=\"Preformatted\"/></w:pPr>{}</w:p>",
                if l.is_empty() {
                    String::new()
                } else {
                    text_run(l, &Style::default(), None)
                }
            ),
            Block::Table(rows) => self.table(rows),
            Block::Rule => "<w:p><w:pPr><w:jc w:val=\"center\"/></w:pPr><w:r><w:t>* * *</w:t></w:r></w:p>".into(),
        }
    }

    fn para(&mut self, ppr: &str, runs: &[Run]) -> String {
        let ppr = if ppr.is_empty() {
            String::new()
        } else {
            format!("<w:pPr>{ppr}</w:pPr>")
        };
        format!("<w:p>{ppr}{}</w:p>", self.runs(runs))
    }

    fn table(&mut self, rows: &[Vec<Vec<Run>>]) -> String {
        let cols = rows.iter().map(Vec::len).max().unwrap_or(1).max(1);
        let width = TEXT_TWIPS / cols as u64;
        let mut s = format!(
            "<w:tbl><w:tblPr><w:tblStyle w:val=\"TableGrid\"/><w:tblW w:w=\"{TEXT_TWIPS}\" w:type=\"dxa\"/><w:tblLook w:val=\"04A0\" w:firstRow=\"1\" w:lastRow=\"0\" w:firstColumn=\"1\" w:lastColumn=\"0\" w:noHBand=\"0\" w:noVBand=\"1\"/></w:tblPr><w:tblGrid>"
        );
        for _ in 0..cols {
            s.push_str(&format!("<w:gridCol w:w=\"{width}\"/>"));
        }
        s.push_str("</w:tblGrid>");
        for r in rows {
            s.push_str("<w:tr>");
            for c in 0..cols {
                let runs = r.get(c).map(Vec::as_slice).unwrap_or_default();
                s.push_str(&format!(
                    "<w:tc><w:tcPr><w:tcW w:w=\"{width}\" w:type=\"dxa\"/></w:tcPr>{}</w:tc>",
                    self.para("", runs)
                ));
            }
            s.push_str("</w:tr>");
        }
        s.push_str("</w:tbl><w:p/>");
        s
    }

    /// The relationship of a link to the web.
    fn url_rel(&mut self, url: &str) -> String {
        if let Some(id) = self.urls.get(url) {
            return id.clone();
        }
        let id = format!("rId{}", 10 + self.rels.len());
        self.rels
            .push((id.clone(), "hyperlink".into(), url.into(), true));
        self.urls.insert(url.into(), id.clone());
        id
    }

    /// Runs as XML; those of one link are inside one `<w:hyperlink>`.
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
                Some(Link::Url(u)) => {
                    let id = self.url_rel(u);
                    s.push_str(&format!(
                        "<w:hyperlink r:id=\"{id}\" w:history=\"1\">{inner}</w:hyperlink>"
                    ));
                }
                Some(Link::Anchor(a)) => s.push_str(&format!(
                    "<w:hyperlink w:anchor=\"{}\" w:history=\"1\">{inner}</w:hyperlink>",
                    esc_attr(a)
                )),
                None => s.push_str(&inner),
            }
            i = j;
        }
        s
    }

    fn run(&mut self, r: &Run) -> String {
        let link = r.link.is_some().then_some("Hyperlink");
        match &r.what {
            What::Text(t) => text_run(t, &r.style, link),
            What::Break => "<w:r><w:br/></w:r>".into(),
            What::Note(n) => {
                if self.in_note {
                    text_run(&format!("[{n}]"), &r.style, None)
                } else {
                    format!(
                        "<w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/></w:rPr><w:footnoteReference w:id=\"{n}\"/></w:r>"
                    )
                }
            }
            What::Anchor(name) => {
                let id = self.id();
                format!(
                    "<w:bookmarkStart w:id=\"{id}\" w:name=\"{}\"/><w:bookmarkEnd w:id=\"{id}\"/>",
                    esc_attr(name)
                )
            }
            What::Image(name) => self.image(name),
        }
    }

    /// A picture in a run (nothing for one Word cannot show).
    fn image(&mut self, name: &str) -> String {
        if !self.images.contains_key(name) {
            let img = self.add_image(name);
            self.images.insert(name.to_string(), img);
        }
        let Some(Some(img)) = self.images.get(name) else {
            return String::new();
        };
        let (rid, cx, cy) = (img.rid.clone(), img.cx, img.cy);
        let id = self.id();
        format!(
            "<w:r><w:drawing><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\"><wp:extent cx=\"{cx}\" cy=\"{cy}\"/><wp:docPr id=\"{id}\" name=\"Picture {id}\"/><wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect=\"1\"/></wp:cNvGraphicFramePr><a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:pic><pic:nvPicPr><pic:cNvPr id=\"{id}\" name=\"Picture {id}\"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed=\"{rid}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>"
        )
    }

    fn add_image(&mut self, name: &str) -> Option<Img> {
        let res = self.book.files.iter().find(|r| r.name == name)?;
        let (data, ext) = match res.media.as_str() {
            "image/jpeg" => (res.data.clone(), "jpg"),
            "image/png" => (res.data.clone(), "png"),
            "image/gif" => (res.data.clone(), "gif"),
            _ => (super::to_png(&res.data)?, "png"),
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
        let (mut cx, mut cy) = (u64::from(w) * 9525, u64::from(h) * 9525);
        if cx > MAX_W {
            cy = cy * MAX_W / cx;
            cx = MAX_W;
        }
        if cy > MAX_H {
            cx = cx * MAX_H / cy;
            cy = MAX_H;
        }
        let n = self.media.len() + 1;
        let rid = format!("rId{}", 10 + self.rels.len());
        let file = format!("media/image{n}.{ext}");
        self.rels
            .push((rid.clone(), "image".into(), file.clone(), false));
        self.media.push((format!("word/{file}"), data));
        Some(Img {
            rid,
            cx: cx.max(1),
            cy: cy.max(1),
        })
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

/// A run of text with the look of `st` (tabs are Word's tabs).
fn text_run(t: &str, st: &Style, rstyle: Option<&str>) -> String {
    let mut rpr = String::new();
    if let Some(r) = rstyle {
        rpr.push_str(&format!("<w:rStyle w:val=\"{r}\"/>"));
    }
    if st.mono {
        rpr.push_str(
            "<w:rFonts w:ascii=\"Courier New\" w:hAnsi=\"Courier New\" w:cs=\"Courier New\"/>",
        );
    }
    if st.bold {
        rpr.push_str("<w:b/>");
    }
    if st.italic {
        rpr.push_str("<w:i/>");
    }
    if st.strike {
        rpr.push_str("<w:strike/>");
    }
    if st.underline && rstyle.is_none() {
        rpr.push_str("<w:u w:val=\"single\"/>");
    }
    if st.sup {
        rpr.push_str("<w:vertAlign w:val=\"superscript\"/>");
    } else if st.sub {
        rpr.push_str("<w:vertAlign w:val=\"subscript\"/>");
    }
    let rpr = if rpr.is_empty() {
        String::new()
    } else {
        format!("<w:rPr>{rpr}</w:rPr>")
    };
    let mut s = String::new();
    for (i, part) in t.split('\t').enumerate() {
        if i > 0 {
            s.push_str(&format!("<w:r>{rpr}<w:tab/></w:r>"));
        }
        if !part.is_empty() {
            s.push_str(&format!(
                "<w:r>{rpr}<w:t xml:space=\"preserve\">{}</w:t></w:r>",
                esc(part)
            ));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bookconv::{Chapter, Res};
    use std::io::Read;

    fn png() -> Vec<u8> {
        let img = image::RgbImage::from_pixel(40, 20, image::Rgb([200, 30, 30]));
        let mut out = Cursor::new(Vec::new());
        image::DynamicImage::from(img)
            .write_to(&mut out, image::ImageFormat::Png)
            .unwrap();
        out.into_inner()
    }

    fn book() -> Book {
        let mut b = Book::new();
        b.meta.title = "Terra Seca".into();
        b.meta.authors = vec!["Lia Marta".into()];
        b.meta.language = "pt-BR".into();
        b.meta.subjects = vec!["Conto".into()];
        b.files.push(Res {
            name: "i0001.png".into(),
            media: "image/png".into(),
            data: png(),
        });
        b.files.push(Res {
            name: "i0009.png".into(),
            media: "image/png".into(),
            data: png(),
        });
        b.cover = Some("i0009.png".into());
        b.chapters.push(Chapter {
            name: "c0001.xhtml".into(),
            title: "Um".into(),
            body: "<h1>Capítulo um</h1><p>Era <strong>uma</strong> <em>vez</em> &amp; <a href=\"https://example.org/a?b=1&amp;c=2\">site</a>.<a href=\"#n1\" epub:type=\"noteref\">1</a></p><h2 id=\"sub\">Sub</h2><p>Veja <a href=\"#sub\">acima</a>.</p><ul><li>a</li><li>b</li></ul><ol start=\"3\"><li>x</li></ol><blockquote><p>Citação</p></blockquote><table><tr><th>A</th><th>B</th></tr><tr><td>1</td><td>2</td></tr></table><p><img src=\"i0001.png\" alt=\"\"/></p><pre>a\n\tb</pre><hr/><aside epub:type=\"footnote\" id=\"n1\"><p>Nota um.</p></aside>".into(),
            ..Default::default()
        });
        b
    }

    fn unzip(bytes: &[u8]) -> HashMap<String, Vec<u8>> {
        let mut z = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut m = HashMap::new();
        for i in 0..z.len() {
            let mut f = z.by_index(i).unwrap();
            let mut v = Vec::new();
            f.read_to_end(&mut v).unwrap();
            m.insert(f.name().unwrap().into_owned(), v);
        }
        m
    }

    #[test]
    fn every_part_is_well_formed_xml_and_linked() {
        let parts = unzip(&to_docx(&book()).unwrap());
        let names: Vec<&String> = parts.keys().collect();
        for n in [
            "[Content_Types].xml",
            "_rels/.rels",
            "docProps/core.xml",
            "docProps/app.xml",
            "word/document.xml",
            "word/_rels/document.xml.rels",
            "word/styles.xml",
            "word/numbering.xml",
            "word/settings.xml",
            "word/footnotes.xml",
            "word/media/image1.png",
        ] {
            assert!(parts.contains_key(n), "{n} in {names:?}");
        }
        for (n, data) in &parts {
            if n.ends_with(".xml") || n.ends_with(".rels") {
                let s = String::from_utf8(data.clone()).unwrap();
                roxmltree::Document::parse(&s).unwrap_or_else(|e| panic!("{n}: {e}"));
            }
        }
        let doc = String::from_utf8(parts["word/document.xml"].clone()).unwrap();
        let rels = String::from_utf8(parts["word/_rels/document.xml.rels"].clone()).unwrap();
        // Every relationship id a part uses is in the relationships.
        for key in ["r:embed=\"", "r:id=\""] {
            for piece in doc.split(key).skip(1) {
                let id = piece.split('"').next().unwrap();
                assert!(rels.contains(&format!("Id=\"{id}\"")), "{id}");
            }
        }
        assert!(rels.contains("https://example.org/a?b=1&amp;c=2"));
        assert!(rels.contains("TargetMode=\"External\""));
    }

    #[test]
    fn the_document_has_what_the_book_has() {
        let parts = unzip(&to_docx(&book()).unwrap());
        let doc = String::from_utf8(parts["word/document.xml"].clone()).unwrap();
        for want in [
            "<w:pStyle w:val=\"Title\"/>",
            "<w:pStyle w:val=\"Subtitle\"/>",
            "<w:pStyle w:val=\"Heading1\"/>",
            "<w:pStyle w:val=\"Heading2\"/>",
            "<w:b/>",
            "<w:i/>",
            "<w:footnoteReference w:id=\"1\"/>",
            "w:anchor=\"bm1\"",
            "<w:bookmarkStart w:id=",
            "<w:numId w:val=\"1\"/>",
            "<w:numId w:val=\"2\"/>",
            "<w:pStyle w:val=\"Quote\"/>",
            "<w:tbl>",
            "<w:drawing>",
            "<w:tab/>",
            "<w:pStyle w:val=\"Preformatted\"/>",
            "* * *",
            "&amp;",
        ] {
            assert!(doc.contains(want), "{want}");
        }
        // The cover comes first, before the title.
        assert!(doc.find("<w:drawing>").unwrap() < doc.find("Terra Seca").unwrap());
        let num = String::from_utf8(parts["word/numbering.xml"].clone()).unwrap();
        assert!(num.contains("<w:startOverride w:val=\"3\"/>"));
        let foot = String::from_utf8(parts["word/footnotes.xml"].clone()).unwrap();
        assert!(foot.contains("Nota um."));
        assert!(foot.contains("<w:footnoteRef/>"));
        let core = String::from_utf8(parts["docProps/core.xml"].clone()).unwrap();
        assert!(core.contains("<dc:title>Terra Seca</dc:title>"));
        assert!(core.contains("<dc:creator>Lia Marta</dc:creator>"));
        assert!(core.contains("<dc:language>pt-BR</dc:language>"));
        assert!(core.contains("<cp:keywords>Conto</cp:keywords>"));
        let styles = String::from_utf8(parts["word/styles.xml"].clone()).unwrap();
        assert!(styles.contains("<w:lang w:val=\"pt-BR\"/>"));
    }

    #[test]
    fn pictures_fit_the_page_and_odd_formats_become_png() {
        let mut b = book();
        let big = image::RgbImage::from_pixel(3000, 1000, image::Rgb([1, 2, 3]));
        let mut bmp = Cursor::new(Vec::new());
        image::DynamicImage::from(big)
            .write_to(&mut bmp, image::ImageFormat::Bmp)
            .unwrap();
        b.files.push(Res {
            name: "i0002.bmp".into(),
            media: "image/bmp".into(),
            data: bmp.into_inner(),
        });
        b.chapters[0].body = "<p><img src=\"i0002.bmp\"/></p>".into();
        b.cover = None;
        let parts = unzip(&to_docx(&b).unwrap());
        assert!(parts.contains_key("word/media/image1.png"));
        let doc = String::from_utf8(parts["word/document.xml"].clone()).unwrap();
        assert!(doc.contains(&format!("<wp:extent cx=\"{MAX_W}\" cy=\"{}\"/>", MAX_W / 3)));
    }

    #[test]
    fn an_empty_book_still_makes_a_valid_document() {
        let mut b = Book::new();
        b.chapters.push(Chapter {
            name: "c0001.xhtml".into(),
            body: "<table><tr><td>x</td></tr></table>".into(),
            ..Default::default()
        });
        let parts = unzip(&to_docx(&b).unwrap());
        let doc = String::from_utf8(parts["word/document.xml"].clone()).unwrap();
        roxmltree::Document::parse(&doc).unwrap();
        assert!(doc.contains("</w:tbl><w:p/><w:sectPr>"), "{doc}");
        assert!(!parts.contains_key("word/footnotes.xml"));
    }

    /// Writes a sample EPUB in `RENOME_BOOK_PROBE/src` (see `probe_books`
    /// in `bookconv`), for checking the Word and text files with other
    /// programs.
    #[test]
    #[ignore]
    fn probe_sample() {
        let Ok(dir) = std::env::var("RENOME_BOOK_PROBE") else {
            return;
        };
        let src = Path::new(&dir).join("src");
        std::fs::create_dir_all(&src).unwrap();
        crate::bookconv::epub_out::write(&book(), &src.join("sample.epub")).unwrap();
    }
}

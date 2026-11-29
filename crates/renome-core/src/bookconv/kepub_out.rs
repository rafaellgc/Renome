//! A book written as a KEPUB (`.kepub.epub`), the EPUB Kobo's own reader
//! prefers: the same EPUB, but each file's text is cut into sentences, each
//! in a `<span class="koboSpan" id="kobo.P.S">`, inside the two `div`s
//! (`book-columns`, `book-inner`) the reader's own pagination works on.
//! With the spans the Kobo can count the reading time, show the progress of
//! a chapter, and mark and look up words; without them it opens the book
//! like any EPUB.
//!
//! The text is not changed: only wrapped. Fixed-layout pages (pictures)
//! have no text and stay as they are.

use std::path::Path;

use super::{Book, epub_out};

/// Added to the style sheet: the wrapper `div`s take no space of their own.
const CSS: &str = "\ndiv#book-inner { margin-top: 0; margin-bottom: 0; }\n";

/// Writes `book` as a KEPUB.
pub fn write(book: &Book, to: &Path) -> Result<(), String> {
    epub_out::write(&kepub_of(book), to)
}

/// The book with each chapter's text in Kobo spans.
pub fn kepub_of(book: &Book) -> Book {
    let mut b = book.clone();
    if b.fixed {
        return b;
    }
    for c in &mut b.chapters {
        if c.page.is_some() {
            continue;
        }
        c.body = spans(&c.body);
    }
    b.css.push_str(CSS);
    b
}

/// Elements that start a paragraph for the numbering of the spans.
fn block(name: &str) -> bool {
    matches!(
        name,
        "p" | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "li"
            | "div"
            | "blockquote"
            | "td"
            | "th"
            | "dt"
            | "dd"
            | "figcaption"
            | "caption"
            | "pre"
            | "aside"
            | "section"
    )
}

/// Elements whose text is not read: it stays as it is.
fn skipped(name: &str) -> bool {
    matches!(
        name,
        "script" | "style" | "svg" | "math" | "title" | "head" | "pre" | "code" | "textarea"
    )
}

/// `body` (clean XHTML) with its text in spans, inside the wrapper.
pub fn spans(body: &str) -> String {
    let mut out = String::with_capacity(body.len() * 2);
    out.push_str("<div id=\"book-columns\"><div id=\"book-inner\">");
    let mut para = 0usize;
    let mut seg = 0usize;
    // The names of the elements open that are not read.
    let mut stack: Vec<String> = Vec::new();
    let mut quiet = 0usize;
    let mut rest = body;
    while !rest.is_empty() {
        let Some(lt) = rest.find('<') else {
            text(rest, quiet > 0, para, &mut seg, &mut out);
            break;
        };
        text(&rest[..lt], quiet > 0, para, &mut seg, &mut out);
        rest = &rest[lt..];
        // A comment, CDATA or a tag, up to its end.
        let end = if rest.starts_with("<!--") {
            rest.find("-->").map(|i| i + 3)
        } else if rest.starts_with("<![CDATA[") {
            rest.find("]]>").map(|i| i + 3)
        } else {
            tag_end(rest)
        }
        .unwrap_or(rest.len());
        let tag = &rest[..end];
        out.push_str(tag);
        rest = &rest[end..];
        let Some(name) = tag_name(tag) else {
            continue;
        };
        let closing = tag.starts_with("</");
        let empty = tag.ends_with("/>");
        if closing {
            if let Some(i) = stack.iter().rposition(|n| *n == name) {
                stack.truncate(i);
                quiet = stack.len();
            }
        } else if !empty {
            if block(&name) {
                para += 1;
                seg = 0;
            }
            if skipped(&name) {
                stack.push(name);
                quiet = stack.len();
            }
        } else if block(&name) {
            para += 1;
            seg = 0;
        }
    }
    out.push_str("</div></div>");
    out
}

/// The end of the tag at the start of `s` (after its `>`), skipping `>`
/// inside quoted attribute values.
fn tag_end(s: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    for (i, c) in s.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => return Some(i + 1),
            _ => {}
        }
    }
    None
}

/// The lower case name of the element of a tag (`None`: a doctype or an
/// instruction).
fn tag_name(tag: &str) -> Option<String> {
    let t = tag.trim_start_matches('<').trim_start_matches('/');
    let name: String = t
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '-'))
        .collect();
    (!name.is_empty()).then(|| name.to_ascii_lowercase())
}

/// Text between tags: cut into sentences, each in a span, unless it is
/// only white space or not to be read.
fn text(t: &str, quiet: bool, para: usize, seg: &mut usize, out: &mut String) {
    if t.is_empty() {
        return;
    }
    if quiet || t.trim().is_empty() {
        out.push_str(t);
        return;
    }
    for piece in sentences(t) {
        if piece.trim().is_empty() {
            out.push_str(piece);
            continue;
        }
        *seg += 1;
        out.push_str(&format!(
            "<span class=\"koboSpan\" id=\"kobo.{}.{}\">{piece}</span>",
            para.max(1),
            seg
        ));
    }
}

/// `t` in sentences: each ends after `.`, `!`, `?` or `…` (and any closing
/// quotes or brackets) followed by white space, which goes with it. A
/// sentence that is only a bit of a word (an abbreviation) is not special:
/// the Kobo only needs the pieces to be small and in order.
fn sentences(t: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut seen_end = false;
    let mut chars = t.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if matches!(c, '.' | '!' | '?' | '…') {
            seen_end = true;
        } else if seen_end && matches!(c, '"' | '\'' | '”' | '’' | '»' | ')' | ']') {
            // Closing marks stay with the sentence.
        } else if seen_end && c.is_whitespace() {
            // The white space goes with the sentence, all of it.
            let mut end = i + c.len_utf8();
            while let Some(&(j, n)) = chars.peek() {
                if n.is_whitespace() {
                    end = j + n.len_utf8();
                    chars.next();
                } else {
                    break;
                }
            }
            out.push(&t[start..end]);
            start = end;
            seen_end = false;
        } else {
            seen_end = false;
        }
    }
    if start < t.len() {
        out.push(&t[start..]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bookconv::Chapter;

    fn id_of(s: &str, at: usize) -> String {
        let i = s[at..].find("id=\"kobo.").unwrap() + at + 4;
        s[i..i + s[i..].find('"').unwrap()].to_string()
    }

    #[test]
    fn sentences_are_cut_at_their_ends() {
        assert_eq!(
            sentences("Um. Dois! Três? “Quatro.” Cinco"),
            vec!["Um. ", "Dois! ", "Três? ", "“Quatro.” ", "Cinco"]
        );
        assert_eq!(sentences("Sem ponto"), vec!["Sem ponto"]);
        assert_eq!(sentences("3.14 e 2.5"), vec!["3.14 e 2.5"]);
    }

    #[test]
    fn text_is_wrapped_and_numbered() {
        let s = spans("<h1>Título</h1><p>Era uma vez. Fim.</p><p>Outra <em>coisa</em> aqui.</p>");
        assert!(s.starts_with("<div id=\"book-columns\"><div id=\"book-inner\">"));
        assert!(s.ends_with("</div></div>"));
        assert!(s.contains("<h1><span class=\"koboSpan\" id=\"kobo.1.1\">Título</span></h1>"));
        assert!(s.contains("id=\"kobo.2.1\">Era uma vez. </span>"));
        assert!(s.contains("id=\"kobo.2.2\">Fim.</span>"));
        // Text beside an inline element belongs to the same paragraph.
        assert!(s.contains("id=\"kobo.3.1\">Outra </span><em><span class=\"koboSpan\" id=\"kobo.3.2\">coisa</span></em>"));
        let first = id_of(&s, 0);
        assert_eq!(first, "kobo.1.1");
    }

    #[test]
    fn code_scripts_and_blank_text_stay_as_they_are() {
        let s = spans("<p>a</p>\n<pre>x = 1. y</pre><script>if (a.b) 1. 2</script><p> </p>");
        assert!(s.contains("<pre>x = 1. y</pre>"));
        assert!(s.contains("<script>if (a.b) 1. 2</script>"));
        assert!(s.contains("<p> </p>"));
        assert_eq!(s.matches("koboSpan").count(), 1);
    }

    #[test]
    fn attributes_with_a_greater_than_do_not_break_tags() {
        let s = spans("<p title=\"a>b\">Texto.</p>");
        assert!(s.contains(
            "<p title=\"a>b\"><span class=\"koboSpan\" id=\"kobo.1.1\">Texto.</span></p>"
        ));
    }

    #[test]
    fn written_as_an_epub_with_the_spans_and_the_text_intact() {
        let mut b = Book::new();
        b.meta.title = "Terra Seca".into();
        b.meta.authors = vec!["Lia Marta".into()];
        b.meta.language = "pt".into();
        b.chapters.push(Chapter {
            name: "c0001.xhtml".into(),
            title: "Um".into(),
            body: "<h1>Um</h1><p>Era uma vez. Fim.</p>".into(),
            ..Default::default()
        });
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a.kepub.epub");
        write(&b, &p).unwrap();
        let back = crate::bookconv::epub_in::read(&p).unwrap();
        let plain = crate::bookconv::xhtml::parse(&back.chapters[0].body);
        let mut text = String::new();
        crate::bookconv::xhtml::plain_into(&plain, &mut text);
        assert!(text.contains("Era uma vez. Fim."), "{text}");
        assert!(back.chapters[0].body.contains("koboSpan"));
        assert_eq!(back.meta.title, "Terra Seca");
        // The book itself is untouched.
        assert!(!b.chapters[0].body.contains("koboSpan"));
    }

    #[test]
    fn fixed_layout_pages_are_left_alone() {
        let mut b = Book::new();
        b.fixed = true;
        b.chapters.push(Chapter {
            name: "c0001.xhtml".into(),
            body: "<div class=\"page\"><img src=\"a.jpg\" alt=\"\"/></div>".into(),
            page: Some((100, 200)),
            ..Default::default()
        });
        let k = kepub_of(&b);
        assert_eq!(k.chapters[0].body, b.chapters[0].body);
    }
}

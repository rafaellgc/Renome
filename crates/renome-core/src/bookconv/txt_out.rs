//! A book written as plain text (UTF-8, no byte order mark): the title and
//! authors, then the book's blocks, parted by empty lines. Headings are
//! lines of their own; list items start with `•` or their number; block
//! quotes and nested lists are indented; a scene break is `* * *`; a
//! footnote is `[1]` in the text and its words after the book. Pictures,
//! the cover, colours, fonts and links' looks do not exist in plain text
//! and are left out; a link to the web keeps its address after its words.

use std::io::Write;
use std::path::Path;

use super::Book;
use super::flow::{self, Block, Flow, Link, Run, What};

/// Writes `book` as a text file.
pub fn write(book: &Book, to: &Path) -> Result<(), String> {
    let s = to_txt(book);
    let mut f = std::fs::File::create(to).map_err(|e| e.to_string())?;
    f.write_all(s.as_bytes()).map_err(|e| e.to_string())?;
    f.sync_all().map_err(|e| e.to_string())
}

pub fn to_txt(book: &Book) -> String {
    text_of(book, &flow::flow_of(book))
}

fn text_of(book: &Book, flow: &Flow) -> String {
    let mut out = Out::default();
    let m = &book.meta;
    if !m.title.trim().is_empty() {
        out.para(m.title.trim());
    }
    let authors: Vec<&str> = m
        .authors
        .iter()
        .map(|a| a.trim())
        .filter(|a| !a.is_empty())
        .collect();
    if !authors.is_empty() {
        out.para(&authors.join(", "));
    }
    // A first heading that says the title again is not written twice.
    let mut blocks: &[Block] = &flow.blocks;
    if let Some(Block::Heading { runs, .. }) = blocks.first()
        && !m.title.trim().is_empty()
        && line_of(runs).trim().to_lowercase() == m.title.trim().to_lowercase()
    {
        blocks = &blocks[1..];
    }
    out.blocks(blocks);
    for (i, note) in flow.notes.iter().enumerate() {
        let mut inner = Out::default();
        inner.blocks(note);
        let body = inner.finish();
        let mut lines = body.lines();
        let first = lines.next().unwrap_or_default();
        let mut s = format!("[{}] {first}", i + 1);
        for l in lines {
            s.push('\n');
            if !l.is_empty() {
                s.push_str("    ");
            }
            s.push_str(l);
        }
        out.para(&s);
    }
    out.finish()
}

/// The text so far, and what the last block was (lines of a list or of
/// preformatted text keep together).
#[derive(Default)]
struct Out {
    s: String,
    last: Last,
}

#[derive(Default, PartialEq, Clone, Copy)]
enum Last {
    #[default]
    Nothing,
    Para,
    Item(usize),
    Pre,
}

impl Out {
    fn gap(&mut self, together: bool) {
        if self.s.is_empty() {
            return;
        }
        self.s.push('\n');
        if !together {
            self.s.push('\n');
        }
    }

    fn para(&mut self, t: &str) {
        self.gap(false);
        self.s.push_str(t);
        self.last = Last::Para;
    }

    fn blocks(&mut self, blocks: &[Block]) {
        for b in blocks {
            match b {
                Block::Heading { runs, .. } => {
                    let t = line_of(runs);
                    if !t.trim().is_empty() {
                        self.para(t.trim());
                    }
                }
                Block::Para { runs, quote, .. } => {
                    let t = text_runs(runs);
                    if t.trim().is_empty() {
                        continue;
                    }
                    let pad = "    ".repeat(*quote as usize);
                    let t = indent(&t, &pad);
                    self.gap(false);
                    self.s.push_str(&t);
                    self.last = Last::Para;
                }
                Block::Item {
                    ordered,
                    level,
                    list,
                    number,
                    runs,
                } => {
                    let t = text_runs(runs);
                    let mark = if *ordered {
                        format!("{number}.")
                    } else {
                        "•".to_string()
                    };
                    let pad = "  ".repeat(*level as usize);
                    let cont = format!("{pad}{}", " ".repeat(mark.chars().count() + 1));
                    let mut lines = t.lines();
                    let first = lines.next().unwrap_or_default();
                    let mut s = format!("{pad}{mark} {first}");
                    for l in lines {
                        s.push('\n');
                        s.push_str(&cont);
                        s.push_str(l);
                    }
                    // The lines of a list (and of the lists inside it) keep
                    // together.
                    let key = match (*level, self.last) {
                        (0, _) | (_, Last::Para | Last::Pre | Last::Nothing) => *list,
                        (_, Last::Item(k)) => k,
                    };
                    self.gap(self.last == Last::Item(key));
                    self.s.push_str(&s);
                    self.last = Last::Item(key);
                }
                Block::Pre(l) => {
                    self.gap(self.last == Last::Pre);
                    self.s.push_str(l);
                    self.last = Last::Pre;
                }
                Block::Table(rows) => {
                    let mut lines = Vec::new();
                    for r in rows {
                        let cells: Vec<String> =
                            r.iter().map(|c| line_of(c).trim().to_string()).collect();
                        lines.push(cells.join(" | ").trim_end().to_string());
                    }
                    self.para(&lines.join("\n"));
                }
                Block::Rule => self.para("* * *"),
            }
        }
    }

    /// The text, lines without spaces at their ends, at most one empty
    /// line in a row, one line end at the end.
    fn finish(self) -> String {
        let mut out = String::with_capacity(self.s.len() + 1);
        let mut blanks = 0;
        for l in self.s.lines() {
            let l = l.trim_end();
            if l.is_empty() {
                blanks += 1;
                if blanks > 1 {
                    continue;
                }
            } else {
                blanks = 0;
            }
            out.push_str(l);
            out.push('\n');
        }
        out.truncate(out.trim_end_matches('\n').len());
        if !out.is_empty() {
            out.push('\n');
        }
        out
    }
}

fn indent(t: &str, pad: &str) -> String {
    if pad.is_empty() {
        return t.to_string();
    }
    t.lines()
        .map(|l| format!("{pad}{l}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Runs as one line (breaks are spaces).
fn line_of(runs: &[Run]) -> String {
    let t = text_runs(runs).replace('\n', " ");
    crate::text::collapse_spaces(&t)
}

/// Runs as text: a break is a line end, a note mention `[n]`, a link to
/// the web is followed by its address.
fn text_runs(runs: &[Run]) -> String {
    let mut s = String::new();
    for (i, r) in runs.iter().enumerate() {
        match &r.what {
            What::Text(t) => s.push_str(t),
            What::Break => s.push('\n'),
            What::Note(n) => s.push_str(&format!("[{n}]")),
            What::Image(_) | What::Anchor(_) => {}
        }
        if let Some(Link::Url(u)) = &r.link
            && !runs
                .get(i + 1)
                .is_some_and(|n| n.link.as_ref() == r.link.as_ref())
        {
            // The words of the whole link, to tell if they say the address.
            let words: String = runs
                .iter()
                .filter(|x| x.link.as_ref() == r.link.as_ref())
                .filter_map(|x| match &x.what {
                    What::Text(t) => Some(t.as_str()),
                    _ => None,
                })
                .collect();
            let bare = u.strip_prefix("mailto:").unwrap_or(u);
            if words.trim() != u && words.trim() != bare {
                s.push_str(&format!(" ({u})"));
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bookconv::Chapter;

    fn book(body: &str) -> Book {
        let mut b = Book::new();
        b.meta.title = "Terra Seca".into();
        b.meta.authors = vec!["Lia Marta".into(), "Rui Prado".into()];
        b.chapters.push(Chapter {
            name: "c0001.xhtml".into(),
            title: "Um".into(),
            body: body.into(),
            ..Default::default()
        });
        b
    }

    #[test]
    fn plain_text_of_a_book() {
        let t = to_txt(&book(
            "<h1>Capítulo um</h1><p>Era <em>uma</em> vez.</p><p>Segunda<br/>linha.</p><p>* * *</p><blockquote><p>Citação.</p></blockquote><ul><li>a<ul><li>b</li></ul></li><li>c</li></ul><ol><li>x</li><li>y</li></ol><pre>l1\n  l2</pre><table><tr><td>A</td><td>B</td></tr></table><hr/><p>Fim <a href=\"https://example.org\">aqui</a>.</p>",
        ));
        assert_eq!(
            t,
            "Terra Seca\n\nLia Marta, Rui Prado\n\nCapítulo um\n\nEra uma vez.\n\nSegunda\nlinha.\n\n* * *\n\n    Citação.\n\n• a\n  • b\n• c\n\n1. x\n2. y\n\nl1\n  l2\n\nA | B\n\n* * *\n\nFim aqui (https://example.org).\n"
        );
        assert!(!t.starts_with('\u{feff}'));
    }

    #[test]
    fn a_heading_that_repeats_the_title_is_not_repeated() {
        let t = to_txt(&book("<h1>terra seca</h1><p>Texto.</p>"));
        assert_eq!(t, "Terra Seca\n\nLia Marta, Rui Prado\n\nTexto.\n");
    }

    #[test]
    fn notes_come_after_the_text() {
        let t = to_txt(&book(
            "<p>Texto<a href=\"#n1\" epub:type=\"noteref\">1</a>.</p><aside epub:type=\"footnote\" id=\"n1\"><p>Primeira.</p><p>Segunda parte.</p></aside>",
        ));
        assert!(
            t.ends_with("Texto[1].\n\n[1] Primeira.\n\n    Segunda parte.\n"),
            "{t}"
        );
    }

    #[test]
    fn pictures_are_left_out_and_an_empty_book_is_empty() {
        let mut b = book("<p><img src=\"a.png\"/></p>");
        b.meta.title.clear();
        b.meta.authors.clear();
        assert_eq!(to_txt(&b), "");
    }

    #[test]
    fn written_to_a_file() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a.txt");
        write(&book("<p>Olá, mundo.</p>"), &p).unwrap();
        let bytes = std::fs::read(&p).unwrap();
        assert!(!bytes.starts_with(&[0xef, 0xbb, 0xbf]));
        assert!(String::from_utf8(bytes).unwrap().contains("Olá, mundo."));
    }
}

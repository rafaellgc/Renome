//! A book written as Markdown (UTF-8, no byte order mark): the title and
//! authors, then the book's blocks (see [`super::flow`]). Headings are `#`
//! lines, lists use `-` and numbers, block quotes `>`, tables are GitHub's
//! pipe tables, preformatted lines a fenced block, a scene break `---`,
//! a footnote `[^1]` in the text and `[^1]: …` after it. Bold, italic and
//! strike-through are `**`, `*` and `~~`; underline, superscript and
//! subscript are the HTML tags Markdown lets through. The pictures are
//! files in a folder beside (`Name.assets`), the text links to them.
//!
//! What Markdown cannot say is left out: colours, fonts, sizes, alignment,
//! margins and a cover page (the cover is the first picture).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::Book;
use super::flow::{self, Block, Flow, Link, Run, Style, What};

/// The folder the pictures of the Markdown file at `path` go in.
pub fn assets_dir(path: &Path) -> PathBuf {
    path.with_extension("assets")
}

/// Takes away what [`write()`] made (the files, then the folder when empty).
pub fn remove(made: &[PathBuf]) {
    for p in made {
        if p.is_dir() {
            let _ = std::fs::remove_dir(p);
        } else {
            let _ = std::fs::remove_file(p);
        }
    }
}

/// Writes `book` as a Markdown file at `to`, its pictures in `assets`.
/// Returns what it made besides `to`: the pictures, then their folder
/// (nothing when the book has none). Nothing is left on a failure.
pub fn write(book: &Book, to: &Path, assets: &Path) -> Result<Vec<PathBuf>, String> {
    let dir_name = assets
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "assets".into());
    let (text, used) = to_md(book, &dir_name);
    let mut made: Vec<PathBuf> = Vec::new();
    let r = (|| -> Result<(), String> {
        if !used.is_empty() {
            std::fs::create_dir(assets).map_err(|e| e.to_string())?;
            for name in &used {
                let Some(res) = book.files.iter().find(|r| &r.name == name) else {
                    continue;
                };
                let p = assets.join(name);
                std::fs::write(&p, &res.data).map_err(|e| e.to_string())?;
                made.push(p);
            }
            made.push(assets.to_path_buf());
        }
        std::fs::write(to, text.as_bytes()).map_err(|e| e.to_string())
    })();
    match r {
        Ok(()) => Ok(made),
        Err(e) => {
            if !made.iter().any(|p| p == assets) && assets.is_dir() {
                made.push(assets.to_path_buf());
            }
            remove(&made);
            let _ = std::fs::remove_file(to);
            Err(e)
        }
    }
}

/// The Markdown of `book`, and the names of the pictures it uses (they
/// are in `dir` in the links).
pub fn to_md(book: &Book, dir: &str) -> (String, BTreeSet<String>) {
    let flow = flow::flow_of(book);
    // Only the places something links to are written (a footnote's own
    // anchors would be noise).
    let mut linked: BTreeSet<String> = BTreeSet::new();
    let all = flow.blocks.iter().chain(flow.notes.iter().flatten());
    for b in all {
        for runs in runs_of(b) {
            for r in runs {
                if let Some(Link::Anchor(a)) = &r.link {
                    linked.insert(a.clone());
                }
            }
        }
    }
    let mut w = W {
        dir: dir.to_string(),
        used: BTreeSet::new(),
        linked,
    };
    let mut parts: Vec<String> = Vec::new();
    let m = &book.meta;
    if !m.title.trim().is_empty() {
        parts.push(format!("# {}", escape(m.title.trim(), false)));
    }
    let authors: Vec<String> = m
        .authors
        .iter()
        .map(|a| a.trim())
        .filter(|a| !a.is_empty())
        .map(|a| escape(a, false))
        .collect();
    if !authors.is_empty() {
        parts.push(authors.join(", "));
    }
    let mut blocks: &[Block] = &flow.blocks;
    if let Some(Block::Heading { runs, .. }) = blocks.first()
        && !m.title.trim().is_empty()
        && flow::plain(runs).trim().to_lowercase() == m.title.trim().to_lowercase()
    {
        blocks = &blocks[1..];
    }
    parts.extend(w.blocks(blocks));
    parts.extend(w.notes(&flow));
    let mut s = parts.join("\n\n");
    if !s.is_empty() {
        s.push('\n');
    }
    (s, w.used)
}

struct W {
    dir: String,
    used: BTreeSet<String>,
    /// The anchors some link points to.
    linked: BTreeSet<String>,
}

/// The runs a block holds (a table's cells each).
fn runs_of(b: &Block) -> Vec<&[Run]> {
    match b {
        Block::Heading { runs, .. } | Block::Para { runs, .. } | Block::Item { runs, .. } => {
            vec![runs.as_slice()]
        }
        Block::Table(rows) => rows.iter().flatten().map(Vec::as_slice).collect(),
        Block::Pre(_) | Block::Rule => Vec::new(),
    }
}

impl W {
    /// The blocks as paragraphs of Markdown (the lines of a list, and of
    /// a fenced block, stay together in one).
    fn blocks(&mut self, blocks: &[Block]) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut i = 0;
        while i < blocks.len() {
            match &blocks[i] {
                Block::Heading { level, runs } => {
                    let t = self.line(runs);
                    if !t.trim().is_empty() {
                        out.push(format!(
                            "{} {}",
                            "#".repeat((*level).clamp(1, 6) as usize),
                            t
                        ));
                    }
                }
                Block::Para { runs, quote, .. } => {
                    let t = self.inline(runs, true);
                    if !t.trim().is_empty() {
                        out.push(quoted(&t, *quote));
                    }
                }
                Block::Item { .. } => {
                    // All the items in a row are one list text.
                    let mut lines: Vec<String> = Vec::new();
                    while let Some(Block::Item {
                        ordered,
                        level,
                        number,
                        runs,
                        ..
                    }) = blocks.get(i)
                    {
                        let t = self.inline(runs, false);
                        let mark = if *ordered {
                            format!("{number}.")
                        } else {
                            "-".to_string()
                        };
                        let pad = "   ".repeat(*level as usize);
                        let cont = format!("{pad}{}", " ".repeat(mark.chars().count() + 1));
                        let mut ls = t.lines();
                        let first = ls.next().unwrap_or_default();
                        let mut s = format!("{pad}{mark} {first}");
                        for l in ls {
                            s.push('\n');
                            s.push_str(&cont);
                            s.push_str(l);
                        }
                        lines.push(s);
                        i += 1;
                    }
                    out.push(lines.join("\n"));
                    continue;
                }
                Block::Pre(_) => {
                    let mut lines: Vec<&str> = Vec::new();
                    while let Some(Block::Pre(l)) = blocks.get(i) {
                        lines.push(l);
                        i += 1;
                    }
                    let fence = if lines.iter().any(|l| l.contains("```")) {
                        "~~~~"
                    } else {
                        "```"
                    };
                    out.push(format!("{fence}\n{}\n{fence}", lines.join("\n")));
                    continue;
                }
                Block::Table(rows) => {
                    let t = self.table(rows);
                    if !t.is_empty() {
                        out.push(t);
                    }
                }
                Block::Rule => out.push("---".into()),
            }
            i += 1;
        }
        out
    }

    fn table(&mut self, rows: &[Vec<Vec<Run>>]) -> String {
        let width = rows.iter().map(Vec::len).max().unwrap_or(0);
        if width == 0 {
            return String::new();
        }
        let mut lines = Vec::new();
        for (n, r) in rows.iter().enumerate() {
            let mut cells: Vec<String> = r
                .iter()
                .map(|c| self.line(c).replace('|', "\\|").trim().to_string())
                .collect();
            cells.resize(width, String::new());
            lines.push(format!("| {} |", cells.join(" | ")));
            if n == 0 {
                lines.push(format!("|{}", " --- |".repeat(width)));
            }
        }
        lines.join("\n")
    }

    /// The notes after the text: `[^1]: first paragraph`, the others
    /// indented.
    fn notes(&mut self, flow: &Flow) -> Vec<String> {
        let mut out = Vec::new();
        for (i, note) in flow.notes.iter().enumerate() {
            let paras = self.blocks(note);
            let mut s = String::new();
            for (k, p) in paras.iter().enumerate() {
                if k == 0 {
                    s.push_str(&format!("[^{}]: ", i + 1));
                } else {
                    s.push_str("\n\n    ");
                }
                s.push_str(&p.replace('\n', "\n    "));
            }
            if !s.is_empty() {
                out.push(s);
            }
        }
        out
    }

    /// Runs on one line (a break is a space).
    fn line(&mut self, runs: &[Run]) -> String {
        crate::text::collapse_spaces(
            &self
                .inline(runs, false)
                .replace("\\\n", " ")
                .replace('\n', " "),
        )
    }

    /// Runs as inline Markdown. `start`: the text begins a block, so a
    /// first character that would make a list, heading or quote is
    /// escaped.
    fn inline(&mut self, runs: &[Run], start: bool) -> String {
        let mut s = String::new();
        for g in merged(runs) {
            let piece = match &g.what {
                What::Text(t) => self.styled(&escape(t, false), g.style),
                What::Break => "\\\n".to_string(),
                What::Note(n) => format!("[^{n}]"),
                What::Anchor(a) if self.linked.contains(a) => {
                    format!("<a id=\"{}\"></a>", attr(a))
                }
                What::Anchor(_) => String::new(),
                What::Image(name) => {
                    self.used.insert(name.clone());
                    format!("![]({}/{})", url(&self.dir), url(name))
                }
            };
            match (&g.link, &g.what) {
                (Some(Link::Url(u)), What::Text(_)) => {
                    s.push_str(&format!("[{piece}]({})", url(u)))
                }
                (Some(Link::Anchor(a)), What::Text(_)) => {
                    s.push_str(&format!("[{piece}](#{})", url(a)))
                }
                _ => s.push_str(&piece),
            }
        }
        let t = s.trim().to_string();
        if start { guard_start(&t) } else { t }
    }

    /// `t` (escaped) with the marks of `style` hugging its words.
    fn styled(&self, t: &str, st: Style) -> String {
        let core = t.trim();
        if core.is_empty() {
            return t.to_string();
        }
        let lead = &t[..t.len() - t.trim_start().len()];
        let tail = &t[t.trim_end().len()..];
        let mut c = core.to_string();
        if st.mono {
            c = format!("`{}`", c.replace('`', "'"));
        }
        if st.bold && st.italic {
            c = format!("***{c}***");
        } else if st.bold {
            c = format!("**{c}**");
        } else if st.italic {
            c = format!("*{c}*");
        }
        if st.strike {
            c = format!("~~{c}~~");
        }
        if st.underline {
            c = format!("<u>{c}</u>");
        }
        if st.sup {
            c = format!("<sup>{c}</sup>");
        }
        if st.sub {
            c = format!("<sub>{c}</sub>");
        }
        format!("{lead}{c}{tail}")
    }
}

/// Neighbouring text runs with the same style and link, as one.
fn merged(runs: &[Run]) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for r in runs {
        if let (Some(last), What::Text(t)) = (out.last_mut(), &r.what)
            && let What::Text(prev) = &mut last.what
            && last.style == r.style
            && last.link == r.link
        {
            prev.push_str(t);
            continue;
        }
        out.push(r.clone());
    }
    out
}

/// Every line of `t` after `> ` (`depth` times).
fn quoted(t: &str, depth: u8) -> String {
    if depth == 0 {
        return t.to_string();
    }
    let mark = "> ".repeat(depth as usize);
    t.lines()
        .map(|l| format!("{mark}{l}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Characters Markdown would read as marks are escaped.
fn escape(t: &str, _code: bool) -> String {
    let mut s = String::with_capacity(t.len());
    for c in t.chars() {
        match c {
            '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '~' | '|' => {
                s.push('\\');
                s.push(c);
            }
            _ => s.push(c),
        }
    }
    s
}

/// A block's first characters that would make it a heading, a list, a
/// quote or a rule are escaped.
fn guard_start(t: &str) -> String {
    let first = t.chars().next();
    let digits = t.chars().take_while(|c| c.is_ascii_digit()).count();
    let list_number = digits > 0 && matches!(t[digits..].chars().next(), Some('.' | ')'));
    match first {
        Some('#' | '+' | '-' | '=') => format!("\\{t}"),
        _ if list_number => format!("{}\\{}", &t[..digits], &t[digits..]),
        _ => t.to_string(),
    }
}

/// An address as a link target: what would end it is written `%xx`.
fn url(u: &str) -> String {
    let mut s = String::with_capacity(u.len());
    for c in u.chars() {
        match c {
            ' ' => s.push_str("%20"),
            '(' => s.push_str("%28"),
            ')' => s.push_str("%29"),
            '<' => s.push_str("%3C"),
            '>' => s.push_str("%3E"),
            _ => s.push(c),
        }
    }
    s
}

fn attr(a: &str) -> String {
    a.replace('"', "&quot;").replace('&', "&amp;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bookconv::{Chapter, Res};

    fn book(body: &str) -> Book {
        let mut b = Book::new();
        b.meta.title = "Terra Seca".into();
        b.meta.authors = vec!["Lia Marta".into()];
        b.chapters.push(Chapter {
            name: "c0001.xhtml".into(),
            title: "Um".into(),
            body: body.into(),
            ..Default::default()
        });
        b
    }

    #[test]
    fn a_book_as_markdown() {
        let (t, used) = to_md(
            &book(
                "<h1>Capítulo um</h1><p>Era <em>uma</em> <strong>vez</strong>.</p><p>Segunda<br/>linha.</p><blockquote><p>Citação.</p></blockquote><ul><li>a<ul><li>b</li></ul></li><li>c</li></ul><ol><li>x</li><li>y</li></ol><pre>l1\nl2</pre><table><tr><td>A</td><td>B</td></tr><tr><td>1</td><td>2</td></tr></table><hr/><p>Fim <a href=\"https://example.org/a b\">aqui</a>.</p>",
            ),
            "x.assets",
        );
        assert!(used.is_empty());
        assert!(
            t.starts_with("# Terra Seca\n\nLia Marta\n\n# Capítulo um\n\n"),
            "{t}"
        );
        assert!(t.contains("Era *uma* **vez**.\n"), "{t}");
        assert!(t.contains("Segunda\\\nlinha."), "{t}");
        assert!(t.contains("\n> Citação.\n"), "{t}");
        assert!(t.contains("- a\n   - b\n- c\n"), "{t}");
        assert!(t.contains("1. x\n2. y\n"), "{t}");
        assert!(t.contains("```\nl1\nl2\n```"), "{t}");
        assert!(t.contains("| A | B |\n| --- | --- |\n| 1 | 2 |"), "{t}");
        assert!(t.contains("\n---\n"), "{t}");
        assert!(t.contains("[aqui](https://example.org/a%20b)."), "{t}");
        assert!(t.ends_with('\n') && !t.starts_with('\u{feff}'));
    }

    #[test]
    fn marks_in_the_text_are_escaped_and_block_starts_guarded() {
        let (t, _) = to_md(
            &book(
                "<p>a*b_c [d] &lt;e&gt;</p><p>1. não é lista</p><p># não é título</p><p>- nem isto</p>",
            ),
            "x.assets",
        );
        assert!(t.contains("a\\*b\\_c \\[d\\] \\<e\\>"), "{t}");
        assert!(t.contains("\n1\\. não é lista"), "{t}");
        assert!(t.contains("\n\\# não é título"), "{t}");
        assert!(t.contains("\n\\- nem isto"), "{t}");
    }

    #[test]
    fn only_the_places_links_point_to_are_anchored() {
        let (t, _) = to_md(
            &book(
                "<p id=\"alvo\">Aqui.</p><p>Veja <a href=\"#alvo\">acima</a>.</p><p id=\"solto\">Nada.</p>",
            ),
            "x.assets",
        );
        // The flow names the places itself; one is written, not two.
        assert_eq!(t.matches("<a id=").count(), 1, "{t}");
        assert!(t.contains("></a>Aqui."), "{t}");
        let name = t
            .split("<a id=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        assert!(t.contains(&format!("[acima](#{name})")), "{t}");
    }

    #[test]
    fn a_heading_that_repeats_the_title_is_not_repeated() {
        let (t, _) = to_md(&book("<h1>terra seca</h1><p>Texto.</p>"), "x.assets");
        assert_eq!(t, "# Terra Seca\n\nLia Marta\n\nTexto.\n");
    }

    #[test]
    fn notes_come_after_the_text() {
        let (t, _) = to_md(
            &book(
                "<p>Texto<a href=\"#n1\" epub:type=\"noteref\">1</a>.</p><aside epub:type=\"footnote\" id=\"n1\"><p>Primeira.</p><p>Segunda parte.</p></aside>",
            ),
            "x.assets",
        );
        assert!(t.contains("Texto[^1]."), "{t}");
        assert!(
            t.ends_with("[^1]: Primeira.\n\n    Segunda parte.\n"),
            "{t}"
        );
    }

    #[test]
    fn pictures_go_to_the_folder_and_are_taken_away_with_it() {
        let mut b = book("<p>Veja <img src=\"i0001.png\" alt=\"\"/>.</p>");
        b.files.push(Res {
            name: "i0001.png".into(),
            media: "image/png".into(),
            data: vec![1, 2, 3],
        });
        let d = tempfile::tempdir().unwrap();
        let md = d.path().join("Livro Bom.md");
        let dir = assets_dir(&md);
        assert_eq!(dir.file_name().unwrap(), "Livro Bom.assets");
        let made = write(&b, &md, &dir).unwrap();
        assert_eq!(made, vec![dir.join("i0001.png"), dir.clone()]);
        let t = std::fs::read_to_string(&md).unwrap();
        assert!(t.contains("![](Livro%20Bom.assets/i0001.png)"), "{t}");
        assert_eq!(std::fs::read(dir.join("i0001.png")).unwrap(), vec![1, 2, 3]);
        remove(&made);
        assert!(!dir.exists());
        // A book with no pictures makes no folder.
        let md2 = d.path().join("B.md");
        let made2 = write(&book("<p>Só texto.</p>"), &md2, &assets_dir(&md2)).unwrap();
        assert!(made2.is_empty() && !assets_dir(&md2).exists());
    }
}

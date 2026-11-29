//! A book read as a flow of blocks (headings, paragraphs, list items,
//! tables…) for the formats that have no markup of their own to keep: plain
//! text and Word. Both are written from this one reading, so they agree on
//! what a heading, a list, a note or a link is.
//!
//! Footnotes (`<aside epub:type="footnote">`) are numbered in the order
//! they are first mentioned; links to places inside the book become
//! anchors; links to the web keep their address.

use std::collections::{HashMap, HashSet};

use super::Book;
use super::fb2::split_notes;
use super::xhtml::{self, Elem, Node};

/// How a run of text is written.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub sup: bool,
    pub sub: bool,
    pub mono: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Link {
    /// An address on the web (or an e-mail address).
    Url(String),
    /// A place in the book, by its anchor's name.
    Anchor(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum What {
    Text(String),
    /// A line break inside a paragraph.
    Break,
    /// A picture of the book, by its name.
    Image(String),
    /// A mention of a footnote, by its number (from 1).
    Note(usize),
    /// A place links point to, by its name.
    Anchor(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub what: What,
    pub style: Style,
    pub link: Option<Link>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Heading {
        level: u8,
        runs: Vec<Run>,
    },
    Para {
        runs: Vec<Run>,
        align: Align,
        /// How many quotes deep (block quotes, epigraphs, poems).
        quote: u8,
    },
    Item {
        ordered: bool,
        /// 0 for a list that is not inside another.
        level: u8,
        /// Which list: each `<ul>` or `<ol>` has its own number.
        list: usize,
        /// The number the item has in an ordered list.
        number: usize,
        runs: Vec<Run>,
    },
    /// One line of preformatted text.
    Pre(String),
    /// Rows of cells, each cell its runs.
    Table(Vec<Vec<Vec<Run>>>),
    /// A scene break.
    Rule,
}

/// The whole book: its blocks, and the footnotes' blocks (the first is
/// note 1).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Flow {
    pub blocks: Vec<Block>,
    pub notes: Vec<Vec<Block>>,
}

/// The text of some runs, as plain text (a break is a space).
pub fn plain(runs: &[Run]) -> String {
    let mut s = String::new();
    for r in runs {
        match &r.what {
            What::Text(t) => s.push_str(t),
            What::Break => s.push(' '),
            _ => {}
        }
    }
    s
}

/// Reads `book` as a flow. The cover is its first block when the first
/// chapter does not show it already.
pub fn flow_of(book: &Book) -> Flow {
    let mut b = Builder::new(book);
    let mut parsed: Vec<Vec<Node>> = Vec::new();
    for c in &book.chapters {
        let (body, _) = xhtml::body_of(xhtml::parse(&c.body));
        let (main, notes) = split_notes(body);
        for n in notes {
            if let Some(id) = n.attr("id").map(str::to_string) {
                if !b.note_src.contains_key(&id) {
                    b.note_order.push(id.clone());
                }
                b.note_src.insert(id, n);
            }
        }
        parsed.push(main);
    }
    for (c, nodes) in book.chapters.iter().zip(&parsed) {
        b.defined.insert(format!("file:{}", c.name));
        scan(nodes, &mut b.defined, &mut b.linked);
    }
    for n in b.note_src.values() {
        scan(&n.kids, &mut b.defined, &mut b.linked);
    }
    if let Some(cover) = &book.cover {
        let shown = book
            .chapters
            .first()
            .is_some_and(|f| f.body.contains(&format!("\"{cover}\"")));
        if !shown && !book.fixed {
            b.blocks.push(Block::Para {
                runs: vec![Run {
                    what: What::Image(cover.clone()),
                    style: Style::default(),
                    link: None,
                }],
                align: Align::Center,
                quote: 0,
            });
        }
    }
    for (c, nodes) in book.chapters.iter().zip(&parsed) {
        b.pending_for(&format!("file:{}", c.name));
        let title = c.title.trim();
        let has_text = !nodes_plain(nodes).trim().is_empty();
        if has_text
            && !title.is_empty()
            && title != book.meta.title.trim()
            && !first_is_heading(nodes)
        {
            b.heading(1, vec![text_run(title)]);
        }
        b.walk(nodes, 0, Align::Left);
    }
    b.finish()
}

fn text_run(t: &str) -> Run {
    Run {
        what: What::Text(t.into()),
        style: Style::default(),
        link: None,
    }
}

fn nodes_plain(nodes: &[Node]) -> String {
    let mut s = String::new();
    xhtml::plain_into(nodes, &mut s);
    s
}

/// Whether the first thing in `nodes` is a heading.
fn first_is_heading(nodes: &[Node]) -> bool {
    for n in nodes {
        match n {
            Node::Text(t) if t.trim().is_empty() => continue,
            Node::Elem(e) if heading_level(&e.name).is_some() => return true,
            Node::Elem(e)
                if matches!(
                    e.name.as_str(),
                    "div" | "section" | "article" | "header" | "main" | "body"
                ) =>
            {
                return first_is_heading(&e.kids);
            }
            _ => return false,
        }
    }
    false
}

fn heading_level(name: &str) -> Option<u8> {
    match name {
        "h1" => Some(1),
        "h2" => Some(2),
        "h3" => Some(3),
        "h4" => Some(4),
        "h5" => Some(5),
        "h6" => Some(6),
        _ => None,
    }
}

/// Collects the ids the book defines and the places its links point to.
fn scan(nodes: &[Node], defined: &mut HashSet<String>, linked: &mut HashSet<String>) {
    for n in nodes {
        let Node::Elem(e) = n else { continue };
        if let Some(id) = e.attr("id") {
            defined.insert(format!("#{id}"));
        }
        if e.name == "a"
            && let Some(k) = e.attr("href").and_then(link_key)
        {
            linked.insert(k);
        }
        scan(&e.kids, defined, linked);
    }
}

fn external(h: &str) -> bool {
    h.contains("://")
        || h.to_ascii_lowercase().starts_with("mailto:")
        || h.to_ascii_lowercase().starts_with("tel:")
}

/// Where a link inside the book points: `#id` for an id, `file:name` for
/// a chapter.
fn link_key(href: &str) -> Option<String> {
    let h = href.trim();
    if h.is_empty() {
        return None;
    }
    if let Some(f) = h.strip_prefix('#') {
        return (!f.is_empty()).then(|| format!("#{f}"));
    }
    if external(h) {
        return None;
    }
    let (file, frag) = h.split_once('#').unwrap_or((h, ""));
    if !frag.is_empty() {
        return Some(format!("#{frag}"));
    }
    let base = file.rsplit('/').next().unwrap_or(file);
    (!base.is_empty()).then(|| format!("file:{base}"))
}

/// The address of a link to the web.
fn url_of(href: &str) -> Option<String> {
    let h = href.trim();
    let l = h.to_ascii_lowercase();
    (l.starts_with("http://")
        || l.starts_with("https://")
        || l.starts_with("ftp://")
        || l.starts_with("mailto:"))
    .then(|| h.to_string())
}

struct ItemCtx {
    ordered: bool,
    level: u8,
    list: usize,
    number: usize,
}

struct Builder {
    /// Picture file names by their last path part.
    images: HashMap<String, String>,
    note_src: HashMap<String, Elem>,
    note_order: Vec<String>,
    note_nums: HashMap<String, usize>,
    note_queue: Vec<String>,
    defined: HashSet<String>,
    linked: HashSet<String>,
    anchors: HashMap<String, String>,
    pending: Vec<String>,
    blocks: Vec<Block>,
    list_n: usize,
    depth: u8,
    item: Option<ItemCtx>,
    in_note: bool,
    notes_out: Vec<Vec<Block>>,
}

impl Builder {
    fn new(book: &Book) -> Self {
        let mut images = HashMap::new();
        for r in &book.files {
            if r.media.starts_with("image/") {
                images.insert(last_part(&r.name), r.name.clone());
            }
        }
        Builder {
            images,
            note_src: HashMap::new(),
            note_order: Vec::new(),
            note_nums: HashMap::new(),
            note_queue: Vec::new(),
            defined: HashSet::new(),
            linked: HashSet::new(),
            anchors: HashMap::new(),
            pending: Vec::new(),
            blocks: Vec::new(),
            list_n: 0,
            depth: 0,
            item: None,
            in_note: false,
            notes_out: Vec::new(),
        }
    }

    fn finish(mut self) -> Flow {
        // Notes in the order they were mentioned; a note mentioned by
        // another note is mentioned after it.
        let mut at = 0;
        while at < self.note_queue.len() {
            let id = self.note_queue[at].clone();
            at += 1;
            let blocks = self.note_blocks(&id);
            self.notes_out.push(blocks);
        }
        // Notes nothing mentions stay in the text, at the end.
        let rest: Vec<String> = self
            .note_order
            .iter()
            .filter(|id| !self.note_nums.contains_key(*id))
            .cloned()
            .collect();
        for id in rest {
            let blocks = self.note_blocks(&id);
            self.blocks.extend(blocks);
        }
        Flow {
            blocks: self.blocks,
            notes: self.notes_out,
        }
    }

    /// The blocks of a note's body (its link back dropped).
    fn note_blocks(&mut self, id: &str) -> Vec<Block> {
        let Some(mut e) = self.note_src.get(id).cloned() else {
            return Vec::new();
        };
        strip_backlinks(&mut e.kids);
        let saved = std::mem::take(&mut self.blocks);
        let saved_item = self.item.take();
        let was = std::mem::replace(&mut self.in_note, true);
        self.walk(&e.kids, 0, Align::Left);
        self.in_note = was;
        self.item = saved_item;
        std::mem::replace(&mut self.blocks, saved)
    }

    /// The name of the anchor for a place (made once).
    fn anchor_name(&mut self, key: &str) -> String {
        let n = self.anchors.len() + 1;
        self.anchors
            .entry(key.to_string())
            .or_insert_with(|| format!("bm{n}"))
            .clone()
    }

    /// An anchor to put at the next block, when links point to `key`.
    fn pending_for(&mut self, key: &str) {
        if self.linked.contains(key) {
            let n = self.anchor_name(key);
            self.pending.push(n);
        }
    }

    fn anchor_runs(&mut self) -> Vec<Run> {
        std::mem::take(&mut self.pending)
            .into_iter()
            .map(|n| Run {
                what: What::Anchor(n),
                style: Style::default(),
                link: None,
            })
            .collect()
    }

    fn heading(&mut self, level: u8, runs: Vec<Run>) {
        let mut runs = tidy_runs(runs);
        if !has_content(&runs) {
            self.keep_anchors(&runs);
            return;
        }
        let mut all = self.anchor_runs();
        all.append(&mut runs);
        self.blocks.push(Block::Heading { level, runs: all });
    }

    /// Anchors of runs that hold nothing else wait for the next block.
    fn keep_anchors(&mut self, runs: &[Run]) {
        for r in runs {
            if let What::Anchor(n) = &r.what {
                self.pending.push(n.clone());
            }
        }
    }

    /// Writes the loose runs as a paragraph (or the open list item).
    fn flush(&mut self, loose: &mut Vec<Run>, quote: u8, align: Align) {
        let runs = tidy_runs(std::mem::take(loose));
        if !has_content(&runs) {
            self.keep_anchors(&runs);
            return;
        }
        let mut all = self.anchor_runs();
        all.extend(runs);
        match self.item.take() {
            Some(i) => self.blocks.push(Block::Item {
                ordered: i.ordered,
                level: i.level,
                list: i.list,
                number: i.number,
                runs: all,
            }),
            None => self.blocks.push(Block::Para {
                runs: all,
                align,
                quote,
            }),
        }
    }

    /// Nodes as blocks: loose text and inline elements make paragraphs.
    fn walk(&mut self, nodes: &[Node], quote: u8, align: Align) {
        let mut loose: Vec<Run> = Vec::new();
        for n in nodes {
            match n {
                Node::Text(t) => push_text(&mut loose, t, Style::default(), None),
                Node::Elem(e) if is_inline(e) => {
                    self.inline_elem(e, Style::default(), None, &mut loose)
                }
                Node::Elem(e) => {
                    self.flush(&mut loose, quote, align);
                    self.block(e, quote, align);
                }
            }
        }
        self.flush(&mut loose, quote, align);
    }

    fn block(&mut self, e: &Elem, quote: u8, align: Align) {
        if let Some(id) = e.attr("id") {
            self.pending_for(&format!("#{id}"));
        }
        let align = align_of(e, align);
        let name = e.name.as_str();
        if let Some(level) = heading_level(name) {
            let mut runs = Vec::new();
            self.inline_kids(&e.kids, Style::default(), None, &mut runs);
            self.heading(level, runs);
            return;
        }
        match name {
            "script" | "style" | "head" | "title" => {}
            "ul" | "ol" => self.list(e, quote, align),
            "li" => {
                self.list_n += 1;
                self.item = Some(ItemCtx {
                    ordered: false,
                    level: self.depth.min(8),
                    list: self.list_n,
                    number: 1,
                });
                self.walk(&e.kids, quote, align);
                self.item = None;
            }
            "pre" | "listing" | "xmp" | "plaintext" => {
                let text = e.plain();
                let mut lines: Vec<&str> = text.split('\n').collect();
                while lines.last().is_some_and(|l| l.trim().is_empty()) {
                    lines.pop();
                }
                for l in lines {
                    self.blocks
                        .push(Block::Pre(l.trim_end_matches('\r').to_string()));
                }
            }
            "hr" => self.blocks.push(Block::Rule),
            "table" => self.table(e),
            "blockquote" | "dd" => self.walk(&e.kids, quote.saturating_add(1), align),
            _ => {
                let cls = e.attr("class").unwrap_or_default();
                let deeper = ["poem", "epigraph", "cite"]
                    .iter()
                    .any(|c| cls.split_whitespace().any(|x| x == *c));
                let q = if deeper {
                    quote.saturating_add(1)
                } else {
                    quote
                };
                self.walk(&e.kids, q, align);
            }
        }
    }

    fn list(&mut self, e: &Elem, quote: u8, align: Align) {
        let ordered = e.name == "ol";
        self.list_n += 1;
        let list = self.list_n;
        let mut number: usize = e
            .attr("start")
            .and_then(|s| s.trim().parse().ok())
            .filter(|n| *n > 0)
            .unwrap_or(1);
        let level = self.depth.min(8);
        self.depth += 1;
        for k in &e.kids {
            let Node::Elem(x) = k else { continue };
            if x.name == "li" {
                if let Some(id) = x.attr("id") {
                    self.pending_for(&format!("#{id}"));
                }
                self.item = Some(ItemCtx {
                    ordered,
                    level,
                    list,
                    number,
                });
                self.walk(&x.kids, quote, align);
                self.item = None;
                number += 1;
            } else {
                self.block(x, quote, align);
            }
        }
        self.depth -= 1;
    }

    fn table(&mut self, e: &Elem) {
        for k in &e.kids {
            if let Node::Elem(c) = k
                && c.name == "caption"
            {
                self.walk(&c.kids, 0, Align::Center);
            }
        }
        let mut rows: Vec<Vec<Vec<Run>>> = Vec::new();
        self.rows(&e.kids, &mut rows);
        if rows.iter().all(|r| r.iter().all(|c| !has_content(c))) {
            return;
        }
        self.blocks.push(Block::Table(rows));
    }

    fn rows(&mut self, nodes: &[Node], rows: &mut Vec<Vec<Vec<Run>>>) {
        for n in nodes {
            let Node::Elem(x) = n else { continue };
            match x.name.as_str() {
                "thead" | "tbody" | "tfoot" => self.rows(&x.kids, rows),
                "tr" => {
                    let mut cells = Vec::new();
                    for c in &x.kids {
                        let Node::Elem(cell) = c else { continue };
                        if matches!(cell.name.as_str(), "td" | "th") {
                            let mut runs = Vec::new();
                            let st = Style {
                                bold: cell.name == "th",
                                ..Style::default()
                            };
                            self.inline_kids(&cell.kids, st, None, &mut runs);
                            cells.push(tidy_runs(runs));
                        }
                    }
                    if !cells.is_empty() {
                        rows.push(cells);
                    }
                }
                _ => {}
            }
        }
    }

    fn inline_kids(&mut self, nodes: &[Node], st: Style, link: Option<Link>, out: &mut Vec<Run>) {
        for n in nodes {
            match n {
                Node::Text(t) => push_text(out, t, st, link.clone()),
                Node::Elem(e) => self.inline_elem(e, st, link.clone(), out),
            }
        }
    }

    /// The picture a `src` names, by its name in the book.
    fn image_of(&self, src: &str) -> Option<String> {
        let s = src.split(['#', '?']).next().unwrap_or(src);
        self.images.get(&last_part(s)).cloned()
    }

    fn inline_elem(&mut self, e: &Elem, st: Style, link: Option<Link>, out: &mut Vec<Run>) {
        if let Some(id) = e.attr("id") {
            let key = format!("#{id}");
            if self.linked.contains(&key) {
                let n = self.anchor_name(&key);
                out.push(Run {
                    what: What::Anchor(n),
                    style: Style::default(),
                    link: None,
                });
            }
        }
        let name = e.name.as_str();
        match name {
            "script" | "style" | "head" | "title" => return,
            "br" => {
                out.push(Run {
                    what: What::Break,
                    style: st,
                    link,
                });
                return;
            }
            "img" | "image" => {
                let src = e
                    .attr("src")
                    .or_else(|| e.attr("xlink:href"))
                    .or_else(|| e.attr("href"));
                if let Some(n) = src.and_then(|s| self.image_of(s)) {
                    out.push(Run {
                        what: What::Image(n),
                        style: st,
                        link,
                    });
                }
                return;
            }
            "a" => {
                if let Some(href) = e.attr("href") {
                    let key = link_key(href);
                    let note = key
                        .as_deref()
                        .and_then(|k| k.strip_prefix('#'))
                        .filter(|id| self.note_src.contains_key(*id))
                        .map(str::to_string);
                    if let Some(id) = note
                        && !self.in_note
                    {
                        let n = match self.note_nums.get(&id) {
                            Some(n) => *n,
                            None => {
                                let n = self.note_nums.len() + 1;
                                self.note_nums.insert(id.clone(), n);
                                self.note_queue.push(id);
                                n
                            }
                        };
                        out.push(Run {
                            what: What::Note(n),
                            style: Style::default(),
                            link: None,
                        });
                        return;
                    }
                    let l = match (url_of(href), &key) {
                        (Some(u), _) => Some(Link::Url(u)),
                        (None, Some(k)) if self.defined.contains(k) => {
                            Some(Link::Anchor(self.anchor_name(k)))
                        }
                        _ => None,
                    };
                    self.inline_kids(&e.kids, st, l.or(link), out);
                    return;
                }
            }
            _ => {}
        }
        let st = style_of(e, st);
        if xhtml::is_block(name) {
            // A block inside a line of text (a table cell, a heading).
            if !matches!(
                out.last(),
                None | Some(Run {
                    what: What::Break,
                    ..
                })
            ) {
                out.push(Run {
                    what: What::Break,
                    style: st,
                    link: link.clone(),
                });
            }
            self.inline_kids(&e.kids, st, link.clone(), out);
            out.push(Run {
                what: What::Break,
                style: st,
                link,
            });
        } else {
            self.inline_kids(&e.kids, st, link, out);
        }
    }
}

fn last_part(s: &str) -> String {
    s.rsplit('/').next().unwrap_or(s).to_string()
}

fn is_inline(e: &Elem) -> bool {
    !xhtml::is_block(&e.name)
}

fn align_of(e: &Elem, inherited: Align) -> Align {
    let cls = e.attr("class").unwrap_or_default();
    let style = e
        .attr("style")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .replace(' ', "");
    if e.name == "center"
        || cls.split_whitespace().any(|c| c == "center")
        || style.contains("text-align:center")
    {
        Align::Center
    } else if cls.split_whitespace().any(|c| c == "right") || style.contains("text-align:right") {
        Align::Right
    } else if style.contains("text-align:left") || style.contains("text-align:justify") {
        Align::Left
    } else {
        inherited
    }
}

/// What an element adds to how its text is written.
fn style_of(e: &Elem, mut st: Style) -> Style {
    match e.name.as_str() {
        "b" | "strong" => st.bold = true,
        "i" | "em" | "cite" | "dfn" | "var" => st.italic = true,
        "u" | "ins" => st.underline = true,
        "s" | "strike" | "del" => st.strike = true,
        "sup" => st.sup = true,
        "sub" => st.sub = true,
        "code" | "kbd" | "samp" | "tt" => st.mono = true,
        _ => {}
    }
    if let Some(s) = e.attr("style") {
        let s = s.to_ascii_lowercase().replace(' ', "");
        if s.contains("font-weight:bold")
            || s.contains("font-weight:bolder")
            || s.contains("font-weight:700")
        {
            st.bold = true;
        }
        if s.contains("font-style:italic") || s.contains("font-style:oblique") {
            st.italic = true;
        }
        if s.contains("text-decoration:underline") {
            st.underline = true;
        }
        if s.contains("line-through") {
            st.strike = true;
        }
        if s.contains("vertical-align:super") {
            st.sup = true;
        }
        if s.contains("vertical-align:sub") {
            st.sub = true;
        }
    }
    st
}

/// Adds text, its white space as a browser shows it (runs of spaces and
/// line ends are one space; none at the start of a paragraph).
fn push_text(out: &mut Vec<Run>, t: &str, st: Style, link: Option<Link>) {
    let mut last_space = match out.last() {
        Some(Run {
            what: What::Text(p),
            ..
        }) => p.ends_with(' '),
        Some(Run {
            what: What::Break, ..
        })
        | None => true,
        _ => false,
    };
    let mut s = String::with_capacity(t.len());
    for ch in t.chars() {
        if matches!(ch, ' ' | '\n' | '\t' | '\r') {
            if !last_space {
                s.push(' ');
                last_space = true;
            }
        } else {
            s.push(ch);
            last_space = false;
        }
    }
    if s.is_empty() {
        return;
    }
    if let Some(Run {
        what: What::Text(p),
        style,
        link: l,
    }) = out.last_mut()
        && *style == st
        && *l == link
    {
        p.push_str(&s);
        return;
    }
    out.push(Run {
        what: What::Text(s),
        style: st,
        link,
    });
}

/// Runs without the breaks and spaces at their ends, and without empty
/// texts.
fn tidy_runs(mut runs: Vec<Run>) -> Vec<Run> {
    runs.retain(|r| !matches!(&r.what, What::Text(t) if t.is_empty()));
    let is_break = |r: &Run| matches!(r.what, What::Break);
    while runs.last().is_some_and(is_break) {
        runs.pop();
    }
    let lead = runs
        .iter()
        .position(|r| !matches!(r.what, What::Break | What::Anchor(_)))
        .unwrap_or(runs.len());
    // Breaks at the start are dropped, anchors there stay.
    let mut i = 0;
    runs.retain(|r| {
        let keep = !(i < lead && is_break(r));
        i += 1;
        keep
    });
    if let Some(Run {
        what: What::Text(t),
        ..
    }) = runs.iter_mut().find(|r| !matches!(r.what, What::Anchor(_)))
    {
        *t = t.trim_start().to_string();
    }
    if let Some(Run {
        what: What::Text(t),
        ..
    }) = runs.last_mut()
    {
        *t = t.trim_end().to_string();
    }
    runs.retain(|r| !matches!(&r.what, What::Text(t) if t.is_empty()));
    runs
}

fn has_content(runs: &[Run]) -> bool {
    runs.iter().any(|r| match &r.what {
        What::Image(_) | What::Note(_) => true,
        What::Text(t) => !t.trim().is_empty(),
        _ => false,
    })
}

/// A note's link back to the text (`↑`, its number) is not part of it.
fn strip_backlinks(nodes: &mut Vec<Node>) {
    nodes.retain(|n| match n {
        Node::Elem(e) if e.name == "a" => {
            let t = e.plain();
            let t = t.trim();
            let mark = t.chars().count() <= 3
                && !t.chars().any(char::is_alphabetic)
                && e.attr("href").is_some_and(|h| h.contains('#'));
            !mark
        }
        _ => true,
    });
    for n in nodes.iter_mut() {
        if let Node::Elem(e) = n {
            strip_backlinks(&mut e.kids);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bookconv::{Chapter, Res};

    fn book(body: &str) -> Book {
        let mut b = Book::new();
        b.chapters.push(Chapter {
            name: "c0001.xhtml".into(),
            title: "Um".into(),
            body: body.into(),
            ..Default::default()
        });
        b
    }

    fn text(blocks: &[Block]) -> Vec<String> {
        blocks
            .iter()
            .map(|b| match b {
                Block::Heading { level, runs } => format!("h{level}:{}", plain(runs)),
                Block::Para { runs, quote, .. } => format!("p{quote}:{}", plain(runs)),
                Block::Item {
                    ordered,
                    level,
                    number,
                    runs,
                    ..
                } => format!(
                    "li{level}{}{number}:{}",
                    if *ordered { "o" } else { "u" },
                    plain(runs)
                ),
                Block::Pre(l) => format!("pre:{l}"),
                Block::Table(r) => format!("table:{}", r.len()),
                Block::Rule => "rule".into(),
            })
            .collect()
    }

    #[test]
    fn blocks_of_a_chapter() {
        let f = flow_of(&book(
            "<h1>Título</h1><p>Um <em>dois</em>\n  três.</p><blockquote><p>Citação</p></blockquote><ul><li>a<ul><li>b</li></ul></li><li>c</li></ul><ol start=\"3\"><li>x</li></ol><hr/><pre>l1\n  l2\n</pre>",
        ));
        assert_eq!(
            text(&f.blocks),
            [
                "h1:Título",
                "p0:Um dois três.",
                "p1:Citação",
                "li0u1:a",
                "li1u1:b",
                "li0u2:c",
                "li0o3:x",
                "rule",
                "pre:l1",
                "pre:  l2"
            ]
        );
    }

    #[test]
    fn a_chapter_without_a_heading_gets_its_title() {
        let f = flow_of(&book("<p>Texto.</p>"));
        assert_eq!(text(&f.blocks), ["h1:Um", "p0:Texto."]);
        // Not when it starts with one, nor when it has no text.
        let f = flow_of(&book("<div><h2>Já tem</h2></div><p>Texto.</p>"));
        assert_eq!(text(&f.blocks)[0], "h2:Já tem");
        let f = flow_of(&book("<div><br/></div>"));
        assert!(f.blocks.is_empty());
    }

    #[test]
    fn styles_links_and_notes() {
        let f = flow_of(&book(
            "<h1>T</h1><p><strong>forte</strong> <a href=\"https://example.org/x\">site</a> fim<a href=\"#n1\" epub:type=\"noteref\">1</a>.</p><aside epub:type=\"footnote\" id=\"n1\"><p>Nota um. <a href=\"#r1\">↑</a></p></aside><aside epub:type=\"footnote\" id=\"n2\"><p>Solta.</p></aside>",
        ));
        let Block::Para { runs, .. } = &f.blocks[1] else {
            panic!("{:?}", f.blocks)
        };
        assert!(runs[0].style.bold);
        assert_eq!(
            runs[2].link,
            Some(Link::Url("https://example.org/x".into()))
        );
        assert!(runs.iter().any(|r| r.what == What::Note(1)));
        // The mentioned note is note 1, its link back dropped; the loose
        // one stays in the text at the end.
        assert_eq!(f.notes.len(), 1);
        assert_eq!(text(&f.notes[0]), ["p0:Nota um."]);
        assert_eq!(text(&f.blocks).last().unwrap(), "p0:Solta.");
    }

    #[test]
    fn links_inside_the_book_become_anchors() {
        let mut b =
            book("<p id=\"a\">Alvo</p><p><a href=\"#a\">vai</a> <a href=\"#nao\">não</a></p>");
        b.chapters[0].title.clear();
        b.chapters.push(Chapter {
            name: "c0002.xhtml".into(),
            body: "<p><a href=\"c0001.xhtml#a\">outro</a> <a href=\"c0001.xhtml\">capítulo</a></p>"
                .into(),
            ..Default::default()
        });
        let f = flow_of(&b);
        let anchor = |b: &Block| match b {
            Block::Para { runs, .. } => runs
                .iter()
                .filter_map(|r| match &r.what {
                    What::Anchor(n) => Some(n.clone()),
                    _ => None,
                })
                .collect::<Vec<_>>(),
            _ => vec![],
        };
        let links = |b: &Block| match b {
            Block::Para { runs, .. } => runs
                .iter()
                .filter_map(|r| r.link.clone())
                .collect::<Vec<_>>(),
            _ => vec![],
        };
        // The chapter's start (bm1) and the paragraph (bm2) are where
        // the links point.
        assert_eq!(anchor(&f.blocks[0]), ["bm1", "bm2"]);
        assert_eq!(links(&f.blocks[1]), [Link::Anchor("bm2".into())]);
        assert_eq!(
            links(&f.blocks[2]),
            [Link::Anchor("bm2".into()), Link::Anchor("bm1".into())]
        );
    }

    #[test]
    fn pictures_and_the_cover() {
        let mut b = book("<p>Texto <img src=\"../img/i0001.png\" alt=\"\"/></p>");
        b.files.push(Res {
            name: "i0001.png".into(),
            media: "image/png".into(),
            data: vec![],
        });
        b.files.push(Res {
            name: "i0002.jpg".into(),
            media: "image/jpeg".into(),
            data: vec![],
        });
        b.cover = Some("i0002.jpg".into());
        let f = flow_of(&b);
        let Block::Para { runs, .. } = &f.blocks[0] else {
            panic!()
        };
        assert_eq!(runs[0].what, What::Image("i0002.jpg".into()));
        let Block::Para { runs, .. } = &f.blocks[2] else {
            panic!("{:?}", f.blocks)
        };
        assert!(
            runs.iter()
                .any(|r| r.what == What::Image("i0001.png".into()))
        );
    }

    #[test]
    fn tables_and_breaks() {
        let f = flow_of(&book(
            "<table><tr><th>A</th><th>B</th></tr><tr><td>1<br/>2</td><td></td></tr></table>",
        ));
        let Block::Table(rows) = &f.blocks[1] else {
            panic!("{:?}", f.blocks)
        };
        assert_eq!(rows.len(), 2);
        assert!(rows[0][0][0].style.bold);
        assert_eq!(rows[1][0].len(), 3);
    }
}

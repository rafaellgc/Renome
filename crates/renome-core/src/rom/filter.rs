//! Which games of the DATs are looked at: a few lines of terms, so a
//! collection of one region, or of games with a word in the name, can be
//! checked without the rest of the DAT counting as missing.
//!
//! One term per line. Plain text: the game's name has it (capitals do
//! not matter). `/expression/`: the name matches the regular
//! expression. `region:Europe`: the name has `(…Europe…)` among its
//! parenthesised tags (the tags are split at commas). `lang:Pt`: the same
//! for the language codes of a tag (`(En,Pt)`). `category:demo`: the
//! game is of a kind (`demo`, `beta`, `proto`, `sample`, `unlicensed`,
//! `homebrew`, `aftermarket`, `pirate`, `debug`, `program`, `bios`,
//! `device`, `baddump`). `only:retail` leaves out every kind that is not a
//! regular release. A leading `-` leaves out what the term matches. A game
//! stays when it matches any term that includes (or there is none) and
//! no term that leaves out.
//!
//! One game of each family (`single`): after the terms, only the best
//! game of each parent and its clones stays. The best is the one the
//! `prefer:` lines like most, in the order they are written: `prefer:region:Europe,USA`
//! (earlier is better), `prefer:lang:Pt,En`, `prefer:newest`,
//! `prefer:oldest`, `prefer:verified`, `prefer:good` (no bad dump),
//! `prefer:retail`, `prefer:parent`, `prefer:/expression/`. A tie keeps
//! the first in the DAT.

use std::collections::{HashMap, HashSet};

use regex::{Regex, RegexBuilder};

use super::dat::{Dat, Entry, Status};

/// A kind of game that is not a regular release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Category {
    Demo,
    Beta,
    Proto,
    Sample,
    Unlicensed,
    Homebrew,
    Aftermarket,
    Pirate,
    Debug,
    Program,
    Bios,
    Device,
    BadDump,
}

const NON_RETAIL: [Category; 13] = [
    Category::Demo,
    Category::Beta,
    Category::Proto,
    Category::Sample,
    Category::Unlicensed,
    Category::Homebrew,
    Category::Aftermarket,
    Category::Pirate,
    Category::Debug,
    Category::Program,
    Category::Bios,
    Category::Device,
    Category::BadDump,
];

impl Category {
    fn parse(word: &str) -> Option<Category> {
        Some(match word.trim().to_lowercase().as_str() {
            "demo" => Category::Demo,
            "beta" => Category::Beta,
            "proto" | "prototype" => Category::Proto,
            "sample" => Category::Sample,
            "unl" | "unlicensed" => Category::Unlicensed,
            "homebrew" => Category::Homebrew,
            "aftermarket" => Category::Aftermarket,
            "pirate" => Category::Pirate,
            "debug" => Category::Debug,
            "program" => Category::Program,
            "bios" => Category::Bios,
            "device" => Category::Device,
            "baddump" | "bad" => Category::BadDump,
            _ => return None,
        })
    }
}

/// What a DAT says about its games as a whole: the BIOS sets and the
/// devices other games name.
struct Context {
    bios: HashSet<String>,
    devices: HashSet<String>,
}

impl Context {
    fn of(dat: &Dat) -> Context {
        let mut bios = HashSet::new();
        let mut devices = HashSet::new();
        for e in &dat.entries {
            if let Some(b) = &e.bios_of {
                bios.insert(b.clone());
            }
            devices.extend(e.devices.iter().cloned());
        }
        Context { bios, devices }
    }

    fn is(&self, c: Category, e: &Entry) -> bool {
        let starts = |w: &str| tags(&e.name).any(|t| t.starts_with(w));
        match c {
            Category::Demo => starts("demo"),
            Category::Beta => starts("beta"),
            Category::Proto => starts("proto"),
            Category::Sample => starts("sample"),
            Category::Unlicensed => tags(&e.name).any(|t| t == "unl" || t == "unlicensed"),
            Category::Homebrew => starts("homebrew"),
            Category::Aftermarket => starts("aftermarket"),
            Category::Pirate => starts("pirate"),
            Category::Debug => starts("debug"),
            Category::Program => tags(&e.name).any(|t| t == "program"),
            Category::Bios => {
                e.is_bios
                    || self.bios.contains(&e.name)
                    || e.name.to_lowercase().starts_with("[bios]")
                    || tags(&e.name).any(|t| t == "bios")
            }
            Category::Device => e.is_device || self.devices.contains(&e.name),
            Category::BadDump => {
                e.items.iter().any(|i| i.status == Status::BadDump)
                    || e.name.contains("[b]")
                    || tags(&e.name).any(|t| t == "bad dump")
            }
        }
    }
}

enum Test {
    Text(String),
    Pattern(Regex),
    Region(String),
    Lang(String),
    Category(Category),
}

struct Term {
    test: Test,
    out: bool,
}

/// One liking of the choice of one game per family.
enum Prefer {
    Regions(Vec<String>),
    Langs(Vec<String>),
    Newest,
    Oldest,
    Verified,
    Good,
    Retail,
    Parent,
    Pattern(Regex),
}

#[derive(Default)]
pub struct Filter {
    terms: Vec<Term>,
    single: bool,
    prefer: Vec<Prefer>,
}

impl Filter {
    /// `romBadFilter` when a line holds an expression that is not one, a
    /// kind or a preference nobody knows.
    pub fn parse(text: &str) -> Result<Filter, String> {
        let bad = || "romBadFilter".to_string();
        let regex = |l: &str| {
            RegexBuilder::new(l)
                .case_insensitive(true)
                .size_limit(1 << 20)
                .build()
                .map_err(|_| "romBadFilter".to_string())
        };
        let is_regex = |l: &str| l.len() > 2 && l.starts_with('/') && l.ends_with('/');
        let list = |v: &str| -> Vec<String> {
            v.split(',')
                .map(|w| w.trim().to_lowercase())
                .filter(|w| !w.is_empty())
                .collect()
        };
        let mut f = Filter::default();
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let lower = line.to_lowercase();
            if lower == "single" || lower == "1g1r" {
                f.single = true;
                continue;
            }
            if let Some(p) = lower.strip_prefix("prefer:") {
                let p = p.trim();
                f.prefer.push(match p {
                    "newest" => Prefer::Newest,
                    "oldest" => Prefer::Oldest,
                    "verified" => Prefer::Verified,
                    "good" => Prefer::Good,
                    "retail" => Prefer::Retail,
                    "parent" => Prefer::Parent,
                    _ if p.starts_with("region:") => Prefer::Regions(list(&p[7..])),
                    _ if p.starts_with("lang:") => Prefer::Langs(list(&p[5..])),
                    _ if is_regex(line["prefer:".len()..].trim()) => {
                        let l = line["prefer:".len()..].trim();
                        Prefer::Pattern(regex(&l[1..l.len() - 1])?)
                    }
                    _ => return Err(bad()),
                });
                continue;
            }
            let (out, line) = match line.strip_prefix('-') {
                Some(rest) if !rest.trim().is_empty() => (true, rest.trim()),
                _ => (false, line),
            };
            let lower = line.to_lowercase();
            if let Some(w) = lower.strip_prefix("only:") {
                if w.trim() != "retail" {
                    return Err(bad());
                }
                for c in NON_RETAIL {
                    f.terms.push(Term {
                        test: Test::Category(c),
                        out: true,
                    });
                }
                continue;
            }
            let test = if is_regex(line) {
                Test::Pattern(regex(&line[1..line.len() - 1])?)
            } else if let Some(r) = lower.strip_prefix("region:") {
                Test::Region(r.trim().to_string())
            } else if let Some(l) = lower.strip_prefix("lang:") {
                Test::Lang(l.trim().to_string())
            } else if let Some(c) = lower.strip_prefix("category:") {
                Test::Category(Category::parse(c).ok_or_else(bad)?)
            } else {
                Test::Text(lower)
            };
            f.terms.push(Term { test, out });
        }
        Ok(f)
    }

    pub fn is_empty(&self) -> bool {
        self.terms.is_empty() && !self.single
    }

    fn hits(test: &Test, e: &Entry, ctx: &Context) -> bool {
        match test {
            Test::Text(t) => e.name.to_lowercase().contains(t),
            Test::Pattern(re) => re.is_match(&e.name),
            Test::Region(r) => tags(&e.name).any(|t| t == *r),
            Test::Lang(l) => languages(&e.name).any(|x| x == *l),
            Test::Category(c) => ctx.is(*c, e),
        }
    }

    fn keeps_entry(&self, e: &Entry, ctx: &Context) -> bool {
        let mut any_in = false;
        let mut in_hit = false;
        for t in &self.terms {
            let hit = Self::hits(&t.test, e, ctx);
            if t.out {
                if hit {
                    return false;
                }
            } else {
                any_in = true;
                in_hit |= hit;
            }
        }
        !any_in || in_hit
    }

    /// Whether the game of this name is looked at (the name alone: kinds
    /// the DAT tells apart by more than the name are not seen).
    pub fn keeps(&self, name: &str) -> bool {
        let e = Entry {
            name: name.to_string(),
            ..Entry::default()
        };
        self.keeps_entry(
            &e,
            &Context {
                bios: HashSet::new(),
                devices: HashSet::new(),
            },
        )
    }

    /// How much the preference likes this game: more is better.
    fn score(p: &Prefer, e: &Entry, ctx: &Context) -> i64 {
        match p {
            Prefer::Regions(want) => {
                let have: Vec<String> = tags(&e.name).collect();
                want.iter()
                    .position(|w| have.contains(w))
                    .map_or(0, |i| (want.len() - i) as i64)
            }
            Prefer::Langs(want) => {
                let have: Vec<String> = languages(&e.name).collect();
                want.iter()
                    .position(|w| have.contains(w))
                    .map_or(0, |i| (want.len() - i) as i64)
            }
            Prefer::Newest => revision(&e.name),
            Prefer::Oldest => -revision(&e.name),
            Prefer::Verified => e.items.iter().any(|i| i.status == Status::Verified) as i64,
            Prefer::Good => !ctx.is(Category::BadDump, e) as i64,
            Prefer::Retail => !NON_RETAIL.iter().any(|c| ctx.is(*c, e)) as i64,
            Prefer::Parent => e.parent.is_none() as i64,
            Prefer::Pattern(re) => re.is_match(&e.name) as i64,
        }
    }

    /// Takes the games left out away, and then all but the best game of
    /// each family when the filter says `single`; how many were taken.
    pub fn apply(&self, dat: &mut Dat) -> usize {
        if self.is_empty() {
            return 0;
        }
        let before = dat.entries.len();
        let ctx = Context::of(dat);
        dat.entries.retain(|e: &Entry| self.keeps_entry(e, &ctx));
        if self.single {
            self.keep_one_per_family(dat, &ctx);
        }
        before - dat.entries.len()
    }

    fn keep_one_per_family(&self, dat: &mut Dat, ctx: &Context) {
        // A DAT that says no game is a clone has the families told by
        // the title (the name before its first tag).
        let has_parents = dat.entries.iter().any(|e| e.parent.is_some());
        let key = |e: &Entry| -> String {
            match (&e.parent, has_parents) {
                (Some(p), _) => p.to_lowercase(),
                (None, true) => e.name.to_lowercase(),
                (None, false) => title(&e.name).to_lowercase(),
            }
        };
        let mut best: HashMap<String, (usize, Vec<i64>)> = HashMap::new();
        for (i, e) in dat.entries.iter().enumerate() {
            let score: Vec<i64> = self.prefer.iter().map(|p| Self::score(p, e, ctx)).collect();
            match best.entry(key(e)) {
                std::collections::hash_map::Entry::Vacant(v) => {
                    v.insert((i, score));
                }
                std::collections::hash_map::Entry::Occupied(mut o) => {
                    if score > o.get().1 {
                        o.insert((i, score));
                    }
                }
            }
        }
        let keep: HashSet<usize> = best.values().map(|(i, _)| *i).collect();
        let mut i = 0;
        dat.entries.retain(|_| {
            i += 1;
            keep.contains(&(i - 1))
        });
    }
}

/// The name before its first parenthesis or bracket.
pub(super) fn title(name: &str) -> &str {
    let end = name.find(['(', '[']).unwrap_or(name.len());
    name[..end].trim()
}

/// The letter a game is filed under: the first letter or digit of its
/// title, capital; `#` for a digit or anything else.
pub(super) fn letter(name: &str) -> String {
    match title(name).chars().find(|c| c.is_alphanumeric()) {
        Some(c) if c.is_alphabetic() => c.to_uppercase().collect(),
        _ => "#".into(),
    }
}

/// The first tag in parentheses that is not a list of language codes (a
/// region as the DATs write it), as written; empty when none.
pub(super) fn region(name: &str) -> String {
    let langs: Vec<String> = languages(name).collect();
    let mut rest = name;
    while let Some(i) = rest.find('(') {
        let Some(j) = rest[i..].find(')').map(|j| i + j) else {
            break;
        };
        let inside = rest[i + 1..j].trim();
        let all_langs = !langs.is_empty()
            && inside
                .split(',')
                .all(|w| langs.contains(&w.trim().to_lowercase()));
        if !inside.is_empty() && !all_langs {
            return inside.to_string();
        }
        rest = &rest[j + 1..];
    }
    String::new()
}

/// The comma-separated words inside the parentheses of a name, lowercase.
pub(super) fn tags(name: &str) -> impl Iterator<Item = String> + '_ {
    let mut rest = name;
    std::iter::from_fn(move || {
        let i = rest.find('(')?;
        let j = rest[i..].find(')').map(|j| i + j)?;
        let inside = &rest[i + 1..j];
        rest = &rest[j + 1..];
        Some(inside.to_string())
    })
    .flat_map(|g| {
        g.split(',')
            .map(|w| w.trim().to_lowercase())
            .collect::<Vec<_>>()
    })
}

const LANGS: &[&str] = &[
    "ar", "bg", "bs", "ca", "cs", "cy", "da", "de", "el", "en", "eo", "es", "et", "fa", "fi", "fr",
    "ga", "gu", "he", "hi", "hr", "hu", "is", "it", "ja", "ko", "lt", "lv", "ms", "nl", "no", "pl",
    "pt", "ro", "ru", "sk", "sl", "sq", "sr", "sv", "th", "tr", "uk", "vi", "zh",
];

/// The language codes of the name: the words of a tag whose words are all
/// codes (`(En,Fr,Pt)`), lowercase. `zh-Hant` and the like count as `zh`.
pub(super) fn languages(name: &str) -> impl Iterator<Item = String> + '_ {
    let mut rest = name;
    std::iter::from_fn(move || {
        let i = rest.find('(')?;
        let j = rest[i..].find(')').map(|j| i + j)?;
        let inside = &rest[i + 1..j];
        rest = &rest[j + 1..];
        Some(inside.to_string())
    })
    .flat_map(|g| {
        let words: Vec<String> = g
            .split(',')
            .map(|w| {
                let w = w.trim().to_lowercase();
                w.split('-').next().unwrap_or("").to_string()
            })
            .collect();
        if !words.is_empty() && words.iter().all(|w| LANGS.contains(&w.as_str())) {
            words
        } else {
            Vec::new()
        }
    })
}

/// The revision a name says (`(Rev 2)`, `(Rev B)`, `(v1.10)`): a number to
/// compare; no mention is 0.
fn revision(name: &str) -> i64 {
    let mut best = 0;
    for t in tags(name) {
        if let Some(r) = t.strip_prefix("rev ") {
            let r = r.trim();
            let n = if let Ok(n) = r.parse::<i64>() {
                n
            } else if r.len() == 1 && r.as_bytes()[0].is_ascii_lowercase() {
                (r.as_bytes()[0] - b'a') as i64 + 1
            } else {
                0
            };
            best = best.max(n * 1000);
        } else if let Some(v) = t.strip_prefix('v') {
            let mut parts = v.split('.').map(|x| x.trim().parse::<i64>().unwrap_or(0));
            let major = parts.next().unwrap_or(0);
            let minor = parts.next().unwrap_or(0);
            best = best.max(major * 1000 + minor);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terms_include_and_exclude() {
        let f = Filter::parse("region:Europe\nregion:USA\n-beta\n-/proto(type)?/").unwrap();
        assert!(f.keeps("Game One (Europe, USA)"));
        assert!(f.keeps("Game Two (USA) (Rev 1)"));
        assert!(!f.keeps("Game Three (Japan)"));
        assert!(!f.keeps("Game Four (USA) (Beta)"));
        assert!(!f.keeps("Game Five (Europe) (Prototype)"));
    }

    #[test]
    fn only_exclusions_keep_the_rest() {
        let f = Filter::parse("-demo").unwrap();
        assert!(f.keeps("Game"));
        assert!(!f.keeps("Game (Demo)"));
        assert!(Filter::parse("").unwrap().keeps("anything"));
    }

    #[test]
    fn bad_expression_is_refused() {
        assert_eq!(Filter::parse("/(/").err().as_deref(), Some("romBadFilter"));
    }

    fn dat(names: &[(&str, Option<&str>)]) -> Dat {
        Dat {
            entries: names
                .iter()
                .map(|(n, p)| Entry {
                    name: n.to_string(),
                    parent: p.map(str::to_string),
                    ..Entry::default()
                })
                .collect(),
            ..Dat::default()
        }
    }

    fn names(d: &Dat) -> Vec<&str> {
        d.entries.iter().map(|e| e.name.as_str()).collect()
    }

    #[test]
    fn categories_and_retail() {
        let mut d = dat(&[
            ("Game (USA)", None),
            ("Game (USA) (Demo)", None),
            ("Game (Europe) (Beta 2)", None),
            ("Game (Japan) (Proto)", None),
            ("Game (USA) (Unl)", None),
            ("Game (USA) (Sample)", None),
            ("Game (USA) (Homebrew)", None),
        ]);
        let f = Filter::parse("-category:demo\n-category:beta\n-category:unl").unwrap();
        f.apply(&mut d);
        assert_eq!(
            names(&d),
            [
                "Game (USA)",
                "Game (Japan) (Proto)",
                "Game (USA) (Sample)",
                "Game (USA) (Homebrew)"
            ]
        );
        let mut d = dat(&[
            ("A (USA)", None),
            ("B (USA) (Proto)", None),
            ("C (USA) (Sample)", None),
        ]);
        Filter::parse("only:retail").unwrap().apply(&mut d);
        assert_eq!(names(&d), ["A (USA)"]);
        assert!(Filter::parse("category:nonsense").is_err());
    }

    #[test]
    fn bios_and_devices_come_from_the_dat() {
        let mut d = dat(&[("neogeo", None), ("game", None), ("dev", None)]);
        d.entries[1].bios_of = Some("neogeo".into());
        d.entries[1].devices = vec!["dev".into()];
        Filter::parse("-category:bios\n-category:device")
            .unwrap()
            .apply(&mut d);
        assert_eq!(names(&d), ["game"]);
    }

    #[test]
    fn language_terms() {
        let f = Filter::parse("lang:pt").unwrap();
        assert!(f.keeps("Game (Europe) (En,Fr,Pt)"));
        assert!(!f.keeps("Game (Europe) (En,Fr)"));
        assert!(!f.keeps("Game (Portugal)"));
    }

    #[test]
    fn one_game_per_family_by_preference() {
        let mut d = dat(&[
            ("Game (Japan)", None),
            ("Game (USA)", None),
            ("Game (Europe) (Rev 1)", None),
            ("Game (Europe)", None),
            ("Other (USA)", None),
        ]);
        Filter::parse("single\nprefer:region:Europe,USA\nprefer:newest")
            .unwrap()
            .apply(&mut d);
        assert_eq!(names(&d), ["Game (Europe) (Rev 1)", "Other (USA)"]);
        let mut d = dat(&[("Game (USA)", None), ("Game (USA) (Rev A)", None)]);
        Filter::parse("single\nprefer:oldest")
            .unwrap()
            .apply(&mut d);
        assert_eq!(names(&d), ["Game (USA)"]);
    }

    #[test]
    fn families_by_parent_when_the_dat_has_them() {
        let mut d = dat(&[
            ("alpha", None),
            ("alpha-b", Some("alpha")),
            ("beta", None),
            ("beta-x", Some("beta")),
        ]);
        Filter::parse("single\nprefer:parent")
            .unwrap()
            .apply(&mut d);
        assert_eq!(names(&d), ["alpha", "beta"]);
        let mut d = dat(&[("alpha", None), ("alpha-b", Some("alpha"))]);
        Filter::parse("single\nprefer:/-b$/").unwrap().apply(&mut d);
        assert_eq!(names(&d), ["alpha-b"]);
    }

    #[test]
    fn unknown_preference_is_refused() {
        assert!(Filter::parse("prefer:tallest").is_err());
        assert!(Filter::parse("only:everything").is_err());
    }

    #[test]
    fn letter_and_region_for_the_name_templates() {
        assert_eq!(letter("Alpha Tale (USA)"), "A");
        assert_eq!(letter("1942 (Japan)"), "#");
        assert_eq!(letter("élan (France)"), "É");
        assert_eq!(region("Game (En,Fr) (Europe) (Rev 1)"), "Europe");
        assert_eq!(region("Game (Europe) (En,Fr)"), "Europe");
        assert_eq!(region("Game"), "");
        assert_eq!(title("Game Name (USA) [!]"), "Game Name");
    }

    #[test]
    fn mame_flags_say_bios_and_device() {
        let xml = r#"<datafile><machine name="bios1" isbios="yes"><rom name="a" size="1" crc="00000001"/></machine>
<machine name="dev1" isdevice="yes" runnable="no"><rom name="b" size="1" crc="00000002"/></machine>
<machine name="game1"><rom name="c" size="1" crc="00000003"/></machine></datafile>"#;
        let mut d = super::super::dat::parse(xml).unwrap();
        Filter::parse("only:retail").unwrap().apply(&mut d);
        assert_eq!(names(&d), ["game1"]);
    }
}

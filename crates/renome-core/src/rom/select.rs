//! The game selection: which games of the DAT in use the person wants.
//! Two parts:
//!
//! - for any DAT, kinds of version left out (demos, betas…) and the
//!   languages wanted; a game left out is outside the selection: not
//!   missing when absent, held back when owned. Everything is read from
//!   the game's name in the DAT (the name the file gets), never from the
//!   file's own name;
//! - one game per family (1G1R): of each parent and its clones, the
//!   version the person likes best, by criteria compared one after
//!   another (the first that tells two versions apart decides). Only for
//!   DATs that say which games are versions of one another (`cloneof`);
//!   families are never guessed from names.
//!
//! The choice looks at what the person has: the best version of the DAT
//! is the ideal; the best version they own is kept even when it is not
//! the ideal (and said to have a better one); a family they own nothing
//! of wants its ideal; every other version is outside the choice, still
//! known.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::dat::{Dat, Entry, Status};
use super::filter::{Category, Context};
use super::naming::{self, Parsed};

/// What is done with a kind of version: kept, or left out. (Which of the
/// versions kept is taken in one game per family is the criteria's work:
/// a regular release ranks over a beta by `official`.)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Accept {
    #[default]
    Yes,
    Never,
}

/// The kinds of version the person decides about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Sort {
    Beta,
    Proto,
    Demo,
    Sample,
    Promo,
    Unlicensed,
    Pirate,
    Aftermarket,
    Hack,
    Translation,
    Program,
    Bios,
    BadDump,
    Rerelease,
}

impl Sort {
    pub const ALL: [Sort; 14] = [
        Sort::Beta,
        Sort::Proto,
        Sort::Demo,
        Sort::Sample,
        Sort::Promo,
        Sort::Unlicensed,
        Sort::Pirate,
        Sort::Aftermarket,
        Sort::Hack,
        Sort::Translation,
        Sort::Program,
        Sort::Bios,
        Sort::BadDump,
        Sort::Rerelease,
    ];

    /// What is done with it when the person said nothing: kept (nothing
    /// of the DAT is left out unless asked).
    pub fn default_accept(self) -> Accept {
        Accept::Yes
    }

    pub fn word(self) -> &'static str {
        match self {
            Sort::Beta => "beta",
            Sort::Proto => "proto",
            Sort::Demo => "demo",
            Sort::Sample => "sample",
            Sort::Promo => "promo",
            Sort::Hack => "hack",
            Sort::Translation => "translation",
            Sort::Unlicensed => "unlicensed",
            Sort::Pirate => "pirate",
            Sort::Aftermarket => "aftermarket",
            Sort::Program => "program",
            Sort::Bios => "bios",
            Sort::BadDump => "baddump",
            Sort::Rerelease => "rerelease",
        }
    }

    fn from_word(w: &str) -> Option<Sort> {
        Sort::ALL.into_iter().find(|s| s.word() == w)
    }
}

/// A criterion of the comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Criterion {
    GoodDump,
    Official,
    Region,
    Language,
    Revision,
    /// The main dump before an alternative one (`Alt`, `[a]`).
    Primary,
    Original,
    Verified,
    Parent,
}

impl Criterion {
    pub const DEFAULT: [Criterion; 9] = [
        Criterion::GoodDump,
        Criterion::Official,
        Criterion::Region,
        Criterion::Language,
        Criterion::Revision,
        Criterion::Primary,
        Criterion::Original,
        Criterion::Verified,
        Criterion::Parent,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Criterion::GoodDump => "goodDump",
            Criterion::Official => "official",
            Criterion::Region => "region",
            Criterion::Language => "language",
            Criterion::Revision => "revision",
            Criterion::Primary => "primary",
            Criterion::Original => "original",
            Criterion::Verified => "verified",
            Criterion::Parent => "parent",
        }
    }

    fn from_word(w: &str) -> Option<Criterion> {
        Criterion::DEFAULT
            .into_iter()
            .find(|c| c.word().eq_ignore_ascii_case(w))
    }
}

/// The person's choice, as the rule holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    /// Regions in the order liked (as the DAT writes them, lowercase).
    pub regions: Vec<String>,
    /// Families whose versions are all of regions not in the list are
    /// taken too (their best version, after every other).
    pub outside_regions: bool,
    /// Language codes wanted, in the order liked; empty: all. A game
    /// whose languages are known and none is in the list is left out.
    pub languages: Vec<String>,
    /// The only regions wanted; empty: all. A game whose name shows
    /// regions, none of them in the list, is left out.
    pub only_regions: Vec<String>,
    pub accept: HashMap<Sort, Accept>,
    pub order: Vec<Criterion>,
}

impl Selection {
    /// From the rule's fields: regions and languages one per line, the
    /// kinds as `word=yes|never` lines (`fallback`, of earlier rules, is
    /// `yes`), the criteria as words
    /// separated by commas (empty: the default order; one left out is put
    /// at the end).
    pub fn from_rule(
        regions: &str,
        outside: bool,
        langs: &str,
        kinds: &str,
        criteria: &str,
    ) -> Selection {
        let lines = |s: &str| -> Vec<String> {
            s.lines()
                .map(|l| l.trim().to_lowercase())
                .filter(|l| !l.is_empty())
                .collect()
        };
        let mut accept: HashMap<Sort, Accept> =
            Sort::ALL.iter().map(|s| (*s, s.default_accept())).collect();
        for l in lines(kinds) {
            if let Some((k, v)) = l.split_once('=')
                && let Some(sort) = Sort::from_word(k.trim())
            {
                let a = match v.trim() {
                    "yes" | "fallback" => Accept::Yes,
                    "never" => Accept::Never,
                    _ => continue,
                };
                accept.insert(sort, a);
            }
        }
        let mut order: Vec<Criterion> = criteria
            .split(',')
            .filter_map(|w| Criterion::from_word(w.trim()))
            .collect();
        order.dedup();
        for c in Criterion::DEFAULT {
            if !order.contains(&c) {
                order.push(c);
            }
        }
        Selection {
            regions: lines(regions),
            outside_regions: outside,
            languages: lines(langs),
            only_regions: Vec::new(),
            accept,
            order,
        }
    }

    /// The only regions wanted, one per line (see [`Selection::only_regions`]).
    pub fn with_only_regions(mut self, regions: &str) -> Selection {
        self.only_regions = regions
            .lines()
            .map(|l| l.trim().to_lowercase())
            .filter(|l| !l.is_empty())
            .collect();
        self
    }

    /// Whether anything is left out (a kind, a region, a language): the
    /// selection then counts for every DAT, with families or not.
    pub fn narrows(&self) -> bool {
        self.accept.values().any(|a| *a == Accept::Never)
            || !self.languages.is_empty()
            || !self.only_regions.is_empty()
    }

    /// Whether a game of these kinds and this name is left out.
    fn leaves_out(&self, sorts: &[Sort], p: &Parsed) -> bool {
        if sorts.iter().any(|s| self.accept[s] == Accept::Never) {
            return true;
        }
        // A name that shows no region is kept; one that shows some stays
        // when at least one of them is wanted.
        if !self.only_regions.is_empty()
            && !p.regions.is_empty()
            && !p.regions.iter().any(|r| self.only_regions.contains(r))
        {
            return true;
        }
        if self.languages.is_empty() {
            return false;
        }
        // A name that says no language (nor a region of one) is kept:
        // nothing tells it is in another.
        let langs = implied_languages(p);
        !langs.is_empty() && !langs.iter().any(|l| self.languages.contains(l))
    }
}

/// The regions the preservation projects write in names (their public
/// naming conventions), lowercase, in the order a list of them starts
/// with: the whole world, then the English-speaking countries, the
/// Portuguese-speaking ones, the Spanish-speaking ones, the rest of
/// Europe, Japan, the rest of Asia and what is left.
const REGIONS: &[&str] = &[
    "world",
    "usa",
    "united kingdom",
    "canada",
    "australia",
    "new zealand",
    "ireland",
    "south africa",
    "brazil",
    "portugal",
    "spain",
    "mexico",
    "latin america",
    "argentina",
    "chile",
    "colombia",
    "peru",
    "europe",
    "france",
    "germany",
    "austria",
    "switzerland",
    "belgium",
    "netherlands",
    "luxembourg",
    "italy",
    "scandinavia",
    "sweden",
    "norway",
    "denmark",
    "finland",
    "iceland",
    "greece",
    "poland",
    "czech",
    "hungary",
    "croatia",
    "slovakia",
    "slovenia",
    "serbia",
    "bosnia and herzegovina",
    "albania",
    "romania",
    "bulgaria",
    "estonia",
    "latvia",
    "lithuania",
    "cyprus",
    "russia",
    "ukraine",
    "japan",
    "asia",
    "korea",
    "china",
    "taiwan",
    "hong kong",
    "thailand",
    "vietnam",
    "malaysia",
    "singapore",
    "indonesia",
    "philippines",
    "india",
    "nepal",
    "mongolia",
    "turkey",
    "israel",
    "egypt",
    "jordan",
    "iran",
    "oman",
    "qatar",
    "united arab emirates",
    "unknown",
];

/// The language of a region that has only one, as the preservation
/// projects name them; `None` for a region of several (Europe, World…).
fn language_of_region(region: &str) -> Option<&'static str> {
    Some(match region {
        "usa" | "united kingdom" | "australia" | "new zealand" | "ireland" => "en",
        "japan" => "ja",
        "brazil" | "portugal" => "pt",
        "spain" | "mexico" | "argentina" | "chile" | "colombia" => "es",
        "france" => "fr",
        "germany" | "austria" => "de",
        "italy" => "it",
        "netherlands" => "nl",
        "sweden" => "sv",
        "norway" => "no",
        "denmark" => "da",
        "finland" => "fi",
        "poland" => "pl",
        "russia" => "ru",
        "china" | "taiwan" | "hong kong" => "zh",
        "korea" => "ko",
        "greece" => "el",
        "turkey" => "tr",
        "czech" => "cs",
        "hungary" => "hu",
        "croatia" => "hr",
        "slovakia" => "sk",
        "slovenia" => "sl",
        "serbia" => "sr",
        "romania" => "ro",
        "bulgaria" => "bg",
        "ukraine" => "uk",
        "thailand" => "th",
        "vietnam" => "vi",
        "indonesia" => "id",
        "iceland" => "is",
        "estonia" => "et",
        "latvia" => "lv",
        "lithuania" => "lt",
        "israel" => "he",
        _ => return None,
    })
}

/// The languages of a game: those its name says (a language tag, a
/// translation's), else those of its regions that have only one.
pub fn languages_of(name: &str) -> Vec<String> {
    implied_languages(&naming::parse(name))
}

fn implied_languages(p: &Parsed) -> Vec<String> {
    if !p.languages.is_empty() {
        return p.languages.clone();
    }
    let mut out: Vec<String> = Vec::new();
    for r in &p.regions {
        if let Some(l) = language_of_region(r)
            && !out.iter().any(|x| x == l)
        {
            out.push(l.to_string());
        }
    }
    out
}

/// Every region the DAT's names have, in the order of `REGIONS` (the
/// list the person then orders as they like).
pub fn regions_in(dat: &Dat) -> Vec<String> {
    let mut set: Vec<String> = dat
        .entries
        .iter()
        .flat_map(|e| naming::of_entry(&e.name, &e.description).regions)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    set.sort_by_key(|r| REGIONS.iter().position(|x| x == r));
    set
}

/// How many games of the DAT show each region in their names.
pub fn region_counts(dat: &Dat) -> HashMap<String, usize> {
    let mut n: HashMap<String, usize> = HashMap::new();
    for e in &dat.entries {
        let regions: HashSet<String> = naming::of_entry(&e.name, &e.description)
            .regions
            .into_iter()
            .collect();
        for r in regions {
            *n.entry(r).or_default() += 1;
        }
    }
    n
}

/// Every language code the DAT's names say, sorted.
pub fn languages_in(dat: &Dat) -> Vec<String> {
    let mut set: Vec<String> = dat
        .entries
        .iter()
        .flat_map(|e| naming::of_entry(&e.name, &e.description).languages)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    set.sort();
    set
}

/// The kinds a game is of.
fn sorts_of(e: &Entry, p: &Parsed, ctx: &Context) -> Vec<Sort> {
    let mut out = Vec::new();
    let pairs = [
        (Category::Beta, Sort::Beta),
        (Category::Debug, Sort::Beta),
        (Category::Proto, Sort::Proto),
        (Category::Demo, Sort::Demo),
        (Category::Sample, Sort::Sample),
        (Category::Promo, Sort::Promo),
        (Category::Unlicensed, Sort::Unlicensed),
        (Category::Pirate, Sort::Pirate),
        (Category::Aftermarket, Sort::Aftermarket),
        (Category::Homebrew, Sort::Aftermarket),
        (Category::Hack, Sort::Hack),
        (Category::Translation, Sort::Translation),
        (Category::Program, Sort::Program),
        (Category::Bios, Sort::Bios),
        (Category::Device, Sort::Bios),
        (Category::BadDump, Sort::BadDump),
        (Category::Rerelease, Sort::Rerelease),
    ];
    for (c, s) in pairs {
        if ctx.is_parsed(c, e, p) && !out.contains(&s) {
            out.push(s);
        }
    }
    out
}

/// How many games of a DAT are of each kind, with the first one's name
/// (what the window shows next to each kind, so the person sees what the
/// DAT's names hold).
pub fn kinds_in(dat: &Dat) -> Vec<(Sort, usize, String)> {
    let ctx = Context::of(dat);
    let mut out: Vec<(Sort, usize, String)> =
        Sort::ALL.iter().map(|s| (*s, 0, String::new())).collect();
    for e in &dat.entries {
        let p = naming::of_entry(&e.name, &e.description);
        for s in sorts_of(e, &p, &ctx) {
            if let Some(k) = out.iter_mut().find(|k| k.0 == s) {
                k.1 += 1;
                if k.2.is_empty() {
                    k.2 = e.name.clone();
                }
            }
        }
    }
    out
}

/// What became of a game in the choice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Pick {
    /// The version kept: the ideal, owned or wanted.
    Keep,
    /// Owned and kept, but the DAT has a better one (its name).
    Better(String),
    /// The ideal of a family nothing is owned of: wanted.
    Wanted,
    /// Another version of a family: not in the choice (still known).
    Outside,
}

/// Why the ideal of a family beat the next best version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Why {
    /// The criterion that told them apart (`None`: the only version, or
    /// the DAT's order decided).
    pub criterion: Option<Criterion>,
    /// The version it beat.
    pub over: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Family {
    /// The parent's name (the family's).
    pub parent: String,
    /// The best version of the DAT; `None` when every version was left
    /// out (kinds never taken, regions not in the list).
    pub ideal: Option<String>,
    pub owned: Option<String>,
    pub why: Option<Why>,
}

/// The choice over a DAT: what became of each game, and each family.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Choice {
    pub picks: HashMap<String, Pick>,
    pub families: Vec<Family>,
}

impl Choice {
    /// The families whose kept version is not the ideal: (owned, ideal).
    pub fn upgrades(&self) -> impl Iterator<Item = (&str, &str)> {
        self.picks.iter().filter_map(|(n, p)| match p {
            Pick::Better(i) => Some((n.as_str(), i.as_str())),
            _ => None,
        })
    }
}

/// The score of a game for each criterion (more is better), in the
/// person's order.
fn key(e: &Entry, p: &Parsed, index: usize, sel: &Selection, sorts: &[Sort]) -> Vec<i64> {
    let place = |want: &[String], have: &[String]| -> i64 {
        want.iter()
            .position(|w| have.contains(w))
            .map_or(0, |i| (want.len() - i) as i64)
    };
    let has = |s: Sort| sorts.contains(&s);
    let mut k: Vec<i64> = sel
        .order
        .iter()
        .map(|c| match c {
            Criterion::GoodDump => i64::from(!has(Sort::BadDump)),
            // A regular release first, then the further it is from one,
            // the lower.
            Criterion::Official => {
                if has(Sort::Demo) || has(Sort::Sample) || has(Sort::Program) {
                    1
                } else if has(Sort::Proto) {
                    2
                } else if has(Sort::Beta) {
                    3
                } else if has(Sort::Hack) {
                    4
                } else if has(Sort::Pirate) {
                    5
                } else if has(Sort::Translation) {
                    6
                } else if has(Sort::Unlicensed) || has(Sort::Aftermarket) {
                    7
                } else if has(Sort::Promo) {
                    8
                } else {
                    9
                }
            }
            Criterion::Region => place(&sel.regions, &p.regions),
            Criterion::Language if sel.languages.is_empty() => 0,
            Criterion::Language => place(&sel.languages, &implied_languages(p)),
            Criterion::Revision => p.revision,
            Criterion::Primary => i64::from(!p.alt),
            Criterion::Original => i64::from(!has(Sort::Rerelease)),
            Criterion::Verified => {
                i64::from(p.verified || e.items.iter().any(|i| i.status == Status::Verified))
            }
            Criterion::Parent => i64::from(e.parent.is_none()),
        })
        .collect();
    // The DAT's order last: the same choice every time.
    k.push(-(index as i64));
    k
}

/// Chooses one game per family of `dat`, given the games the person owns
/// whole (`owned`, by name). A DAT without families chooses nothing: every
/// game stays as it is (an empty choice).
pub fn choose(dat: &Dat, sel: &Selection, owned: &HashSet<String>) -> Choice {
    if !dat.entries.iter().any(|e| e.parent.is_some()) {
        return Choice::default();
    }
    let ctx = Context::of(dat);
    let mut families: Vec<(String, Vec<usize>)> = Vec::new();
    let mut at: HashMap<String, usize> = HashMap::new();
    for (i, e) in dat.entries.iter().enumerate() {
        let parent = e.parent.clone().unwrap_or_else(|| e.name.clone());
        let f = *at.entry(parent.clone()).or_insert_with(|| {
            families.push((parent, Vec::new()));
            families.len() - 1
        });
        families[f].1.push(i);
    }
    let mut out = Choice::default();
    for (parent, members) in families {
        let parsed: HashMap<usize, Parsed> = members
            .iter()
            .map(|&i| {
                let e = &dat.entries[i];
                (i, naming::of_entry(&e.name, &e.description))
            })
            .collect();
        let sorts: HashMap<usize, Vec<Sort>> = members
            .iter()
            .map(|&i| {
                let e = &dat.entries[i];
                (i, sorts_of(e, &parsed[&i], &ctx))
            })
            .collect();
        let in_regions = |i: usize| {
            sel.regions.is_empty() || parsed[&i].regions.iter().any(|r| sel.regions.contains(r))
        };
        // Who may be chosen: never what is left out (kinds, languages);
        // regions out of the list only when the person takes them and
        // nothing else is left.
        let allowed: Vec<usize> = members
            .iter()
            .copied()
            .filter(|&i| !sel.leaves_out(&sorts[&i], &parsed[&i]))
            .collect();
        let mut pool: Vec<usize> = allowed.iter().copied().filter(|&i| in_regions(i)).collect();
        if pool.is_empty() && sel.outside_regions {
            pool = allowed.clone();
        }
        let mut ranked: Vec<(Vec<i64>, usize)> = pool
            .iter()
            .map(|&i| (key(&dat.entries[i], &parsed[&i], i, sel, &sorts[&i]), i))
            .collect();
        ranked.sort_by(|a, b| b.0.cmp(&a.0));
        let ideal = ranked.first().map(|(_, i)| *i);
        let owned_best = ranked
            .iter()
            .map(|(_, i)| *i)
            .find(|i| owned.contains(&dat.entries[*i].name));
        let why = match (ranked.first(), ranked.get(1)) {
            (Some((a, _)), Some((b, j))) => Some(Why {
                criterion: a
                    .iter()
                    .zip(b)
                    .position(|(x, y)| x != y)
                    .and_then(|p| sel.order.get(p).copied()),
                over: dat.entries[*j].name.clone(),
            }),
            _ => None,
        };
        for &i in &members {
            let name = dat.entries[i].name.clone();
            let pick = match (ideal, owned_best) {
                (Some(d), Some(o)) if i == o && o == d => Pick::Keep,
                (Some(d), Some(o)) if i == o => Pick::Better(dat.entries[d].name.clone()),
                (Some(d), None) if i == d => Pick::Wanted,
                _ => Pick::Outside,
            };
            out.picks.insert(name, pick);
        }
        out.families.push(Family {
            parent,
            ideal: ideal.map(|i| dat.entries[i].name.clone()),
            owned: owned_best.map(|i| dat.entries[i].name.clone()),
            why,
        });
    }
    out
}

/// The games of `dat` the selection leaves out (kinds, languages), as
/// picks outside it; the rest have no pick (all of a DAT without
/// families, or with one game per family off).
pub fn leave_out(dat: &Dat, sel: &Selection) -> Choice {
    let ctx = Context::of(dat);
    let mut out = Choice::default();
    for e in &dat.entries {
        let p = naming::of_entry(&e.name, &e.description);
        if sel.leaves_out(&sorts_of(e, &p, &ctx), &p) {
            out.picks.insert(e.name.clone(), Pick::Outside);
        }
    }
    out
}

/// Chooses one game per family in each DAT of a scan, with what the scan
/// found as what is owned, and marks the report: each game and file gets
/// its pick, and the counts of games become those of the choice (a family
/// counts once: complete when a version is owned, missing when none is).
/// With `one_game` off, or for a DAT without families, only what the
/// selection leaves out is marked (outside it); with nothing left out
/// either, the DAT is left as it is.
pub fn mark(report: &mut super::scan::Report, dats: &[Dat], sel: &Selection, one_game: bool) {
    use super::scan::Verdict;
    let mut picks: HashMap<(String, String), Pick> = HashMap::new();
    let t = &mut report.totals;
    for (dr, dat) in report.dats.iter_mut().zip(dats) {
        if dr.idle {
            continue;
        }
        let families = one_game && dat.entries.iter().any(|e| e.parent.is_some());
        if !families && !sel.narrows() {
            continue;
        }
        let owned: HashSet<String> = dr
            .entries
            .iter()
            .filter(|e| matches!(e.verdict, Verdict::Complete | Verdict::Partial))
            .map(|e| e.name.clone())
            .collect();
        let choice = if families {
            t.one_game = true;
            choose(dat, sel, &owned)
        } else {
            leave_out(dat, sel)
        };
        t.narrowed |= sel.narrows();
        for e in &mut dr.entries {
            let Some(p) = choice.picks.get(&e.name) else {
                continue;
            };
            // The counts: out with the game as the scan counted it…
            t.games -= 1;
            match e.verdict {
                Verdict::Complete => t.complete -= 1,
                Verdict::Partial => t.partial -= 1,
                Verdict::Absent => t.absent -= 1,
                Verdict::Empty => t.empty -= 1,
            }
            // …in again as the choice counts it.
            match p {
                Pick::Keep | Pick::Better(_) | Pick::Wanted => {
                    t.games += 1;
                    match e.verdict {
                        Verdict::Complete => t.complete += 1,
                        Verdict::Partial => t.partial += 1,
                        Verdict::Absent => t.absent += 1,
                        Verdict::Empty => t.empty += 1,
                    }
                    if matches!(p, Pick::Better(_)) {
                        t.upgrades += 1;
                    }
                }
                Pick::Outside if owned.contains(&e.name) => t.outside += 1,
                Pick::Outside => {}
            }
            e.pick = Some(p.clone());
            picks.insert((dr.name.clone(), e.name.clone()), p.clone());
        }
        // Versions outside the choice that are not owned: neither missing
        // nor shown.
        dr.entries.retain(|e| {
            !(e.pick == Some(Pick::Outside)
                && matches!(e.verdict, Verdict::Absent | Verdict::Empty))
        });
    }
    for f in report.files.values_mut() {
        f.pick = picks.get(&(f.dat.clone(), f.game.clone())).cloned();
    }
    report.count_lots();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rom::dat::Item;

    fn dat(games: &[(&str, Option<&str>)]) -> Dat {
        Dat {
            entries: games
                .iter()
                .map(|(n, p)| Entry {
                    name: (*n).into(),
                    parent: p.map(String::from),
                    items: vec![Item::default()],
                    ..Entry::default()
                })
                .collect(),
            ..Dat::default()
        }
    }

    fn sel(regions: &str) -> Selection {
        Selection::from_rule(regions, false, "", "", "")
    }

    fn pick<'a>(c: &'a Choice, n: &str) -> &'a Pick {
        &c.picks[n]
    }

    const FAMILY: &[(&str, Option<&str>)] = &[
        ("Game (USA)", None),
        ("Game (Europe)", Some("Game (USA)")),
        ("Game (Brazil)", Some("Game (USA)")),
        ("Game (USA) (Beta)", Some("Game (USA)")),
        ("Game (USA) (Rev 1)", Some("Game (USA)")),
    ];

    #[test]
    fn the_first_region_of_the_list_wins_then_the_revision() {
        let c = choose(&dat(FAMILY), &sel("brazil\nusa\neurope"), &HashSet::new());
        assert_eq!(pick(&c, "Game (Brazil)"), &Pick::Wanted);
        let c = choose(&dat(FAMILY), &sel("usa\neurope"), &HashSet::new());
        // Two from the USA: the higher revision; the beta ranks below a
        // regular release (`official`).
        assert_eq!(pick(&c, "Game (USA) (Rev 1)"), &Pick::Wanted);
        assert_eq!(pick(&c, "Game (USA) (Beta)"), &Pick::Outside);
        assert_eq!(
            c.families[0].why.as_ref().unwrap().criterion,
            Some(Criterion::Revision)
        );
    }

    #[test]
    fn what_is_owned_is_kept_and_a_better_one_is_told() {
        let owned: HashSet<String> = ["Game (Europe)".to_string()].into();
        let c = choose(&dat(FAMILY), &sel("brazil\nusa\neurope"), &owned);
        assert_eq!(
            pick(&c, "Game (Europe)"),
            &Pick::Better("Game (Brazil)".into())
        );
        assert_eq!(pick(&c, "Game (Brazil)"), &Pick::Outside);
        assert_eq!(c.upgrades().count(), 1);
        let owned: HashSet<String> =
            ["Game (Brazil)".to_string(), "Game (Europe)".to_string()].into();
        let c = choose(&dat(FAMILY), &sel("brazil\nusa\neurope"), &owned);
        assert_eq!(pick(&c, "Game (Brazil)"), &Pick::Keep);
        assert_eq!(pick(&c, "Game (Europe)"), &Pick::Outside);
    }

    #[test]
    fn a_beta_is_taken_only_when_nothing_else_is() {
        let d = dat(&[
            ("Only (USA) (Beta)", None),
            ("Only (USA) (Proto)", Some("Only (USA) (Beta)")),
        ]);
        let c = choose(&d, &sel("usa"), &HashSet::new());
        // Nothing regular: the beta ranks over the prototype.
        assert_eq!(pick(&c, "Only (USA) (Beta)"), &Pick::Wanted);
        let never = Selection::from_rule("usa", false, "", "beta=never\nproto=never", "");
        let c = choose(&d, &never, &HashSet::new());
        assert!(c.families[0].ideal.is_none());
    }

    #[test]
    fn regions_out_of_the_list_are_left_unless_taken() {
        let d = dat(&[("Far (Japan)", None)]);
        let mut d = d;
        d.entries.push(Entry {
            name: "Near (USA)".into(),
            parent: Some("Near (USA)".into()),
            ..Entry::default()
        });
        let c = choose(&d, &sel("usa"), &HashSet::new());
        assert!(
            c.families
                .iter()
                .find(|f| f.parent == "Far (Japan)")
                .unwrap()
                .ideal
                .is_none()
        );
        let c = choose(
            &d,
            &Selection::from_rule("usa", true, "", "", ""),
            &HashSet::new(),
        );
        assert_eq!(pick(&c, "Far (Japan)"), &Pick::Wanted);
    }

    #[test]
    fn languages_come_from_the_tag_or_the_region() {
        assert_eq!(languages_of("A (Japan) (En)"), vec!["en"]);
        assert_eq!(languages_of("A (USA)"), vec!["en"]);
        assert_eq!(languages_of("A (Brazil)"), vec!["pt"]);
        assert!(languages_of("A (Europe)").is_empty());
        assert_eq!(languages_of("A (USA, Japan)"), vec!["en", "ja"]);
        // Language first: an English Japanese version over a European one.
        let d = dat(&[("L (Europe)", None), ("L (Japan) (En)", Some("L (Europe)"))]);
        let s = Selection::from_rule("europe\njapan", false, "en", "", "language,region");
        assert_eq!(
            pick(&choose(&d, &s, &HashSet::new()), "L (Japan) (En)"),
            &Pick::Wanted
        );
    }

    #[test]
    fn a_dat_without_families_chooses_nothing() {
        let d = dat(&[("A (USA)", None), ("A (Europe)", None)]);
        assert!(choose(&d, &sel("usa"), &HashSet::new()).picks.is_empty());
    }

    #[test]
    fn the_dats_regions_and_languages_are_listed() {
        let d = dat(&[("A (USA, Europe)", None), ("B (Japan) (En,Ja)", None)]);
        assert_eq!(regions_in(&d), vec!["usa", "europe", "japan"]);
        assert_eq!(languages_in(&d), vec!["en", "ja"]);
    }

    #[test]
    fn a_scan_is_marked_with_the_choice() {
        use crate::rom::hash::HashStore;
        use crate::rom::scan::{Options, scan};
        let t = tempfile::tempdir().unwrap();
        let eu = b"european version bytes".to_vec();
        let br = b"brazilian version bytes!".to_vec();
        let solo = b"a game of one version".to_vec();
        let rom = |n: &str, b: &[u8]| {
            format!(
                r#"<rom name="{n}" size="{}" crc="{:08x}"/>"#,
                b.len(),
                crc32fast::hash(b)
            )
        };
        let xml = format!(
            r#"<?xml version="1.0"?><datafile><header><name>Sys</name></header>
<game name="G (Europe)">{}</game>
<game name="G (Brazil)" cloneof="G (Europe)">{}</game>
<game name="S (USA)">{}</game>
<game name="W (USA)">{}</game></datafile>"#,
            rom("g.bin", &eu),
            rom("gb.bin", &br),
            rom("s.bin", &solo),
            rom("w.bin", b"never found"),
        );
        let d = crate::rom::dat::parse(&xml).unwrap();
        std::fs::write(t.path().join("x.bin"), &eu).unwrap();
        std::fs::write(t.path().join("y.bin"), &solo).unwrap();
        let mut r = scan(
            std::slice::from_ref(&d),
            &[t.path().to_path_buf()],
            &Options::default(),
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap();
        mark(
            &mut r,
            &[d],
            &Selection::from_rule("brazil\nusa\neurope", false, "", "", ""),
            true,
        );
        let pick = |n: &str| {
            r.dats[0]
                .entries
                .iter()
                .find(|e| e.name == n)
                .and_then(|e| e.pick.clone())
        };
        assert_eq!(pick("G (Europe)"), Some(Pick::Better("G (Brazil)".into())));
        // Outside the choice and not owned: not in the report at all.
        assert!(r.dats[0].entries.iter().all(|e| e.name != "G (Brazil)"));
        assert_eq!(pick("S (USA)"), Some(Pick::Keep));
        assert_eq!(pick("W (USA)"), Some(Pick::Wanted));
        // Three families: two owned (one could be better), one missing.
        assert_eq!(
            (
                r.totals.games,
                r.totals.complete,
                r.totals.absent,
                r.totals.upgrades
            ),
            (3, 2, 1, 1)
        );
        let file = r.files.values().find(|f| f.game == "G (Europe)").unwrap();
        assert_eq!(file.pick, Some(Pick::Better("G (Brazil)".into())));
        // The fixDAT asks only for the chosen game nothing is owned of.
        let d2 = crate::rom::dat::parse(&xml).unwrap();
        let fix = crate::rom::fixdats(&[d2], &r);
        let names: Vec<&str> = fix[0].entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["W (USA)"]);
    }

    #[test]
    fn kinds_and_languages_leave_games_out_of_any_dat() {
        // No families: nothing chosen, but what is left out is marked.
        let d = dat(&[
            ("A (USA)", None),
            ("A (USA) (Demo)", None),
            ("B (Japan)", None),
            ("C (Europe)", None),
            ("D (Japan) (En)", None),
        ]);
        let none = Selection::from_rule("", false, "", "", "");
        assert!(!none.narrows());
        let s = Selection::from_rule("", false, "en\npt", "demo=never", "");
        assert!(s.narrows());
        let out = leave_out(&d, &s);
        let mut names: Vec<&str> = out.picks.keys().map(String::as_str).collect();
        names.sort();
        // The demo, and the Japanese game; Europe says no language: kept.
        assert_eq!(names, ["A (USA) (Demo)", "B (Japan)"]);
        assert!(out.picks.values().all(|p| *p == Pick::Outside));
        // A rule of before, with `fallback`, keeps the kind.
        let old = Selection::from_rule("", false, "", "beta=fallback", "");
        assert!(!old.narrows());
    }

    #[test]
    fn only_regions_leave_out_games_with_none_of_them() {
        let d = dat(&[
            ("A (USA)", None),
            ("B (USA, Europe)", None),
            ("C (Japan, USA)", None),
            ("D (Europe)", None),
            ("E (Japan)", None),
            ("F (Beta)", None),
        ]);
        let none = Selection::from_rule("", false, "", "", "");
        assert!(!none.with_only_regions("").narrows());
        let s = Selection::from_rule("", false, "", "", "").with_only_regions("USA\nbrazil");
        assert!(s.narrows());
        let out = leave_out(&d, &s);
        let mut names: Vec<&str> = out.picks.keys().map(String::as_str).collect();
        names.sort();
        // At least one wanted region keeps a game; a name without any
        // region is kept too.
        assert_eq!(names, ["D (Europe)", "E (Japan)"]);
        assert!(out.picks.values().all(|p| *p == Pick::Outside));
        let counts = region_counts(&d);
        assert_eq!(
            (counts["usa"], counts["europe"], counts["japan"]),
            (3, 2, 2)
        );
    }

    #[test]
    fn a_scan_without_one_game_is_narrowed_by_kinds() {
        use crate::rom::hash::HashStore;
        use crate::rom::scan::{Options, scan};
        let t = tempfile::tempdir().unwrap();
        let demo = b"a demo someone owns".to_vec();
        let xml = format!(
            r#"<?xml version="1.0"?><datafile><header><name>Sys</name></header>
<game name="G (USA) (Demo)"><rom name="d.bin" size="{}" crc="{:08x}"/></game>
<game name="H (USA) (Demo)"><rom name="h.bin" size="5" crc="12345678"/></game>
<game name="K (USA)"><rom name="k.bin" size="6" crc="12345679"/></game></datafile>"#,
            demo.len(),
            crc32fast::hash(&demo)
        );
        let d = crate::rom::dat::parse(&xml).unwrap();
        // The file's own name says nothing: the DAT's name decides.
        std::fs::write(t.path().join("junk 123.bin"), &demo).unwrap();
        let mut r = scan(
            std::slice::from_ref(&d),
            &[t.path().to_path_buf()],
            &Options::default(),
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap();
        mark(
            &mut r,
            &[d],
            &Selection::from_rule("", false, "", "demo=never", ""),
            false,
        );
        assert!(!r.totals.one_game);
        assert!(r.totals.narrowed);
        // The owned demo is outside; the absent demo is gone; one missing.
        assert_eq!(
            (r.totals.games, r.totals.absent, r.totals.outside),
            (1, 1, 1)
        );
        let file = r.files.values().next().unwrap();
        assert_eq!(file.pick, Some(Pick::Outside));
        assert!(r.dats[0].entries.iter().all(|e| e.name != "H (USA) (Demo)"));
    }

    #[test]
    fn never_demos_takes_out_every_spelling_and_nothing_else() {
        let d = dat(&[
            ("Fighter (USA, Europe)", None),
            (
                "Fighter (USA, Europe) (Beta)",
                Some("Fighter (USA, Europe)"),
            ),
            (
                "Fighter (USA) (Auto Demo) (Sega Channel)",
                Some("Fighter (USA, Europe)"),
            ),
            ("Racer (USA) (Trade Demo)", None),
            (
                "Racer (Japan) (Taikenban)",
                Some("Racer (USA) (Trade Demo)"),
            ),
            ("Quest (World) (Demo 3) (Aftermarket) (Unl)", None),
            (
                "Quest (World) (Demo 1) (Aftermarket) (Unl)",
                Some("Quest (World) (Demo 3) (Aftermarket) (Unl)"),
            ),
            ("Shooter (U) [!]", None),
            ("Shooter (U) (Kiosk Demo)", Some("Shooter (U) [!]")),
        ]);
        let sel = Selection::from_rule("usa\neurope\njapan\nworld", false, "", "demo=never", "");
        let c = choose(&d, &sel, &HashSet::new());
        let ideals: Vec<Option<&str>> = c.families.iter().map(|f| f.ideal.as_deref()).collect();
        assert_eq!(
            ideals,
            [
                Some("Fighter (USA, Europe)"),
                None,
                None,
                Some("Shooter (U) [!]")
            ]
        );
    }
}

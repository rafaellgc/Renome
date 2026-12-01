//! What a game's name says about it, read the way the preservation
//! projects write names (their public naming conventions):
//!
//! - full names: `Title (Region) (Languages) (Version) (Status) (Other…)
//!   [b]`, regions in words (`USA, Europe`), languages as `En,Fr,Pt-BR`;
//! - dated names: `Title v1.1 (demo) (1994)(Publisher)(EU-US)(en-ja)(beta)
//!   [h Hacker][a2]`, countries as two capitals joined by `-`, languages in
//!   lowercase joined by `-`, `(M3)` for three or more;
//! - short codes: `Title (JUE) (V1.1) [!] [h1C] [T+Bra]`, one letter per
//!   country.
//!
//! Every tag is looked at, and the words inside a tag one by one: a status
//! comes in many spellings (`(Demo)`, `(Demo 2)`, `(Demo1)`, `(Trade
//! Demo)`, `(Kiosk)`, `(demo-kiosk)`, `(Taikenban)`, `(Trial 3)`…), and a
//! word inside another (`Demolition`) is not it. Short-code countries are
//! read only in the first tag after the title, where those names put them.

use std::sync::LazyLock;

use regex::Regex;

/// Something a name marks a game as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Flag {
    /// Demo, trial, kiosk, taster, sampler disc.
    Demo,
    /// Beta, alpha, preview build, pre-release, work in progress.
    Beta,
    Proto,
    /// An internal or press sample.
    Sample,
    /// A promotional copy (not for sale).
    Promo,
    Debug,
    Unlicensed,
    /// Pirate or bootleg.
    Pirate,
    Aftermarket,
    /// Homebrew or public domain.
    Homebrew,
    /// Hacked, trained, cracked, fixed or otherwise changed.
    Hack,
    /// A fan translation.
    Translation,
    /// Software that is not a game.
    Program,
    Bios,
    /// A bad, over- or under-dump.
    BadDump,
    /// A later release of an old game (virtual console, collections, mini
    /// consoles, stores).
    Rerelease,
}

/// The way a name is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Style {
    /// Regions and statuses in words.
    #[default]
    Words,
    /// Title, version, date and publisher first, statuses in lowercase.
    Dated,
}

/// What a name says, read once.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Parsed {
    pub style: Style,
    /// Regions, lowercase, as the full-name convention writes them
    /// (`usa`, `europe`, `united kingdom`…), whatever way the name had them.
    pub regions: Vec<String>,
    /// The region tag as the name writes it.
    pub region_text: String,
    /// Language codes (ISO 639-1, lowercase, without the variant).
    pub languages: Vec<String>,
    pub flags: Vec<Flag>,
    /// A number to compare versions by (higher is newer; none is 0).
    pub revision: i64,
    /// An alternative dump of the same release (`(Alt)`, `[a]`).
    pub alt: bool,
    /// Said to be a verified good dump (`[!]`).
    pub verified: bool,
}

impl Parsed {
    pub fn has(&self, f: Flag) -> bool {
        self.flags.contains(&f)
    }
    fn add(&mut self, f: Flag) {
        if !self.flags.contains(&f) {
            self.flags.push(f);
        }
    }
}

/// Regions in words, lowercase (the full-name convention's, the countries
/// of the dated convention by name, and the spellings seen in DATs).
const REGION_WORDS: &[&str] = &[
    "world",
    "europe",
    "asia",
    "usa",
    "japan",
    "unknown",
    "united kingdom",
    "uk",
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
    "france",
    "germany",
    "austria",
    "switzerland",
    "belgium",
    "netherlands",
    "luxembourg",
    "italy",
    "scandinavia",
    "nordic",
    "sweden",
    "norway",
    "denmark",
    "finland",
    "iceland",
    "greece",
    "poland",
    "czech",
    "czech republic",
    "slovakia",
    "hungary",
    "croatia",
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
    "turkey",
    "israel",
    "egypt",
    "jordan",
    "iran",
    "oman",
    "qatar",
    "united arab emirates",
    "uae",
    "india",
    "nepal",
    "mongolia",
    "korea",
    "south korea",
    "china",
    "taiwan",
    "hong kong",
    "thailand",
    "vietnam",
    "malaysia",
    "singapore",
    "indonesia",
    "philippines",
];

/// One region under one name: `uk` and `united kingdom` are the same.
fn region_canon(w: &str) -> String {
    match w {
        "uk" => "united kingdom",
        "uae" => "united arab emirates",
        "south korea" => "korea",
        "czech republic" => "czech",
        "nordic" => "scandinavia",
        "wld" => "world",
        other => other,
    }
    .to_string()
}

/// A region as a person writes it in a filter line (`Europe`, `UK`, `US`,
/// `U`), under the name the parsed names use.
pub fn region_word(w: &str) -> String {
    let t = w.trim();
    if let Some(c) = country_code(&t.to_uppercase())
        && t.len() == 2
    {
        return c.to_string();
    }
    if let Some(v) = short_codes(t)
        && v.len() == 1
        && t.len() <= 3
        && !REGION_WORDS.contains(&t.to_lowercase().as_str())
    {
        return v[0].to_string();
    }
    region_canon(&t.to_lowercase())
}

/// The dated convention's countries (two capitals).
fn country_code(c: &str) -> Option<&'static str> {
    Some(match c {
        "AE" => "united arab emirates",
        "AL" => "albania",
        "AS" => "asia",
        "AT" => "austria",
        "AU" => "australia",
        "BA" => "bosnia and herzegovina",
        "BE" => "belgium",
        "BG" => "bulgaria",
        "BR" => "brazil",
        "CA" => "canada",
        "CH" => "switzerland",
        "CL" => "chile",
        "CN" => "china",
        "CS" => "serbia",
        "CY" => "cyprus",
        "CZ" => "czech",
        "DE" => "germany",
        "DK" => "denmark",
        "EE" => "estonia",
        "EG" => "egypt",
        "ES" => "spain",
        "EU" => "europe",
        "FI" => "finland",
        "FR" => "france",
        "GB" | "UK" => "united kingdom",
        "GR" => "greece",
        "HK" => "hong kong",
        "HR" => "croatia",
        "HU" => "hungary",
        "ID" => "indonesia",
        "IE" => "ireland",
        "IL" => "israel",
        "IN" => "india",
        "IR" => "iran",
        "IS" => "iceland",
        "IT" => "italy",
        "JO" => "jordan",
        "JP" => "japan",
        "KR" => "korea",
        "LT" => "lithuania",
        "LU" => "luxembourg",
        "LV" => "latvia",
        "MN" => "mongolia",
        "MX" => "mexico",
        "MY" => "malaysia",
        "NL" => "netherlands",
        "NO" => "norway",
        "NP" => "nepal",
        "NZ" => "new zealand",
        "OM" => "oman",
        "PE" => "peru",
        "PH" => "philippines",
        "PL" => "poland",
        "PT" => "portugal",
        "QA" => "qatar",
        "RO" => "romania",
        "RU" => "russia",
        "SE" => "sweden",
        "SG" => "singapore",
        "SI" => "slovenia",
        "SK" => "slovakia",
        "TH" => "thailand",
        "TR" => "turkey",
        "TW" => "taiwan",
        "US" => "usa",
        "VN" => "vietnam",
        "YU" => "serbia",
        "ZA" => "south africa",
        _ => return None,
    })
}

/// The short-code convention's countries: whole codes first, then the
/// one-letter ones that may be joined (`JUE`).
fn short_codes(tag: &str) -> Option<Vec<&'static str>> {
    let whole: Option<&[&str]> = match tag {
        "Unk" => Some(&["unknown"]),
        "As" => Some(&["asia"]),
        "Ch" => Some(&["china"]),
        "Kor" => Some(&["korea"]),
        "Bra" => Some(&["brazil"]),
        "UK" => Some(&["united kingdom"]),
        "HK" => Some(&["hong kong"]),
        "NL" => Some(&["netherlands"]),
        "GR" => Some(&["greece"]),
        "FN" => Some(&["finland"]),
        "FC" => Some(&["canada"]),
        "SW" => Some(&["sweden"]),
        "1" => Some(&["japan", "korea"]),
        "4" => Some(&["usa", "brazil"]),
        _ => None,
    };
    if let Some(w) = whole {
        return Some(w.to_vec());
    }
    // The short codes of special formats are not countries (`BS`
    // satellite, `ST` sufami, `NP` subscription, `VC`, `SN`, `MP`…).
    if tag.is_empty()
        || tag.len() > 4
        || matches!(
            tag,
            "BS" | "ST"
                | "NP"
                | "VC"
                | "SN"
                | "MP"
                | "VS"
                | "GC"
                | "CD"
                | "PD"
                | "MD"
                | "SC"
                | "GBC"
                | "GBA"
        )
    {
        return None;
    }
    tag.chars()
        .map(|c| {
            Some(match c {
                'J' => "japan",
                'U' => "usa",
                'E' => "europe",
                'W' => "world",
                'A' => "australia",
                'B' => "brazil",
                'C' => "china",
                'F' => "france",
                'G' => "germany",
                'H' => "netherlands",
                'I' => "italy",
                'K' => "korea",
                'R' => "russia",
                'S' => "spain",
                _ => return None,
            })
        })
        .collect()
}

/// Language codes (ISO 639-1) the names use.
pub(super) const LANGS: &[&str] = &[
    "ar", "bg", "bs", "ca", "cs", "cy", "da", "de", "el", "en", "eo", "es", "et", "eu", "fa", "fi",
    "fr", "ga", "gd", "gl", "gu", "he", "hi", "hr", "hu", "id", "is", "it", "ja", "kw", "ko", "lt",
    "lv", "ms", "nb", "nl", "nn", "no", "pl", "pt", "ro", "ru", "sk", "sl", "sq", "sr", "sv", "th",
    "tl", "tr", "uk", "ur", "uz", "vi", "yi", "zh",
];

/// A language as three letters or a name (`Eng`, `Bra`, `Spanish`) — the
/// way translations and some sets write it.
fn language_word(w: &str) -> Option<&'static str> {
    Some(match w.to_lowercase().as_str() {
        "eng" | "english" => "en",
        "fre" | "fra" | "french" => "fr",
        "ger" | "deu" | "german" => "de",
        "ita" | "italian" => "it",
        "spa" | "esp" | "spanish" => "es",
        "por" | "bra" | "br" | "portuguese" => "pt",
        "dut" | "nld" | "dutch" => "nl",
        "swe" | "swedish" => "sv",
        "nor" | "norwegian" => "no",
        "dan" | "danish" => "da",
        "fin" | "finnish" => "fi",
        "pol" | "polish" => "pl",
        "rus" | "russian" => "ru",
        "gre" | "ell" | "greek" => "el",
        "ser" | "srp" | "serbian" => "sr",
        "hun" | "hungarian" => "hu",
        "tur" | "turkish" => "tr",
        "chi" | "zho" | "chinese" => "zh",
        "kor" | "korean" => "ko",
        "jap" | "jpn" | "japanese" => "ja",
        "ara" | "arabic" => "ar",
        "heb" | "hebrew" => "he",
        "catalan" => "ca",
        "cze" | "ces" | "czech" => "cs",
        "ron" | "romanian" => "ro",
        "vie" | "vietnamese" => "vi",
        "tha" | "thai" => "th",
        "indonesian" => "id",
        "ukr" | "ukrainian" => "uk",
        "glg" | "galician" => "gl",
        "baq" | "eus" | "basque" => "eu",
        _ => return None,
    })
}

/// Phrases (lowercase words) that make a tag a re-release.
const RERELEASE: &[&[&str]] = &[
    &["virtual", "console"],
    &["switch", "online"],
    &["classic", "mini"],
    &["mini"],
    &["collection"],
    &["classics"],
    &["evercade"],
    &["steam"],
    &["gog"],
    &["arcade", "archives"],
    &["sega", "ages"],
    &["retro", "bit"],
    &["limited", "run"],
    &["ratalaika"],
    &["piko"],
    &["qubyte"],
    &["columbus", "circle"],
    &["namco", "museum"],
    &["sega", "channel"],
    &["game", "toshokan"],
    &["rerelease"],
    &["re", "release"],
    &["fukkokuban"],
    &["gamecube"],
    &["e", "gc"],
    &["j", "gc"],
    // Budget and magazine editions of a game already out.
    &["covermount"],
    &["the", "best"],
    &["greatest", "hits"],
    &["platinum", "edition"],
    &["best", "price"],
    &["best", "choice"],
    &["players", "choice"],
];

/// The words of a tag, lowercase, split at everything that is not a
/// letter or a digit (`demo-kiosk`, `Retro-Bit`, `Sample-ban`, `bootleg?`).
fn words(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// `word` is `base` or `base` with a number (`demo`, `demo2`, `beta10`).
fn is_word(word: &str, base: &str) -> bool {
    word.strip_prefix(base)
        .is_some_and(|r| r.chars().all(|c| c.is_ascii_digit()))
}

fn has_phrase(ws: &[String], phrase: &[&str]) -> bool {
    ws.windows(phrase.len())
        .any(|w| w.iter().zip(phrase).all(|(a, b)| a == b))
}

/// The statuses the words of one tag say.
fn flags_of_words(ws: &[String], style: Style, out: &mut Parsed) {
    let any = |bases: &[&str]| ws.iter().any(|w| bases.iter().any(|b| is_word(w, b)));
    if any(&[
        "demo",
        "demos",
        "kiosk",
        "trial",
        "taikenban",
        "cheheompan",
        "sampler",
        "evaluation",
    ]) || ws.iter().any(|w| w.ends_with("trial") && w.len() > 5)
        || (style == Style::Words && any(&["preview"]))
    {
        out.add(Flag::Demo);
    }
    // "Alpha" is also a name (`Alpha Helix`, `American Alpha`): a status
    // only alone (`Alpha`, `Alpha 5`) or in a dated name's status tag.
    let alpha = ws.first().is_some_and(|w| is_word(w, "alpha"))
        && (ws.len() == 1 || (ws.len() == 2 && ws[1].chars().all(|c| c.is_ascii_digit())));
    if any(&["beta", "wip", "prerelease"])
        || alpha
        || (style == Style::Dated && any(&["alpha"]))
        || has_phrase(ws, &["pre", "release"])
        || has_phrase(ws, &["pre", "version"])
        || has_phrase(ws, &["pre", "alpha"])
        || has_phrase(ws, &["location", "test"])
        || has_phrase(ws, &["review", "build"])
        || has_phrase(ws, &["test", "version"])
        || (style == Style::Dated && any(&["preview"]))
    {
        out.add(Flag::Beta);
    }
    if any(&["proto", "prototype"]) {
        out.add(Flag::Proto);
    }
    if any(&["sample"]) {
        out.add(Flag::Sample);
    }
    // Press kits and discs for the press, and `Hibaihin` (not for sale).
    let press = ["kit", "disc", "cd", "dvd", "materials"]
        .iter()
        .any(|w| has_phrase(ws, &["press", w]));
    if any(&["promo", "promotional", "hibaihin"])
        || press
        || has_phrase(ws, &["not", "for", "resale"])
        || has_phrase(ws, &["not", "for", "sale"])
    {
        out.add(Flag::Promo);
    }
    if any(&["debug"]) {
        out.add(Flag::Debug);
    }
    if any(&["unl", "unlicensed"]) {
        out.add(Flag::Unlicensed);
    }
    if any(&["pirate", "bootleg"]) {
        out.add(Flag::Pirate);
    }
    if any(&["aftermarket"]) {
        out.add(Flag::Aftermarket);
    }
    // `(HB, v1.23)`: an emulator's DAT marks homebrew so.
    if any(&["homebrew"])
        || (ws.len() == 1 && ws[0] == "pd")
        || ws.first().is_some_and(|w| w == "hb")
    {
        out.add(Flag::Homebrew);
    }
    // `GlobalHack`, `ColorHack`: one word ending in "hack" (not a
    // shop: `Radio Shack`, `8-Bit-Shack`).
    if any(&["hack", "romhack", "hacked"])
        || ws
            .iter()
            .any(|w| w.len() > 4 && w.ends_with("hack") && !w.ends_with("shack"))
    {
        out.add(Flag::Hack);
    }
    if any(&["bios"]) {
        out.add(Flag::Bios);
    }
    // "(Program)" is a disk's label in dated names, not a kind of software.
    if style == Style::Words
        && ws.last().is_some_and(|w| w == "program")
        && ws.len() <= 3
        && !ws
            .iter()
            .any(|w| matches!(w.as_str(), "disk" | "disc" | "disks"))
    {
        out.add(Flag::Program);
    }
    if has_phrase(ws, &["bad", "dump"]) {
        out.add(Flag::BadDump);
    }
    if RERELEASE.iter().any(|p| has_phrase(ws, p)) {
        out.add(Flag::Rerelease);
    }
    if is_alt(ws) {
        out.alt = true;
    }
}

fn is_alt(ws: &[String]) -> bool {
    match ws {
        [w] => is_word(w, "alt"),
        [w, n] => w == "alt" && n.chars().all(|c| c.is_ascii_digit()),
        _ => false,
    }
}

static DUMP_FLAG: LazyLock<Regex> = LazyLock::new(|| {
    // The first word of a bracket: the dump flags of the dated and the
    // short-code conventions, with their numbers and `+…` notes.
    Regex::new(r"^(!|!p|a\d*|b\d*|o\d*|u\d*|x|f\d*|h\w*|t\d*|cr\d*|m\d*|p\d*|T(?:[+-].*)?|tr\d*|c|v)(\+.*)?$")
        .expect("constant expression")
});

/// What a bracket says (`[b1]`, `[h Hacker]`, `[T+Bra]`, `[!]`, `[BIOS]`).
fn bracket(inside: &str, style: Style, out: &mut Parsed) {
    let first = inside.split_whitespace().next().unwrap_or("");
    if let Some(m) = DUMP_FLAG.captures(first) {
        let code = &m[1];
        match code.chars().next() {
            Some('!') if code == "!" => out.verified = true,
            Some('a') => out.alt = true,
            Some('b' | 'o' | 'u' | 'x') => out.add(Flag::BadDump),
            Some('f' | 'h' | 'm') => out.add(Flag::Hack),
            Some('c') if code.starts_with("cr") => out.add(Flag::Hack),
            Some('t') if code.starts_with("tr") => translation(inside, out),
            Some('t') => out.add(Flag::Hack),
            Some('T') => translation(inside, out),
            Some('p') => out.add(Flag::Pirate),
            // `[c]` (a known checksum quirk), `[v]`, `[!p]`: nothing to keep.
            _ => {}
        }
        return;
    }
    flags_of_words(&words(inside), style, out);
}

/// A fan translation and the language it brings (`[T+Bra]`, `[T-Eng1.00]`,
/// `[tr pt]`, `[tr fr-partial Translator]`).
fn translation(inside: &str, out: &mut Parsed) {
    out.add(Flag::Translation);
    let lang = if let Some(rest) = inside.strip_prefix("tr") {
        rest.split_whitespace().next().unwrap_or("").to_string()
    } else {
        // `T+Bra`, `T-Eng1.00_Group`, `T+Rus_NewGame`: the letters after the sign.
        inside
            .trim_start_matches(|c: char| c == 'T' || c.is_ascii_digit())
            .trim_start_matches(['+', '-'])
            .chars()
            .take_while(|c| c.is_ascii_alphabetic())
            .collect()
    };
    for part in lang.split('-') {
        let p = part.to_lowercase();
        let code = LANGS
            .iter()
            .find(|l| **l == p)
            .copied()
            .or_else(|| language_word(&p));
        if let Some(c) = code
            && !out.languages.iter().any(|l| l == c)
        {
            out.languages.push(c.to_string());
        }
    }
}

/// The language codes of a tag that is a list of them, in any convention
/// (`En,Fr,Pt-BR`, `en-ja`, `de`, `Eng`); `None` for any other tag.
fn language_list(tag: &str) -> Option<Vec<String>> {
    let comma: Vec<&str> = tag.split(',').map(str::trim).collect();
    let parts: Vec<&str> =
        if comma.len() == 1 && tag.chars().all(|c| c.is_ascii_lowercase() || c == '-') {
            // The dated convention: lowercase codes joined by `-`.
            tag.split('-').collect()
        } else {
            comma
        };
    let mut out = Vec::new();
    for p in &parts {
        // `Pt-BR`, `Zh-Hant`: the language before the variant.
        let base = p.split('-').next().unwrap_or("").to_lowercase();
        let code = if base.len() == 2 && LANGS.contains(&base.as_str()) {
            base
        } else if parts.len() == 1 && p.len() == 3 {
            language_word(p)?.to_string()
        } else {
            return None;
        };
        if !out.contains(&code) {
            out.push(code);
        }
    }
    (!out.is_empty()).then_some(out)
}

/// The regions of a tag that is a list of them; `first` allows the
/// short codes (only the first tag after the title has them).
fn region_list(tag: &str, first: bool) -> Option<Vec<String>> {
    let words: Vec<String> = tag.split(',').map(|w| w.trim().to_lowercase()).collect();
    if !words.is_empty() && words.iter().all(|w| REGION_WORDS.contains(&w.as_str())) {
        let mut out: Vec<String> = Vec::new();
        for w in words {
            let c = region_canon(&w);
            if !out.contains(&c) {
                out.push(c);
            }
        }
        return Some(out);
    }
    // Dated: `US`, `EU-US`; some sets join with `^` (`GB^FR`).
    let codes: Vec<&str> = tag.split(['-', '^']).collect();
    if codes
        .iter()
        .all(|c| c.len() == 2 && c.chars().all(|x| x.is_ascii_uppercase()))
        && let Some(v) = codes
            .iter()
            .map(|c| country_code(c))
            .collect::<Option<Vec<_>>>()
    {
        return Some(v.into_iter().map(String::from).collect());
    }
    if tag == "Wld" {
        return Some(vec!["world".into()]);
    }
    if first && let Some(v) = short_codes(tag) {
        return Some(v.into_iter().map(String::from).collect());
    }
    None
}

static VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:rev(?:ision)?\s*([0-9a-z]+(?:\.[0-9]+)*)|v(?:er(?:sion)?)?\.?\s*([0-9]+(?:\.[0-9]+)*)[a-z]?|prg\s*([0-9]+))$")
        .expect("constant expression")
});

/// A comparable number for a version tag (`Rev 2`, `Rev B`, `REV01`,
/// `v1.10`, `V1.1`, `Version 3.5`, `PRG1`); `None` for another tag.
fn version(tag: &str) -> Option<i64> {
    let c = VERSION.captures(tag.trim())?;
    let number = |s: &str| -> i64 {
        let mut n = 0i64;
        let mut parts = s.split('.');
        for k in 0..3 {
            let v = parts
                .next()
                .and_then(|p| p.parse::<i64>().ok())
                .unwrap_or(0)
                .min(999_999);
            n = n * 1_000_000 + if k == 0 { v.min(9_999) } else { v };
        }
        n
    };
    if let Some(r) = c.get(1) {
        let r = r.as_str();
        if r.chars().all(|x| x.is_ascii_digit() || x == '.') {
            return Some(number(r) + 1);
        }
        // `Rev A`: letters count from 1.
        if r.len() == 1 {
            let x = r.to_ascii_lowercase().as_bytes()[0];
            return Some(((x - b'a') as i64 + 1) * 1_000_000_000_000 + 1);
        }
        return None;
    }
    if let Some(v) = c.get(2) {
        return Some(number(v.as_str()) + 1);
    }
    c.get(3).map(|p| number(p.as_str()) + 1)
}

/// The tags of a name in order: (inside, bracket?).
fn groups(name: &str) -> Vec<(&str, bool)> {
    let mut out = Vec::new();
    let mut rest = name;
    while let Some(i) = rest.find(['(', '[']) {
        let (open, close) = if rest.as_bytes()[i] == b'(' {
            ('(', ')')
        } else {
            ('[', ']')
        };
        let Some(j) = rest[i + 1..].find(close).map(|j| i + 1 + j) else {
            break;
        };
        let inside = &rest[i + 1..j];
        // A tag with another opening inside is broken: skip its opening.
        if inside.contains(open) {
            rest = &rest[i + 1..];
            continue;
        }
        out.push((inside.trim(), open == '['));
        rest = &rest[j + 1..];
    }
    out
}

static DATED: LazyLock<Regex> = LazyLock::new(|| {
    // A date right after the title (and a demo tag), the publisher's tag
    // stuck to it: `(1994)(`, `(199x)(`, `(1992-12-21)(`, `(19xx-12)(`.
    Regex::new(r"^[^(\[]*(?:\(demo[\w-]*\)\s?)?\((?:19|20)[0-9x]{2}(?:-[0-9x]{2}){0,2}\)\(")
        .expect("constant expression")
});

static DATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:19|20)[0-9x]{2}(?:-[0-9x]{2}){0,2}$").expect("constant expression")
});

/// The version the dated convention writes after the title, without
/// parentheses (`Title v1.1 (1994)…`, `Title Rev 1 (1994)…`).
fn title_version(name: &str) -> Option<i64> {
    let title = name[..name.find(['(', '[']).unwrap_or(name.len())].trim();
    let ws: Vec<&str> = title.split_whitespace().collect();
    match ws.as_slice() {
        [.., "Rev" | "rev", r] => version(&format!("Rev {r}")),
        [.., v]
            if v.len() > 1
                && v.starts_with(['v', 'V'])
                && v[1..].starts_with(|c: char| c.is_ascii_digit()) =>
        {
            version(v)
        }
        _ => None,
    }
}

/// Reads a name.
pub fn parse(name: &str) -> Parsed {
    let mut out = Parsed {
        style: if DATED.is_match(name) {
            Style::Dated
        } else {
            Style::Words
        },
        ..Parsed::default()
    };
    let lower = name.trim_start().to_lowercase();
    if lower.starts_with("[bios]") {
        out.add(Flag::Bios);
    }
    if out.style == Style::Dated {
        out.revision = title_version(name).unwrap_or(0);
    }
    let mut first = true;
    // Dated names: the tag after the date is the publisher, never a status
    // (`(Alpha Helix Productions)`, `(Software Pirates, Inc.)`).
    let mut publisher_next = false;
    for (inside, is_bracket) in groups(name) {
        if is_bracket {
            bracket(inside, out.style, &mut out);
            continue;
        }
        let was_first = first;
        first = false;
        if out.style == Style::Dated {
            if publisher_next {
                publisher_next = false;
                continue;
            }
            if DATE.is_match(inside) {
                publisher_next = true;
                continue;
            }
        }
        if out.regions.is_empty()
            && let Some(r) = region_list(inside, was_first)
        {
            out.regions = r;
            out.region_text = inside.to_string();
            continue;
        }
        if let Some(l) = language_list(inside) {
            for c in l {
                if !out.languages.contains(&c) {
                    out.languages.push(c);
                }
            }
            continue;
        }
        if let Some(v) = version(inside) {
            out.revision = out.revision.max(v);
            continue;
        }
        // A tag of several statuses (`Demo, Promo`, `Kiosk, E3 2005`): each.
        for part in inside.split(',') {
            flags_of_words(&words(part), out.style, &mut out);
        }
    }
    out
}

/// Reads a game of a DAT: its name, or its description when the name is
/// a short set name without tags (arcade DATs: `sf2` / `Street Fighter II
/// (World 910522)`; their descriptions say `prototype`, `bootleg`, `hack`).
pub fn of_entry(name: &str, description: &str) -> Parsed {
    if !name.contains(['(', '[']) && description.contains(['(', '[']) {
        let mut p = parse(description);
        // Arcade descriptions put versions and places in one tag
        // (`World 910522`), not regions as the consoles' names do, and
        // "program" there is a part of the board (`encrypted program`).
        p.regions.clear();
        p.region_text.clear();
        p.flags.retain(|f| *f != Flag::Program);
        return p;
    }
    parse(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flags(n: &str) -> Vec<Flag> {
        let mut f = parse(n).flags;
        f.sort();
        f
    }

    #[test]
    fn demos_in_all_their_spellings() {
        for n in [
            "Game (USA) (Demo)",
            "Game (Japan) (Demo 2)",
            "Game (World) (Demo 1530) (Aftermarket) (Unl)",
            "Game (Demo1) (SMW1 Hack)",
            "Game (USA) (Auto Demo) (Sega Channel)",
            "Game (USA) (Trade Demo)",
            "Game (Europe) (Demo, Promo)",
            "Game (USA) (Demo) (Kiosk, E3 1997)",
            "Game (Japan) (Taikenban)",
            "Game (Japan) (Taikenban 2)",
            "Game (Unknown) (Trial 3)",
            "Game (Europe) (DLCTrial)",
            "Game (USA) (Kiosk Demo)",
            "Game (Europe) (Preview)",
            "Game (USA) (Interactive Sampler CD)",
            "Game (demo-kiosk) (1993-06-16)(Publisher)(JP)",
            "Game (demo-playable) (2009)(Someone)",
            "Game (demo) (1994)(Publisher)[Game]",
            "Game [Demo]",
            "Game (World) (E3 2010 Tech Demo)",
        ] {
            assert!(parse(n).has(Flag::Demo), "{n}");
        }
        for n in [
            "Demolition Man (USA, Europe)",
            "Demon Hunter (Japan)",
            "Desert Demolition (USA, Europe) (Beta 3)",
            "Game (USA) (Rev 1)",
        ] {
            assert!(!parse(n).has(Flag::Demo), "{n}");
        }
    }

    #[test]
    fn disc_and_emulator_dat_spellings() {
        for (n, f) in [
            ("Game (Korea) (Cheheompan)", Flag::Demo),
            ("Game (Evaluation Software For Show, Germany)", Flag::Demo),
            ("Game (Europe) (Press Kit)", Flag::Promo),
            ("Game (USA) (Electronic Press Kit)", Flag::Promo),
            ("Game (Europe) (Press Disc)", Flag::Promo),
            ("Game (Japan) (Hibaihin)", Flag::Promo),
            ("Game (Japan, location test)", Flag::Beta),
            ("Game (Gamest review build)", Flag::Beta),
            ("Game (early test version)", Flag::Beta),
            ("Game (HB, pre-alpha v0.4.19)", Flag::Beta),
            ("Game (HB, v1.23)", Flag::Homebrew),
            ("Game (GlobalHack, Portuguese v1.2)", Flag::Hack),
            ("Game (UK) (Covermount)", Flag::Rerelease),
            ("Game (Japan) (PlayStation the Best)", Flag::Rerelease),
            ("Game (USA) (Greatest Hits)", Flag::Rerelease),
            ("Game (USA) (Platinum Edition)", Flag::Rerelease),
        ] {
            assert!(parse(n).has(f), "{n}");
        }
        for n in [
            "Game (Poland) (Disc 1) (Demon)",
            "Test Program 240p (v1.0)",
            "Game (Europe) (Press Start Edition)",
            "Game (1978)(Radio Shack)(US)",
            "Apple IIe (Platinum)",
        ] {
            let p = parse(n);
            assert!(p.flags.is_empty(), "{n}");
        }
    }

    #[test]
    fn development_statuses() {
        assert_eq!(flags("Game (USA) (Beta 12)"), [Flag::Beta]);
        assert_eq!(flags("Game (USA) (Beta-A)"), [Flag::Beta]);
        assert_eq!(flags("Game (Europe) (Multiplayer Beta)"), [Flag::Beta]);
        assert_eq!(flags("Game v1.0 (1994)(Pub)(US)(beta)"), [Flag::Beta]);
        assert_eq!(flags("Game (1994)(Pub)(US)(preview)"), [Flag::Beta]);
        assert_eq!(flags("Game (1994)(Pub)(US)(pre-release)"), [Flag::Beta]);
        assert_eq!(flags("Game (1994)(Pub)(US)(alpha)"), [Flag::Beta]);
        assert_eq!(flags("Game (USA) (Proto 3)"), [Flag::Proto]);
        assert_eq!(flags("Game (U) (Prototype)"), [Flag::Proto]);
        assert_eq!(flags("Game (USA) (Possible Proto)"), [Flag::Proto]);
        assert_eq!(
            flags("Game (199x)(Pub)(JP)[b][possible proto]"),
            [Flag::Proto, Flag::BadDump]
        );
        assert_eq!(flags("Game (Japan) (Sample)"), [Flag::Sample]);
        assert_eq!(flags("Game (Japan) (Sample-ban)"), [Flag::Sample]);
        assert_eq!(flags("Game (EU) (Promo)"), [Flag::Promo]);
        assert_eq!(flags("Game (USA) (Not For Resale)"), [Flag::Promo]);
        assert_eq!(
            flags("Game (Europe) (Beta 2) (Debug)"),
            [Flag::Beta, Flag::Debug]
        );
    }

    #[test]
    fn licences() {
        assert_eq!(flags("Game (USA) (Unl)"), [Flag::Unlicensed]);
        assert_eq!(flags("Game (unl)"), [Flag::Unlicensed]);
        assert!(
            flags("Game (U) [t1] (Unlimited Lives)")
                .iter()
                .all(|f| *f != Flag::Unlicensed)
        );
        assert!(flags("Game (USA) (Unlock Key)").is_empty());
        assert_eq!(flags("Game (China) (Pirate)"), [Flag::Pirate]);
        assert_eq!(flags("Game [Bootleg]"), [Flag::Pirate]);
        assert_eq!(flags("Game (1993)(Pub)(US)[p]"), [Flag::Pirate]);
        assert_eq!(
            flags("Game (World) (Aftermarket) (Unl)"),
            [Flag::Unlicensed, Flag::Aftermarket]
        );
        assert_eq!(flags("Game (PD)"), [Flag::Homebrew]);
        assert_eq!(flags("Game [Homebrew]"), [Flag::Homebrew]);
    }

    #[test]
    fn dump_flags_and_changes() {
        let p = parse("Game (U) [!]");
        assert!(p.verified && p.flags.is_empty());
        assert_eq!(flags("Game (U) [b1]"), [Flag::BadDump]);
        assert_eq!(flags("Game (U) [b1+C]"), [Flag::BadDump]);
        assert_eq!(flags("Game (U) [o2]"), [Flag::BadDump]);
        assert_eq!(flags("Game (U) [h1C]"), [Flag::Hack]);
        assert_eq!(flags("Game (U) [hI]"), [Flag::Hack]);
        assert_eq!(
            flags("Game (1991)(Pub)(US)[h slower health drain Someone]"),
            [Flag::Hack]
        );
        assert_eq!(flags("Game (U) [t2]"), [Flag::Hack]);
        assert_eq!(flags("Game (1994-10)(Pub)(US)[t +2 Elite]"), [Flag::Hack]);
        assert_eq!(flags("Game (U) [f1]"), [Flag::Hack]);
        assert_eq!(flags("Game (cr)"), Vec::<Flag>::new());
        assert_eq!(flags("Game (1990)(Pub)(EU)[cr Group]"), [Flag::Hack]);
        assert_eq!(flags("Game (SMW1 Hack)"), [Flag::Hack]);
        assert_eq!(flags("Game [Hack]"), [Flag::Hack]);
        assert!(parse("Game (U) [a1]").alt);
        assert!(parse("Game (Europe) (Alt 2)").alt);
        assert!(parse("Game (Europe) (Alt)").alt);
        assert!(!parse("Game (Europe) (Alt Music)").alt);
        // More information is not a flag.
        assert!(flags("Game (1990)(Pub)[aka Other Game]").is_empty());
        assert!(!parse("Game (1990)(Pub)[aka Other Game]").alt);
    }

    #[test]
    fn translations_bring_their_language() {
        let p = parse("Game (J) [T+Bra]");
        assert_eq!(p.flags, [Flag::Translation]);
        assert_eq!(p.languages, ["pt"]);
        assert_eq!(parse("Game (J) [T-Eng1.00_Group]").languages, ["en"]);
        assert_eq!(parse("Game (J) [T+Rus_NewGame]").languages, ["ru"]);
        assert_eq!(parse("Game (1995)(Pub)(EU)[tr pt]").languages, ["pt"]);
        assert_eq!(
            parse("Game (1995)(Pub)(JP)[tr fr-partial Someone]").languages,
            ["fr"]
        );
    }

    #[test]
    fn regions_in_every_convention() {
        let r = |n: &str| parse(n).regions;
        assert_eq!(r("Game (USA, Europe)"), ["usa", "europe"]);
        assert_eq!(r("Game (United Kingdom)"), ["united kingdom"]);
        assert_eq!(r("Game (UK)"), ["united kingdom"]);
        assert_eq!(
            r("Game (Europe, Australia) (En,Fr)"),
            ["europe", "australia"]
        );
        assert_eq!(r("Game (Disk 1) (Unknown)"), ["unknown"]);
        assert_eq!(r("Game (JUE) [!]"), ["japan", "usa", "europe"]);
        assert_eq!(r("Game (U) (V1.1)"), ["usa"]);
        assert_eq!(r("Game (W)"), ["world"]);
        assert_eq!(r("Game (1993)(Pub)(EU-US)(en-ja)"), ["europe", "usa"]);
        assert_eq!(r("Game (1993)(Pub)(JP)"), ["japan"]);
        assert_eq!(r("Game (GB^FR)"), ["united kingdom", "france"]);
        // A one-letter tag later in the name is not a region.
        assert!(r("Game (Disc 1) (A)").is_empty());
        let p = parse("Game (USA, Europe) (Rev 1)");
        assert_eq!(p.region_text, "USA, Europe");
    }

    #[test]
    fn languages_in_every_convention() {
        let l = |n: &str| parse(n).languages;
        assert_eq!(
            l("Game (Europe) (En,Fr,De,Pt-BR)"),
            ["en", "fr", "de", "pt"]
        );
        assert_eq!(l("Game (Asia) (Zh-Hant)"), ["zh"]);
        assert_eq!(l("Game (1993)(Pub)(EU)(de-fr)"), ["de", "fr"]);
        assert_eq!(l("Game (1993)(Pub)(JP)(en)"), ["en"]);
        assert!(l("Game (1993)(Pub)(EU)(M4)").is_empty());
        assert_eq!(l("Game (Eng)"), ["en"]);
    }

    #[test]
    fn versions_compare() {
        let v = |n: &str| parse(n).revision;
        assert_eq!(v("Game (USA)"), 0);
        assert!(v("Game (USA) (Rev 1)") > v("Game (USA)"));
        assert!(v("Game (USA) (Rev 2)") > v("Game (USA) (Rev 1)"));
        assert!(v("Game (USA) (Rev B)") > v("Game (USA) (Rev A)"));
        assert!(v("Game (USA) (v1.10)") > v("Game (USA) (v1.2)"));
        assert!(v("Game (U) (V1.1)") > v("Game (U) (V1.0)"));
        assert!(v("Game (J) (REV01)") > v("Game (J) (REV00)"));
        assert!(v("Game (U) (PRG1)") > v("Game (U) (PRG0)"));
        assert!(v("Game Rev 1 (1990)(Pub)(EU)") > v("Game (1990)(Pub)(EU)"));
        assert!(v("Game v1.1 (1990)(Pub)(EU)") > v("Game v1.0 (1990)(Pub)(EU)"));
    }

    #[test]
    fn re_releases_by_whole_words() {
        assert!(parse("Game (USA) (Virtual Console)").has(Flag::Rerelease));
        assert!(parse("Game (USA) (Wii U Virtual Console)").has(Flag::Rerelease));
        assert!(
            parse("Game (USA, Europe) (Virtual Console, Classic Mini, Switch Online)")
                .has(Flag::Rerelease)
        );
        assert!(parse("Game (World) (Retro-Bit)").has(Flag::Rerelease));
        assert!(parse("Game (USA) (Mega Drive Mini, Genesis Mini)").has(Flag::Rerelease));
        assert!(parse("Game (Japan) (Rerelease)").has(Flag::Rerelease));
        assert!(!parse("Game (USA) (Minigame Edition)").has(Flag::Rerelease));
        assert!(!parse("Game (USA) (Steampunk)").has(Flag::Rerelease));
    }

    #[test]
    fn programs_and_bios() {
        assert!(parse("Tool (Europe) (Program) (Unl)").has(Flag::Program));
        assert!(parse("Cart (USA, Europe) (Proto) (Test Program)").has(Flag::Program));
        assert!(!parse("Game (USA) (Program Disk)").has(Flag::Program));
        // The dated convention's disk label.
        assert!(!parse("Game (1990)(Pub)(Disk 1 of 2)(Program)").has(Flag::Program));
        assert!(parse("[BIOS] Console (Japan)").has(Flag::Bios));
    }

    #[test]
    fn names_that_are_not_statuses() {
        assert!(
            parse("Game (1993)(Alpha Helix Productions)(DE)")
                .flags
                .is_empty()
        );
        assert!(
            parse("Tool (1987)(Software Pirates, Inc.)")
                .flags
                .is_empty()
        );
        assert!(parse("Game (1990)(Demo Team)(US)").flags.is_empty());
        assert!(parse("Game (English, Alpha license)").flags.is_empty());
        assert!(parse("Road Racer (Prototype - Alpha 5)").has(Flag::Proto));
        assert!(parse("Game (USA) (Alpha)").has(Flag::Beta));
        assert!(
            of_entry("xyz", "Game (set 1, encrypted program)")
                .flags
                .is_empty()
        );
        assert!(parse("Game (bootleg?)").has(Flag::Pirate));
        assert!(parse("Game (Japan, prototype?)").has(Flag::Proto));
        assert!(parse("Game [Homebrew, Published by Someone]").has(Flag::Homebrew));
    }

    #[test]
    fn arcade_descriptions() {
        assert!(of_entry("sf2b", "Street Fighter II (bootleg)").has(Flag::Pirate));
        assert!(of_entry("xyz", "Game (prototype)").has(Flag::Proto));
        assert!(of_entry("xyz", "Game (World 910522)").regions.is_empty());
    }
}

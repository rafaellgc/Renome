//! Which games of the DATs are looked at: a few lines of terms, so a
//! collection of one region, or of games with a word in the name, can be
//! checked without the rest of the DAT counting as missing.
//!
//! One term per line. Plain text: the game's name has it (capitals do
//! not matter). `/expression/`: the name matches the regular
//! expression. `region:Europe`: the name has `(…Europe…)` among its
//! parenthesised tags (the tags are split at commas). A leading `-`
//! leaves out what the term matches. A game stays when it matches any
//! term that includes (or there is none) and no term that leaves out.

use regex::{Regex, RegexBuilder};

use super::dat::{Dat, Entry};

enum Test {
    Text(String),
    Pattern(Regex),
    Region(String),
}

struct Term {
    test: Test,
    out: bool,
}

pub struct Filter {
    terms: Vec<Term>,
}

impl Filter {
    /// `romBadFilter` when a line holds an expression that is not one.
    pub fn parse(text: &str) -> Result<Filter, String> {
        let mut terms = Vec::new();
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let (out, line) = match line.strip_prefix('-') {
                Some(rest) if !rest.trim().is_empty() => (true, rest.trim()),
                _ => (false, line),
            };
            let test = if line.len() > 2 && line.starts_with('/') && line.ends_with('/') {
                let re = RegexBuilder::new(&line[1..line.len() - 1])
                    .case_insensitive(true)
                    .size_limit(1 << 20)
                    .build()
                    .map_err(|_| "romBadFilter".to_string())?;
                Test::Pattern(re)
            } else if let Some(r) = line
                .strip_prefix("region:")
                .or_else(|| line.strip_prefix("Region:"))
            {
                Test::Region(r.trim().to_lowercase())
            } else {
                Test::Text(line.to_lowercase())
            };
            terms.push(Term { test, out });
        }
        Ok(Filter { terms })
    }

    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
    }

    fn hits(test: &Test, name: &str) -> bool {
        match test {
            Test::Text(t) => name.to_lowercase().contains(t),
            Test::Pattern(re) => re.is_match(name),
            Test::Region(r) => tags(name).any(|t| t == *r),
        }
    }

    /// Whether the game of this name is looked at.
    pub fn keeps(&self, name: &str) -> bool {
        let mut any_in = false;
        let mut in_hit = false;
        for t in &self.terms {
            let hit = Self::hits(&t.test, name);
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

    /// Takes the games left out away; how many were.
    pub fn apply(&self, dat: &mut Dat) -> usize {
        if self.is_empty() {
            return 0;
        }
        let before = dat.entries.len();
        dat.entries.retain(|e: &Entry| self.keeps(&e.name));
        before - dat.entries.len()
    }
}

/// The comma-separated words inside the parentheses of a name, lowercase.
fn tags(name: &str) -> impl Iterator<Item = String> + '_ {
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
}

//! Base dictionaries: name to class (and defences), behind a trait.
//!
//! The icon-pack index implements `lookup` only; the overlay chains `[index, seed]` via
//! [`ChainDictionary`]. The shipped seed uses only the repo's embedded data.
//!
//! No GUI types, no file IO.

use super::item::DefenceBits;
use crate::defaults::PRICES_FALLBACK;
use crate::models::prices::PricesFile;
use std::collections::HashMap;

/// Longest word n-gram tried by the longest-base search.
pub const MAX_NGRAM_WORDS: usize = 12;
/// Words of the searched text considered.
const MAX_SEARCH_WORDS: usize = 32;

/// What a dictionary knows about a base.
#[derive(Debug, Clone, PartialEq)]
pub struct BaseInfo {
    pub name: String,
    pub class: Option<String>,
    pub defences: Option<DefenceBits>,
}

/// A dictionary hit with its byte range in the searched text.
#[derive(Debug, Clone, PartialEq)]
pub struct BaseMatch {
    pub info: BaseInfo,
    pub start: usize,
    pub end: usize,
}

/// A source of known bases. Implementers provide only `lookup`.
pub trait BaseDictionary {
    /// Exact lookup of a base name.
    fn lookup(&self, name: &str) -> Option<BaseInfo>;

    /// The longest known base inside `text`: word n-grams, longest first, leftmost on ties.
    fn longest_base_in(&self, text: &str) -> Option<BaseMatch> {
        let mut words: Vec<(usize, usize)> = Vec::new();
        let mut start: Option<usize> = None;
        for (i, c) in text.char_indices() {
            if c.is_whitespace() {
                if let Some(s) = start.take() {
                    words.push((s, i));
                    if words.len() >= MAX_SEARCH_WORDS {
                        break;
                    }
                }
            } else if start.is_none() {
                start = Some(i);
            }
        }
        if words.len() < MAX_SEARCH_WORDS
            && let Some(s) = start
        {
            words.push((s, text.len()));
        }
        for n in (1..=MAX_NGRAM_WORDS.min(words.len())).rev() {
            for i in 0..=(words.len() - n) {
                let (s, e) = (words[i].0, words[i + n - 1].1);
                if let Some(info) = self.lookup(&text[s..e]) {
                    return Some(BaseMatch {
                        info,
                        start: s,
                        end: e,
                    });
                }
            }
        }
        None
    }
}

/// Exact, case-sensitive map of bases.
pub struct SeedDictionary {
    map: HashMap<String, BaseInfo>,
}

impl SeedDictionary {
    /// Every base of the embedded `prices-fallback.json` with its class.
    pub fn builtin() -> Result<Self, String> {
        let file: PricesFile = serde_json::from_str(PRICES_FALLBACK.text)
            .map_err(|e| format!("prices-fallback.json (built in): {e}"))?;
        Ok(Self::from_entries(file.items.into_iter().map(|p| {
            BaseInfo {
                name: p.base_type,
                class: Some(p.class),
                defences: None,
            }
        })))
    }

    pub fn from_entries(entries: impl IntoIterator<Item = BaseInfo>) -> Self {
        let mut map = HashMap::new();
        for e in entries {
            map.entry(e.name.clone()).or_insert(e);
        }
        Self { map }
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

impl BaseDictionary for SeedDictionary {
    fn lookup(&self, name: &str) -> Option<BaseInfo> {
        self.map.get(name).cloned()
    }
}

/// Several dictionaries; the first hit wins.
pub struct ChainDictionary(pub Vec<Box<dyn BaseDictionary>>);

impl BaseDictionary for ChainDictionary {
    fn lookup(&self, name: &str) -> Option<BaseInfo> {
        self.0.iter().find_map(|d| d.lookup(name))
    }
}

/// Knows nothing.
pub struct EmptyDictionary;

impl BaseDictionary for EmptyDictionary {
    fn lookup(&self, _name: &str) -> Option<BaseInfo> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(name: &str, class: &str) -> BaseInfo {
        BaseInfo {
            name: name.into(),
            class: Some(class.into()),
            defences: None,
        }
    }

    #[test]
    fn builtin_seed() {
        let d = SeedDictionary::builtin().expect("embedded data parses");
        assert!(!d.is_empty() && d.len() > 10);
        assert_eq!(
            d.lookup("Divine Orb").unwrap().class.as_deref(),
            Some("Stackable Currency")
        );
        let file: PricesFile = serde_json::from_str(PRICES_FALLBACK.text).unwrap();
        let rune = file
            .items
            .iter()
            .find(|p| p.base_type == "Iron Rune")
            .or_else(|| file.items.iter().find(|p| p.class == "Augment"))
            .expect("a rune base");
        assert_eq!(
            d.lookup(&rune.base_type).unwrap().class.as_deref(),
            Some(rune.class.as_str())
        );
    }

    #[test]
    fn longest_base_wins_with_range() {
        let d = SeedDictionary::from_entries([
            info("Life Flask", "Life Flasks"),
            info("Greater Life Flask", "Life Flasks"),
        ]);
        let text = "Distilled Greater Life Flask of the Opossum";
        let m = d.longest_base_in(text).unwrap();
        assert_eq!(m.info.name, "Greater Life Flask");
        assert_eq!(&text[m.start..m.end], "Greater Life Flask");
        assert!(d.longest_base_in("Plain Rope").is_none());
    }

    #[test]
    fn search_is_bounded() {
        let d = SeedDictionary::from_entries([info("Life Flask", "Life Flasks")]);
        let text = "word ".repeat(10_000);
        let t = std::time::Instant::now();
        assert!(d.longest_base_in(&text).is_none());
        assert!(t.elapsed() < std::time::Duration::from_secs(1));
    }

    #[test]
    fn chain_and_empty() {
        let a = SeedDictionary::from_entries([info("X", "A")]);
        let b = SeedDictionary::from_entries([info("X", "B"), info("Y", "B")]);
        let c = ChainDictionary(vec![Box::new(a), Box::new(b)]);
        assert_eq!(c.lookup("X").unwrap().class.as_deref(), Some("A"));
        assert_eq!(c.lookup("Y").unwrap().class.as_deref(), Some("B"));
        assert!(EmptyDictionary.lookup("X").is_none());
    }
}

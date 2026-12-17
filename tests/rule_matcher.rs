//! The rule matcher over the item-text corpus: never panics on the shipped and sample filters,
//! and gives the expected chains for hand-picked items against a hand-written filter. Reads only
//! committed fixtures; spawns nothing.

mod picker_common;

use std::collections::HashMap;
use std::path::PathBuf;

use ferrisfilter::filter::{self, BlockKeyword};
use ferrisfilter::overlay::rules::{RowAction, WorkingFilter};
use ferrisfilter::picker::Item;
use ferrisfilter::picker::matcher::{MatchResult, Subject, match_item};
use ferrisfilter::picker::parse::parse_item;
use picker_common::{corpus_dictionary, samples, text};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Base name -> (width, height) from the committed icon index.
fn footprints() -> HashMap<String, (u8, u8)> {
    let s = std::fs::read_to_string(root().join("assets/poe2/items/item-icons.json"))
        .expect("read item-icons.json");
    let j: serde_json::Value = serde_json::from_str(&s).expect("index parses");
    j["bases"]
        .as_array()
        .expect("bases")
        .iter()
        .filter_map(|b| {
            let c = b["cells"].as_array()?;
            Some((
                b["name"].as_str()?.to_string(),
                (c.first()?.as_u64()? as u8, c.get(1)?.as_u64()? as u8),
            ))
        })
        .collect()
}

/// Every corpus item that parses, with its stem.
fn items() -> Vec<(String, Item)> {
    let dict = corpus_dictionary();
    samples()
        .into_iter()
        .filter_map(|(stem, bytes)| parse_item(text(&bytes), &dict).ok().map(|i| (stem, i)))
        .collect()
}

fn filters() -> Vec<(String, Vec<u8>)> {
    let mut v = vec![(
        "tests/fixtures/seed-universal.filter".to_string(),
        std::fs::read(root().join("tests/fixtures/seed-universal.filter")).expect("seed filter"),
    )];
    for e in std::fs::read_dir(root().join("tests/fixtures/parser")).expect("parser fixtures") {
        let p = e.expect("entry").path();
        if p.extension().is_some_and(|x| x == "filter") {
            let name = format!(
                "tests/fixtures/parser/{}",
                p.file_name().unwrap().to_string_lossy()
            );
            v.push((name, std::fs::read(&p).expect("read filter")));
        }
    }
    v
}

#[test]
fn corpus_over_sample_filters_never_panics() {
    let items = items();
    assert!(items.len() >= 30, "corpus shrank: {}", items.len());
    let fp = footprints();
    let filters = filters();
    assert!(filters.len() >= 2);
    for (name, bytes) in &filters {
        let doc = filter::parse(bytes).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let mut caught = 0;
        for (stem, item) in &items {
            let foot = item.base_type.as_ref().and_then(|b| fp.get(b)).copied();
            let r = match_item(&doc, Subject::new(item, foot));
            // The visibility is always the last chain entry's keyword.
            assert_eq!(
                r.visibility,
                r.chain.last().map(|m| m.keyword),
                "{name}: {stem}"
            );
            // Only the last entry may lack Continue.
            assert!(
                r.chain.iter().rev().skip(1).all(|m| m.continues),
                "{name}: {stem}"
            );
            if !r.is_game_default() {
                caught += 1;
            }
        }
        // Both filters catch at least some of the corpus.
        assert!(caught > 0, "{name}: nothing caught");
    }
}

#[test]
fn malformed_and_truncated_filters_never_panic() {
    let items = items();
    let seed = std::fs::read(root().join("tests/fixtures/seed-universal.filter")).unwrap();
    let seed = String::from_utf8(seed).unwrap();
    // Every prefix cut at a line boundary, plus a few garbage lines.
    let lines: Vec<&str> = seed.lines().collect();
    for cut in (0..lines.len()).step_by(7) {
        let mut text = lines[..cut].join("\n");
        text.push_str("\n  Rarity >>> Rare\n  BaseType == \"\n  Sockets >= \n  Class\n");
        let doc = filter::parse(text.as_bytes()).unwrap();
        for (_, item) in &items {
            let _ = match_item(&doc, Subject::new(item, None));
        }
    }
}

const HAND: &str = "\
# ff:name Currency glow
Show
  Class == \"Stackable Currency\"
  SetFontSize 40
  Continue

Hide
  BaseType == \"Chaos Orb\" # ff:off \"Divine Orb\"

Show
  BaseType == \"Divine Orb\"
  Rarity Normal

Hide
  AreaLevel >= 65
  Class \"Boots\"

Show
  Class \"Boots\"
  Identified False
  Rarity Rare

Show
  WaystoneTier >= 15
  Corrupted True
  Continue

Hide
  Class == \"Waystones\"
  ItemLevel < 70

Show
  Class \"Waystones\"

Show
  Class \"Gems\"
  Quality >= 20
  GemLevel >= 19

Show
  Class \"Charms\"
  Quality >= 15

Hide
  Class \"Charms\"
  Rarity <= Magic

# Show
# \tClass \"Swords\"

Show
  Sockets >= 2
  Quality >= 8
  Class \"Swords\"
";

fn item(stem: &str) -> Item {
    items()
        .into_iter()
        .find(|(s, _)| s == stem)
        .unwrap_or_else(|| panic!("corpus item {stem}"))
        .1
}

fn chain(r: &MatchResult) -> Vec<usize> {
    r.chain.iter().map(|m| m.index).collect()
}

fn run(stem: &str) -> MatchResult {
    let doc = filter::parse(HAND.as_bytes()).unwrap();
    match_item(&doc, Subject::new(&item(stem), None))
}

/// (stem, chain, visibility, rules passed over by unknown conditions)
type Case = (
    &'static str,
    &'static [usize],
    Option<BlockKeyword>,
    &'static [usize],
);

#[test]
fn hand_picked_chains() {
    use BlockKeyword::{Hide, Show};
    let cases: &[Case] = &[
        // Continue, then exact BaseType (the # ff:off entry of rule 2 never matches).
        ("currency-divine-orb", &[1, 3], Some(Show), &[]),
        // AreaLevel is unknown, so rule 4 is passed over.
        ("unidentified-rare-boots", &[5], Some(Show), &[4]),
        // Continue on tier and corruption; item level 79 is not < 70.
        ("waystone-rare-t16-corrupted", &[6, 8], Some(Show), &[]),
        // `Class "Gems"` is a substring of `Skill Gems`.
        ("skill-gem-devour", &[9], Some(Show), &[]),
        // Quality 14 misses rule 10; Magic is <= Magic.
        ("magic-charm-quality", &[11], Some(Hide), &[]),
        // The disabled rule 12 is skipped but keeps its number.
        ("rare-one-hand-sword-sockets", &[13], Some(Show), &[]),
        // Nothing catches a bow: the game default.
        ("rare-bow", &[], None, &[]),
    ];
    for (stem, want, vis, unknown) in cases {
        let r = run(stem);
        assert_eq!(chain(&r), *want, "{stem}");
        assert_eq!(r.visibility, *vis, "{stem}");
        let u: Vec<usize> = r.unknown.iter().map(|u| u.index).collect();
        assert_eq!(u, *unknown, "{stem}");
        assert!(r.chain.iter().all(|m| !m.economy), "{stem}");
    }
    let boots = run("unidentified-rare-boots");
    assert_eq!(boots.unknown[0].keywords, vec!["AreaLevel".to_string()]);
}

#[test]
fn matcher_reads_unapplied_edits() {
    let mut wf = WorkingFilter::from_text(HAND);
    let divine = item("currency-divine-orb");
    let r = match_item(wf.document(), Subject::new(&divine, None));
    assert_eq!(chain(&r), vec![1, 3]);
    // Disable rule 3 in memory: the divine falls through to the game default after rule 1.
    let id = wf.rows()[2].id;
    wf.apply_action(RowAction::SetEnabled(id, false));
    let r = match_item(wf.document(), Subject::new(&divine, None));
    assert_eq!(chain(&r), vec![1]);
    assert_eq!(r.visibility, Some(BlockKeyword::Show));
    assert!(r.terminal().is_none());
    // The row ids are the matched ids.
    assert_eq!(r.chain[0].id, wf.rows()[0].id);
}

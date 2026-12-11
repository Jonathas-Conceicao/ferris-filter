//! Shared helpers for the picker integration tests: the item-text corpus and a test-only corpus
//! dictionary. Reads only committed fixtures; spawns nothing.
#![allow(dead_code)]

use std::fs;
use std::path::PathBuf;

use ferrisfilter::picker::{BaseInfo, ChainDictionary, DefenceBits, SeedDictionary};
use serde_json::Value;

pub fn corpus_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/item-text")
}

/// Sorted (stem, bytes) of every `*.txt` sample.
pub fn samples() -> Vec<(String, Vec<u8>)> {
    let mut v: Vec<(String, Vec<u8>)> = fs::read_dir(corpus_dir())
        .expect("read tests/fixtures/item-text")
        .map(|e| e.expect("dir entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "txt"))
        .map(|p| {
            let stem = p.file_stem().unwrap().to_string_lossy().into_owned();
            let bytes = fs::read(&p).expect("read sample");
            (stem, bytes)
        })
        .collect();
    v.sort();
    v
}

pub fn sidecar(stem: &str) -> Value {
    let p = corpus_dir().join(format!("{stem}.expected.json"));
    let s = fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("tests/fixtures/item-text/{stem}.expected.json: {e}"));
    serde_json::from_str(&s)
        .unwrap_or_else(|e| panic!("tests/fixtures/item-text/{stem}.expected.json: {e}"))
}

pub fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).expect("sample is UTF-8")
}

fn base(name: &str, class: &str, d: Option<(bool, bool, bool)>) -> BaseInfo {
    BaseInfo {
        name: name.into(),
        class: Some(class.into()),
        defences: d.map(|(armour, evasion, energy_shield)| DefenceBits {
            armour,
            evasion,
            energy_shield,
        }),
    }
}

/// Test-only corpus bases chained before the shipped seed. `Sapphire Jewel` is an invented
/// reconstruction and stays in test code only. `Ancient Relic` is left out on purpose.
pub fn corpus_dictionary() -> ChainDictionary {
    let corpus = SeedDictionary::from_entries([
        base(
            "Soldier Cuirass",
            "Body Armours",
            Some((true, false, false)),
        ),
        base("Divine Crown", "Helmets", Some((true, false, true))),
        base("Hardwood Targe", "Targes", Some((true, true, false))),
        base("Broadsword", "One Hand Swords", None),
        base("Flamberge", "Two Hand Swords", None),
        base("Glass Shank", "Daggers", None),
        base("Jaw Trap", "Traps", None),
        base(
            "Splintered Tower Shield",
            "Tower Shields",
            Some((true, false, false)),
        ),
        base(
            "Blazon Crest Shield",
            "Crest Shields",
            Some((true, false, true)),
        ),
        base("Dunerunner Sandals", "Boots", Some((false, false, true))),
        base("Crystal Focus", "Foci", Some((false, false, true))),
        base("Temple Maul", "Two Hand Maces", None),
        base("Silver Charm", "Charms", None),
        base("Greater Life Flask", "Life Flasks", None),
        base("Sapphire Jewel", "Jewels", None),
    ]);
    ChainDictionary(vec![
        Box::new(corpus),
        Box::new(SeedDictionary::builtin().expect("embedded seed parses")),
    ])
}

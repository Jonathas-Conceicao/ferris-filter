//! Data-driven parser test: every corpus sample under `tests/fixtures/item-text` is parsed and
//! compared with its `.expected.json` sidecar. Reads only committed fixtures; spawns nothing.

mod picker_common;

use ferrisfilter::picker::parse::parse_item;
use ferrisfilter::picker::{BaseRecovery, EmptyDictionary};
use picker_common::{corpus_dictionary, samples, sidecar, text};

#[test]
fn corpus_matches_sidecars() {
    let dict = corpus_dictionary();
    let mut bad: Vec<String> = Vec::new();
    for (stem, bytes) in samples() {
        let j = sidecar(&stem);
        if !j["refused"].is_null() {
            continue;
        }
        let rel = format!("tests/fixtures/item-text/{stem}.txt");
        let item = match parse_item(text(&bytes), &dict) {
            Ok(i) => i,
            Err(e) => {
                bad.push(format!("{rel}: refused: {e}"));
                continue;
            }
        };
        let mut check = |field: &str, want: Option<String>, got: Option<String>| {
            if want != got {
                bad.push(format!("{rel}: {field}: expected {want:?}, got {got:?}"));
            }
        };
        let s = |k: &str| j[k].as_str().map(str::to_owned);
        let n = |k: &str| j[k].as_i64().map(|v| v.to_string());
        check("item_class", s("item_class"), item.item_class.clone());
        check("rarity", s("rarity"), Some(item.rarity.label().to_string()));
        check("name", s("name"), Some(item.name.clone()));
        check("base_line", s("base_line"), item.base_line.clone());
        check("base_type", s("base_type"), item.base_type.clone());
        check(
            "base_recovery",
            s("base_recovery"),
            Some(item.base_recovery.as_str().to_string()),
        );
        check(
            "item_level",
            n("item_level"),
            item.item_level.map(|v| v.to_string()),
        );
        check("quality", n("quality"), item.quality.map(|v| v.to_string()));
        check(
            "rune_sockets",
            Some(j["rune_sockets"].as_i64().unwrap_or(0).to_string()),
            Some(item.rune_sockets.to_string()),
        );
        check(
            "stack_size",
            n("stack_size"),
            item.stack_size.map(|v| v.to_string()),
        );
        check(
            "unidentified",
            Some(j["unidentified"].as_bool().unwrap().to_string()),
            Some(item.unidentified.to_string()),
        );
        check(
            "unidentified_tier",
            n("unidentified_tier"),
            item.unidentified_tier.map(|v| v.to_string()),
        );
        check(
            "waystone_tier",
            n("waystone_tier"),
            item.waystone_tier.map(|v| v.to_string()),
        );
        check(
            "corrupted",
            Some(j["corrupted"].as_bool().unwrap().to_string()),
            Some(item.corrupted.to_string()),
        );
        check(
            "gem_level",
            n("gem_level"),
            item.gem_level.map(|v| v.to_string()),
        );
        check(
            "defences",
            s("defences"),
            item.defences.and_then(|b| b.label()).map(str::to_string),
        );
    }
    assert!(bad.is_empty(), "corpus mismatches:\n{}", bad.join("\n"));
}

#[test]
fn negatives_are_refused_with_reason() {
    let dict = corpus_dictionary();
    let mut seen = 0;
    for (stem, bytes) in samples() {
        let j = sidecar(&stem);
        let Some(want) = j["refused"].as_str() else {
            continue;
        };
        seen += 1;
        let rel = format!("tests/fixtures/item-text/{stem}.txt");
        let err = parse_item(&String::from_utf8_lossy(&bytes), &dict)
            .expect_err(&format!("{rel}: must be refused"));
        assert!(
            err.reason.to_lowercase().contains(want),
            "{rel}: reason `{}` lacks `{want}`",
            err.reason
        );
    }
    assert_eq!(seen, 4, "four negative samples expected");
}

#[test]
fn magic_names_degrade_to_class_without_dictionary() {
    let mut seen = 0;
    for (stem, bytes) in samples() {
        let j = sidecar(&stem);
        if j["base_recovery"].as_str() != Some("magic-name") {
            continue;
        }
        seen += 1;
        let rel = format!("tests/fixtures/item-text/{stem}.txt");
        let item = parse_item(text(&bytes), &EmptyDictionary)
            .unwrap_or_else(|e| panic!("{rel}: must still parse: {e}"));
        assert_eq!(item.base_recovery, BaseRecovery::ClassOnly, "{rel}");
        assert_eq!(item.base_type, None, "{rel}");
    }
    assert!(seen >= 4, "magic-name samples expected, saw {seen}");
}

#[test]
fn unique_name_only_for_identified_uniques() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/item-text");
    let bytes = std::fs::read(dir.join("unique-focus.txt")).unwrap();
    let item = parse_item(text(&bytes), &EmptyDictionary).unwrap();
    assert_eq!(item.unique_name(), Some("Quiet Tempest"));

    let unid = "Item Class: Foci\r\nRarity: Unique\r\nCrystal Focus\r\n--------\r\nItem Level: 70\r\n--------\r\nUnidentified\r\n";
    let item = parse_item(unid, &EmptyDictionary).unwrap();
    assert!(item.unidentified);
    assert_eq!(item.unique_name(), None);

    let bytes = std::fs::read(dir.join("unidentified-rare-boots.txt")).unwrap();
    let item = parse_item(text(&bytes), &EmptyDictionary).unwrap();
    assert_eq!(item.unique_name(), None);
}

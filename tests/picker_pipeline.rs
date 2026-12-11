//! End-to-end picker pipeline over the item-text corpus: text -> `parse_item` -> `PickerState` ->
//! `RuleSpec` -> grammar gate -> `PickSession`. Reads only committed fixtures; spawns nothing;
//! never resolves real folders.

mod picker_common;

use ferrisfilter::overlay::classes::ClassCatalog;
use ferrisfilter::overlay::rules::WorkingFilter;
use ferrisfilter::picker::entries::{ChipKind, Ctx, EntryId, Stage};
use ferrisfilter::picker::item::{Item, ItemRarity};
use ferrisfilter::picker::parse::parse_item;
use ferrisfilter::picker::session::{CancelOutcome, PickSession, gate};
use ferrisfilter::picker::spec::NO_CONDITIONS_REASON;
use ferrisfilter::picker::state::{PickerState, RARITY_OPS, RARITY_VALUES};
use picker_common::{corpus_dictionary, samples, sidecar, text};

fn catalog() -> ClassCatalog {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cfg = ferrisfilter::loader::load_config(
        &format!("{dir}/config.json"),
        &format!("{dir}/tests/fixtures/seed-styles.json"),
    )
    .expect("config loads");
    ClassCatalog::from_config(&cfg)
}

/// (stem, sidecar, parsed item) for every non-negative sample.
fn items() -> Vec<(String, serde_json::Value, Item)> {
    let dict = corpus_dictionary();
    samples()
        .into_iter()
        .filter_map(|(stem, bytes)| {
            let j = sidecar(&stem);
            if !j["refused"].is_null() {
                return None;
            }
            let item = parse_item(text(&bytes), &dict)
                .unwrap_or_else(|e| panic!("tests/fixtures/item-text/{stem}.txt: refused: {e}"));
            Some((stem, j, item))
        })
        .collect()
}

fn rel(stem: &str) -> String {
    format!("tests/fixtures/item-text/{stem}.txt")
}

/// Every position a line can take from `base`: each stage of a cycle (by clicks), `Any`, the
/// smallest, the item's and the largest value of a slider.
fn variants(base: &PickerState, id: EntryId) -> Vec<(String, PickerState)> {
    let chip = base.chip(id).expect("line present");
    match &chip.kind {
        ChipKind::Cycle { stages, .. } => (0..stages.len())
            .map(|n| {
                let mut st = base.clone();
                for _ in 0..n {
                    st.advance(id);
                }
                let label = st.chip(id).unwrap().stage().label().to_string();
                (format!("{id:?} +{n} ({label})"), st)
            })
            .collect(),
        ChipKind::Slider(s) => [None, Some(s.min), s.item_value, Some(s.max)]
            .into_iter()
            .map(|v| {
                let mut st = base.clone();
                st.set_slider(id, v);
                (format!("{id:?} = {v:?}"), st)
            })
            .collect(),
    }
}

/// Every line at `Any` and the Rarity value at `Any`.
fn all_any(st: &mut PickerState) {
    // Defences first: Base may not sit at Any while it is on.
    let mut ids: Vec<EntryId> = st.chips().iter().map(|c| c.id).collect();
    ids.sort_by_key(|id| *id != EntryId::Defences);
    for id in ids {
        if !st.set_slider(id, None) {
            for _ in 0..10 {
                if st.chip(id).unwrap().stage().is_off() {
                    break;
                }
                st.advance(id);
            }
        }
    }
    st.set_rarity_value(None);
}

#[test]
fn defaults_for_every_sample() {
    let cat = catalog();
    let ctx = Ctx { classes: &cat };
    let all = items();
    assert!(all.len() >= 30, "corpus shrank: {}", all.len());
    for (stem, j, item) in &all {
        let st = PickerState::new(item, &ctx);
        let r = rel(stem);
        for c in st.chips() {
            match &c.kind {
                ChipKind::Cycle { at, .. } if c.id == EntryId::Corrupted => {
                    assert_eq!(*at, if item.corrupted { 2 } else { 0 }, "{r}: Corrupted")
                }
                ChipKind::Cycle { at, .. } => assert_eq!(*at, 0, "{r}: {:?} not strictest", c.id),
                ChipKind::Slider(s) => assert_eq!(s.value, s.item_value, "{r}: {:?}", c.id),
            }
        }
        assert_eq!(st.style(), "unchanged", "{r}");
        let base = j["base_type"]
            .as_str()
            .map(str::to_string)
            .or_else(|| item.filter_class.clone())
            .or_else(|| item.item_class.clone());
        if let Some(b) = base {
            assert_eq!(st.name(), format!("Picked: {b}"), "{r}");
        }
        assert!(st.chip(EntryId::Corrupted).is_some(), "{r}: Corrupted line");
        assert_eq!(
            st.chip(EntryId::Corrupted).unwrap().is_on(),
            item.corrupted,
            "{r}: Corrupted default"
        );
        let gear = matches!(
            item.rarity,
            ItemRarity::Normal | ItemRarity::Magic | ItemRarity::Rare | ItemRarity::Unique
        ) && item.stack_size.is_none()
            && !matches!(
                item.filter_class.as_deref(),
                Some("Waystones" | "Quest Items")
            );
        assert_eq!(
            st.chip(EntryId::UnidentifiedTier).is_some(),
            gear,
            "{r}: Unidentified tier line"
        );
        if let Some(c) = st.chip(EntryId::UnidentifiedTier) {
            assert_eq!(
                c.is_on(),
                item.unidentified && item.unidentified_tier.is_some(),
                "{r}: Unidentified tier default"
            );
        }
        if j["waystone_tier"].is_number() {
            assert!(
                st.chip(EntryId::WaystoneTier).is_some(),
                "{r}: WaystoneTier"
            );
        }
        if j["unidentified_tier"].is_number() && gear {
            assert!(
                st.chip(EntryId::UnidentifiedTier).unwrap().is_on(),
                "{r}: UnidentifiedTier"
            );
        }
        if matches!(item.rarity, ItemRarity::Currency | ItemRarity::Gem) {
            assert!(!st.rarity_available(), "{r}: rarity");
        }
    }
}

fn check(failures: &mut Vec<String>, stem: &str, what: &str, st: &PickerState) {
    let spec = st.rule_spec();
    match spec.confirmable() {
        Err(reason) => {
            if reason != NO_CONDITIONS_REASON
                || !(spec.condition_lines.is_empty() && spec.defence_mask.unwrap_or(0) == 0)
            {
                failures.push(format!(
                    "{}: {what}: bad unconfirmable: {reason}",
                    rel(stem)
                ));
            }
        }
        Ok(()) => {
            if let Err(e) = gate(&spec) {
                failures.push(format!("{}: {what}: {e}", rel(stem)));
            }
        }
    }
}

#[test]
fn every_stage_passes_the_gate() {
    let cat = catalog();
    let ctx = Ctx { classes: &cat };
    let mut failures = Vec::new();
    for (stem, _, item) in &items() {
        let base = PickerState::new(item, &ctx);
        check(&mut failures, stem, "all strictest", &base);
        for chip in base.chips() {
            for (what, st) in variants(&base, chip.id) {
                check(&mut failures, stem, &what, &st);
            }
        }
        // Every cycle at its loosest real stage, every slider at its smallest value.
        let mut loose = base.clone();
        for chip in base.chips() {
            match &chip.kind {
                ChipKind::Cycle { stages, .. } => {
                    if let Some(i) = stages.iter().rposition(|s| !s.is_off()) {
                        while loose.chip(chip.id).unwrap().stage() != stages[i] {
                            loose.advance(chip.id);
                        }
                    }
                }
                ChipKind::Slider(s) => {
                    loose.set_slider(chip.id, Some(s.min));
                }
            }
        }
        check(&mut failures, stem, "all loosest", &loose);
        if base.rarity_available() {
            for op in RARITY_OPS {
                for v in RARITY_VALUES {
                    let mut st = base.clone();
                    st.set_rarity_op(op);
                    st.set_rarity_value(v);
                    check(
                        &mut failures,
                        stem,
                        &format!("rarity {:?} {:?}", op, v),
                        &st,
                    );
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_line_wraps_back_to_where_it_started() {
    let cat = catalog();
    let ctx = Ctx { classes: &cat };
    for (stem, _, item) in &items() {
        let base = PickerState::new(item, &ctx);
        let defences_on = base
            .chip(EntryId::Defences)
            .is_some_and(|c| !c.stage().is_off());
        for chip in base.chips() {
            let (steps, any_visits) = match &chip.kind {
                ChipKind::Cycle { stages, .. } => {
                    // Currency and gem Base lines have no Any at all.
                    let has_any = stages.iter().any(Stage::is_off);
                    let skips = has_any && defences_on && chip.id == EntryId::Base;
                    (
                        stages.len() - usize::from(skips),
                        usize::from(has_any && !skips),
                    )
                }
                // A slider toggles: two clicks, one of them on Any.
                ChipKind::Slider(_) => (2, 1),
            };
            for back in [false, true] {
                let mut st = base.clone();
                let mut anys = 0;
                for _ in 0..steps {
                    if back {
                        st.retreat(chip.id);
                    } else {
                        st.advance(chip.id);
                    }
                    if st.chip(chip.id).unwrap().stage() == Stage::Off {
                        anys += 1;
                    }
                }
                let now = st.chip(chip.id).unwrap();
                assert_eq!(
                    now.stage(),
                    chip.stage(),
                    "{}: {:?} did not return (back: {back})",
                    rel(stem),
                    chip.id
                );
                // A line that starts at Any (Corrupted, Unidentified tier) also ends on it.
                let start_any = usize::from(chip.stage().is_off());
                assert_eq!(
                    anys,
                    any_visits.max(start_any),
                    "{}: {:?} Any visits (back: {back})",
                    rel(stem),
                    chip.id
                );
            }
        }
    }
}

const FILTER: &str = "# ff:name First\nShow\n\tClass == \"Rings\"\n\tSetFontSize 30\n\n\
# ff:name Second\nShow\n\tClass == \"Amulets\"\n\n\
################################################################################\n\
# ff:section Gear\n\
################################################################################\n\
# ff:name Third\nShow\n\tClass == \"Belts\"\n";

fn working() -> WorkingFilter {
    let mut wf = WorkingFilter::from_text(FILTER);
    wf.set_styles(
        ferrisfilter::loader::load_styles_str(
            ferrisfilter::defaults::STYLES_DEFAULT.text,
            "styles-default.json",
        )
        .map_err(|e| e.to_string()),
    );
    wf
}

fn named(wf: &WorkingFilter, name: &str) -> usize {
    wf.text()
        .lines()
        .filter(|l| l.trim_end() == format!("# ff:name {name}"))
        .count()
}

#[test]
fn session_sweep_and_cancel_per_sample() {
    let cat = catalog();
    let ctx = Ctx { classes: &cat };
    for (stem, _, item) in &items() {
        let r = rel(stem);
        let mut wf = working();
        let before = wf.text();
        let mut st = PickerState::new(item, &ctx);
        let mut sess = PickSession::start(&mut wf, &st.rule_spec())
            .unwrap_or_else(|e| panic!("{r}: start: {e}"));
        let name = st.name().to_string();
        assert!(wf.blocking().is_empty(), "{r}: blocking after start");
        assert_eq!(named(&wf, &name), 1, "{r}: rule count after start");
        let ids: Vec<EntryId> = st.chips().iter().map(|c| c.id).collect();
        for id in ids {
            let n = st.chip(id).unwrap().stages().len().max(2);
            for _ in 0..n {
                st.advance(id);
                let spec = st.rule_spec();
                let res = sess.sync(&mut wf, &spec);
                if spec.confirmable().is_err() {
                    assert!(res.is_err(), "{r}: {id:?}: unconfirmable synced");
                } else {
                    assert!(res.is_ok(), "{r}: {id:?}: {res:?}");
                }
                assert!(wf.blocking().is_empty(), "{r}: {id:?}: blocking");
                assert_eq!(named(&wf, &name), 1, "{r}: {id:?}: rule count");
            }
        }
        assert_eq!(sess.cancel(&mut wf), CancelOutcome::Deleted, "{r}");
        assert_eq!(wf.text(), before, "{r}: cancel not byte-exact");
        assert!(!wf.is_dirty(), "{r}: dirty after cancel");
    }
}

#[test]
fn no_condition_state_is_never_written() {
    let cat = catalog();
    let ctx = Ctx { classes: &cat };
    let (stem, _, item) = items()
        .into_iter()
        .find(|(s, _, _)| s == "rare-bow")
        .expect("rare-bow sample");
    let mut wf = working();
    let mut st = PickerState::new(&item, &ctx);
    let mut sess = PickSession::start(&mut wf, &st.rule_spec()).expect("start");
    let after_start = wf.text();
    all_any(&mut st);
    let spec = st.rule_spec();
    assert!(spec.confirmable().is_err(), "{}", rel(&stem));
    assert!(sess.sync(&mut wf, &spec).is_err());
    assert_eq!(wf.text(), after_start, "previous rule must stay");
}

/// Parse probe text with no dictionary and build the fresh state's spec.
fn probe(text: &str) -> (Item, ferrisfilter::picker::spec::RuleSpec) {
    let cat = catalog();
    let ctx = Ctx { classes: &cat };
    let item = parse_item(text, &ferrisfilter::picker::dictionary::EmptyDictionary)
        .unwrap_or_else(|e| panic!("{text:?}: refused: {e}"));
    let spec = PickerState::new(&item, &ctx).rule_spec();
    (item, spec)
}

/// A raw Item Class reaches the default name; it must be cleaned, and whatever the
/// gate accepts must start.
#[test]
fn default_name_from_raw_class_is_clean() {
    for text in [
        "Item Class: Ri\rngs\nRarity: Rare\nA\n",
        "Item Class: Ri\u{1b}ngs\nRarity: Rare\nA\n",
    ] {
        let (_, spec) = probe(text);
        assert!(
            !spec.name.chars().any(char::is_control),
            "{text:?}: {:?}",
            spec.name
        );
        if gate(&spec).is_ok() {
            let mut wf = working();
            PickSession::start(&mut wf, &spec)
                .unwrap_or_else(|e| panic!("{text:?}: gate ok but start failed: {e}"));
            assert!(!wf.text().contains('\u{1b}'));
        }
    }
    let mut bad = probe("Item Class: Rings\nRarity: Rare\nA\n").1;
    bad.name = "Picked: a\nb".into();
    assert!(gate(&bad).is_err());
}

/// No Item Class line, so no Base chip: Defences must not be offered alone, and
/// the gate refuses a defence mask without a class or base line.
#[test]
fn defences_never_without_a_class() {
    let (item, spec) = probe("Rarity: Magic\nShiny Thing\n--------\nArmour: 50\n");
    assert!(item.defences.is_some(), "the probe must carry defences");
    assert_eq!(spec.defence_mask.unwrap_or(0), 0, "{spec:?}");
    let mut bad = spec.clone();
    bad.defence_mask = Some(1);
    assert!(gate(&bad).is_err());
    bad.condition_lines.push("Class == \"Body Armours\"".into());
    assert!(gate(&bad).is_ok());
}

/// Degenerate clipboard numbers never become a stage (no `>= 0` tautology, no
/// saturated tier).
#[test]
fn degenerate_numbers_make_no_condition() {
    let cat = catalog();
    let ctx = Ctx { classes: &cat };
    for text in [
        "Item Class: Rings\nRarity: Rare\nA\nRuby Ring\n--------\nItem Level: 0\n",
        "Item Class: Stackable Currency\nRarity: Currency\nDivine Orb\n--------\nStack Size: 0/10\n",
        "Item Class: Rings\nRarity: Rare\nRuby Ring\n--------\nUnidentified (Tier 0)\n",
        "Item Class: Waystones\nRarity: Normal\nWaystone (Tier 300)\n",
        "Item Class: Rings\nRarity: Rare\nA\nRuby Ring\n--------\nQuality: 99999999999\n",
        // `>= 1` matches every item
        "Item Class: Stackable Currency\nRarity: Currency\nDivine Orb\n--------\nStack Size: 1/20\n",
        "Item Class: Rings\nRarity: Rare\nA\nRuby Ring\n--------\nItem Level: 1\n",
    ] {
        let (item, _) = probe(text);
        let mut st = PickerState::new(&item, &ctx);
        let ids: Vec<EntryId> = st.chips().iter().map(|c| c.id).collect();
        for &id in &ids {
            for (_, v) in variants(&st, id) {
                if let Stage::Lines { lines, .. } = v.chip(id).unwrap().stage() {
                    for l in lines {
                        let n: Option<u64> = l.rsplit(' ').next().and_then(|t| t.parse().ok());
                        assert!(
                            !l.ends_with(">= 0") && !l.ends_with("== 0"),
                            "{text:?}: {l}"
                        );
                        assert!(
                            l != "ItemLevel >= 1" && l != "StackSize >= 1",
                            "{text:?}: {l}"
                        );
                        assert!(n.is_none_or(|n| n <= 100), "{text:?}: {l}");
                    }
                }
            }
        }
        // With every line and Rarity at Any nothing is left to confirm, unless the Base line
        // has no Any (currency and gems always keep their base or class).
        all_any(&mut st);
        let base_floor = st.chip(EntryId::Base).is_some_and(|c| !c.stage().is_off());
        let want = if base_floor {
            Ok(())
        } else {
            Err(NO_CONDITIONS_REASON.to_string())
        };
        assert_eq!(gate(&st.rule_spec()), want, "{text:?}");
    }
}

#[test]
fn one_point_oh_classes_ladder_and_gear_lines() {
    let cat = catalog();
    let ctx = Ctx { classes: &cat };
    let all = items();
    for (stem, class, group) in [
        ("rare-one-hand-sword-sockets", "One Hand Swords", "WEAPONS"),
        (
            "normal-two-hand-sword-superior",
            "Two Hand Swords",
            "WEAPONS",
        ),
        ("magic-dagger", "Daggers", "WEAPONS"),
        ("rare-trap", "Traps", "WEAPONS"),
        ("normal-tower-shield", "Tower Shields", "ARMOUR"),
        ("rare-crest-shield", "Crest Shields", "ARMOUR"),
        ("normal-shield", "Targes", "ARMOUR"),
    ] {
        let (_, j, item) = all
            .iter()
            .find(|(s, _, _)| s == stem)
            .unwrap_or_else(|| panic!("missing sample {stem}"));
        let mut st = PickerState::new(item, &ctx);
        let base = st
            .chip(EntryId::Base)
            .unwrap_or_else(|| panic!("{stem}: no Base line"));
        let labels: Vec<&str> = base.stages().iter().map(|s| s.label()).collect();
        let want = [j["base_type"].as_str().unwrap(), class, group, "Any"];
        assert_eq!(labels, want, "{stem}: Base ladder");
        assert!(
            base.stages().last().unwrap().is_off(),
            "{stem}: last stage Any"
        );

        for (id, key) in [
            (EntryId::Quality, "quality"),
            (EntryId::Sockets, "rune_sockets"),
        ] {
            let chip = st.chip(id).unwrap_or_else(|| panic!("{stem}: {id:?} line"));
            let n = j[key].as_u64().unwrap_or(0);
            if n > 0 {
                assert!(chip.is_on(), "{stem}: {id:?} on");
                assert_eq!(
                    chip.slider().unwrap().value,
                    Some(n as u32),
                    "{stem}: {id:?}"
                );
            }
        }

        if st.chip(EntryId::Defences).is_some() {
            for _ in 0..10 {
                if st.chip(EntryId::Defences).unwrap().stage().is_off() {
                    break;
                }
                st.advance(EntryId::Defences);
            }
        }
        for _ in 0..3 {
            st.advance(EntryId::Base);
        }
        assert!(
            st.chip(EntryId::Base).unwrap().stage().is_off(),
            "{stem}: Base at Any"
        );
    }
}

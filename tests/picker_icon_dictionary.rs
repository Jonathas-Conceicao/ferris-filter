//! The icon index as the parser's dictionary. Reads committed files only; spawns nothing.

mod picker_common;

use std::path::PathBuf;
use std::sync::Arc;

use ferrisfilter::item_icons::{ItemIcons, pick_dictionary};
use ferrisfilter::overlay::classes::ClassCatalog;
use ferrisfilter::picker::entries::group_of;
use ferrisfilter::picker::parse::parse_item;
use ferrisfilter::picker::{BaseDictionary, DefenceBits};
use picker_common::{corpus_dir, text};

fn real() -> Arc<ItemIcons> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/poe2/items");
    Arc::new(ItemIcons::from_dirs(vec![dir]))
}

fn dict() -> ferrisfilter::picker::ChainDictionary {
    pick_dictionary(real()).expect("chain")
}

#[test]
fn armour_base_has_class_and_defences() {
    let b = dict().lookup("Soldier Cuirass").expect("known");
    assert_eq!(b.name, "Soldier Cuirass");
    let class = b.class.expect("class");
    eprintln!("pack class for Soldier Cuirass: {class}");
    let dir = env!("CARGO_MANIFEST_DIR");
    let cfg = ferrisfilter::loader::load_config(
        &format!("{dir}/config.json"),
        &format!("{dir}/tests/fixtures/seed-styles.json"),
    )
    .expect("config loads");
    let cat = ClassCatalog::from_config(&cfg);
    assert!(group_of(&cat, &class).is_some(), "{class}");
    assert_eq!(
        b.defences,
        Some(DefenceBits {
            armour: true,
            evasion: false,
            energy_shield: false
        })
    );
}

#[test]
fn zero_bits_are_none() {
    let b = dict().lookup("Divine Orb").expect("known");
    assert_eq!(b.defences, None);
}

#[test]
fn fuzzy_hit_keeps_the_queried_name() {
    let b = dict().lookup("Waystone").expect("fuzzy");
    assert_eq!(b.name, "Waystone");
}

#[test]
fn unknown_base_and_empty_pack() {
    assert!(
        ferrisfilter::item_icons::IconDictionary(real())
            .lookup("Ancient Relic")
            .is_none()
    );
    let empty = Arc::new(ItemIcons::from_dirs(vec![]));
    assert!(
        ferrisfilter::item_icons::IconDictionary(empty)
            .lookup("Divine Orb")
            .is_none()
    );
}

#[test]
fn empty_pack_still_resolves_the_seed() {
    let d = pick_dictionary(Arc::new(ItemIcons::from_dirs(vec![]))).expect("chain");
    assert!(d.lookup("Divine Orb").is_some());
}

#[test]
fn parse_uses_the_pack() {
    let bytes = std::fs::read(corpus_dir().join("rare-body-armour-sockets.txt")).unwrap();
    let item = parse_item(text(&bytes), &dict()).expect("parses");
    assert_eq!(item.base_type.as_deref(), Some("Soldier Cuirass"));
    assert!(item.defences.is_some());
}

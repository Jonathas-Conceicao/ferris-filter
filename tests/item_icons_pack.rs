//! Guards the committed item icon pack. Reads only committed files; spawns nothing.

use std::fs;
use std::path::PathBuf;

use ferrisfilter::item_icons::format::{
    Entry, FORMAT, HEADER_LEN, Header, INDEX_FILE, Index, NOTICE_FILE, PACK_FILE, fnv1a64,
    parse_build_id_hex,
};
use ferrisfilter::item_icons::{EMBEDDED_INDEX, ItemIcons};

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn items_dir() -> PathBuf {
    manifest().join("assets/poe2/items")
}

fn pack_bytes() -> Vec<u8> {
    fs::read(items_dir().join(PACK_FILE)).expect("read assets/poe2/items/item-icons.pack")
}

fn index() -> Index {
    let s = fs::read_to_string(items_dir().join(INDEX_FILE))
        .expect("read assets/poe2/items/item-icons.json");
    serde_json::from_str(&s).expect("parse assets/poe2/items/item-icons.json")
}

#[test]
fn header_hash_and_index_agree() {
    let pack = pack_bytes();
    let header = Header::decode(&pack).expect("pack header");
    assert_eq!(header.format, FORMAT);
    assert_eq!(
        fnv1a64(&pack[HEADER_LEN..]),
        header.build_id,
        "pack content hash differs from its header build id"
    );
    let idx = index();
    assert_eq!(idx.format, FORMAT, "index format");
    assert_eq!(
        parse_build_id_hex(&idx.build_id),
        Some(header.build_id),
        "index build_id differs from the pack header"
    );
    assert_eq!(
        idx.icon_count, header.count,
        "icon_count differs from the header"
    );
    Entry::decode_table(&pack[HEADER_LEN..], header.count, pack.len() as u64)
        .expect("pack table is valid");
}

#[test]
fn counts_and_references_are_sane() {
    let idx = index();
    assert!(idx.bases.len() >= 3000, "only {} bases", idx.bases.len());
    assert!(idx.icon_count >= 1500, "only {} icons", idx.icon_count);
    for b in &idx.bases {
        assert!(
            b.icon < idx.icon_count,
            "base {} points past the icon table",
            b.name
        );
    }
}

#[test]
fn chaos_orb_resolves_and_decodes() {
    let icons = ItemIcons::with_index(vec![items_dir()], EMBEDDED_INDEX);
    let info = icons.lookup("Chaos Orb").expect("Chaos Orb is indexed");
    let img = icons.rgba(info.icon).expect("Chaos Orb icon decodes");
    assert_eq!((img.width, img.height), (64, 64));
    assert!(icons.take_warning().is_none(), "pack reported a warning");
}

#[test]
fn sampled_blobs_decode_to_their_table_size() {
    let pack = pack_bytes();
    let header = Header::decode(&pack).expect("pack header");
    let table = Entry::decode_table(&pack[HEADER_LEN..], header.count, pack.len() as u64)
        .expect("pack table");
    let icons = ItemIcons::with_index(vec![items_dir()], EMBEDDED_INDEX);
    for (i, e) in table.iter().enumerate().step_by(27) {
        let img = icons
            .rgba(i as u32)
            .unwrap_or_else(|| panic!("icon {i} does not decode"));
        assert_eq!(
            (img.width, img.height),
            (u32::from(e.w_px), u32::from(e.h_px)),
            "icon {i} size"
        );
    }
}

#[test]
fn notice_and_installer_name_the_files() {
    let notice = fs::read_to_string(items_dir().join(NOTICE_FILE))
        .expect("read assets/poe2/items/ITEM-ICONS-NOTICE.txt");
    assert!(notice.contains("Grinding Gear Games"));
    let iss = fs::read_to_string(manifest().join("installer/ferrisfilter.iss"))
        .expect("read installer/ferrisfilter.iss");
    for f in [PACK_FILE, NOTICE_FILE] {
        assert!(
            iss.contains(f),
            "installer/ferrisfilter.iss does not ship {f}"
        );
    }
    assert!(
        !iss.contains(INDEX_FILE),
        "the index is built into ff.exe; the installer must not ship {INDEX_FILE}"
    );
}

#[test]
fn the_built_in_index_is_the_committed_one() {
    let committed = fs::read(items_dir().join(INDEX_FILE)).expect("read the committed index");
    assert_eq!(EMBEDDED_INDEX, committed.as_slice());
}

#[test]
fn the_built_in_index_refuses_a_pack_from_another_build() {
    let fixture = manifest().join("tests/fixtures/item-icons");
    let icons = ItemIcons::with_index(vec![fixture], EMBEDDED_INDEX);
    assert!(icons.lookup("Chaos Orb").is_none());
    assert!(icons.take_warning().is_some());
}

//! Item icons: the lazy runtime loader for the item icon pack.
//!
//! The index (`item-icons.json`, format in [`format`]) is built into the exe
//! ([`EMBEDDED_INDEX`]); only the pack (`item-icons.pack`) ships as a file, looked up in the
//! folders from [`crate::locations::item_icon_dirs`]. The two must come from the same
//! `ff-art items` run (the build id pairs them). Nothing is read at construction: the index is
//! parsed on the first use, and one blob is read and decoded per [`ItemIcons::rgba`] call.
//! A missing or damaged pack, or an unknown base, gives `None` and at most one warning; nothing
//! here panics on file data.

pub mod base_dictionary;
pub mod format;

pub use base_dictionary::{IconDictionary, pick_dictionary};

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use format::{ENTRY_LEN, Entry, HEADER_LEN, Header, INDEX_FILE, Index, PACK_FILE};

/// The committed index, built into the exe. It pairs with the committed `item-icons.pack`.
pub const EMBEDDED_INDEX: &[u8] = include_bytes!("../../assets/poe2/items/item-icons.json");

/// Largest index file read.
const MAX_INDEX_BYTES: u64 = 16 * 1024 * 1024;

/// What the index says about one base.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BaseInfo<'a> {
    pub name: &'a str,
    pub id: &'a str,
    pub icon: u32,
    pub class: Option<&'a str>,
    pub cells: (u8, u8),
    /// Defence bits (`format::DEF_*`), 0 when none.
    pub defences: u8,
    /// The art for a unique of this base that has no art of its own.
    pub unique_icon: Option<u32>,
}

/// A decoded icon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedIcon {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

struct Loaded {
    dir: PathBuf,
    pack: PathBuf,
    entries: Vec<Entry>,
    index: Index,
    by_name: HashMap<String, usize>,
    class_by_name: HashMap<String, usize>,
    unique_by_name: HashMap<String, usize>,
}

/// What the index says about one unique item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UniqueInfo<'a> {
    pub name: &'a str,
    pub icon: u32,
    pub cells: (u8, u8),
}

/// The lazy item icon source. `Send + Sync`.
pub struct ItemIcons {
    dirs: Vec<PathBuf>,
    /// The index bytes; `None` reads `item-icons.json` beside the pack (tests and fixtures).
    index: Option<&'static [u8]>,
    loaded: OnceLock<Result<Loaded, String>>,
    warned: AtomicBool,
    pending_warning: Mutex<Option<String>>,
}

impl ItemIcons {
    /// Build over candidate folders, reading the index beside the pack. Does no I/O.
    pub fn from_dirs(dirs: Vec<PathBuf>) -> Self {
        Self::build(dirs, None)
    }

    /// Build over candidate folders with the given index bytes. Does no I/O.
    pub fn with_index(dirs: Vec<PathBuf>, index: &'static [u8]) -> Self {
        Self::build(dirs, Some(index))
    }

    fn build(dirs: Vec<PathBuf>, index: Option<&'static [u8]>) -> Self {
        Self {
            dirs,
            index,
            loaded: OnceLock::new(),
            warned: AtomicBool::new(false),
            pending_warning: Mutex::new(None),
        }
    }

    /// Build over the real lookup folders with the built-in index.
    pub fn from_env() -> Self {
        Self::with_index(crate::locations::item_icon_dirs(), EMBEDDED_INDEX)
    }

    fn state(&self) -> Option<&Loaded> {
        let r = self.loaded.get_or_init(|| load(&self.dirs, self.index));
        match r {
            Ok(l) => Some(l),
            Err(reason) => {
                if !self.warned.swap(true, Ordering::SeqCst) {
                    eprintln!("warning: item icons unavailable: {reason}");
                    if let Ok(mut g) = self.pending_warning.lock() {
                        *g = Some(reason.clone());
                    }
                }
                None
            }
        }
    }

    fn base_at<'a>(l: &'a Loaded, pos: usize) -> Option<BaseInfo<'a>> {
        let b = l.index.bases.get(pos)?;
        Some(BaseInfo {
            name: &b.name,
            id: &b.id,
            icon: b.icon,
            class: b
                .class
                .and_then(|c| l.index.classes.get(c as usize))
                .map(|c| c.name.as_str()),
            cells: (b.cells[0], b.cells[1]),
            defences: b.def.unwrap_or(0),
            unique_icon: b.unique_icon,
        })
    }

    /// Find a base: exact name, else with a trailing ` (Level N)` stripped, else `<name> (Tier 1)`.
    pub fn lookup(&self, base: &str) -> Option<BaseInfo<'_>> {
        let l = self.state()?;
        if let Some(&p) = l.by_name.get(base) {
            return Self::base_at(l, p);
        }
        if let Some(stripped) = strip_level(base) {
            if let Some(&p) = l.by_name.get(stripped) {
                return Self::base_at(l, p);
            }
        }
        let tier = format!("{base} (Tier 1)");
        l.by_name.get(&tier).and_then(|&p| Self::base_at(l, p))
    }

    /// Find a unique item's own art by its exact name.
    pub fn lookup_unique(&self, name: &str) -> Option<UniqueInfo<'_>> {
        let l = self.state()?;
        let u = l.index.uniques.get(*l.unique_by_name.get(name)?)?;
        Some(UniqueInfo {
            name: &u.name,
            icon: u.icon,
            cells: (u.cells[0], u.cells[1]),
        })
    }

    /// Every indexed base name in index order (empty when the pack is unavailable). This is the
    /// plug for the item parser's base dictionary.
    pub fn base_names(&self) -> impl Iterator<Item = &str> {
        self.state()
            .into_iter()
            .flat_map(|l| l.index.bases.iter().map(|b| b.name.as_str()))
    }

    /// Whether `name` is an indexed base name (exact).
    pub fn contains_base(&self, name: &str) -> bool {
        self.state().is_some_and(|l| l.by_name.contains_key(name))
    }

    /// The default grid size of an item class.
    pub fn class_default_cells(&self, class: &str) -> Option<(u8, u8)> {
        let l = self.state()?;
        let c = l.index.classes.get(*l.class_by_name.get(class)?)?;
        Some((c.cells[0], c.cells[1]))
    }

    /// Read and decode one icon. `None` on any problem.
    pub fn rgba(&self, icon: u32) -> Option<DecodedIcon> {
        let l = self.state()?;
        let e = *l.entries.get(icon as usize)?;
        let mut f = File::open(&l.pack).ok()?;
        f.seek(SeekFrom::Start(u64::from(e.offset))).ok()?;
        let mut buf = vec![0u8; e.len as usize];
        f.read_exact(&mut buf).ok()?;
        // Bound the decoder by the table's own size, so a blob whose WebP header claims a huge
        // image is refused before anything is allocated for it.
        let mut reader =
            image::ImageReader::with_format(std::io::Cursor::new(&buf), image::ImageFormat::WebP);
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(u32::from(e.w_px));
        limits.max_image_height = Some(u32::from(e.h_px));
        limits.max_alloc = Some(u64::from(e.w_px) * u64::from(e.h_px) * 8);
        reader.limits(limits);
        let img = reader.decode().ok()?.to_rgba8();
        if img.width() != u32::from(e.w_px) || img.height() != u32::from(e.h_px) {
            return None;
        }
        Some(DecodedIcon {
            width: img.width(),
            height: img.height(),
            rgba: img.into_raw(),
        })
    }

    /// The reason the pack is unavailable, once (the first call after it was noticed).
    pub fn take_warning(&self) -> Option<String> {
        let _ = self.state();
        self.pending_warning.lock().ok()?.take()
    }

    /// The folder the pack came from, or why there is none.
    pub fn source(&self) -> Result<&Path, String> {
        match self.loaded.get_or_init(|| load(&self.dirs, self.index)) {
            Ok(l) => Ok(l.dir.as_path()),
            Err(e) => Err(e.clone()),
        }
    }
}

/// `"Foo (Level 7)"` -> `"Foo"`.
fn strip_level(s: &str) -> Option<&str> {
    let s = s.strip_suffix(')')?;
    let at = s.rfind(" (Level ")?;
    let digits = &s[at + " (Level ".len()..];
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(&s[..at])
}

fn load(dirs: &[PathBuf], embedded: Option<&[u8]>) -> Result<Loaded, String> {
    let dir = dirs
        .iter()
        .find(|d| d.join(PACK_FILE).is_file())
        .ok_or_else(|| {
            let list: Vec<String> = dirs.iter().map(|d| d.display().to_string()).collect();
            format!("no item icon pack in {}", list.join(", "))
        })?;
    let pack = dir.join(PACK_FILE);

    // Index: built in, else beside the pack (size-capped).
    let mut read = Vec::new();
    let json: &[u8] = match embedded {
        Some(b) => b,
        None => {
            let jf =
                File::open(dir.join(INDEX_FILE)).map_err(|e| format!("cannot read index: {e}"))?;
            jf.take(MAX_INDEX_BYTES + 1)
                .read_to_end(&mut read)
                .map_err(|e| format!("cannot read index: {e}"))?;
            if read.len() as u64 > MAX_INDEX_BYTES {
                return Err("index is too large".to_string());
            }
            &read
        }
    };
    let index: Index =
        serde_json::from_slice(json).map_err(|e| format!("index is not valid: {e}"))?;
    if index.format != format::FORMAT {
        return Err(format!("index format {} is not supported", index.format));
    }

    // Pack header + table only.
    let mut f = File::open(&pack).map_err(|e| format!("cannot read pack: {e}"))?;
    let file_len = f
        .metadata()
        .map_err(|e| format!("cannot read pack: {e}"))?
        .len();
    let mut head = [0u8; HEADER_LEN];
    f.read_exact(&mut head)
        .map_err(|_| "pack is shorter than its header".to_string())?;
    let header = Header::decode(&head)?;
    if index.icon_count != header.count {
        return Err("index and pack disagree on the icon count".to_string());
    }
    if format::parse_build_id_hex(&index.build_id) != Some(header.build_id) {
        return Err("index and pack are from different builds".to_string());
    }
    let table_len = u64::from(header.count) * ENTRY_LEN as u64;
    if HEADER_LEN as u64 + table_len > file_len {
        return Err("pack table is truncated".to_string());
    }
    let mut table = vec![0u8; table_len as usize];
    f.read_exact(&mut table)
        .map_err(|_| "pack table is truncated".to_string())?;
    let entries = Entry::decode_table(&table, header.count, file_len)?;

    let mut by_name = HashMap::with_capacity(index.bases.len());
    for (i, b) in index.bases.iter().enumerate() {
        if b.icon >= header.count || b.unique_icon.is_some_and(|u| u >= header.count) {
            return Err(format!("base `{}` names a missing icon", b.name));
        }
        if b.class.is_some_and(|c| c as usize >= index.classes.len()) {
            return Err(format!("base `{}` names a missing class", b.name));
        }
        if !cells_ok(b.cells) {
            return Err(format!("base `{}` has unusable cells", b.name));
        }
        by_name.entry(b.name.clone()).or_insert(i);
    }
    let mut class_by_name = HashMap::with_capacity(index.classes.len());
    for (i, c) in index.classes.iter().enumerate() {
        if !cells_ok(c.cells) {
            return Err(format!("class `{}` has unusable cells", c.name));
        }
        class_by_name.entry(c.name.clone()).or_insert(i);
    }
    let mut unique_by_name = HashMap::with_capacity(index.uniques.len());
    for (i, u) in index.uniques.iter().enumerate() {
        if u.icon >= header.count {
            return Err(format!("unique `{}` names a missing icon", u.name));
        }
        if !cells_ok(u.cells) {
            return Err(format!("unique `{}` has unusable cells", u.name));
        }
        unique_by_name.entry(u.name.clone()).or_insert(i);
    }

    Ok(Loaded {
        dir: dir.clone(),
        pack,
        entries,
        index,
        by_name,
        class_by_name,
        unique_by_name,
    })
}

fn cells_ok(c: [u8; 2]) -> bool {
    c.iter().all(|&v| (1..=8).contains(&v))
}

#[cfg(test)]
mod tests {
    use super::format::{
        BaseRec, BlobIn, ClassRec, FORMAT, INDEX_FILE, PACK_FILE, UniqueRec, build_id_hex,
        write_pack,
    };
    use super::*;

    fn fixture_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/item-icons")
    }

    fn gradient(w: u32, h: u32) -> image::RgbaImage {
        image::RgbaImage::from_fn(w, h, |x, y| {
            image::Rgba([
                (x * 255 / w) as u8,
                (y * 255 / h) as u8,
                ((x + y) % 256) as u8,
                (64 + (x * 191 / w)) as u8,
            ])
        })
    }

    fn webp(img: &image::RgbaImage) -> Vec<u8> {
        let mut out = Vec::new();
        image::codecs::webp::WebPEncoder::new_lossless(&mut out)
            .encode(
                img.as_raw(),
                img.width(),
                img.height(),
                image::ExtendedColorType::Rgba8,
            )
            .unwrap();
        out
    }

    fn base(name: &str, icon: u32, class: Option<u32>, cells: [u8; 2], def: Option<u8>) -> BaseRec {
        BaseRec {
            name: name.to_string(),
            id: name.to_lowercase().replace(' ', "-"),
            icon,
            class,
            cells,
            def,
            unique_icon: None,
        }
    }

    fn fixture_index(build_id: u64) -> Index {
        let class = |n: &str, c: [u8; 2]| ClassRec {
            name: n.to_string(),
            cells: c,
        };
        Index {
            format: FORMAT,
            build_id: build_id_hex(build_id),
            px_per_cell: 64,
            quality: 100,
            schema_created: None,
            icon_count: 3,
            classes: vec![
                class("Stackable Currency", [1, 1]),
                class("Wands", [1, 2]),
                class("Body Armours", [2, 2]),
                class("Waystones", [1, 1]),
                class("Uncut Skill Gems", [1, 1]),
            ],
            bases: vec![
                base("Test Orb", 0, Some(0), [1, 1], None),
                base("Test Wand", 1, Some(1), [1, 2], None),
                base("Test Plate", 2, Some(2), [2, 2], Some(1)),
                base("Waystone (Tier 1)", 0, Some(3), [1, 1], None),
                base("Uncut Skill Gem", 0, Some(4), [1, 1], None),
                BaseRec {
                    unique_icon: Some(1),
                    ..base("Test Relic", 0, None, [1, 2], None)
                },
            ],
            uniques: vec![UniqueRec {
                name: "Test Unique".to_string(),
                icon: 2,
                cells: [2, 2],
            }],
        }
    }

    /// Rewrites the committed fixture. Run: `cargo test --lib regenerate_fixture -- --ignored`.
    #[test]
    #[ignore]
    fn regenerate_fixture() {
        let imgs = [gradient(64, 64), gradient(64, 128), gradient(128, 128)];
        let blobs: Vec<Vec<u8>> = imgs.iter().map(webp).collect();
        let ins: Vec<BlobIn> = blobs
            .iter()
            .zip(&imgs)
            .map(|(b, i)| BlobIn {
                bytes: b,
                w_px: i.width() as u16,
                h_px: i.height() as u16,
            })
            .collect();
        let (pack, id) = write_pack(&ins).unwrap();
        let mut json = serde_json::to_string_pretty(&fixture_index(id)).unwrap();
        json.push('\n');
        let dir = fixture_dir();
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(PACK_FILE), pack).unwrap();
        std::fs::write(dir.join(INDEX_FILE), json).unwrap();
    }

    fn fixture() -> ItemIcons {
        ItemIcons::from_dirs(vec![fixture_dir()])
    }

    /// Copy the fixture into a temp dir and return it.
    fn copy_fixture() -> tempfile::TempDir {
        let t = tempfile::tempdir().unwrap();
        for f in [PACK_FILE, INDEX_FILE] {
            std::fs::copy(fixture_dir().join(f), t.path().join(f)).unwrap();
        }
        t
    }

    fn assert_dead(dir: &Path) {
        let ic = ItemIcons::from_dirs(vec![dir.to_path_buf()]);
        assert!(ic.lookup("Test Orb").is_none());
        assert!(ic.rgba(0).is_none());
        assert_eq!(ic.base_names().count(), 0);
        assert!(ic.take_warning().is_some());
        assert!(ic.take_warning().is_none());
        assert!(ic.source().is_err());
    }

    #[test]
    fn fixture_lookup_and_decode() {
        let ic = fixture();
        let b = ic.lookup("Test Orb").unwrap();
        assert_eq!(b.icon, 0);
        assert_eq!(b.cells, (1, 1));
        assert_eq!(b.class, Some("Stackable Currency"));
        let d = ic.rgba(0).unwrap();
        assert_eq!((d.width, d.height), (64, 64));
        let want = gradient(64, 64);
        let at = ((10 * 64 + 20) * 4) as usize;
        assert_eq!(&d.rgba[at..at + 4], &want.get_pixel(20, 10).0);
        assert_eq!(ic.lookup("Test Plate").unwrap().defences, 1);
        assert!(ic.source().is_ok());
        assert!(ic.take_warning().is_none());
    }

    #[test]
    fn unique_lookup_is_exact() {
        let ic = fixture();
        let u = ic.lookup_unique("Test Unique").unwrap();
        assert_eq!((u.name, u.icon, u.cells), ("Test Unique", 2, (2, 2)));
        assert!(ic.lookup_unique("test unique").is_none());
        assert!(ic.lookup_unique("Test Orb").is_none());
        assert!(ic.lookup("Test Unique").is_none());
    }

    #[test]
    fn index_without_uniques_still_loads() {
        let t = copy_fixture();
        let s = std::fs::read_to_string(t.path().join(INDEX_FILE)).unwrap();
        let mut v: serde_json::Value = serde_json::from_str(&s).unwrap();
        v.as_object_mut().unwrap().remove("uniques");
        std::fs::write(t.path().join(INDEX_FILE), v.to_string()).unwrap();
        let ic = ItemIcons::from_dirs(vec![t.path().to_path_buf()]);
        assert!(ic.lookup("Test Orb").is_some());
        assert!(ic.lookup_unique("Test Unique").is_none());
        assert!(ic.take_warning().is_none());
    }

    #[test]
    fn unique_icon_out_of_range() {
        let t = copy_fixture();
        let s = std::fs::read_to_string(t.path().join(INDEX_FILE)).unwrap();
        let mut idx: Index = serde_json::from_str(&s).unwrap();
        idx.uniques[0].icon = 3;
        std::fs::write(
            t.path().join(INDEX_FILE),
            serde_json::to_string(&idx).unwrap(),
        )
        .unwrap();
        assert_dead(t.path());
    }

    #[test]
    fn base_unique_icon_loads_and_is_range_checked() {
        let ic = fixture();
        assert_eq!(ic.lookup("Test Relic").unwrap().unique_icon, Some(1));
        assert_eq!(ic.lookup("Test Orb").unwrap().unique_icon, None);
        let t = copy_fixture();
        let s = std::fs::read_to_string(t.path().join(INDEX_FILE)).unwrap();
        let mut idx: Index = serde_json::from_str(&s).unwrap();
        idx.bases.last_mut().unwrap().unique_icon = Some(3);
        std::fs::write(
            t.path().join(INDEX_FILE),
            serde_json::to_string(&idx).unwrap(),
        )
        .unwrap();
        assert_dead(t.path());
    }

    #[test]
    fn aliases_resolve() {
        let ic = fixture();
        assert_eq!(ic.lookup("Waystone").unwrap().name, "Waystone (Tier 1)");
        assert_eq!(
            ic.lookup("Uncut Skill Gem (Level 7)").unwrap().name,
            "Uncut Skill Gem"
        );
    }

    #[test]
    fn unknown_base_is_silent() {
        let ic = fixture();
        assert!(ic.lookup("Nope").is_none());
        assert!(ic.take_warning().is_none());
    }

    #[test]
    fn names_and_classes() {
        let ic = fixture();
        let names: Vec<&str> = ic.base_names().collect();
        assert_eq!(
            names,
            [
                "Test Orb",
                "Test Wand",
                "Test Plate",
                "Waystone (Tier 1)",
                "Uncut Skill Gem",
                "Test Relic"
            ]
        );
        assert!(ic.contains_base("Test Orb"));
        assert!(!ic.contains_base("Nope"));
        assert_eq!(ic.class_default_cells("Body Armours"), Some((2, 2)));
        assert_eq!(ic.class_default_cells("Nope"), None);
    }

    #[test]
    fn construction_does_no_io() {
        let ic = ItemIcons::from_dirs(vec![PathBuf::from("Z:/definitely/not/here")]);
        assert!(ic.lookup("x").is_none());
    }

    #[test]
    fn missing_dir() {
        assert_dead(Path::new("Z:/definitely/not/here"));
    }

    #[test]
    fn empty_pack() {
        let t = copy_fixture();
        std::fs::write(t.path().join(PACK_FILE), b"").unwrap();
        assert_dead(t.path());
    }

    #[test]
    fn bad_magic() {
        let t = copy_fixture();
        let mut b = std::fs::read(t.path().join(PACK_FILE)).unwrap();
        b[0] = b'X';
        std::fs::write(t.path().join(PACK_FILE), b).unwrap();
        assert_dead(t.path());
    }

    #[test]
    fn format_two() {
        let t = copy_fixture();
        let mut b = std::fs::read(t.path().join(PACK_FILE)).unwrap();
        b[4] = 2;
        std::fs::write(t.path().join(PACK_FILE), b).unwrap();
        assert_dead(t.path());
    }

    #[test]
    fn build_id_mismatch() {
        let t = copy_fixture();
        let mut b = std::fs::read(t.path().join(PACK_FILE)).unwrap();
        b[8] ^= 0xff;
        std::fs::write(t.path().join(PACK_FILE), b).unwrap();
        assert_dead(t.path());
    }

    #[test]
    fn truncated_table() {
        let t = copy_fixture();
        let b = std::fs::read(t.path().join(PACK_FILE)).unwrap();
        std::fs::write(t.path().join(PACK_FILE), &b[..30]).unwrap();
        assert_dead(t.path());
    }

    #[test]
    fn entry_past_eof() {
        let t = copy_fixture();
        let b = std::fs::read(t.path().join(PACK_FILE)).unwrap();
        std::fs::write(t.path().join(PACK_FILE), &b[..b.len() - 10]).unwrap();
        assert_dead(t.path());
    }

    #[test]
    fn invalid_json() {
        let t = copy_fixture();
        std::fs::write(t.path().join(INDEX_FILE), b"{ nope").unwrap();
        assert_dead(t.path());
    }

    #[test]
    fn json_icon_out_of_range() {
        let t = copy_fixture();
        let s = std::fs::read_to_string(t.path().join(INDEX_FILE)).unwrap();
        let mut idx: Index = serde_json::from_str(&s).unwrap();
        idx.bases[0].icon = 3;
        std::fs::write(
            t.path().join(INDEX_FILE),
            serde_json::to_string(&idx).unwrap(),
        )
        .unwrap();
        assert_dead(t.path());
    }

    #[test]
    fn garbage_blob_gives_no_pixels_but_keeps_lookup() {
        let t = tempfile::tempdir().unwrap();
        let (pack, id) = write_pack(&[
            BlobIn {
                bytes: b"not a webp at all",
                w_px: 64,
                h_px: 64,
            },
            BlobIn {
                bytes: b"still not a webp",
                w_px: 64,
                h_px: 128,
            },
            BlobIn {
                bytes: b"nope nope nope!!",
                w_px: 128,
                h_px: 128,
            },
        ])
        .unwrap();
        std::fs::write(t.path().join(PACK_FILE), pack).unwrap();
        std::fs::write(
            t.path().join(INDEX_FILE),
            serde_json::to_string(&fixture_index(id)).unwrap(),
        )
        .unwrap();
        let ic = ItemIcons::from_dirs(vec![t.path().to_path_buf()]);
        assert!(ic.lookup("Test Orb").is_some());
        assert!(ic.rgba(0).is_none());
    }

    #[test]
    fn blob_larger_than_its_entry_is_refused() {
        // Icon 0 is a valid 256x256 WebP but its entry says 64x64: the decoder must refuse it
        // by the entry's size (not decode it and compare afterwards).
        let big = webp(&gradient(256, 256));
        let ok = webp(&gradient(64, 128));
        let ok2 = webp(&gradient(128, 128));
        let t = tempfile::tempdir().unwrap();
        let (pack, id) = write_pack(&[
            BlobIn {
                bytes: &big,
                w_px: 64,
                h_px: 64,
            },
            BlobIn {
                bytes: &ok,
                w_px: 64,
                h_px: 128,
            },
            BlobIn {
                bytes: &ok2,
                w_px: 128,
                h_px: 128,
            },
        ])
        .unwrap();
        std::fs::write(t.path().join(PACK_FILE), pack).unwrap();
        std::fs::write(
            t.path().join(INDEX_FILE),
            serde_json::to_string(&fixture_index(id)).unwrap(),
        )
        .unwrap();
        let ic = ItemIcons::from_dirs(vec![t.path().to_path_buf()]);
        assert!(ic.rgba(0).is_none());
        let d = ic.rgba(1).unwrap();
        assert_eq!((d.width, d.height), (64, 128));
        assert!(ic.rgba(2).is_some());
    }

    #[test]
    fn strip_level_cases() {
        assert_eq!(strip_level("A (Level 12)"), Some("A"));
        assert_eq!(strip_level("A (Level x)"), None);
        assert_eq!(strip_level("A"), None);
    }
}

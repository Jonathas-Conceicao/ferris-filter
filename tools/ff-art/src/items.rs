//! `ff-art items`: extracts every named base type's inventory icon into the item icon pack.
//!
//! Reads `BaseItemTypes` -> `ItemVisualIdentity.DDSFile` (plus `ArmourTypes` and `ItemClasses`)
//! from the install read-only, shrinks each distinct icon to 64 px per inventory cell, encodes
//! it as lossy WebP and writes `item-icons.pack` + `item-icons.json` (see
//! `src/item_icons/format.rs`). The pure core (records, checks, resize) has no I/O and is
//! unit-tested; `run` is the I/O shell. The hand-written `ITEM-ICONS-NOTICE.txt` is never
//! written by this tool.
//!
//! Unique items get their own art too: `UniqueStashLayout` links a unique's name (`Words.Text`)
//! to its `ItemVisualIdentity`, and those icons follow the base icons in the same pack, listed
//! under `uniques` in the index (alternate-art rows are skipped; the first row per name wins).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use arrow_array::cast::AsArray;
use arrow_array::types::{Int32Type, UInt64Type};
use arrow_array::{Array, RecordBatch};
use image::RgbaImage;
use poe_data_tools::Patch;
use poe_data_tools::dat::schema::{DatTableSchema, SchemaCollection};
use poe_data_tools::dat::table::FSDatEx;
use poe_data_tools::file_parsers::FileParser;
use poe_data_tools::file_parsers::dat::DatParser;
use poe_data_tools::fs::{FS, FileSystem};

use crate::icon_format::{
    BaseRec, BlobIn, ClassRec, DEF_ARMOUR, DEF_ENERGY_SHIELD, DEF_EVASION, FORMAT, INDEX_FILE,
    Index, PACK_FILE, UniqueRec, build_id_hex, write_pack,
};
use crate::{read_dds, save_png};

const PX_PER_CELL: u32 = 64;
const QUALITY: f32 = 85.0;
const DROP_FRACTION: f64 = 0.9;
const MIN_BASES: usize = 3000;
const MIN_ICONS: usize = 1500;
const MAX_NO_ART_FRACTION: f64 = 0.02;
/// Fewest unique items a run may produce (the 1.0 client has several hundred).
const MIN_UNIQUES: usize = 100;
/// Art whose aspect ratio is within this fraction of its footprint's is stretched to fill it;
/// anything further off is fitted inside the footprint with its aspect kept.
const ASPECT_TOLERANCE: f64 = 0.04;

const SHEET_COLUMNS: u32 = 20;
const SHEET_CELL: u32 = 256;
const SHEET_PER_PAGE: usize = 200;
const REVIEW_COLUMNS: u32 = 16;
const REVIEW_MAX: usize = 160;
const REVIEW_BASES: [&str; 6] = [
    "Chaos Orb",
    "Divine Orb",
    "Exalted Orb",
    "Mirror of Kalandra",
    "Orb of Alchemy",
    "Regal Orb",
];

pub(crate) struct ItemsOpts {
    pub out: Option<PathBuf>,
    pub sheet_dir: Option<PathBuf>,
    pub schema: Option<PathBuf>,
    pub accept_drop: bool,
}

/// One BaseItemTypes row, already resolved to plain values.
#[derive(Debug, Clone)]
pub(crate) struct InRow {
    pub name: String,
    pub id: String,
    /// Index into the class name list (`None` = no class or out of range).
    pub class_row: Option<usize>,
    pub w: i32,
    pub h: i32,
    /// The DDS path (`None` = no art).
    pub dds: Option<String>,
    /// (armour, evasion, energy shield) base values.
    pub def: (i32, i32, i32),
}

/// One distinct icon: the art file and its footprint.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct IconKey {
    pub dds: String,
    pub cells: (u8, u8),
}

#[derive(Debug, Default, Clone)]
pub(crate) struct Report {
    pub rows: usize,
    pub empty_names: usize,
    pub duplicates: usize,
    pub no_art: usize,
    pub unique_icons: usize,
}

pub(crate) struct Built {
    pub bases: Vec<BaseRec>,
    pub classes: Vec<ClassRec>,
    pub icons: Vec<IconKey>,
    pub report: Report,
}

/// A row is the tradeable item when it is not a quest copy (`Metadata/Items/QuestItems/...` or
/// `Metadata/Items/Quest/...`) and its class has a name (a retired `..._OLD` class has none).
fn is_tradeable_row(r: &InRow, class_names: &[String]) -> bool {
    let quest =
        r.id.starts_with("Metadata/Items/QuestItems/") || r.id.starts_with("Metadata/Items/Quest/");
    let named = r
        .class_row
        .is_some_and(|c| c < class_names.len() && !class_names[c].is_empty());
    !quest && named
}

/// Names kept in the order of their first row with art (an art-less row never shadows a later
/// row of the same name with art); names with no art in any row are counted once and omitted;
/// icons are numbered in first-appearance order of `(dds, cells)`. The row that fills a name is
/// its first row with art that is the tradeable item ([`is_tradeable_row`]), else its first row
/// with art: a quest copy or a retired class-less row never names the base when the real item
/// exists (Sevira's Signets list their quest copy first).
pub(crate) fn build_records(rows: &[InRow], class_names: &[String]) -> Result<Built> {
    let mut report = Report {
        rows: rows.len(),
        ..Report::default()
    };
    let mut seen: HashSet<&str> = HashSet::new();
    let mut icon_ix: HashMap<IconKey, u32> = HashMap::new();
    let mut icons: Vec<IconKey> = Vec::new();
    let mut bases: Vec<BaseRec> = Vec::new();
    // Class table in first-appearance order, with a footprint tally per class (a Vec, never a
    // HashMap iteration, so the output order is fixed).
    let mut class_ix: HashMap<usize, u32> = HashMap::new();
    let mut class_order: Vec<usize> = Vec::new();
    let mut tallies: Vec<Vec<((u8, u8), usize)>> = Vec::new();

    let art_of = |r: &InRow| r.dds.as_ref().filter(|d| !d.is_empty()).cloned();
    // Names with art in at least one row: an art-less row of such a name never claims the name,
    // so a later row with art is not shadowed by it.
    let has_art: HashSet<&str> = rows
        .iter()
        .filter(|r| !r.name.is_empty() && art_of(r).is_some())
        .map(|r| r.name.as_str())
        .collect();

    // The row that fills each name: its first tradeable row with art, else its first row with art.
    let mut pick: HashMap<&str, usize> = HashMap::new();
    for (i, r) in rows.iter().enumerate() {
        if r.name.is_empty() || art_of(r).is_none() {
            continue;
        }
        let good = is_tradeable_row(r, class_names);
        match pick.get(r.name.as_str()) {
            None => {
                pick.insert(r.name.as_str(), i);
            }
            Some(&j) if good && !is_tradeable_row(&rows[j], class_names) => {
                pick.insert(r.name.as_str(), i);
            }
            Some(_) => {}
        }
    }

    for row in rows {
        if row.name.is_empty() {
            report.empty_names += 1;
            continue;
        }
        let art = art_of(row);
        if art.is_none() && has_art.contains(row.name.as_str()) {
            report.duplicates += 1;
            continue;
        }
        if !seen.insert(row.name.as_str()) {
            report.duplicates += 1;
            continue;
        }
        let Some(_) = art else {
            report.no_art += 1;
            continue;
        };
        let row = &rows[pick[row.name.as_str()]];
        let dds = art_of(row).expect("a picked row has art");
        let cells = match (u8::try_from(row.w), u8::try_from(row.h)) {
            (Ok(w), Ok(h)) if (1..=8).contains(&w) && (1..=8).contains(&h) => (w, h),
            _ => bail!(
                "{}: footprint {}x{} is outside 1..=8",
                row.name,
                row.w,
                row.h
            ),
        };
        let key = IconKey { dds, cells };
        let icon = match icon_ix.get(&key) {
            Some(&i) => i,
            None => {
                let i = icons.len() as u32;
                icon_ix.insert(key.clone(), i);
                icons.push(key);
                i
            }
        };
        let class = row
            .class_row
            .filter(|&c| c < class_names.len() && !class_names[c].is_empty())
            .map(|c| {
                let ix = *class_ix.entry(c).or_insert_with(|| {
                    class_order.push(c);
                    tallies.push(Vec::new());
                    (class_order.len() - 1) as u32
                });
                let t = &mut tallies[ix as usize];
                match t.iter_mut().find(|(k, _)| *k == cells) {
                    Some((_, n)) => *n += 1,
                    None => t.push((cells, 1)),
                }
                ix
            });
        let (a, e, s) = row.def;
        let bits = u8::from(a > 0) * DEF_ARMOUR
            + u8::from(e > 0) * DEF_EVASION
            + u8::from(s > 0) * DEF_ENERGY_SHIELD;
        bases.push(BaseRec {
            name: row.name.clone(),
            id: row.id.clone(),
            icon,
            class,
            cells: [cells.0, cells.1],
            def: (bits != 0).then_some(bits),
            unique_icon: None,
        });
    }
    let classes = class_order
        .iter()
        .zip(&tallies)
        .map(|(&c, t)| {
            // Most common footprint; strict `>` keeps the first-appearing one on a tie.
            let mut best = t[0];
            for &(k, n) in t {
                if n > best.1 {
                    best = (k, n);
                }
            }
            ClassRec {
                name: class_names[c].clone(),
                cells: [best.0.0, best.0.1],
            }
        })
        .collect();
    report.unique_icons = icons.len();
    Ok(Built {
        bases,
        classes,
        icons,
        report,
    })
}

/// Removes the icons flagged in `failed` (they could not be read or decoded): their bases move
/// into the no-art count and the remaining icons are numbered again in order.
pub(crate) fn remove_failed_icons(built: &mut Built, failed: &[bool]) {
    let mut new_no: Vec<Option<u32>> = Vec::with_capacity(failed.len());
    let mut next = 0u32;
    for &f in failed {
        if f {
            new_no.push(None);
        } else {
            new_no.push(Some(next));
            next += 1;
        }
    }
    let before = built.bases.len();
    built.bases.retain_mut(|b| match new_no[b.icon as usize] {
        Some(n) => {
            b.icon = n;
            true
        }
        None => false,
    });
    built.report.no_art += before - built.bases.len();
    let mut i = 0;
    built.icons.retain(|_| {
        let keep = !failed[i];
        i += 1;
        keep
    });
    built.report.unique_icons = built.icons.len();
}

/// One UniqueStashLayout row, already resolved to plain values.
#[derive(Debug, Clone)]
pub(crate) struct UniqueIn {
    pub name: String,
    /// The DDS path (`None` = no art).
    pub dds: Option<String>,
    /// `OverrideWidth` / `OverrideHeight` (0 = none).
    pub w: i32,
    pub h: i32,
    pub alternate_art: bool,
}

/// Uniques the client has a name and art for but no `UniqueStashLayout` row: (name,
/// `ItemVisualIdentity.Id`). A row the table gains later wins over the entry here.
const UNLISTED_UNIQUES: [(&str, &str); 1] = [("Goldshaper", "FourUniqueOneHandMace8")];

/// The [`UNLISTED_UNIQUES`] as rows to append after the table's own. An id that is not in
/// `ItemVisualIdentity` gives a row without art, which [`pick_uniques`] leaves out.
pub(crate) fn unlisted_unique_rows(ivi_ids: &[String], dds_names: &[String]) -> Vec<UniqueIn> {
    UNLISTED_UNIQUES
        .iter()
        .map(|(name, id)| {
            let row = ivi_ids.iter().position(|i| i == id);
            if row.is_none() {
                eprintln!("warning: unique {name} skipped: no ItemVisualIdentity row {id}");
            }
            UniqueIn {
                name: name.to_string(),
                dds: row.map(|r| dds_names[r].clone()),
                w: 0,
                h: 0,
                alternate_art: false,
            }
        })
        .collect()
}

/// The uniques to pack, in row order: named rows with art, alternate art skipped, the first row
/// per name kept. Returns (name, dds, override cells).
pub(crate) fn pick_uniques(rows: &[UniqueIn]) -> Vec<(String, String, Option<(u8, u8)>)> {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut out = Vec::new();
    for r in rows {
        let Some(dds) = r.dds.as_ref().filter(|d| !d.is_empty()) else {
            continue;
        };
        if r.name.is_empty() || r.alternate_art || !seen.insert(r.name.as_str()) {
            continue;
        }
        let cells = match (u8::try_from(r.w), u8::try_from(r.h)) {
            (Ok(w), Ok(h)) if (1..=8).contains(&w) && (1..=8).contains(&h) => Some((w, h)),
            _ => None,
        };
        out.push((r.name.clone(), dds.clone(), cells));
    }
    out
}

/// The footprint of art `w x h` pixels when the game draws `src_px` pixels per cell, rounded and
/// kept in 1..=8.
pub(crate) fn cells_from_art(w: u32, h: u32, src_px: f64) -> (u8, u8) {
    let c = |v: u32| ((f64::from(v) / src_px.max(1.0)).round() as i64).clamp(1, 8) as u8;
    (c(w), c(h))
}

/// Fails when a run produces fewer uniques than [`MIN_UNIQUES`], or sharply fewer than the
/// previous index had (unless `accept_drop`).
pub(crate) fn check_unique_count(
    prev: Option<usize>,
    new: usize,
    accept_drop: bool,
) -> Result<(), String> {
    if new < MIN_UNIQUES {
        return Err(format!(
            "only {new} uniques, below the floor of {MIN_UNIQUES}"
        ));
    }
    if let Some(p) = prev
        && !accept_drop
        && (new as f64) < p as f64 * DROP_FRACTION
    {
        return Err(format!(
            "uniques dropped from {p} to {new} (use --accept-drop if intended)"
        ));
    }
    Ok(())
}

/// Counts that the sanity checks look at.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Counts {
    pub bases: usize,
    pub icons: usize,
    pub no_art: usize,
}

/// Fails (before anything is written) on a sharp drop against the previous index, on counts
/// below the absolute floors, or when too many named bases lost their art.
pub(crate) fn check_counts(
    prev: Option<(usize, usize)>,
    new: Counts,
    accept_drop: bool,
) -> Result<(), String> {
    if new.bases < MIN_BASES {
        return Err(format!(
            "only {} bases, below the floor of {MIN_BASES}",
            new.bases
        ));
    }
    if new.icons < MIN_ICONS {
        return Err(format!(
            "only {} icons, below the floor of {MIN_ICONS}",
            new.icons
        ));
    }
    let named = new.bases + new.no_art;
    if new.no_art as f64 > named as f64 * MAX_NO_ART_FRACTION {
        return Err(format!(
            "{} of {named} named bases have no usable art (more than {}%)",
            new.no_art,
            MAX_NO_ART_FRACTION * 100.0
        ));
    }
    if let Some((pb, pi)) = prev
        && !accept_drop
    {
        if (new.bases as f64) < pb as f64 * DROP_FRACTION {
            return Err(format!(
                "bases dropped from {pb} to {} (use --accept-drop if intended)",
                new.bases
            ));
        }
        if (new.icons as f64) < pi as f64 * DROP_FRACTION {
            return Err(format!(
                "icons dropped from {pi} to {} (use --accept-drop if intended)",
                new.icons
            ));
        }
    }
    Ok(())
}

/// One column of a table schema, reduced to what the row width needs.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Col<'a> {
    pub ty: &'a str,
    pub array: bool,
    pub interval: bool,
}

/// Bytes one row takes according to the schema.
pub(crate) fn schema_row_width(cols: &[Col]) -> Result<usize, String> {
    let mut total = 0;
    for c in cols {
        // Any array is a 16-byte (length, pointer) pair, whatever its element type says (the
        // schema uses the type "array" for arrays of unknown elements).
        if c.array {
            total += 16;
            continue;
        }
        let base = match c.ty {
            "bool" => 1,
            "i16" | "u16" => 2,
            "i32" | "u32" | "f32" | "enumrow" => 4,
            "string" | "row" => 8,
            "foreignrow" => 16,
            other => return Err(format!("unknown column type {other:?}")),
        };
        total += if c.interval { base * 2 } else { base };
    }
    Ok(total)
}

/// Compares the schema's row width with the file's. `exact` demands equality, otherwise the
/// file may be wider (unknown trailing columns).
pub(crate) fn width_check(
    table: &str,
    schema_w: usize,
    file_w: usize,
    exact: bool,
) -> Result<(), String> {
    let ok = if exact {
        schema_w == file_w
    } else {
        file_w >= schema_w
    };
    if ok {
        Ok(())
    } else {
        Err(format!(
            "{table}: the schema says rows are {schema_w} bytes, the game file has {file_w} \
             (schema and game versions differ; try --schema with a matching file)"
        ))
    }
}

/// The three anchor currencies must exist as 1x1 and every art path must look like a DDS.
pub(crate) fn check_anchors(built: &Built) -> Result<(), String> {
    for name in ["Chaos Orb", "Divine Orb", "Exalted Orb"] {
        match built.bases.iter().find(|b| b.name == name) {
            Some(b) if b.cells == [1, 1] => {}
            Some(b) => return Err(format!("{name} has footprint {:?}, expected 1x1", b.cells)),
            None => return Err(format!("anchor base {name:?} is missing")),
        }
    }
    for k in &built.icons {
        if !k.dds.starts_with("Art/") || !k.dds.ends_with(".dds") {
            return Err(format!(
                "art path {:?} does not look like Art/...dds",
                k.dds
            ));
        }
    }
    Ok(())
}

/// Lanczos3 resize on premultiplied pixels, so transparent pixels never bleed their colour into
/// the edge of the art.
pub(crate) fn premultiplied_resize(src: &RgbaImage, w: u32, h: u32) -> RgbaImage {
    let mut pm = src.clone();
    for p in pm.pixels_mut() {
        let a = u32::from(p[3]);
        for c in 0..3 {
            p[c] = ((u32::from(p[c]) * a + 127) / 255) as u8;
        }
    }
    let mut out = image::imageops::resize(&pm, w, h, image::imageops::FilterType::Lanczos3);
    for p in out.pixels_mut() {
        let a = u32::from(p[3]);
        if a == 0 {
            p[0] = 0;
            p[1] = 0;
            p[2] = 0;
        } else {
            for c in 0..3 {
                p[c] = ((u32::from(p[c]) * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    out
}

/// Fits `src` inside a `w x h` box with its aspect ratio kept and centres it on a transparent
/// `w x h` canvas. Art whose aspect is within [`ASPECT_TOLERANCE`] of the box's (most game art is
/// a few pixels off a whole number of cells, e.g. 212x316 for 2x3) is resized to fill it exactly,
/// as before. Returns the icon and whether it had to be fitted (letterboxed).
/// The art drawn for a unique of the base whose art is `dds` when it has no art of its own (these
/// uniques are not in `UniqueStashLayout`): relics have one unique art per size
/// (`RelicUnique<size>` beside `RelicBase<size>`), precursor tablets one per kind
/// (`PrecursorTablet<Kind>Unique1`; the Overseer tablet's art is named `Boss`). `None` for other
/// bases; a returned path with no file in the client keeps the base art.
pub(crate) fn base_unique_art(dds: &str) -> Option<String> {
    const RELIC: &str = "art/2ditems/relics/relicbase";
    const TABLET: &str = "art/2ditems/currency/precursortablets/precursortablet";
    let lower = dds.to_ascii_lowercase();
    if lower.starts_with(RELIC) {
        let cut = RELIC.len() - "relicbase".len();
        return Some(format!("{}RelicUnique{}", &dds[..cut], &dds[RELIC.len()..]));
    }
    let kind = lower.strip_prefix(TABLET)?.strip_suffix(".dds")?;
    if kind.is_empty() || kind.contains("unique") || !kind.bytes().all(|b| b.is_ascii_alphabetic())
    {
        return None;
    }
    let kind = &dds[TABLET.len()..dds.len() - ".dds".len()];
    let kind = if kind.eq_ignore_ascii_case("boss") {
        "Overseer"
    } else {
        kind
    };
    Some(format!("{}{kind}Unique1.dds", &dds[..TABLET.len()]))
}

/// Flask and charm art is three frames side by side (front glass, back, liquid), which the game
/// stacks. Returns the stacked frame (back, then liquid, then front on top) for art under
/// `Art/2DItems/Flasks/` whose frames are about twice as tall as wide; `None` for anything else.
pub(crate) fn stack_flask_frames(dds: &str, src: &RgbaImage) -> Option<RgbaImage> {
    if !dds.to_ascii_lowercase().starts_with("art/2ditems/flasks/") {
        return None;
    }
    let (w, h) = (src.width(), src.height());
    let fw = w / 3;
    let frame_ratio = f64::from(fw) / f64::from(h.max(1));
    if fw == 0 || !(0.35..=0.65).contains(&frame_ratio) {
        return None;
    }
    let frame = |i: u32| image::imageops::crop_imm(src, i * fw, 0, fw, h).to_image();
    let mut out = frame(1);
    image::imageops::overlay(&mut out, &frame(2), 0, 0);
    image::imageops::overlay(&mut out, &frame(0), 0, 0);
    Some(out)
}

pub(crate) fn fit_resize(src: &RgbaImage, w: u32, h: u32) -> (RgbaImage, bool) {
    let (sw, sh) = (src.width().max(1), src.height().max(1));
    let ratio = (f64::from(sw) * f64::from(h)) / (f64::from(sh) * f64::from(w));
    if (ratio - 1.0).abs() <= ASPECT_TOLERANCE {
        return (premultiplied_resize(src, w, h), false);
    }
    let scale = (f64::from(w) / f64::from(sw)).min(f64::from(h) / f64::from(sh));
    let nw = ((f64::from(sw) * scale).round() as u32).clamp(1, w);
    let nh = ((f64::from(sh) * scale).round() as u32).clamp(1, h);
    if (nw, nh) == (w, h) {
        return (premultiplied_resize(src, w, h), false);
    }
    let small = premultiplied_resize(src, nw, nh);
    let mut canvas = RgbaImage::new(w, h);
    image::imageops::overlay(
        &mut canvas,
        &small,
        i64::from((w - nw) / 2),
        i64::from((h - nh) / 2),
    );
    (canvas, true)
}

// ---------------------------------------------------------------------------------------------
// I/O shell
// ---------------------------------------------------------------------------------------------

const BASE_PATH: &str = "data/balance/baseitemtypes.datc64";
const IVI_PATH: &str = "data/balance/itemvisualidentity.datc64";
const ARMOUR_PATH: &str = "data/balance/armourtypes.datc64";
const CLASS_PATH: &str = "data/balance/itemclasses.datc64";
const UNIQUE_PATH: &str = "data/balance/uniquestashlayout.datc64";
const WORDS_PATH: &str = "data/balance/words.datc64";

fn schema_table<'a>(schema: &'a SchemaCollection, path: &str) -> Result<&'a DatTableSchema> {
    let stem = Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    schema
        .tables
        .iter()
        .filter(|t| t.valid_for == 2 || t.valid_for == 3)
        .find(|t| t.name.to_lowercase() == stem)
        .ok_or_else(|| anyhow!("the schema has no table for {path}"))
}

/// Loads one table after checking its row width against the schema.
fn load_table(
    fs: &mut FS,
    schema: &SchemaCollection,
    path: &str,
    exact: bool,
) -> Result<RecordBatch> {
    let table = schema_table(schema, path)?;
    let cols: Vec<Col> = table
        .columns
        .iter()
        .map(|c| Col {
            ty: c.column_type.as_str(),
            array: c.array,
            interval: c.interval,
        })
        .collect();
    let schema_w = schema_row_width(&cols).map_err(|e| anyhow!("{path}: {e}"))?;
    let bytes = fs
        .read(path)
        .map_err(|e| anyhow!("reading {path}: {e:?}"))?;
    let file_w = DatParser
        .parse(&bytes)
        .map_err(|e| anyhow!("parsing {path}: {e:?}"))?
        .width();
    width_check(&table.name, schema_w, file_w, exact).map_err(|e| anyhow!(e))?;
    fs.load_dat_table(schema, path, &Patch::Two)
        .map_err(|e| anyhow!("loading {path}: {e:?}"))
}

fn column<'a>(b: &'a RecordBatch, name: &str) -> Result<&'a arrow_array::ArrayRef> {
    b.column_by_name(name)
        .ok_or_else(|| anyhow!("column {name} is missing from the table"))
}

fn str_col(b: &RecordBatch, name: &str) -> Result<Vec<String>> {
    let a = column(b, name)?
        .as_string_opt::<i32>()
        .ok_or_else(|| anyhow!("column {name} is not a string"))?;
    Ok((0..a.len())
        .map(|i| {
            if a.is_null(i) {
                String::new()
            } else {
                a.value(i).to_string()
            }
        })
        .collect())
}

fn i32_col(b: &RecordBatch, name: &str) -> Result<Vec<i32>> {
    let a = column(b, name)?
        .as_primitive_opt::<Int32Type>()
        .ok_or_else(|| anyhow!("column {name} is not an i32"))?;
    Ok((0..a.len())
        .map(|i| if a.is_null(i) { 0 } else { a.value(i) })
        .collect())
}

/// A foreignrow column as bounds-checked row indexes (`None` = null or out of range).
fn ref_col(b: &RecordBatch, name: &str, target_rows: usize) -> Result<Vec<Option<usize>>> {
    let a = column(b, name)?
        .as_primitive_opt::<UInt64Type>()
        .ok_or_else(|| anyhow!("column {name} is not a row reference"))?;
    Ok((0..a.len())
        .map(|i| {
            if a.is_null(i) {
                return None;
            }
            usize::try_from(a.value(i))
                .ok()
                .filter(|&v| v < target_rows)
        })
        .collect())
}

fn bool_col(b: &RecordBatch, name: &str) -> Result<Vec<bool>> {
    let a = column(b, name)?
        .as_boolean_opt()
        .ok_or_else(|| anyhow!("column {name} is not a bool"))?;
    Ok((0..a.len()).map(|i| !a.is_null(i) && a.value(i)).collect())
}

/// The unique count of the previous index (`None` when absent, unreadable or without uniques;
/// [`previous_counts`] already reported an unusable one).
fn previous_unique_count(index_path: &Path) -> Option<usize> {
    let t = std::fs::read_to_string(index_path).ok()?;
    let n = serde_json::from_str::<Index>(&t).ok()?.uniques.len();
    (n > 0).then_some(n)
}

fn schema_created(path: &Path) -> Option<u64> {
    let text = std::fs::read_to_string(path).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    v.get("createdAt")?.as_u64()
}

/// The (bases, icons) counts of the previous index for the drop check. `None` only when there is
/// no previous index; one that cannot be read or parsed is an error, unless `accept_drop` is set
/// (then it is reported and the drop check is skipped).
pub(crate) fn previous_counts(
    index_path: &Path,
    accept_drop: bool,
) -> Result<Option<(usize, usize)>> {
    let problem = match std::fs::read_to_string(index_path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => format!("reading previous {}: {e}", index_path.display()),
        Ok(t) => match serde_json::from_str::<Index>(&t) {
            Ok(i) => return Ok(Some((i.bases.len(), i.icon_count as usize))),
            Err(e) => format!("parsing previous {}: {e}", index_path.display()),
        },
    };
    if accept_drop {
        eprintln!("warning: {problem}; the drop check is skipped (--accept-drop)");
        Ok(None)
    } else {
        bail!("{problem} (use --accept-drop to skip the drop check), nothing written")
    }
}

pub(crate) fn run(fs: &mut FS, root: &Path, opts: ItemsOpts) -> Result<()> {
    // 1. Schema (fetched at run time, never committed).
    let cache = std::env::temp_dir().join("ff-art-schema");
    let (schema, schema_path) = match &opts.schema {
        Some(p) => (
            poe_data_tools::dat::schema::load_schema(p)
                .map_err(|e| anyhow!("loading schema {}: {e}", p.display()))?,
            p.clone(),
        ),
        None => (
            poe_data_tools::dat::schema::fetch_schema(&cache)
                .map_err(|e| anyhow!("fetching the dat-schema (try --schema <file>): {e}"))?,
            cache.join("schema").join("schema.min.json"),
        ),
    };
    let created = schema_created(&schema_path);
    println!("dat-schema createdAt: {created:?}");

    // 2. Tables.
    let base_t = load_table(fs, &schema, BASE_PATH, true)?;
    let ivi_t = load_table(fs, &schema, IVI_PATH, false)?;
    let armour_t = load_table(fs, &schema, ARMOUR_PATH, true)?;
    let class_t = load_table(fs, &schema, CLASS_PATH, true)?;
    let unique_t = load_table(fs, &schema, UNIQUE_PATH, true)?;
    let words_t = load_table(fs, &schema, WORDS_PATH, false)?;

    let class_names = str_col(&class_t, "Name")?;
    let dds_names = str_col(&ivi_t, "DDSFile")?;
    let names = str_col(&base_t, "Name")?;
    let ids = str_col(&base_t, "Id")?;
    let widths = i32_col(&base_t, "Width")?;
    let heights = i32_col(&base_t, "Height")?;
    let class_ref = ref_col(&base_t, "ItemClass", class_names.len())?;
    let ivi_ref = ref_col(&base_t, "ItemVisualIdentity", dds_names.len())?;

    // ArmourTypes by BaseItemTypes row; the first ArmourTypes row per base wins (Ward ignored).
    let mut defs: Vec<Option<(i32, i32, i32)>> = vec![None; names.len()];
    let a_base = ref_col(&armour_t, "BaseItemType", names.len())?;
    let (a_ar, a_ev, a_es) = (
        i32_col(&armour_t, "Armour")?,
        i32_col(&armour_t, "Evasion")?,
        i32_col(&armour_t, "EnergyShield")?,
    );
    for (i, base) in a_base.iter().enumerate() {
        if let Some(&b) = base.as_ref()
            && defs[b].is_none()
        {
            defs[b] = Some((a_ar[i], a_ev[i], a_es[i]));
        }
    }

    let rows: Vec<InRow> = (0..names.len())
        .map(|i| InRow {
            name: names[i].clone(),
            id: ids[i].clone(),
            class_row: class_ref[i],
            w: widths[i],
            h: heights[i],
            dds: ivi_ref[i].map(|r| dds_names[r].clone()),
            def: defs[i].unwrap_or((0, 0, 0)),
        })
        .collect();
    let mut built = build_records(&rows, &class_names)?;
    check_anchors(&built).map_err(|e| anyhow!("sanity check failed: {e}"))?;

    let words = str_col(&words_t, "Text")?;
    let u_words = ref_col(&unique_t, "WordsKey", words.len())?;
    let u_ivi = ref_col(&unique_t, "ItemVisualIdentityKey", dds_names.len())?;
    let u_w = i32_col(&unique_t, "OverrideWidth")?;
    let u_h = i32_col(&unique_t, "OverrideHeight")?;
    let u_alt = bool_col(&unique_t, "IsAlternateArt")?;
    let mut unique_rows: Vec<UniqueIn> = (0..u_words.len())
        .map(|i| UniqueIn {
            name: u_words[i].map(|r| words[r].clone()).unwrap_or_default(),
            dds: u_ivi[i].map(|r| dds_names[r].clone()),
            w: u_w[i],
            h: u_h[i],
            alternate_art: u_alt[i],
        })
        .collect();
    unique_rows.extend(unlisted_unique_rows(&str_col(&ivi_t, "Id")?, &dds_names));
    let picked_uniques = pick_uniques(&unique_rows);

    // 3. Encode every distinct icon, single-threaded, in icon-number order.
    println!("encoding {} icons ...", built.icons.len());
    let mut blobs: Vec<(Vec<u8>, u16, u16)> = Vec::with_capacity(built.icons.len());
    let mut failed = vec![false; built.icons.len()];
    // Icons whose art has another aspect than their footprint (kept undistorted, letterboxed).
    let mut fitted: Vec<String> = Vec::new();
    // Source pixels per cell, measured on the base art (sum of widths / sum of cell columns).
    let (mut src_px_sum, mut src_cells_sum) = (0u64, 0u64);
    for (n, key) in built.icons.iter().enumerate() {
        let (w, h) = (
            u32::from(key.cells.0) * PX_PER_CELL,
            u32::from(key.cells.1) * PX_PER_CELL,
        );
        match read_dds(fs, &key.dds) {
            Ok(img) => {
                let rgba = img.to_rgba8();
                let img = stack_flask_frames(&key.dds, &rgba).unwrap_or(rgba);
                src_px_sum += u64::from(img.width());
                src_cells_sum += u64::from(key.cells.0);
                let (small, was_fitted) = fit_resize(&img, w, h);
                if was_fitted {
                    fitted.push(format!(
                        "{} ({}x{} art in a {}x{} footprint)",
                        key.dds,
                        img.width(),
                        img.height(),
                        key.cells.0,
                        key.cells.1
                    ));
                }
                let enc = webp::Encoder::from_rgba(small.as_raw(), w, h).encode(QUALITY);
                blobs.push((enc.to_vec(), w as u16, h as u16));
            }
            Err(e) => {
                eprintln!("warning: {} skipped: {e:#}", key.dds);
                failed[n] = true;
            }
        }
        if (n + 1) % 500 == 0 {
            println!("  {} / {}", n + 1, built.icons.len());
        }
    }
    if failed.iter().any(|&f| f) {
        remove_failed_icons(&mut built, &failed);
        // An anchor whose art failed to read is gone now: check again before anything is written.
        check_anchors(&built).map_err(|e| anyhow!("sanity check failed, nothing written: {e}"))?;
    }

    // 3b. Unique art, after the base icons; art shared with a base reuses its icon.
    let src_px = if src_cells_sum > 0 {
        src_px_sum as f64 / src_cells_sum as f64
    } else {
        100.0
    };
    let mut by_dds: HashMap<String, u32> = HashMap::new();
    for (i, k) in built.icons.iter().enumerate() {
        by_dds.entry(k.dds.clone()).or_insert(i as u32);
    }
    let mut uniques: Vec<UniqueRec> = Vec::new();
    let mut unique_failed = 0usize;
    println!("encoding {} uniques ...", picked_uniques.len());
    for (name, dds, over) in &picked_uniques {
        if let Some(&icon) = by_dds.get(dds) {
            let c = over.unwrap_or_else(|| {
                let e = &blobs[icon as usize];
                (
                    (u32::from(e.1) / PX_PER_CELL).clamp(1, 8) as u8,
                    (u32::from(e.2) / PX_PER_CELL).clamp(1, 8) as u8,
                )
            });
            uniques.push(UniqueRec {
                name: name.clone(),
                icon,
                cells: [c.0, c.1],
            });
            continue;
        }
        match read_dds(fs, dds) {
            Ok(img) => {
                let rgba = img.to_rgba8();
                let img = stack_flask_frames(dds, &rgba).unwrap_or(rgba);
                let cells =
                    over.unwrap_or_else(|| cells_from_art(img.width(), img.height(), src_px));
                let (w, h) = (
                    u32::from(cells.0) * PX_PER_CELL,
                    u32::from(cells.1) * PX_PER_CELL,
                );
                let (small, _) = fit_resize(&img, w, h);
                let enc = webp::Encoder::from_rgba(small.as_raw(), w, h).encode(QUALITY);
                let icon = blobs.len() as u32;
                blobs.push((enc.to_vec(), w as u16, h as u16));
                by_dds.insert(dds.clone(), icon);
                uniques.push(UniqueRec {
                    name: name.clone(),
                    icon,
                    cells: [cells.0, cells.1],
                });
            }
            Err(e) => {
                eprintln!("warning: unique {name} ({dds}) skipped: {e:#}");
                unique_failed += 1;
            }
        }
    }

    let unique_own = blobs.len() - built.icons.len();

    // 3c. Base unique art (one per relic size and per tablet kind), drawn for a unique of that base.
    let mut base_unique = 0usize;
    for b in built.bases.iter_mut() {
        let Some(dds) = base_unique_art(&built.icons[b.icon as usize].dds) else {
            continue;
        };
        if let Some(&icon) = by_dds.get(&dds) {
            b.unique_icon = Some(icon);
            base_unique += 1;
            continue;
        }
        match read_dds(fs, &dds) {
            Ok(img) => {
                let (w, h) = (
                    u32::from(b.cells[0]) * PX_PER_CELL,
                    u32::from(b.cells[1]) * PX_PER_CELL,
                );
                let (small, _) = fit_resize(&img.to_rgba8(), w, h);
                let enc = webp::Encoder::from_rgba(small.as_raw(), w, h).encode(QUALITY);
                let icon = blobs.len() as u32;
                blobs.push((enc.to_vec(), w as u16, h as u16));
                by_dds.insert(dds, icon);
                b.unique_icon = Some(icon);
                base_unique += 1;
            }
            // Some sizes have a table entry but no file; those uniques draw the base.
            Err(e) => println!("note: {} has no unique art ({dds}: {e:#})", b.name),
        }
    }

    // 4. Checks against the previous index; nothing is written when they fail.
    let out_dir = opts
        .out
        .clone()
        .unwrap_or_else(|| root.join("assets/poe2/items"));
    let index_path = out_dir.join(INDEX_FILE);
    let prev = previous_counts(&index_path, opts.accept_drop)?;
    check_counts(
        prev,
        Counts {
            bases: built.bases.len(),
            // Every icon in the pack, unique art included (what `icon_count` records).
            icons: blobs.len(),
            no_art: built.report.no_art,
        },
        opts.accept_drop,
    )
    .map_err(|e| anyhow!("sanity check failed, nothing written: {e}"))?;
    let prev_uniques = if prev.is_some() {
        previous_unique_count(&index_path)
    } else {
        None
    };
    check_unique_count(prev_uniques, uniques.len(), opts.accept_drop)
        .map_err(|e| anyhow!("sanity check failed, nothing written: {e}"))?;

    // 5. Pack + index, temp file + rename.
    let inputs: Vec<BlobIn> = blobs
        .iter()
        .map(|(b, w, h)| BlobIn {
            bytes: b,
            w_px: *w,
            h_px: *h,
        })
        .collect();
    let (pack, build_id) = write_pack(&inputs).map_err(|e| anyhow!(e))?;
    let index = Index {
        format: FORMAT,
        build_id: build_id_hex(build_id),
        px_per_cell: PX_PER_CELL,
        quality: QUALITY as u32,
        schema_created: created,
        icon_count: blobs.len() as u32,
        classes: built.classes.clone(),
        bases: built.bases.clone(),
        uniques: uniques.clone(),
    };
    let mut json = serde_json::to_string_pretty(&index)?;
    json.push('\n');
    std::fs::create_dir_all(&out_dir).with_context(|| format!("creating {}", out_dir.display()))?;
    let pack_path = out_dir.join(PACK_FILE);
    let pack_tmp = out_dir.join(format!("{PACK_FILE}.tmp"));
    let index_tmp = out_dir.join(format!("{INDEX_FILE}.tmp"));
    std::fs::write(&pack_tmp, &pack).with_context(|| format!("writing {}", pack_tmp.display()))?;
    std::fs::write(&index_tmp, json.as_bytes())
        .with_context(|| format!("writing {}", index_tmp.display()))?;
    std::fs::rename(&pack_tmp, &pack_path)
        .with_context(|| format!("renaming to {}", pack_path.display()))?;
    std::fs::rename(&index_tmp, &index_path)
        .with_context(|| format!("renaming to {}", index_path.display()))?;

    // 6. Contact sheets.
    let sheet_dir = opts
        .sheet_dir
        .clone()
        .unwrap_or_else(|| std::env::temp_dir().join("ff-art-items"));
    std::fs::create_dir_all(&sheet_dir)
        .with_context(|| format!("creating {}", sheet_dir.display()))?;
    let decoded: Vec<RgbaImage> = blobs
        .iter()
        .map(|(b, _, _)| {
            webp::Decoder::new(b)
                .decode()
                .map(|d| d.to_image().to_rgba8())
                .ok_or_else(|| anyhow!("a freshly encoded icon does not decode"))
        })
        .collect::<Result<_>>()?;
    let mut pages = 0;
    for (p, chunk) in (0..decoded.len())
        .collect::<Vec<_>>()
        .chunks(SHEET_PER_PAGE)
        .enumerate()
    {
        let sheet = paint_sheet(&decoded, chunk, SHEET_COLUMNS);
        save_png(
            &sheet,
            &sheet_dir.join(format!("items-sheet-{:02}.png", p + 1)),
        )?;
        pages += 1;
    }
    let review = review_icons(&built);
    save_png(
        &paint_sheet(&decoded, &review, REVIEW_COLUMNS),
        &sheet_dir.join("items-sheet-review.png"),
    )?;

    // 7. Report.
    let r = &built.report;
    println!("rows read:        {}", r.rows);
    println!("unique names:     {}", built.bases.len() + r.no_art);
    println!("kept bases:       {}", built.bases.len());
    println!("duplicates:       {}", r.duplicates);
    println!("empty names:      {}", r.empty_names);
    println!("no art:           {}", r.no_art);
    println!("unique icons:     {}", built.icons.len());
    println!(
        "unique items:     {} ({} icons of their own, {unique_failed} unreadable, src {src_px:.1} px/cell)",
        uniques.len(),
        unique_own
    );
    println!("base unique art:  {base_unique} bases");
    println!(
        "fitted icons:     {} (art aspect differs from footprint)",
        fitted.len()
    );
    for f in &fitted {
        println!("  {f}");
    }
    println!("pack bytes:       {}", pack.len());
    println!("index bytes:      {}", json.len());
    println!("schema createdAt: {created:?}");
    println!("build id:         {}", index.build_id);
    println!("per class:");
    for (i, c) in built.classes.iter().enumerate() {
        let n = built
            .bases
            .iter()
            .filter(|b| b.class == Some(i as u32))
            .count();
        println!("  {:>4}  {} ({}x{})", n, c.name, c.cells[0], c.cells[1]);
    }
    println!("wrote {} and {}", pack_path.display(), index_path.display());
    println!(
        "contact sheets: {} ({pages} pages + review)",
        sheet_dir.display()
    );
    Ok(())
}

/// Icon numbers for the review sheet: the first base of each class in class order, then the
/// well-known currency bases, de-duplicated, at most [`REVIEW_MAX`].
fn review_icons(built: &Built) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    let push = |i: usize, out: &mut Vec<usize>| {
        if out.len() < REVIEW_MAX && !out.contains(&i) {
            out.push(i);
        }
    };
    for ci in 0..built.classes.len() {
        if let Some(b) = built.bases.iter().find(|b| b.class == Some(ci as u32)) {
            push(b.icon as usize, &mut out);
        }
    }
    for name in REVIEW_BASES {
        if let Some(b) = built.bases.iter().find(|b| b.name == name) {
            push(b.icon as usize, &mut out);
        }
    }
    out
}

/// Paints the listed icons (by number) onto a dark grid, each centred in its 256 px cell.
fn paint_sheet(decoded: &[RgbaImage], which: &[usize], columns: u32) -> RgbaImage {
    let rows = (which.len() as u32).div_ceil(columns).max(1);
    let cols = (which.len() as u32).clamp(1, columns);
    let mut canvas = RgbaImage::from_pixel(
        cols * SHEET_CELL,
        rows * SHEET_CELL,
        image::Rgba([12, 12, 12, 255]),
    );
    for (n, &i) in which.iter().enumerate() {
        let img = &decoded[i];
        let (cx, cy) = (n as u32 % columns, n as u32 / columns);
        let x = cx * SHEET_CELL + SHEET_CELL.saturating_sub(img.width()) / 2;
        let y = cy * SHEET_CELL + SHEET_CELL.saturating_sub(img.height()) / 2;
        image::imageops::overlay(&mut canvas, img, i64::from(x), i64::from(y));
    }
    canvas
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, id: &str, dds: Option<&str>, w: i32, h: i32) -> InRow {
        InRow {
            name: name.into(),
            id: id.into(),
            class_row: None,
            w,
            h,
            dds: dds.map(str::to_string),
            def: (0, 0, 0),
        }
    }

    #[test]
    fn dedupe_first_row_wins_and_counts() {
        let rows = vec![
            row("A", "a1", Some("Art/a.dds"), 1, 1),
            row("", "x", Some("Art/x.dds"), 1, 1),
            row("A", "a2", Some("Art/other.dds"), 2, 2),
            row("B", "b", None, 1, 1),
            row("C", "c", Some("Art/a.dds"), 1, 1),
        ];
        let b = build_records(&rows, &[]).unwrap();
        assert_eq!(b.bases.len(), 2);
        assert_eq!(b.bases[0].id, "a1");
        assert_eq!(
            (b.report.empty_names, b.report.duplicates, b.report.no_art),
            (1, 1, 1)
        );
        // A and C share art and footprint -> one icon.
        assert_eq!(b.icons.len(), 1);
        assert_eq!(b.bases[0].icon, b.bases[1].icon);
    }

    #[test]
    fn the_tradeable_row_fills_a_name_in_its_first_position() {
        let classes = vec![
            "Quest Items".to_string(),
            "Pinnacle Keys".to_string(),
            String::new(),
        ];
        let with = |name: &str, id: &str, dds: &str, class: usize| InRow {
            class_row: Some(class),
            ..row(name, id, Some(dds), 1, 1)
        };
        let rows = vec![
            with(
                "Signet",
                "Metadata/Items/QuestItems/Gallows/SignetQuest",
                "Art/q.dds",
                0,
            ),
            with("Other", "Metadata/Items/Currency/Other", "Art/o.dds", 1),
            with(
                "Signet",
                "Metadata/Items/Currency/Conquerors/Signet",
                "Art/s.dds",
                1,
            ),
            with(
                "Crisis",
                "Metadata/Items/Pinnacle/PinnacleKey1",
                "Art/c0.dds",
                2,
            ),
            with(
                "Crisis",
                "Metadata/Items/Pinnacle/BurningMonolithKey1",
                "Art/c.dds",
                1,
            ),
            with(
                "Crisis",
                "Metadata/Items/Quest/BurningMonolithKey1Quest",
                "Art/cq.dds",
                0,
            ),
            with("Lone", "Metadata/Items/QuestItems/Lone", "Art/l.dds", 0),
        ];
        let b = build_records(&rows, &classes).unwrap();
        let got: Vec<(&str, &str, &str)> = b
            .bases
            .iter()
            .map(|x| {
                (
                    x.name.as_str(),
                    x.id.as_str(),
                    b.classes[x.class.unwrap() as usize].name.as_str(),
                )
            })
            .collect();
        assert_eq!(
            got,
            vec![
                (
                    "Signet",
                    "Metadata/Items/Currency/Conquerors/Signet",
                    "Pinnacle Keys"
                ),
                ("Other", "Metadata/Items/Currency/Other", "Pinnacle Keys"),
                (
                    "Crisis",
                    "Metadata/Items/Pinnacle/BurningMonolithKey1",
                    "Pinnacle Keys"
                ),
                // A quest item with no tradeable row keeps its own row.
                ("Lone", "Metadata/Items/QuestItems/Lone", "Quest Items"),
            ]
        );
        assert_eq!(b.icons[b.bases[0].icon as usize].dds, "Art/s.dds");
        assert_eq!(b.report.duplicates, 3);
    }

    #[test]
    fn art_less_first_row_does_not_shadow_a_later_row_with_art() {
        let rows = vec![
            row("A", "a0", None, 1, 1),
            row("B", "b0", None, 1, 1),
            row("A", "a1", Some("Art/a.dds"), 1, 2),
            row("B", "b1", Some(""), 1, 1),
            row("A", "a2", None, 1, 1),
        ];
        let b = build_records(&rows, &[]).unwrap();
        assert_eq!(b.bases.len(), 1);
        assert_eq!(b.bases[0].id, "a1");
        assert_eq!(b.bases[0].cells, [1, 2]);
        assert_eq!(b.icons.len(), 1);
        // A: two art-less rows are duplicates; B has no art in any row -> one no-art name.
        assert_eq!((b.report.duplicates, b.report.no_art), (3, 1));
    }

    #[test]
    fn same_art_other_footprint_is_another_icon() {
        let rows = vec![
            row("A", "a", Some("Art/a.dds"), 1, 1),
            row("B", "b", Some("Art/b.dds"), 1, 2),
            row("C", "c", Some("Art/a.dds"), 1, 2),
        ];
        let b = build_records(&rows, &[]).unwrap();
        assert_eq!(b.icons.len(), 3);
        assert_eq!(
            b.bases.iter().map(|x| x.icon).collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
    }

    #[test]
    fn cells_outside_range_are_rejected() {
        for (w, h) in [(0, 1), (1, 0), (9, 1), (1, 9), (-1, 1)] {
            let rows = vec![row("A", "a", Some("Art/a.dds"), w, h)];
            assert!(build_records(&rows, &[]).is_err(), "{w}x{h}");
        }
        // A base without art is not footprint-checked.
        assert!(build_records(&[row("A", "a", None, 0, 0)], &[]).is_ok());
    }

    #[test]
    fn defence_bits() {
        let mut r = row("A", "a", Some("Art/a.dds"), 1, 1);
        r.def = (5, 0, 7);
        let mut z = row("B", "b", Some("Art/b.dds"), 1, 1);
        z.def = (0, 0, 0);
        let mut e = row("C", "c", Some("Art/c.dds"), 1, 1);
        e.def = (0, 3, 0);
        let b = build_records(&[r, z, e], &[]).unwrap();
        assert_eq!(b.bases[0].def, Some(DEF_ARMOUR + DEF_ENERGY_SHIELD));
        assert_eq!(b.bases[1].def, None);
        assert_eq!(b.bases[2].def, Some(DEF_EVASION));
    }

    #[test]
    fn class_table_order_and_common_footprint() {
        let names: Vec<String> = ["", "Bows", "Rings"].map(String::from).to_vec();
        let mk = |n: &str, c: Option<usize>, w, h| {
            let mut r = row(n, n, Some(&format!("Art/{n}.dds")), w, h);
            r.class_row = c;
            r
        };
        let rows = vec![
            mk("r1", Some(2), 1, 1),
            mk("b1", Some(1), 2, 4),
            mk("b2", Some(1), 2, 3),
            mk("b3", Some(1), 2, 3),
            mk("none", Some(0), 1, 1),
            mk("oob", Some(9), 1, 1),
            mk("tie1", Some(2), 1, 2),
        ];
        let b = build_records(&rows, &names).unwrap();
        // First-appearance order: Rings then Bows.
        assert_eq!(b.classes.len(), 2);
        assert_eq!(b.classes[0].name, "Rings");
        assert_eq!(b.classes[1].name, "Bows");
        assert_eq!(b.classes[1].cells, [2, 3]);
        // Tie (1x1 vs 1x2 once each): the first appearing wins.
        assert_eq!(b.classes[0].cells, [1, 1]);
        let by = |n: &str| b.bases.iter().find(|x| x.name == n).unwrap();
        assert_eq!(by("r1").class, Some(0));
        assert_eq!(by("b1").class, Some(1));
        assert_eq!(by("none").class, None);
        assert_eq!(by("oob").class, None);
    }

    fn counts(b: usize, i: usize, n: usize) -> Counts {
        Counts {
            bases: b,
            icons: i,
            no_art: n,
        }
    }

    #[test]
    fn counts_drop_rule_and_floors() {
        let prev = Some((4600, 2600));
        assert!(check_counts(prev, counts(4600, 2600, 0), false).is_ok());
        assert!(check_counts(prev, counts(4141, 2340, 0), false).is_ok());
        assert!(check_counts(prev, counts(4139, 2600, 0), false).is_err());
        assert!(check_counts(prev, counts(4600, 2339, 0), false).is_err());
        assert!(check_counts(prev, counts(3500, 2600, 0), true).is_ok());
        // Floors apply even with --accept-drop and with no previous index.
        assert!(check_counts(None, counts(2999, 2000, 0), true).is_err());
        assert!(check_counts(None, counts(4000, 1499, 0), true).is_err());
        assert!(check_counts(None, counts(3000, 1500, 0), false).is_ok());
    }

    fn urow(name: &str, dds: Option<&str>, w: i32, h: i32, alt: bool) -> UniqueIn {
        UniqueIn {
            name: name.to_string(),
            dds: dds.map(str::to_string),
            w,
            h,
            alternate_art: alt,
        }
    }

    #[test]
    fn uniques_skip_alternate_art_unnamed_and_artless_rows() {
        let rows = vec![
            urow("Quiet Tempest", Some("Art/qt_alt.dds"), 0, 0, true),
            urow("Quiet Tempest", Some("Art/qt.dds"), 0, 0, false),
            urow("Quiet Tempest", Some("Art/qt2.dds"), 0, 0, false),
            urow("", Some("Art/x.dds"), 0, 0, false),
            urow("No Art", None, 0, 0, false),
            urow("Empty Art", Some(""), 0, 0, false),
            urow("Wide", Some("Art/w.dds"), 2, 1, false),
            urow("Bad Size", Some("Art/b.dds"), 9, 1, false),
        ];
        let got = pick_uniques(&rows);
        assert_eq!(
            got,
            vec![
                ("Quiet Tempest".to_string(), "Art/qt.dds".to_string(), None),
                ("Wide".to_string(), "Art/w.dds".to_string(), Some((2, 1))),
                ("Bad Size".to_string(), "Art/b.dds".to_string(), None),
            ]
        );
    }

    #[test]
    fn unlisted_uniques_yield_to_the_table() {
        let (name, id) = UNLISTED_UNIQUES[0];
        let ids = vec!["Other".to_string(), id.to_string()];
        let dds = vec!["Art/o.dds".to_string(), "Art/unlisted.dds".to_string()];
        let mut rows = vec![urow("Wide", Some("Art/w.dds"), 0, 0, false)];
        rows.extend(unlisted_unique_rows(&ids, &dds));
        let got = pick_uniques(&rows);
        assert_eq!(
            got[1],
            (name.to_string(), "Art/unlisted.dds".to_string(), None)
        );

        rows.insert(0, urow(name, Some("Art/table.dds"), 0, 0, false));
        let got = pick_uniques(&rows);
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].1, "Art/table.dds");

        assert!(pick_uniques(&unlisted_unique_rows(&[], &[])).is_empty());
    }

    #[test]
    fn unique_cells_from_art_size() {
        assert_eq!(cells_from_art(212, 316, 105.5), (2, 3));
        assert_eq!(cells_from_art(106, 106, 105.5), (1, 1));
        assert_eq!(cells_from_art(10, 2000, 105.5), (1, 8));
        assert_eq!(cells_from_art(0, 0, 0.0), (1, 1));
    }

    #[test]
    fn relic_and_tablet_bases_map_to_their_unique_art() {
        assert_eq!(
            base_unique_art("Art/2DItems/Relics/RelicBase1x4.dds").as_deref(),
            Some("Art/2DItems/Relics/RelicUnique1x4.dds")
        );
        assert_eq!(base_unique_art("Art/2DItems/Relics/1PlayerRelic.dds"), None);
        assert_eq!(
            base_unique_art("Art/2DItems/Currency/PrecursorTablets/PrecursorTabletBreach.dds")
                .as_deref(),
            Some("Art/2DItems/Currency/PrecursorTablets/PrecursorTabletBreachUnique1.dds")
        );
        assert_eq!(
            base_unique_art("Art/2DItems/Currency/PrecursorTablets/PrecursorTabletBoss.dds")
                .as_deref(),
            Some("Art/2DItems/Currency/PrecursorTablets/PrecursorTabletOverseerUnique1.dds")
        );
        assert_eq!(
            base_unique_art(
                "Art/2DItems/Currency/PrecursorTablets/PrecursorTabletBreachUnique1.dds"
            ),
            None
        );
        assert_eq!(base_unique_art("Art/2DItems/Rings/Ring1.dds"), None);
    }

    #[test]
    fn flask_frames_are_stacked_front_on_top() {
        // 3 frames of 2x4: front red (left half only), back blue, liquid green (top half only).
        let mut src = RgbaImage::new(6, 4);
        for y in 0..4 {
            src.put_pixel(0, y, image::Rgba([255, 0, 0, 255]));
            for x in 2..4 {
                src.put_pixel(x, y, image::Rgba([0, 0, 255, 255]));
            }
        }
        for x in 4..6 {
            for y in 0..2 {
                src.put_pixel(x, y, image::Rgba([0, 255, 0, 255]));
            }
        }
        let out = stack_flask_frames("Art/2DItems/Flasks/x.dds", &src).unwrap();
        assert_eq!(out.dimensions(), (2, 4));
        assert_eq!(out.get_pixel(0, 3).0, [255, 0, 0, 255]); // front on top
        assert_eq!(out.get_pixel(1, 0).0, [0, 255, 0, 255]); // liquid over back
        assert_eq!(out.get_pixel(1, 3).0, [0, 0, 255, 255]); // back shows through
        assert!(stack_flask_frames("Art/2DItems/Armours/x.dds", &src).is_none());
        assert!(stack_flask_frames("Art/2DItems/Flasks/x.dds", &RgbaImage::new(2, 4)).is_none());
    }

    #[test]
    fn unique_count_checks() {
        assert!(check_unique_count(None, MIN_UNIQUES, false).is_ok());
        assert!(check_unique_count(None, MIN_UNIQUES - 1, true).is_err());
        assert!(check_unique_count(Some(500), 450, false).is_ok());
        assert!(check_unique_count(Some(500), 449, false).is_err());
        assert!(check_unique_count(Some(500), 449, true).is_ok());
    }

    #[test]
    fn previous_index_absent_or_unusable() {
        let dir = std::env::temp_dir().join(format!("ff-art-prev-index-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join(INDEX_FILE);
        let _ = std::fs::remove_file(&p);
        assert_eq!(previous_counts(&p, false).unwrap(), None);
        std::fs::write(&p, "{ not json").unwrap();
        assert!(previous_counts(&p, false).is_err());
        assert_eq!(previous_counts(&p, true).unwrap(), None);
        let idx = Index {
            format: FORMAT,
            build_id: build_id_hex(1),
            px_per_cell: PX_PER_CELL,
            quality: 85,
            schema_created: None,
            icon_count: 7,
            classes: vec![],
            bases: vec![],
            uniques: vec![],
        };
        std::fs::write(&p, serde_json::to_string(&idx).unwrap()).unwrap();
        assert_eq!(previous_counts(&p, false).unwrap(), Some((0, 7)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn counts_no_art_fraction() {
        assert!(check_counts(None, counts(4000, 2000, 80), false).is_ok());
        assert!(check_counts(None, counts(4000, 2000, 90), false).is_err());
    }

    #[test]
    fn width_sums_and_check() {
        let c = |ty, array, interval| Col {
            ty,
            array,
            interval,
        };
        let cols = [
            c("string", false, false),
            c("foreignrow", false, false),
            c("i32", false, false),
            c("bool", false, false),
            c("i16", false, false),
            c("row", false, false),
            c("i32", true, false),
            c("f32", false, true),
            c("enumrow", false, false),
        ];
        assert_eq!(
            schema_row_width(&cols).unwrap(),
            8 + 16 + 4 + 1 + 2 + 8 + 16 + 8 + 4
        );
        assert!(schema_row_width(&[c("blob", false, false)]).is_err());
        assert_eq!(schema_row_width(&[c("array", true, false)]).unwrap(), 16);
        assert!(width_check("T", 40, 40, true).is_ok());
        assert!(width_check("T", 40, 41, true).is_err());
        assert!(width_check("T", 40, 41, false).is_ok());
        assert!(width_check("T", 40, 39, false).is_err());
    }

    fn built_with(names: &[(&str, (u8, u8))], dds: &str) -> Built {
        let rows: Vec<InRow> = names
            .iter()
            .enumerate()
            .map(|(i, (n, (w, h)))| {
                row(
                    n,
                    n,
                    Some(&format!("{dds}{i}.dds")),
                    i32::from(*w),
                    i32::from(*h),
                )
            })
            .collect();
        build_records(&rows, &[]).unwrap()
    }

    #[test]
    fn anchors() {
        let good = built_with(
            &[
                ("Chaos Orb", (1, 1)),
                ("Divine Orb", (1, 1)),
                ("Exalted Orb", (1, 1)),
            ],
            "Art/x",
        );
        assert!(check_anchors(&good).is_ok());
        let missing = built_with(&[("Chaos Orb", (1, 1)), ("Divine Orb", (1, 1))], "Art/x");
        assert!(check_anchors(&missing).is_err());
        let big = built_with(
            &[
                ("Chaos Orb", (1, 2)),
                ("Divine Orb", (1, 1)),
                ("Exalted Orb", (1, 1)),
            ],
            "Art/x",
        );
        assert!(check_anchors(&big).is_err());
        let badpath = built_with(
            &[
                ("Chaos Orb", (1, 1)),
                ("Divine Orb", (1, 1)),
                ("Exalted Orb", (1, 1)),
            ],
            "Other/x",
        );
        assert!(check_anchors(&badpath).is_err());
    }

    #[test]
    fn failed_icons_are_removed_and_renumbered() {
        let rows = vec![
            row("A", "a", Some("Art/a.dds"), 1, 1),
            row("B", "b", Some("Art/b.dds"), 1, 1),
            row("C", "c", Some("Art/c.dds"), 1, 1),
        ];
        let mut b = build_records(&rows, &[]).unwrap();
        remove_failed_icons(&mut b, &[false, true, false]);
        assert_eq!(b.bases.len(), 2);
        assert_eq!(b.bases[1].name, "C");
        assert_eq!(b.bases[1].icon, 1);
        assert_eq!(b.icons.len(), 2);
        assert_eq!(b.report.no_art, 1);
    }

    #[test]
    fn anchor_lost_to_a_failed_icon_fails_the_check() {
        let mut b = built_with(
            &[
                ("Chaos Orb", (1, 1)),
                ("Divine Orb", (1, 1)),
                ("Exalted Orb", (1, 1)),
            ],
            "Art/x",
        );
        assert!(check_anchors(&b).is_ok());
        remove_failed_icons(&mut b, &[false, true, false]);
        assert!(check_anchors(&b).is_err());
    }

    #[test]
    fn fit_keeps_aspect_and_centres() {
        let src = RgbaImage::from_pixel(10, 10, image::Rgba([200, 50, 50, 255]));
        // Square art in a 1x2 slot: 64x64 centred in 64x128, transparent above and below.
        let (out, fitted) = fit_resize(&src, 64, 128);
        assert!(fitted);
        assert_eq!(out.dimensions(), (64, 128));
        assert_eq!(out.get_pixel(32, 5)[3], 0);
        assert_eq!(out.get_pixel(32, 122)[3], 0);
        assert_eq!(out.get_pixel(32, 64)[3], 255);
        assert_eq!(out.get_pixel(0, 64)[3], 255);
        // Near-matching aspect (game art a few px off whole cells): filled exactly, same pixels
        // as a plain resize.
        let near = RgbaImage::from_pixel(212, 316, image::Rgba([1, 2, 3, 255]));
        let (out, fitted) = fit_resize(&near, 128, 192);
        assert!(!fitted);
        assert_eq!(out, premultiplied_resize(&near, 128, 192));
        let tall = RgbaImage::from_pixel(78, 156, image::Rgba([1, 2, 3, 255]));
        let (out, fitted) = fit_resize(&tall, 64, 128);
        assert!(!fitted);
        assert_eq!(out, premultiplied_resize(&tall, 64, 128));
    }

    #[test]
    fn resize_has_no_dark_fringe() {
        // Left column transparent black, right column opaque red.
        let mut src = RgbaImage::new(2, 2);
        for y in 0..2 {
            src.put_pixel(0, y, image::Rgba([0, 0, 0, 0]));
            src.put_pixel(1, y, image::Rgba([255, 0, 0, 255]));
        }
        let out = premultiplied_resize(&src, 8, 8);
        let mut seen = 0;
        for p in out.pixels() {
            if p[3] >= 32 {
                seen += 1;
                assert!(p[0] >= 235 && p[1] <= 20 && p[2] <= 20, "fringe: {p:?}");
            }
        }
        assert!(seen > 0);
    }
}

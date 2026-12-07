# Phase 54: Item Icon Pack Pipeline and Shipping - Research

**Researched:** 2026-12-06
**Domain:** Rust dev tool (`ff-art items`: PoE2 dat tables + DDS to WebP pack), shipping binary assets (Inno Setup / zip / CI guards), lazy runtime loading in an egui overlay
**Confidence:** HIGH (the extraction was re-prototyped end to end in this session against the author's install; shipping and loader findings read from the repo)

<user_constraints>
## User Constraints (from 54-CONTEXT.md)

### Locked Decisions

**Extraction (ff-art)**
- `BaseItemTypes.ItemVisualIdentity` -> `ItemVisualIdentity.DDSFile` via `poe_data_tools` 4.0.1 `dat` + `arrow-array` (matching version) + a dat-schema fetched at run time (not committed). Prototyped by the stack researcher against the author's install; the install is at the default Steam path used by `ff-art`.
- ALL named base types, gems included (author). Index keyed by `Name`, first row wins on duplicates, `Id` kept.
- 64 px per inventory cell (footprint from the table's Width / Height), lossy WebP q85 (`webp` 0.3 encoder, dev tool only). Deterministic order and output; count sanity checks that fail on a sharp drop versus the previous index.
- Index carries per base: icon index (shared art de-duplicated), class, defence bits (armour / evasion / energy shield, from the base tables if the schema allows; else omitted and Phase 52's text fallback is used), footprint. A format version field.
- Also emit a contact sheet PNG into a scratch / `.planning` location (not shipped) for the author to review at the end of the run.

**Files and shipping**
- `assets/poe2/items/item-icons.pack`, `item-icons.json`, `ITEM-ICONS-NOTICE.txt` (states the art belongs to Grinding Gear Games, extracted from the game, not covered by FerrisFilter's licence). Committed directly (no LFS); ~11 MB per refresh is accepted.
- Installer (`installer/ferrisfilter.iss`) and `package.sh` (zip) place the three files beside `ff.exe`; `installer/release-check.sh` / `verify-exe.sh` (or the packaging check) fail when any is missing. `portable-readme.txt` mentions them if it lists files.
- README Credits line: drafted in the Release Review for the author to rewrite (agents do not edit README now).

**Runtime loader**
- `locations::exe_dir()`; lookup `FF_ITEM_ICONS` (dev / tests) -> beside the exe -> (debug builds only) the repo `assets/poe2/items/`. Lazy: index parsed on first use, one blob decoded per request (pure-Rust `image` `webp` feature), small LRU of egui textures. Missing / corrupt / version-mismatched pack or an unknown base -> `None` and one warning at most; never panics.
- Committed 3-icon fixture pack for tests.

**Fallback icon (author wants to preview it easily)**
- Self-drawn, no GGG art: an item-slot-like frame with a "?" glyph, sized to the item footprint when known (else 1x1... or 2x2), in the skin palette.
- An easy preview: a debug screenshot flag that renders just the icon area / a small gallery, e.g. `cargo run --bin ff -- --screenshot out.png --icon-gallery` showing a few real icons next to the fallback, run against a temp home. Its PNG goes into the end-of-run list for the author's feedback. (Phase 55 also renders it inside the picker.)

### Claude's Discretion
- Pack binary layout (header + offsets table + blobs, or index-held offsets), LRU size, exact gallery composition.

### Deferred Ideas (OUT OF SCOPE)
- Item icons in RULES rows.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| ICON-01 | `cargo ff-art items` extracts every named base's inventory icon (`BaseItemTypes` -> `ItemVisualIdentity`) into a lossy-WebP pack plus JSON index (base name -> icon, class, defence types, footprint), deterministically, with count checks that fail on a sharp drop | Prototype results (counts, sizes, timings), exact column names, join logic, schema-skew guard, sharp-drop rule, determinism rules, pack/index formats (sections Standard Stack, Pattern 1-2, Pitfalls 1-4) |
| ICON-02 | Pack, index and GGG notice committed under `assets/poe2/` and shipped beside `ff.exe` by installer and zip; release checks fail when any is missing; README Credits (author's text) | Installer/package/CI edit list, verify script, Rust integration guard over the committed real pack, `.gitattributes` (section Shipping) |
| ICON-03 | `ff` loads icons lazily from beside the exe (dev override `FF_ITEM_ICONS`); missing/corrupt pack or unknown base shows a fallback icon and everything else works | Loader API, lookup order, `exe_dir`, LRU texture cache, fallback painter, `--icon-gallery` (sections Pattern 3-5, Validation) |
</phase_requirements>

## Summary

The pipeline works. I re-ran the BaseItemTypes -> ItemVisualIdentity extraction in a scratch crate (outside the repo, `CARGO_TARGET_DIR=%TEMP%\ff-target-54-research`) against the install at `C:\Program Files (x86)\Steam\steamapps\common\Path of Exile 2` (read-only). Measured: BaseItemTypes 5496 rows -> 4637 unique non-empty names (421 empty names, 438 duplicate names dropped, first row wins), every one has an icon path, 2665 unique DDS files (shared art de-duplicates, e.g. Chaos / Greater Chaos / Perfect Chaos Orb), 0 read or decode failures. At 64 px per cell with Lanczos3 and lossy WebP q85 the 2665 blobs total **10,208,914 B (~9.7 MiB)**, encoded in ~10 s, and all decode through the pure-Rust `image` `webp` feature (822 ms total, ~0.3 ms each, all carry alpha). Footprints present: 1x1 (2547), 2x2 (997), 2x3 (629), 2x4 (261) and a few others up to 4x2, so the largest blob is 256x128 or 128x256 px. [VERIFIED: prototype run in this session]

The dat reading uses the public `poe_data_tools::dat::table::FSDatEx::load_dat_table` API (returns an Arrow `RecordBatch`) with a schema from `https://github.com/poe-tool-dev/dat-schema/releases/download/latest/schema.min.json` (HTTP 200, 2.5 MB, schema version 7). Defence bits come from the `ArmourTypes` table (`BaseItemType` foreignrow, `Armour`, `Evasion`, `EnergyShield`), class from `ItemClasses.Name`. The key risk is schema/game-version skew; the one cheap hard guard is comparing the schema's summed row width with the dat file's real row width: it matched exactly for `BaseItemTypes` (360), `ArmourTypes` (40) and `ItemClasses` (150); `ItemVisualIdentity` differs (file 992 vs schema 968, trailing columns unknown) but `DDSFile` is column 1, so that table needs `file >= schema` rather than equality.

Shipping is a handful of mechanical edits plus guards; the strongest guard is a root `cargo test` integration test over the committed real pack (CI runs `cargo test --locked` before packaging, no game install needed).

**Primary recommendation:** add a dependency-free `src/item_icons/format.rs` (pack header + index structs) used by both the `ff` loader and `ff-art items` via `#[path]` include so the format has one source of truth; pack = 24-byte header + 12-byte table entries + concatenated WebP blobs, JSON index = per-base records referencing icon numbers, tied together by a `build_id` and a format version; guard everything with a Rust integration test over the committed files plus a bash presence check in `package.sh` / `release.yml`.

## Important notes for the planner

1. **v0.8 research docs are authoritative where CONTEXT is silent**, but this phase's research differs from `.planning/research/ARCHITECTURE.md` in two places: ARCHITECTURE describes a PNG *atlas* (`item-icons.png`, `ITEM-ART-NOTICE.txt`, `src/overlay/picker/atlas.rs`); CONTEXT and STACK.md D (pack of WebP blobs, `ITEM-ICONS-NOTICE.txt`) win. Do not build an atlas.
2. **`--picker` is already a screenshot flag** (colour picker, `PICKERS`, `src/overlay/screenshot.rs:226`). Phase 55 CONTEXT plans `--picker <item-text-file>`; that name collides. Not this phase's problem, but record it in the SUMMARY for Phase 55 (use e.g. `--pick-item <file>`). This phase adds only `--icon-gallery` (a boolean flag, no value).
3. **The game install is present on this machine**, so the executor can run `cargo ff-art items` and commit the real pack itself; the author's job is only to review the contact sheet and the gallery PNG at the end of the run.
4. README and CHANGELOG are not edited here; CLAUDE.md gets the icon-pack/`ff-art items` documentation in Phase 56 (REL-02). Put the notice file and the `ff-art` README section in this phase (`tools/ff-art/README.md` is a dev doc, in scope).

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Reading dat tables / DDS from the game install | Dev tool (`ff-art`) | none | Only the dev tool touches the install; `ff` and CI never do |
| Pack + index writing, determinism, sharp-drop check | Dev tool (`ff-art`) | shared `format.rs` | Offline, author-run, output committed |
| Pack format definition (header, entries, index structs, `build_id`) | Shared file `src/item_icons/format.rs` | included by ff-art via `#[path]` | One source of truth, std + serde only |
| Lazy pack/index loading, lookup, blob decode to RGBA | Library (`src/item_icons/`), UI-free | none | Layer rule: pure logic in the library, egui is a thin view |
| Locating the pack (`FF_ITEM_ICONS`, beside exe, debug repo dir) | `src/locations.rs` | none | The only module that asks the OS for a folder |
| egui texture upload + LRU | Overlay skin (`src/skin/item_icon.rs`) | none | Needs `egui::Context` / `TextureHandle` |
| Fallback icon painting | Overlay skin (`src/skin/icons.rs` family) | none | Vector painting, no GGG art, skin palette |
| Gallery preview (`--icon-gallery`) | Debug screenshot mode (`src/overlay/screenshot.rs`, `app.rs`) | none | Debug-only, compiled out of release |
| Shipping files beside `ff.exe` | Installer (`.iss`) + `package.sh` | CI (`release.yml`, `ci.yml`) | Release pipeline only |
| Presence/corruption guards | Rust integration test + bash verify script | `package.sh` | CI has no game install, so guards read the committed files |

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `poe_data_tools` | 4.0.1 (already in ff-art, Cargo.lock) | `FS::from_steam`, `fs.read`, `dat::table::FSDatEx::load_dat_table`, `dat::schema::{fetch_schema, load_schema}`, `file_parsers::dat::DatParser` for `DatFile::width()` | The tool already uses it; public dat API; no hand-written offset parsing [VERIFIED: crate source `~/.cargo/registry/src/*/poe_data_tools-4.0.1`] |
| `arrow-array` | `56.2` (Cargo.lock has 56.2.1) | Downcast `RecordBatch` columns (`as_string::<i32>()`, `as_primitive::<Int32Type/UInt64Type>()`) | Must be the same major as `poe_data_tools` (it depends on `arrow-array = "56.2"`); crates.io latest is 60.x, do NOT take it [VERIFIED: poe_data_tools Cargo.toml + crates.io API] |
| `webp` | `0.3` (0.3.1; pulls `libwebp-sys` 0.9.x, builds C with `cc`) | Lossy WebP encode with alpha, `Encoder::from_rgba(raw, w, h).encode(85.0)` | `image-webp` only encodes lossless (~31 MB vs ~10 MB). Compiled and ran on this machine (MSVC, nightly). ff-art only, never in `ff` [VERIFIED: ran; crates.io 6.5M downloads, repo jaredforth/webp] |
| `serde_json` | `1.0` (already in root crate) | Index read/write in ff-art; the shared `format.rs` uses it too | already a workspace dependency |
| `image` (ff-art) | 0.25 (existing; add `imageops` use only) | `load_from_memory` for DDS (via `image-extras`), `imageops::resize` Lanczos3 | existing |

### Supporting
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `image` (root crate `ff`) | 0.25.10, **add feature `webp`** (`features = ["png", "webp"]`) | Pure-Rust WebP decode (`image-webp` 0.2.4 in Cargo.lock today via resvg; lossy VP8 + alpha supported) | Runtime blob decode. No C code, static CRT unaffected [CITED: image-webp README "Decoder: supports lossless and lossy, alpha"; VERIFIED: decoded 2665 blobs in the prototype] |
| `egui` | 0.36.x (existing) | `ColorImage::from_rgba_unmultiplied`, `ctx.load_texture(.., skin::textures::OPTIONS)` | Texture cache |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `webp` crate (C) | `image` lossless WebP | no C build in ff-art, but ~31 MB (3x). Only if the C build breaks |
| `#[path]`-included `format.rs` | duplicate constants in ff-art, or a new workspace crate | duplication drifts; a new crate adds workspace plumbing and a CI test gap (non-default members). `#[path]` keeps one file, no new crate, no egui in ff-art |
| `fetch_schema(cache_dir)` | own `curl`/reqwest | `fetch_schema` exists, ETag-cached, 1 h freshness; use it with an explicit cache dir plus a `--schema <file>` offline override via `load_schema` |

**Installation (edits, not downloads):**
```toml
# Cargo.toml (root)
image = { version = "0.25", default-features = false, features = ["png", "webp"] }
# tools/ff-art/Cargo.toml
arrow-array = "56.2"
webp = "0.3"
serde_json = "1.0"
```
Then refresh and COMMIT `Cargo.lock` (one lockfile for the workspace; CI uses `cargo test --locked`, which fails on a stale lock). Run `cargo build -p ff-art` and `cargo build` once so the lock gains `webp`, `libwebp-sys`, and the `image-webp` edge for the root package.

**Version verification:** `cargo`-side versions read from `Cargo.lock` (arrow-array 56.2.1, image 0.25.10, image-webp 0.2.4, poe_data_tools 4.0.1, image-extras 0.1.1) and from the registry sources (`webp-0.3.1`, `libwebp-sys-0.9.6`). crates.io API 2026-12-06: webp max 0.3.1; image-webp max 0.2.5 (lock keeps 0.2.4, no need to bump).

## Package Legitimacy Audit

| Package | Registry | Age | Downloads | Source Repo | slopcheck | Disposition |
|---------|----------|-----|-----------|-------------|-----------|-------------|
| webp 0.3.1 | crates.io | since 2019-08 | 6.5M total / 2.1M recent | github.com/jaredforth/webp | not run (slopcheck is a pip/npm tool; no crates mode) [ASSUMED] | Approved by CONTEXT (author named `webp` 0.3); registry facts above checked via the crates.io API |
| arrow-array 56.2.x | crates.io | since 2022 | 133M | github.com/apache/arrow-rs | not run [ASSUMED] | Already in Cargo.lock via poe_data_tools; becoming a direct dep |
| image `webp` feature -> image-webp 0.2.4 | crates.io | since 2024-02 | 129M | github.com/image-rs/image-webp | not run [ASSUMED] | Already in Cargo.lock (resvg) |
| serde_json 1.0 | crates.io | long | very high | serde-rs | n/a | already a dependency |

**Packages removed:** none. **Packages flagged [SUS]:** none. slopcheck was not run because it targets npm/PyPI, so every new-to-the-lock crate above is tagged `[ASSUMED]` per protocol; the only genuinely new lock entries are `webp` and `libwebp-sys` (author-approved in CONTEXT). The planner may add a one-line `checkpoint:human-verify` on the lock diff if desired, but the author is unavailable, so a lock-diff review inside the plan is enough. No postinstall concept exists for crates; `libwebp-sys` has a `build.rs` that compiles bundled C via `cc` (dev tool only, built fine here).

## Architecture Patterns

### System Architecture Diagram

```
 author machine (game installed)                 repo (committed)                       user machine
 ------------------------------                  ----------------                       ------------
 Steam install --Bundles2--> poe_data_tools FS
        |
        |  data/balance/baseitemtypes.datc64 --+
        |  itemvisualidentity.datc64           |   dat-schema (GitHub release, fetched, cached in %TEMP%)
        |  armourtypes.datc64                  +-> load_dat_table -> Arrow RecordBatch x4
        |  itemclasses.datc64                  |   + row-width / anchor sanity checks (fail loud)
        |                                      v
        |   per base (BaseItemTypes order, first Name wins): class, cells, defence bits, DDS path
        |                                      |
        +--- Art/2DItems/..dds --read_dds----> dedupe by (dds, w, h) -> premultiply -> Lanczos3 to
                                               cells*64 px -> un-premultiply -> WebP q85 blob
                                               |
                          sharp-drop check vs previous item-icons.json (fail unless --accept-drop)
                                               |
                       +-----------------------+------------------------+
                       v                       v                        v
              assets/poe2/items/        item-icons.json         contact sheet PNGs
              item-icons.pack           (format, build_id,      (%TEMP%\ff-art-items, not shipped)
                                         classes, bases)
                       \_____________  git commit  ____________/
                                               |
                  CI: cargo test (real-pack guard) -> package.sh / .iss copy 3 files beside ff.exe
                                               |
                                               v
 ff.exe start (lazy, nothing at launch) ... first use:  locations: FF_ITEM_ICONS -> exe_dir -> (debug) repo dir
        ItemIcons::lookup("Chaos Orb") -> BaseInfo{icon, class, cells, defences}   (index parsed once)
        ItemIcons::rgba(icon) -> seek+read one blob -> image webp decode -> RGBA
        skin::item_icon::IconCache (LRU of TextureHandle) -> painter
        any failure / unknown base -> None -> skin fallback painter (frame + "?") sized to footprint
```

### Recommended Project Structure
```
src/item_icons/
    mod.rs        # ItemIcons loader/API (UI-free), lookup aliases, warning-once
    format.rs     # PACK_MAGIC, FORMAT, Header/Entry encode+decode, Index structs, fnv1a64; std + serde only,
                  # NO `crate::` paths, so ff-art can `#[path]`-include it
src/skin/item_icon.rs   # IconCache (LRU of TextureHandle), paint_icon, paint_fallback, size helpers
src/locations.rs        # + exe_dir(), ITEM_ICONS_ENV, pure item_icon_dirs_from(..)
tools/ff-art/src/main.rs  # + `items` subcommand (or src/items.rs module, `mod items;`)
tools/ff-art/src/items.rs # recommended: keeps main.rs (716 lines) from growing
assets/poe2/items/        # item-icons.pack, item-icons.json, ITEM-ICONS-NOTICE.txt
tests/fixtures/item-icons/ # item-icons.pack, item-icons.json (3 synthetic icons, no GGG art)
tests/item_icons_pack.rs   # guard over the REAL committed pack (runs in CI)
installer/verify-icons.sh, installer/verify-icons.test.sh
```

### Pattern 1: Extraction in `ff-art items` (prototype-verified)
**What:** new `Cmd::Items { out: Option<PathBuf>, sheet_dir: Option<PathBuf>, schema: Option<PathBuf>, accept_drop: bool }`. It must NOT run as part of default `Extract` (needs network for the schema and ~1 min); document in `tools/ff-art/README.md`. `Cmd::Items` reuses `open_game`, `read_dds`; `Manifest` is parsed before the match, so an optional `[items]` table (px_per_cell, quality, out_dir, drop_fraction) can be added with `#[serde(default)]` or kept as constants (recommend constants plus the CLI flags; less manifest surface).

Exact tables and columns (schema version 7, validFor 2/3) [VERIFIED: schema.min.json + prototype]:
- `data/balance/baseitemtypes.datc64`: `Id` string, `ItemClass` foreignrow -> ItemClasses row, `Width` i32, `Height` i32, `Name` string, `ItemVisualIdentity` foreignrow -> ItemVisualIdentity row.
- `data/balance/itemvisualidentity.datc64`: `DDSFile` string (e.g. `Art/2DItems/Currency/CurrencyRerollRare.dds`).
- `data/balance/armourtypes.datc64`: `BaseItemType` foreignrow -> BaseItemTypes row, `Armour`, `Evasion`, `EnergyShield` (i32), also `Ward`, `IncreasedMovementSpeed`. 1280 rows, 1176 with any of the three > 0.
- `data/balance/itemclasses.datc64`: `Name` (display name equal to the filter `Class` names, e.g. `Body Armours`, `Stackable Currency`), 118 rows. 55 bases have an empty class name: store no class for them.
- English files are the unprefixed ones (`data/balance/baseitemtypes.datc64`); localized copies live in subfolders (`data/balance/german/...`). Use the unprefixed path; `load_dat_table` finds the schema by the file stem.

```rust
// Source: prototype in this session; API from poe_data_tools-4.0.1 src/dat/{table,schema}.rs
use arrow_array::{cast::AsArray, types::{Int32Type, UInt64Type}, RecordBatch};
use poe_data_tools::{Patch, dat::{schema::SchemaCollection, table::FSDatEx}, fs::FS};

let schema: SchemaCollection = match &cli_schema {
    Some(p) => poe_data_tools::dat::schema::load_schema(p)?,
    None => poe_data_tools::dat::schema::fetch_schema(&std::env::temp_dir().join("ff-art"))?,
};
let mut fs = open_game(&cli.game)?;                     // FS::from_steam + image_extras::register()
let base: RecordBatch = fs.load_dat_table(&schema, "data/balance/baseitemtypes.datc64", &Patch::Two)?;
let names = base.column_by_name("Name").unwrap().as_string::<i32>();
let width = base.column_by_name("Width").unwrap().as_primitive::<Int32Type>();
let ivi_row = base.column_by_name("ItemVisualIdentity").unwrap().as_primitive::<UInt64Type>();
// foreignrow is the row index as u64; a NULL reference is 0xFEFE... (huge), so ALWAYS bounds-check:
let ok = (ivi_row.value(i) as usize) < ivi.num_rows();
```
`load_dat_table` takes `&mut self` on the FS. `Patch::Two` is the PoE2 selector (`major()` 2).

Algorithm (deterministic):
1. Iterate BaseItemTypes rows in table order. Skip empty `Name`. First row per `Name` wins (use `HashSet`, keep order in a `Vec`; never iterate a `HashMap`). Keep `Id`.
2. Resolve DDS path via IVI row (bounds-checked, non-empty). A base with no art is omitted and counted in the report.
3. `cells = (Width, Height)` (clamp 1..=8; reject 0). Icon key = `(dds_path, cells)`; icon numbers assigned in first-appearance order.
4. Defences: join ArmourTypes by `BaseItemType` row index; `def = (Armour>0) | (Evasion>0)<<1 | (EnergyShield>0)<<2`; omit the field when 0 (Phase 52 text fallback). Ward ignored.
5. Per icon: `read_dds` (DDS -> RGBA8), resize to `cells*64` px (see Pitfall 3 for premultiplication), WebP `encode(85.0)`.
6. Class table: sorted unique class names in first-appearance order; bases reference an index. Also store per class the most common footprint (`class_cells`) so an unknown base with a known class gets a footprint (Pitfall 26 in PITFALLS).
7. Write `item-icons.pack`, `item-icons.json`, and (only if absent) never overwrite the notice; the notice is a hand-written committed file the tool leaves alone.

Concurrency: keep encoding single-threaded or `rayon`-style with results collected in icon-number order; libwebp output is deterministic for identical input and library version. 10 s single-threaded is fine, so prefer single-threaded.

### Pattern 2: Pack and index format (Claude's discretion, recommended)
Header + table inside the pack (self-validating), JSON index only references icon numbers. All integers little-endian.

```
offset  size  field
0       4     magic  b"FFIP"
4       4     u32 format = 1
8       8     u64 build_id   (FNV-1a 64 over the table bytes below; also in the JSON as 16 hex chars)
16      4     u32 count      (number of icons)
20      4     u32 reserved = 0
24      12*N  table entries: u32 offset (absolute), u32 len, u16 w_px, u16 h_px
24+12N  ...   blobs, concatenated in icon-number order, no padding
```
`item-icons.json` (format 1):
```json
{
  "format": 1,
  "build_id": "9f3c0a17b2d4e611",
  "px_per_cell": 64,
  "quality": 85,
  "schema_created": 1795950938,
  "icon_count": 2665,
  "classes": [ { "name": "Body Armours", "cells": [2, 3] } ],
  "bases": [ { "name": "Chaos Orb", "id": "Metadata/Items/Currency/CurrencyRerollRare",
               "icon": 3, "class": 12, "cells": [1, 1] , "def": 0 } ]
}
```
`def` and `class` omitted when absent (`skip_serializing_if`). `bases` in table order, JSON pretty-printed with a trailing newline, no timestamps (the `schema_created` is the dat-schema's own number, stable per schema). Estimated size ~0.5-0.65 MB (4637 records x ~110-140 B, estimate not measured; STACK.md projected ~250 KB for a leaner shape). Parsing ~0.5 MB with serde_json happens once at first use, a few ms.

Loader validation (any failure = pack unavailable + one warning): magic, `format == 1` in both files, `icon_count == count`, `build_id` equal, `file_len >= 24 + 12*count`, every entry `offset >= table_end` and `offset + len <= file_len`, `len > 0`; per-blob: decoded dimensions equal the table's `w_px/h_px`, else `None` for that icon. This is the "version/hash mismatch means no pack, never a wrong icon" rule from PITFALLS 15.

Why this over STACK.md's "offsets in the JSON, no framing": identical complexity, but a mismatched `.pack`/`.json` pair (one file refreshed, one not) is detected by `build_id` and the table needs no JSON parse to bounds-check. If the planner prefers STACK.md's shape it is equally valid; the guard tests below hold for either.

### Pattern 3: Runtime loader (library, UI-free)
```rust
// src/item_icons/mod.rs  (sketch; names are the planner's to refine)
pub struct ItemIcons { /* dirs, OnceLock<Result<Loaded, String>>, warned: AtomicBool */ }
impl ItemIcons {
    pub fn from_dirs(candidates: Vec<PathBuf>) -> Self;          // never fails, reads nothing
    pub fn lookup(&self, base: &str) -> Option<BaseInfo<'_>>;     // exact, then aliases (below)
    pub fn base_names(&self) -> impl Iterator<Item = &str>;       // plain accessor for Phase 52's dictionary
    pub fn contains_base(&self, name: &str) -> bool;
    pub fn class_default_cells(&self, class: &str) -> Option<(u8, u8)>;
    pub fn rgba(&self, icon: u32) -> Option<DecodedIcon>;         // seek + read_exact one blob, decode
    pub fn take_warning(&self) -> Option<String>;                 // Some once, then None
}
pub struct BaseInfo<'a> { pub name: &'a str, pub id: &'a str, pub icon: u32,
    pub class: Option<&'a str>, pub cells: (u8, u8), pub defences: Defences /* bits AR=1 EV=2 ES=4 */ }
pub struct DecodedIcon { pub width: u32, pub height: u32, pub rgba: Vec<u8> }
```
- `Send + Sync` via `OnceLock`, so Phase 52 can hold `Arc<ItemIcons>` and Phase 55 can use it from the UI thread.
- Open the pack file per `rgba()` call (open, seek, read, drop): no long-lived handle on the file, so the installer can replace it without a lock fight.
- Phase 52 pluggability: its base-dictionary trait implementation just wraps `base_names()` (build a `Vec<&str>` sorted by length descending once for longest-match). The index also holds non-gear names (quest items, `Hidden Items`, `Instance Local Items`); that is expected ("ALL named base types").
- **Lookup aliases** (data-verified): the table has `Waystone (Tier 1)`..`(Tier 16)` but no plain `Waystone`, while Phase 52 maps waystones to `Waystone`; the table does have `Uncut Skill Gem (Level 1..)` entries and plain `Uncut Skill Gem`. Rule: exact match; else if `name` ends with ` (Level N)` try without it; else try `"{name} (Tier 1)"`. Unit-test all three.
- Warning once: `eprintln!` once (debug visible) and expose `take_warning()` so Phase 55 may put it on the status line. Never panic: every I/O or parse error maps to `Err(String)` stored in the `OnceLock`.

### Pattern 4: Locating the pack (`src/locations.rs`)
```rust
pub const ITEM_ICONS_ENV: &str = "FF_ITEM_ICONS";
pub fn exe_dir() -> Option<PathBuf> { std::env::current_exe().ok()?.parent().map(Path::to_path_buf) }
/// Pure core: candidate folders in lookup order. A set FF_ITEM_ICONS never falls through (like FERRISFILTER_HOME).
pub fn item_icon_dirs_from(env: Option<&OsStr>, exe: Option<PathBuf>, repo: Option<PathBuf>) -> Vec<PathBuf>
pub fn item_icon_dirs() -> Vec<PathBuf>   // wrapper: env var, exe_dir(), and under cfg(debug_assertions)
                                          // Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/poe2/items")
```
- Not `dirs::` so `tests/isolation_guard.rs` `dirs_only_in_locations` is fine either way, and `exe_dir` belongs in `locations.rs` by that module's stated purpose. Unlike `from_env`, it needs no `cfg(test)` panic: it resolves install content, not user data (document that).
- The `CARGO_MANIFEST_DIR` branch MUST be `#[cfg(debug_assertions)]` so the release exe carries no developer path; add a test or a release-build string check mentioned in Validation.
- `no_env_mutation` forbids `set_var` in tests: test the pure resolver, and test the loader through `from_dirs(vec![fixture_dir])`.
- `FF_ITEM_ICONS` is also the screenshot/gallery override (CONTEXT). `screenshot::guard_env` only constrains `FERRISFILTER_HOME` / `FERRISFILTER_GAME_DIR`; the icons folder is read-only so no extra guard is needed, but the tests that spawn `ff` still must pin the two existing vars (isolation_guard).

### Pattern 5: Textures, LRU, fallback, gallery
- `skin::item_icon::IconCache { cap, tick, map: HashMap<u32, (TextureHandle, u64)> }`; evict the smallest tick when `len > cap`. **cap = 64** (a texture is at most 256x128x4 = 128 KB, so the worst case is ~8 MB; the picker needs 1, the gallery ~12; pick 64 for headroom, make it a `const`). Keep the ordering logic in a tiny pure struct (`LruOrder<K>`) so eviction is unit-tested without egui.
- Upload with `ctx.load_texture(format!("item-icon/{icon}"), ColorImage::from_rgba_unmultiplied([w,h], &rgba), crate::skin::textures::OPTIONS)` (LINEAR + mipmaps: icons are drawn at about 0.5x-1x of 64 px).
- Decode on demand on the UI thread: ~0.3 ms per blob measured, no worker needed.
- Fallback painter `paint_item_fallback(painter, rect, cells)` in the `skin/icons.rs` style (vector shapes, `pal::*` colours): fill `pal::RECESS`, 1 px border `pal::INPUT_BORDER` (`INPUT_BORDER_HOT` hairline inside), faint cell grid lines at cell boundaries (alpha-reduced `pal::INPUT_BORDER`) so the footprint reads, and a centred `?` in `pal::MUTED` using `skin::fonts::regular`. Size helper `item_icon_size(cells, cell_pt) -> Vec2`. Unknown footprint: the class default from the index when the class is known, else the constant `FALLBACK_CELLS = (2, 2)` (a 1x1 `?` is too small to read; flipping the constant is a one-line change if the author prefers 1x1).
- `--icon-gallery`: add `icon_gallery: bool` to `ShotArgs` (`parse` arm, struct, `Ok(png.map(|png| ShotArgs { .. }))` literal, and the parse unit tests in `screenshot.rs`). It is debug-only like the rest (`#[cfg(debug_assertions)]`). In `OverlayApp::update`, where the tab body is chosen (`match self.tab`, `app.rs:4303`), draw the gallery panel instead when `shot.args.icon_gallery`, using the app's `ItemIcons` + `IconCache`. Composition (Claude's discretion, recommended): (1) heading "Real icons" with a fixed list of well-known bases (Chaos Orb, Divine Orb, Exalted Orb, a wand, a body armour, a ring, `Waystone`, `Uncut Skill Gem (Level 3)`), each captioned with its name and footprint, each drawn real when the pack has it, else as fallback with a muted `not in pack` caption; (2) "Fallback" row at 1x1, 1x2, 2x2, 2x3, 2x4 at the same cell size; (3) a row with the fallback next to a real icon of the same footprint for direct comparison; (4) a line stating which folder the pack came from or why it is unavailable. The author previews with `$env:FERRISFILTER_HOME=<tmp>; $env:FERRISFILTER_GAME_DIR=<tmp>; cargo run --bin ff -- --screenshot <tmp>\gallery.png --icon-gallery` (the repo pack is found automatically in debug builds). Provide that exact command in the plan's SUMMARY / end-of-run list.

### Anti-Patterns to Avoid
- **Texture atlas** (ARCHITECTURE.md draft): rejected by CONTEXT/STACK; do not build a packer.
- **Reading the whole pack at start**: nothing loads at launch; first `lookup` parses the index, `rgba` reads one blob.
- **Iterating a `HashMap` while writing output**: non-deterministic file; use `Vec` + `HashSet` for dedupe.
- **Falling through on a bad `FF_ITEM_ICONS`**: a set variable that is not an existing directory means "unavailable", not "try the next folder" (matches `FERRISFILTER_HOME`, and keeps tests honest).
- **`include_bytes!` of the pack**: it must ship beside the exe, not inside it.
- **Referring to GGG art in the fallback or fixtures**: the fallback is vector-drawn, the fixture images are generated gradients.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| `.datc64` row/column parsing | an offset parser | `poe_data_tools::dat::table::FSDatEx::load_dat_table` + schema | strings/arrays are offset-based; library handles it |
| DDS decode | a BCn decoder | existing `image_extras::register()` + `image::load_from_memory` (ff-art `read_dds`) | already proven for 2665 icons, 0 failures |
| WebP lossy encode | a VP8 encoder | `webp` crate (ff-art only) | `image-webp` is lossless-only |
| WebP decode in `ff` | libwebp binding | `image` `webp` feature (pure Rust) | no C, static CRT build intact |
| JSON index | binary index format | `serde_json` | ~0.5 MB, parse once |
| Schema download/cache | custom HTTP | `dat::schema::fetch_schema` (ETag, 1 h cache) | exists |
| Contact sheet | new drawing code | adapt the existing `ff-art sheet` code (`RgbaImage`, 8-col cells) | same idea, more columns |
| Hash of the table | crypto hash | tiny FNV-1a 64 in `format.rs` | integrity-of-pairing check only, not security (the main crate has `ring`, ff-art does not; not worth a dependency) |

**Key insight:** every hard part (dat parsing, DDS, lossy encode, decode) is an existing crate; the new code is orchestration, a 24-byte header, and guards.

## Runtime State Inventory

Not a rename/refactor phase: omitted. (New files only; existing user state in `%APPDATA%\FerrisFilter` is untouched, the pack is install content resolved from the exe folder, not the per-user folder.)

## Common Pitfalls

### Pitfall 1: Schema newer or older than the installed game (silent column misalignment)
**What goes wrong:** dat-schema `latest` moves with the live game; the author's install may be a different patch. Columns shift and `Name`/`ItemVisualIdentity` become garbage with no error.
**How to avoid:** (a) print `schema.createdAt`, the table row counts and the install's Bundles2 index mtime; (b) hard check: sum the schema column sizes (bool 1, i16/u16 2, i32/u32/f32/enumrow 4, string/row 8, foreignrow 16, any array 16, interval 2x the base type) and compare with `DatParser.parse(bytes)?.width()`: **equal** for `BaseItemTypes`, `ArmourTypes`, `ItemClasses` (all matched today: 360/40/150), and **`file >= schema`** for `ItemVisualIdentity` (today 992 vs 968; unknown trailing columns, `DDSFile` is column 1); (c) anchor checks: `Chaos Orb`, `Divine Orb`, `Exalted Orb` exist with 1x1, DDS paths start with `Art/` and end `.dds`, every IVI index in range; (d) `--schema <file>` to pin a known-good schema.
**Warning signs:** names with control characters, widths of 0, DDS paths not ending in `.dds`, a count of bases far from ~4600.

### Pitfall 2: Silently shipping a near-empty or smaller pack
**How to avoid:** `items` compares with the committed `item-icons.json` (if present): fail (exit non-zero, write nothing) when `bases < 90%` or `icons < 90%` of the previous counts, unless `--accept-drop`; independent absolute floors for the first run (`bases >= 3000`, `icons >= 1500`); fail when more than 2% of bases lose their icon (DDS missing/undecodable); always print the report (rows read, unique names, duplicates, empty names, no-art, unique icons, bytes, per-class counts, schema createdAt). Write outputs only after all checks pass, via temp file + rename, so a failed run leaves the old pack.
**Test:** unit-test the pure `check_counts(prev, new, opts)` function.

### Pitfall 3: Colour fringes from resizing straight-alpha RGBA
**What goes wrong:** `imageops::resize` Lanczos on non-premultiplied RGBA bleeds the (often black or arbitrary) colour of transparent pixels into edges, giving dark halos once drawn with LINEAR filtering.
**How to avoid:** premultiply RGB by alpha, resize, un-premultiply (guard alpha 0), then encode. The prototype used plain resize and was not visually reviewed (STACK.md also flagged q85 as unreviewed): the contact sheet is exactly for that review. Deterministic (pure integer/float ops, no threads).
**Warning signs:** dark outlines around orbs on the contact sheet.

### Pitfall 4: First-row-wins and duplicate names
438 rows repeat an earlier `Name` (for example two `Uncut Skill Gem` rows with different `Id`s, same art). First row in table order wins; keep that deterministic order and record the duplicate count in the report. Note the index holds one `Id` per name, which is documented as informational.

### Pitfall 5: Stale `Cargo.lock` breaks `cargo test --locked` in CI
Adding `webp`/`arrow-array` to ff-art and `webp` to the root `image` features changes the single workspace lock. Commit the refreshed lock in the same plan as the Cargo.toml edits; verify with `cargo test --locked` (root) and `cargo build -p ff-art --locked`.

### Pitfall 6: Git touches the binary or JSON bytes
`.gitattributes` has `* text=auto`. Add: `assets/poe2/items/item-icons.pack binary`, `assets/poe2/items/item-icons.json -text`, `tests/fixtures/item-icons/* -text` (binary fixtures; `-text` keeps exact bytes, as is already done for item-text fixtures). `*.sh` is already `eol=lf`, so the new scripts need no entry.

### Pitfall 7: The guard does not exist because the runtime tolerates absence (PITFALLS 15)
The loader's graceful fallback means a pack-less release would pass every functional check. Hence the hard guards in "Shipping": Rust integration test over committed files (fails CI), `.iss` `Source:` lines (ISCC aborts on a missing source), `package.sh` presence + zip listing check, and `release.yml` running the verify script before and after packaging.

### Pitfall 8: Old installs and updates
In-app update runs the new `setup.exe`; Inno overwrites the three files. `ff --quit` runs before copying, so the pack is not open (and the loader holds no handle between reads anyway). Portable-zip users who replace only `ff.exe` get the fallback icon (documented in `portable-readme.txt`).

### Pitfall 9: Phase 55 `--picker` collision and `Waystone` alias
See "Important notes". Also the parser's `Waystone` base only resolves via the alias rule.

### Pitfall 10: Redistribution of GGG art (LOW confidence, flagged in PITFALLS 17)
The repo already credits and ships ~40 UI art pieces; ~2665 inventory icons are a larger surface. I did not re-verify GGG's current fan-content policy wording. The notice file plus "works without the pack" design is the mitigation; record in the SUMMARY that the notice text and the policy read are for the author's Phase 56 review.

## Code Examples

### Premultiplied resize + lossy WebP (ff-art)
```rust
// Source: prototype in this session (resize + webp::Encoder) with the premultiply fix added
fn encode_icon(src: &image::RgbaImage, cells: (u32, u32), px: u32, q: f32) -> (Vec<u8>, u32, u32) {
    let (w, h) = (cells.0 * px, cells.1 * px);
    let mut pm = src.clone();
    for p in pm.pixels_mut() {
        let a = p[3] as u32;
        for c in 0..3 { p[c] = ((p[c] as u32 * a + 127) / 255) as u8; }
    }
    let mut small = image::imageops::resize(&pm, w, h, image::imageops::FilterType::Lanczos3);
    for p in small.pixels_mut() {
        let a = p[3] as u32;
        if a == 0 { p[0] = 0; p[1] = 0; p[2] = 0; }
        else { for c in 0..3 { p[c] = ((p[c] as u32 * 255 + a / 2) / a).min(255) as u8; } }
    }
    let blob = webp::Encoder::from_rgba(small.as_raw(), w, h).encode(q).to_vec();
    (blob, w, h)
}
```

### Row-width guard
```rust
// Source: prototype (src/width.rs), poe_data_tools::file_parsers::{FileParser, dat::DatParser}
let bytes = fs.read(&path)?;                          // FileSystem::read
let file_width = DatParser.parse(&bytes)?.width();
let schema_width: usize = table.columns.iter().map(col_bytes).sum(); // array 16, interval 2*size, scalars as above
```

### Loader decode of one blob
```rust
// Source: prototype decode; image 0.25 with feature "webp"
let mut f = std::fs::File::open(&pack_path)?;
f.seek(SeekFrom::Start(entry.offset as u64))?;
let mut buf = vec![0u8; entry.len as usize];
f.read_exact(&mut buf)?;
let img = image::load_from_memory_with_format(&buf, image::ImageFormat::WebP)?.to_rgba8();
```

### Inno Setup (added to `[Files]`)
```
Source: "..\assets\poe2\items\item-icons.pack";        DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\poe2\items\item-icons.json";        DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\poe2\items\ITEM-ICONS-NOTICE.txt";  DestDir: "{app}"; Flags: ignoreversion
```
(no `skipifsourcedoesntexist`: a missing file must abort ISCC.)

## Shipping (ICON-02) edit list

| File | Edit |
|------|------|
| `assets/poe2/items/*` | commit the three files (pack ~9.7 MiB + index + notice). Notice text (hand-written, committed, never regenerated): art belongs to Grinding Gear Games, extracted from the game by `ff-art`, not covered by FerrisFilter's GPL licence, removal on request |
| `.gitattributes` | as in Pitfall 6 |
| `installer/ferrisfilter.iss` | the three `[Files]` lines above; header comment mentions them. Uninstall removes them automatically (they are in the install log); `%APPDATA%\FerrisFilter` untouched |
| `installer/package.sh` | before staging: `for f in item-icons.pack item-icons.json ITEM-ICONS-NOTICE.txt; do [ -s "$root/assets/poe2/items/$f" ] || { echo missing ...; exit 1; }; done` and `bash installer/verify-icons.sh "$root/assets/poe2/items"`; `cp` the three to `$stage`; add them to the `tar ... -C "$stage"` file list (now 6 entries); after the tar, `tar -tf "$dist/$zip"` must contain all three (grep, fail otherwise) |
| `installer/verify-icons.sh <dir>` (new) | checks the three files exist and are non-empty, pack starts with `FFIP` and format byte 1 (`head -c 8 | od`), JSON contains `"format": 1`, the notice contains `Grinding Gear Games`, and the JSON `build_id` equals the pack header's 8 bytes at offset 8 (hex via `od`); exit 1 with a clear message otherwise |
| `installer/verify-icons.test.sh` (new) | cases: good dir, missing pack, missing notice, bad magic, build_id mismatch, empty file; modelled on `release-check.test.sh` (`pass`/`fail` helpers); run from `ci.yml` beside `release-check.test.sh` |
| `.github/workflows/release.yml` | new step before "Run the tests": `bash installer/verify-icons.sh assets/poe2/items`; the existing "Check the release assets" step (3 assets) stays unchanged; optionally after packaging extract the zip listing check (already in package.sh) |
| `.github/workflows/ci.yml` | add the `verify-icons.test.sh` run; the real-pack Rust test runs inside the existing `cargo test --locked` |
| `installer/portable-readme.txt` | it does not list files; add one bullet: keep `item-icons.pack`, `item-icons.json` and `ITEM-ICONS-NOTICE.txt` next to `ff.exe` (icons fall back to a plain frame without them) |
| `installer/release-check.sh` | no change (it validates the tag and the changelog); the pack checks live in `verify-icons.sh`, called from `release.yml` and `package.sh` |
| `tools/ff-art/README.md` | document `cargo ff-art items`, flags, "refresh once per game patch or league; each refresh adds ~10 MB to git history" |

Rust guard `tests/item_icons_pack.rs` (root package, runs in CI; reads `assets/poe2/items/` via `CARGO_MANIFEST_DIR`): header/table/index consistency (all bounds), `bases.len() >= 3000`, `icon_count >= 1500` (floors well below today's 4637 / 2665), `Chaos Orb` resolves, decodes to 64x64, every `icon` index of every base `< icon_count`, a sample of ~100 blobs (every 27th) decodes with matching dimensions, the notice contains `Grinding Gear Games`, and the three file names match the constants used by `.iss` (read the `.iss` text and assert each name appears).

## Don't forget: Cargo / build details
- Static CRT is set in `.cargo/config.toml` (`+crt-static`); the `webp` feature of `image` is pure Rust, so no VCRUNTIME change. `webp`/`libwebp-sys` only compile for `-p ff-art`, which root `cargo build/test/build --release --bin ff` never builds.
- ff-art is a workspace member: `cargo ff-art items` = `cargo run -p ff-art --release -- items`. Use a `CARGO_TARGET_DIR` outside the repo if `ff.exe` is running (existing README advice).
- Build of the scratch prototype (ff-art-like deps) took ~72 s cold.

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Planning draft: PNG atlas + `ITEM-ART-NOTICE.txt` | WebP blob pack + JSON + `ITEM-ICONS-NOTICE.txt` | CONTEXT 2026-12-06 | ARCHITECTURE.md atlas sections are superseded |
| `Patch` string plumbing in older poe_data_tools | `Patch::Two` | 4.0.x | `load_dat_table(&schema, path, &Patch::Two)` |

**Deprecated/outdated:** `.planning/research/ARCHITECTURE.md` atlas/`atlas.rs`/`item-icons.png` details; the old `STACK.md` in `_archive-pre-v0.8`.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | q85 + Lanczos on premultiplied pixels looks acceptable (not visually reviewed by me; author reviews the contact sheet) | Pitfall 3 | the author asks for q90+ or 78 px per cell; sizes scale (~16 MB at 78 px) |
| A2 | JSON index size ~0.5-0.65 MB (estimated from record shape, not measured) | Pattern 2 | repo size slightly different; no design impact |
| A3 | `fetch_schema` works from `reqwest::blocking` on the author's Windows machine (the schema URL was fetched with curl and returned 2.5 MB; the library function itself was not executed) | Standard Stack | fall back to `--schema <downloaded file>`; keep that flag |
| A4 | GGG tolerates redistribution of inventory icons (policy not re-verified; PITFALLS 17 flagged LOW) | Pitfall 10 | the author may need to drop the pack; the fallback design makes removal a file deletion |
| A5 | Default fully-unknown fallback footprint 2x2 (CONTEXT left "1x1 or 2x2" open) | Pattern 5 | one constant |
| A6 | slopcheck not run for crates (`webp` flagged [ASSUMED] despite registry stats) | Package Legitimacy Audit | negligible; author named the crate |
| A7 | The `ItemVisualIdentity` extra width (24 B) is only trailing/unknown columns after `DDSFile` | Pitfall 1 | if the schema is wrong about early columns, anchors (Chaos Orb DDS path) catch it |

## Open Questions (RESOLVED)

1. RESOLVED: **Does the author want unique-item art keyed by base?** The pack holds *base type* art; unique items share their base's name only when the unique is its own BaseItemTypes row (e.g. `Golden Flame`, a unique's row). Recommendation: no special handling; the picker looks up the parsed base.
2. RESOLVED: **Per-class excludes** (STACK.md suggests an optional list): CONTEXT says ALL named bases, so no exclusion list; if the size budget matters later, dropping `Hidden Items` / `Instance Local Items` / `Microtransactions` is a one-line filter. Recommendation: none now.
3. RESOLVED: **Gallery base list**: the real-icon names in the gallery should exist in the real pack; if a patch removes one it shows as `not in pack` (harmless).

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| PoE2 install (default Steam path) | `ff-art items` | yes | `Bundles2/_.index.bin` (116 MB, mtime Nov 18) | `--game <dir>`; none without an install |
| Nightly Rust | poe_data_tools, whole repo | yes | cargo 1.100.0-nightly (2026-09-02) | floating nightly per `rust-toolchain.toml` |
| MSVC C toolchain | `libwebp-sys` build | yes (prototype compiled) | n/a | `image` lossless WebP (3x larger) |
| Network to GitHub | dat-schema fetch | yes (curl 200, 2.5 MB) | schema v7 | `--schema <file>` |
| Inno Setup 6 | local installer check only | yes, `%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe` | n/a | `FF_SKIP_INSTALLER=1` (CI installs 6.7.1 via choco) |
| `tar` (System32) | zip in `package.sh` | yes | bsdtar | none needed |

**Missing dependencies with no fallback:** none. Scratch outputs live in `%TEMP%\ff-target-54-research` and the session scratchpad (nothing written into the repo or the game install).

## Validation Architecture

(`workflow.nyquist_validation` is `false` in `.planning/config.json`, so this is informational: it answers "which test proves each decision". Include it as the planner's test map.)

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust `cargo test` (root, default-members) with `assert_cmd`, `insta`; bash tests for `installer/*.test.sh`; ff-art tests run with `cargo test -p ff-art` (non-default member) |
| Quick run command | `cargo test item_icons` and `bash installer/verify-icons.test.sh` |
| Full suite command | `cargo test --locked` and `cargo test -p ff-art` |

### Phase Requirements -> Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| ICON-01 | `format.rs` header/table/index round-trip, `build_id` stable | unit (root) | `cargo test item_icons::format` | Wave 0 |
| ICON-01 | `check_counts`: >10% drop fails, `--accept-drop` passes, floors on first run | unit (ff-art) | `cargo test -p ff-art counts` | Wave 0 |
| ICON-01 | dedupe + first-row-wins + class/def derivation on a fake `RecordBatch`-free input struct | unit (ff-art) | `cargo test -p ff-art items` | Wave 0 |
| ICON-01 | determinism: running `items` twice yields identical bytes (manual, needs install) | manual-only | `cargo ff-art items; git status --porcelain assets/poe2/items` (clean on re-run) | n/a |
| ICON-01 | row-width / anchor guard logic (pure width sum fn) | unit (ff-art) | `cargo test -p ff-art width` | Wave 0 |
| ICON-02 | real committed pack is consistent, decodes, has notice | integration (root, CI) | `cargo test --test item_icons_pack` | Wave 0 |
| ICON-02 | verify script good/bad cases | bash | `bash installer/verify-icons.test.sh` | Wave 0 |
| ICON-02 | zip contains the three files; ISCC aborts on missing | script (local/CI) | `FF_SKIP_INSTALLER=1 bash installer/package.sh 0.0.0-test` then `tar -tf dist/*.zip` | n/a |
| ICON-02 | `.iss` names equal the real file names | integration (root) | within `item_icons_pack` test | Wave 0 |
| ICON-03 | resolver order and "set env never falls through" | unit | `cargo test locations::item_icon` | Wave 0 |
| ICON-03 | fixture pack: lookup, rgba dims, aliases (`Waystone`, `(Level N)`), unknown base -> None | unit/integration | `cargo test item_icons` | Wave 0 |
| ICON-03 | corrupt cases (bad magic, wrong format, build_id mismatch, truncated file, out-of-range offset, garbage blob, missing dir) -> `None`, one warning, no panic | unit | `cargo test item_icons::corrupt` | Wave 0 |
| ICON-03 | LRU eviction order and cap | unit | `cargo test skin::item_icon` | Wave 0 |
| ICON-03 | fallback painter runs at all footprints with a headless `egui::Context` (no panic, shape count > 0) | unit | `cargo test skin::item_icon::fallback` | Wave 0 |
| ICON-03 | `--icon-gallery` parses; refused without `--screenshot`; screenshot guard still applies | unit | `cargo test overlay::screenshot` | extend |
| ICON-03 | gallery PNG renders (author review) | manual | the command in Pattern 5 | n/a |
| all | release exe holds no `CARGO_MANIFEST_DIR` path | manual/CI optional | `cargo build --release --bin ff` then grep strings | n/a |

### Fixture pack
`tests/fixtures/item-icons/{item-icons.pack,item-icons.json}`: 3 synthetic icons (a 1x1 orb-like gradient named `Test Orb`, a 1x2, a 2x2) plus `Waystone (Tier 1)` and `Uncut Skill Gem (Level 1)` base names mapped onto those icons so the alias rules are testable. Built by an `#[ignore]` test `regenerate_fixture` in the root crate that uses `format.rs`'s writer and the `image` crate's *lossless* WebP encoder (pure Rust, deterministic); a normal test asserts the committed fixture parses and decodes to the expected pixel values (compare decoded pixels, not bytes, so an `image-webp` upgrade does not break it). No GGG art in the fixture.

### Sampling Rate
- Per task commit: `cargo test item_icons` / the file-specific test.
- Per wave merge: `cargo test --locked` and `cargo test -p ff-art`.
- Phase gate: full suite plus a successful `cargo ff-art items` run, a clean re-run, and `package.sh` with `FF_SKIP_INSTALLER=1`.

### Wave 0 Gaps
- [ ] `src/item_icons/format.rs` + tests, fixture pack + regenerate test
- [ ] `tests/item_icons_pack.rs`
- [ ] ff-art unit-testable pure functions (counts check, width sum, dedupe) separated from I/O
- [ ] `installer/verify-icons.test.sh`

## Security Domain

| ASVS Category | Applies | Standard Control |
|---------------|---------|------------------|
| V5 Input Validation | yes | The pack/index are install content but treated as untrusted: bounds-check every offset/len, cap `len` (e.g. <= 2 MiB per blob) and decoded dimensions (<= 1024 px per side) before allocating, `image` decode errors mapped to `None`. `FF_ITEM_ICONS` path is only read from |
| V12 Files | yes | read-only access, never writes beside the exe; open per read, no handle kept |
| V2/V3/V4/V6 | no | no auth, sessions, access control or crypto (FNV-1a is a pairing check, not security) |

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Corrupt/hostile pack causing OOM or panic | DoS/Tampering | length and dimension caps before allocation; no `unwrap` on file data; fuzz-ish unit cases (truncated, huge `len`, `offset+len` overflow with `checked_add`) |
| Path from env var used to read arbitrary file | Information disclosure | only fixed file names are joined onto the directory (`item-icons.pack`, `item-icons.json`); no names taken from the index are used as paths |
| ff-art writes into the game install | Tampering | the tool opens the install read-only (existing guarantee); outputs go only under `--root` and `%TEMP%` |
| Supply chain (`webp` C build) | Tampering | confined to the dev tool; lock pinned and committed |

## Sources

### Primary (HIGH confidence)
- Prototype run in this session (scratch crate, `%TEMP%\ff-target-54-research`, install read-only): row counts, name dedupe, footprints, sizes, timings, decode round-trip, defence join, row-width check.
- `poe_data_tools-4.0.1` source (`src/dat/{table,schema,table_view}.rs`, `src/lib.rs`, `src/fs/mod.rs`): `load_dat_table`, `fetch_schema`, `load_schema`, `Patch`, foreignrow null handling.
- dat-schema `schema.min.json` (release `latest`, version 7, downloaded 2026-12-06): `BaseItemTypes`, `ItemVisualIdentity`, `ArmourTypes`, `ItemClasses` column lists.
- Repo: `tools/ff-art/src/main.rs`, `Cargo.toml` files, `Cargo.lock`, `.cargo/config.toml`, `src/locations.rs`, `src/overlay/screenshot.rs`, `src/overlay/app.rs` (tab dispatch, `new_screenshot`), `src/skin/{textures,icons,palette}.rs`, `installer/*`, `.github/workflows/*`, `.gitattributes`, `tests/isolation_guard.rs`.
- `image-webp-0.2.4` README (lossy + alpha decode), `image-0.25.10` Cargo.toml (`webp = ["dep:image-webp"]`).
- `.planning/research/STACK.md`, `ARCHITECTURE.md`, `PITFALLS.md` (#15-17, #26), `.planning/REQUIREMENTS.md` (ICON-01..03), `ROADMAP.md` Phase 54 success criteria.

### Secondary (MEDIUM confidence)
- crates.io API (webp 0.3.1, arrow-array, image-webp, libwebp-sys metadata, 2026-12-06).

### Tertiary (LOW confidence)
- GGG redistribution policy (not re-read; see Pitfall 10).

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH - every crate compiled and ran in the prototype; versions from the lock/registry.
- Architecture: HIGH for extraction and format; MEDIUM for the gallery integration point (read `app.rs` dispatch, not compiled).
- Pitfalls: HIGH for data/shipping, MEDIUM for visual quality and policy.

**Research date:** 2026-12-06
**Valid until:** about 30 days, or the next game patch (schema/table changes), whichever comes first.

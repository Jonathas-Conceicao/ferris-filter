# Phase 54: Item Icon Pack Pipeline and Shipping - Context

**Gathered:** 2026-12-06
**Status:** Ready for planning

<domain>
## Phase Boundary

`cargo ff-art items` extracts every named base type's inventory icon from the author's PoE2 install
into a WebP blob pack + JSON index; the files are committed, shipped beside `ff.exe` by the installer
and zip, guarded by the release checks, and loaded lazily by `ff` with a self-drawn fallback icon.
The picker UI that shows the icon is Phase 55.

</domain>

<decisions>
## Implementation Decisions

### Extraction (ff-art)
- `BaseItemTypes.ItemVisualIdentity` → `ItemVisualIdentity.DDSFile` via `poe_data_tools` 4.0.1 `dat`
  + `arrow-array` (matching version) + a dat-schema fetched at run time (not committed). Prototyped
  by the stack researcher against the author's install; the install is at the default Steam path
  used by `ff-art`.
- ALL named base types, gems included (author). Index keyed by `Name`, first row wins on duplicates,
  `Id` kept.
- 64 px per inventory cell (footprint from the table's Width / Height), lossy WebP q85 (`webp` 0.3
  encoder, dev tool only). Deterministic order and output; count sanity checks that fail on a sharp
  drop versus the previous index.
- Index carries per base: icon index (shared art de-duplicated), class, defence bits (armour /
  evasion / energy shield, from the base tables if the schema allows; else omitted and Phase 52's
  text fallback is used), footprint. A format version field.
- Also emit a contact sheet PNG into a scratch / `.planning` location (not shipped) for the author to
  review at the end of the run.

### Files and shipping
- `assets/poe2/items/item-icons.pack`, `item-icons.json`, `ITEM-ICONS-NOTICE.txt` (states the art
  belongs to Grinding Gear Games, extracted from the game, not covered by FerrisFilter's licence).
  Committed directly (no LFS); ~11 MB per refresh is accepted.
- Installer (`installer/ferrisfilter.iss`) and `package.sh` (zip) place the three files beside
  `ff.exe`; `installer/release-check.sh` / `verify-exe.sh` (or the packaging check) fail when any is
  missing. `portable-readme.txt` mentions them if it lists files.
- README Credits line: drafted in the Release Review for the author to rewrite (agents do not edit
  README now).

### Runtime loader
- `locations::exe_dir()`; lookup `FF_ITEM_ICONS` (dev / tests) → beside the exe → (debug builds only)
  the repo `assets/poe2/items/`. Lazy: index parsed on first use, one blob decoded per request
  (pure-Rust `image` `webp` feature), small LRU of egui textures. Missing / corrupt / version-mismatched
  pack or an unknown base → `None` and one warning at most; never panics.
- Committed 3-icon fixture pack for tests.

### Fallback icon (author wants to preview it easily)
- Self-drawn, no GGG art: an item-slot-like frame with a "?" glyph, sized to the item footprint when
  known (else 1x1... or 2x2), in the skin palette.
- An easy preview: a debug screenshot flag that renders just the icon area / a small gallery, e.g.
  `cargo run --bin ff -- --screenshot out.png --icon-gallery` showing a few real icons next to the
  fallback, run against a temp home. Its PNG goes into the end-of-run list for the author's feedback.
  (Phase 55 also renders it inside the picker.)

### Claude's Discretion
- Pack binary layout (header + offsets table + blobs, or index-held offsets), LRU size, exact gallery
  composition.

</decisions>

<code_context>
## Existing Code Insights

Read `.planning/research/STACK.md` (prototype results, sizes, crates), `ARCHITECTURE.md` (manifest
section, loader lookup order, packaging), `PITFALLS.md` (#15-17 atlas shipping).

### Reusable Assets
- `tools/ff-art/` (manifest, extract, `[[atlas]]` packer, DDS decode), `assets/poe2/manifest.toml`,
  `installer/*`, `.github/workflows/release.yml`, `src/locations.rs`, `src/overlay/screenshot.rs`.

</code_context>

<specifics>
## Specific Ideas

- Author: "be sure that's an easy way for me to preview this no-image so I can give some feedback on it".

</specifics>

<deferred>
## Deferred Ideas

- Item icons in RULES rows.

</deferred>

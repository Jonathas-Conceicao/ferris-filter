---
phase: 54-item-icon-pack-pipeline-and-shipping
plan: 02
subsystem: ff-art
tags: [ff-art, item-icons, extraction]
requires: ["54-01"]
provides:
  - "cargo ff-art items"
  - "assets/poe2/items/{item-icons.pack,item-icons.json,ITEM-ICONS-NOTICE.txt}"
affects: [54-03, 54-04]
key-files:
  created:
    - tools/ff-art/src/items.rs
    - assets/poe2/items/item-icons.pack
    - assets/poe2/items/item-icons.json
    - assets/poe2/items/ITEM-ICONS-NOTICE.txt
    - .planning/phases/54-item-icon-pack-pipeline-and-shipping/54-contact-sheet.png
  modified:
    - tools/ff-art/Cargo.toml
    - tools/ff-art/src/main.rs
    - tools/ff-art/README.md
    - Cargo.lock
requirements-completed: [ICON-01, ICON-02]
completed: 2026-12-06
---

# Phase 54 Plan 02: ff-art items and the real icon pack Summary

`cargo ff-art items` extracts every named base's inventory icon (premultiplied Lanczos3, 64 px per cell, lossy WebP q85) into a deterministic pack and index, with checks that run before anything is written; the real pack is committed.

## Result of the real run
- Rows read 5496; unique names 4637 (all kept); duplicates 438; empty names 421; no art 0.
- Unique icons: 2670 (research said 2665: icons are keyed by art plus footprint).
- Pack 10,957,656 B (~10.4 MiB); index 950,150 B (larger than the 0.5-0.65 MB estimate, so ~11.9 MB per refresh in git).
- Schema createdAt 1795950938; build id 5746d1c4a38aa18b; 81 classes listed in the run report.
- Determinism: both runs gave identical hashes.
  - pack sha256 9820b6ec0d067670c45158123a558819bd02735771c219772f50e841b77c5b0d
  - json sha256 f130b50c4d3ada89d96371a44d352fb5b3660465959e914e3c38d03a50e99e01
- Contact sheets: review sheet committed at `.planning/phases/54-item-icon-pack-pipeline-and-shipping/54-contact-sheet.png` (1.1 MB, 160-icon cap: one icon per class plus currency). I looked at it: no dark fringes visible. Full paged sheets (14 pages, `items-sheet-NN.png`) are in `C:\Users\jonat\AppData\Local\Temp\ff-art-items`.

## Lock diff
New packages: `webp` 0.3.1, `libwebp-sys` 0.9.6, `glob` 0.3.4 (libwebp-sys build dependency); `cc` already present. ff-art gained direct edges to `arrow-array`, `serde_json`, `webp`. Root `cargo build --locked` works; webp is confined to ff-art.

## Commits
- 698f5c5: items subcommand, tested core, deps, lock
- 13db897, e173ffd: README section (second fixes temp-path text corrupted in the first)
- 81d92d3: real pack, index, notice, contact sheet (also the array-width fix)

## Deviations
- [Rule 1 - Bug] The schema uses column type `"array"` for arrays of unknown elements; `schema_row_width` rejected it. Any `array: true` column now counts 16 bytes regardless of type; test added. Found on the first real run, fixed before any file was written.
- `Cargo.lock` and sources show LF-to-CRLF git warnings only (autocrlf); the pack and index are byte-exact (`.gitattributes` from plan 01).

## Decisions
- Icons key on (art path, footprint); a base without art whose name came first still wins the name (counted no-art), per "first row wins".
- A class's `cells` default is its most common footprint (ties to first appearance); classes follow first appearance among kept bases.
- Contact-sheet icons are decoded from the encoded WebP blobs, so the sheet shows the shipped quality.
- Notice file hand-written (ASCII, 70 columns), never written by the tool. GGG redistribution policy read is left to the author's Phase 56 review.

## Verification
`cargo test -p ff-art` (17 pass), `cargo test --locked` (1960 lib tests plus integration, all pass), `cargo fmt --check` clean, `cargo build -p ff-art --release --locked` ok, `items --help` lists all four flags. The game install was only read.

## Known Stubs
None.

## Tooling note
`state.advance-plan` failed ("Cannot parse Current Plan or Total Plans from STATE.md") and `roadmap.update-plan-progress 54` found no matching checkbox; the orchestrator fixes tracking.

## Self-Check: PASSED

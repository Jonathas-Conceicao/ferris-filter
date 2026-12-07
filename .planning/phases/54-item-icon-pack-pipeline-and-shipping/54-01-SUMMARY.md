---
phase: 54-item-icon-pack-pipeline-and-shipping
plan: 01
subsystem: item-icons
tags: [item-icons, loader, format]
requires: []
provides:
  - "src/item_icons/format.rs pack format (ff-art includable)"
  - "ItemIcons lazy loader with base_names()"
  - "locations::item_icon_dirs (FF_ITEM_ICONS)"
  - "tests/fixtures/item-icons 3-icon synthetic pack"
affects: [54-02, 54-03, 54-04]
tech-stack:
  added: ["image webp feature (pure Rust)"]
key-files:
  created:
    - src/item_icons/format.rs
    - src/item_icons/mod.rs
    - tests/fixtures/item-icons/item-icons.pack
    - tests/fixtures/item-icons/item-icons.json
    - tests/fixtures/item-icons/README.md
  modified:
    - Cargo.toml
    - Cargo.lock
    - .gitattributes
    - src/lib.rs
    - src/locations.rs
requirements-completed: [ICON-01, ICON-03]
duration: ~25min
completed: 2026-12-06
---

# Phase 54 Plan 01: Item icon pack format and lazy loader Summary

Pack format (FFIP header, table, JSON index with FNV-1a build id) in a std+serde-only `format.rs`, plus a lazy `ItemIcons` loader that returns `None` with one warning for every corrupt case.

## Commits
- 46cdae1: format, loader, locations, image webp feature, gitattributes
- 5652242: synthetic fixture pack

## Decisions
- Task 1 and Task 2 code landed in one commit: `src/lib.rs` registers the module and the loader in `mod.rs` needs `locations`, so a split would have left a non-compiling commit. The fixture is its own commit.
- `source()` does not trigger the warning path; `lookup`/`rgba`/`base_names`/`take_warning` do.
- Duplicate base names keep the first index entry.
- Cells outside 1..=8 for a base or class make the whole pack unusable.

## Deviations from Plan
None beyond the commit grouping above.

## Verification
`cargo test --locked` green (1960 lib tests, isolation_guard included), `cargo fmt --check` clean. Release build (`cargo build --release --bin ff`) was not run in this plan; only the `image` `webp` feature (pure Rust) was added.

## Known Stubs
None.

## Self-Check: PASSED
Files and commits verified present.

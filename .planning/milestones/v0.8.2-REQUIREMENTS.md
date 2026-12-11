# Requirements: FerrisFilter v0.8.2 New Item Art and Uniques

**Defined:** 2026-12-11
**Core Value:** `generate` turns the config into a correct, deterministic PoE2 loot filter.
**Milestone goal:** ship the item art mined from the 1.0 client (the refreshed icon pack and each
unique's own art in the item picker) as a fast patch.

**Source:** the installed 1.0 client, read by `ff-art items` (`BaseItemTypes`,
`ItemVisualIdentity`, `ArmourTypes`, `ItemClasses`, `UniqueStashLayout`, `Words`).

## v0.8.2 Requirements

### Icon pack (ART)

- [x] **ART-01**: The committed icon pack and index are rebuilt from the 1.0 client: the 1.0
  swords, daggers and traps, `Tower Shields` / `Crest Shields` / `Targes` in place of `Shields`,
  and every `prices-fallback.json` item has art.
- [x] **ART-02**: `ff-art items` also packs each unique's own art from `UniqueStashLayout`
  (alternate art skipped, first row per name), listed under an optional `uniques` list in the
  index after the base icons; an index without the list still loads. Flask and charm art (three
  frames side by side) is stacked into one icon. A run fails on fewer than 100
  uniques or a drop over 10% against the previous index unless `--accept-drop`.
- [x] **ART-03**: The item picker draws an identified Unique's own art (aspect-fit in its base's
  footprint) when the index has its name; an unidentified Unique, or one the index lacks, draws
  its base icon.

### Release Review (REL)

- [x] **REL-01**: Code cleanup with no in-milestone bug mentioned outside `.planning/`; the
  targeted local suites pass (lib icon and picker tests, `picker_corpus`, `item_icons_pack`,
  `ff-art`); CI runs the full suite on the tag.
- [x] **REL-02**: CLAUDE.md and the `ff-art` README describe unique art (no README or screenshot
  changes).
- [x] **REL-03**: `Cargo.toml` reads 0.8.2, `Cargo.lock` is refreshed, and `CHANGELOG.md` has a
  `## [0.8.2]` draft.
- [x] **REL-04**: The author has reviewed and approved the CHANGELOG section.

## Out of Scope

| Feature | Reason |
|---------|--------|
| `config.json` rules naming Shields | Backlog 999.30; generated Targes still skip the gear rules |
| Unique names in the base dictionary or rules | Filters cannot target a unique by name; art only |
| Real fallback tiers for the 1.0 items | Needs league data |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| ART-01 | Phase 61 | Complete |
| ART-02 | Phase 61 | Complete |
| ART-03 | Phase 61 | Complete |
| REL-01 | Phase 62 | Complete |
| REL-02 | Phase 62 | Complete |
| REL-03 | Phase 62 | Complete |
| REL-04 | Phase 62 | Complete |

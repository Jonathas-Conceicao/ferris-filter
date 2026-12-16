# Requirements: FerrisFilter v0.8.3 New Unique Art and Missing Classes

**Defined:** 2026-12-16
**Core Value:** `generate` turns the config into a correct, deterministic PoE2 loot filter.
**Milestone goal:** a fast patch: section arrows that move whole sections, art for unique relics
and unique tablets, and the non-gear PoE2 classes in the overlay's class catalog.

## v0.8.3 Requirements

### Sections (SEC)

- [x] **SEC-01**: A section header's up / down arrows swap the whole section (banner and rules)
  with the user section above / below it, as one pending edit; down then up restores the bytes.
  The first section never moves above the rules outside any section and no section swaps with the
  economy section (the arrow is a padlock saying why).

### Unique art (ART)

- [x] **ART-04**: A base may carry an optional `unique_icon` in the index, drawn for an identified
  unique with no art of its own; `ff-art items` fills it for relics (`RelicUnique<size>` beside
  `RelicBase<size>`; a size with no file keeps the base).
- [x] **ART-05**: `ff-art items` also fills `unique_icon` for precursor tablets: one unique art per
  tablet kind (the kind's only unique art, or its first, `...Unique1`, when it has several; Temple
  has none and keeps the base).

### Classes (CLS)

- [x] **CLS-01**: The overlay class catalog (`config.json`, read by the class picker and the item
  picker's class-group step) adds four groups after the gear groups: **CURRENCY** (Stackable
  Currency, Omen, Augment, Incubators, Coin), **GEMS** (Skill Gems, Support Gems, Uncut Skill
  Gems, Uncut Support Gems, Uncut Spirit Gems), **ENDGAME** (Waystones, Tablet, Map Fragments,
  Pinnacle Keys, Vault Keys, Expedition Logbooks, Trial Coins, Breachstones, Memories) and
  **OTHER** (Relics, Quest Items, Wombgifts). `generate` output is unchanged.
- [x] **CLS-02**: The item picker's gear lines stay gear-only (WEAPONS / ARMOUR), and currency and
  gems keep their `<base>` <-> `<class>` cycle; a picked Relic offers `<base>` -> `Relics` ->
  `OTHER` -> `Any`.

### Release Review (REL)

- [x] **REL-01**: Code cleanup with no in-milestone bug mentioned outside `.planning/`; the
  targeted local suites pass; CI runs the full suite on the tag.
- [x] **REL-02**: CLAUDE.md and the `ff-art` README describe the changes (no README changes).
- [x] **REL-03**: `Cargo.toml` reads 0.8.3, `Cargo.lock` is refreshed, and `CHANGELOG.md` has a
  `## [0.8.3]` draft.
- [x] **REL-04**: The author has reviewed and approved the CHANGELOG section.

## Out of Scope

| Feature | Reason |
|---------|--------|
| Transcendent Arm / Leg, Sanctified Relics | Metadata only, no player item has them |
| One / Two Hand Axes, Claws, Flails | Not in game for players yet |
| Per-name art for unique tablets | No client table maps a unique tablet name to its art |
| Art for Zalatl's Ire and Gatecrasher | Not in the client yet; a later `ff-art items` run picks them up |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| SEC-01 | Phase 63 | Complete |
| ART-04 | Phase 63 | Complete |
| ART-05 | Phase 63 | Complete |
| CLS-01 | Phase 63 | Complete |
| CLS-02 | Phase 63 | Complete |
| REL-01 | Phase 64 | Complete |
| REL-02 | Phase 64 | Complete |
| REL-03 | Phase 64 | Complete |
| REL-04 | Phase 64 | Complete |

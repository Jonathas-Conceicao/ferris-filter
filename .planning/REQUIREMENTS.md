# Requirements: FerrisFilter v0.8.1 New 1.0 Item Classes

**Defined:** 2026-12-10
**Core Value:** `generate` turns the config into a correct, deterministic PoE2 loot filter.
**Milestone goal:** be ready for Path of Exile 2 1.0 (Conquerors of Wraeclast, 2026-12-11) on day
one: the new weapon and shield classes, the 1.0 item changes in the fallback prices, and copyable
name lists in the overlay.

**Source:** GGG's 1.0 Item Filter Information page (saved by the author as
`itemfilter_changes.html`) and the Content Update 1.0.0 patch notes. Class strings are taken from
there verbatim: `One Hand Swords`, `Two Hand Swords`, `Daggers`, `Traps`, `Tower Shields`,
`Crest Shields`, `Targes`. The page lists no new filter conditions or actions.

## v0.8.1 Requirements

### Item classes (CLS)

- [x] **CLS-01
**: The rule editor's class picker lists `One Hand Swords`, `Two Hand Swords`,
  `Daggers` and `Traps` in its WEAPONS group (`config.json` `weaponClasses`, built into `ff.exe`).
- [x] **CLS-02
**: The class picker's ARMOUR group lists `Tower Shields`, `Crest Shields` and
  `Targes` in place of `Shields` (`Bucklers` stays). A rule that still names `Shields` loads
  unchanged and shows it on the line of classes outside the groups.
- [x] **CLS-03**: A copied item of any of the seven new classes opens in the item picker: the Base
  line steps base -> class -> its group (WEAPONS or ARMOUR) -> Any, and Quality and Sockets are
  shown as on other gear. Covered by item-text corpus samples (marked `reconstructed` until
  captured in game) with oracles.
- [x] **CLS-04
**: `sync`'s class mapping turns the RePoE names of the seven classes into the plural
  filter spelling (not the singular the generic fallback would produce).
- [x] **CLS-05
**: `classGroups` (documentation) lists the new classes where the other weapons and
  shields appear. The `config.json` `rules` array is not changed, so `generate` output and
  `tests/fixtures/seed-universal.filter` stay byte-identical (`artifact_guard` passes).

### Fallback prices (FALL)

- [x] **FALL-01
**: Every item the 1.0 notes list as removed is deleted from `prices-fallback.json`
  (no record kept in the file); the commit that removes them lists the items, the date
  (2026-12-11) and the league (1.0 Conquerors of Wraeclast). The fallback pair still loads, and
  the anchor orbs stay first.
- [x] **FALL-02
**: The new 1.0 economy items in categories the fallback already prices (Currency:
  the irons, hides, golds, Crimson Copper / Leather / Silver, Raw Bloodstone, the Bloodvials, Mark
  of Silas; Soul Cores: Soul Core of Vizoma; Pinnacle Keys: Sevira's three Signets) are in
  `prices-fallback.json`, priced at a tier floor where a later entry within a family is assumed
  rarer. No marker in the file; the tiers are revisited once the league shows real rarities.

### Overlay (UI)

- [x] **UI-01**: Names the overlay lists (the entries of a quoted list such as BaseType or mod
  names, and the line of classes outside the groups), in editable and read-only (economy) rules
  alike, are ordinary selectable text: drag to select, Ctrl+C copies. There is
  no copy button, and selecting never edits the rule.

### Release Review (REL)

- [x] **REL-01**: Code cleanup with no in-milestone bug mentioned outside `.planning/`; the full
  test suite passes (`cargo test --locked`).
- [x] **REL-02**: CLAUDE.md updated (class lists, fallback pair notes, selectable lists); no README
  screenshot refresh this milestone (author, 2026-12-10).
- [x] **REL-03**: `Cargo.toml` version 0.8.1, `Cargo.lock` refreshed, and a `## [0.8.1]`
  CHANGELOG draft.
- [x] **REL-04**: The author reviews and approves `README.md` and the CHANGELOG section.

## Future Requirements

- New 1.0 base types in the picker's base dictionary and item icon pack (`ff-art items` against
  the 1.0 client), and corpus samples captured in game.
- Fallback tiers for the new items re-set from real league rarities.
- Whether poe.ninja prices the new crafting materials, Bloodvials and the `Coin` class (`mapping.json`);
  the new Legacy runes and Prospero's Coin in the fallback once their category is known.
- Review of the quality hard cap rising to 50% (previously 40%) against the quality rules and
  sliders (author review before any change).
- Drop obsolete author-only files and paths from the repo (999.30).

## Out of Scope

- Changing the `config.json` `rules` array (the author's own `universal.filter`): the tool does
  not read it; personal configs carry the socket patterns.
- Rewriting users' existing `Shields` rules: the overlay keeps every filter as written.
- New filter grammar: the 1.0 page lists none.

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| CLS-01 | Phase 57 | Complete |
| CLS-02 | Phase 57 | Complete |
| CLS-03 | Phase 57 | Complete (human UAT pending) |
| CLS-04 | Phase 57 | Complete |
| CLS-05 | Phase 57 | Complete |
| FALL-01 | Phase 58 | Complete |
| FALL-02 | Phase 58 | Complete |
| UI-01 | Phase 59 | Complete (human UAT pending) |
| REL-01 | Phase 60 | Complete |
| REL-02 | Phase 60 | Complete |
| REL-03 | Phase 60 | Complete |
| REL-04 | Phase 60 | Complete |

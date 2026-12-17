# Requirements: FerrisFilter v0.8.4 1.0.0c Renames

**Defined:** 2026-12-16
**Core Value:** `generate` turns the config into a correct, deterministic PoE2 loot filter.
**Milestone goal:** a fast patch for the PoE2 1.0.0c renames (Crimson Copper / Leather / Silver
became Sanguar Resin / Thread / Oil), plus Wombgifts moved to the ENDGAME class group.

**Source:** the 1.0.0c patch notes, and the installed client (updated 2026-12-16), read by
`ff-art items`.

## v0.8.4 Requirements

### Renames (REN)

- [x] **REN-01**: `prices-fallback.json` names the three items by their 1.0.0c names: Crimson
  Copper -> **Sanguar Resin**, Crimson Leather -> **Sanguar Thread**, Crimson Silver -> **Sanguar
  Oil** (`name` and `baseType`), each keeping its tier and price; no old name is left in shipped
  data (`prices-fallback.json`, `mapping.json`, `config.json`, test fixtures other than the
  third-party parser samples).
- [x] **REN-02**: The icon pack is rebuilt from the 1.0.0c client with `ff-art items`: the three
  Sanguar bases are in the index (so a pick of one finds its art and class), the Crimson names are
  gone, and any other change the client brings (new or renamed bases, new unique art) is reported
  in the phase summary.

### Classes (CLS)

- [x] **CLS-03**: Wombgifts sit in the **ENDGAME** class group right after Breachstones (OTHER is
  Relics and Quest Items); a picked relic's OTHER step is `Class == "Relics" "Quest Items"`.
  `generate` output is unchanged.

### Release Review (REL)

- [x] **REL-01**: Code cleanup with no in-milestone bug mentioned outside `.planning/`; the
  targeted local suites pass; CI runs the full suite on the tag.
- [x] **REL-02**: CLAUDE.md and the `ff-art` README describe the changes, if any (no README
  changes).
- [x] **REL-03**: `Cargo.toml` reads 0.8.4, `Cargo.lock` is refreshed, and `CHANGELOG.md` has a
  `## [0.8.4]` draft.
- [x] **REL-04**: The author has reviewed and approved the CHANGELOG section and checked the
  build.
- [x] **REL-05**: The author has explicitly asked for the release; only then is the milestone
  squash-merged to `main`, tagged `v0.8.4` and pushed (`main` and the tag only).

## Out of Scope

| Feature | Reason |
|---------|--------|
| Rewriting old names in a user's filter | A user's rules are theirs; an old name just stops matching in game |
| Aliases from old to new names in the picker | The game copies the new name; nothing reads the old one |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| REN-01 | Phase 65 | Complete |
| REN-02 | Phase 65 | Complete |
| CLS-03 | Phase 65 | Complete |
| REL-01 | Phase 66 | Complete |
| REL-02 | Phase 66 | Complete |
| REL-03 | Phase 66 | Complete |
| REL-04 | Phase 66 | Complete |
| REL-05 | Phase 66 | Complete |

**Coverage:** 8 requirements, 8 mapped, 0 unmapped.

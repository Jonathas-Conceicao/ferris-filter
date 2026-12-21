# Requirements: FerrisFilter v0.9.2 Pinnacle Key Classes

**Defined:** 2026-12-21
**Core Value:** `generate` turns the config into a correct, deterministic PoE2 loot filter.
**Milestone goal:** Every economy item carries the class of its tradeable row in the game data,
never the class of a quest copy, so the Pinnacle Keys rules match in game.

**Source:** the game's own `BaseItemTypes` / `ItemClasses` tables (read by `ff-art items` from
the install). Several names have a tradeable row and a quest copy (`Metadata/Items/QuestItems/`,
`Metadata/Items/Quest/`) or a retired `_OLD` row with no class name; the icon index kept the
first row per name, so Sevira's Signets got `Quest Items` and the Crisis / Calamity Fragments no
class. The author's in-game copy reads `Item Class: Pinnacle Keys` for the Signets. Quest items
are not tradeable and never belong in the economy section.

**Mode:** auto-release. The CHANGELOG draft comes first; the author's approval of it is the
release go. No README changes. Nothing reaches `main` before the release.

## v0.9.2 Requirements

### Classes (KEY)

- [x] **KEY-01**: `ff-art items` picks, for a name with several `BaseItemTypes` rows, the first
  row with art that is not a quest copy (`Id` under `Metadata/Items/QuestItems/` or
  `Metadata/Items/Quest/`) and has a named class, falling back to the old first-row rule; the
  base keeps its position in the index.
- [x] **KEY-02**: The icon index is rebuilt from the install: Sevira's First / Second / Third
  Signet and the Ancient / Faded / Weathered Crisis and Primary / Secondary / Tertiary Calamity
  Fragments read `Pinnacle Keys`; every other change is reviewed.
- [x] **KEY-03**: `prices-fallback.json` agrees with the class sync writes (Signets `Pinnacle
  Keys`). Inscribed Ultimatum is `Inscribed Ultimatum` (the author's in-game copy, 2026-12-21),
  set by a `classOverrides` entry because the index keeps its `Misc Map Items` row; v0.9.1 had
  changed it to `Misc Map Items` unverified.
- [x] **KEY-04**: A guard test fails if any priced item (fallback or `classOverrides`) has the
  class `Quest Items`.

### Release Review (REL)

- [x] **REL-01**: Cleanup; no in-milestone bug named outside `.planning/`; targeted suites pass.
- [x] **REL-02**: `Cargo.toml` 0.9.2, `Cargo.lock` refreshed, `## [0.9.2]` CHANGELOG draft
  written first for the author's approval; no README changes.
- [x] **REL-03**: With the approval as the release go, squash-merge to `main`, tag `v0.9.2`, push
  `main` and the tag only.

## Out of Scope

| Feature | Reason |
|---------|--------|
| Expedition Logbook class | Unchanged since before v0.9.1; no in-game copy yet |
| README changes | Author's call for this milestone |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| REL-02 | 74 | Complete |
| KEY-01, KEY-02, KEY-03, KEY-04 | 75 | Complete |
| REL-01, REL-03 | 76 | Complete |

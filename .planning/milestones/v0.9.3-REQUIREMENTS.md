# Requirements: FerrisFilter v0.9.3 1.0.1 Icons

**Defined:** 2026-12-23
**Core Value:** `generate` turns the config into a correct, deterministic PoE2 loot filter.
**Milestone goal:** The items and gems Path of Exile 2 1.0.1 adds draw their own art in `ff`.

**Source:** GGG's 1.0.1 patch notes (saved by the author, 2026-12-23) for the names; the 1.0.1
client for art, classes and footprints. The index before this milestone is build
`f3d9bd008fc5ebfd` (1.0.0c) and holds none of the ten names.

| Kind | Names |
|------|-------|
| Support gems | Toxic Residue, Scattered Fragments |
| Uniques | Goldshaper (mace), Gatecrasher (crossbow), Zalatl's Ire (talisman) |
| Idol | Bat Idol |
| Amulets | Enriched Crimson Amulet, Enriched Bloodstone Amulet |
| Essences | Essence of the Sanguar, Bloodbound Essence |

**Mode:** auto-release. The CHANGELOG draft comes first; the author's approval of it is the
release go. Stop and ask if the client differs from this plan: a named item missing or without
art, a base or unique lost, an unexplained class change, or code changes needed. No README changes.

## v0.9.3 Requirements

### Item art (ART)

- [x] **ART-01**: `ff-art items` reads the 1.0.1 client and finds all ten names above (Goldshaper has no
  `UniqueStashLayout` row in 1.0.1, so `ff-art` lists it by hand).
- [x] **ART-02**: The rebuilt pack and index give each of the ten its own art and its game class;
  the uniques are listed under `uniques`.
- [x] **ART-03**: Every other index difference against 1.0.0c is reviewed.
- [x] **ART-04**: `prices-fallback.json` lists Bat Idol with the other Idols (`Augment`, 20
  exalt, the tier of 16 of the 18 idols already there), agreeing with the index's class.

### Renamed base (REN)

- [x] **REN-01**: `Runemastered Torment Jacket` (Zerphi's Serape), renamed `Runemastered Reckoner
  Jacket` in 1.0.1, is always written under its new name in the economy section, whatever
  `prices.json` holds. Added by the author 2026-12-23; the new name loads in game (author-tested).

### Release Review (REL)

- [x] **REL-01**: Cleanup; no in-milestone bug named outside `.planning/`; targeted suites pass.
- [x] **REL-02**: `Cargo.toml` 0.9.3, `Cargo.lock` refreshed, `## [0.9.3]` CHANGELOG draft
  written first for the author's approval; no README changes.
- [x] **REL-03**: With the approval as the release go, squash-merge to `main`, tag `v0.9.3`, push
  `main` and the tag only.

## Out of Scope

| Feature | Reason |
|---------|--------|
| New essences in the fallback prices | The fallback lists no essences at all |
| Runeforged / Verisium versions of existing uniques | Same names, no new items |
| README changes | Patch release |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| REL-02 | 77 | Complete |
| ART-01, ART-02, ART-03, ART-04 | 78 | Complete |
| REN-01 | 78 | Complete |
| REL-01, REL-03 | 79 | Complete |

---
phase: 57-1-0-item-classes
verified: 2026-12-11T00:00:00Z
status: human_needed
score: 5/5 must-haves verified (SC3 verified on reconstructed samples only; real-client confirmation pending)
overrides_applied: 0
gaps: []
deferred:
  - truth: "Built-in item-icons index files 1.0 shield bases (Targe / Tower Shield / Crest Shield) under `Shields`, so real picks of an existing base lose the base step (class matching only)"
    addressed_in: "client-mined follow-up patch (CONTEXT: deferred 'new 1.0 base types in the picker's base dictionary / icon pack')"
    evidence: "57-REVIEW-FIX.md WR-01 (skipped); alias and hand-editing of assets/poe2/items/item-icons.json are forbidden by locked decisions"
human_verification:
  - test: "In game (1.0 client), Ctrl+C one real item of each of the seven classes (One Hand Sword, Two Hand Sword, Dagger, Trap, Tower Shield, Crest Shield, Targe) and pick it"
    expected: "Item picker opens; Base line steps base, class, WEAPONS/ARMOUR, Any; Quality and Sockets lines appear as on other gear. Check specifically a magic shield (base may be missing, see WR-01)."
    why_human: "Corpus samples are reconstructed; WR-01 means real shield picks may differ from the synthetic-dictionary test."
  - test: "Confirm the RePoE class names for the seven classes (OneHandSword, TwoHandSword, Dagger, Trap, TowerShield, CrestShield, Targe) against client data / a real `sync metadata` run"
    expected: "Each maps to the plural filter spelling"
    why_human: "Names are guesses recorded in 57-01-SUMMARY; cannot be verified offline."
---

# Phase 57: 1.0 Item Classes Verification Report

**Phase Goal:** The overlay knows the 1.0 weapon and shield classes, so rules and picked items can use them.
**Status:** human_needed (no code gaps; one honest deferral and in-game checks)
**Re-verification:** No

## Observable Truths

| # | Truth (ROADMAP SC) | Status | Evidence |
|---|---|---|---|
| 1 | Class picker WEAPONS lists One Hand Swords, Two Hand Swords, Daggers, Traps | VERIFIED | `config.json` `weaponClasses` (lines 14-18) holds all four in the decided order; catalog built from it; test `one_point_oh_classes_are_in_the_catalog` in `src/overlay/classes.rs` |
| 2 | ARMOUR lists Tower Shields, Crest Shields, Targes instead of Shields; a rule naming Shields loads unchanged and shows on the outside-groups line | VERIFIED | `armourClasses` = Body Armours, Helmets, Gloves, Boots, Tower Shields, Crest Shields, Targes, Bucklers; `Shields` absent from every group; test `pre_1_0_shields_class_loads_unchanged_and_is_listed_outside_the_groups` (body.rs) asserts byte-identical load and `unknown_classes == ["Shields"]`; no alias or migration code added (src diff limited to tests plus mapping table) |
| 3 | Copying any of the seven classes opens the picker: Base steps base, class, group, Any; Quality and Sockets shown | VERIFIED on reconstructed samples (see WR-01 below) | Seven CRLF samples with oracles, `one_point_oh_classes_ladder_and_gear_lines` in `tests/picker_pipeline.rs` asserts ladder `[base, class, WEAPONS/ARMOUR, Any]` plus Quality/Sockets lines. Picker group/sockets logic reads the catalog, so no picker code change was needed |
| 4 | `sync` writes the plural spelling for the seven classes | VERIFIED | `src/sync/mapping.rs` lines 162-170 override table; `Shield -> Shields` row removed; test `normalize_1_0_classes` |
| 5 | `generate` output and seed-universal.filter unchanged | VERIFIED | `git diff main` shows no change to `tests/fixtures/seed-universal.filter` or `seed-styles.json`; config.json diff has 2 hunks, both inside lines 14-36 (rules array untouched). Orchestrator's full `cargo test --locked` (artifact_guard included) is reported green; I did not re-run it |

**Score:** 5/5

## Requirements Coverage

| Req | Plans | Status | Evidence |
|---|---|---|---|
| CLS-01 | 57-01 | SATISFIED | SC1 |
| CLS-02 | 57-01 | SATISFIED | SC2 |
| CLS-03 | 57-02 | SATISFIED on reconstructed corpus; needs in-game capture (REQUIREMENTS.md box still unchecked, consistent with that) | SC3 |
| CLS-04 | 57-01 | SATISFIED (RePoE names unconfirmed) | SC4 |
| CLS-05 | 57-01 | SATISFIED | SC5 |

No orphaned requirements: all five IDs appear in plan frontmatter. REQUIREMENTS.md traceability table still says "Pending" for all five; the orchestrator should update it.

## WR-01 (deferred) and effect on SC3

The embedded `item-icons.json` still lists the 1.0 shield bases under class `Shields`. For real item text the parser's class-fit check then drops the dictionary hit: magic shields lose their base (class-only), normal/rare shields get no base info. The picker tests hide this because they use a synthetic dictionary with the new classes. Effect: for real shield picks of a base already in the icon index, the Base ladder may start at the class step rather than base. The picker still opens, the class -> group -> Any steps, Quality and Sockets work. This is a degradation of the base step for shields only, not a failure of the phase goal (rules and classes), and the fix (regenerate the icon index from the client) is explicitly deferred and barred from hand-editing by the author's decisions. Not marked as a gap; recorded as deferred and as a human check.

## Anti-Patterns

None found in changed files (src changes are tests plus a mapping table; no TBD/FIXME introduced observed in the diff scope). Clippy was not run by the executor.

## Human Verification Required

1. Real Ctrl+C captures of the seven classes in the 1.0 client (especially a magic shield) and picking them. Expected: ladder base, class, group, Any; Quality and Sockets shown.
2. Confirm RePoE class names against client data or a real `sync metadata` run.

## Gaps Summary

No blocking gaps. Config, catalog, sync mapping and fixtures match the roadmap contract. Remaining items are in-game confirmation and the deferred icon-index regeneration.

_Verified: 2026-12-11_
_Verifier: Claude (gsd-verifier)_

---
phase: 57-1-0-item-classes
reviewed: 2026-12-11T00:00:00Z
depth: standard
files_reviewed: 7
files_reviewed_list:
  - config.json
  - src/overlay/body.rs
  - src/overlay/classes.rs
  - src/sync/mapping.rs
  - tests/item_corpus.rs
  - tests/picker_common/mod.rs
  - tests/picker_pipeline.rs
findings:
  critical: 0
  warning: 0
  info: 3
  total: 3
status: clean
---

# Phase 57: Code Review Report (re-review after fix iteration 1)

**Reviewed:** 2026-12-11
**Depth:** standard
**Files Reviewed:** 7
**Status:** clean

## Summary

This re-review covers `git diff 66005b8` for the seven files in scope, including fix commit
c721187.

- **`config.json`:** `weaponClasses` and `armourClasses` match the order locked in
  57-CONTEXT.md. `Shields` is gone from `armourClasses`, `classGroups.allArmour` and
  `classGroups.allGear`. The `rules` array is untouched (it still names `Shields` at lines 62,
  71, 89, 149, 170 and 182, as decided), so `generate` output and `artifact_guard` are not
  affected. `build.weapons` / `build.armour` never named `Shields`.
- **`src/overlay/classes.rs`:** this file still holds no class literals outside its tests.
  `contains` matches exact strings, so `assert!(!cat.contains("Shields"))` cannot be satisfied
  by accident through `Tower Shields` or `Crest Shields`.
- **`src/overlay/body.rs`:** the new test pins the "no compatibility" decision. A filter naming
  `Shields` round-trips byte for byte, and `Shields` is listed on the leftover-classes line.
- **`src/sync/mapping.rs`:** the seven overrides are in place. The `Shield` → `Shields`
  override is dropped. The test now checks the intent (`assert_ne!(normalize_item_class("Shield"), "Shields")`),
  which closes the previous WR-02. Nothing in `src/picker/` hard-codes a shield class name.
- **Tests:** the corpus coverage check, the seed dictionary and the new ladder test follow the
  1.0 names. All seven samples are present with oracles and `reconstructed` README lines.

No Critical or Warning findings remain. The three Info items from the previous review are
still open and are listed again below. None of them affects correctness.

## Deferred

### WR-01 (previous review): the embedded item-icons index files 1.0 shield bases under `Shields`

This was accepted as a deferral by orchestrator decision under the locked CONTEXT. The CONTEXT
rules out a `Shields` alias and any picker logic change, and the generated index must not be
edited by hand. The fix comes with the client-mined follow-up patch, which regenerates
`assets/poe2/items/item-icons.json` with 1.0 classes.

Until then, real 1.0 shield picks drop the dictionary hit in `src/picker/parse.rs`:
- a magic shield falls back to ClassOnly;
- a normal or rare shield gets no base info.

The synthetic `corpus_dictionary()` hides this in the tests. When that patch lands, add a test
on `EMBEDDED_INDEX` and a magic-targe sample.

## Info

### IN-01: The CLS-04 overrides only affect the `sync metadata` drift warning

**File:** `src/sync/mapping.rs:160-170`
**Issue:** `normalize_item_class` has one production caller, the drift check in
`src/sync/metadata.rs`. That check warns and passes rows through unchanged, so the new
overrides change no prices and no filter output. The RePoE names are also guesses. The comment
at lines 160-161 says so, as CONTEXT requires.
**Fix:** None required. Don't describe CLS-04 as changing `sync` results.

### IN-02: The Targes sample keeps the stale file name `normal-shield`

**File:** `tests/picker_pipeline.rs:488`, `tests/fixtures/item-text/normal-shield.txt`, `tests/fixtures/item-text/README.md:60`
**Issue:** The sample is now `Item Class: Targes` / `Hardwood Targe`, but its name still points
to the removed `Shields` class. The README row has to explain this in brackets.
**Fix:** Rename the sample to `normal-targe.txt` / `.expected.json`, then update the README row
and the test tuple.

### IN-03: The Quality and Sockets checks are weak for zero-valued samples

**File:** `tests/picker_pipeline.rs:505-518`
**Issue:** When the oracle value is 0 (dagger, trap, tower shield, crest shield, targe), the
loop only checks that the chip exists. It never checks that the line starts at `Any`. An
always-on line that started on with a wrong value would still pass.
**Fix:** Add `else { assert!(!chip.is_on(), "{stem}: {id:?} starts at Any"); }`.

---

_Reviewed: 2026-12-11_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_

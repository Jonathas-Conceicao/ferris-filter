---
phase: 60-release-review
reviewed: 2026-12-11T00:00:00Z
depth: standard
files_reviewed: 5
files_reviewed_list:
  - src/overlay/widgets.rs
  - CLAUDE.md
  - Cargo.toml
  - Cargo.lock
  - CHANGELOG.md
findings:
  critical: 0
  warning: 0
  info: 1
  total: 1
status: issues_found
---

# Phase 60: Code Review Report

**Reviewed:** 2026-12-11
**Depth:** standard
**Files Reviewed:** 5
**Status:** issues_found (one info item, nothing blocking)

## Summary

Verified against code and data:

- CHANGELOG `## [0.8.1] - 2026-12-11` section is byte-identical to the approved text in 60-CONTEXT.md. `[Unreleased]` now compares `v0.8.1...HEAD`, and a `[0.8.1]` release-tag link is added in the same style as the others. `[Unreleased]` stays empty above it.
- Version: Cargo.toml `0.8.1`; Cargo.lock `ferrisfilter` `0.8.1` (only that package changed).
- CLAUDE.md Shields claim is true: `config.json` `weaponClasses` / `armourClasses` / `classGroups` carry Tower Shields, Crest Shields, Targes, Daggers, Traps, One/Two Hand Swords and no `Shields`. `src/overlay/classes.rs:140` asserts `!cat.contains("Shields")`, and `src/overlay/body.rs:4380-4381` shows `unknown_classes` returns `["Shields"]` for a rule naming it (the leftover classes line). The substring statement (Targes does not contain "Shields") is correct.
- CLAUDE.md fallback-pair sentence is true: `prices-fallback.json` has the 1.0 additions (Sevira's First/Second/Third Signet, Soul Core of Vizoma, Mark of Silas) and contains no "Chaotic" omen entries.
- The only src/ change in this phase is the `widgets.rs` comment, which drops "(phase 59)". Added lines in `src/` and `tests/` since the merge-base with main contain no UAT / WR- / CR- / IN- / BL- ids or "phase NN" references. CHANGELOG, README and CLAUDE.md mention no in-milestone bugs.

## Info

### IN-01: `config.json` generate rules still name the removed `Shields` class

**File:** `config.json:62,71,89,149,170,182`
**Issue:** The class catalogs were updated, but the inline `rules[].when.class` lists still say `"Shields"`. For `generate` the bare match is a substring match, so Tower and Crest Shields are still caught, but `Targes` are not (CHANGELOG and CLAUDE.md state this for user rules, and it applies equally to the shipped policy). Generated `universal.filter` treats Targes as an unmatched class and falls through to game defaults. Not a regression of this phase and the byte-for-byte seed fixture depends on it, so it is only a note for a later milestone.
**Fix:** In a later milestone replace `"Shields"` with `"Tower Shields", "Crest Shields", "Targes"` in those rules and regenerate the `seed-universal.filter` fixture deliberately.

---

_Reviewed: 2026-12-11_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_

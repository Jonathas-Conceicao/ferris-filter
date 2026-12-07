---
phase: 54-item-icon-pack-pipeline-and-shipping
verified: 2026-12-06T21:00:00Z
status: passed
score: 3/3 must-haves verified
human_verification:
  - test: "Contact sheet quality: open .planning/phases/54-item-icon-pack-pipeline-and-shipping/54-contact-sheet.png"
    expected: "Icons crisp, no dark halos; q85 artefacts acceptable"
    why_human: "Visual judgement"
  - test: "Fallback look and side-by-side size: open .planning/phases/54-item-icon-pack-pipeline-and-shipping/54-icon-gallery.png"
    expected: "Fallback frame with ? reads as no picture; fallback and real icon same size for the same footprint"
    why_human: "Visual judgement"
  - test: "Notice wording and GGG redistribution decision (assets/poe2/items/ITEM-ICONS-NOTICE.txt)"
    expected: "Author comfortable shipping the pack"
    why_human: "Legal / author decision"
---

# Phase 54: Item Icon Pack Pipeline and Shipping Verification Report

**Phase Goal:** Item icons from the author's install ship with releases and load lazily, with a safe fallback.
**Status:** human_needed (all automated checks pass; visual and legal items deferred, listed in 54-HUMAN-UAT.md)
**Author UAT:** the author's UAT (54-HUMAN-UAT.md) passed on 2026-12-07.
**Re-verification:** No

## Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | `cargo ff-art items` yields a deterministic pack + JSON index (base to icon, class, defence types, footprint) and fails on a sharp count drop | VERIFIED | `tools/ff-art/src/items.rs` has floors (`MIN_BASES` 3000, `MIN_ICONS` 1500), a previous-index drop rule with `--accept-drop`, a unit test `counts_drop_rule_and_floors`, and temp-file-then-rename writes so a failure writes nothing. Committed index has `format`, `build_id`, 2670 icons, `classes` (name, cells), and `bases` entries with `name`, `id`, `icon`, `class`, `cells` and a `def` field (1145 bases carry defence bits). Determinism was not re-run against the game, as instructed; evidence is in 54-02-SUMMARY.md. |
| 2 | Pack, index and GGG notice are committed under `assets/poe2/` and the installer and zip place them beside `ff.exe`; release checks fail when any is missing | VERIFIED | `git ls-files` shows `assets/poe2/items/{item-icons.pack (10.9 MB), item-icons.json, ITEM-ICONS-NOTICE.txt}`; the notice states the art belongs to Grinding Gear Games. `installer/ferrisfilter.iss` lines 71-73 install all three to `{app}`. `installer/package.sh` runs `verify-icons.sh` first, copies the three files into the stage, packs them in the zip, and fails if the zip listing lacks any. `.github/workflows/release.yml` runs `verify-icons.sh assets/poe2/items`. `verify-icons.sh` checks the three files, pack magic and format, `build_id` match with the index, and index format 1; `verify-icons.test.sh` covers the failure cases. |
| 3 | `ff` shows an item's icon from beside the exe (or `FF_ITEM_ICONS`); a missing or corrupt pack or an unknown base shows a fallback and everything else works | VERIFIED | `src/locations.rs` defines `ITEM_ICONS_ENV = "FF_ITEM_ICONS"` and resolves dirs from env, the exe dir, then the repo. `src/item_icons/mod.rs` loads lazily (`OnceLock<Result<..>>`); a missing or damaged pack or an unknown base returns `None` with at most one warning. `src/skin/item_icon.rs` paints the real icon or `paint_item_fallback`. `tests/item_icons_pack.rs` checks the committed pack against its index. The orchestrator reports all tests green. |

**Score:** 3/3

### Requirements Coverage

| Requirement | Source Plan | Status | Evidence |
|-------------|-------------|--------|----------|
| ICON-01 | 54-01, 54-02 | SATISFIED | See truth 1 |
| ICON-02 | 54-02, 54-03 | SATISFIED | See truth 2 |
| ICON-03 | 54-01, 54-04 | SATISFIED | See truth 3 |

No orphaned requirements: REQUIREMENTS.md maps only ICON-01..03 to Phase 54, and all are claimed by plans.

### Anti-Patterns

No TBD/FIXME/XXX markers in the phase's source, tool or installer files.

### Notes

- The icon painter is wired only into the debug `--icon-gallery` screenshot panel. This is within the phase scope, since the picker that consumes it is Phase 55. It is informational, not a gap.
- The ROADMAP checklist and the CLAUDE.md rows were not audited for wording beyond existence.

### Human Verification Required

1. **Contact sheet quality** (`.planning/phases/54-item-icon-pack-pipeline-and-shipping/54-contact-sheet.png`): crisp icons, no dark halos.
2. **Fallback look and side by side** (`.planning/phases/54-item-icon-pack-pipeline-and-shipping/54-icon-gallery.png`): `?` frame fits the skin; same size as the real icon for the same footprint.
3. **Notice wording and GGG redistribution** (`assets/poe2/items/ITEM-ICONS-NOTICE.txt`): author decision.

### Gaps Summary

None.

_Verifier: Claude (gsd-verifier)_

---
phase: 56-release-review
verified: 2026-12-07T12:00:00Z
status: passed
score: 3/4 must-haves verified (REL-04 awaits the author)
overrides_applied: 0
human_verification:
  - test: "Read README.md: Item Picker section, screenshot table incl. docs/screenshots/item-picker.png, Credits (GGG item icons, Exiled Exchange 2 MIT)"
    expected: "Author approves README.md as it ships with v0.8.0"
    why_human: "REL-04 is the author's own review; prose is rewritten by hand"
  - test: "Read CHANGELOG.md ## [0.8.0] - 2026-12-07 (summary, Added, Changed); confirm the date"
    expected: "Author approves the section as the v0.8.0 release notes; re-date at tag time if needed"
    why_human: "REL-04 is the author's own review"
  - test: "Optional: glance at rules.png, rule-style.png, rule-editing.png, config-style.png"
    expected: "They still match the README text beside them"
    why_human: "Visual check"
---

# Phase 56: Release Review Verification Report

**Phase Goal:** Release Review for v0.8.0 (cleanup, docs/screenshots, version 0.8.0, CHANGELOG
draft, then the author's review).
**Verified:** 2026-12-07
**Status:** human_needed
**Author UAT:** the author's UAT (56-HUMAN-UAT.md) passed on 2026-12-07.
**Re-verification:** No (initial)

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | REL-01: no review/UAT/phase ids or in-milestone bug mentions on lines added since v0.7.2 (code comments, test names, CLAUDE.md, README); `hotkey_retry_possible` gone | VERIFIED (1 warning) | `git diff v0.7.2 -U0` over src/tests/tools/installer/.github/docs grepped for `WR-/CR-/IN-/UAT-NN`, `Phase 5x`, `5x-0y`, `5x-CONTEXT/RESEARCH/UI-SPEC/SPIKE`, test-fn names with review/plan ids, bug narration ("fixed", "no longer", "used to", "regression"): only pre-v0.7.2 text and current-behaviour wording. `grep -rn hotkey_retry_possible src tests tools` empty. Older WR/CR ids in compile.rs / emitter.rs / filter/disabled.rs predate v0.7.2 (out of scope by plan decision). Warning: `tests/fixtures/item-text/README.md:119` still says "see 51-SPIKE.md" (a planning-doc reference added this milestone, pointing to a file outside the shipped tree). |
| 2 | REL-02: screenshots refreshed incl. item-picker.png; CLAUDE.md accurate on picker topics; README Item Picker + credits; MIT text in fixture README | VERIFIED | `docs/screenshots/` has the new `item-picker.png` plus re-taken rules / rule-style / rule-editing / config-style (commit bf07655). CLAUDE.md: `pick_hotkey` (ff-settings row), pick chord paragraph (default `Ctrl+Shift+F`, inventory / stash / item tooltips, ground labels untested), `src/picker` row naming `picker_view.rs`, `assets/poe2/items/` row (pack beside ff.exe, `FF_ITEM_ICONS`, debug repo fallback), `installer/` row (three icon files, `verify-icons.sh`), ff-art `items` subcommand, screenshot flags `--pick-item/--pick-stage/--pick-style/--pick-name/--pick-error/--icon-gallery/--pick-hotkey/--capture-pick-hotkey` all present in `src` parser. Claims cross-checked: `ferrisfilter.iss:71-73`, `package.sh:58-68`, `locations.rs:155` (`FF_ITEM_ICONS`), `hotkey.rs` default `Ctrl+Shift+F`. No form-feed bytes left. README `## Item Picker` (l.71) and Credits bullets for GGG item icons and Exiled Exchange 2 (MIT, Copyright (c) 2020 Alexander Drozdov); no added README prose line over 70 chars (only the `<img>` tag; line 140 at 71 chars predates the milestone). Fixture README carries the full MIT notice (l.137-151). |
| 3 | REL-03: Cargo.toml 0.8.0, Cargo.lock in step, CHANGELOG `## [0.8.0] - 2026-12-07` at <=70 chars passing release-check | VERIFIED | `Cargo.toml:3 version = "0.8.0"`; `Cargo.lock` ferrisfilter 0.8.0; `cargo metadata --locked --offline` exit 0. Section extracted to a notes file: 0 lines over 70 chars; `bash installer/release-check.sh v0.8.0 <notes>` printed `version=0.8.0 prerelease=false`, exit 0. Link refs `[Unreleased]` -> `v0.8.0...HEAD`, `[0.8.0]` tag link present. No Fixed / Removed headings (no in-milestone bug mentioned). |
| 4 | REL-04: author reviews and approves README.md and the CHANGELOG section | HUMAN NEEDED | Intentionally pending; recorded in 56-HUMAN-UAT.md (status pending). |

**Score:** 3/3 automatable truths verified; REL-04 awaits the author.

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Formatting | `cargo fmt --check` (CARGO_TARGET_DIR=$TEMP/ff-target-56) | exit 0 | PASS |
| Lockfile in step | `cargo metadata --locked --offline` | exit 0 | PASS |
| Release notes gate | `bash installer/release-check.sh v0.8.0 <notes>` | version=0.8.0, prerelease=false | PASS |
| Test suite | not rerun (2294 passed recorded in 56-01 / 56-03) | - | SKIP |

### Requirements Coverage

| Requirement | Plan | Status |
|-------------|------|--------|
| REL-01 | 56-01, 56-02 | SATISFIED (one warning below) |
| REL-02 | 56-02 | SATISFIED |
| REL-03 | 56-03 | SATISFIED |
| REL-04 | 56-03 (HUMAN-UAT) | NEEDS HUMAN |

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| tests/fixtures/item-text/README.md | 119 | "see 51-SPIKE.md" (planning-doc id outside `.planning/`) | Warning | Dangling reference for readers of the repo; suggest "(it is unknown whether Ctrl+C works on one)" without the reference. Not a review/UAT id or bug mention, so not blocking. |

No TBD / FIXME / XXX debt markers on added lines (the one `XXXX` is test data in a shell check).

### Human Verification Required

1. **README.md (REL-04)** — read Item Picker, the screenshot table and Credits; approve or rewrite.
2. **CHANGELOG.md `## [0.8.0] - 2026-12-07` (REL-04)** — approve or rewrite; confirm the date.
3. **Re-taken screenshots (optional)** — rules.png, rule-style.png, rule-editing.png, config-style.png.

### Gaps Summary

No blocking gaps. One warning: the fixture README's "51-SPIKE.md" reference escaped the 56-01 /
56-02 id sweep. The phase closes on the author's REL-04 approval.

---

_Verified: 2026-12-07_
_Verifier: Claude (gsd-verifier)_

---
phase: 56-release-review
plan: 03
subsystem: release
tags: [release-review, version, changelog, REL-03, REL-04]
requires: [56-01, 56-02]
provides: [version 0.8.0, CHANGELOG 0.8.0 draft, REL-04 pending human item]
affects: [Cargo.toml, Cargo.lock, CHANGELOG.md]
tech-stack:
  added: []
  patterns: []
key-files:
  created:
    - .planning/phases/56-release-review/56-HUMAN-UAT.md
  modified:
    - Cargo.toml
    - Cargo.lock
    - CHANGELOG.md
decisions:
  - "CHANGELOG heading dated 2026-12-07 (orchestrator override of the plan's 2026-12-06)"
  - "No Fixed heading: every fix commit since v0.7.2 fixes code added in this milestone"
  - "No Removed heading: nothing user-visible was removed"
metrics:
  duration: ~25min
  completed: 2026-12-07
---

# Phase 56 Plan 03: Version 0.8.0 and CHANGELOG draft Summary

Root crate at 0.8.0 (lockfile changed by that one line), a `## [0.8.0] - 2026-12-07`
CHANGELOG draft (summary, Added, Changed) that passes `release-check.sh v0.8.0`, and the
author's README / CHANGELOG review (REL-04) recorded as the phase's pending human item.

## Task 1: Version

- `Cargo.toml` `version = "0.8.0"`; `tools/ff-art` stays 0.1.0.
- `cargo update -p ferrisfilter --offline`: Cargo.lock diff is the single ferrisfilter
  `version` line (0.7.2 -> 0.8.0); no other package moved.
- `cargo build --locked` passes.

## Task 2: CHANGELOG [0.8.0]

- Summary line: **Item Picker**.
- Added (4 bullets): the item picker (where it works, `Ctrl+Shift+F`, chips, click / right-click,
  style), the pending `Picked: <base>` rule with Confirm / Cancel and clipboard restore, the
  Config Overlay **Pick item** row with Reset restoring both hotkeys, the item icons shipped
  beside `ff.exe` in the installer and zip.
- Changed (1 bullet): the tray tooltip names both hotkeys (`hotkey.rs` `tooltip()`).
- Removed / Fixed omitted. Ground-label picking is not claimed (untested).
- Every claim checked against CLAUDE.md, `config_view.rs` (`"Pick item"` row label),
  `picker_view.rs` (`secondary_clicked` = tighten), `installer/ferrisfilter.iss` /
  `package.sh` (the three icon files).
- Link refs: `[Unreleased]` compares `v0.8.0...HEAD`; `[0.8.0]` release tag link added above
  `[0.7.2]`.
- Section lines all <= 70 chars; id grep returns 0.

### Fix candidates excluded

All 51 `fix(...)` commits in `v0.7.2..HEAD` are review fixes of phases 51-55 code (spike,
parser / session, pick chord, icon pack, picker window). The two that touch older files were
checked against v0.7.2:

- `75e9b7e` (adopt every chord key Apply wrote) and `4a6ac2d` (register the pick chord once
  Show / hide moves off it): the second chord and `pick_hotkey` did not exist at v0.7.2.
- `f4358b9` (chord rollback cannot retake it): v0.7.2's `abort_swap` only unregistered the
  new chord and never released the old one before commit, so there was nothing to retake; the
  `abort_swap_all` path is new in this milestone.

So no Fixed entry qualifies.

### release-check

```
$ bash installer/release-check.sh v0.8.0 "$TEMP/ff56-notes.md"
version=0.8.0
prerelease=false
```

The notes file holds exactly the 0.8.0 section (25 lines, ending at the Changed bullet).

## Task 3: REL-04

`56-HUMAN-UAT.md` (status pending): 1. README.md review, 2. CHANGELOG [0.8.0] review and
release date, 3. optional glance at the re-taken screenshots. Phase verification should end
`human_needed`; merge / tag / push belong to `/gsd-complete-milestone`.

## Final checks

- `cargo test --locked --no-fail-fast`: 2294 passed, 0 failed, 1 ignored (same as 56-01).
- `cargo fmt --check`: clean.

## Deviations from Plan

- Date: the heading is `## [0.8.0] - 2026-12-07` per the orchestrator's override (today's
  date), not the plan's 2026-12-06; the plan's verify grep was run with the new date.
- [Rule 1 - Bug] My first CHANGELOG edit dropped the `## [0.7.2] - 2026-10-24` heading (which
  made release-check's notes run on into the 0.7.2 text); restored before the commit.

## Self-Check: PASSED

- Commits 9d61d9c, 54035ef exist; Cargo.toml / Cargo.lock at 0.8.0; CHANGELOG [0.8.0] present;
  56-HUMAN-UAT.md exists with status pending and REL-04.

---
phase: 56-release-review
plan: 01
subsystem: code-cleanup
tags: [release-review, cleanup, REL-01]
requires: []
provides: [clean v0.8.0 code base for screenshots and version bump]
affects: [src/overlay, src/picker, tests]
tech-stack:
  added: []
  patterns: []
key-files:
  created: []
  modified:
    - src/overlay/app.rs
    - src/overlay/app/picker_glue.rs
    - src/overlay/app/picker_host.rs
    - src/overlay/apply_all.rs
    - src/overlay/chat.rs
    - src/overlay/hotkey.rs
    - src/overlay/picker_view.rs
    - src/overlay/rules.rs
    - src/overlay/win.rs
    - src/picker/dictionary.rs
    - src/picker/entries.rs
    - src/picker/mod.rs
    - src/picker/parse.rs
    - src/picker/session.rs
    - src/picker/state.rs
    - tests/item_corpus.rs
    - tests/item_icons_pack.rs
    - tests/picker_pipeline.rs
    - tests/picker_session.rs
decisions:
  - "Only lines added since v0.7.2 were swept; older review ids in released code stay"
  - "Requirement ids (ICON-02, CHIP-03) and planning-doc references (CONTEXT, RESEARCH ORCH-2, 55-UI-SPEC) were treated as planning ids and stripped too"
metrics:
  duration: ~45min
  completed: 2026-12-07
---

# Phase 56 Plan 01: Code Cleanup Summary

Comment / test-name sweep of the v0.8.0 code (no planning, review or phase ids left on lines
added since v0.7.2) plus removal of the one dead test-only helper; no behaviour change, suite
identical before and after.

## Baseline vs after

| Check | Before | After |
|-------|--------|-------|
| `cargo test --locked --no-fail-fast` | 2294 passed, 0 failed, 1 ignored | 2294 passed, 0 failed, 1 ignored |
| Pass-set diff | - | only the rename below |
| `cargo build --all-targets` warnings | 1 (`hotkey_retry_possible` never used) + summary line | 0 |
| `cargo test --no-run` warnings | 1 (same) | 0 |
| `cargo clippy --all-targets` warning/error lines | 137 | 136 (the dead-code one gone; lint classes otherwise unchanged) |
| `cargo fmt --check` | clean | clean |

All runs with `CARGO_TARGET_DIR=$TEMP/ff-target-56`. No fmt commit was needed.

## Renamed tests

| Old | New |
|-----|-----|
| `item_corpus::corpus_covers_the_context_categories` | `corpus_covers_the_required_categories` |

## Removed

- `OverlayApp::hotkey_retry_possible` (`#[cfg(test)]` wrapper of `retry_possible_of(Slot::Toggle)`,
  no caller).

## Ids stripped (lines added since v0.7.2)

- src/overlay/app.rs (4), app/picker_glue.rs (1), app/picker_host.rs (2), apply_all.rs (2),
  chat.rs (4, incl. a CONTEXT reference), hotkey.rs (3), rules.rs (1), win.rs (phase addendum
  reference; phase number in a test window title), picker_view.rs (UI-SPEC reference)
- src/picker/dictionary.rs, mod.rs (phase references), parse.rs (plan id, RESEARCH id, 2 review
  ids), session.rs (plan id, 7 review ids), state.rs (CONTEXT + requirement id), entries.rs
  (3 CONTEXT references, 4 review ids)
- tests/item_icons_pack.rs (requirement id), picker_pipeline.rs (4), picker_session.rs (11)

Each comment now states the behaviour; none narrates a fix. The broader manual grep
(`review|regression|was broken|used to`) left only current-behaviour hits (ff-art's "review"
contact sheet, "cannot be used together" CLI message).

## Dead code / duplication decisions

- `#[allow(unused_variables)] view` params in `picker_view.rs` (`draw_header`, `rarity_row`,
  `chip_row`): kept. `view` is used only in `#[cfg(test)]` probe blocks, so the release build
  needs the allow; removing the param breaks the test probes.
- `tests/picker_common/mod.rs` `#![allow(dead_code)]`: kept, the usual shared integration-test
  module pattern.
- Toggle vs pick chord paths (hotkey.rs / app.rs): already one code path keyed by `Slot`
  (`live_of`, `shown_of`, `retry_possible_of`, `start_capture_slot`); nothing to merge.
- Clipboard save/restore: the pick and the in-game reload already share `chat::WinSink`
  (`WinSink::for_pick` only sets the pick-only fields); nothing to merge.
- Icon pack format: ff-art already includes `src/item_icons/format.rs` via `#[path]`, so the
  format has one source; the lookup side stays separate because ff-art may not depend on `ff`.
- No leftover spike / second-viewport code was found compiled (grep for spike / experiment /
  scaffold / TODO / dbg! over src, tests, tools/ff-art/src, installer).

## Deviations from Plan

None - plan executed exactly as written (the extra requirement-id / planning-doc stripping is
within the sweep's intent).

## Self-Check: PASSED

- Commits 223172a, 1f88f15 exist on milestone/v0.8.0-item-picker.
- Sweep grep over lines added since v0.7.2 returns 0; `grep -rn hotkey_retry_possible src tests`
  returns nothing; no `never used` warning.

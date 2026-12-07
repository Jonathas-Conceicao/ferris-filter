---
phase: 55-picker-window-confirm-and-cancel
plan: 05
subsystem: overlay
tags: [picker, host, viewport, screenshot]
requires: [55-02, 55-03, 55-04]
provides:
  - "overlay::app::picker_host::{PickerHost, HostEffect, host_effect, picker_preflight}, OverlayApp::{show_picker, apply_picker_output, picker_window}"
  - "ShotArgs.{pick_item, pick_stage, pick_style, pick_name, pick_error}"
affects: [55-06]
key-files:
  created:
    - src/overlay/app/picker_host.rs
  modified:
    - src/overlay/app.rs
    - src/overlay/app/picker_glue.rs
    - src/overlay/mod.rs
    - src/overlay/screenshot.rs
key-decisions:
  - "Preflight: Rules bar_state verdict (overwrite or disabled Apply refuses) plus the tier_errors / load_error / config_invalid flags, not the Config / Economy bars"
  - "Panel host draws ff_background under the view, since the viewport's own window ground is absent in a root-window panel"
requirements-completed: [PWIN-01, PWIN-02, PWIN-03, PWIN-04, PWIN-05, PWIN-06]
completed: 2026-12-06
---

# Phase 55 Plan 05: Picker host Summary

An open pick is drawn every frame in an immediate `Pick item` viewport (topmost, undecorated, no taskbar, not activated) placed on the game's monitor by `show_tool_noactivate`; the root window, chord and popups cooperate with it; `--pick-item` renders the same flow as a panel in screenshots.

## Tasks

- Task 1, commit 6b136b3: `picker_host.rs` (viewport + panel host, pure `host_effect`, `apply_picker_output`, `picker_preflight`), `ui()` hooks: `focused || pick_open()`, chord gate takes the picker handle, second `bar_state(Rules)` preflight, `show_picker` before the popup block with `popup_active` raw-hiding the picker. Removed the temporary `#[allow(dead_code)]`s (picker_glue, picker_view mod, icon_cache).
- Task 2, commit e2ae0f1: five `--pick-*` flags with parse tests; `new_screenshot` opens the pick via `open_pick_text`, applies stages / style / name / error, never applies or syncs.

Tests: 6 host tests, 2 parse tests; full `cargo test --locked` (2120 lib tests plus integration) green; `cargo fmt --check` clean; smoke screenshot written and looked at (panel centred, view drawn, confirm greyed because the test filter has a blocked rule).

## Deviations from Plan

- **[Rule 1/3] Preflight scope.** The plan asked for `bar_state` of Config and Economy too. Those bars also report `enabled == false` when there is merely nothing to apply, which would block every pick. `picker_preflight` reads the explicit refusal flags (`tier_errors`, `load_error`, `config_invalid`) instead. Any miss is graceful: a refused Confirm keeps the picker open with `Not applied: <reason>`.
- **Panel backdrop.** The first smoke render showed the root list through the panel; `ff_background` is now painted under it. The frame art's outer margin is still slightly see-through; Plan 06 judges the screenshots.
- The plan's "separate commits for host and preflight wiring" was merged into one task commit (one file set); the screenshot work is its own commit.
- `pick_app`, `item_text`, `text` test helpers in picker_glue are now `pub(in crate::overlay::app)` for the host tests.

## Known Stubs

None. Live viewport behaviour over the game (focus, placement, chord with picker focused, assumption A5) is deferred to HUMAN-UAT; nothing was launched against a real game.

## Self-Check: PASSED

Commits 6b136b3 and e2ae0f1 present; `src/overlay/app/picker_host.rs` exists.

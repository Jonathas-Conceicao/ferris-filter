---
phase: 53-pick-hotkey-and-capture
verified: 2026-12-06T00:00:00Z
status: passed
score: 4/4 roadmap truths verified in code (live-game behaviour needs human)
overrides_applied: 0
human_verification:
  - test: "With PoE2 in front and an item hovered, press Ctrl+Shift+F"
    expected: "Exactly one Ctrl+C is sent; status reads `Copied <Item Class> item`; the clipboard text from before is back about a moment later"
    why_human: "Real hotkey and clipboard over the live game"
  - test: "Press Ctrl+Shift+F with another app in front"
    expected: "No key is sent; status reads `Path of Exile 2 isn't in front`"
    why_human: "Real foreground-window behaviour"
  - test: "Hold Alt (ground labels) or the chord keys through the press"
    expected: "No Ctrl+Alt+C; `Release the pick keys, then press again`"
    why_human: "Physical key state"
  - test: "Pick on empty ground, on a non-English client, and with an elevated game"
    expected: "`Nothing copied` / `Not an item`; elevated game drops keys undetectably"
    why_human: "Live game"
  - test: "Capture a second chord on the CONFIG Pick item row, Apply, relaunch"
    expected: "Chord saved as `pick_hotkey` and registered; same chord as Show / hide shows `Same as Show / hide`"
    why_human: "Real global-hotkey registration"
---

# Phase 53: Pick hotkey and capture Verification Report

**Phase Goal:** The user can press a hotkey over the game and get the hovered item's text safely, or a clear reason why not.
**Status:** human_needed (no code gaps found)
**Author UAT:** the author's UAT (53-HUMAN-UAT.md) passed on 2026-12-07 (skipped: items 8-11, elevated game, CONFIG Pick item row, non-English client, Show / hide moved off the pick chord).
**Re-verification:** No

## Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Ctrl+Shift+F with PoE2 in front copies once; elsewhere sends no key and says why | VERIFIED | `press_decision` in `src/overlay/app/picker_glue.rs` returns Start only when the game is in front; otherwise a notice (`Path of Exile 2 isn't in front` / `Hover an item in game, then press <chord>`). `on_pick_pressed` is wired at `app.rs:4179`, `poll_pick` at `app.rs:4379`. `pick_steps()` in `chat.rs` holds one `Chord(Ctrl, C)`, with foreground and modifier checks before it, and no retry. |
| 2 | Second keybind row, same checks, chords must differ, Apply saves `pick_hotkey`, Reset restores both | VERIFIED | `settings.rs` parses and validates `pick_hotkey` (same-as-`hotkey` rejected, with a warning). `Slot::Pick` capture and `Same as ...` captions are covered by tests (`app.rs` ~9964-10260). Apply registers both chords all or none (`a_taken_pick_chord_refuses_the_whole_apply`). CLAUDE.md documents it. |
| 3 | Clipboard text restored unless something else was copied; a pick that copied nothing leaves it alone | VERIFIED | `should_restore_pick` restores only when the saved text exists and the sequence equals the post-copy value. `RestorePickClipboard` never clears. `classify_read` (CR-01 fix) accepts text only when the sequence held steady and moved off the baseline. |
| 4 | Refused before any key while popup / drag / capture / reload / pick / no filter; failures show messages | VERIFIED | `gate_from` covers all seven flags. Per the decided behaviour, Busy is dropped silently and only no-filter shows `Load a filter first`. `outcome_message` covers KeysHeld, NothingCopied, NotAnItem and Failed. `keys_in_flight` makes reload and pick mutually exclusive, and tray Quit waits for a running pick. |

**Score:** 4/4

## Requirements Coverage

| Req | Plans | Status |
|-----|-------|--------|
| PICK-01 | 53-02, 53-04 | SATISFIED in code (live check is human) |
| PICK-02 | 53-02, 53-03 | SATISFIED |
| PICK-03 | 53-01, 53-04 | SATISFIED |
| PICK-04 | 53-01, 53-04 | SATISFIED |
| PICK-05 | 53-04 | SATISFIED |

All five IDs appear in the plans and in REQUIREMENTS.md. No orphans. The REQUIREMENTS.md checkboxes and traceability table still read Pending, so the orchestrator should tick them.

## Spot-checks

`cargo test --locked --lib pick` gave 113 passed, 0 failed. The orchestrator reports the full suite passed.

## Anti-Patterns

No TBD, FIXME or XXX in `chat.rs` or `chord.rs`. The status text `Copied <Item Class> item` is the accepted temporary status (the Phase 55 picker is out of scope). The review and fix reports end with a clean final review.

## Gaps Summary

None. Real-game behaviours (hotkey over PoE2, clipboard restore, elevated game, non-English client) cannot be checked here and are listed under human verification.

_Verifier: Claude (gsd-verifier)_

---
status: complete
phase: 51-spikes-and-item-sample-corpus
source: [51-SPIKE.md]
started: 2026-12-06T00:00:00Z
updated: 2026-12-07T00:00:00Z
---

## Current Test

[awaiting human testing - deferred to the end of the v0.8.0 run; none of these block the phase]

## Tests

### 1. Picker look over the live game
Run `cargo run --bin ff -- --spike-picker` with the game in windowed-fullscreen (and the folder variables pinned to temp folders).
expected: a bare centred window appears over the game and the run exits 0.
result: n/a (superseded by the real picker in Phase 55, which passed the same checks in game)

### 2. No taskbar entry
While the spike window is up, look at the Windows taskbar.
expected: no entry for the picker window.
result: pass

### 3. Focus feel
Watch whether the game keeps focus while the picker appears, then click into the picker.
expected: the game keeps focus on appearance; a click gives the picker keyboard focus.
result: n/a (superseded by the real picker in Phase 55, which passed the same checks in game)

### 4. Multi-DPI
Run with the game on a monitor at another scale (125/150/200%).
expected: the picker is centred on that monitor and sized correctly.
result: skipped (author skipped other monitors / scales)

### 5. First-frame flash
Watch the moment the picker opens.
expected: no objectionable flash or misplaced frame.
result: n/a (superseded by the real picker in Phase 55, which passed the same checks in game)

### 6. Ground label Ctrl+C
In game, hover an item's ground label with and without Alt held, press Ctrl+C, paste into a text box.
expected: either the item text or nothing; record which, for Phase 56 docs.
result: pass (ground labels copy)

### 7. Plain Ctrl+C captures
Capture plain Ctrl+C text for the item kinds on the README capture list in `tests/fixtures/item-text/README.md`.
expected: samples to replace the reconstructed plain ones.
result: pass (superseded: six author in-game captures added to the corpus)

### 8. Clipboard text is CRLF
Check a captured clipboard text for line endings.
expected: CRLF line endings, as the corpus assumes.
result: pass (captures are CRLF)

### 9. Decision OD-1 nod
Read the OD-1 entry in 51-SPIKE.md (WS_EX_NOACTIVATE not required; not-foreground is the check).
expected: the author agrees with the deviation from CONTEXT's "no-activate" wording.
result: pass (author agrees with OD-1)

### 10. Spike re-run if environment-blocked
Only needed if the verdict is `NO-GO (environment)`; the current verdict is GO, so this one is not needed.
expected: n/a, or re-run `ff --spike-picker` on the author's desktop and update the verdict.
result: n/a (superseded by the real picker in Phase 55, which passed the same checks in game)

### 11. No Alt+Tab entry
While the spike window is up, press and hold Alt+Tab.
expected: no entry for the picker window (the spike reads the tool-window style bit only; Alt+Tab itself is not checked by code, and an egui re-show was measured to drop that bit, see 51-SPIKE.md Review follow-up).
result: pass

## Summary

total: 11
passed: 6
issues: 0
pending: 0
skipped: 1
n/a: 4

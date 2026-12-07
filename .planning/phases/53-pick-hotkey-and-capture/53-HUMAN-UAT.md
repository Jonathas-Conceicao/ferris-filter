---
status: complete
phase: 53-pick-hotkey-and-capture
source: [53-VERIFICATION.md, 53-04-SUMMARY.md, 53-REVIEW-FIX.md]
started: 2026-12-06T00:00:00Z
updated: 2026-12-07T00:00:00Z
---

## Current Test

[awaiting human testing]

## Tests

### 1. Pick an inventory item
With PoE2 in front (windowed / windowed-fullscreen) and the pointer on an inventory item, press Ctrl+Shift+F.
expected: the overlay appears with `Copied <Item Class> item`; pasting in Notepad gives the text that was on the clipboard before the pick (not the item).
result: pass (author decision in 55-07: a successful pick now leaves the item text on the clipboard)

### 2. Other item sources
Repeat on a stash item, a currency stack, a skill gem and a ground label.
expected: each copies (`Copied ... item`, a gem `Copied Gem item` or its class); record whether the ground label copies.
result: pass

### 3. Empty space
Press Ctrl+Shift+F with nothing under the pointer.
expected: `Nothing copied`; clipboard unchanged.
result: pass

### 4. Chat open
Open the chat box, then press Ctrl+Shift+F.
expected: `Nothing copied`; no stray chat message is sent.
result: pass

### 5. Another app in front
Press Ctrl+Shift+F in a browser or editor.
expected: nothing is typed there; on the next summon the status line reads `Path of Exile 2 isn't in front` (the overlay does not pop up by itself).
result: pass

### 6. Overlay in front
Press Ctrl+Shift+F while the overlay window is focused.
expected: `Hover an item in game, then press Ctrl+Shift+F`; no key sent.
result: pass

### 7. Keys held
Hold Ctrl+Shift+F (or Alt for ground labels) for a second.
expected: `Release the pick keys, then press again`; nothing typed in game, never a Ctrl+Alt+C.
result: pass (superseded: holding the chord now works, the pick releases the keys)

### 8. Elevated game
Run the game as administrator and ff not.
expected: `Nothing copied` (Windows drops the keys; documented limitation).
result: skipped (elevated game not tested)

### 9. CONFIG Pick item row
Capture Ctrl+Shift+Z on the Pick item row; then another chord, Apply, restart; then swap both chords in one Apply; then Reset to defaults and Apply.
expected: Ctrl+Shift+Z shows `Same as Show / hide`; the new chord is saved as `pick_hotkey` and works after restart; the swap leaves both working; Reset restores Ctrl+Shift+Z and Ctrl+Shift+F.
result: skipped (author: assume it works)

### 10. Non-English client
Pick an item on a non-English game client.
expected: `Not an item`; the clipboard text from before is back.
result: skipped (no non-English client)

### 11. Show / hide moved off the pick chord (review fix WR-02)
Set `"hotkey": "Ctrl+Shift+F"` (no `pick_hotkey`) in `ff-settings.json`, launch, move Show / hide to another chord on CONFIG and Apply.
expected: start-up warns the pick has no free chord; after Apply the outcome says `Pick item is now Ctrl+Shift+F.` and pressing it over the game picks.
result: skipped (not tested)

## Summary

total: 11
passed: 7
issues: 0
pending: 0
skipped: 4
blocked: 0

## Gaps

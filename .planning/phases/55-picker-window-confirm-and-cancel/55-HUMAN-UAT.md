---
status: complete
phase: 55-picker-window-confirm-and-cancel
source: [55-VERIFICATION.md, 55-05-SUMMARY.md]
started: 2026-12-06T00:00:00Z
updated: 2026-12-07T00:00:00Z
---

## Current Test

[awaiting human testing]

Expected look: the five screenshots `55-pick-armour.png`, `55-pick-currency.png`, `55-pick-waystone.png`, `55-pick-unidentified.png`, `55-pick-fallback-icon.png` in this folder (panel mode; the real window has no RULES list behind it).

## Tests

### 1. Placement and focus at each scale
With PoE2 windowed or windowed-fullscreen, pick a rare body armour (Ctrl+Shift+F) at Windows scaling 100%, 125%, 150% and 200% (answer per scale).
expected: the picker opens centred on the game's monitor, about 520x680 logical points, no taskbar button, not listed in Alt+Tab, and the game keeps keyboard focus (typing still goes to the game).
result: pass

### 2. First-frame flash (Pitfall 11)
Pick an item several times and watch the moment the picker appears.
expected: no flash of the picker at the default / wrong position before it is placed (record if a flash is seen, and where).
result: pass

### 3. Chips update the preview
Click and right-click chips (Item level, Quality, Sockets, Base, Defences).
expected: click loosens, right-click tightens; the `Picked:` rule in the RULES list (visible after hiding the picker or beside it) and the summary line change at once.
result: pass

### 4. Keys while unfocused and focused
With the game focused and the picker open, press Escape and Enter. Then click the picker's title area and press Escape (Cancel pick), pick again and press Enter (Confirm).
expected: with the game focused, neither key does anything to the picker; after a click on the picker, Escape cancels and Enter confirms (when Confirm is enabled).
result: pass (Escape now hides both windows and keeps the pick, author decision)

### 5. Escape in the Name field (A2)
Click into the Name field, press Escape, then press Escape again.
expected: the first Escape only leaves the field (the pick stays open, the typed name kept); the second Escape cancels the pick (review fix WR-03).
result: pass (Escape now hides both windows and keeps the pick, author decision)

### 6. Confirm applies and reloads in game
With Reload filter in game after Apply on, Confirm a pick.
expected: the filter is written, the status line reads `Reloaded in game`, the item shows with the new rule in game, the picker closes and the `Picked:` rule is a normal rule.
result: pass

### 7. Confirm with the reload setting off
Turn the Config setting off, pick, Confirm.
expected: the file is written, the outcome keeps the Refresh reminder (`reload setting is off`), nothing is typed into the game.
result: pass

### 8. Refused Confirm (A4)
Pick an item, then edit the filter file on disk (change a byte), then press Confirm.
expected: the picker stays open with `Not applied: <reason>`, the File changed on disk popup is visible with the picker hidden behind it, and the picker is back after Keep editing.
result: pass

### 9. Cancel restores the previous view
Switch to the Config tab, expand a rule on RULES, scroll down, then pick and Cancel by the button; repeat with Escape and with the picker's close button.
expected: each cancel removes the `Picked:` rule, restores the previous tab, the expanded rule and the scroll position, and the document is unchanged.
result: pass

### 10. Second pick replaces the first
Pick an item, then without confirming pick another.
expected: one `Picked:` rule only, for the second item; the picker shows the second item.
result: pass

### 11. Show / hide chord with the picker open
Press the show / hide chord with the picker focused, then with the game focused, then press it again.
expected: both windows hide together and come back together with the pick intact; after the restore the picker still has no taskbar button.
result: pass

### 12. Root header close while picking (A5)
With a pick open, click the overlay's header close button.
expected: both windows hide and the pick is kept. Say whether you would rather this cancel the pick.
result: pass

### 13. Tray Quit with a pending pick
Open a pick, then tray Quit.
expected: the Unapplied changes popup opens (the picker hidden behind it); Cancel keeps both, Quit without applying exits.
result: pass

### 14. Corpus kinds
Pick a currency stack, a rune / soul core, a waystone, an unidentified item, a quest item (no Rarity row), a relic (fallback icon) and a gem (answer per kind).
expected: each opens the picker with a sensible icon (fallback tile for the relic), name colour, chips and summary; a quest item shows no Rarity row.
result: pass

### 15. Small monitor
On a 1366x768 display (or a scaled-up one), pick a rare body armour.
expected: the picker fits the screen, its body scrolls, and Confirm / Cancel stay reachable; no overlap hides a popup.
result: n/a (the tooltip picker fits its lines, no scrolling)

### 16. Smoothness
Leave the picker open for a minute and move the mouse over it.
expected: it stays smooth (no ~8 fps feel) and the game's frame rate is unaffected.
result: pass

### 17. Class chip for pack-only bases (A1)
Pick a base that is in the icon pack but not in the built-in seed (for example a recent unique-only base).
expected: the Class chip shows the right item class from the pack's index.
result: pass

### 18. Game on a second monitor
Run the game on a secondary monitor with a different scale and pick.
expected: the picker centres on the game's monitor, at that monitor's scale.
result: skipped (author skipped second monitor)

### 19. Alt+F4 on the picker (review fix WR-05)
Pick an item, click the picker, press Alt+F4. Then pick again with a refused Confirm state (file changed on disk) and press Alt+F4.
expected: Alt+F4 cancels the pick like the close button; no stray window or taskbar entry is left; when the cancel cannot complete, the same picker window stays and a later pick still opens placed and styled (no taskbar button).
result: skipped (Alt+F4 not tested)

### 20. Picker over the docked overlay (review WR-02, not fixed)
At 125% and 150% scaling, pick an item, then click the docked overlay window.
expected: record whether the overlay comes to the front over part of the picker. Placement centred on the game is the CONTEXT decision; say whether you want the picker kept above the overlay or placed beside it.
result: pass (author not bothered by the overlap)

## 55-08: start in the tray and the running toast

Expected look: `55-toast.png` in this folder (100 % scale, transparent corners).

### 21. Launch with the game closed
Close PoE2, quit ff from the tray, then start ff.
expected: no window appears and nothing flashes; only the tray icon. The hotkey (while the game is not running) and a tray click / Show still open the window, docked at the left at full height.
result: pass

### 22. Start the game while ff runs
With ff in the tray and the game closed, start PoE2.
expected: once the game window is up (within about 2 s), the toast appears centred near the top of the game's monitor: the orange Ferris, `FerrisFilter is running`, `Press Ctrl+Shift+Z to edit your filter` (your chord).
result: pass

### 23. Launch with the game open
With PoE2 running, quit ff from the tray and start it again.
expected: the toast appears once, no ff window opens, and the game keeps focus.
result: pass

### 24. The fade
Watch a toast from start to end.
expected: a short fade in, about 4 s fully shown, then a smooth fade out (no visible steps); then it is gone.
result: pass

### 25. Right-click dismisses
Right-click a toast while it shows; then left-click another one.
expected: the right-click fades it out at once (about 0.15 s); the left click does nothing (the toast stays, the game keeps focus).
result: pass

### 26. Hotkey while the toast shows
While a toast shows, press the show / hide hotkey in game; then quit ff, start it again with the game running and, before ever opening the window, pick an item (Ctrl+Shift+F) while the toast shows.
expected: the hotkey opens the editor (docked, painted, usable on its first open) and the toast disappears at once; the pick opens the picker normally and the toast disappears.
result: pass

### 27. Focus
While a toast shows, keep playing (move, type in chat).
expected: the toast never takes focus from the game; no taskbar button or Alt+Tab entry appears for it.
result: pass

### 28. Restarting the game
With ff running, close PoE2 and start it again (twice).
expected: each game start shows the toast once; it does not reappear while the game stays running, nor while the ff window is open.
result: pass

### 29. Hotkey taken by another app
Start another app that owns your show / hide chord, then start ff with the game running.
expected: the toast's line reads `Open it from the tray icon`.
result: pass

## Summary

total: 29
passed: 26
issues: 0
pending: 0
skipped: 2
n/a: 1

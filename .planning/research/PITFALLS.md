# Pitfalls Research

**Domain:** Adding an "item picker" (second global hotkey, synthetic Ctrl+C, clipboard item-text parsing, GGG icon atlas, second window, pending-rule Confirm/Cancel) to the existing FerrisFilter overlay (`ff`), a Windows egui/eframe 0.36 app drawn over Path of Exile 2.
**Researched:** 2026-12-06
**Confidence:** MEDIUM overall. Codebase-derived pitfalls (chat.rs, hotkey.rs, win.rs, app.rs) are HIGH. Item-text format details, GGG policy wording and egui texture limits are MEDIUM/LOW and flagged inline; the first phase of each area must start by capturing real samples / running a spike.

Phase labels used below are proposals (no v0.8.0 roadmap exists yet):
**P-HOTKEY** (second chord + registration), **P-CAPTURE** (Ctrl+C + clipboard), **P-PARSE** (item text parser), **P-RULE** (picked-rule model: chips to filter blocks), **P-ATLAS** (ff-art extraction + shipping), **P-WINDOW** (picker window), **P-CONFIRM** (Confirm/Cancel and pending-edit integration), **P-RELEASE** (Release Review).

---

## Critical Pitfalls

### Pitfall 1: Sending Ctrl+C while the hotkey's own Ctrl+Shift is still physically held

**What goes wrong:**
`RegisterHotKey` (global-hotkey) fires on key-down of `F`. The user is still holding Ctrl+Shift. A `SendInput` of "Ctrl down, C down, C up, Ctrl up" then reaches the game as Ctrl+Shift+C (Shift is still down), which is not the item-copy chord, so nothing is copied (or something else happens). Worse, the injected Ctrl key-up releases a Ctrl the user is still holding, and the later real key-up is a duplicate.

**Why it happens:**
The existing reload plan (`chat.rs`) was written for a mouse click on Apply, where no modifier is normally down. Its `VerifyModifiersUp` step polls 12 x 25 ms (300 ms) and then fails with "a modifier key (Ctrl, Shift or Alt) was held down". Reusing that plan as-is for a hotkey whose chord IS modifiers makes the pick fail whenever the user releases slowly, and the fix people reach for (synthesising key-ups for Shift) is the other trap (see below).

**How to avoid:**
- Do not reuse `reload_steps()`; add a dedicated `pick_steps()` in the same pure-plan / `InputSink` style so it stays testable with fake sinks. Keep the invariant tests (one chord only, foreground check directly before the key group, immediate modifier check before the key group, total wait bounded).
- Step order: verify foreground is the game (title AND process, see Pitfall 3) -> wait (poll, ~600-800 ms ceiling, 10-20 ms interval) until Ctrl, Shift, Alt AND the chord's main key (F) are all up per `GetAsyncKeyState` -> re-verify foreground -> immediate modifiers-up check -> `clipboard_sequence()` snapshot -> `send_chord(Ctrl, C)` -> poll the sequence number.
- Do NOT synthesise key-ups for the user's held Shift/Ctrl to "clear" them. Exiled Exchange 2 / Awakened PoE Trade handle this by releasing or masking the non-Ctrl modifiers of their own hotkey around the copy (MEDIUM, recalled from their source, not re-verified); that works for them because they run a low-level hook, which this app does not. Waiting for the physical release is simpler, deterministic, and consistent with the existing "never send a key-up for a key the user holds" rule.
- Never send Ctrl+Alt+C. If the pick chord contains Alt and the user is still holding it, Ctrl+C becomes Ctrl+Alt+C (the game's "advanced item text with mod details" copy), which the parser would then have to handle. The wait-for-release step prevents it; keep the failure message "Release the pick keys, then press again".
- One press = one Ctrl+C. No retry, no re-send on empty result (see Pitfall 5 and the ToS pitfall).

**Warning signs:**
Pick works only when the chord is tapped very quickly or only with a chord like `F9`; pick works with the overlay focused but not in game; sporadic "modifier was held" status; an Alt key-up in the log; the user's Ctrl "sticks" after a pick.

**Phase to address:** P-CAPTURE (plan + tests), re-checked in manual UAT with slow and fast presses and with the chord released in different orders (F first, Ctrl first, Shift first).

---

### Pitfall 2: Treating "clipboard changed" as "item copied" (stale clipboard, wrong content, no-item-under-cursor)

**What goes wrong:**
- Cursor not over an item: the game copies nothing, the clipboard still holds whatever was there. If that happens to be item text from an earlier pick, the picker shows the previous item as if it were new.
- A clipboard manager, Windows clipboard history, or the user's own Ctrl+C elsewhere changes the sequence number between the snapshot and the read, so the "fresh" text is not an item.
- Chat box open: Ctrl+C copies the selected chat text or nothing.
- The game writes the clipboard a few frames after the key event (low fps, loading screens), so reading immediately returns the old content.
- `OpenClipboard` fails because the game, a clipboard manager or Windows' own clipboard-history service has it open at that instant (the existing `open_clipboard` retries only 5 x 10 ms, enough for a write on click, thin for a read right after another process wrote).

**Why it happens:**
`GetClipboardSequenceNumber` only says "something changed", not what. The existing restore guard (`ours == clipboard_sequence()`) is built around a clipboard WRITE by this app; the pick path has no write of its own, so the same guard cannot be copied over.

**How to avoid:**
- Snapshot `seq0 = clipboard_sequence()` immediately before `send_chord`. Poll until `clipboard_sequence() != seq0` with a 50-100 ms interval and a hard ceiling (suggest 600-1000 ms; EE2/APT use a similar short poll, MEDIUM). If it never changes, report "Nothing was copied. Hover an item in the game (and close the chat box)". Never fall back to reading the old clipboard.
- After a change, read with a longer retry on `OpenClipboard` for the pick path (e.g. ~300 ms total) than the write path.
- Validate before parsing: text must start with `Item Class:` and have a `Rarity:` line within the first lines (English client). Anything else is "that is not an item" and is discarded without being shown or logged (the existing code never logs clipboard text; keep it).
- Save the user's clipboard text BEFORE sending Ctrl+C, restore it after the item text has been read, with a new restore rule: restore only if the sequence number still equals the one observed after the game's copy (nobody wrote since), and do nothing at all when the sequence never changed. Do not reuse the existing `RestoreClipboard` step unchanged: its `Some(None) => clear_clipboard` branch empties a non-text clipboard (image, files), which is acceptable after an overwrite but destructive when nothing was copied.
- A sequence change plus unreadable/invalid text must still restore (the game overwrote the user's clipboard either way).
- Decide and document (README Config text, not a wall of text) that non-text clipboard content (image, files) is lost when the game's copy replaces it; this is the same accepted trade-off as the reload.

**Warning signs:**
Picker shows the same item twice; picker shows after pressing the hotkey over empty ground; "picked" an item that was copied minutes ago; a pasted image disappears after a failed pick; flaky on a laptop at 30 fps.

**Phase to address:** P-CAPTURE.

---

### Pitfall 3: Wrong foreground gate (title-only match lets a browser tab count as the game; overlay-foreground has no item under the cursor)

**What goes wrong:**
`win::foreground_is_game_or_overlay` matches only the window TITLE ("path of exile"), by design for the show/hide hotkey. A browser tab titled "Path of Exile 2 - poe2db" is then "the game", and the pick would inject Ctrl+C into the browser (copying the current selection and replacing the user's clipboard). Separately, when the overlay itself is the foreground window, the cursor is over the overlay (docked at the left), so there is no game item under it, and a Ctrl+C would go into egui (which turns it into a Copy event).

**Why it happens:**
The two checks serve different purposes. `chat.rs` already uses the stricter `find_game_window` (title AND image name starting `pathofexile`, not own pid) plus `game_is_foreground`; the pick hotkey handler is likely to copy the gate used by the show/hide handler because it is next to it in `app.rs`.

**How to avoid:**
- The pick hotkey must require `game_is_foreground(find_game_window())` (title AND process). If the overlay or the picker is foreground, do nothing but report "Click the game, hover an item, then press <chord>" (status line, no key sent).
- Do not call `focus_game` on the pick path: moving focus to the game is correct for the reload (the user wants to be in game after Apply) but wrong here, because the cursor is where the user left it and the user chose to press the key while in the overlay.
- Add the pick hotkey's event id to a table-driven handler (see Pitfall 7) so each chord has its own gate; do not widen `foreground_is_game_or_overlay`.

**Warning signs:**
The clipboard changes while a browser is focused; Ctrl+C visible in a text field in the overlay; pick "works" when poe2db is open in the browser.

**Phase to address:** P-HOTKEY / P-CAPTURE.

---

### Pitfall 4: Elevated game silently drops the synthetic keys

**What goes wrong:**
If PoE2 runs as administrator and `ff` does not, UIPI discards `SendInput` without error (documented in `win.rs::send_batch`). For the reload this was handled with a "same privilege level" caveat because the status could only say "keys were sent". For the pick it shows up as "sequence number never changed", which is indistinguishable from "no item under the cursor".

**How to avoid:**
Make the "nothing copied" message cover both causes ("Hover an item and close chat. If the game runs as administrator, run ff the same way"). Optionally detect elevation of the game process at find time (token query via the same `OpenProcess` limited-query path) and warn once; keep it best-effort, never block. Do not add retries.

**Warning signs:**
Reports of "pick never works" from players whose game is launched through an elevated launcher or shortcut.

**Phase to address:** P-CAPTURE (message), README/About text in P-RELEASE.

---

### Pitfall 5: ToS posture drifts from "one keypress, one action"

**What goes wrong:**
GGG's third-party policy (as quoted in their forum macro guide) requires a macro to have one fixed function and perform one game-interacting action per key press; a single chat message or command counts as one (MEDIUM, from search results quoting the official wording; I found no source addressing Ctrl+C item-copy tools specifically, only that Awakened PoE Trade / Exiled Exchange 2 / Sidekick do exactly this and are widely used). Features that add retry-on-empty, "auto pick on hover", timed polling that re-sends Ctrl+C, a "repeat until the item changes" loop, or chaining Ctrl+C with other keys would move this out of the accepted pattern.

**Why it happens:**
Robustness work (flaky clipboard) tempts a re-send. The reload already set the rule "never repeated, scheduled, retried or queued" (chat.rs header).

**How to avoid:**
- State the same invariant for the picker in the plan and in a test: exactly one `Chord(Ctrl, C)` per user press, no `Tap`, a single in-flight worker, extra hotkey events during flight are dropped (not queued).
- The clipboard READ may be polled (it is not input); the key send may not.
- Confirm then runs the existing reload (Enter, Ctrl+V, Enter), which already shipped under the "single chat command = one action" reading. Do not add a second key sequence to Confirm.
- Note the posture in the planning docs only; do not make compliance claims in README (the author writes it).

**Warning signs:**
Any step list with two `Chord(Ctrl, C)`; any timer or loop around `send_chord`; any feature that triggers a pick without a key press.

**Phase to address:** P-CAPTURE (test), reviewed again in P-RELEASE.

---

### Pitfall 6: A second global chord swallows `Ctrl+Shift+F` system-wide

**What goes wrong:**
`RegisterHotKey` consumes the chord for EVERY application, whether or not the handler later ignores it (the existing code only gates the ACTION in `app.rs`: `foreground_is_game_or_overlay` decides whether to toggle; the keystroke is already gone). `Ctrl+Shift+F` is "Find in Files" in VS Code, Visual Studio, Notepad++ and several browsers' dev tools; for as long as `ff` runs it is dead in those apps. The author already lives with this for `Ctrl+Shift+Z` (redo in many apps), but a Find-in-Files chord is a far more commonly used one and the cost is felt by the first public users.

**Why it happens:**
The in-game-only gating comment in `app.rs` reads as if the key were left alone elsewhere; it is not.

**How to avoid:**
- Decide consciously. Options: (a) accept and document in the Config row tooltip; (b) register the pick chord only while the game (or picker) is foreground and unregister otherwise, driven by a cheap foreground poll on the main thread (registration must stay on the thread that created the manager, per `hotkey.rs`), which frees the chord for other apps. (b) is more work and risks missing a transition; if chosen, test rapid alt-tab.
- Verify `Ctrl+Shift+F` against the PoE2 keybind list: Ctrl+F focuses search boxes in PoE2 (MEDIUM, mobalytics guide); I found no evidence of a Ctrl+Shift+F binding in PoE2, EE2 (its defaults are Ctrl+D, Ctrl+Alt+D, Alt+W, Shift+Space, F2 for stash search) or Sidekick (Ctrl+D, Alt+W, Ctrl+X), but absence in search results is not proof. Since our registration wins over the game's, a hidden in-game binding would be silently shadowed; do an in-game check and keep the chord configurable.
- The pick chord must be distinct from the show/hide chord (`Chord::id` collision, and the OS refuses the duplicate anyway); refuse in the keybind row with the existing "in use" style message.

**Warning signs:**
"Find in files stopped working" reports; both rows of the keybind UI showing the same chord; `AlreadyRegistered` on the second chord at startup for people who rebound show/hide to F.

**Phase to address:** P-HOTKEY.

---

### Pitfall 7: Bolting a second chord onto code built for one (`HotkeyRuntime`, event polling, Apply swap atomicity)

**What goes wrong:**
`HotkeyRuntime` models exactly one live chord with `begin_swap` / `finish_swap` / `abort_swap`; `app.rs` polls `GlobalHotKeyEvent::receiver().try_recv()` once per frame and compares to a single `live_id()`. With two chords: (1) one event per frame means a pick press can sit behind a show/hide press; an `if let` also drops the event of the other chord if its `id` does not match (it is consumed and lost); (2) the Apply path ("validate, register, then write, all or none") must now register two new chords and roll both back if either fails, plus the writes; (3) `startup()` falls back to the default chord when the saved one is unavailable, and with two chords each needs its own fallback and warning; (4) "Reload never re-registers a hand-edited hotkey" now has two keys; (5) a global-hotkey event for a chord can arrive while a modal popup/drag/capture is active.

**How to avoid:**
- Generalise the runtime to a small table (`ShowHide`, `Pick`) rather than copying it; keep the registrar seam and the fake registrar so tests never register real OS hotkeys.
- Drain all events each frame (`while let`), dispatch by id, drop non-`Pressed` states, and do not let an unrecognised id swallow later events.
- Apply: register both new chords first; on any failure `abort_swap` the ones already registered, refuse the whole Apply with the existing sentence style (`<new> is in use by another app. <old> still works; nothing was applied.`).
- Add `pick_hotkey` to `ff-settings.json` with the same validation, RESERVED list, unknown-key preservation and "unusable file refuses an Apply carrying a chord edit" behaviour; extend the keybind capture so the capture mode applies to the right row (the live-hotkey capture hack `capture_live_hotkey` treats the live chord as the capture input: with two chords both must be treated that way while capturing).
- Check what the `global-hotkey` 0.8 crate does on key repeat (whether it sets `MOD_NOREPEAT`, i.e. whether holding the chord emits repeated `Pressed`): LOW, not verified. Regardless, guard with the single in-flight worker, and drop events that arrive while it runs.
- The tray tooltip / header close tooltip only name the show/hide chord; the pick chord's failure must be visible somewhere (status line warning), not only in the tooltip.

**Warning signs:**
Pick works only after a second press; show/hide stops working after changing the pick chord; Apply with a chord edit half-succeeds (one chord changed, file unchanged).

**Phase to address:** P-HOTKEY.

---

### Pitfall 8: Item-text parser built for one happy-path sample

**What goes wrong:**
Parsers fail on formats nobody copied during development: magic items, normal/unidentified items, uniques, currency, gems, waystones, charms/flasks, jewels, quest items; CRLF line endings; locale; `(augmented)` suffixes; new lines added by a patch.

**Specific traps (PoE2 Ctrl+C text; samples must be captured, I could not find an authoritative public spec, so treat all field names below as LOW until confirmed against real copies):**
- **Line endings:** the clipboard text from Windows uses `\r\n`. Splitting on `\n` leaves a trailing `\r` on every value (`Rarity: Rare\r` != `Rare`). Use `str::lines()` (it strips `\r\n`) or normalise first, and trim values.
- **Sections:** separated by a line of eight dashes (`--------`). Do not rely on a fixed number or order of sections; they depend on item type, identification and mods.
- **Name lines:** after `Rarity:` come one or two lines. Identified Rare/Unique: name line then base line. Unidentified, Normal, Currency, Gem: base line only. **Magic items: a single line with prefix and/or suffix around the base** (e.g. "Prefix Base of Suffix"), so the base type must be recovered by matching against a known base list (longest known base contained in the line), not by splitting words. This needs the atlas/index base list (or a dedicated base list) at parse time; the "no base list" fallback should be explicit (base chip shows the raw line and is marked unverified).
- **`Superior`:** PoE1 prefixed quality normal items with "Superior "; whether PoE2 still does is unverified here. Strip it only when the remainder resolves to a known base, never blindly.
- **Rarity values the filter cannot express:** the text may say `Currency`, `Gem` (and possibly others); the filter `Rarity` condition only knows Normal/Magic/Rare/Unique. Emitting `Rarity == Currency` is a grammar error in the editor's gate. Hide the rarity chip for those items.
- **Numbers with annotations:** `Quality: +20% (augmented)`, `Energy Shield: 87 (augmented)`, `Item Level: 79`, `Stack Size: 12/20` (current/max), `Waystone Tier: 15` (field name unverified), requirement lines with `(unmet)`. Parse the leading integer; ignore the rest.
- **Sockets:** a line like `Sockets: S S`; count tokens. Socketed runes add further lines; do not count rune lines. No `Sockets:` line = 0 sockets, not "unknown".
- **Flags as bare lines:** `Corrupted`, `Unidentified`, `Mirrored` and similar appear as lines without a colon, usually in a late section. Match whole trimmed lines, not substrings (a mod text containing "Corrupted" must not set the flag).
- **Defence values include modifiers:** `Armour:`, `Evasion Rating:`, `Energy Shield:` in the text are the item's modified values (flagged `(augmented)`), and local flat mods can add a defence the base does not have. Deriving Simple Defences (AR / EV / ES / AR/EV ...) from the text will misclassify such items. Prefer a base-type to defence-class table produced at atlas-extraction time (`ff-art` already reads the game data); fall back to text only for a defence value NOT marked `(augmented)`. This is a correctness trap for the Simple Defences chip, see Pitfall 11.
- **Unidentified item tier:** what the copied text of an unidentified item prints for `UnidentifiedItemTier` is not documented anywhere I found; the author must supply real samples before the chip is built. The chip stays hidden when the line is absent.
- **Item Class label vs filter `Class`:** usually the same English plural (`Body Armours`, `Quivers`, `Stackable Currency`), but gems and uncut gems have per-subtype plural classes in `config.json` (the v0.3 Uncut Gem lesson), and some labels differ. Map text label -> filter class through a table checked against `config.json`'s `weaponClasses` / `armourClasses` / groups and unit-tested against every class the overlay's class picker offers; an unmapped class disables the class chip rather than emitting a wrong string.
- **Localised clients:** keys (`Item Class:`, `Rarity:`) and item names are localised in non-English clients; a filter's `BaseType` must then match the client language too. Scope the parser to English, detect a non-English paste (no `Item Class:`/`Rarity:` header) and say so explicitly instead of producing garbage chips. LOW on how PoE2 filters behave in other languages; do not promise support.
- **PoE1 leftovers:** "synthesised", "foulborn", influence, fractured lines may not exist in PoE2 text. Ignore unknown lines; never fail on them.
- **Advanced copy (Ctrl+Alt+C):** adds `{ Prefix Modifier "..." (Tier: n) }` header lines. If it ever reaches the parser (user chord contains Alt, see Pitfall 1) it must still parse the core fields or reject cleanly.
- **Patch drift:** a new line type from a patch must not break the parser. Unknown lines are skipped; required fields are only `Item Class`, `Rarity` and a base/name line.

**How to avoid:**
- Collect real samples first (the author copies ~30 items across all categories, CRLF preserved, saved as test fixtures like `tests/fixtures/seed-*`), then write the parser against them. Snapshot tests per category (insta is already a dev dependency).
- Parse into a struct of `Option` fields plus a list of `unrecognised` lines; chips are built only for fields present.
- Fuzz-ish tests: empty string, only separators, truncated text, `\r\n` and `\n`, very long input, text with NUL (the existing reader cuts at the first NUL, keep that), non-item text.

**Warning signs:**
Base chip shows a prefix/suffix word; Class chip emits a class the game ignores; a rule that matches nothing in game even though the preview looks right; quality `+20%` parse as 0.

**Phase to address:** P-PARSE (samples gate the phase), P-RULE for the class mapping.

---

### Pitfall 9: Generated rule matches too much or too little (filter semantics)

**What goes wrong:**
- **All chips off = a rule with no conditions** (matches everything). Placed at the TOP of the file (milestone design: "Rule added at the top"), it shadows every later rule and the economy section for every item the style touches; a Hide style would hide the whole game. The editor already shows an amber "matches everything" triangle for such rules, but Confirm would still write it.
- **Substring matching:** per CLAUDE.md, `Class "Bows"` without `==` matches by substring/prefix, and `BaseType` without `==` is also loose. The picker's "exact BaseType" and "same class" levels must emit `==` (and the rule model must be checked: emit `BaseType == "Name"` and `Class == "Name"`).
- **Strictest-first overfits:** starting every chip at the strictest means `ItemLevel == 79`, `Quality == 20`, `Corrupted True` etc.; the rule matches that exact item and almost never again. That is the requested behaviour, but the picker must make the consequence obvious (a plain-English rule summary under the chips, same style as the collapsed rule summary) or users will think the picker "doesn't work".
- **Rarity forms:** `>= Normal` and `<= Unique` are tautologies (same as off); hide them from the cycle for those rarities so cycling does not look like it does nothing. Currency/Gem have no rarity (Pitfall 8).
- **Unique picked by base:** a rule with `BaseType ==` and no `Rarity` matches normal/magic/rare items on the same base as well. A unique's default strictest rarity must be `== Unique`; PoE2 filters cannot target a unique by name (CLAUDE.md), so tell the user the rule matches every unique on that base.
- **Class vs base level "class group":** `classGroups` in `config.json` is documentation-only and the compiler ignores it; the overlay class picker uses the groups. Read the groups through the same loader the class picker uses so they cannot diverge.
- **Hide + broad:** with Hide style and loose levels (class only), warn in the summary line; do not silently allow.
- **`Continue` and placement:** a picked rule is a normal rule placed first without `Continue`, so it ends matching for those items (economy styling for a picked currency base never applies). That is correct for "this is my override", but say so in the status text and make `Continue` a deliberate user choice in the rule editor, not a picker default.
- **Name:** `Picked: <base>` goes into `# ff:name`; strip newlines, keep it a single line. The rule name is user-editable after Confirm; the Cancel handle must not depend on the name.

**How to avoid:**
- Model the picker output as the existing rule/block structures (the same edit API as the RULES editor), not a parallel text writer, so grammar gate, `# ff:style` tagging, `# ff:name`, defence grouping and Apply-time style rewrite all behave as for a hand-made rule.
- Disable Confirm (with a tooltip reason) when the rule has zero conditions; do not rely on the editor's warning.
- Property-test: for every chip state combination, the emitted block passes the editor's grammar check and, where the harness allows, matches the parsed item (build a tiny evaluator for the subset: Class, BaseType, Rarity, ItemLevel, Quality, Sockets, Corrupted, StackSize, WaystoneTier, defences) and does not match a deliberately different item at the stricter levels.

**Warning signs:**
Rule in file has no conditions; every item suddenly styled/hidden after Confirm; a Class line with a plural that does not exist; Rarity line for a currency.

**Phase to address:** P-RULE.

---

### Pitfall 10: Cancel/Confirm bound to an index or a name instead of a stable handle

**What goes wrong:**
The pending rule is inserted at index 0, but while the picker is open the overlay is still alive: the user (or an auto action) can drag a rule above it, add a section, rename the pick, press Reload/Revert/switch filter, or the sync worker finishes. Cancel then removes the wrong rule or nothing, Confirm applies a state where the picked rule no longer exists, or Reload discards the picked rule and the picker keeps editing a ghost.

**Why it happens:**
The rule list is a flat, index-based, virtualised model; "Cancel removes only the picked rule" sounds like "remove row 0".

**How to avoid:**
- Give the picked rule a runtime handle that survives moves (for a Simple Defences multi-block pick, the `# ff:group` id or an internal id on the whole group); Cancel resolves the handle at click time, removes that rule (all blocks of a group) and nothing else. If the handle no longer resolves (Revert, Reload, filter switch, Apply by another path) the picker closes itself with a status line, it does not edit.
- While the picker is open, either (a) lock the RULES list and CONFIG edits that can invalidate the handle (Reload, Revert, filter switch, Add economy, reorder), or (b) make every such action close the picker first. (a) is simpler to reason about; the overlay's existing popup modality (one popup at a time, dimmed window) is the pattern to copy.
- Cancel is a single revertible edit: it must not touch other pending edits and must leave the "unapplied" indicator correct (the indicator must clear if the pick was the only change; verify by test: open picker, cancel, `unapplied == false`).
- Do not create the pending rule until the picker actually shows (after a successful parse); a failed pick must leave no residue.
- Name edits are cosmetic, never an identifier. `Picked: <base>` repeated picks create duplicates; that is fine, each has its own handle.
- A second pick press while the picker is open: either ignore (message) or replace the pending pick atomically (remove old handle, insert new) in one edit. Pick one and test it.

**Warning signs:**
Cancel deletes a user's rule; Cancel after drag leaves the pick in the file; Confirm after Reload writes nothing but says applied; picker still open after the filter changed.

**Phase to address:** P-CONFIRM (with the handle designed in P-RULE).

---

### Pitfall 11: Simple Defences multi-block picks and `# ff:group` plumbing

**What goes wrong:**
A Simple Defences pick needing n > 1 blocks is written as n consecutive blocks with `# ff:group <id> <k>/<n>` (CLAUDE.md). A picker that builds blocks by hand can emit mismatched copies, a duplicate id, or insert the blocks separately so they are not consecutive; the loader then shows them as "group broken" rules. Cancel removing only block 1 leaves orphans. The type choice itself is derived from the item (Pitfall 8), so a misclassified item writes a wrong, still valid-looking rule.

**How to avoid:**
Reuse the existing model call that a chip click in the editor uses (it already produces the minimal block set and the group id); the picker sets the same state and lets the existing writer do the rest. Treat the group as one unit for insert, Cancel and Confirm. Test: picked Simple Defences rule round-trips through the lossless parser as one rule with `group broken == false`.

**Warning signs:**
"group broken" flag on a fresh pick; two rows for one pick; Cancel leaves one block.

**Phase to address:** P-RULE / P-CONFIRM.

---

### Pitfall 12: The picker's second window breaks the overlay's visibility/focus model

**What goes wrong:**
The overlay deliberately bypasses egui's viewport visibility commands and drives show/hide with raw `ShowWindow` on a cached HWND (win.rs header: winit latches the activate flag; later egui show commands steal focus from the game). A second egui viewport (deferred or immediate) created by the picker re-enters that area:
- egui child viewports are driven by the parent's frames; if the root window is concealed with raw `SW_HIDE` (the common case: the user plays with the overlay hidden and presses the pick chord), the root may stop receiving redraws, so the child never paints, never closes, or closes immediately. The milestone text says the overlay docks on RULES at the same time, so the order must be: reveal overlay, then show picker; verify the first picker frame renders when the overlay was hidden.
- Showing the picker through egui/winit activates it and steals focus from the game; a picker that is visible but not focused sends keys (Escape, Enter) to the GAME (Escape opens the game menu). A picker that took focus but is not visible (exclusive fullscreen; the existing doc says `ff` does not detect it) leaves the game apparently frozen to input until alt-tab.
- Z-order: both windows are `always_on_top`; the picker must sit above the overlay and above the overlay's modal popups, and the overlay's popups (File changed on disk, Unapplied changes) must stay reachable.
- Multi-monitor / DPI: "centred over the game" must use the game's monitor and the game window rect (not the primary monitor, not egui's `monitor_size`), set before the first show so there is no flash on the wrong monitor, and handle negative coordinates (monitor left of primary) and per-monitor DPI 100-200% (the dock code already has `target_monitor`, `monitor_work_area_px`, `monitor_scale` to reuse).
- Egui known defects the overlay already avoids by omission: transparency (#4451/#4446), click-through (#2537), exclusive fullscreen (#4091). Keep the picker opaque, rectangular, no click-through, no rounded transparent corners.
- Taskbar entry: the main window uses `with_taskbar(false)`; the second viewport needs the same or it adds a taskbar button during play.
- Windows' foreground-lock rules: after an async sequence (wait for key release, Ctrl+C, clipboard poll ~hundreds of ms) the process may no longer be allowed to steal focus; the existing code forbids `AttachThreadInput` / fake-key tricks (focus_game doc), so do not add them for the picker. Show without activation first, let the user's first click activate it (the existing reveal contract, D-05/D-06).

**How to avoid:**
- Spike FIRST (before building chips): hotkey -> copy -> show a trivial second window over a windowed-fullscreen game with the overlay hidden, on a two-monitor mixed-DPI setup. Decide between an egui viewport and a raw-Win32-managed second eframe/winit window based on that spike; do not discover it in the last phase.
- Treat the picker like the overlay: opaque, always-on-top, shown without activation, activated by click, hidden/concealed through the same `win` module (never mixed with egui visibility commands), no taskbar button.
- Keys in the picker only act when the picker is the focused window (Escape = Cancel, Enter = Confirm only when focused); never assume focus.
- Accept the pick chord (and the show/hide chord) while the picker is foreground so the user can always dismiss without the tray: add the picker window to the foreground check used by those handlers.
- Hiding the window via the close button hides the picker AND cancels the pick (otherwise a hidden picker holds a pending rule).
- Test list for manual UAT: windowed, windowed fullscreen, exclusive fullscreen (expect: nothing visible; the pick should detect "no visible window" if cheaply possible, else document), two monitors, 125%/150% DPI, game on the secondary monitor.

**Warning signs:**
Picker appears on the wrong monitor or at the wrong size; game stops receiving keys after a pick; Escape opens the PoE2 menu instead of cancelling; flash of an unstyled window; picker never appears when the overlay was hidden; two taskbar buttons.

**Phase to address:** P-WINDOW (spike at the very start of the phase; if the spike fails, the milestone architecture changes, so run it before P-RULE is finished).

---

### Pitfall 13: Confirm = "Apply everything" collides with other pending state

**What goes wrong:**
Confirm runs the normal all-or-none Apply, so it also writes every other pending edit (rules, styles, tiers, hotkey chords, staged economy add/remove, price-source switch). Failure modes:
- A grammar error in an unrelated enabled rule, an invalid tier cutoff, or damaged economy markers refuses the Apply; the user is looking at a modal picker with no way to fix it.
- The changed-on-disk guard refuses (the filter or `styles.json` changed); the "File changed on disk" popup lives in the overlay and must be visible above the picker; Overwrite/Reload there can discard the picked rule.
- The user is surprised that Confirm also saved half-finished unrelated edits.
- A hotkey edit pending in CONFIG makes Confirm register chords (`begin_swap`) as part of the same Apply; if that refuses, the pick is not applied.
- Apply with the in-game reload runs a key sequence that requires modifiers up and the game focusable; Confirm is a mouse click so that holds, but a keyboard Enter on the picker with a held modifier fails the modifier check.

**How to avoid:**
- Preflight when the picker opens and on every change: compute whether Apply would be refused (existing validation entry points) and show the reason in the picker's own status line with the same click-to-jump behaviour; keep Confirm disabled with that reason.
- When other edits are pending, say so on the Confirm button's tooltip ("also applies N other pending changes"), not in a paragraph.
- Refusal keeps the picker open with a clear message; popups raised by Apply (File changed on disk) must render above the picker (stack order Quit, File changed on disk, then the rest per the existing popup rules); Reload/Overwrite choices must re-validate the picked-rule handle (Pitfall 10).
- On success: close the picker, report the existing outcome text, run the in-game reload via the existing path (focus moves to the game; Pitfall 12 on re-activation).
- Never write a second apply path for the picker.

**Warning signs:**
Confirm "does nothing"; picker stays after a refused Apply with no visible reason; pick lost after Overwrite; hotkey swap refusal on a Confirm.

**Phase to address:** P-CONFIRM.

---

### Pitfall 14: Another popup, drag, capture or sync is active when the pick arrives

**What goes wrong:**
A pick arriving while a skinned popup is open (one at a time, dimmed window), a drag-reorder is in progress, the keybind row is capturing a chord (`capture_live_hotkey` hijacks the live chord), the colour picker is open, a text field has focus, Apply/reload/sync is running, or the update installer hand-off is pending. Inserting a rule into the list during a drag shifts indices under the drag; capturing swallows the pick chord as "the new chord".

**How to avoid:**
Gate the pick in one function: `can_start_pick()` returns a reason (or ok); every blocked case shows a status-line message and sends NO Ctrl+C. Conditions: popup open, drag active, capture active, apply/reload in flight (`ReloadSend::is_running`), another pick in flight, picker already open (see Pitfall 10), filter not loaded / game folder missing / filter unusable (the Add-rule paths already refuse these; mirror them), tray Quit in progress. Do the check BEFORE sending Ctrl+C (the sequence is irreversible and replaces the user's clipboard).

**Warning signs:**
Keybind row records the pick chord as the new chord; rows jump during a drag; pick works while Apply is running and the result is lost.

**Phase to address:** P-HOTKEY / P-CONFIRM.

---

### Pitfall 15: Icon atlas ships silently empty, or fights the release pipeline

**What goes wrong:**
The atlas is extracted from the author's local PoE2 install and "ships beside `ff.exe` rather than embedded". The release pipeline (`release.yml`) builds from the git checkout on GitHub runners, which have no game install. If the atlas is git-ignored or forgotten, CI builds a valid installer without it, and because the picker has a graceful fallback icon, nobody notices until users complain. Other packaging misses: `installer/ferrisfilter.iss` ships `ff.exe` + `LICENSE.txt` only; `package.sh` builds the zip from the same list; `ff --quit` and uninstall handle only known files; the "Check for updates" flow reinstalls from the setup exe so the atlas must be in it.

**Why it happens:**
Optional runtime asset + graceful fallback = no failing test. The overlay's "no files beside the exe" principle (v0.7: everything compiled in, per-user folder in `%APPDATA%`) is now broken on purpose; code that resolves paths from `current_exe()` has no existing helper (the old walk-up was removed: "no walk-up from the exe").

**How to avoid:**
- Decide where the atlas lives in git (committed under `assets/` like `assets/poe2/`, or a pinned release asset the workflow downloads) and make `installer/release-check.sh` FAIL when the atlas, the index and the notice file are missing or the index version does not match the image. A fallback-only release must be a deliberate action, not an accident.
- Resolution: exe-relative (via `current_exe().parent()`), with an explicit dev override (env var like `FERRISFILTER_ATLAS_DIR` or `CARGO_MANIFEST_DIR`/`assets/` in debug builds); screenshot mode and tests use a fixture atlas, never the real one. Do not use the working directory.
- Installer + zip: add atlas, index and notice to `[Files]` and to `package.sh`; `installer/verify-exe.sh` (or a sibling) checks them in the staged dist.
- Atlas versioning: index and image carry the same version/hash; a mismatch or a corrupt/partial file means "no atlas" (fallback icon for everything) plus one warning, never a panic or a wrong icon for a base.
- Per-base fallback: a base not in the index shows the fallback icon sized by the parsed item footprint if known, else 1x1; the picker keeps working (explicit milestone requirement; test it).
- Repo size: a multi-megabyte PNG regenerated each game patch grows `.git` permanently. Quantise/palettise the PNG, deduplicate shared art by art path, commit it on milestone boundaries only (as the milestone says: "refreshing after a game update means a new release"), and consider whether a release-asset download in CI is cleaner than committing. Decide before the first commit of the file.

**Warning signs:**
`dist/` zip with no atlas; picker shows only the fallback icon on a fresh install; `git count-objects -vH` jumps after an atlas commit; `cargo test` depends on a file that CI does not have.

**Phase to address:** P-ATLAS (format, packing, version), release gates in P-ATLAS with a final check in P-RELEASE.

---

### Pitfall 16: Atlas packing and GPU texture limits

**What goes wrong:**
- **Max texture side:** egui uploads each texture to the GPU; its integration reports `max_texture_side`, and an image larger than the device limit is rejected or crashes (backend dependent; LOW on the exact behaviour in eframe 0.36, verify by test). Typical safe values are 4096 on old integrated GPUs, 8192 or 16384 on modern ones. A single 8192x8192 atlas works on the author's machine and fails on someone's older laptop.
- **Memory:** a 4096x4096 RGBA texture is 64 MB of VRAM (+33% with mipmaps); the skin loads textures with LINEAR + mipmaps. 8192x8192 is 256 MB.
- **Bleeding:** with LINEAR filtering and mipmaps, neighbouring icons bleed into each other at cell edges. The skin already paints art "by its opaque box" to dodge transparent gutters; pack each icon with 2 px of transparent padding (or edge extrusion) and compute UVs from the inner rect.
- **Variable icon sizes:** inventory icons span 1x1 to 2x4 (and larger for some items like quivers/staves in 2x4/ 1x3, belts 2x1, etc). A uniform grid sized for 2x4 wastes most of the sheet and a grid sized for 1x1 clips the rest. Use a rect packer (shelf/skyline) and store `(x, y, w, h)` per base in the index, plus the inventory footprint (w, h in cells) so the picker can scale consistently.
- **Scaling:** icons are drawn at fractional DPI; snap to whole pixels like the nine-slice painter, or they shimmer.
- **Load time:** decoding a large PNG on the UI thread hitches the first picker frame; decode on a worker the first time it is needed (not at startup, nothing may be loaded at launch per the "launch writes nothing, no start-up network" style), upload once, keep.

**How to avoid:**
Split into pages of at most 2048-4096 per side (index records page id), query `max_texture_side` at runtime and refuse/ fall back instead of uploading an oversized page, pad cells, and keep the format boring (PNG, RGBA8; `image` is already built with only the `png` feature, so a WebP/DDS atlas would add a decoder dependency: avoid unless size demands). Unit-test the packer (no overlaps, all inside the page, padding respected, deterministic order so regenerating does not churn the file).

**Warning signs:**
Panic or black texture on a particular GPU; icons with coloured fringes; atlas file megabytes larger than expected because duplicate art was stored per base; first picker open stutters.

**Phase to address:** P-ATLAS (packer and limits), P-WINDOW (lazy load).

---

### Pitfall 17: `ff-art` extraction fragility and GGG art licensing

**What goes wrong:**
- `ff-art` depends on the nightly-only `poe_data_tools` library reading the Steam install; each game patch can change bundle/index/dat schemas (the repo already pins a floating nightly and notes "set a dated nightly if a new one breaks"). Base-type tables (BaseItemTypes -> visual identity -> art path, plus width/height) are a different dat set from the UI art extracted so far and add schema risk. Many bases share art; unique items have their own art that is not the base's.
- Some bases have no inventory art (quest, internal); some art is atlased by the game; icon colour/alpha comes from block-compressed DDS where `image-extras` needs the right format support.
- Licensing: the repo is GPL-3.0-or-later; the art belongs to GGG. The existing posture is credit in README Credits, "replaced if they object". Shipping ~1,000+ inventory icons is a bigger surface than ~40 UI pieces, and in an installer. I could not verify the current wording of GGG's fan-content/third-party tool policy on redistribution of game art in this pass (LOW); the planning docs say the policy and notice must be read once before the first atlas commit.

**How to avoid:**
- Keep the extraction deterministic (stable ordering, no timestamps) and gate with a `ff-art info`/`list`-style sanity output: count of bases, count with art, count of duplicates collapsed. Fail loudly if the base count drops sharply (schema drift) instead of shipping a near-empty atlas.
- Add a notice file next to the atlas (milestone requirement), README Credits line (author writes it, agents keep it accurate), and the same "GGG's art, credited, replaced if they object" statement already used in PROJECT.md. Ship a build that works without the atlas (fallback icon) so removal on request is a one-line change.
- Do not extract more than needed (inventory icons only; no skill-gem icons, passive art, or full sheets: the minimap atlas precedent keeps committed files small and purposeful).
- Keep `ff-art` a non-default workspace member: root `cargo build/test` must never need the game install.

**Warning signs:**
`ff-art` panics after a patch; base count differs wildly between runs; CI needs the game folder; atlas has icons for bases that no longer exist.

**Phase to address:** P-ATLAS; licence/notice text review in P-RELEASE.

---

### Pitfall 18: Clipboard history and cloud-clipboard pollution

**What goes wrong:**
Every clipboard write we make (the restore, and the reload's `/reloaditemfilter`) is recorded by Windows clipboard history (Win+V) and, if enabled, synced across the user's devices. A pick makes the game write the item text (not under our control) and then we write the saved text back, so the user's history gains an item entry and a duplicate of their previous content on every press. Third-party clipboard managers (Ditto, ClipClip) do the same and may also hold the clipboard open (Pitfall 2).

**How to avoid:**
- For OUR writes (restore, and optionally the existing reload command), also set the documented opt-out formats: register `ExcludeClipboardContentFromMonitorProcessing` and `CanIncludeInClipboardHistory` / `CanUploadToCloudClipboard` with a DWORD value 0 on the same clipboard open (Microsoft documents `ExcludeClipboardContentFromMonitorProcessing` as excluding the content from history and cloud sync, and the other two as per-format controls; MEDIUM, the full wording for the value-1 case was not retrieved). Supply a real 4-byte HGLOBAL rather than a null handle: an AutoHotkey example uses a null handle, but a null handle means delayed rendering, which our owner window would have to answer.
- We cannot stop the GAME's own write from being recorded; do not promise it. Restoring the user's text puts their original content back as the newest entry, which is the desired end state.
- Do not add a setting for this; keep the Config tab text-light.
- Keep it behind the safe wrapper in `win.rs` (the only module allowed raw Win32, every `unsafe` with a `// SAFETY:` comment, and the isolation/guard tests pattern).

**Warning signs:**
Win+V history fills with item text and duplicates; a clipboard manager shows two items per pick.

**Phase to address:** P-CAPTURE (low priority; do it with the restore work, drop it if it threatens the schedule).

---

## Moderate Pitfalls

### Pitfall 19: Clipboard restore only handles Unicode text
**What goes wrong:** Non-text clipboard (image, copied files, rich text with formats) is not saved; after a pick the user's clipboard becomes the game's item text or empty. The existing reload has the same documented trade-off.
**Prevention:** Keep the trade-off and the wording; do not attempt full multi-format restore in this milestone (formats with delayed rendering and handle ownership make it fragile). Decide: restore when we saved text; leave the item text on the clipboard when we saved nothing (do not clear), which is less destructive than `clear_clipboard`.
**Phase:** P-CAPTURE.

### Pitfall 20: Picker input and the global show/hide chord
**What goes wrong:** While the picker is open, the show/hide hotkey toggles the overlay (hiding the docked RULES preview) or the close button hides it while the pick is pending.
**Prevention:** Decide the picker's modality: show/hide while a pick is open either does nothing or cancels the pick; test both chords with the picker foreground.
**Phase:** P-WINDOW.

### Pitfall 21: Data-driven chip list becomes an untestable pile of closures
**What goes wrong:** The author will "add or remove picker entries" after the POC. A hand-written `match` per chip in the UI makes every change touch parser, state, rule emission and UI.
**Prevention:** One table (`PickProp { key, label, available(item) -> bool, levels(item) -> Vec<Level>, apply(level, rule) }`) used by the UI, the summary line and the emitter, with a test that every table entry round-trips through the grammar gate for a sample item. Cycling order and the "strictest first" default live in the table, not the widget.
**Phase:** P-RULE.

### Pitfall 22: Live preview in RULES while the picker is open
**What goes wrong:** Each chip click rewrites the pending rule; with the virtualised list and cached offset table, a changing row height or index mid-frame produces flicker, wrong scroll offset or an expanded row jumping. The name field "editable" while the picker also edits the same rule creates two writers.
**Prevention:** One owner of the pending rule's content (the picker state); the RULES row for it is read-only while the picker is open (as economy rows are), the name edit lives in the picker, or edits flow through the same model call. Keep the list scrolled to top on open.
**Phase:** P-WINDOW / P-CONFIRM.

### Pitfall 23: Settings key and schema additions break old files
**What goes wrong:** `pick_hotkey` in `ff-settings.json` must obey the same all-or-none Apply write, unknown-key preservation, invalid-value warning/fallback, and "an unusable settings file refuses an Apply carrying a chord edit". A new key written by 0.8 and read by 0.7.2 is ignored (fine), but a wrong type must not break the reload toggle (the file-wide "unreadable means reload off" rule).
**Prevention:** Copy the `hotkey` handling and its tests (including the isolation guard `FERRISFILTER_HOME`/`FERRISFILTER_GAME_DIR` pinning on every spawn); add the new key to the CLAUDE.md `ff-settings.json` row at Release Review (author-reviewed, in-milestone bugs not mentioned).
**Phase:** P-HOTKEY.

### Pitfall 24: Screenshot mode and tests reach real folders or real clipboard
**What goes wrong:** Tests that run the capture plan against the real clipboard or real `SendInput`, or that locate the real atlas, break CI and can inject keys into whatever window is focused on the dev machine.
**Prevention:** Keep the pure-plan/`InputSink` split so every test uses fake sinks (the `WinSink` is "never constructed in tests"); add a `--picker` style option to the debug-only `--screenshot` mode with an injected item text and a fixture atlas so README screenshots in Release Review are reproducible; extend `tests/isolation_guard.rs` if new env paths are added.
**Phase:** P-PARSE / P-WINDOW / P-RELEASE.

### Pitfall 25: Documentation drift in CLAUDE.md and README
**What goes wrong:** CLAUDE.md's repository table is the project's reference and is long; the new hotkey, settings key, atlas files, installer contents and `ff-art` subcommand all need rows, while the README/CHANGELOG are the author's. In-milestone fixes must not leak into them.
**Prevention:** Collect the doc deltas as a list during the milestone; apply in P-RELEASE under the Milestone Close-out rules (no mention of bugs introduced and fixed inside the milestone).
**Phase:** P-RELEASE.

---

## Minor Pitfalls

### Pitfall 26: Item footprint for the fallback icon
A base missing from the atlas has no footprint. Store `(w, h)` per base in the index and, when absent, derive from `Item Class` defaults or draw a 1x1 generic icon. Prevention: unit-test the fallback path with a fake index.

### Pitfall 27: Key repeat of the pick chord
Holding the chord can repeat `WM_HOTKEY`; while one worker is in flight, drop extra events and drain the receiver after the worker finishes so a stale event cannot start a second pick (same drain-always comment as the show/hide handler).

### Pitfall 28: Status wording drifts into walls of text
The overlay UI is deliberately not texty (memory note). Picker hints belong in tooltips and one status line; error reasons are single sentences in ASCII, matching the `apply::REASON_*` pattern.

### Pitfall 29: Drag in progress at pick time clears row expansion
Any new row inserted at the top while a row is expanded or a drag is armed changes expansion state ("any expanded row collapses when a drag starts"); on pick, set the expansion explicitly (the new rule expands, others collapse) through the same state API as `+ Add rule`.

### Pitfall 30: Item names with quotes or non-ASCII
Unique/magic names can contain apostrophes and accents; `BaseType` strings are quoted. Escape/validate through the existing quoted-list writer rather than formatting by hand; reject a base containing `"` with a clear message.

---

## Technical Debt Patterns

| Shortcut | Immediate Benefit | Long-term Cost | When Acceptable |
|----------|-------------------|----------------|-----------------|
| Reuse `reload_steps()` / `RestoreClipboard` for the pick | Less new code | Fails on the hotkey's own modifiers; clears non-text clipboards on a no-op pick | Never |
| Copy-paste `HotkeyRuntime` for a second chord | Fast | Two sets of swap/rollback logic, two ways to be half-applied | Never; generalise to a table |
| Write the picked rule as raw text instead of through the rule model | Quick POC | Grammar gate, `# ff:style`, groups, defence unions all diverge | POC spike only, deleted before P-RULE ends |
| Hard-code the chip list in the widget | Fast POC | Author's "add or remove entries" becomes a multi-file change | Spike only |
| Embed the atlas with `include_bytes!` | No path resolution, no installer change | Contradicts the milestone decision; big exe; atlas refresh = exe rebuild | Never (milestone says beside the exe) |
| One huge atlas page | Simple UVs | Fails on old GPUs, large VRAM | Never; cap the page side |
| Regenerate and commit the atlas every patch | Always current | Repository bloat | Only at milestone boundaries |
| Skip the fixtures, test the parser on two hand-typed items | Quick | Silent breakage on real text, CRLF, magic items | Never |
| English-only detection with no message | Less code | Garbage chips for other languages | Never; show the message |

## Integration Gotchas

| Integration | Common Mistake | Correct Approach |
|-------------|----------------|------------------|
| PoE2 Ctrl+C | Sending while Ctrl+Shift are held; assuming immediate clipboard write | Wait for physical release; poll sequence number with a ceiling; never re-send |
| Windows clipboard | `OpenClipboard` without a retry/owner; clearing a non-text clipboard on restore | Owner window always; longer read retry; restore only when text was saved and nobody wrote since |
| Windows clipboard history/cloud | Ignoring opt-out formats on our own writes | Add `ExcludeClipboardContentFromMonitorProcessing` (+ the two per-format DWORDs) on our writes |
| `global-hotkey` 0.8 | Registering from a worker thread; assuming one event per frame; assuming no key repeat | Main thread only; drain all events; one in-flight worker; verify repeat behaviour |
| `RegisterHotKey` semantics | Believing the foreground gate leaves the chord free in other apps | Chord is consumed system-wide; document or register on foreground only |
| egui multi-viewport | Mixing egui visibility commands with the raw `ShowWindow` module | Keep one visibility mechanism (`win.rs`); spike the child window with the root hidden |
| egui/wgpu/glow textures | One oversized atlas; no padding | Pages <= 4096 (query `max_texture_side`), 2 px padding, rect packer |
| `ff-art` / `poe_data_tools` | Treating a successful run as a correct atlas | Count/sanity checks, deterministic output, failure on a collapse in base count |
| Inno Setup / `package.sh` / `release.yml` | New files not listed, fallback hides the omission | Add to `[Files]`, `package.sh`, `release-check.sh` (fail if missing) |
| `config.json` classes / `classGroups` | Using text labels directly; treating `classGroups` as consumed by the compiler | Mapping table verified against the overlay's class picker source |
| `ff-settings.json` | Writing outside the all-or-none Apply; dropping unknown keys | Same path as `hotkey`; preserve unknown keys |

## Performance Traps

| Trap | Symptoms | Prevention | When It Breaks |
|------|----------|------------|----------------|
| Decoding the atlas on the UI thread | Hitch when the picker opens | Worker decode on first use, then cache | > ~2 MB PNG |
| Re-parsing / re-emitting the rule every frame while chips are idle | Fans, redraw load while a game runs | Recompute on change only; repaint on input | Any time the picker stays open during play |
| Polling `GetAsyncKeyState` / clipboard on the UI thread | Frame drops, missed events | Do the wait/poll on the worker (as `ReloadSend` does), notify the UI when done | Slow release (hundreds of ms) |
| Base matching by scanning the full base list per magic item | Noticeable delay if naive | Sort/index by length once at atlas load | Thousands of bases (negligible if indexed) |
| Uploading every atlas page at once | VRAM spikes | Upload pages lazily by first use | Low-VRAM GPUs |

## Security Mistakes

| Mistake | Risk | Prevention |
|---------|------|------------|
| Logging clipboard text (user's saved text or item text) | Leaks private clipboard content to logs/status | Never log; keep the existing "returned to the caller only" contract |
| Sending keys without verifying the foreground window | Keys land in another app (browser, chat, password field) | Title AND process check, immediately before the key group, abort on mismatch |
| Treating clipboard text as trusted input | A crafted clipboard (any app) forged as an item produces a rule | It only becomes a pending, reviewable rule; escape quotes and strip control chars/newlines in names and base strings |
| Loading the atlas/index from a user-writable relative path | A hostile file replaces art or crashes the parser | Resolve beside the exe, validate index bounds against the image size, never panic on malformed index |
| Elevating just to match the game's privilege | Larger attack surface | Document same-privilege guidance only; never request elevation |
| Weakening the single-instance / hotkey release on Quit | Stale chord registrations | Release both chords on tray Quit (extend `release()`), test it |

## UX Pitfalls

| Pitfall | User Impact | Better Approach |
|---------|-------------|-----------------|
| Strictest-first chips with no preview of what the rule means | "Picker made a rule that never matches" | One-line plain-English summary under the chips; first chip cycling is obvious |
| Silent failure on "nothing copied" | User thinks the hotkey is broken | Status line message with the two likely causes (no item under cursor, game elevated), no retry |
| Confirm that also saves unrelated edits without saying so | Surprise writes | Tooltip/count on Confirm; disabled with a reason when Apply would be refused |
| Picker steals focus then input goes to the game (or the reverse) | Escape opens the game menu, or game appears frozen | Show without activating; keys only when focused; always-available dismiss chord |
| Picker covers the item the user is hovering | Cannot see what was picked | Centre on the game window but keep the item's icon and name in the picker header |
| Cancel leaves the overlay on RULES with the stale expanded row | Looks like nothing changed or state is odd | Cancel restores the prior tab/expansion/scroll state it changed |
| Tooltip-less greyed chips | Users do not know why a chip is missing (e.g. no rarity for currency) | Tooltip explaining the absence |
| Fallback icon with no hint | User thinks the base is wrong | Small caption or tooltip: "No icon for this base in this release" |

## "Looks Done But Isn't" Checklist

- [ ] **Pick hotkey:** works with slow and fast releases and every release order; verify no stuck Ctrl/Shift/Alt after 50 presses.
- [ ] **Capture:** no-item-under-cursor, chat-open, elevated-game and clipboard-manager-holding-clipboard cases each end in a clear status line and an unchanged user clipboard (verify non-text clipboard survives a no-op pick).
- [ ] **Gate:** pressing the chord in a browser tab titled "Path of Exile 2" sends nothing.
- [ ] **Two chords:** changing either chord via Apply is all-or-none; same chord for both is refused; Quit releases both; a pick chord conflict falls back with a warning.
- [ ] **Parser:** every captured sample category (normal, magic, rare, unique, unidentified, corrupted, currency, gem/uncut, waystone, charm/flask, jewel, quest) has a fixture with CRLF; unknown lines do not fail; non-item text is rejected.
- [ ] **Class/Base mapping:** every emitted `Class` value exists in `config.json` lists; every `BaseType`/`Class` uses `==`.
- [ ] **Zero-condition rule:** Confirm is disabled; no tautological rarity form appears in the cycle.
- [ ] **Simple Defences:** multi-block pick round-trips as one rule, Cancel removes the whole group.
- [ ] **Cancel:** removes only the picked rule after drags/renames; leaves other pending edits and the `Unapplied` indicator correct; a Reload/Revert/filter switch closes the picker.
- [ ] **Confirm:** refused Apply (grammar error, file changed on disk, hotkey swap refusal) keeps the picker open with a visible reason and a reachable popup.
- [ ] **Window:** picker appears with the overlay hidden, on the game's monitor, at 100/150/200% DPI, with no taskbar button; Escape cancels only when the picker is focused.
- [ ] **Atlas:** fresh install (installer and zip) contains the atlas, index and notice; `release-check.sh` fails without them; missing/corrupt atlas yields fallback icons without panics; no page exceeds `max_texture_side`.
- [ ] **Fallback base:** a base not in the index still produces a usable pick.
- [ ] **Repo:** atlas committed once, size recorded in the plan; `ff-art` never required by `cargo build`/`cargo test`.
- [ ] **Docs:** CLAUDE.md rows for the new settings key, hotkey, atlas and `ff-art` command; README Credits accurate; no in-milestone bug mentioned outside `.planning/`.

## Recovery Strategies

| Pitfall | Recovery Cost | Recovery Steps |
|---------|---------------|----------------|
| Stuck modifier after a pick | LOW | Ship the wait-for-release step; remove any synthetic key-up of user keys |
| Parser breaks after a patch | LOW | Unknown-line tolerance means chips degrade; add the new sample as a fixture, patch the field |
| Atlas missing from a release | MEDIUM | Ship a patch release (atlas is not embedded); add the release-check gate |
| Atlas rejected by GGG / policy change | MEDIUM | Remove atlas + notice; fallback icon already works; one release |
| Second-window architecture fails the spike | HIGH | Switch to a raw-Win32/second eframe window or a pop-out panel inside the docked overlay; cheaper if found before P-RULE |
| Cancel removed the wrong rule | LOW | Revert (per tab) restores; fix by moving to the stable handle |
| Chord shadows another app's shortcut | LOW | Rebind in Config; consider foreground-only registration in a later release |
| Wrong rule shipped to user filter | LOW | `.ffbak` first-write backup, Revert/Reload; fix emission, add property test |

## Pitfall-to-Phase Mapping

| Pitfall | Prevention Phase | Verification |
|---------|------------------|--------------|
| 1 Held modifiers | P-CAPTURE | Plan-invariant test + manual slow/fast press matrix |
| 2 Stale/wrong clipboard | P-CAPTURE | Fake-sink tests for no-change, wrong text, busy clipboard; manual no-item case |
| 3 Wrong foreground gate | P-HOTKEY / P-CAPTURE | Test that a title-only match is refused; manual with browser tab |
| 4 Elevated game | P-CAPTURE | Message text test; manual with elevated game |
| 5 ToS posture | P-CAPTURE | Test: exactly one `Chord(Ctrl, C)`, no retry |
| 6 System-wide chord | P-HOTKEY | Decision recorded; in-game keybind check |
| 7 Second chord plumbing | P-HOTKEY | Fake registrar tests for two-chord swap/rollback/startup fallback |
| 8 Parser | P-PARSE | Fixture corpus snapshots, CRLF, fuzz cases |
| 9 Rule too broad/narrow | P-RULE | Grammar gate + evaluator property tests; zero-condition refusal |
| 10 Cancel/Confirm handle | P-RULE / P-CONFIRM | Tests: drag/rename/reload/revert then Cancel |
| 11 Defence groups | P-RULE / P-CONFIRM | Round-trip through the lossless parser |
| 12 Second window | P-WINDOW (spike first) | Manual matrix: hidden overlay, DPI, monitors, fullscreen modes |
| 13 Apply collisions | P-CONFIRM | Refusal-path tests (grammar, disk change, chord) |
| 14 Pick during popup/drag/capture | P-HOTKEY / P-CONFIRM | `can_start_pick()` table test |
| 15 Atlas shipping | P-ATLAS | `release-check.sh` fails without atlas; dist contents check |
| 16 Texture limits | P-ATLAS / P-WINDOW | Packer tests; runtime `max_texture_side` guard |
| 17 Extraction fragility, licensing | P-ATLAS / P-RELEASE | Count sanity gates; notice + README Credits review |
| 18 Clipboard history | P-CAPTURE | Manual Win+V check |
| 19-30 | Phases as listed above | Per-item tests/checks |

## Sources

- Codebase (HIGH): `src/overlay/chat.rs` (reload plan, modifier checks, restore guard, one-click-one-command rule), `src/overlay/hotkey.rs` (single-chord runtime, swap/rollback, thread affinity), `src/overlay/win.rs` (foreground check by title only, `find_game_window` title+process, `send_batch`/UIPI note, clipboard wrappers with 5 x 10 ms open retry, raw-Win32 visibility rationale), `src/overlay/app.rs` (single `try_recv` hotkey poll), `src/overlay/mod.rs` (always-on-top, no taskbar, avoided egui defects), `src/overlay/chord.rs` (`RESERVED`), `CLAUDE.md`, `.planning/PROJECT.md`.
- GGG forum, "What a macro is allowed to do in Path of Exile" and related threads, quoted via search results (MEDIUM): https://www.pathofexile.com/forum/view-thread/2077975/page/16 ; one action per key press, a single chat message/command counts as one. No source found addressing Ctrl+C item-copy tools specifically.
- Exiled Exchange 2 quick start (MEDIUM): https://kvan7.github.io/Exiled-Exchange-2/quick-start (the game copies the item text on Ctrl+C; defaults Ctrl+D, Ctrl+Alt+D, Alt+W, Shift+Space); stash search page https://kvan7.github.io/Exiled-Exchange-2/stash-search.html (F2 default, Shift+Space widget).
- Mobalytics PoE2 hotkeys guide (MEDIUM): https://mobalytics.gg/poe-2/guides/hotkeys (Ctrl+F jumps to search boxes; no Ctrl+Shift+F mentioned).
- Microsoft clipboard formats (MEDIUM, wording partially retrieved): https://learn.microsoft.com/en-us/windows/win32/dataxchg/clipboard-formats (`ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory`, `CanUploadToCloudClipboard`); AutoHotkey example using the formats: https://www.autohotkey.com/boards/viewtopic.php?p=432095
- Sidekick defaults (LOW, search snippets only): https://1v9.gg/definitions/path-of-exile-2/sidekick-guide
- EE2 / Awakened PoE Trade modifier handling around their hotkey copy (LOW, recalled from memory of their source; not re-verified in this pass).
- Not verified (LOW, flagged inline): PoE2 Ctrl+C field names for waystone tier / unidentified tier / sockets, whether PoE2 still prefixes "Superior", `global-hotkey` 0.8 key-repeat behaviour, exact eframe 0.36 behaviour on an oversized texture, GGG's current wording on redistributing game art.

---
*Pitfalls research for: item picker (hotkey copy, clipboard parse, atlas, second window, pending rule) in FerrisFilter v0.8.0*
*Researched: 2026-12-06*

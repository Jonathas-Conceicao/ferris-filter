# Phase 53: Pick Hotkey and Capture - Context

**Gathered:** 2026-12-06
**Status:** Ready for planning

<domain>
## Phase Boundary

A second global chord (default `Ctrl+Shift+F`) that, with Path of Exile 2 in front, sends exactly one
Ctrl+C to the game and returns the hovered item's text to the UI thread, restoring the user's
clipboard. Includes the CONFIG keybind row, `pick_hotkey` in `ff-settings.json` and the two-chord
Apply. The picker UI itself is Phase 55; here a successful pick only shows a status message.

</domain>

<decisions>
## Implementation Decisions

### Registration and gate
- Registered system-wide like show / hide (always while `ff` runs), but it ACTS only when PoE2 itself
  is the foreground window (title AND `PathOfExile*` process image, `find_game_window` +
  `game_is_foreground`), checked in the handler and again right before the keys go out. Pressed
  elsewhere it sends no key and the status line says why.
- Pressed while the overlay (or picker) is in front: no key; status `Hover an item in game, then
  press <chord>`.
- The keybind row's tooltip says the chord is taken system-wide while ff runs (e.g. Find in Files in
  editors) and can be changed.
- One registrar with slots (`toggle`, `pick`) generalising `HotkeyRuntime`; drain the receiver and
  dispatch by id. Apply registers both new chords first, all or none, with rollback; the two chords
  must differ (`Same as Show / hide` refusal on the button); Quit releases both.
- While a keybind row is capturing, a press of either live chord is taken as the captured chord.

### CONFIG and settings
- Second row in the Overlay section, `Pick item` (label at planner's discretion, short), same game
  keybind button, capture flow, refusal labels, reserved list.
- The Overlay heading's single Reset to defaults restores BOTH chords as one pending edit (greyed
  only when both are already default).
- `pick_hotkey` key in `ff-settings.json`, same validation / start-up fallback / warning /
  unknown-key preservation / "unusable settings file refuses an Apply with a chord edit" rules as
  `hotkey`. Debug screenshot gets `--pick-hotkey <chord>` alongside `--hotkey`.

### Capture
- Own step plan beside `reload_steps()` in `chat.rs` (not a reuse of it): wait (≈600-800 ms max)
  for the chord's keys to be physically released (never synthesise key-ups); re-check foreground;
  save clipboard text + `clipboard_sequence()`; send one `Chord(Ctrl, C)` (never Ctrl+Alt+C); poll
  every ~48 ms up to ~800 ms until the sequence changed AND the text starts with `Item Class:` (or a
  gem's `Rarity: Gem`); restore the saved text only when there was saved text and the sequence still
  equals the post-copy value; a pick that copied nothing never touches the clipboard. No retry.
- Test: exactly one `Chord(Ctrl, C)` per press, with the fake `InputSink`.
- `can_start_pick()` refuses before any key while a popup, a drag, a keybind capture, an Apply /
  in-game reload, another pick or no loaded filter is active; one pick in flight, extra presses
  dropped.
- Status messages for: not in game, keys still held (`Release the pick keys, then press again`),
  nothing copied (no item under the cursor, chat open, or an elevated game), non-English / not an
  item.
- Worker thread; result polled on the UI thread next to the reload poll; glue in its own file
  (e.g. `src/overlay/app/picker_glue.rs`) to keep `app.rs` merges small.
- Until Phase 55: a successful pick shows a short parsed summary in the status line (temporary). If
  Phase 52's parser is not merged yet (parallel worktrees), show `Copied <Item Class> item` from the
  first lines; Phase 55 wires the real parser.

### Claude's Discretion
- Exact timings within the ranges, message wording (short, game-like), row label.

</decisions>

<code_context>
## Existing Code Insights

Read `.planning/research/ARCHITECTURE.md` (hotkey + capture flow, `app.rs:3920-3941` single
`try_recv`, reload poll `app.rs:4121`), `PITFALLS.md` (#1-7, 14, 27), `STACK.md` (Ctrl+C mechanism).

### Reusable Assets
- `src/overlay/hotkey.rs`, `chord.rs` (`RESERVED`, parsing), `chat.rs` (step plan, InputSink, clipboard
  restore), `win.rs` (`send_chord`, `clipboard_sequence`, `read_clipboard_text`, `modifiers_held`,
  `find_game_window`), `config_view.rs` (keybind row), `apply_all.rs` (chord in Apply), settings code
  for `hotkey`.

</code_context>

<specifics>
## Specific Ideas

None beyond the decisions; follow the show / hide chord's look and behaviour exactly.

</specifics>

<deferred>
## Deferred Ideas

- Registering the pick chord only while the game is in front (Future).

</deferred>

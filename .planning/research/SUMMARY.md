# Project Research Summary

**Project:** FerrisFilter, milestone v0.8.0 Item Picker
**Domain:** Windows egui overlay over a running game: hover an item, copy it with Ctrl+C, and turn it into a loot-filter rule with strictness chips.
**Researched:** 2026-12-06
**Confidence:** MEDIUM. Integration points and the icon pipeline are HIGH; the PoE2 item text and second-window behaviour need a spike and real samples.

The details are in STACK.md, FEATURES.md, ARCHITECTURE.md and PITFALLS.md. The v0.7-era research is in `_archive-pre-v0.8/`.

## Executive Summary

The picker is a thin front end over machinery FerrisFilter already has:

- A second global chord (`Ctrl+Shift+F`) starts one worker. It sends a single plain Ctrl+C to the game, then reads and restores the clipboard the way `chat.rs` does for the reload.
- A pure parser turns the English item text into an `Item`.
- A data-driven entry table turns the `Item` into chips, each a strict-to-off ladder.
- The chosen stages are written as an ordinary pending rule at the top of RULES, through the existing `RowAction` path.
- Confirm is the existing `run_apply`; Cancel deletes that one rule.

Almost nothing new is needed at runtime: the only dependency change is `image`'s pure-Rust `webp` decode feature. There are no new `windows-sys` features, and the project stays on eframe 0.36.1 (do not move to 0.38).

Two unknowns cannot be settled by reading, so both are Phase 1 spikes:

- **The second centred window.** An egui immediate viewport over a windowed-fullscreen game on Windows is unproven. If it fails, the author-approved fallback is to draw the picker inside the docked window.
- **Ctrl+C on a ground item.** It is not known whether PoE2 copies a hovered ground item. If it does not, the picker still works from inventory, stash and tooltips, and the milestone goal narrows to those.

The main correctness risks are these:

- The hotkey fires while Ctrl+Shift are still held, so capture must wait for their release and must never synthesise key-ups.
- "The clipboard changed" must not be read as "an item was copied".
- The pick works only while the game itself is in front, checked by window title and process name.
- The rule is built through the rule model and tracked by a stable block id, never by index or name.
- Confirm is disabled while the rule has no conditions.
- The icon art is GGG's: it ships as separate files beside the exe with a notice and a credit, and the picker works without it.

## Conflicts Resolved

**Icon storage: an atlas PNG (ARCHITECTURE) or a WebP blob pack (STACK).** Use the WebP pack.

- It is three files: `item-icons.pack` (concatenated lossy WebP q85 blobs at 64 px per inventory cell), `item-icons.json` (the index) and `ITEM-ICONS-NOTICE.txt`.
- The pack is about 11 MB for about 2750 unique icons; the same icons as PNG are about 39 MB.
- The picker shows one icon per pick, so a texture atlas only adds cost: about 90 MB of decoded RGBA, GPU page limits and a decode of the whole file. The pack decodes one blob, and bases that share art share a blob.
- Decoding is pure Rust (`image` with `webp`), so the static-CRT exe stays free of C code. The C encoder (`webp` 0.3) is used only in `ff-art`.
- The counts come from a prototype run on the author's install: 5075 named bases, 4637 distinct names.
- The author should look at a contact sheet before accepting q85, and move to 78 px per cell only if the icons look soft at 200% DPI.

**Foreground gate.** The pick chord works only while the game is in front.

- The game is found with `find_game_window()` (title and a `PathOfExile*` process image, not our own pid) plus `game_is_foreground`. This is checked in the hotkey handler and again inside the capture plan, just before keys are sent.
- If the overlay, the picker or a browser is in front, no key is sent and the status line says why. The pick path never calls `focus_game`.
- The show / hide chord keeps `foreground_is_game_or_overlay`, which must also accept the picker's window handle.

**Default style.** `unchanged`, written as `# ff:style <id> unchanged`, so a Confirm with no other change just shows the item.

**Hotkey managers.** Use one registrar with a slot table, `Hotkeys { toggle, pick }`, generalising `HotkeyRuntime`.

- The receiver is drained with `while let` and each event is dispatched by id.
- Apply registers both new chords first and rolls back all or none.
- The two chords must differ, and Quit releases both.
- While a keybind row is capturing, a press of either live chord counts as the captured chord.

**Clipboard handling.** There is no sentinel and the clipboard is never cleared.

1. Save the clipboard text and snapshot `clipboard_sequence()`.
2. Send one Ctrl+C.
3. Poll every ~48 ms, for at most 500-1000 ms, until the sequence has changed AND the text starts with `Item Class:` (or is a gem's `Rarity: Gem` text). Never fall back to the old clipboard.
4. Restore the saved text only if there was any and the sequence still equals the post-copy value.

Do not reuse `reload_steps()` or `RestoreClipboard` as they are: their clear branch would destroy a non-text clipboard when the pick copied nothing.

**Held modifiers.**

1. Poll for up to ~600-800 ms until Ctrl, Shift, Alt and the chord's key are physically up.
2. Re-check the foreground window.
3. Send a plain Ctrl+C.

Never synthesise key-ups and never send Ctrl+Alt+C. If the keys stay down, the status line reads "Release the pick keys, then press again".

**Picker focus.** The picker opens without taking focus, and the first click activates it. Escape and Enter act only while the picker has focus, since an unfocused picker would let an Escape reach the game.

**Picker host.** An immediate viewport (`show_viewport_immediate`, whose callback receives `&mut Ui`).

- The picker view is written against `&mut Ui`, so it can be re-hosted inside the docked window.
- The overlay is revealed first, then the picker shown, because a concealed root window gets no redraws (egui #5229).
- The window is centred with physical-pixel `SetWindowPos` on the game window's rectangle, not with egui's `OuterPosition`.
- No transparency, no click-through, no taskbar entry.

**Defence presence.** Taken from the base facts in the pack index first, and from the item text only for values not marked `(augmented)`, since rolled values include quality and local mods. `ff-art` emits Armour / Evasion / Energy Shield bits per base.

**Rewrite strategy and handle.**

- Each chip change deletes and re-creates the rule at the top, in one `run_row_actions` batch. The session stores the new block id from `ActionOutcome.focus` each time.
- If that id stops resolving (Revert, Reload, a filter switch, the row deleted), the session closes without deleting anything.
- Cancel resolves the id at click time and removes the whole `# ff:group` run.
- While the picker is open it owns the rule's condition lines, so the RULES row is read-only.
- The name is edited in the picker and survives chip clicks once it differs from the automatic name.
- Tests: Cancel restores the document bytes exactly, including a multi-block Simple Defences pick, and the unapplied indicator clears when the pick was the only change.

**Uncut gem BaseType.** FEATURES.md says to strip the level; this summary does not. Keep the level in the BaseType (`Uncut Skill Gem (Level 19)`) and strip it only for the icon lookup: this repo's v0.3 fix found that a BaseType without the level never matches. Verify with a real sample.

**Numeric ladders** (data in the entry table):

| Property | Ladder |
|---|---|
| Item level | `>= n` → `>= n` rounded down to a multiple of 5 → off |
| Quality, sockets | `>= n` → `>= 1` → off |
| Stack size | `>= n` → off |
| Unidentified tier, waystone tier | `== N` → `>= N` → off |
| Corrupted | offered only on corrupted items |

Item level is in and AreaLevel is out (author decision). Item level is hidden for currency, waystones and uniques.

**Other author decisions:** mods are out of scope; English clients only (other languages are detected and refused with a message); the name is `Picked: <base>` and editable; Confirm is the normal Apply plus the in-game reload when that setting is on; Cancel removes only the picked rule.

## Key Findings

### Recommended Stack

| Need | Addition |
|---|---|
| Capture | `win::send_chord(Ctrl, C)`, `clipboard_sequence` and `read_clipboard_text` (all existing), plus a new `pick_steps()` beside `reload_steps()`, testable with the fake `InputSink` |
| Window | `show_viewport_immediate` in eframe 0.36.1, which borrows `&mut self` (no `Arc<Mutex>`) |
| Icon extraction | `poe_data_tools` 4.0.1 `dat` + `arrow-array` 56.2 + the dat-schema fetched at each refresh (never committed), in `ff-art`; the chain `BaseItemTypes` → `ItemVisualIdentity.DDSFile` was prototyped on the author's install |
| Encode / decode | `webp` 0.3 (C libwebp) in `ff-art` only; the `image` crate's `webp` feature in `ff` |
| Pack lookup | `item-icons.json` maps base name → icon index, class, defence bits and footprint |
| Pack location | Beside the exe via a new `locations::exe_dir()`, overridden by `FF_ITEM_ICONS` or a debug-only repo path. The loader takes a `&Path`, and tests use a committed 3-icon fixture pack. |

**Not added:** `arboard`, `enigo`, `rdev`, the `windows` crate, `egui_extras` loaders, `texture_packer`, `zstd`, eframe/egui 0.38.

### Expected Features

**Must have:**

- **Base:** `BaseType ==` → `Class ==` → the `config.json` class group → off. The groups are the overlay class picker's, not the documentation-only `classGroups`.
  - A magic item's base is the longest known base within its name.
  - An unrecognised base falls back to Class only, with a note.
- **Rarity:** `==`, `>=`, `<=`, skipping forms that match everything. Absent for currency, gems and quest items.
- **Numeric chips:** item level, quality, sockets (gem sockets do not count), unidentified tier, waystone tier (whose BaseType is `Waystone`), stack size.
- **Corrupted:** only when the item is corrupted.
- **Simple Defences:** through the existing card and its `# ff:group` writer, with a Class condition added.
- **Style picker:** last, defaulting to `unchanged`.
- **Name:** `Picked: <base>`, editable.
- **Preview:** a plain-English summary line under the chips, and the item's icon and name in the header.
- **Confirm:** disabled, with the reason shown, for a rule with no conditions or when Apply would be refused.
- **Parser:** tolerant; it skips unknown lines and handles CRLF and `(augmented)` suffixes.

**Should have:** an Identified chip for unidentified rares without a tier line, a defence-union loosening stage, a tooltip on uniques that the rule matches every unique on that base, and the class alias table as data.

**Defer:** mods and mod tiers, AreaLevel, Mirrored, GemLevel (until verified in PoE2), remembering chip stages between picks, other languages, price lookup, Ctrl+Alt+C.

### Architecture Approach

A pure core with thin glue:

- New modules: `item_text.rs`, `overlay/picker/{entries,model,mod,view,atlas}.rs`, and `overlay/app/picker_glue.rs`, which keeps the new glue out of the ~9,900-line `app.rs`.
- One worker, one result and a repaint notify. One pick in flight at a time; further presses are dropped, never queued or retried. One key press sends one Ctrl+C, and a test enforces it.

**Major components:**

1. **Hotkey table and capture worker** (`hotkey.rs`, `chord.rs`, `settings.rs` with `pick_hotkey`, the `config_*` files, `apply_all.rs`, `chat.rs`).
   - The strict game-only gate.
   - `can_start_pick()` refuses before any key is sent while a popup, a drag or a keybind capture is active, while Apply or a reload is running, while another pick is running, or when no filter is loaded.
2. **Parser and picker model.** `item_text::parse`, `Item`, the entry table and `rule_spec`. Tests run every stage of every fixture through the grammar gate.
3. **Pending-rule session.** Built from `AddRule`, `SetName`, `AddLine`, `SetDefenceSelection`, `ApplyStyle` and `Delete`.
   - Confirm closes the viewport and calls `run_apply`.
   - A refused Apply keeps the rule and shows the reason.
4. **Picker window.**
   - The viewport host and `win::center_on_game`.
   - The main window stays visible while the picker is up.
   - What the show / hide chord does while the picker is open is still to be decided.
5. **Icon pack loader.** Lazy, decoding on a worker, with a small LRU cache. A missing, corrupt or unknown entry returns `None` (the fallback icon is shown); it never panics.

### Critical Pitfalls

1. **Ctrl+C sent while Ctrl+Shift are held, or a changed clipboard taken as a copied item.** Wait for the physical release, require both the sequence change and the `Item Class:` prefix, guard the restore, and never retry.
2. **The wrong foreground gate.** The pick chord works only while the game is in front (checked by title and process). The picker's window handle is added to the show / hide gate.
3. **A rule that is too broad, too narrow or orphaned.**
   - Build the rule through `RowAction`s.
   - Write `==` for BaseType and Class.
   - Refuse a rule with no conditions.
   - Track the rule by block id.
   - Delete a Simple Defences group as one unit.
4. **The second window breaking the show / hide model.**
   - Spike it first.
   - Show the picker without activating it, and reveal the overlay before it.
   - Centre in physical pixels.
   - No taskbar entry, and the picker's close button cancels the pick.
5. **A release shipping without the icon pack, unnoticed because of the fallback.**
   - `release-check.sh` and `verify-exe.sh` fail when the pack, index or notice is missing.
   - The pack (~11 MB) is committed once per game patch, without Git LFS.
   - A corrupt or version-mismatched index means fallback icons and one warning.
6. **`Ctrl+Shift+F` swallowed system-wide.** It is Find in Files in several editors and browsers. Accept this and say so in the keybind row's tooltip; the chord can be changed. Registering it only while the game is in front is a later option. Verify that PoE2 itself does not bind Ctrl+Shift+F.
7. **Confirm applies every pending edit.**
   - Check whether Apply would succeed when the picker opens and on every chip change, and show the count of other pending edits in a tooltip.
   - The File changed on disk popup must appear above the picker.
   - A refused Apply keeps the picker open with the reason.

## Implications for Roadmap

Six phases, with the spikes first. Phases 2, 3 and 4 touch different code and can run in parallel worktrees. Phases 3 and 5 both edit `app.rs`, so Phase 3 lands before Phase 5.

### Phase 1: Spikes and Item Sample Corpus

**Rationale:** The two unknowns that can reshape the milestone come first, together with the data the later phases test against.

**Delivers:**

- **Viewport spike.** A bare immediate viewport: always on top, not activated, no taskbar entry, centred with `SetWindowPos` on the game's monitor. Tried at 100%, 150% and 200% DPI over a windowed-fullscreen game, with the overlay hidden and shown. Ends with a written go / no-go: the viewport, or drawing the picker in the docked window.
- **Ground-label check.** A throwaway debug capture that shows whether Ctrl+C on a hovered ground label copies the item in PoE2, alongside inventory, stash and tooltips.
- **Sample corpus.** 12-15 items captured by the author, committed as `tests/fixtures/item-text/*.txt` with CRLF kept:
  - stackable currency, a rune, a soul core, a life flask, a jewel, a relic and a quest item;
  - normal, magic, rare and unique equipment, and a corrupted item;
  - unidentified items with and without a tier line;
  - a skill gem, an uncut gem, a waystone and a socketed item.
  - The corpus starts from the EE2-verified samples in FEATURES.md.
- **`Ctrl+Shift+F` decision.** What the project accepts about the chord being swallowed system-wide, written down.

**Avoids:** pitfalls 12, 8 and 6, which would otherwise show up late.

**Autonomous note:** the ground-label check and the corpus need the author in game. Run the viewport spike, seed the corpus from FEATURES.md, queue the in-game checks for the list at the end of the run, and keep the parser tolerant until the real samples arrive.

### Phase 2: Item Parser and Picker Core (pure)

**Rationale:** No OS or egui dependence, it unblocks everything else, and it is fully testable from fixtures.

**Delivers:**

- `item_text::parse` and the class alias table.
- Magic-item base recovery, with the base dictionary behind a trait: `mapping.json` plus a stub until the pack index exists.
- The entry table, the ladders and `rule_spec`.
- The session lifecycle against the real rule model: insert, rewrite, a byte-exact Cancel, Simple Defences groups, and closing when the rule is gone.
- A grammar-gate test over every stage of every fixture, the refusal of a rule with no conditions, property tests for the condition logic, and the `unchanged` default.

**Avoids:** pitfalls 8, 9, 10, 11, 21 and 30. Standard patterns; it depends only on the fixtures.

### Phase 3: Pick Hotkey and Capture

**Rationale:** Independent of the parser and the art. It touches `app.rs`, the settings and CONFIG, so it lands before Phase 5.

**Delivers:**

- **Hotkey table.** The `Hotkeys` slot table with `Ctrl+Shift+F` as the default, and the all-or-none swap of both chords on Apply.
- **Settings.** `pick_hotkey` in `ff-settings.json`, with the same validation, fallback warning and unknown-key preservation as `hotkey`. An unusable settings file refuses an Apply that carries a chord edit.
- **CONFIG.** A second keybind row in the Overlay section. One Reset to defaults resets both rows as one pending edit.
- **Capture.**
  - The strict game-only gate.
  - `pick_steps()` with `Key::C`, `WaitClipboardChange` and `CaptureClipboard`, guarded by `can_start_pick()`.
  - Status messages for each reason nothing was copied: no item under the cursor, chat open, an elevated game.
  - A test that each press sends exactly one `Chord(Ctrl, C)`.
  - The captured text handed to the UI thread and shown as a raw status message until Phase 5.

**Avoids:** pitfalls 1-7, 14 and 27. Standard patterns: it follows `chat.rs`.

### Phase 4: Icon Pack Pipeline and Shipping

**Rationale:** Independent of the UI. It needs the author's install, the nightly toolchain and a C compiler for libwebp. The picker works without it.

**Delivers:**

- **`ff-art items`.** An `[item_icons]` manifest section and an `items` subcommand: a class include / exclude list, 64 px per cell, WebP q85, a deterministic order, and count checks that fail on a sharp drop.
- **Committed files** under `assets/poe2/`: the pack, the index (name → icon, class, defence bits, footprint) and `ITEM-ICONS-NOTICE.txt`.
- **Loader.** The runtime loader with the fallback icon, the fixture pack, `locations::exe_dir()` and `FF_ITEM_ICONS`.
- **Shipping.** `installer/ferrisfilter.iss`, `package.sh`, the zip list and `portable-readme.txt` updated, with presence checks in `release-check.sh` and `verify-exe.sh`.
- **Credits.** The README Credits change flagged for the author.

**Uses:** `webp`, `arrow-array`, the `image` crate's `webp` feature. **Avoids:** pitfalls 15, 16 and 17.

**Research:** confirm the tables the defence bits come from, read GGG's current wording on redistributing game art before the first pack commit, and have the author review the contact sheet.

### Phase 5: Picker Window, Confirm and Cancel

**Rationale:** Brings Phases 2, 3 and 4 together. It has the most UI uncertainty, which Phase 1 reduces.

**Delivers:**

- **Host.** The viewport, or the picker inside the docked window, as Phase 1 decides. `win::center_on_game` and a pure `skin::window::center_rect_px`, with DPI tests.
- **Visibility.** The picker's handle accepted by the show / hide gate, the main window kept visible while the picker is open, and a decided behaviour for the show / hide chord. Tray Quit and the Unapplied changes popup count the pending rule.
- **`view.rs`.** The chips with their current stage, the summary line, the icon (with a caption when it falls back), the style picker and the editable name.
- **Confirm** through `run_apply`, checked in advance and disabled with the reason when it would be refused.
- **Cancel** by block id, and the session closing when its rule is gone.
- **Repeat pick.** A new pick replaces the pending rule in one step. Cancel restores the tab, the expanded row and the scroll position.
- **Screenshots.** `--screenshot --picker` flags with injected item text and the fixture pack.

**Avoids:** pitfalls 10, 12, 13, 20, 22 and 29. Research only if the Phase 1 spike changes the host.

### Phase 6: Release Review

Mandatory last phase (PROJECT.md, Milestone Close-out):

- Code cleanup; no in-milestone bug mentioned outside `.planning/`.
- README screenshots retaken with `--screenshot --picker`.
- Version 0.8.0 and the CHANGELOG draft.
- CLAUDE.md rows for `pick_hotkey`, the pick chord, the pack files in the installer, `ff-art items`, the pack lookup beside the exe, and the result of the in-game Ctrl+C check.
- The author's review of `README.md` and `CHANGELOG.md`; agents change those two files only as the author directs.

### Phase Ordering Rationale

- The spikes go first because a failed viewport spike or a failed ground-copy check would change Phases 3 and 5.
- The parser and core, capture, and icon pack phases share no files, so they can run in parallel. The glue stays in its own `picker_glue.rs`, because the v0.7.2 worktree merges needed hand fixes.
- The icon pack is off the critical path. Without it, the model uses a base dictionary from `mapping.json` and the picker shows the fallback icon.

### Research Flags

- **Need research:** Phase 1 (empirical; define pass / fail first) and Phase 4 (the defence-bit columns, uncut gem and waystone naming against `mapping.json`, GGG's art policy).
- **Standard:** Phase 2 needs fixtures, not research; Phases 3 and 6; Phase 5 unless the host changes.

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| Stack | HIGH / MEDIUM | The icon chain was prototyped on the real install; sizes are extrapolated from 392 icons; the viewport on Windows is unverified; the Ctrl+C mechanism is proven by EE2 |
| Features | MEDIUM | The header, rarity, ilvl, quality, sockets, unidentified, waystone and corrupted lines are verified from EE2 fixtures; the currency, jewel, flask, relic, quest and rune samples are reconstructed |
| Architecture | MEDIUM-HIGH | The integration points were read from this repo; the viewport and the item text are open |
| Pitfalls | MEDIUM | The codebase pitfalls are HIGH; the ToS position, GGG's art policy, `global-hotkey` repeat and oversized textures are LOW |

**Overall confidence:** MEDIUM

### Gaps to Address

- **Ground-label Ctrl+C is unknown.** Phase 1 settles it. If it fails, narrow the wording to inventory, stash and tooltips, and say so in the README.
- **Real item text is missing** for currency, runes and soul cores, jewels, flasks, relics, quest items, the waystone tier line and the unidentified tier line. The class of runes and soul cores (`Augment` or `Socketable`) is the biggest known mismatch.
- **Uncut gem and waystone base names.** Keep the level for uncut gems; the waystone base is `Waystone`, with any Blighted or Ravaged prefix stripped. Confirm with samples and `mapping.json`.
- **Defence bits.** The join from `BaseItemTypes` to the defence types was not part of the prototype. Verify it in the schema, or fall back to the item text.
- **Name collisions.** 182 base names appear on more than one row, 45 of them with different art. The first row wins, and the index keeps the `Id`.
- **To check once before the pack is committed:** `global-hotkey` key repeat and GGG's policy wording.
- **Repository growth:** about 11 MB each time the pack is refreshed.
- **Clipboard-history opt-out formats** (PITFALLS 18): low priority.

## Sources

- **Primary (HIGH):**
  - This repo: `src/overlay/{chat,hotkey,win,app,chord,rules}.rs`, `src/skin/window.rs`, `tools/ff-art`, `installer/*`, `CLAUDE.md`, `.planning/PROJECT.md`.
  - poe_data_tools 4.0.1 and the dat-schema (`BaseItemTypes`, `ItemVisualIdentity`, `ItemClasses`), plus the prototype run on the author's install.
  - The egui 0.36.1 source (`show_viewport_immediate`, `ViewportBuilder`).
  - Exiled Exchange 2: `Parser.ts`, the `items.ts` fixtures, `HostClipboard.ts`, `magic-name.ts`.
- **Secondary (MEDIUM):**
  - GGG's forum rule on macros (one action per key press).
  - EE2's quick start and a PoE2 hotkeys guide.
  - Microsoft's clipboard opt-out formats.
  - egui issues #4451, #4446, #2537 and #5229.
- **Tertiary (LOW):**
  - The reconstructed currency, jewel, flask, relic and quest item text.
  - Sidekick's defaults.
  - EE2's modifier handling, as recalled.
  - GGG's wording on redistributing art.

---
*Research completed: 2026-12-06. Ready for roadmap: yes.*

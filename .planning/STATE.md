---
gsd_state_version: 1.0
milestone: v0.8.3
milestone_name: New Unique Art and Missing Classes
status: complete
stopped_at: v0.8.3 shipped
last_updated: "2026-12-16T12:00:00.000Z"
last_activity: 2026-12-16 -- Milestone v0.8.3 started
progress:
  total_phases: 2
  completed_phases: 2
  total_plans: 1
  completed_plans: 1
  percent: 100
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-12-16)

**Core value:** `generate` turns the config into a correct, deterministic PoE2 loot filter.
**Current focus:** v0.8.3 New Unique Art and Missing Classes — Phase 64 Release Review

## Current Position

Phase: 64 (Release Review) — COMPLETE
Plan: 1 of 1
Status: v0.8.3 shipped 2026-12-16; next: author UAT (v0.8.1 checks, an identified unique, a unique relic and a Fragments class pick in game), then /gsd-new-milestone
Last activity: 2026-12-16 -- Milestone v0.8.3 started; v0.8.1 and v0.8.2 author UAT still pending

## Performance Metrics

**Velocity:**

- Total plans completed: 240 (v0.1: 14 · v0.2: 7 · v0.3: 5 · v0.4: 16 · v0.5: 71 · v0.6: 30 · v0.7: 45 · v0.7.2: 24 · v0.8.0: 27)

**By Milestone:**

| Milestone | Phases | Plans | Commits | Span |
|-----------|--------|-------|---------|------|
| v0.1 Initial Release | 4 | 14 | 127 | 7 days |
| v0.2 Declarative Rule Model | 3 | 7 | ~38 | 7 days |
| v0.3 Economy Items & Exceptional Gear | 3 | 5 | 54 | 15 days |
| v0.4 Overlay Filter Editor Rework | 5 | 16 | 146 | 14 days |
| v0.5 Generic Filter Editor & Initial App Configuration | 13 | 71 | 452 | 4 days |
| v0.6 New PoE2-based Tool UI | 7 | 30 | 281 | 3 days |
| v0.7 Initial Public Release and Strictness Selector | 7 | 45 | 261 | 2 days |
| v0.7.2 Small UI Improvements | 8 | 24 | 200 | 2 days |
| v0.8.0 Item Picker | 6 | 27 | 228 | 2 days |

Per-plan timings for archived milestones live in the phase SUMMARY.md files under
`.planning/phases/` (see also `.planning/RETROSPECTIVE.md` for cross-milestone trends).
| Phase 13 P01 | 45min | 3 tasks | 8 files |
| Phase 13 P02 | 10min | 3 tasks | 6 files |
| Phase 13 P03 | 15min | 3 tasks | 4 files |
| Phase 13 P04 | 35min | 3 tasks | 9 files |
| Phase 13 P05 | ~16min | 2 tasks | 7 files |
| Phase 14 P01 | 55min | 3 tasks | 4 files |
| Phase 14 P02 | 70min | 3 tasks | 2 files |
| Phase 14 P03 | 65min | 3 tasks | 3 files |
| Phase 14 P04 | ~90min + 2-day fix stream | 3 tasks | 15 files |
| Phase 16 P02 | 20m | 2 tasks | 3 files |
| Phase 16 P03 | 30min | 2 tasks | 9 files |
| Phase 17 P02 | 25min | 2 tasks | 5 files |
| Phase 17 P04 | 20min | 3 tasks | 7 files |
| Phase 18 P03 | 25min | 2 tasks | 4 files |
| Phase 18 P04 | 15min | 2 tasks | 2 files |
| Phase 18 P05 | 25min | 2 tasks | 4 files |
| Phase 19 P02 | 25min | 2 tasks | 4 files |
| Phase 20 P01 | 25min | 3 tasks | 5 files |
| Phase 21 P01 | 15min | 2 tasks | 3 files |
| Phase 21 P02 | 20min | 2 tasks | 4 files |
| Phase 21 P03 | 15min | 2 tasks | 6 files |
| Phase 21 P04 | 25min | 2 tasks | 2 files |
| Phase 21 P05 | 35min | 2 tasks | 4 files |
| Phase 21 P06 | 45min | 3 tasks | 7 files |
| Phase 23 P02 | 15min | 2 tasks | 2 files |
| Phase 23 P03 | 25min | 2 tasks | 3 files |
| Phase 23 P04 | 10min | 2 tasks | 3 files |
| Phase 28 P02 | 25min | 2 tasks | 5 files |
| Phase 28 P03 | 10min | 2 tasks | 5 files |
| Phase 28 P04 | 6 min | 2 tasks | 4 files |
| Phase 30 P01 | 40min | 3 tasks | 8 files |
| Phase 30 P02 | ~2h | 3 tasks | 12 files |
| Phase 30 P03 | 60min | 2 tasks | 6 files |
| Phase 31 P07 | 40min | 3 tasks | 8 files |
| Phase 33 P01 | 40min | 2 tasks | 5 files |
| Phase 33 P02 | 50min | 2 tasks | 1 files |
| Phase 33 P04 | 75min | 3 tasks | 2 files |
| Phase 36 P07 | 40min | 2 tasks | 6 files |
| Phase 55 P02 | 45min | 2 tasks | 9 files |
| Phase 55 P03 | ~2h | 2 tasks | 2 files |
| Phase 55 P04 | 20min | 2 tasks | 2 files |
| Phase 55 P05 | ~1h | 2 tasks | 6 files |
| Phase 56 P01 | 45min | 3 tasks | 19 files |
| Phase 56 P02 | 45min | 3 tasks | 9 files |
| Phase 56 P03 | 25min | 3 tasks | 5 files |
| Phase 55 P07 | 40min | 5 tasks | 20 files |
| Phase 57 P01 | ~25m | 2 tasks | 5 files |
| Phase 58 P01 | 25min | 2 tasks | 1 files |

## Accumulated Context

### Roadmap Evolution

- v0.8.1 roadmap created (2026-12-11): Phases 57-60 - 1.0 item classes, fallback prices for 1.0,
  selectable name lists, Release Review (last). 57-59 are independent; 60 needs all. UI phase 59
  carries UI hint: yes.

- v0.8.0 roadmap created (2026-12-06): Phases 51-56 - spikes + item sample corpus, item parser +
  picker core (pure), pick hotkey + capture, item icon pack pipeline + shipping, picker window +
  confirm/cancel, Release Review (last). 52-54 depend on 51 and can run in parallel; 55 needs
  52-54. Research flags: 51, 54. UI phases 53 and 55 carry UI hint: yes.

- v0.7.2 roadmap created (2026-10-23): Phases 43-50 - style alpha, Auto Detect styles, economy
  tier-range names, request throttling + CLI user agent, customizable hotkey, game-art widgets,
  drag-and-drop reorder (after widgets), Release Review (last). UI phases 43, 44, 47, 48, 49 carry
  UI hint: yes.

- v0.7 roadmap created (2026-10-18): Phases 36-42 - per-user locations + embedded defaults, game
  folder picker + refresh button, built-in styles + Strictness Selector + Reset to defaults (one fixture re-baseline), league + price
  source, release pipeline + installer + PUB items (v0.7.0-rc dry run), Check for updates, Release
  Review (last). Research flags: 37, 39, 40, 41. UI phases 36-39 and 41 carry UI hint: yes.

- v0.6 roadmap created (2026-10-16): Phases 29-35 — workspace + ff-art from the root, skinned
  shell, RULES on the skin + add-at-top, dividers + economy banner, style table/editor + colour
  picker, ECONOMY + ABOUT tabs (tiers move; add/remove economy section lives on ECONOMY, after the
  Phase 32 banner work), prototype retirement + docs. UI phases 30-34 carry `UI hint: yes`.

- Phase 28 added (2026-10-15): **Default config files** — committed `styles-default.json` /
  `tiers-default.json`; live `styles.json` / `tiers.json` git-ignored and falling back to the
  defaults when absent (DEF-01..DEF-05). Run autonomously.

- Phase 27 added (2026-10-15): **UAT Feedback Fixes 4** — the author's fourth v0.5 UAT round
  (UAT4-01..UAT4-04): right-aligned Custom styles Order column, colour dropdown scroll bar fix,
  Simple Defences condition beside Defences, UAT results of Phases 16 and 23-26 recorded. Run
  autonomously.

- Phase 26 added (2026-10-14): **UAT Feedback Fixes 3** — the author's third v0.5 UAT round
  (UAT3-01..UAT3-08): grouped styles table, stable style ids + custom-style rename, in-memory style
  picker, no rule collapse, Defences card, Between + no duplicate conditions, collapsed picker,
  Quit confirm with unapplied edits. Run autonomously.

- Phase 25 added (2026-10-14): **UAT Feedback Fixes 2** — the author's second v0.5 UAT round
  (UAT2-01..UAT2-10): rule-body layout, Sockets slider, CONFIG styles table, one all-or-nothing
  Apply covering config and rules. Run autonomously.

- Phase 24 added (2026-10-13): **UAT Feedback Fixes** — thirteen overlay fixes from the author's
  hands-on v0.5 UAT (UAT-01..UAT-13), run autonomously.

- Phase 23 added (2026-10-13): **Auto-Reload Filter in Game on Apply** — after a RULES Apply that
  writes the filter, send `/reloaditemfilter` to a running game (RELOAD-01). Added after the v0.5
  milestone audit at the author's request.

- Phase 15 added (2026-09-08): **BaseType Lists and Rule Names** — raw `BaseType` list input with
  `class` demoted to an optional condition, and optional per-rule names shown in the editor and
  emitted as the block comment. Requested by the author explicitly **before v0.4 closes**, so the
  milestone audit waits on it. Detail and groundwork under *Requested, Not Yet Scoped* below.

### Decisions

Full decision log lives in PROJECT.md → Key Decisions. Decisions that still constrain future
work (carried forward past the v0.3 close):

- **PoE2 boolean conditions take no operator** — `Corrupted False`, never `Corrupted == False`.
- **OR across conditions must be separate rules** — filter blocks are AND-only.
- **Per-category style overrides ride on the tier style** via clone-null-append (clone the tier
  `Style`, null the overridden attribute, `emit_style_actions`, then append the override line).
  Used by priced uniques (bronze bg) and priced gems (per-category bg).

- **New named styles are added as `Option<Style>`** (like `craftable`, `exceptional`) so
  `--config` files predating the style keep parsing.

- **New optional `when` fields use `serde(default)` + `skip_serializing_if`** for zero-cost
  backward compatibility and clean round-trips.

- **Each uncut gem level is a distinct PoE2 base type** — never strip the level from `BaseType`.
- **Fixtures are regenerated hermetically** (temp dir + binary by absolute path, mirroring
  `generate_on_seed()`); never `cargo run` from the repo root, which picks up a live
  `prices.json`.

- **The style vocabulary is still hardcoded** in `Styles` + `emitter::resolve_style`; `FUTURE`
  comments mark both sites. Backlog Phase 999.1.

- [Phase 13]: eframe 0.36.1's App trait uses fn ui(&mut self, ui, frame), not update(ctx, frame) as sketched in the plan — corrected against installed crate source
- [Phase 13]: Overlay stripe docks right with EDGE_MARGIN=12.0px; dock_rect hard-clamps width/height strictly under the monitor size regardless of requested width or monitor size
- [Phase 13]: Local nightly rustc toolchain updated (1.90 to 1.100) to meet eframe/egui 0.36.1's rustc 1.95 MSRV; no repo-level rust-toolchain.toml pin exists yet
- [Phase 13]: Task 3's checkpoint cleared via live author verification on real hardware; all seven steps passed including the Shift+Z double-fire check
- [Phase 13]: No single-instance guard exists or is planned for Phase 13 -- a second ff opens a second stripe window; deferred, out of scope for SHELL-02
- [Phase 13]: Task 3's checkpoint (13-03) cleared via live author verification on real hardware -- repeated Shift+Z summons never steal keyboard focus (closes RESEARCH Open Question 2 negatively)
- [Phase 13]: Header close-control glyph (U+2715) renders as tofu box in egui's default font -- deferred to 13-04, which will paint two strokes with egui::Painter instead of substituting a Unicode glyph (the planned Cinzel face also lacks U+2715)
- [Phase 13]: Cinzel Regular fetched from Google's CSS delivery API (legacy-browser User-Agent) rather than google/fonts' GitHub repo, which now only ships a variable font that ab_glyph cannot reliably instantiate to one weight
- [Phase 13]: dynamic.json loads read-only exactly once at OverlayApp::new() startup -- no reload mechanism yet, since nothing in src/overlay/ can mutate the store this phase (D-20)
- [Phase 13]: Hotkey rebound from Shift+Z to Ctrl+Shift+Z at the author's request during live in-game verification, to keep Shift+Z free for other bindings (commit 15bff2f)
- [Phase 13]: Game-dimming behind the overlay stripe was requested during in-game verification and then DECLINED by the author (2026-09-06, “not really necessary”) -- closed, not deferred. It would have needed a second full-screen translucent window, conflicting with SHELL-03/D-12/D-13 opaque/non-passthrough/sub-screen constraints. The reasoning is retained only so a future request for the same thing starts from the constraint.
- [Phase 14]: set_class collapses a fully-deselected class list to None (never Some(vec![])) to avoid a malformed bare Class line the emitter has no emptiness guard against
- [Phase 14]: RuleId is a session-only, never-serialized identity layer over Vec<Rule> (overlay::edit::WorkingRules) -- the "currently expanded" rule state survives array reordering by construction, closing PITFALLS.md §9
- [Phase 14]: toggle_enabled collapses both None and Some(true) to None on re-enable -- re-enabling a rule never writes a redundant "enabled": true key
- [Phase 14]: overlay::store::save writes atomically via tempfile::NamedTempFile::new_in + persist (same discipline as dynamic::write_filter); store.rs's module header now documents the Phase 14 write boundary instead of Phase 13's now-stale "overlay never writes" claim
- [Phase ?]: 14-02: Deferred-action rendering -- row controls only record a RowAction during the render pass; the mutation happens once after the loop.
- [Phase ?]: 14-02: Quit is only requested during tray-menu polling; ViewportCommand::Close is deferred until after the body renders and autosave runs, so the last edit is never lost on Quit (RESEARCH Risk 4).
- [Phase ?]: Threaded RuleId + &Config + &mut Rule into the accordion body via WorkingRules::rule_mut, distinguishing immediate per-rule condition edits from the deferred RowAction path used for row-structural changes
- [Phase ?]: Comparator/value pickers (rarity op, rarity value, corrupted value) use plain-English labels (Exactly/At Least/At Most, Normal/Magic/Rare/Unique, False/True) instead of symbolic >=/<=/== labels, keeping the anti-comparator-string grep meaningful against the file's actual widget labels
- [Phase 14]: **D-02 REVERSED** (2026-09-08, author request after live use) -- edits are held in memory and Apply is the single writer, with a Revert to discard. The autosave model D-02 originally chose is preserved in 14-CONTEXT.md as superseded. Accepted trade-off: unsaved edits die with the process; what replaces the crash-safety is visibility (the indicator) plus deliberate discard (Revert).
- [Phase 14]: Apply persists the store and THEN compiles from it -- load-bearing order, because `dynamic::compile_store` reads the store from disk. Compiling first reintroduces the stale-Apply off-by-one fixed in 3375ad4 through a different route.
- [Phase 14]: The `unidentified` style is renamed `kite`, after its minimap icon -- the old name described the rules that used it rather than what it does. Breaking for any config naming the old name (unknown style is a hard generate-time error, by design).
- [Phase 14]: A fully-selected class group summarises as "Any <group>", not "All" -- a summary reads as the rule's own matching test, and any one class in the list satisfies it (author, reversing the first cut the same day).
- [Phase 14]: Running the overlay holds a lock on `target\debug\ff.exe`, so `cargo test` fails with "Access is denied" while the stripe is up (cargo builds all bin targets for integration tests). Use `cargo test --lib`, or point CARGO_TARGET_DIR at a scratch path.
- Phase 16-01: parser fixtures use scoped -text (tests/fixtures/parser/*.filter), not global
- Phase 16-02: keyword table is 80 entries, Ops None|Compare, lenient shape validation (no range/name checks)
- 16-03: block metadata accessors live on Document (block_meta/meta_get); disabled-block reasons are Info diagnostics, never Error
- 16-04: edits rebuild whole index and remap BlockIds by position; edit refused if block count/header/owned length/enabled state would change
- [Phase 19]: 19-02: structural ops go through commit_structural (explicit ids per block); moves never cross economy markers
- [Phase 19-03]: Only Error diagnostics in enabled non-economy blocks block Apply; rules-only Apply allowed via EconomyOp::Keep
- [Phase 20]: 20-01: Whole patch refuses only new Errors; other line ops refuse new Errors and Warnings; set_continue/set_block_keyword stay lenient on invalid disabled blocks
- [Phase 20-07]: Condition cards: value controls on line 2; list shapes and Rarity start as pending rows; opaque lines are raw Whole-edit rows; refused raw edits surface via ListUi.line_error
- [Phase 21]: Spaced style names allowed (tag round trip proven); render_tiers never sorts
- [Phase 21]: remove_meta works on disabled blocks; dangling style tags dropped there too
- [Phase 21]: Config colour picker is opaque; show_sections owns its ScrollArea; Keep editing dismisses the outside-edit guard
- [Phase 21]: CONFIG Apply marks filter out of date only when a file was written; RELOAD keeps config edits unless root changes
- [Phase 23]: Reload toggle persists on change (settings::save) and never marks CONFIG dirty; interim reload line replaced only if still displayed
- [Phase 28]: 28-02: reads go through InputPaths::styles_source/tiers_source (live, else -default.json); app-root marker is styles-default.json
- [Phase 28]: 28-03: overlay config files keep two baselines - content (source read) and live (live file bytes or None, the changed-on-disk guard)
- [Phase 28]: 28-04: styles.json/tiers.json untracked (index only) and git-ignored; committed -default.json files hold the defaults
- [Phase 30]: Config Revert uses an interim ff_modal Discard confirm until the popup plan
- [Phase 33]: 33-01: colour picker edits gamma HSV behind the linear Hsva interface; Hex field 72pt without caption to fit one line
- [Phase 33]: 33-02: Preview column yields below the 110pt Name minimum so all columns end by width-10
- [Phase 33]: 33-04: style editor lines are one id scope each; tile sizes adapt (14-24pt) so shape rows never wrap; reset_for_new_styles bumps the epoch to orphan pickers and None-memory
- [Phase 36]: Isolation guard scans for locations::from_env (free function), not AppDirs::from_env
- [Phase ?]: 38-04: SetStrictness clears stale messages only on a real change
- [Phase 38-05] Reset buttons arm a popup; Reset is a pending edit (Revert undoes), expanded style row explicitly collapsed
- [Phase 39]: 39-05: price-source marker is the effective-source comparison (OD-1); applied_policy moves on Apply and filter switch (A2)
- 41-03: update_job carries #![allow(dead_code)] until wired in 41-04/41-05; begin_install failure messages use UTC offset 0
- 41-04: update_job.rs keeps allow(dead_code) until 41-05 wires the install side
- 41-05: pending_install slot set in OverlayApp::new (not a build parameter); installer spawned only after run_native returns
- 43-01: no 3-to-4 migration flag; StyleColour dirtiness is value-based, from_style alpha true
- v0.7.2: a bare 3-token colour line means the game's alpha for its keyword (`grammar::bare_alpha`: 240 background, 255 otherwise) everywhere it is read
- v0.7.2: hotkey Apply is validate -> register -> write; `ff-settings.json` is the fourth all-or-none Apply target
- v0.7.2: drag reorder replaced the arrow model on rules and custom styles (arrow API deleted in the Release Review); section headers keep their arrows, padlocked when blocked; no `moved across Continue` flag
- v0.7.2: request throttling is overlay-only, success-only, persisted in `ff-state.json`; the CLI is never throttled
- 55-02: locked_body wraps economy_body; locked row keeps a disabled drag handle
- Phase 55-03: pick_other_changes counts one per pending area; Confirm reuses run_apply; dead session posts 'Pick ended', Apply ends silently
- 55-04: picker view returns deferred PickerOutput; rows via ff_field_row; Enter confirms only when keys_live and name field unfocused
- 55-05: picker preflight reads tier/load/config flags, not Config/Economy bars (those go quiet on nothing-to-apply)
- Ground-label picking documented as untested until in-game check
- 56-03: CHANGELOG 0.8.0 has no Fixed section; every fix since v0.7.2 fixed in-milestone code
- 55-07: picker viewport stays opaque (eframe 0.36 draws a transparent child viewport white on Windows); window fitted to its lines with a Win32 move, bottom edge fixed
- v0.8.0: a successful pick leaves the item text on the clipboard; only a failed copy restores the user's text (PICK-04, author at UAT)
- v0.8.0: the picker is drawn like the game's item tooltip (55-07); the Item level line was dropped; Escape hides and never cancels
- v0.8.0: `item-icons.json` is built into `ff.exe`; only `item-icons.pack` and `ITEM-ICONS-NOTICE.txt` ship beside it
- v0.8.0: `ff` starts in the tray with a start-up toast when the game runs (55-08)
- [Phase 57-01] No Shields alias/migration; RePoE names for 1.0 classes are guesses to verify against client data

### Pending Todos

- **Amend `10-01-SUMMARY.md` prose** — it says `exceptional` is a required `Styles` field; it
  landed as `Option<Style>`. Code is correct and tested; only the prose is stale.

- ~~**Test-only compiler warnings**~~ — RESOLVED 2026-09-17 (`10ffe65`). Both went with the
  `seed_prices` cleanup: the emitter's unreachable match arm and `sync/metadata.rs`'s unused
  `FakeClient::ok`. Carried as tech debt since the v0.3 audit; the build is now warning-free.

- **Untracked working-tree files** — decide whether the `ssf_*_config.json` / `ssf_*.filter`
  per-build filters are tracked deliverables or `.gitignore` fodder, and drop the `scratch_*`,
  `foo.filter`, `temptest_gen.filter` scratch artifacts.

- ~~**`Cargo.toml` version vs milestone tags**~~ — RESOLVED in v0.6: the package version tracks the
  milestone tags (0.6.0 at v0.6).

### Blockers/Concerns

None open.

### Quick Tasks Completed

| # | Description | Date | Commit | Directory |
|---|-------------|------|--------|-----------|
| 261015-nbp | Simple Defences: multi-select base types, written as grouped blocks | 2026-10-15 | 52ff64e | [261015-nbp-simple-defences-multi-select-base-types-](./quick/261015-nbp-simple-defences-multi-select-base-types-/) |
| 261015-tz2 | PoE2-style UI prototype: ff-art asset tool, skin module, ff-proto binary | 2026-10-16 | 206c6bb | [261015-tz2-poe2-style-ui-prototype-ff-art-asset-too](./quick/261015-tz2-poe2-style-ui-prototype-ff-art-asset-too/) |
| 261016-1de | PoE2 prototype round 2: game-like tabs, style editor, ABOUT tab, one-line status, trimmed minimap atlas | 2026-10-16 | f64cd42 | [261016-1de-poe2-prototype-tab-layout-style-editor-a](./quick/261016-1de-poe2-prototype-tab-layout-style-editor-a/) |
| 261016-qi7 | Custom rule styling uses the style editor lines, minimap-icon style chip, Revert confirm on every tab | 2026-10-16 | 890673d | [261016-qi7-custom-rule-styling-uses-the-style-edito](./quick/261016-qi7-custom-rule-styling-uses-the-style-edito/) |
| 261017-0wl | Style editor groups: off / cancel / value for minimap, beam, alert sound, drop sound; folder sound picker; positional toggle | 2026-10-17 | 1afed2c | [261017-0wl-style-editor-groups-off-cancel-value-for](./quick/261017-0wl-style-editor-groups-off-cancel-value-for/) |
| 261017-2rf | UAT feedback: browsable read-only economy rules (FF Economy Section), narrower tier inputs, style-editor nits | 2026-10-17 | ef0e534 | [261017-2rf-uat-feedback-browsable-read-only-economy](./quick/261017-2rf-uat-feedback-browsable-read-only-economy/) |
| 261017-7lp | UAT feedback: economy rules get FF name/style headers, staged economy add browsable, tab * on the selected tab, text field gap | 2026-10-17 | 83107ad | [261017-7lp-uat-feedback-economy-headers-staged-rows](./quick/261017-7lp-uat-feedback-economy-headers-staged-rows/) |
| 261017-szw | About tab: version from the git tag (-dev when unreleased), repository link from origin | 2026-10-17 | d3c03ce | [261017-szw-about-tab-git-version-and-remote-link](./quick/261017-szw-about-tab-git-version-and-remote-link/) |

## Phase 15 Source Material — the author's two requests

Asked for by the author on **2026-09-08**, explicitly **before v0.4 closes**, and now scoped as
**Phase 15** in ROADMAP.md. No code work has started. Both are editor-side features; the groundwork
below was confirmed by reading the code, not assumed. This is the raw request as given — feed it to
`/gsd-discuss-phase 15` rather than re-deriving it.

### R1 — Raw-text `BaseType` list, with `class` demoted to an optional condition

Target output, which the author has been hand-writing into filters:

```
Show # Change Bases
  Rarity == Normal
  BaseType == "Heavy Belt" "Utility Belt" "Armoured Cap" "Sacred Focus"
```

Note there is **no `Class` line** — that is the point of the request. Today the overlay's rule
body always renders the class picker, so a base-type-only rule cannot be expressed there.

**What already exists (verified 2026-09-08):**

- `When::base_type: Option<Vec<String>>` is already in the model (`src/models/config.rs:341`),
  already `skip_serializing_if`, and already emitted as
  `BaseType == "A" "B"` by the emitter (`src/emitter.rs:418`).

- `overlay::view_model`'s `summarize_list` already documents itself as rendering "a name list
  (class or base type)".

**So the work is overlay-side:** a text-entry control for the list, and giving `class` the same
enable/disable treatment every other condition already has (`EDIT-08`'s off-switch inventory in
`rule_editor.rs` covers seven conditions; class is the one that is always-on). The author's second
motive is that this also makes a freshly added rule cleaner — a new rule currently opens with the
full class picker expanded.

**Open questions for the discussion:** how the raw list is parsed (one per line, or
comma/quote-separated?); whether typos are validated against anything (poe2db base names are not
in the repo) or accepted verbatim; and whether an empty list collapses to `None` the way
`edit::set_class` already does, to avoid emitting a malformed bare `BaseType` line.

### R2 — Optional per-rule `name`, shown in the editor and written to the filter

Wanted as `Show # rule 0 - Exceptional bases`, primarily so rules are easier to identify in the
overlay's own list.

**What already exists (verified 2026-09-08):**

- `Rule::name: Option<String>` is already in the model (`src/models/config.rs:373`).
- The emitter already writes `{Show|Hide} # {label}` where `label` is `rule.name` falling back to
  a derived `"rule {idx}"` (`src/emitter.rs:336-345`). The author's desired
  `# rule 0 - Exceptional bases` is just a `name` of `"rule 0 - Exceptional bases"`.

**So the work is again overlay-side:** a name field in the rule body, and using the name in the
row header where `row_header_text` currently shows `{ordinal}  {style}`.

**Watch out:** `dynamic_base.json` deliberately ships **without** rule names — `CLAUDE.md` states
dynamic rules are identified by their **index in the `rules` array**, and `PITFALLS.md` §9 is about
ordinal identity being fragile. Adding names must not quietly become a second identity scheme; the
session-only `RuleId` stays the identity, and a name is a label. Worth deciding explicitly whether
a name auto-populates with the derived `"rule N"` (which would then go stale on reorder) or stays
empty until typed.

**Route:** Phase 15 exists in ROADMAP.md as of 2026-09-08. Next is `/gsd-discuss-phase 15`, then
plan and execute. Phase 14 can be verified and closed independently first.

## Registered, Not Fixed

Found while working, deliberately left alone rather than guessed at (2026-09-10).

- **The overlay never says which price source it used.** `PriceSourcePolicy::Auto` silently falls
  back to the committed `prices-fallback.json` pair when `prices.json` is absent or empty. The CLI
  warns on stderr; the overlay has no console (D-17), so a player can Apply a fallback-priced
  filter believing it is live-priced. The plumbing already exists and is unused:
  `CompiledFilter.price_source` is documented as "returned, not printed, so the caller decides how
  to surface it" (D-09), and `grep price_source src/overlay/` finds nothing. A status line beside
  the Apply confirmation would close it. Author, 2026-09-09: not a priority, exceptional scenarios
  can wait.

- **`Breachstone` is emitted as `Stackable Currency` but repoe-fork says `QuestItem`.** Found by
  the same audit that caught Vaal Siphoner (2 of 1347 priced items disagree; the other was fixed).
  Not corrected because the right filter `Class` for it is not confirmable from repoe alone, and a
  wrong guess would break a block that currently works. Needs one in-game check, then a
  `classOverrides` entry in `mapping.json` — the mechanism is already there.

- **The overlay league is pinned to `Forbidden Rites` in `sync::OVERLAY_LEAGUE` and must be
  updated each league.** poe.ninja's `indexed` flag flips between leagues — observed reversing
  within six hours on 2026-09-10/11 — so automatic resolution cannot identify the current league.
  A picker populated from index-state would remove the maintenance burden; deferred deliberately
  rather than bolted onto a bug fix. `sync_economy_blocking` uses automatic league
  resolution, with no equivalent of the CLI's `--league`. That flag exists because poe.ninja can
  flag a live league as not indexed, which is exactly what happened with Forbidden Rites. If the
  auto-pick cannot see the current league, the overlay button will fail with the resolver's message
  and the CLI is the workaround.

## Deferred Items

Items at the **v0.8.0** close on 2026-12-07 (milestone audit `passed`, see
milestones/v0.8.0-MILESTONE-AUDIT.md). Every phase 51-56 VERIFICATION file is `passed` and every
HUMAN-UAT is complete (cb7a4f3; Phase 55: 26 pass, 2 skipped, 1 n/a of 29). No new open
artifacts; the audit's three minor notes are the only new item.

| Category | Item | Status |
|----------|------|--------|
| tech_debt | v0.8.0 audit tech_debt list | see milestones/v0.8.0-MILESTONE-AUDIT.md (silent Ctrl+V drop while busy, unused `view` params in picker_view, separate icon file lists in the installer and package.sh) |

Items acknowledged and deferred at the **v0.7.2** close on 2026-10-24 (open-artifact audit: 30
items; milestone audit `tech_debt`, debt accepted, see milestones/v0.7.2-MILESTONE-AUDIT.md). The
author verified every manual check of phases 44-49 at close (results in
phases/AUTONOMOUS-V072-DEFERRED.md, Round 1 and Round 2 included); three were skipped on purpose:
the network on/off part of the Phase 46 throttle check, the Phase 47 start-up fallback with a chord
held by another app, and the round 1 check of a 3-value background's alpha.

| Category | Item | Status |
|----------|------|--------|
| verification | Phase 44: 44-VERIFICATION.md | human_needed; author-verified at close |
| verification | Phase 45: 45-VERIFICATION.md | human_needed; author-verified at close |
| verification | Phase 46: 46-VERIFICATION.md | human_needed; author-verified at close (network on/off check skipped) |
| verification | Phase 47: 47-VERIFICATION.md | human_needed; author-verified at close (start-up fallback with a held chord skipped) |
| verification | Phase 48: 48-VERIFICATION.md | human_needed; author-verified at close |
| verification | Phase 49: 49-VERIFICATION.md | human_needed; author-verified at close |
| verification | Phases 30-35: 30..35-VERIFICATION.md (6) | human_needed; carried from v0.6 |
| verification | Phases 36-39, 41: *-VERIFICATION.md (5) | human_needed; carried from v0.7 |
| uat | Phase 14: 14-UAT.md | diagnosed, 0 pending; carried from v0.4 / v0.5 |
| uat | Phase 16: 16-HUMAN-UAT.md | partial, 0 pending; carried from v0.5 |
| uat | Phases 30-34: 30..34-HUMAN-UAT.md (5) | partial (83 / 34 / 9 / 9 / 15 pending); carried from v0.6 |
| uat | Phase 35: 35-HUMAN-UAT.md | pending, 0 scenarios; carried from v0.6 |
| uat | Phases 36-39: 36..39-HUMAN-UAT.md (4) | passed, per-scenario lines not filled in (2 / 9 / 4 / 8); carried from v0.7 |
| uat | Phase 41: 41-HUMAN-UAT.md | partial, 8 pending; live update-and-install run waits for a release newer than 0.7.x; carried from v0.7 |
| tech_debt | v0.7.2 audit tech_debt list | see milestones/v0.7.2-MILESTONE-AUDIT.md (economy name edge cases, 46 IN items, hotkey capture limits, 48/49 UI follow-ups, clippy) |

Items acknowledged and deferred at the **v0.7** close on 2026-10-18 (open-artifact audit; no milestone
audit run, closed on the author's UAT: installer, the `v0.7.0-rc.1` release dry run and the numbered
v0.7 check list, all passed; offline league refresh assumed pass):

| Category | Item | Status |
|----------|------|--------|
| uat | Phase 41: 41-HUMAN-UAT.md / 41-MANUAL-VERIFICATION.md | partial; "Up to date" passed, the live download / install run needs a release newer than 0.7.0 |
| uat | Phases 36-39: *-HUMAN-UAT.md | status passed (author results in phases/AUTONOMOUS-V07-DEFERRED.md); per-scenario lines not filled in |
| verification | Phases 36-39, 41: *-VERIFICATION.md | human_needed; covered by the author's UAT, files not updated |
| uat / verification | Phases 14, 16, 30-35 | carried from v0.5 / v0.6 (see below) |
| backlog | 999.18 NVIDIA overlay treats `ff` as a game | open, in ROADMAP backlog |

Items acknowledged and deferred at the **v0.6** close on 2026-10-17 (open-artifact audit; no milestone
audit run, closed on the author's in-game UAT through the feedback rounds):

| Category | Item | Status |
|----------|------|--------|
| uat | Phases 30-34: 30..34-HUMAN-UAT.md | partial (83 / 34 / 9 / 9 / 15 scenarios not recorded); walked by hand in the feedback rounds |
| uat | Phase 35: 35-HUMAN-UAT.md | pending, 0 scenarios recorded |
| verification | Phases 30-35: *-VERIFICATION.md | human_needed; covered by the author's UAT, files not updated |
| uat | Phases 14, 16 | carried from v0.5 (see below) |

Items acknowledged and deferred at the **v0.5** close on 2026-10-15 (open-artifact audit):

| Category | Item | Status |
|----------|------|--------|
| uat | Phase 14: 14-UAT.md | diagnosed, 0 pending scenarios (v0.4 artifact) |
| uat | Phase 16: 16-HUMAN-UAT.md | partial pass accepted, 0 pending; rest in backlog 999.12 |
| tech_debt | v0.5 audit W1-W4 and accepted review findings | See milestones/v0.5-MILESTONE-AUDIT.md |

Items acknowledged and deferred at the **v0.3** close on 2026-06-27 (open-artifact audit was
clear — these are scope/debt carries, not open GSD artifacts):

| Category | Item | Status |
|----------|------|--------|
| docs | `10-01-SUMMARY.md` prose vs `Option<Style>` reality | Cosmetic; code self-consistent and tested |
| scope | ECONX-01 Tablets as a class-less priced `BaseType ==` category | Deferred; needs pricer/emitter support + a poe.ninja spike |
| scope | Config-driven style vocabulary | Backlog Phase 999.1 |
| scope | Generate QoL (GENX-01..04): `--dry-run`, `--diff`, verbose rule logging, stale-prices warning | Deferred to a later milestone |
| scope | Sync extensions (SYNX-01..02): multiple build profiles, alternate price source | Deferred to a later milestone |

Items carried from the **v0.1** close on 2026-05-28:

| Category | Item | Status |
|----------|------|--------|
| uat | Live softcore no-flag `sync` happy path | Blocked on the PoE2 league cycle; tool fails safe. Live integration confirmed via `sync --standard`. Re-confirm on a new league launch. |
| verification | Live network sign-off for `sync` | Signed off 2026-05-28; full live re-check pending an active softcore league. |
| sync | Lenient-parse guard for Standard unique endpoints (`UniqueSanctumRelics` missing `core`) | Non-blocking; wrote 0 uniques on Standard. |
| sync | Optional no-flag `sync` → `--standard` fallback/hint when no challenge league is active | Enhancement idea. |

## Session Continuity

Last session: --stopped-at
Stopped at: Phase 59 UI-SPEC approved
Resume file: --resume-file

## Operator Next Steps

- Push `milestone/v0.8.0-item-picker`, squash-merge it into `main`, tag `v0.8.0` on the merge commit and push the tag (PROJECT.md → Git Workflow)
- Start the next milestone with /gsd-new-milestone

**Planned Phase:** 59 (Selectable Name Lists) — 2 plans — 2026-12-11T04:49:35.741Z

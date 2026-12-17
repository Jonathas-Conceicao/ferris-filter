---
phase: 69-inspect-flow
plan: 01
subsystem: overlay
tags: [inspect, picker, matcher]
requires: [68-01]
provides:
  - "overlay::inspect_view (inspect_rows, inspect_view, inspect_size)"
  - "a pick opens the inspect view; New rule leads into the picker"
key-files:
  created:
    - src/overlay/inspect_view.rs
  modified:
    - src/picker/matcher.rs
    - src/overlay/picker_view.rs
    - src/overlay/app/picker_glue.rs
    - src/overlay/app/picker_host.rs
    - src/overlay/app.rs
    - src/overlay/screenshot.rs
    - CLAUDE.md
metrics:
  completed: 2026-12-17
  tasks: 4
---

# Phase 69 Plan 01: Inspect Flow Summary

A pick (chord or Ctrl+V) now opens the picker window in an inspect view:
the item's plate and icon, **Caught by** with the matching rules as
compact RULES rows, `Result: Shown` / `Hidden` (or `No rule: game
default`), and **Close** / **New rule**. A row opens its rule on RULES
and the view stays; New rule is today's picker flow, whose Cancel ends
the pick. The matcher now answers Simple Defences lines.

## Commits

| Commit | What |
|--------|------|
| b512472 | Matcher: zero-based defence lines from the copy's defence types |
| 4499621 | `src/overlay/inspect_view.rs`, shared tooltip shell in `picker_view.rs` |
| 1091e12 | Glue / host / screenshot: pick opens inspect, New rule, Close, row clicks |
| e56b1de | CLAUDE.md: the inspect flow and `--pick-new-rule` |
| (this) | Phase files, requirements, roadmap, state |

## Tests

- `cargo test --lib -- picker:: overlay::app overlay::picker_view
  overlay::inspect_view overlay::rules overlay::rule_list
  overlay::screenshot`: 616 passed.
- `cargo test --lib -- picker::matcher`: 24 passed (2 new).
- `--test picker_session` 19, `--test picker_pipeline` 9,
  `--test picker_corpus` 4, `--test rule_matcher` 4,
  `--test overlay_rules` 4, `--test isolation_guard` 6: all passed.
- Clippy: no new warnings in touched files (the one in
  `picker_host.rs::place_picker` predates this phase).

## Screenshots

Under `%LOCALAPPDATA%\Temp\claude\p69\shots\` (test filter
`%LOCALAPPDATA%\Temp\claude\p69\test.filter`):

- `inspect-chain.png` — rare Soldier Cuirass: rule 1 (Continue, minimap
  chip) and rule 3 (Simple Defences group, style C), `Result: Shown`;
  rule 2 (`AreaLevel`) is skipped as unknown.
- `inspect-none.png` — Hardwood Targe: `No rule: game default`.
- `inspect-economy.png` — Divine Orb caught by the economy S tier rule
  (padlock row).
- `new-rule.png` — `--pick-new-rule`: today's picker over the pending rule.

## Judgement calls

See 69-CONTEXT D-01..D-12. The ones worth a look:

1. Inspect does not move the overlay (tab, search, scroll stay); only a
   row click or New rule does (D-03).
2. Revert / Reload / filter switch / Apply re-evaluate the inspect view
   and never end it (D-06).
3. Escape in inspect closes (as asked); in the new-rule view it still
   hides (D-07).
4. Cancel restores the view as it was at New rule, not at pick time (D-08).
5. A new pick while a rule is pending drops that rule and inspects the new
   item, instead of rewriting the pending rule as before (D-09).
6. The result line `Result: Shown` / `Hidden` under the rows; nothing
   extra for the game default (D-04).
7. Chains longer than 8 rows scroll in a plain egui scroll area (D-11).

## Deviations

None.

## Risks / not done

- Economy rules are matched on the document; while an economy add is
  staged (not yet in the file) the inspect list has no economy rules.
- The real picker window (not the screenshot panel) was not exercised in
  game: focus after a row click and the window resize between the two
  views need a manual check.

## Manual checks (author)

1. In game, pick an item with the pick chord: the picker opens in the
   inspect view, the overlay keeps its tab, nothing is marked unapplied.
2. The Caught by rows match what the game does with the item (Show / Hide,
   Continue chain); an item nothing catches reads `No rule: game default`.
3. Click a user rule row: RULES shows it expanded and editable (search
   cleared, its section unfolded); the picker stays open and on top.
4. Click an economy row: the economy section unfolds and the read-only row
   is expanded.
5. Edit the expanded rule (e.g. disable it): the Caught by list updates at
   once; Apply / Reload keep the inspect view open and up to date.
6. New rule: the window grows into today's picker with the pending
   `Picked:` rule; Cancel removes it and closes the picker entirely.
7. Close and Escape (picker focused) end an inspect pick with no edits; the
   show / hide chord hides both windows and brings the inspect view back.
8. Pick a Simple Defences item (e.g. a Full ES body armour) against a
   Simple Defences rule: it is listed.
9. Check the look of the inspect view against the screenshots above
   (row density, the economy padlock, the Result line).

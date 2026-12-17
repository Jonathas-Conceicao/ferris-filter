---
phase: 67-list-entry-toggles
plan: 01
subsystem: filter-store + rules-editor
tags: [list-entries, ff-off, overlay]
requires: []
provides:
  - "filter::offlist (split / render of # ff:off, list_entries for the Phase 68 matcher)"
  - "LinePatch::ValuesOff"
  - "per-entry show / hide toggles in the RULES list editor"
key-files:
  created:
    - src/filter/offlist.rs
  modified:
    - src/filter/lineedit.rs
    - src/filter/edit.rs
    - src/overlay/widgets.rs
    - src/overlay/body.rs
    - src/overlay/rules.rs
    - src/overlay/grammar.rs
    - src/dynamic.rs (test only)
    - CLAUDE.md
metrics:
  completed: 2026-12-17
  tasks: 3
---

# Phase 67 Plan 01: List Entry Toggles Summary

Every entry of a BaseType, HasExplicitMod or HasEnchantment list has a
round check at its left. Off moves it at once to the end of the list,
dimmed, and writes it to the line's `# ff:off` part; on moves it to the
end of the enabled entries. The only enabled entry's check is greyed.

## Commits

| Commit | What |
|--------|------|
| a1fd900 | `src/filter/offlist.rs`, `LinePatch::ValuesOff`, `EditError::BadEntry` + tests |
| 299f522 | `BodyEntry.off`, `widgets::entry_list`, `list_change` / `names_edit`, search haystack + tests |
| 12f9668 | CLAUDE.md (quoted lists, `dynamic.filter` metadata), CONTEXT, PLAN |

## Tests

- `cargo test --lib -- filter::` 235 passed; `filter:: overlay::rules overlay::widgets
  overlay::conditions overlay::grammar` 422 passed; `overlay::body` 161 passed;
  `dynamic::` 32 passed.
- `--test filter_structure` 26, `--test dynamic_filter` 17, `--test filter_roundtrip` 25,
  `--test overlay_rules` 4, `--test picker_session` 19: all passed.
- New: offlist split / render / foreign comment / foreign mentions / `list_entries`;
  ValuesOff LF + CRLF round trip, foreign comment, Values keeps the part, disabled block,
  BadEntry; widget toggle at the left, lone toggle and X inert, no toggles read-only;
  move-to-end, guard, add revives; byte-exact load / toggle / revert (LF + CRLF); off -> on of
  the last enabled entry restores the line; mod-list count kept and the part dropped with its
  last entry; search finds a disabled entry, summary leaves it out; `# ff:group` copies stay
  identical; Apply writes an `# ff:off` filter byte-exactly.
- Clippy: no new warnings in the touched files.

## Screenshots

- `%LOCALAPPDATA%\Temp\claude\p67\shot1.png`: BaseType with 2 enabled + 2 disabled entries
  after a foreign comment (Class keeps its picker).
- `%LOCALAPPDATA%\Temp\claude\p67\shot2.png`: lone enabled BaseType entry and lone `Hale`
  mod (greyed check and X), collapsed rule 1 summary listing only enabled entries.
- `%LOCALAPPDATA%\Temp\claude\p67\plain.png`: a list without `# ff:off`.

## Deviations / judgement calls

- The lone enabled entry's remove X is greyed too while disabled entries remain (see CONTEXT).
- + Add of a disabled entry's name switches that entry on instead of adding a duplicate.
- Disabled mod names are not searchable (enabled ones never were); Class / BaseType are.
- Only the exact `# ff:off` spelling is read.

## Manual checks for the author

1. Expand a rule with a BaseType list of 3+ entries; switch the 2nd off: it moves to the bottom,
   dimmed, the tab shows `*`, and Apply writes `... # ff:off "<entry>"` on the same line.
2. Switch it back on: it lands at the end of the enabled entries; if it was the last one, Revert
   is not needed (the indicator returns to `Filter matches saved rules`).
3. With one enabled entry left, its check and remove X are greyed and the tooltip reads
   `Disable the rule or remove the condition instead`.
4. On a line with a hand-written trailing comment (`BaseType "A" "B" # note`), switch `B` off:
   the file reads `BaseType "A" # note # ff:off "B"`.
5. In game, after Apply + reload, a disabled base no longer gets the rule's style.
6. Search for a disabled base: the rule is found; its collapsed summary does not list it.
7. HasExplicitMod with a count: switching a mod off keeps the count.
8. Economy rules (expand one in the FF Economy Section) show no checks.
9. A Simple Defences rule written as several blocks: switching an entry off changes every copy
   (one row stays, no `group broken`).

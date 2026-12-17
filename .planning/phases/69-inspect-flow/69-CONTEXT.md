# Phase 69: Inspect Flow - Context

**Gathered:** 2026-12-17 (autonomous; author reviews at milestone end; the
flow and UI are ours to propose and the author's to rework)

## Goal

A pick first shows which rules catch the item (INSP-01..05), built on the
Phase 68 matcher.

## Decisions

- **D-01 Matcher extension (Part A):** zero-based defence lines (`X 0`,
  `= 0`, `== 0` = lacks the type; `> 0`, `>= 1` = has it) are answered from
  `Item.defences`, so Simple Defences rules match. Other thresholds, or a
  copy without defence types, stay Unknown. Reuses `group::zero_based_seg`.
- **D-02 Two views, one window:** `PickState` holds either `inspect`
  (`InspectFlow`: item, footprint, cached content) or `flow` (today's
  `PickFlow`), never both. Both draw in the same `Pick item` viewport with
  the same builder, so New rule does not recreate the window.
  `pick_open()` is true for either, so every rule keyed on an open pick
  (no hide on focus loss, no toast, popups hide the picker, the show / hide
  chord hides both) holds in inspect too.
- **D-03 Inspect writes nothing and moves nothing:** the overlay keeps its
  tab and search (a hidden overlay is revealed). Only a row click or New
  rule moves the view.
- **D-04 Rows come from the RULES rows:** `inspect_rows` maps each
  `MatchedRule` to its `RuleRow` by id (revised in Phase 70: the matcher
  runs the user rules of the document, then the economy rules RULES shows,
  `WorkingFilter::economy_blocks`: the re-priced preview while styles or
  tiers are edited or an add is staged, none while a remove is staged, so
  every economy match is one of the shown rows). So Show / Hide is the row's shown keyword (pending
  preset style), and the chip and summary are the RULES ones. The result
  line is the last row's keyword: `Result: Shown` / `Hidden`.
- **D-05 Re-evaluation:** the content is cached on (epoch, generation,
  economy revision) of the working filter, so any edit, Apply, Revert,
  Reload, filter switch or style change (all rebuild the rows), a staged
  economy add / remove and every new or dropped economy preview recomputes
  it. With no document the
  view reads `The filter could not be loaded.` and New rule is disabled.
- **D-06 Revert / Reload / filter switch / Apply in inspect** only
  re-evaluate; they never end an inspect pick. A pending new-rule pick
  still ends as before (`Pick ended`, Apply silently).
- **D-07 Keys in inspect:** Escape (picker focused) and Alt+F4 end the pick
  like Close; Enter does nothing. In the new-rule view Escape still hides.
- **D-08 Cancel ends the pick** (author decision) and restores the view as
  it was when New rule was pressed (not as at pick time; the user may have
  opened rules meanwhile).
- **D-09 A new pick while a rule is pending** removes the pending rule as
  Cancel does (byte-exact, other edits kept, view not moved) and opens the
  inspect view on the new item. A refused removal keeps the old pick and
  says why.
- **D-10 Economy rows:** the economy padlock in the index slot, muted text;
  a click unfolds the economy section and expands the read-only row.
- **D-11 Long chains** scroll after 8 rows inside the fixed-height list.
- **D-12 Screenshot mode:** `--pick-item` renders the inspect view;
  `--pick-new-rule` presses New rule, implied by `--pick-stage`,
  `--pick-style`, `--pick-name`, `--pick-error`.

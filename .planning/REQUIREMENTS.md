# Requirements: FerrisFilter v0.9.0 Rule Inspect and Item List Disabling

**Defined:** 2026-12-17
**Core Value:** `generate` turns the config into a correct, deterministic PoE2 loot filter.
**Milestone goal:** an item pick first shows which rule(s) of the loaded filter catch the item
(Rule Inspect, part of the existing pick, still called *Pick item* in the UI), and the entries of
a rule's name lists can be switched off one by one without deleting them.

**Naming:** "Rule Inspect" is a development and changelog name only. In the overlay the action
stays the pick (the `Pick item` chord, Ctrl+V paste); no new window, tab or button is called
"Rule Inspect".

## v0.9.0 Requirements

### List entry disabling (LIST)

- [x] **LIST-01**: The name lists of a rule (BaseType, and the mod-name lists HasExplicitMod and
  HasEnchantment, which use the same list editor) give every entry a show / hide toggle at its
  left with a short tooltip (`Show` / `Hide` this entry). Class keeps its grouped picker (a class
  is already switched off by unticking it).
- [x] **LIST-02**: Disabled entries are stored on the same line as a trailing FerrisFilter comment,
  after the enabled values: `BaseType == "A" "B" # ff:off "C" "D"`. The game ignores the comment,
  so a disabled entry no longer matches. A foreign trailing comment on the line is kept, before the
  `# ff:off` part. A line with an `# ff:off` part loads with those entries shown disabled; a line
  without one is byte-identical after load and Apply.
- [x] **LIST-03**: Disabling an entry moves it to the end of the list in the UI at once (not only
  on save / reload), shown dimmed; re-enabling moves it to the end of the enabled entries. Each
  toggle is one pending edit (Revert, the unapplied indicator, Apply) and disable -> enable of the
  same entry with nothing else changed restores the line's bytes when it was last enabled one.
- [x] **LIST-04**: The last enabled entry of a line cannot be disabled (the line would match
  every item or be invalid): its toggle is greyed with a tooltip saying to disable the rule or
  remove the condition instead.
- [x] **LIST-05**: Disabled entries still show in search hits (a search finds a rule by a disabled
  entry) and stay selectable / copyable text; economy rules are read-only and show no toggles; the
  rule's collapsed summary counts only enabled entries; grouped rules (`# ff:group`) keep every
  copy's list identical.

### Rule matching (MATCH)

- [x] **MATCH-01**: A UI-free matcher evaluates a picked item against the loaded filter (the
  in-memory document, unapplied edits included) top to bottom with the game's rules: first match
  wins, `Continue` carries on, disabled rules and disabled list entries are skipped, `==` is exact
  and a bare / `=` list value is a substring match, numeric and Rarity operators compare as in
  game.
- [x] **MATCH-02**: Every condition evaluates to **yes**, **no** or **unknown** from what the
  copied item holds (Class, BaseType, Rarity, ItemLevel, Quality, Sockets, StackSize,
  WaystoneTier, UnidentifiedItemTier, Corrupted, Identified, GemLevel, Width / Height from the
  icon index, ...). Conditions the copy cannot answer (AreaLevel, DropLevel, base defence values,
  mod names, PoE1-only or unknown keywords) are **unknown** and count as **no** (author decision:
  a partial answer is fine), so a rule using one never matches. The matcher still reports which
  conditions were unknown, for tests and a later UI.
- [x] **MATCH-03**: The result is the ordered chain of rules that catch the item: every matching
  `Continue` rule on the way and the first matching non-`Continue` rule, with the final Show /
  Hide; or "no rule, the game default" when none does. The economy section takes part like any
  other rules.
- [x] **MATCH-04**: The matcher is covered by tests over the item-text corpus and hand-written
  filters (operators, substring vs exact, Continue chains, unknown conditions, disabled entries,
  grouped rules), and never panics on any corpus item or the sample filters.

### Inspect flow (INSP)

- [x] **INSP-01**: A pick (chord or Ctrl+V) opens the picker window as today (same header plate,
  icon and look), first in an inspect view: under the item, a **Caught by** list of the matching
  rules from MATCH-03, each a compact row like the RULES rows (index, Show / Hide, name or summary,
  style chip, `Continue` word), or `No rule: game default` when none.
- [x] **INSP-02**: Clicking a user rule in the list opens it on RULES for editing (search
  cleared, its section opened, scrolled to and expanded) and the picker **stays open**, so the
  next matched rule or New rule is one click away; an economy rule opens the same way as its
  read-only row. No `Picked:` rule is written by inspecting; edits made meanwhile re-evaluate the
  list (INSP-04).
- [x] **INSP-03**: A **New rule** button continues into today's picker flow unchanged (the pending
  `Picked: <base>` rule, the lines, Style, Name, Cancel / Confirm); **Close** ends the pick
  without any edit. **Cancel** in the new-rule view removes the pending rule as today and closes
  the picker as a whole (it does not go back to the inspect view).
- [x] **INSP-04**: The inspect view re-evaluates when the document changes while it is open (an
  edit, Apply, Reload or a filter switch) and shows `The filter could not be loaded.` when there is
  no filter; every existing pick refusal (popup, drag, capture, reload, another pick) still holds.
- [x] **INSP-05**: The debug screenshot mode can render the inspect view (`--pick-item` opens it;
  a flag opens the new-rule view as before) so it can be reviewed without the game.

### Release Review (REL)

- [x] **REL-01**: Code cleanup with no in-milestone bug mentioned outside `.planning/`; the
  targeted local suites pass; CI runs the full suite on the tag.
- [x] **REL-02**: CLAUDE.md describes the list toggles, `# ff:off` and the inspect flow; README
  screenshots updated where the picker or a list changed.
- [x] **REL-03**: `Cargo.toml` reads 0.9.0, `Cargo.lock` is refreshed, and `CHANGELOG.md` has a
  `## [0.9.0]` draft.
- [x] **REL-04**: The author has reviewed the whole milestone (one numbered list of manual checks),
  the README and the CHANGELOG section.
- [x] **REL-05**: The author has explicitly asked for the release; only then is the milestone
  squash-merged to `main`, tagged `v0.9.0` and pushed (`main` and the tag only).

## Future Requirements

- Toggles for the Class picker's leftover classes line and for other quoted lists if more appear.
- Inspect answers for mod conditions (needs the advanced copy, out of scope today).
- Editing a matched rule inside the picker window instead of jumping to RULES.

## Out of Scope

| Feature | Reason |
|---------|--------|
| A separate "Rule Inspect" button, chord or window | It is part of the pick (author) |
| Guessing AreaLevel or DropLevel | Not in the copied item; shown as unknown |
| Ctrl+Alt+C advanced copy | Still out of scope (v0.8.0); mod conditions stay unknown |
| Disabled entries in `generate` / `config.json` | The overlay's filter editing only |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| LIST-01 | Phase 67 | Complete |
| LIST-02 | Phase 67 | Complete |
| LIST-03 | Phase 67 | Complete |
| LIST-04 | Phase 67 | Complete |
| LIST-05 | Phase 67 | Complete |
| MATCH-01 | Phase 68 | Complete |
| MATCH-02 | Phase 68 | Complete |
| MATCH-03 | Phase 68 | Complete |
| MATCH-04 | Phase 68 | Complete |
| INSP-01 | Phase 69 | Complete |
| INSP-02 | Phase 69 | Complete |
| INSP-03 | Phase 69 | Complete |
| INSP-04 | Phase 69 | Complete |
| INSP-05 | Phase 69 | Complete |
| REL-01 | Phase 70 | Complete |
| REL-02 | Phase 70 | Complete |
| REL-03 | Phase 70 | Complete |
| REL-04 | Phase 70 | Complete |
| REL-05 | Phase 70 | Complete |

**Coverage:** 19 requirements, 19 mapped, 0 unmapped.

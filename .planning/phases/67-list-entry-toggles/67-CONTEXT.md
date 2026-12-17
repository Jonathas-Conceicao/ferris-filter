# Phase 67: List Entry Toggles - Context

**Gathered:** 2026-12-17
**Status:** Ready for planning

<domain>
## Phase Boundary

Every entry of a rule's BaseType list and of the HasExplicitMod / HasEnchantment name lists can be
switched off and on without deleting it (LIST-01..05). Class keeps its grouped picker. The
disabled entries live on the same line in a trailing `# ff:off` comment. No matcher yet (Phase
68 reads the same split).

</domain>

<decisions>
## Implementation Decisions

### Storage (LIST-02, from the milestone brief)
- `BaseType == "A" "B" # ff:off "C" "D"`; a foreign trailing comment stays in front:
  `BaseType == "A" # note # ff:off "C"`. No entries left removes the whole ` # ff:off` part.
- The parse / render lives in the UI-free `src/filter/offlist.rs`: `split_tail` / `render_tail`
  over the text after the last value, `disabled_entries` for a tokenized line, `list_entries`
  (enabled + disabled of one line's grammar text) for Phase 68's matcher.
- The `# ff:off` part owns exactly the one space in front of its `#`, so the foreign part
  (spacing included) is kept byte for byte and off -> on of the last enabled entry restores the
  line.
- The part is recognised only when everything after the marker is whitespace-separated quoted
  entries; a foreign comment that merely mentions `ff:off` stays foreign.
- A new `LinePatch::ValuesOff(values, off)` rewrites the values and the part in one validated
  edit; plain `LinePatch::Values` already keeps the whole tail, so + Add and removing an enabled
  entry keep the disabled ones untouched. New `EditError::BadEntry` for a quote / control
  character in a disabled entry.

### UI (LIST-01, 03, 04)
- The toggle is the skin's round check (`ff_check`, the same control as a rule's enabled check),
  22pt at the row's left; checked = enabled. Disabled entries are drawn in `pal::DISABLED`.
- `widgets::entry_list` (new) draws enabled then disabled entries; `string_list` stays as the
  no-toggle wrapper. `body::list_change` is the pure move logic, `body::names_edit` builds the
  action (plain value edit when the off part is unchanged).
- Judgement: the only enabled entry's remove X is greyed too while disabled entries remain
  (same tooltip): removing it would either drop the disabled entries with the line or leave a
  line that matches everything. With no disabled entries the lone X removes the line as before.
- Judgement: + Add of a name that is a disabled entry switches that entry back on (moves it to
  the end of the enabled entries) instead of adding a duplicate.
- Toggles show only in an enabled `Ui` (economy rules and read-only disabled-invalid rules draw
  none) and not for Class (also a Class line drawn without a catalog).

### Search / summary / groups (LIST-05)
- Disabled Class / BaseType entries join the row haystack (economy rows too); mod names were
  never searchable, so disabled mod names are not either (parity).
- The summary reads tokens, which never include the comment: only enabled entries count.
- Grouped rules go through the existing group path (`block_action` + `group::resync`), so
  every copy gets the identical line.

### Claude's Discretion
- Names: `offlist`, `ValuesOff`, `entry_list`, `ListChange`, `names_edit`.

</decisions>

<deferred>
## Deferred Ideas

- A hand-written `#ff:off` (no space) is not recognised; only `# ff:off`.

</deferred>

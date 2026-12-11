# Phase 59: Selectable Name Lists - Context

**Gathered:** 2026-12-10
**Status:** Ready for planning

<domain>
## Phase Boundary

Names the overlay lists in the rule editor are ordinary selectable, copyable text: the entries of
a quoted list (BaseType, mod names...) and the line of classes outside the catalog groups, in
editable rules and in read-only economy rules. Requirement UI-01. No copy button.

</domain>

<decisions>
## Implementation Decisions

### Scope
- Selectable: quoted-list entries and the leftover-classes line only. Row headers, summary lines,
  chips and other labels stay as they are.
- Drag to select; Ctrl+C or the egui context menu copies. One entry at a time (egui's default);
  selection across several entries only if egui provides it with no extra work.

### Read-only (economy) rules
- Economy rule bodies are drawn in a disabled `Ui` today (no clicks, drags, focus or keys), which
  also blocks selection. The planner chooses how, but the result must be: list entries in a
  read-only rule are selectable / copyable, and every other control stays inert (no edit, no
  focus, no picker, no popup). Tests show that selecting never edits a rule or marks anything
  unapplied, in editable and read-only rules.

### Look (overlay style: not texty)
- I-beam cursor on hover and the selection colour the skin's text fields already use; no new
  captions, no tooltips added for this. Text colour/size unchanged.
- A UI-SPEC is generated for this phase; its questions are answered from these decisions, not
  asked (autonomous run, reviews stacked at the end).

### Claude's Discretion
- How to keep selection working inside the read-only body (e.g. selectable labels drawn outside
  the disabled scope, or a read-only mode that does not use `ui.disable()` for those labels).
- Interaction with the quoted list's per-entry remove button and the scroll area.
- Screenshot-mode verification approach.

</decisions>

<code_context>
## Existing Code Insights

- `src/overlay/body.rs`: `quoted_list` (~line 2117), rule body sections wrapped in
  `ui.add_enabled_ui(ctx.editable, ...)` (~3146, 3309, 3323).
- `src/overlay/rule_list.rs`: economy rows disabled with `ui.disable()` (~768, 1276, 1515).
- Skin widgets in `src/skin/` (text field selection colour); keep the PoE2 skin look.
- The overlay's Ctrl+V (paste item into picker) is gated on "no text field focused"; make sure a
  focused/selected label does not break it and Ctrl+C on a selection is not swallowed.

</code_context>

<specifics>
## Specific Ideas

Use case (author): copy base names from a list (e.g. white bases) into a new rule.

</specifics>

<deferred>
## Deferred Ideas

None.

</deferred>

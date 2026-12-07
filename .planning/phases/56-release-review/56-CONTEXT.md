# Phase 56: Release Review - Context

**Gathered:** 2026-12-06
**Status:** Ready for planning

<domain>
## Phase Boundary

The standard Release Review (PROJECT.md → Milestone Close-out): code cleanup, README screenshots,
version 0.8.0, CHANGELOG draft, CLAUDE.md updates, then the author's review of README.md and the
CHANGELOG section as the last step.

</domain>

<decisions>
## Implementation Decisions

- Follow PROJECT.md Milestone Close-out steps 1-5 exactly. No in-milestone bug mentioned outside
  `.planning/`.
- README: refresh changed screenshots with the debug `--screenshot` mode under a temp home and add a
  picker screenshot; draft a Credits line for the GGG item icons and a short Item Picker section, kept
  light (the author rewrites README by hand; wrap prose at 70 chars).
- CLAUDE.md: rows / notes for the pick chord and `pick_hotkey`, the icon pack files beside `ff.exe`
  and in the installer, `ff-art items`, `FF_ITEM_ICONS`, the picker screenshot flags, where picking
  works (inventory / stash / tooltips; ground labels as verified or pending).
- `Cargo.toml` 0.8.0 + `Cargo.lock`; `## [0.8.0] - <date>` CHANGELOG draft (70-char lines).
- The author's review (step 5) is stacked into the end-of-run list; the phase is complete only after
  the author confirms. Merging to main / tagging / pushing is NOT part of this run.

### Claude's Discretion
- Cleanup targets found by review.

</decisions>

<code_context>
## Existing Code Insights

Previous Release Review phases: `.planning/phases/42-release-review/`, v0.7.2 Phase 50 (inline).

</code_context>

<specifics>
## Specific Ideas

None.

</specifics>

<deferred>
## Deferred Ideas

None.

</deferred>

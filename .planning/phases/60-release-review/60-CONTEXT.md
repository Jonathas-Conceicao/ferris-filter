# Phase 60: Release Review - Context

**Gathered:** 2026-12-10
**Status:** Ready for planning

<domain>
## Phase Boundary

Milestone close-out for v0.8.1 per PROJECT.md "Milestone Close-out": cleanup, docs, version,
changelog draft, author review. Requirements REL-01..04.

</domain>

<decisions>
## Implementation Decisions

- REL-01: code cleanup; no in-milestone bug mentioned outside `.planning/`; `cargo test --locked`
  passes (clippy clean as in earlier releases).
- REL-02: CLAUDE.md updated (seven 1.0 classes in the catalog and `Shields` gone; the fallback pair
  following the 1.0 item set; selectable name lists). **No README screenshot refresh** this
  milestone (author, 2026-12-10).
- REL-03: `Cargo.toml` 0.8.1, `Cargo.lock` refreshed, `## [0.8.1]` CHANGELOG draft (wrap prose at
  70 chars; author rewrites it).
- REL-04: the author's review of README.md and the CHANGELOG section is the last step. Before it,
  hand over the deferred manual checks from Phases 57-59 as one numbered list. Nothing is merged
  to main or pushed without the author's yes.

### Claude's Discretion
- Cleanup scope within the milestone's changed files.

</decisions>

<code_context>
## Existing Code Insights

- Release workflow checks tag = `v` + Cargo version and a non-empty CHANGELOG section
  (`installer/release-check.sh`).

</code_context>

<specifics>
## Specific Ideas

None beyond the close-out checklist.

</specifics>

<deferred>
## Deferred Ideas

None.

</deferred>

## Approved CHANGELOG text (author, 2026-12-11)

The author approved this `## [0.8.1]` section as-is before Phase 60 ran. Use it verbatim (adjust
only if Phase 59 shipped something different from the selectable-text line, and say so):

```markdown
## [0.8.1] - 2026-12-11

**Path of Exile 2 1.0** — ready for Conquerors of Wraeclast on day
one.

### Added

- The 1.0 weapon classes **One Hand Swords**, **Two Hand Swords**,
  **Daggers** and **Traps** are in the rule editor's class picker,
  and the item picker handles items of these classes like other
  weapons.
- The 1.0 shield classes **Tower Shields**, **Crest Shields** and
  **Targes** are in the class picker, and the item picker handles
  them like other armour.
- Names in a rule's lists (base types, mod names, other classes) are
  now selectable text: drag over a name and press `Ctrl+C` to copy
  it into another rule. This works in the read-only economy rules
  too.
- Fallback prices include the new 1.0 currency: the castle crafting
  materials (irons, hides, golds and the rest), the Bloodvials, Mark
  of Silas, Soul Core of Vizoma and Sevira's Signets. Their tiers
  are a first guess until the league shows real prices.

### Changed

- `Shields` is no longer a class in the class picker, since 1.0
  split it into Tower Shields, Crest Shields and Targes. Rules that
  still name `Shields` load as written; `Class "Shields"` still
  catches Tower and Crest Shields but not Targes.

### Removed

- The Chaotic Ritual Omens that 1.0 removed are no longer in the
  fallback prices.
```

## Release authorization (author, 2026-12-11)

- **No README.md changes** in this milestone (nothing in it is stale for v0.8.1).
- REL-04 is satisfied: the author approved the CHANGELOG text above and wants README unchanged.
  Do not stop for an author review; the deferred manual checks (Phase 57 UAT, Phase 59 UAT) are
  handed over as one numbered list for the author's morning review.
- After Phase 60, the orchestrator runs the milestone audit and `/gsd-complete-milestone`
  (squash-merge to main, tag v0.8.1, push branch, main and tag) without waiting for the author.
  The author reviews afterwards and will ask for a patch or a rollback if needed.

---
phase: 60-release-review
plan: 01
subsystem: release
tags: [release, changelog, version, cleanup]
requirements-completed: [REL-01, REL-02, REL-03, REL-04]
key-files:
  modified: [CLAUDE.md, Cargo.toml, Cargo.lock, CHANGELOG.md, src/overlay/widgets.rs]
metrics:
  completed: 2026-12-11
---

# Phase 60 Plan 01: Release Review Summary

Milestone v0.8.1 closed out: cleanup audit, CLAUDE.md update, version 0.8.1 with the author-approved changelog section.

## Tasks

1. Cleanup audit (REL-01), commit 0268370. Grepped added lines of
   `git diff 1fa5a97...HEAD -- src tests CLAUDE.md README.md` for
   `WR-[0-9]|CR-[0-9]|IN-[0-9]|UAT|Phase 5[6-9]|regression|review fix`
   and added `fn wr_|cr_|uat|regression` test names. One hit: a
   `(phase 59)` section comment in `src/overlay/widgets.rs`, reworded.
   Nothing else: no dead scaffolding, debug prints or commented-out
   code found. Clippy (`--all-targets --locked -D warnings`): 129
   findings, all pre-existing; none on lines added by this milestone
   (checked against the diff hunks of every touched file). Left alone.
2. CLAUDE.md (REL-02). Added the Shields split note (Tower Shields,
   Crest Shields, Targes; catalog has no `Shields`; bare
   `Class "Shields"` catches Tower and Crest but not Targes) and a
   sentence that the fallback pair follows the 1.0 item set. The
   selectable-text notes were already present (3 mentions). Edited
   with CRLF preserved.
3. Version and changelog (REL-03). `Cargo.toml` and `Cargo.lock`
   (only the ferrisfilter version line) at 0.8.1; approved
   `## [0.8.1] - 2026-12-11` section inserted with CRLF, text
   identical to 60-CONTEXT.md; `[Unreleased]` empty; link block
   updated (`compare/v0.8.1...HEAD`, `[0.8.1]` tag link).
   README.md unchanged.

## Results

- `bash installer/release-check.sh v0.8.1 "$TEMP/ff-notes-0.8.1.md"`:
  exit 0, `version=0.8.1`, `prerelease=false`.
- `cargo test --locked`: 2337 passed, 0 failed (after the version
  bump).

## Deviations from Plan

None beyond the CRLF handling for CLAUDE.md and CHANGELOG.md noted
above. STATE.md and ROADMAP.md deliberately not touched (orchestrator
fixes them by hand).

## Deferred manual checks (numbered, for the author)

1. (57 UAT 1) Pick a real item of each 1.0 class in game: Ctrl+C one
   real item of each of the seven classes (One Hand Sword, Two Hand
   Sword, Dagger, Trap, Tower Shield, Crest Shield, Targe) and pick
   it. The item picker opens; the Base line steps base, class,
   WEAPONS/ARMOUR, Any; Quality and Sockets lines appear as on other
   gear. Check a magic shield specifically (its base may be missing
   until the icon index is regenerated).
2. (57 UAT 2) Confirm the RePoE class names used by sync:
   OneHandSword, TwoHandSword, Dagger, Trap, TowerShield, CrestShield
   and Targe (guessed) match client data / a real `sync metadata` run,
   and each maps to the plural filter spelling.
3. (59 UAT 1) Select and copy a quoted-list entry in an editable
   rule: dragging over a BaseType / mod entry shows the I-beam and the
   gold selection; Ctrl+C puts the full name on the clipboard; the
   rule is not edited and nothing shows as unapplied (no ` *`,
   indicator unchanged).
4. (59 UAT 2) Same in an expanded read-only economy rule: entries
   select and copy the same way, dimmed as before; clicks elsewhere in
   the row (remove X, add field, other controls) stay inert, nothing
   takes focus, no popup opens.
5. (59 UAT 3) Leftover classes line: several classes outside
   config.json's groups (e.g. hand-written `Class "Foo" "Bar" "Baz"`)
   sit level on one line with their remove X; each is selectable and
   copyable, in an editable and in a read-only rule.
6. (59 UAT 4) Long hand-written leftover class: a very long class
   name wraps inside the card with its remove X still visible, and
   copies whole.
7. (59 UAT 5) Long quoted-list entry: a cut entry shows its full name
   in exactly one tooltip (editable and read-only) and copies whole.
8. (59 UAT 6) Ctrl+V picker gate: after selecting / copying an entry,
   Ctrl+V in the shown overlay behaves as before (opens the picker
   only for copied item text, no stray edit).

Nothing from Task 1 was left undone.

## Self-Check: PASSED

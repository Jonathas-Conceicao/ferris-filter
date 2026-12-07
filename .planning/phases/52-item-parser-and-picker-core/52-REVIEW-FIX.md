---
phase: 52
fixed_at: 2026-12-06T23:38:04Z
review_path: .planning/phases/52-item-parser-and-picker-core/52-REVIEW.md
iteration: 3
findings_in_scope: 4
fixed: 4
skipped: 0
status: all_fixed
---

# Phase 52: Code Review Fix Report

**Fixed at:** 2026-12-06T23:38:04Z
**Source review:** .planning/phases/52-item-parser-and-picker-core/52-REVIEW.md
**Iteration:** 3

**Summary:**
- Findings in scope: 4 (CR-01, plus IN-01..IN-03, which bear on it)
- Fixed: 4
- Skipped: 0

Verification: the full `cargo test --locked` and `cargo fmt --check` are green.
`cargo clippy --all-targets` reports nothing in the changed files. Built with
`CARGO_TARGET_DIR=$TEMP/ff-target-52`. `src/overlay/app.rs`, `src/overlay/mod.rs`,
`README.md` and `CHANGELOG.md` are untouched. The only shared-file change is in
`src/overlay/rules.rs`: the snapshot API is narrowed to `pub(crate)` (one doc line added).

## Iteration 3

### CR-01: After a sync that took the Delete path, Cancel or the next sync throws away other edits

**Files modified:** `src/picker/session.rs`, `tests/picker_session.rs`
**Commit:** 2e43266
**Status:** fixed: requires human verification (session state logic)
**Applied fix:** The reviewer's fix. `sync` takes a snapshot right before it writes the
new rule, after the old one is gone (by the pre-pick restore or by the Delete), and
stores it as `self.before` only once the rewrite and fingerprint succeed. So `before`
always holds every edit the session did not make. On the fast path it equals the old
`before`, so the byte-exact tests are unchanged. After a Delete-path sync, a later
restore gives the same document a Delete would, with the user's edit kept. The field
doc states the invariant.

New tests (both fail on the old code, checked by running them against it):
- `other_edits_survive_every_sync_and_cancel_order`: over `cancel_shapes()` x single
  block and `0b101` group: start -> edit -> sync -> cancel, start -> edit -> sync -> sync
  -> cancel, and start -> edit -> cancel. Each keeps the edit (a new rule named `Mine`,
  so it works on every shape) and leaves exactly one picked rule, or none after Cancel.
- `renaming_the_users_rule_survives_sync_then_cancel`: the review's probe (rename the
  user's rule, sync, sync, cancel).

### IN-01: The text-equality check can rewind ids that a text-neutral edit changed

**Files modified:** `src/picker/session.rs`, `tests/picker_session.rs`
**Commit:** d9632b8
**Applied fix:** The session also stores the row ids it last left (`last_ids`). A new
private `untouched` check needs equal text **and** equal row ids before `sync` or `cancel`
takes the snapshot path. Otherwise they use the Delete path, so the new id stays valid.
Test `a_text_neutral_id_change_keeps_the_new_id` duplicates the user's rule and deletes
the original (the text stays the same). It then checks, for both `cancel` and `sync`, that
the copy's id survives and the old id does not come back.

### IN-02: `CancelOutcome::Refused` consumes the session, so the caller cannot retry

**Files modified:** `src/picker/session.rs`, `tests/picker_session.rs`
**Commit:** 6502e8f
**Applied fix:** `cancel` now takes `&mut self`. On `Refused` the session stays live, so
the caller can retry. After `Deleted` it is ended without a flag: a restore starts a new
epoch, and a deleted id is never reused within an epoch (WR-01, iteration 2). The tests
bind sessions as `mut`. `renaming_the_users_rule_survives_sync_then_cancel` also checks
that a second `cancel` returns `Ended` and changes nothing. **API change for Phase 53/55:**
callers keep the session after `cancel` and drop it on `Deleted` / `Ended`.

### IN-03: `rollback_snapshot` is public and drops intervening edits without checking for them

**Files modified:** `src/overlay/rules.rs`
**Commit:** d80495e
**Applied fix:** `DocSnapshot`, `WorkingFilter::snapshot`, `restore_snapshot` and
`rollback_snapshot` are now `pub(crate)`. Only `picker::session` uses them, and the
integration tests never did. `epoch()` stays `pub` because it is read-only. The
`rollback_snapshot` doc now says it drops every edit since the snapshot without checking.
The optional debug assertion was not added. The session's `untouched` check (IN-01) is the
guard on the one path that rolls back to an older snapshot.

## Iteration 2 (history)

Iteration 2 fixed all 5 warnings in scope (WR-01..WR-05, status `all_fixed`) and the
three trivial infos. Full `cargo test --locked` and `cargo fmt --check` were green.

### Fixed Issues

#### WR-01: `restore_snapshot` rewinds the block-id counter

**Files modified:** `src/filter/mod.rs`, `src/overlay/rules.rs`, `tests/picker_session.rs`
**Commit:** 2820b11
**Applied fix:** Added `Document::raise_next_id(&other)`. It sets `next_id` to the larger
of the two counters. `restore_snapshot` calls it before `rebuild()`, so the restored
document has the same bytes and the same ids for its existing blocks, but the counter
never goes back. Ids are now monotonic for the life of a `WorkingFilter`. A re-parse
(Revert, Apply, Reload) still restarts them, and the epoch covers that case.
`CancelOutcome` therefore needs no `Restored` variant, and callers need no `clear_ids`.
Test: `cancel_never_reuses_the_picked_id` runs `start` → `sync` → `cancel` → `AddRule`
over every CR-01 shape and checks that neither pick id is reused.

#### WR-02: A refused `start`, or a failed `sync` rollback, leaves byte drift and a dirty filter

**Files modified:** `src/overlay/rules.rs`, `src/picker/session.rs`, `tests/picker_session.rs`
**Commit:** a552fde
**Applied fix:** Refused writes now use the same snapshot mechanism as Cancel.
- New `WorkingFilter::rollback_snapshot`. It is like `restore_snapshot` but keeps the
  epoch, so the ids and the session stay valid. It also keeps ids monotonic (WR-01).
- `write` no longer deletes a half-built rule. The caller rolls back instead.
- `start` snapshots the document and rolls back on any refusal, including an unknown
  style or no loaded styles. A refused pick now changes nothing byte-wise, and the
  doc comment is now true.
- `sync` snapshots the document before it changes anything. On any refusal it rolls
  back to that snapshot and returns the error. Refusals include a refused Delete and a
  style that can no longer be applied, for example `styles.json` going bad mid-session.
  The old rule and the live session stay, and the caller gets the reason. The rule is
  no longer lost silently.
- Also fixed: the drift on a successful `sync`. While the document is still exactly what
  the session left, `sync` rebuilds from the pre-pick snapshot instead of Delete + AddRule.
  The bytes around the rule are then exactly what `start` would write, so an Apply in the
  middle of a session writes no drift. If anything else changed, it still falls back to
  Delete + rebuild.

Tests (CR-01 shapes × single block and `0b101` group):
- `refused_writes_roll_back_bytes_for_every_shape`: unknown style, no styles, and
  styles that become unusable mid-session (sync refused, text unchanged, session live,
  Cancel still restores).
- `sync_leaves_the_same_bytes_as_start`.

#### WR-03: The "plain lines win" rule misreads hybrid bases with a single-type local mod

**Files modified:** `src/picker/parse.rs`
**Commit:** c359c0a
**Status:** fixed: requires human verification (game-rule assumption)
**Applied fix:** Reverted to ORCH-2 presence: every defence line counts, whether it is
`(augmented)` or not. This **supersedes the iteration-1 WR-05 change** (commit 51d2fa6).
The unit test `plain_defence_lines_win_over_augmented_ones` was replaced by
`every_defence_line_counts_augmented_or_not`. It checks that an AR/ES base with
`Armour: 300 (augmented)` and a plain `Energy Shield: 80` reads `AR/ES`, and that
all-augmented lines still use presence. The rule assumes local defence mods only roll on
bases that already have that defence.

**Note for the author:** CONTEXT says Text defences come from "non-augmented text values".
The code no longer follows that wording, because the wording gives wrong rules for ordinary
hybrid rares. Please confirm the deviation, or reword CONTEXT, in the phase SUMMARY.

#### WR-04: `>= 1` stages on ItemLevel and StackSize are tautologies that pass the gate

**Files modified:** `src/picker/entries.rs`, `tests/picker_pipeline.rs`
**Commit:** 214e7ab
**Status:** fixed: requires human verification (value ranges)
**Applied fix:** `plausible` now gives `ItemLevel` 2-100 and `StackSize` 2 to
`u32::MAX - 1`, so neither chip appears for a value of 1. The item-level ladder's rounded
stage can't be 1-4: with n >= 2 it is 0 (skipped) or >= 5. No tautology backstop was added
to `gate`. Per the orchestrator, the existing "no conditions, not confirmable" refusal stays
the guard.

Tests:
- Unit tests in `entries.rs`: stack size 1 and item level 1 give no chip, and 2 gives
  `>= 2`.
- `every_ladder_ends_with_one_off_and_has_no_repeats` now uses stack size 2.
- `degenerate_numbers_make_no_condition` covers the review's two probes (a single Divine
  Orb, an item-level-1 ring). It also asserts that every chip and Rarity off gives
  `NO_CONDITIONS_REASON`.

#### WR-05: `cancel` reports `Deleted` even when its fallback Delete was refused

**Files modified:** `src/picker/session.rs`
**Commit:** f8a0940
**Applied fix:** `CancelOutcome` gains `Refused(String)`, so it is no longer `Copy`. The
fallback path checks the Delete's `ActionOutcome`. It returns `Deleted` only when the
document changed, and otherwise `Refused` with the status or "The picked rule could not be
deleted.". The doc comment says so. No test: no current row action refuses a Delete of a
live picked rule.

### Info findings (fixed as trivial; not counted above)

| ID | Commit | Change |
|---|---|---|
| IN-01 | f98d8db | `tests/picker_corpus.rs` now compares `defences` unconditionally. A sample expecting none fails if it gains one. The corpus passes. |
| IN-02 | 68ab1e3 | Added a comment on `item_level_applies` saying gems are excluded on purpose, beyond CONTEXT's currency / waystones / uniques. **Please confirm and record this in the SUMMARY.** |
| IN-03 | a23cdf5 | New `structure.rs` unit test `insert_top_below_import_adds_no_leading_blank` fixes the "+ Add rule" output below an `Import` line (`Import\nNEW\n\nShow`) and checks that `remove_block` reverses it. The phase SUMMARY should mention this change in the shared "+ Add rule" output. |

## Iteration 1 (history)

Iteration 1 fixed all 8 findings in scope (status `all_fixed`):

| ID | Commit | Fix |
|---|---|---|
| CR-01 | 3b7a5a0 | `WorkingFilter::snapshot` / `restore_snapshot` / `epoch`. Cancel restores the pre-pick document while nothing else changed, otherwise it falls back to a row Delete. Test `session_cancel_restores_bytes_for_every_shape`. |
| WR-01 | c457782 | Load epoch from a process-wide counter, renewed on every re-read. `is_live` needs the same epoch plus the fingerprint, and a session does not survive Apply. |
| WR-02 | 76d7ae1 | `sync` checks the Delete outcome before it writes anything new. |
| WR-03 | ea93fb2 | `clean_name` is shared by the default name and `set_name`. `gate` refuses control characters. |
| WR-04 | dff20b3 | Defences need the Base chip. `gate` refuses a defence mask without a `BaseType` / `Class` line. |
| WR-05 | 51d2fa6 | Plain defence lines win over augmented ones. **Superseded in iteration 2 by WR-03 (back to ORCH-2 presence).** |
| WR-06 | 6d7c59a | A dictionary hit of another class than the item text's own is ignored. |
| WR-07 | 581efd0 | `plausible` range gate for numeric chips (no `>= 0`, no saturated values). Tightened in iteration 2 by WR-04 (ItemLevel and StackSize start at 2). |

## Notes

- Isolation: as in iterations 1 and 2, the orchestrator ran the fixer inside an existing git
  worktree on branch `worktree-agent-a3f99017974ffd938` and told it to stay on that
  branch. No extra worktree, temp branch or recovery sentinel was created, so no cleanup
  tail was needed.
- This report is not committed. The orchestrator commits it.

---

_Fixed: 2026-12-06T23:38:04Z_
_Fixer: Claude (gsd-code-fixer)_
_Iteration: 3_

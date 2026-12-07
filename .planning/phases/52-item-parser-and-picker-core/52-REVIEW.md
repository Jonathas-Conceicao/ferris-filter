---
phase: 52-item-parser-and-picker-core
reviewed: 2026-12-06T23:45:00Z
depth: standard
iteration: 3
files_reviewed: 18
files_reviewed_list:
  - src/filter/structure.rs
  - src/filter/mod.rs
  - src/overlay/rules.rs
  - src/lib.rs
  - src/picker/aliases.rs
  - src/picker/dictionary.rs
  - src/picker/entries.rs
  - src/picker/item.rs
  - src/picker/mod.rs
  - src/picker/parse.rs
  - src/picker/session.rs
  - src/picker/spec.rs
  - src/picker/state.rs
  - tests/picker_common/mod.rs
  - tests/picker_corpus.rs
  - tests/picker_pipeline.rs
  - tests/picker_session.rs
  - tests/filter_structure.rs
findings:
  critical: 1
  warning: 0
  info: 3
  total: 4
status: issues_found
---

# Phase 52: Code Review Report (re-review after iteration-2 fixes)

**Reviewed:** 2026-12-06T23:45:00Z
**Depth:** standard
**Files Reviewed:** 18 (`src/filter/structure.rs`, `src/filter/mod.rs`, `src/overlay/rules.rs`
and `tests/filter_structure.rs`: phase diff only)
**Status:** issues_found

## Summary

This pass checked the five iteration-2 warnings and three infos against the code, and looked
for regressions from the fixes (monotonic ids, snapshot rollback, the sync rebuild from the
pre-pick copy, `CancelOutcome::Refused`). I ran a throwaway probe test (`tests/zz_probe52.rs`)
with `CARGO_TARGET_DIR=$TEMP/ff-target-52`, then deleted it. The tree is as I found it.
`picker_session`, `picker_pipeline`, `picker_corpus`, `filter_structure` and the `picker::`
lib tests pass.

**Status of the iteration-2 findings:**

| ID | Verdict |
|---|---|
| WR-01 (id rewind) | Fixed. `Document::raise_next_id` keeps the counter monotonic in `put_back`, and `cancel_never_reuses_the_picked_id` covers it. |
| WR-02 (refused start / sync drift) | Fixed for the cases it named. `start` and `sync` roll back to a same-epoch snapshot on any refusal, and a successful sync with no other edits rebuilds from the pre-pick copy. **The sync fast path brings a new data-loss bug (CR-01 below).** |
| WR-03 (augmented defences) | Fixed. Back to ORCH-2 presence, with a unit test for the hybrid AR/ES case. |
| WR-04 (`>= 1` tautologies) | Fixed. `plausible` starts ItemLevel and StackSize at 2. The rounded item-level stage cannot be 1-4. Pipeline probes cover both. |
| WR-05 (cancel outcome) | Fixed. `Refused(String)` is returned when the fallback Delete does not change the document. See IN-02 for a follow-on. |
| IN-01, IN-02, IN-03 | Fixed (unconditional corpus defence check, gem comment, `insert_top_below_import_adds_no_leading_blank`). |

The deferred author decisions (ORCH-2 defence counting, the ItemLevel/StackSize lower bound
of 2) are not re-raised. The code follows both as stated.

## Critical Issues

### CR-01: After a sync that took the Delete path, Cancel or the next sync silently throws away the user's other edits

**File:** `src/picker/session.rs:199-224` (sync), `src/picker/session.rs:251` (cancel)
**Issue:** `self.before` is the pre-pick snapshot taken in `start`, and it is never updated.
The fast paths in `sync` (line 199) and `cancel` (line 251) treat
`wf.text() == self.last_text` as proof that "nothing but the session changed the document
since the pick". When the user edits another rule during the session, the next `sync` takes
the Delete + `write` path (line 203). That path then sets `self.last_text = wf.text()`
(line 223), and the new text **includes the user's edit**. From then on the equality holds
again, but `self.before` still predates the edit. So:

- `cancel` calls `restore_snapshot(self.before)`, which brings back the document from before
  the pick and **drops the user's edit**.
- The next `sync` calls `rollback_snapshot(self.before)` and rebuilds on top of it, which
  **also drops the user's edit**.

Both happen silently. `Deleted` / `Rewritten` is returned and nothing reports the loss.

Probe (USER document, style `unchanged`):
1. `start("Picked: A")`
2. `SetName(user_rule, "Mine")`
3. `sync("Picked: B")`: the text holds `# ff:name Mine` as expected.
4. `cancel` returns `Deleted`, and the text is `Show\n\tClass == "Rings"\n\tSetFontSize 30\n`.
   The `# ff:name Mine` line is gone.

Replacing step 4 with a second `sync("Picked: C")` gives the same loss. The user's rule loses
its name, and the document keeps the new pick.

This is the "pick → tweak another rule → change a chip → Cancel" flow. Phase 53/55 will put
it in front of users, and the existing tests do not cover it.
`cancel_keeps_other_pending_edits` only edits *after* the last sync.
**Fix:** Keep the invariant that `before` is "the document as it would be with no picked rule
and every other edit kept". In the Delete branch, snapshot after the Delete succeeds, and
commit it only when the rewrite succeeds:
```rust
} else {
    let del = wf.apply_action(RowAction::Delete(self.id));
    if !del.changed { /* ... fail(wf, e) ... */ }
}
let base = wf.snapshot(); // pre-write, every other edit kept
let id = match write(wf, spec) { Ok(id) => id, Err(e) => return fail(wf, e) };
// ...
self.before = base;
self.last_text = wf.text();
```
In the fast path, `base` equals `self.before`, so this is also correct there. If the author
wants to avoid this coupling, the alternative is a `diverged: bool` that the Delete branch sets
and that turns off both fast paths for the rest of the session. Add a test for
start → edit another rule → sync → cancel, and for start → edit → sync → sync. Both must keep
the edit. Run them over `cancel_shapes()`.

## Info

### IN-01: The text-equality check can rewind ids that a text-neutral edit changed

**File:** `src/picker/session.rs:199-202, 251`; `src/overlay/rules.rs:2071-2079`
**Issue:** Equal text does not mean equal block ids. Example: the user duplicates rule R
(the copy gets a new id N) and deletes the original. The text is unchanged, but R's id is now
N. A fast-path `sync` or `cancel` then puts back the snapshot's id for R. The UI state keyed by
N (`expanded`, `name_drafts` and the defence-card modes in `rule_list.rs`) is orphaned. The
bytes are correct and nothing is lost, so this is cosmetic. It is worth knowing before
Phase 53/55 wire the session to the row list.
**Fix:** Document it on `PickSession`. Alternatively, compare a cheap id list (the
`rows().map(|r| r.id)` of the session's last state) along with the text before you take a
fast path.

### IN-02: `CancelOutcome::Refused` consumes the session, so the caller cannot retry

**File:** `src/picker/session.rs:247-263`
**Issue:** `cancel(self, ...)` takes the session by value. On `Refused` the rule is still in
the document, but the session that could find and remove it is gone. The caller can only
leave the rule behind or run a plain row Delete. The doc comment says "with the rule still in
place", but it does not say that the session is lost. No current row action refuses this
Delete, so this cannot happen today.
**Fix:** Return the session with the refusal, for example `Refused(String, PickSession)` or
`Result<CancelOutcome, (String, PickSession)>`. Or take `&mut self` and mark the session ended
only on success.

### IN-03: `rollback_snapshot` is public and drops intervening edits without checking for them

**File:** `src/overlay/rules.rs:2064-2069`
**Issue:** The only guard is the epoch. Any same-epoch snapshot is accepted, however old, and
every edit made since then is replaced without a word. The doc comment limits it to "a
snapshot taken during the current edit, with nothing else changed in between". CR-01 is what
happens when that limit is broken. It is `pub` only so that `picker::session` can use it.
**Fix:** Make it `pub(crate)`. Optionally store the document's `serialize()` (or the
generation) in `DocSnapshot`, and in debug builds assert that the caller's expected text
matches.

---

_Reviewed: 2026-12-06T23:45:00Z_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_

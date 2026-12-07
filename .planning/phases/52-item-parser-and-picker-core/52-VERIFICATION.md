---
phase: 52-item-parser-and-picker-core
verified: 2026-12-06T00:00:00Z
status: passed
score: 9/9 must-haves verified (automated); human items pending
overrides_applied: 0
human_verification:
  - test: "Copy a rune and a soul core in game (Ctrl+C) and parse the text"
    expected: "Item class strings match the alias table (Socketables -> Augment) so the Class condition is valid in game"
    why_human: "In-game class strings cannot be verified from the corpus (research-seeded samples)"
  - test: "Pick a waystone and check BaseType == \"Waystone\" matches in game"
    expected: "Rule matches the waystone label"
    why_human: "Game behaviour"
  - test: "Plain Ctrl+C on a hovered item: compare the real text with the corpus shape"
    expected: "Parses to the same fields as the corpus samples"
    why_human: "Corpus is seeded from Exiled Exchange 2 samples; the exact Ctrl+C shape needs a real capture"
  - test: "Capture Tablet, Relics and Skill Gems in game"
    expected: "Class strings resolve to valid filter Class values"
    why_human: "Class strings unverifiable offline"
  - test: "Author decision: Defences counting includes (augmented) lines (REVIEW-FIX iteration 2, WR-03), whereas CONTEXT says 'non-augmented text values'"
    expected: "Confirm the deviation or reword CONTEXT; hybrid rares give the right Simple Defences type"
    why_human: "Design decision"
  - test: "Author decision: ItemLevel and StackSize chips need a value >= 2 (a '>= 1' stage is a tautology)"
    expected: "Accept or change the lower bound"
    why_human: "Design decision"
  - test: "Author decision: item-level chip hidden for gems (beyond CONTEXT's currency / waystones / uniques)"
    expected: "Accept or change"
    why_human: "Design decision"
  - test: "Author decision: the Defences chip starts at its strictest stage (the item's Simple Defences type)"
    expected: "Accept as the default"
    why_human: "Design decision"
---

# Phase 52: Item Parser and Picker Core Verification Report

**Phase Goal:** Copied English item text becomes a parsed item, and a parsed item becomes the chips and pending rule, all pure code with no UI, plus the session lifecycle (insert at top via row actions, rewrite on change, byte-exact Cancel, Simple Defences group runs, session ends without deleting when the rule is gone).
**Verified:** 2026-12-06
**Status:** human_needed (no gaps; only in-game and author-decision items remain)
**Author UAT:** the author's UAT (52-HUMAN-UAT.md) passed on 2026-12-07.
**Re-verification:** No, initial verification

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Every corpus sample parses to the expected class, rarity, name, base, numeric properties; non-English-item text is refused with a reason (SC1, PARSE-01) | VERIFIED | `src/picker/parse.rs` (472 lines); `tests/picker_corpus.rs` `corpus_matches_sidecars` and `negatives_are_refused_with_reason` pass (4 negative fixtures: empty, localised header, plain sentence, truncated header). IN-01 fix compares `defences` unconditionally. |
| 2 | Base recovered for normal, magic, rare, unique, waystones, uncut gems (Level N kept); unknown base falls back to the class (SC2, PARSE-02, PARSE-03) | VERIFIED | `dictionary.rs`/`aliases.rs`/`parse.rs`; corpus sidecars cover magic/rare/unique/waystone/uncut gems; `magic_names_degrade_to_class_without_dictionary` passes; `default_name_from_raw_class_is_clean` passes |
| 3 | Chips walk strictest to off and only supported chips appear (SC3, CHIP-01, CHIP-02, CHIP-04) | VERIFIED | `entries.rs` 9 entries with `applies`/`ladder`; `dedupe` ends each ladder in exactly one Off; `advance_cycles_back_to_strictest`, `every_stage_passes_the_gate`, `degenerate_numbers_make_no_condition` pass |
| 4 | Rarity is two pickers (operator ==, >=, <=, off plus value), default == item rarity, tautologies written as no line (CHIP-03, judged against CONTEXT) | VERIFIED | `state.rs` `RarityOp` / `RARITY_OPS`; unit tests in `state.rs` pass |
| 5 | Every chip starts strictest, rule named `Picked: <base>` (class when base unknown), style `unchanged`, adding/removing an entry is one table row (SC4, CHIP-05, CHIP-06) | VERIFIED | `state.rs:99` `"Picked: {}"`; `ENTRIES` const table in `entries.rs:87`; `defaults_for_every_sample` passes |
| 6 | Pending rule written only through existing row actions, inserted at the top; Defences need a class; no-condition rule not confirmable (CHIP-05/06) | VERIFIED | `session.rs` `write()` uses AddRule/AddLine/SetName/ApplyStyle/SetDefenceSelection only; `gate` refuses empty and class-less defences; `no_condition_state_is_never_written`, `defences_never_without_a_class` pass |
| 7 | Cancel restores bytes exactly (incl. multi-block Simple Defences group, with other pending edits) | VERIFIED | `session_cancel_restores_bytes_for_every_shape`, `cancel_restores_bytes_for_group_pick`, `cancel_keeps_other_pending_edits` pass |
| 8 | Session ends without deleting anything when the rule is gone (Revert, Reload, filter switch, row deleted) | VERIFIED | `is_live` = epoch + fingerprint; `ended_sessions_delete_nothing`, `sessions_end_on_reparse_even_when_ids_alias` pass |
| 9 | Review CR-01 fixed: Cancel and sync never discard edits the session did not make | VERIFIED | Read `session.rs`: `before` is re-taken after the Delete-path in `sync` (`base = wf.snapshot()`, committed only on success), `untouched` compares text and row ids, `cancel` falls back to Delete when not untouched. `other_edits_survive_every_sync_and_cancel_order` (start/edit/sync/cancel, edit/sync/sync/cancel, edit/cancel; masks None and Some(0b101); every shape), `renaming_the_users_rule_survives_sync_then_cancel`, `a_text_neutral_id_change_keeps_the_new_id` all pass |

**Score:** 9/9 truths verified

### Required Artifacts

| Artifact | Status | Details |
|----------|--------|---------|
| `src/picker/{mod,item,aliases,dictionary,parse,entries,spec,state,session}.rs` | VERIFIED | Substantive (3800 lines with tests), wired via `pub mod picker` in `src/lib.rs`, UI-free |
| `src/overlay/rules.rs` (snapshot / restore / epoch additions) and `structure.rs` fix | VERIFIED | Used by `session.rs`; covered by overlay and structure unit tests (all pass) |
| `tests/picker_corpus.rs`, `picker_pipeline.rs`, `picker_session.rs` | VERIFIED | 3 + 8 + 17 tests pass |
| `CLAUDE.md` `src/picker/` row | VERIFIED | Present at line 48 |

### Key Link Verification

| From | To | Via | Status |
|------|----|----|--------|
| `session.rs` | `WorkingFilter` row actions | `apply_action(RowAction::...)` | WIRED |
| `session.rs` | grammar gate | `crate::dynamic::blocking_errors` on scratch doc | WIRED |
| `entries.rs` | overlay class picker | `ClassCatalog::groups()` via `group_of` | WIRED |
| `session.rs` | Simple Defences group writer | `cover` / `canonical_texts` / `SetDefenceSelection` | WIRED |

### Behavioral Spot-Checks

Full suite run with `CARGO_TARGET_DIR=$TEMP/ff-target-52`.

| Check | Command | Result | Status |
|-------|---------|--------|--------|
| Full tests | `cargo test --locked` | lib 1982 passed; all integration suites ok (picker_corpus 3, picker_pipeline 8, picker_session 17, item_corpus 7); 0 failed | PASS |
| Formatting | `cargo fmt --check` | no output, clean | PASS |

Probe execution: not applicable (no probes declared).

### Requirements Coverage

| Requirement | Source Plan | Status | Evidence |
|-------------|-------------|--------|----------|
| PARSE-01 | 52-02, 52-05 | SATISFIED | Truth 1 |
| PARSE-02 | 52-01, 52-02, 52-05 | SATISFIED | Truth 2 |
| PARSE-03 | 52-01, 52-02, 52-05 | SATISFIED | Truth 2 |
| CHIP-01 | 52-03, 52-05 | SATISFIED | Truth 3 |
| CHIP-02 | 52-03, 52-05 | SATISFIED | Truth 3 |
| CHIP-03 | 52-03, 52-05 | SATISFIED (per CONTEXT: operator + value pickers; REQUIREMENTS/ROADMAP "ladder" wording is stale) | Truth 4 |
| CHIP-04 | 52-03, 52-05 | SATISFIED | Truth 3 |
| CHIP-05 | 52-03, 52-04, 52-05 | SATISFIED | Truths 5, 6 |
| CHIP-06 | 52-03, 52-04, 52-05 | SATISFIED | Truths 5, 6 |

All 9 IDs are claimed by plans and mapped to Phase 52 in REQUIREMENTS.md; no orphans. REQUIREMENTS.md traceability table still says "Pending" for all nine while the checkboxes are ticked; update on phase close.

### Anti-Patterns Found

None. No TBD/FIXME/XXX/TODO markers in `src/picker/` or the picker tests.

### Human Verification Required

1. **Rune / soul core class strings.** Copy a rune and a soul core in game. Expect the `Socketables` -> `Augment` alias to give a valid Class.
2. **Waystone base.** Pick a waystone; expect `BaseType == "Waystone"` to match in game.
3. **Plain Ctrl+C text shape.** Capture a real item with plain Ctrl+C; expect it to parse like the corpus samples.
4. **Tablet / Relics / Skill Gems class strings.** Capture each in game; expect valid filter Class values.
5. **Defences counting.** Code counts every defence line, augmented or not (REVIEW-FIX iteration 2 WR-03); CONTEXT says "non-augmented". Confirm the deviation or reword CONTEXT.
6. **ItemLevel / StackSize lower bound 2.** Confirm the chip is absent for a value of 1.
7. **Item level hidden for gems.** Beyond CONTEXT's currency / waystones / uniques; confirm.
8. **Defences chip starts strictest.** Confirm as the default.

### Gaps Summary

No gaps. All truths verified against code and a passing full test run; CR-01 from the last review is independently confirmed fixed. Remaining items need in-game checks or author decisions.

---

_Verified: 2026-12-06_
_Verifier: Claude (gsd-verifier)_

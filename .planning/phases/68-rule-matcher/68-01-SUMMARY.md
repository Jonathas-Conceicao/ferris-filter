---
phase: 68-rule-matcher
plan: 01
subsystem: picker
tags: [matcher, inspect]
requires: [67-01]
provides:
  - "picker::matcher (match_item, condition_verdict, block_verdict, MatchResult) for Phase 69"
  - "WorkingFilter::document()"
key-files:
  created:
    - src/picker/matcher.rs
    - tests/rule_matcher.rs
  modified:
    - src/picker/mod.rs
    - src/overlay/rules.rs
    - CLAUDE.md
metrics:
  completed: 2026-12-17
  tasks: 3
---

# Phase 68 Plan 01: Rule Matcher Summary

`picker::matcher` runs a parsed item through a filter `Document` like
the game and returns the chain of rules that catch it, the final
keyword (or the game default) and the rules passed over only because
of unknown conditions. Unknown counts as no (MATCH-02).

## Commits

| Commit | What |
|--------|------|
| 0505b97 | `src/picker/matcher.rs` + unit tests, `WorkingFilter::document()` |
| 3c89763 | `tests/rule_matcher.rs` (corpus, sample filters, hand-written chains) |
| 7903d2e | CLAUDE.md `src/picker/` row, CONTEXT, PLAN |

## API (for Phase 69)

- `match_item(doc: &Document, subject: Subject<'_>) -> MatchResult`
- `Subject { item: &Item, footprint: Option<(u8, u8)> }` (width, height
  from the icon index cells), `Subject::new(item, footprint)`
- `MatchResult { chain: Vec<MatchedRule>, visibility: Option<BlockKeyword>,
  unknown: Vec<UnknownRule> }`, `is_game_default()`, `terminal()`
- `MatchedRule { id, block, economy, index, keyword, continues }`: `id` is
  the RULES row id (a group's leader), `block` the member that matched,
  `index` 1-based among user rules (RULES numbering) or economy rules
- `UnknownRule { id, economy, index, keywords }`
- `condition_verdict(line: &str, subject) -> Verdict`,
  `block_verdict(doc, block, subject) -> BlockVerdict`,
  `Verdict { Yes, No, Unknown }`

## Tests

- `cargo test --lib -- picker::matcher`: 22 passed.
- `cargo test --lib -- picker:: filter:: overlay::rules`: 421 passed.
- `--test rule_matcher` 4, `--test picker_corpus` 7, `--test item_corpus` 4,
  `--test isolation_guard` 6, `--test overlay_rules` 4, `--test picker_session`
  9, `--test picker_pipeline` 19: all passed.
- Clippy: no warnings in the touched files.

## Judgement calls

See 68-CONTEXT D-01..D-11. The ones the author may want to revisit:

1. Currency, gems and quest items count as `Rarity Normal` (D-05).
2. `!=` / `!` on a name list is "no value contained" (the negation of
   the substring match), and list matching is case-insensitive (D-04).
3. Absent `Quality` = 0 and absent `StackSize` = 1; absent
   `WaystoneTier` / `UnidentifiedItemTier` / `ItemLevel` / `GemLevel` are
   unknown (D-06). So `WaystoneTier < 5` never catches a ring.
4. Base defence lines are always unknown (author decision), so a Simple
   Defences rule (`BaseArmour > 0` / `BaseEvasion 0`) never matches even
   though the copy's defence bits could answer it. Easy to relax later.
5. The reported keyword is the document's; a preset-styled rule whose
   pending style flips Show / Hide shows the file's keyword until Apply
   (Phase 69 can map it through the RULES row).
6. A chain of only `Continue` rules ends on the last one's keyword.

## Deviations

None.

## Manual checks

None: library only. Phase 69 brings the UI.

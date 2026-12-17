---
phase: 70-release-review
reviewed: 2026-12-17T00:00:00Z
depth: deep
files_reviewed: 20
files_reviewed_list:
  - src/dynamic.rs
  - src/filter/edit.rs
  - src/filter/lineedit.rs
  - src/filter/mod.rs
  - src/filter/offlist.rs
  - src/overlay/app.rs
  - src/overlay/app/picker_glue.rs
  - src/overlay/app/picker_host.rs
  - src/overlay/body.rs
  - src/overlay/conditions.rs
  - src/overlay/grammar.rs
  - src/overlay/inspect_view.rs
  - src/overlay/mod.rs
  - src/overlay/picker_view.rs
  - src/overlay/rules.rs
  - src/overlay/screenshot.rs
  - src/overlay/widgets.rs
  - src/picker/matcher.rs
  - src/picker/mod.rs
  - tests/rule_matcher.rs
findings:
  critical: 1
  warning: 5
  info: 6
  total: 12
status: issues_found
---

# Phase 70: Code Review Report (milestone v0.9.0, `git diff main...HEAD -- src tests`)

**Reviewed:** 2026-12-17
**Depth:** deep (read-only; cargo not run)
**Files Reviewed:** 20
**Status:** issues_found

## Summary

Reviewed the `# ff:off` list-entry toggles (offlist.rs, lineedit.rs `ValuesOff`, the body.rs
list editor, rules.rs `BodyEntry.off`), the item matcher (picker/matcher.rs), and the
inspect view with its glue (inspect_view.rs, picker_glue.rs, picker_host.rs).

What holds up:
- A filter without `# ff:off` round-trips unchanged. Loading never writes. When the off
  part is unchanged, `names_edit` falls back to the old `values_edit` path. CRLF is kept
  (`Line::new(.., eol)`). `#` inside quoted values is safe because the tail starts after
  the last tokenized value. A foreign trailing comment stays in front of the marker, and a
  foreign comment that only mentions `ff:off` is not misread (`quoted_run` is strict).
- Grouped copies stay identical, because the patch goes through the normal group-wide
  `EditLine` path.
- No panics found. All slicing goes through `get` or token ranges from the same string,
  and `checked_sub` is used in `inspect_rows`.
- Stale block ids after Reload/Revert are covered by the global `epoch` in the cache key,
  plus the `row(id)` check in `pick_open_rule`.

The main problems are in what the inspect view tells the user:
- The matcher's "unknown" result is computed but never shown, so the view can state a
  wrong answer as if it were certain.
- Economy rows are mapped by position onto a re-priced preview, and the cache is not
  invalidated when that preview changes.

## Narrative Findings (AI reviewer)

## Critical Issues

### CR-01: Unknown conditions are dropped silently, so the inspect view shows a wrong answer as certain

**File:** `src/picker/matcher.rs:118-146`, `src/overlay/inspect_view.rs:122-140`, `src/overlay/app/picker_glue.rs:499-518`
**Issue:** `match_item` treats an Unknown condition as no. It records those rules in
`MatchResult::unknown` (module doc: "its unknown keywords are reported"). Nothing outside
matcher.rs reads `.unknown`: `inspect_rows` builds `InspectContent` from `m.chain` only.
Conditions that are always Unknown include `AreaLevel`, `DropLevel`, `HasExplicitMod`,
`HasImplicitMod`, `Mirrored`, `FracturedItem`, any non-zero `BaseArmour` threshold, and
every unknown or PoE1 keyword. `AreaLevel` is on almost every rule `config.json` generates.

Example: the filter has `Hide` / `AreaLevel >= 65` / `Class "Rings"` / `Rarity Normal`,
followed by a general `Show` rule. Inspecting a normal ring gives "Caught by: <the Show
rule> · Result: Shown". In game the ring is hidden. With no later rule, the view says
"No rule: game default". The user gets a definite, wrong verdict with no hint that a rule
was skipped.

**Fix:** Pass `m.unknown` into `InspectContent::Chain`, then show the rules that might
apply and their keywords. Any unknown rule before the chain's end should also qualify the
Result line ("Shown, unless …"), for example:
```rust
pub(crate) enum InspectContent {
    NoFilter,
    Chain { rows: Vec<InspectRow>, result: Option<BlockKeyword>, maybe: Vec<(InspectRow, Vec<String>)> },
}
```
At minimum, say "N rules above could not be checked (AreaLevel, …)" and leave the result
unqualified only when `m.unknown.is_empty()`.

## Warnings

### WR-01: Economy rows come from a re-priced preview matched by position, and the cache is not invalidated when the preview changes

**File:** `src/overlay/inspect_view.rs:126-133`, `src/overlay/app/picker_glue.rs:505`, `src/overlay/rules.rs:1331-1366,1398-1405`
**Issue:**
1. The matcher always evaluates the economy blocks in the document, which are the file's
   blocks. When the CONFIG tab has style or tier edits (`set_economy_refresh(Some)`) or an
   Add is staged, `economy_rows()` returns the preview's rows instead. These have other ids
   and a different block set and order. `inspect_rows` then falls back to
   `econ.get(mr.index - 1)`. That shows, and opens on click, whatever preview row sits at
   that position. After a tier cutoff edit, a "B tier Currency" match can show as an
   "A tier …" or "C tier …" row.
2. `inspect_content` keys its cache on `(epoch, generation)`. `set_economy_refresh`,
   `set_staged_economy_body` and `stage_remove_economy` only call `refresh_projection`,
   which does not change `generation`. Preview ids restart with every preview (see the
   comment at app.rs:3562). So a cached row id can point to a different row in the new
   preview. `pick_open_rule`'s `economy_rows().any(|r| r.id == id)` check passes, and the
   click expands the wrong economy rule.
3. With Remove staged, `economy_rows()` is empty, so the matched economy rule is dropped
   from `rows`. `result` then takes the keyword of the last user `Continue` rule (or says
   "No rule: game default"), which is not what the file or Apply produces.

**Fix:** Include a preview revision (and the staged op) in the cache key, for example
`(epoch, generation, economy_rev)`, and bump `economy_rev` in `set_economy_refresh`,
`set_staged_economy_body`, `stage_add_economy`, `stage_remove_economy` and
`clear_pending`. To pick the row, either match against `economy_source().document()` so
the matcher and the rows use the same blocks, or skip the position fallback and show
economy matches as non-clickable whenever `has_economy_preview()` is true.

### WR-02: Zero-based defence lines are Unknown for items with no defence data, but the game matches them

**File:** `src/picker/matcher.rs:406-415`, `src/picker/parse.rs:239-250`
**Issue:** `defences` is `None` for any base without defence bits (rings, amulets,
weapons, currency). `defence()` then returns Unknown for `BaseEvasion 0` too. CLAUDE.md
says an item with no defences passes a block whose defence lines are all `... 0`. A
Simple Defences "no EV" rule (`BaseEvasion 0`) without a Class line catches every ring
in game. The inspect view leaves that rule out, together with CR-01's silent drop.
**Fix:** When the parsed item is not armour and has no defence lines (filter class
outside the armour classes, `defences_source == None`), read it as all-false:
`DefenceSeg::No` → Yes and `DefenceSeg::Has` → No. Leave it Unknown only for armour whose
base is not in the dictionary.

### WR-03: Changing only the off part re-encodes the enabled values, and enabling moves an entry to the end

**File:** `src/overlay/body.rs:2189-2206`, `src/overlay/body.rs:2128-2168` (`list_change`)
**Issue:** When `off != entry.off`, `names_edit` always sends
`ValuesOff(grammar::encode(value), off)`. The enabled value span is rewritten from the
decoded list even when the user only removed a disabled entry or disabled one. Two
problems follow:
- (a) Non-canonical spacing or unquoted values change too. For example,
  `BaseType == "A"  "B" "C"` becomes `"A" "B" # ff:off "C"`, and enabling C gives
  `"A" "B" "C"`. The double space is gone, so the rule stays "Unapplied changes" after
  disable → enable.
- (b) Disabling a non-last entry and enabling it again reorders the list: `"A" "B"`
  becomes `"B" "A"`. The text no longer equals the applied text, so the indicator stays
  dirty for a net no-op.

The tests cover only the last entry with single spaces, which is the one case that
restores the bytes.
**Fix:** When the enabled list is unchanged, patch only the tail. One way is a
`LinePatch::Off(Vec<String>)` that rebuilds only `render_tail(foreign, off)`. To make
enabling restore the bytes, consider putting a re-enabled entry back at its original
position, if the off part records it, or accept the reorder and drop the
"disable → enable is byte-exact" claim.

### WR-04: Disabling entries can leave a `HasExplicitMod >= N` count above the number of enabled names

**File:** `src/overlay/body.rs:2128-2168`, `src/overlay/widgets.rs:599-601`
**Issue:** The last-enabled guard checks only `items.len() == 1`. With
`HasExplicitMod >= 2 "Hale" "Haast"`, disabling Haast writes `HasExplicitMod >= 2 "Hale"`
with no warning. The rule now needs two mods matching one name, which is practically never
true, so the rule goes dead without notice. The guard's tooltip also assumes the opposite
danger ("would match everything").
**Fix:** For `CountThenNames`, block a toggle or remove that would leave
`enabled.len() < count` (or clamp the count and say so), and show the reason in the
tooltip.

### WR-05: The Class picker removes a line together with its `# ff:off` entries, bypassing the last-entry guard

**File:** `src/overlay/body.rs:2303-2309`, `src/overlay/body.rs:120`
**Issue:** For `Class`, the grouped picker path passes `off: card.entry.off.clone()`, so
`names_edit` goes to `values_edit`. Unchecking the last class makes `encode` return
`Empty`, and the line is removed. For `Class "Rings" # ff:off "Amulets"` (allowed by
offlist.rs, which lists Class as a name list), the disabled entries are deleted silently.
In the quoted list the same action is blocked by the guard.
**Fix:** In `names_edit`, when the encoded value is empty and `entry.off` is not empty,
return `EncodeError::Empty` (shown inline) instead of `remove`. Alternatively, have
`class_picker` refuse to uncheck the last class while `off` is non-empty.

## Info

### IN-01: A `# ff:off` part preceded by a tab is not restored byte-for-byte

**File:** `src/filter/offlist.rs:66`, `src/filter/offlist.rs:80`
**Issue:** `split_tail` takes ownership only of a single space before the marker.
`render_tail` always writes `" # ff:off"`. A hand-written `"A"\t# ff:off "B"` therefore
leaves `\t` in `foreign` after enabling B, which gives `"A" "B"\t`. Only lines edited by
hand are affected.
**Fix:** Also take ownership of a single tab, or keep the original separator in the
split result.

### IN-02: A refused `ValuesOff` edit gets no inline error

**File:** `src/overlay/app.rs:1047-1057`
**Issue:** `refused_edit` matches only `Whole | Values | Content`. If a `ValuesOff` patch
is refused (grammar gate, stale `expect`), the message appears only on the status line,
not under the list card.
**Fix:** Add `LinePatch::ValuesOff(..)` to the `matches!`.

### IN-03: A second pick during New rule loses the original Restore

**File:** `src/overlay/app/picker_glue.rs:404-408`, `src/overlay/app/picker_glue.rs:433-438`
**Issue:** `open_pick` calls `drop_pending_rule(false)` and does not restore. The next
New rule captures `tab = Rules` plus the current expansion and scroll. Cancel on the
second flow therefore returns to RULES, not to the tab the user was on before the first
pick.
**Fix:** Keep the earlier `Restore` in `PickState`, and reuse it when a new pick replaces
a live flow.

### IN-04: `note_pick_applied` doc says the inspect view stays, but it is never open then

**File:** `src/overlay/app/picker_glue.rs:654-658`
**Issue:** `inspect` and `flow` are never both set, so after a Confirm nothing stays open.
The comment describes a state that cannot happen.
**Fix:** Correct the comment, or decide that Confirm returns to the inspect view and
implement that.

### IN-05: offlist.rs doc claims the matcher reads `list_entries`, but nothing in production does

**File:** `src/filter/offlist.rs:14-15`, `src/filter/offlist.rs:109-126`
**Issue:** The matcher relies on the tokenizer treating the off part as a comment and never
calls `list_entries`. Only tests use it. `list_entries` also drops unquoted values
(`Class Rings` → `enabled: []`), so any future caller would misread those lines.
**Fix:** Delete `list_entries`, or fix the unquoted-value handling and correct the doc.

### IN-06: Disabled `HasExplicitMod` / `HasEnchantment` entries cannot be searched

**File:** `src/overlay/rules.rs:567-583`
**Issue:** `out.off` is filled only inside the `Class` / `BaseType` branch. Disabled mod
names are therefore missing from the search haystack, which is inconsistent with the
other list keywords.
**Fix:** Also extend `out.off` in the `else` branch when `offlist::is_name_list(kw.value)`.

---

_Reviewed: 2026-12-17_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: deep_

## Fixes applied

- **WR-01** (`8351ecf`): `match_item_with` takes the economy source
  (`EconomyBlocks::InDocument` / `Omitted` / `From(&Document)`), and
  `WorkingFilter::economy_blocks()` mirrors `economy_rows()`: no economy rules while a
  remove is staged, the preview's document while a staged add or a pending refresh has
  one, else the file's own. `inspect_rows` finds economy rows by id only (the position
  fallback is gone). The inspect cache key is `(epoch, generation, economy_revision)`;
  the revision moves on every `refresh_projection` (rebuild, stage add/remove, new or
  dropped preview). Tests: `inspect_follows_a_pending_tier_edit`,
  `inspect_follows_a_staged_economy_add`, `inspect_leaves_out_a_staged_economy_remove`
  (picker_glue), `economy_rules_can_come_from_another_document_or_none` (matcher).
- **WR-02** (`8f1152f`): an item without defence bits whose filter class is not an
  armour class or Foci lacks every defence type (`X 0` yes, `> 0` no). An armour piece or
  focus without bits, or an item without a class, stays Unknown. `grouped_rule_is_one_rule`
  updated (a ring now matches the `BaseArmour 0` / `BaseEvasion 0` member).
- **IN-04 / IN-05** (`1d45766`): the `note_pick_applied` and offlist.rs comments
  now say what the code does. `list_entries` is kept (tests use it); its doc notes it
  reads quoted values only.
- Docs: CLAUDE.md (picker core row, inspect view), 68-CONTEXT D-07 / D-10a, 69-CONTEXT
  D-04 / D-05.

Not addressed here: CR-01, WR-03, WR-04, WR-05, IN-01, IN-02, IN-03, IN-06.

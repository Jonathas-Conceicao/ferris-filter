# Phase 68: Rule Matcher - Context

**Gathered:** 2026-12-17 (autonomous; author reviews at milestone end)

## Goal

A UI-free matcher that tells which rules of a filter catch a copied item
(MATCH-01..04). Phase 69 builds the Caught by list on it.

## Decisions

- **D-01 Location:** `src/picker/matcher.rs`. It needs the picker's `Item`
  and the filter `Document`; `picker` already depends on `filter`, so the
  matcher lives on the picker side and `filter` stays item-free.
- **D-02 Input:** a `&Document` (the overlay's in-memory document, unapplied
  edits included; `WorkingFilter::document()` exposes it), the parsed `Item`
  and an optional `(width, height)` footprint from the icon index.
- **D-03 Unknown counts as no** (author decision in MATCH-02). A block
  with no `No` but at least one `Unknown` condition does not match; its
  unknown keywords are recorded per rule in `MatchResult::unknown`, only for
  rules reached before the terminal match.
- **D-04 String lists** (`Class`, `BaseType`): bare / `=` is a substring
  match, `==` exact, `!=` / `!` the negation of the substring match (none of
  the values is contained). Comparison is ASCII case-insensitive. `<` `>`
  etc. on a list are Unknown. Only the line's values are read, so the
  `# ff:off` part (a comment to the game) never matches.
- **D-05 Rarity of Currency / Gem items is Normal.** The game reads a rarity
  component, and currency, gems and quest items carry Normal; the text's
  `Rarity: Currency` / `Rarity: Gem` is a frame word. Several values are
  any-of (`!=` none-of).
- **D-06 Missing values:** `Quality` absent from the copy means 0 (the copy
  shows every non-zero quality); `StackSize` absent means 1; `Sockets` is the
  rune socket count (letters after the digits ignored). `ItemLevel`,
  `GemLevel`, `WaystoneTier`, `UnidentifiedItemTier` absent are Unknown;
  `Identified` is `!unidentified`; `Corrupted` always known. `Width` /
  `Height` are Unknown without a footprint.
- **D-07 Always Unknown:** `AreaLevel`, `DropLevel`, base defence thresholds
  (revised in Phase 69: a zero-based defence line, `X 0` / `= 0` / `== 0` =
  lacks the type, `> 0` / `>= 1` = has it, is answered from `Item.defences`
  when the copy has them, so Simple Defences rules match; revised in
  Phase 70: an item whose filter class carries no base defences (anything
  but the armour classes and Foci: rings, weapons, currency, gems, ...)
  lacks every type, so `X 0` is yes and `> 0` no, as in game; any other
  threshold, or an armour / focus (or classless item) without defence types,
  stays Unknown),
  `HasExplicitMod` / `HasEnchantment`, `Mirrored` and the other booleans the
  parser does not read, unknown keywords and malformed lines.
- **D-08 Chain:** blocks in file order; disabled blocks skipped; a valid
  `# ff:group` run is one rule that matches when any member matches (the
  members share header, Continue and enabled state); a broken group is
  separate rules. Every matching `Continue` rule is listed, then the first
  matching non-`Continue` rule ends the chain. The final visibility is the
  keyword of the last rule in the chain (a chain of only `Continue` rules
  ends on the last one's keyword); an empty chain is the game default.
- **D-09 Identity:** each matched rule carries the rule's block id (a group's
  leader, the RULES row id), the member block that matched, `economy`, and its
  1-based index among user rules (the RULES numbering) or among economy
  rules. The keyword reported is the document's; the overlay's pending-style
  Show / Hide is Phase 69's concern.
- **D-10 Damaged economy markers:** no economy section (every block is a
  user rule), as the RULES list does.
- **D-10a Economy source (Phase 70):** `match_item_with` takes where the
  economy rules come from: the document's own section (`match_item`), none
  (a staged remove), or another document's section (the overlay's re-priced
  preview), read after every user rule since the section is always last.
- **D-11 Imports** are not followed.

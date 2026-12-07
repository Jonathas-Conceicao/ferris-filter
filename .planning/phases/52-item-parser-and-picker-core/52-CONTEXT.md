# Phase 52: Item Parser and Picker Core - Context

**Gathered:** 2026-12-06
**Status:** Ready for planning

<domain>
## Phase Boundary

Pure code, no UI and no OS calls: copied English PoE2 item text → `Item`; `Item` + the entry table →
picker state (chips with their current stage, rarity operator / value, style, name) → the condition
lines of the pending rule, plus the session lifecycle against the real rule model (insert at the top,
rewrite on change, byte-exact Cancel, Simple Defences `# ff:group` runs, closing when the rule is
gone). Phase 55 draws it; Phase 53 feeds it text.

</domain>

<decisions>
## Implementation Decisions

### Parser
- English only; text that is not PoE2 item text (no `Item Class:` / `Rarity:` header) or looks
  localised is refused with a reason string.
- Tolerant: unknown lines skipped, CRLF handled, `(augmented)` / `(unmet)` / `(rune)` style suffixes
  stripped, `{ ... }` advanced-description lines skipped.
- Base recovery per research: identified rare / unique → second name line; magic → longest known
  base inside the name (dictionary behind a trait; Phase 52 ships a dictionary from `mapping.json`
  plus the known base lists in the repo, and Phase 54's pack index plugs in later); `Superior `
  stripped; waystones → `Waystone` (tier read from the base / tier line); uncut gems KEEP
  `(Level N)` in the BaseType (this repo's v0.3 finding); unknown base → the class only.
- Sockets: rune sockets only (gem `G` sockets do not count).
- Class alias table as data (item-text class → filter `Class`), e.g. runes / soul cores.

### Entry table
- One Rust table in `picker/entries.rs` (module path at the planner's discretion under
  `src/overlay/picker/` or `src/picker/` if it must stay UI-free): one row per entry = id, label,
  applies-when, ladder of stages. Adding or removing an entry is a one-row edit. Not a runtime JSON.
- Ladders (strict → loose → off), skipping stages that produce the same condition as the previous one:
  - **Base**: `BaseType == "<base>"` → `Class == "<class>"` → the overlay class picker's group
    (`overlay::classes::ClassCatalog::groups()`, the groups RULES shows; NOT config.json's
    documentation-only `classGroups`) → off.
  - **Item level**: `>= ilvl` → `>= ilvl rounded down to a multiple of 5` → off. Hidden for currency,
    waystones and uniques.
  - **Quality**, **Sockets**: `>= n` → `>= 1` → off (only when present).
  - **Stack size**: `>= n` → off (stackables).
  - **Unidentified tier**, **Waystone tier**: `== N` → `>= N` → off.
  - **Corrupted**: only on corrupted items; `Corrupted True` → off.
  - **Defences**: the item's Simple Defences type (Full AR / Full EV / Full ES / AR/EV / AR/ES / EV/ES /
    AR/EV/ES, from the base's defence facts when known, else from non-augmented text values) → off,
    written through the existing Simple Defences group writer.
- **Rarity is NOT a ladder** (author): two pickers, an operator (`==`, `>=`, `<=`, and off) and a
  rarity value (Normal / Magic / Rare / Unique), defaulting to `==` and the item's own rarity. Absent for
  currency, gems and quest items. A combination that matches every rarity (`>= Normal`, `<= Unique`) is
  written as no Rarity line (or offered as equivalent to off), never as a tautology line.
- **Defences need a class**: while Defences is on, the Base chip skips its "off" stage (the rule keeps
  at least a class / group condition).
- Chip interaction model (UI in Phase 55, the model here): `advance()` = one stage looser
  (left-click), `retreat()` = one stage stricter (right-click); wraps from off back to strictest.
- Every chip starts at its strictest stage. Default style `unchanged`. Name `Picked: <base>`
  (base as shown; class when the base is unknown), user-editable; an edited name survives chip changes.
- A rule with no conditions is reported as not confirmable (reason string), never written as such.

### Session against the rule model
- Built through the existing row-action path (AddRule at the top, SetName, AddLine,
  SetDefenceSelection, ApplyStyle, Delete), not a parallel writer. Each change rewrites the rule in
  one batch; the session tracks the rule by its block id (from the action outcome), never by row
  index or name. If the id no longer resolves (Revert, Reload, filter switch, row deleted), the
  session ends without deleting anything.
- Cancel deletes the whole picked rule (all blocks of a `# ff:group` run). Tests: Cancel restores the
  document bytes exactly (incl. a multi-block Simple Defences pick, and with other pending edits
  present), and the unapplied indicator clears when the pick was the only change.
- Every stage of every fixture passes the grammar gate (test).

### Claude's Discretion
- Module boundaries, type names, whether the dictionary trait lives in the parser or the model.

</decisions>

<code_context>
## Existing Code Insights

Read `.planning/research/FEATURES.md`, `ARCHITECTURE.md` (pending-rule integration, row actions with
file:line refs) and `SUMMARY.md` (Conflicts Resolved).

### Reusable Assets
- `src/overlay/classes.rs` (`ClassCatalog::groups()`), `src/overlay/rules.rs` / `rule_list.rs` /
  `body.rs` / `conditions.rs` (row actions, "+ Add rule" path, Simple Defences group writer),
  `src/overlay/grammar.rs` (grammar gate), `mapping.json`, `config.json` class lists.
- Fixtures from Phase 51: `tests/fixtures/item-text/`.

</code_context>

<specifics>
## Specific Ideas

- Author: "let's have a picker for operation and a picker for rarity on the item, with the default
  being equal to current item rarity".
- The author will review the POC and add / remove picker entries: keep the table obvious.

</specifics>

<deferred>
## Deferred Ideas

- Mods, GemLevel, Identified chip, defence-union stage, remembering stages between picks.

</deferred>

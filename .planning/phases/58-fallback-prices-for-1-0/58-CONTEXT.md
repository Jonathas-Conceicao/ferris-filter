# Phase 58: Fallback Prices for 1.0 - Context

**Gathered:** 2026-12-10
**Status:** Ready for planning

<domain>
## Phase Boundary

`prices-fallback.json` (the committed early-league fallback, paired with the fixed
`tiers-fallback.json`) matches the 1.0 item set: items 1.0 removed are deleted, new 1.0 economy
items in categories the fallback already prices are added. Requirements FALL-01, FALL-02. A
data-only change: no model, loader or schema change.

</domain>

<decisions>
## Implementation Decisions

### Keep it simple (author, 2026-12-10)
- Just add what is new and remove what is removed. No `removed` record, no `provisional` marker,
  no new fields — the file format and `src/models/prices.rs` stay as they are.
- The record of what was dropped lives in the commit message: the commit that deletes them lists
  every removed item, the date 2026-12-11 and the league "1.0 Conquerors of Wraeclast".

### Removed items (FALL-01)
- Check every name on the 1.0 "Removed Items" list against `prices-fallback.json` (the three
  Chaotic Ritual Omens — Rarity, Quantity, Monsters — are known to be there; check the rest:
  Vision Runes, uniques such as Brutus' Brain / Shrouded Mail, bases) and delete the matches.
- `tests/fixtures/seed-prices.json` is a frozen test oracle: do NOT edit it.
- The three anchor orbs stay items[0..2].

### New items (FALL-02)
- Only categories the fallback already has: **Currency** (`Stackable Currency`): Crimson Iron,
  Sanguine Iron, Sovereign Iron, Crimson Copper, Scarlet Hide, Incurable Hide, Undying Hide,
  Crimson Leather, Vermilion Gold, Auric Gold, Eternal Gold, Crimson Silver, Raw Bloodstone,
  Bloodvial of Komaki / Eldra / Rithva / Sevira, Mark of Silas; **Soul Cores** (`Augment`): Soul
  Core of Vizoma; **Map Fragments & Pinnacle Keys** (`Pinnacle Keys`): Sevira's First / Second /
  Third Signet.
- Not added (no fallback category): the new Legacy runes (Runes) and Prospero's Coin (new `Coin`
  class) — deferred until poe.ninja shows their category.
- Tiers, priced in exalt at the tier floor like every other fallback entry (tier floors in
  `tiers-fallback.json`: F 0.001, E 0.05, D 0.1, C 0.2, B 1.0, A 2.5, S 20): within a family a
  later entry is rarer. Crimson Iron / Scarlet Hide / Vermilion Gold **E**; Sanguine Iron /
  Incurable Hide / Auric Gold **D**; Sovereign Iron / Undying Hide / Eternal Gold **C**; the
  single-entry materials (Crimson Copper, Crimson Leather, Crimson Silver) **E**; Raw Bloodstone
  **D**; the four Bloodvials **C**; Mark of Silas **B**; Soul Core of Vizoma **A** (like the
  existing plain `Soul Core of <name>` entries at 2.5); Sevira's Signets **S** (like the current
  Pinnacle Keys at 20).
- Entry shape identical to existing entries (name = baseType, class, category, exalt, chaos null,
  div null); place each next to its category's existing entries.

### Claude's Discretion
- Exact placement within categories; any test that counts fallback items or names a removed omen
  is updated to the new data.

</decisions>

<code_context>
## Existing Code Insights

- `prices-fallback.json` + `tiers-fallback.json` are built into the exe (`include_str!`) and used
  together; `pricer::derive_rates` reads the three anchor orbs.
- Economy section blocks come from these when Fallback is the price source or `prices.json` is
  absent; economy rule names carry tier ranges (`# ff:name <T> tier <Group> <range>`).
- Grep tests for fallback item counts / specific names before editing.

</code_context>

<specifics>
## Specific Ideas

Source: GGG's 1.0 "Item Filter Information" page (New Items, Removed Items sections), author's
download `itemfilter_changes.html`, 2026-12-10. The tiers are a guess, revisited once the league
shows real rarities.

</specifics>

<deferred>
## Deferred Ideas

- Legacy runes and Prospero's Coin in the fallback; real tiers for the new items; poe.ninja
  coverage of the new materials (`mapping.json`).

</deferred>

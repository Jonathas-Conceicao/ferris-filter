---
phase: 58-fallback-prices-for-1-0
reviewed: 2026-12-11T00:00:00Z
depth: standard
files_reviewed: 1
files_reviewed_list:
  - prices-fallback.json
findings:
  critical: 0
  warning: 0
  info: 2
  total: 2
status: issues_found
---

# Phase 58: Code Review Report

**Reviewed:** 2026-12-11
**Depth:** standard
**Files Reviewed:** 1
**Status:** issues_found (info only, nothing blocks shipping)

## Summary

Reviewed `git diff e1235d3 -- prices-fallback.json`, which spans commits 3dc0e9b (removal) and
8eb79d6 (addition). I checked it against 58-CONTEXT.md, the GGG 1.0 page text in `ifc.txt`
(New Items, Renamed Items, Removed Items) and the code that reads the file
(`src/models/prices.rs` `PricesFile`/`PriceItem` with `deny_unknown_fields`, and
`src/pricer.rs` `derive_rates`, `normalize_to_chaos`, `assign_tier` and the category/tier/class
grouping).

What I verified:

- **JSON and shape.** The file parses. It has 224 items. Every entry has exactly the keys
  `name, baseType, class, category, exalt, chaos, div` in that order, `name == baseType`,
  `chaos`/`div` null, and no unknown fields, so `deny_unknown_fields` still loads it. There are
  no duplicate `baseType`s and every byte is ASCII, including the apostrophes in "Sevira's".
- **Line endings.** The working tree is CRLF throughout, including the tail (`i/lf w/crlf`,
  `text=auto`). Git stores LF, as for every other text file.
- **Anchors.** items[0..2] are still Exalted Orb (1.0), Chaos Orb (2.5) and Divine Orb (20).
  They share one unit, so `derive_rates` does not raise `MixedAnchorUnits`.
- **Removed items.** I checked all 92 names on the Removed Items list against `name` and
  `baseType`. Only the three Chaotic omens were in the file, and they are gone. Vision Runes,
  Omen of Chaotic Effectiveness, Brutus' Brain, Shrouded Mail and the removed bases were never
  in it.
- **Renamed items.** I also checked the 54 "renamed from" names, which the plan did not cover.
  None of them is in the file, so no stale name is left.
- **New items.** All 22 names appear verbatim on the New Items list under the class used:
  - 18 are `Stackable Currency`/`Currency`.
  - Soul Core of Vizoma is `Augment`/`Soul Cores`.
  - The three Signets are `Pinnacle Keys`/`Map Fragments & Pinnacle Keys`.

  These class/category strings match existing entries exactly. The exalt values match the
  CONTEXT tiers: S 20, A 2.5, B 1, C 0.2, D 0.1, E 0.05. Legacy runes and Prospero's Coin were
  left out, as deferred.
- **Tier assignment.** Item prices and tier floors are both converted as
  `exalt * exalt_in_chaos`. A value at a floor therefore compares equal and lands in the
  intended tier. `1` and `1.0` are the same f64.
- **Generated block order.** The first appearance of each category is unchanged (Currency,
  Abyssal Eyes, …, Map Fragments & Pinnacle Keys, Omens, Soul Cores, Vault Keys, Incubators).
  For every (category, tier) pair, the first-appearance order of classes is the same before
  and after. Removing Omen of Chaotic Monsters did not make Omens appear later relative to
  other categories, because Omen of Dextral Annulment comes first. So the economy section
  keeps its block order and naming, and only the BaseType lists change.

No correctness, loader or format defects found. Two informational notes follow.

## Narrative Findings (AI reviewer)

## Info

### IN-01: The reason given for Soul Core of Vizoma's tier does not match the data

**File:** `prices-fallback.json:1607-1615`
**Issue:** CONTEXT places Vizoma at A (2.5) "like the existing plain `Soul Core of <name>`
entries at 2.5". In the file, only 3 of the 15 older plain Soul Cores are at 2.5 (Tzamoto,
Topotante, Opiloti). The other 12 (Quipolatl, Jiquani, Azcapa, Zalatl, Cholotl, Atmohua,
Citaqualotl, Puhuarte, Tacati, Ticaba, Zantipi, Xopec) are at 20 (S). The implementation
follows the locked decision, but the reason recorded for it is half true. When the tiers are
revisited (a deferred idea), Vizoma's tier should be decided again rather than assumed to
match "the" Soul Core tier.
**Fix:** No change now. When revisiting the 1.0 tiers, re-check Vizoma against real prices.
Optionally correct the CONTEXT sentence to "like Tzamoto / Topotante / Opiloti at 2.5".

### IN-02: Most new bases have no item icon, and removed bases still have one

**File:** `prices-fallback.json` (added entries). The icon data is in
`assets/poe2/items/item-icons.json`.
**Issue:** `src/picker/dictionary.rs` builds the picker's seed dictionary from this file, so
the 18 new currency bases and the three Signets now resolve in the picker. The embedded icon
index only has Soul Core of Vizoma, so the other 21 new bases will draw the fallback `?` tile.
The index also still lists Omen of Chaotic Rarity/Quantity/Monsters/Effectiveness and the
Vision Runes. This is expected: the pack comes from `cargo ff-art items` against a game
install and is outside this phase. Nothing breaks.
**Fix:** No change in this phase. Regenerate the icon pack against a 1.0 install in a later
phase.

---

_Reviewed: 2026-12-11_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_

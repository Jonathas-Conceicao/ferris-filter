---
phase: 58-fallback-prices-for-1-0
verified: 2026-12-11T00:00:00Z
status: passed
score: 6/6 must-haves verified
overrides_applied: 0
---

# Phase 58: Fallback Prices for 1.0 Verification Report

**Phase Goal:** prices-fallback.json matches the 1.0 item set — items 1.0 removed are deleted, new 1.0 economy items in categories the fallback already prices are added (data-only).
**Verified:** 2026-12-11
**Status:** passed
**Re-verification:** No — initial verification

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | prices-fallback.json holds no item named on the 1.0 Removed Items list (FALL-01) | VERIFIED | Own script parsed all 92 names between "Removed Items" and "Build Guide Information" in ifc.txt and matched them against every `name`/`baseType`: 0 present. `git show 3dc0e9b` removes exactly the three Chaotic omens (27 deleted lines, 0 added). |
| 2 | Removal commit names every removed item, the date 2026-12-11 and the league "1.0 Conquerors of Wraeclast" | VERIFIED | `git show -s 3dc0e9b` body: "removed from the game in 1.0 Conquerors of Wraeclast (2026-12-11)" plus bullets Omen of Chaotic Monsters / Quantity / Rarity — the full set of removed items that were in the file (the other 89 were never in it). |
| 3 | Exalted / Chaos / Divine Orb are still items[0..2] and the fallback pair loads and prices | VERIFIED | items[0..2] = Exalted Orb 1, Chaos Orb 2.5, Divine Orb 20 (one unit). `generate --early-game` loaded the pair and wrote 19106 bytes; `fallback_pair_pins_orbs_to_s_a_b` and derive_rates tests pass. |
| 4 | The 22 new 1.0 items are in the file at the CONTEXT tier floors and appear in the economy section under Fallback prices | VERIFIED | Each of the 22 occurs once, verbatim on the New Items list, with name = baseType, chaos/div null: 18 Stackable Currency/Currency (E 0.05: Crimson Iron/Copper/Leather/Silver, Scarlet Hide, Vermilion Gold; D 0.1: Sanguine Iron, Incurable Hide, Auric Gold, Raw Bloodstone; C 0.2: Sovereign Iron, Undying Hide, Eternal Gold, 4 Bloodvials; B 1: Mark of Silas), Soul Core of Vizoma Augment/Soul Cores 2.5, three Sevira's Signets Pinnacle Keys 20. Generated early-game filter places them in `Currency B/C/D/E`, `Soul Cores A`, `Pinnacle Keys S` blocks. |
| 5 | No new field, marker or record; src/models/prices.rs unchanged | VERIFIED | Top-level keys still `league, fetchedAt, items`; every entry has exactly `name,baseType,class,category,exalt,chaos,div`; no duplicate baseType. `git log e1235d3..HEAD -- src tests` is empty; phase diff touches only prices-fallback.json plus .planning docs. |
| 6 | cargo test --locked passes | VERIFIED | Ran with CARGO_TARGET_DIR in the scratchpad: exit 0, 2324 passed, 0 failed. |

**Score:** 6/6 truths verified

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `prices-fallback.json` | 1.0 early-league fallback prices, contains "Soul Core of Vizoma" | VERIFIED | 224 items (205 - 3 + 22), valid JSON, CRLF kept (2022 lines, 2022 CR; `i/lf w/crlf`), ASCII apostrophes. |

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|-----|--------|---------|
| src/defaults.rs | prices-fallback.json | include_str! | WIRED | `src/defaults.rs:33` embeds the file; `src/compile.rs` loads it as `PRICES_FALLBACK_FILE` for `--early-game`. |
| src/pricer.rs derive_rates | items[0..2] | anchor orbs | WIRED | `derive_rates` at `src/pricer.rs:195`; anchors unchanged and share one unit; generate succeeded through it. |

### Data-Flow Trace (Level 4)

| Artifact | Data | Source | Produces Real Data | Status |
|----------|------|--------|--------------------|--------|
| Economy blocks (fallback) | new item BaseTypes | prices-fallback.json via generate --early-game | Yes — each new item appears once in its tier block, no Chaotic omen | FLOWING |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Fallback economy includes new items | `ferrisfilter generate --early-game --styles tests/fixtures/seed-styles.json --output <scratch>/early58.filter` | Mark of Silas -> Currency B, Soul Core of Vizoma -> Soul Cores A, Sevira's Third Signet -> Pinnacle Keys S, Crimson Iron -> Currency E, Sanguine Iron -> Currency D, Bloodvial of Sevira -> Currency C; "Omen of Chaotic" count 0 | PASS |
| Test suite | `cargo test --locked` | 2324 passed, 0 failed | PASS |

### Probe Execution

Not applicable (no probes declared; data-only phase).

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
|-------------|-------------|-------------|--------|----------|
| FALL-01 | 58-01 | Removed 1.0 items deleted, commit lists items + date + league, pair loads, anchors first | SATISFIED | Truths 1-3 |
| FALL-02 | 58-01 | New 1.0 economy items (listed currency, Soul Core of Vizoma, Sevira's Signets) at tier floors, no marker | SATISFIED | Truths 4-5 |

No orphaned requirements: REQUIREMENTS.md maps only FALL-01 and FALL-02 to Phase 58, both claimed by 58-01. (The traceability table still reads "Pending" for both; the checkboxes are ticked. The orchestrator updates the table at phase close.)

### Anti-Patterns Found

None. prices-fallback.json has no TBD/FIXME/XXX/TODO markers; no code files changed.

Info only:
- The 12 new `Legacy of ...` items (class Augment on the New Items list) and Prospero's Coin (class Coin) are not added. The fallback's Augment entries cover only Abyssal Eyes, Idols and Soul Cores (no Runes category), so this matches "categories the fallback already prices" and the explicit CONTEXT deferral.
- 58-REVIEW IN-01/IN-02 (Vizoma tier rationale; icon pack lacks most new bases) are outside this phase's goal.

### Human Verification Required

None. The tier values are a recorded guess (CONTEXT), not a verifiable correctness claim.

### Gaps Summary

No gaps. The removal and addition are each their own commit, the data matches the GGG 1.0 lists, the fallback pair still loads with the anchors first, the new items reach the Fallback economy blocks at the decided tiers, and the full test suite passes.

---

_Verified: 2026-12-11_
_Verifier: Claude (gsd-verifier)_

# Requirements: FerrisFilter v0.9.1 Econ Sync Fix and CoW Items

**Defined:** 2026-12-21
**Core Value:** `generate` turns the config into a correct, deterministic PoE2 loot filter.
**Milestone goal:** Live economy sync covers the Conquerors of Wraeclast feeds, and every synced
item carries the class the game gives it, so its economy rule matches in game.

**Source:** the live poe.ninja API for `Conquerors of Wraeclast` (2026-12-20/21) compared with the
game data in the built-in icon index (`assets/poe2/items/item-icons.json`). Exchange:
`https://poe.ninja/poe2/api/economy/exchange/current/overview?league=<league>&type=<type>`;
of ~50 probed types only the 15 known ones plus `Forgemarks` return items. Stash (uniques):
`.../economy/stash/current/item/overview?league=<league>&type=<type>`; `UniqueTablets` is new.

**Mode:** auto-release. Phase 71 drafts the CHANGELOG first; the author's approval of it is the
release go. No README changes.

## v0.9.1 Requirements

### Feeds (FEED)

- [x] **FEED-01**: `sync` (CLI and the overlay's Sync economy) fetches the `Forgemarks` exchange
  feed: its 17 items (Bloodvial of Eldra / Komaki / Rithva / Sevira, Auric / Eternal / Vermilion
  Gold, Crimson / Sanguine / Sovereign Iron, Scarlet / Incurable / Undying Hide, Raw Bloodstone,
  Sanguar Resin / Thread / Oil) land in `prices.json` as `Stackable Currency` under a new
  **Forgemarks** category, and the economy section gets Forgemarks tier blocks.
- [x] **FEED-02**: `prices-fallback.json` lists the same 17 items under the **Forgemarks**
  category (tiers and prices unchanged), so Live and Fallback give the same sections.
- [x] **FEED-03**: `sync` fetches the `UniqueTablets` stash feed; each priced unique tablet is a
  unique entry on its base (e.g. The Grand Project -> Irradiated Tablet) and shows in the price-tiered
  unique blocks like the other uniques.

### Classes (CLS)

- [x] **CLS-04**: Every synced non-unique item takes its `class` from the game data built into
  the exe (the icon index) when the index knows the base; `mapping.json`'s per-feed class (and
  `classOverrides`) is used only when it does not. Fixed by this: the 11 Ancient Bones
  (`Stackable Currency`, not `Augment`), Breachstone (`Breachstones`), the Reliquary keys
  (`Vault Keys`), Call of the Shadows and Origin Cradle / Core / Spark (`Pinnacle Keys`), Sevira's
  Signets (`Quest Items`), Simulacrum Splinter and Shattered Triskelion (`Stackable Currency`).
- [x] **CLS-05**: The bones sync into an **Ancient Bones** category (as in the fallback prices),
  so the Abyss feed's Abyssal Eyes section holds only the Gaze items.
- [x] **CLS-06**: Each economy block carries the right label for its class (no block named
  "Abyssal Eyes" or "Map Fragments" for an item of another class), and the economy section never
  splits one tier's items into blocks the game cannot match.
- [x] **CLS-07**: A guard test fails if any `mapping.json` per-feed class, any `classOverrides`
  entry or any class in `prices-fallback.json` disagrees with the icon index for a base the index
  knows.

### Release Review (REL)

- [x] **REL-01**: Code cleanup with no in-milestone bug mentioned outside `.planning/`; the
  targeted local suites pass; CI runs the full suite on the tag.
- [x] **REL-02**: CLAUDE.md describes the changes (the `mapping.json` / sync notes); no README
  changes.
- [x] **REL-03**: `Cargo.toml` reads 0.9.1, `Cargo.lock` is refreshed, and `CHANGELOG.md` has a
  `## [0.9.1]` draft, written first (Phase 71) for the author's approval.
- [x] **REL-04**: The author has approved the CHANGELOG section; the final build matches it (any
  difference goes back to the author before release).
- [x] **REL-05**: With the approval as the release go (auto-release mode), the milestone is
  squash-merged to `main`, tagged `v0.9.1` and pushed (`main` and the tag only).

## Out of Scope

| Feature | Reason |
|---------|--------|
| A new sync of the author's `prices.json` committed to the repo | `prices.json` is per-user and git-ignored |
| Real fallback tiers for the new 1.0 items | Separate deferred follow-up (author review) |
| Class-less priced categories (normal Tablets) | Deferred; this patch touches only the unique tablet feed |
| README changes | Author's call for this milestone |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| REL-03 (changelog draft and version) | Phase 71 | Complete |
| REL-04 (approval) | Phase 71 | Complete |
| FEED-01 | Phase 72 | Complete |
| FEED-02 | Phase 72 | Complete |
| FEED-03 | Phase 72 | Complete |
| CLS-04 | Phase 72 | Complete |
| CLS-05 | Phase 72 | Complete |
| CLS-06 | Phase 72 | Complete |
| CLS-07 | Phase 72 | Complete |
| REL-01 | Phase 73 | Complete |
| REL-02 | Phase 73 | Complete |
| REL-05 | Phase 73 | Complete |

**Coverage:** 12 requirements, 12 mapped, 0 unmapped.

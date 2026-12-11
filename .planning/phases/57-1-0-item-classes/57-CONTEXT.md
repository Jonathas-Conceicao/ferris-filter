# Phase 57: 1.0 Item Classes - Context

**Gathered:** 2026-12-10
**Status:** Ready for planning

<domain>
## Phase Boundary

The overlay's built-in class catalog (`config.json` `weaponClasses` / `armourClasses`, built into
`ff.exe`), the doc-only `classGroups`, and `sync`'s class mapping know the seven Path of Exile 2
1.0 classes, with names verbatim from GGG's 1.0 Item Filter Information page: `One Hand Swords`,
`Two Hand Swords`, `Daggers`, `Traps`, `Tower Shields`, `Crest Shields`, `Targes`. `Shields` is no
longer a class. Requirements CLS-01..05. The `config.json` `rules` array is NOT changed, so
`generate` output and `tests/fixtures/seed-universal.filter` stay byte-identical.

</domain>

<decisions>
## Implementation Decisions

### Class lists (CLS-01, CLS-02, CLS-05)
- `weaponClasses` order: Bows, Crossbows, Daggers, Foci, One Hand Maces, One Hand Swords, Quivers,
  Quarterstaves, Sceptres, Spears, Talismans, Staves, Traps, Two Hand Maces, Two Hand Swords, Wands
  (today's near-alphabetical order kept; new entries slotted in).
- `armourClasses`: Body Armours, Helmets, Gloves, Boots, Tower Shields, Crest Shields, Targes,
  Bucklers. `Bucklers` is unchanged (the class still exists in 1.0).
- `Shields` is removed from `armourClasses` and from `classGroups` (`allArmour`, `allGear`); the
  new classes are added to `classGroups` where the other weapons / shields appear. `classGroups`
  is documentation only.
- Do NOT edit the `rules` array (it names `Shields`; it is the author's own `universal.filter`,
  see backlog 999.30). `artifact_guard` must keep passing.

### No compatibility with pre-1.0 class names (author, 2026-12-10)
- No special handling for the old `Shields` class anywhere. A filter that still names `Shields`
  loads as written and gets whatever the overlay already does for a class outside the groups
  (shown on the leftover-classes line; if the existing grammar check flags it, that is fine —
  "anything holding old grammar we can show as broken"). No migration, no alias.
- `sync` mapping (CLS-04): add overrides for the seven 1.0 classes from guessed RePoE PascalCase
  names (`OneHandSword`, `TwoHandSword`, `Dagger`, `Trap`, `TowerShield`, `CrestShield`, `Targe`)
  to the plural filter spelling. Drop the old `Shield` -> `Shields` override (no old-grammar
  support). Verify the RePoE names in the follow-up patch mined from the client.

### Item picker (CLS-03)
- **No picker logic changes.** The picker's class group and its always-on Quality / Sockets lines
  already come from the catalog's WEAPONS / ARMOUR groups (`src/picker/entries.rs` `group_of`,
  line ~345); updating the catalog is the whole change. Traps count as weapons.
- Tests only: add reconstructed item-text corpus samples (one per new class is fine, bases taken
  from the official 1.0 list, e.g. Broadsword, a Two Hand Sword base, Glass Shank, Jaw Trap,
  Hardwood Targe, a Tower Shield, a Crest Shield), each with its `.expected.json` oracle and a
  `README.md` line marked `reconstructed`, proving the base -> class -> group ladder and the
  Quality / Sockets lines.
- The existing reconstructed `normal-shield.txt` (`Item Class: Shields`, base `Polished Targe`,
  which 1.0 removed) is rewritten to 1.0 text (`Item Class: Targes` with a 1.0 Targe base such as
  `Hardwood Targe`), with its oracle; `tests/item_corpus.rs`'s "shield" coverage check and the
  `tests/picker_common/mod.rs` seed entry (`Polished Targe`, `Shields`) move to the 1.0 names.

### Claude's Discretion
- Exact sample bases/rarities, test names, and how tests assert the class-group step.

</decisions>

<code_context>
## Existing Code Insights

### Reusable Assets
- `src/overlay/classes.rs`: class catalog groups WEAPONS / ARMOUR / JEWELLERY borrowed in order
  from `config.json` (tests at lines ~56-73 compare against the config lists).
- `src/sync/mapping.rs` `normalize_item_class` override table (+ unit tests ~line 233).
- Corpus: `tests/fixtures/item-text/` (+ README), `tests/item_corpus.rs`, `tests/picker_*.rs`,
  `tests/picker_common/mod.rs` (seed dictionary entries).

### Established Patterns
- `config.json` is `include_str!`-embedded; tests round-trip it (`src/models/config.rs`).
- Item-text samples are CRLF byte-exact (`.gitattributes` `-text`).

### Integration Points
- Personal `ssf_*_config.json` files at the repo root are untracked author files: do not touch.

</code_context>

<specifics>
## Specific Ideas

Source of class strings and base names: GGG's "Item Filter Information" page for 1.0 (author's
download `itemfilter_changes.html`, 2026-12-10). One Hand Swords include Shortsword, Broadsword,
Sickle Sword...; Two Hand Swords include Ornate Longsword, Flamberge...; Daggers include Simple
Dagger, Glass Shank, Crone Knife...; Traps include Jaw Trap, Amphora Trap; Tower Shields include
Splintered Tower Shield...; Targes include Hardwood Targe...; Crest Shields include Blazon Crest
Shield...

</specifics>

<deferred>
## Deferred Ideas

- New 1.0 base types in the picker's base dictionary / icon pack (follow-up patch from the client).
- Cleaning the `rules` array and other author-only files (999.30).

</deferred>

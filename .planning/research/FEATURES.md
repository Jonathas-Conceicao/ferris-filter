# Feature Landscape: v0.8.0 Item Picker

**Domain:** Hover an item in PoE2, copy it (Ctrl+C), turn it into a loot-filter rule with chip-per-property strictness cycling
**Researched:** 2026-12-06
**Overall confidence:** MEDIUM. The header, rarity, ilvl, quality, sockets, unidentified, waystone and corrupted formats are HIGH (from Exiled Exchange 2's parser and its test fixtures). Currency, jewel, flask, relic and quest samples are RECONSTRUCTED from parser rules and need one capture session in game (see "Fixture capture").

## 1. Item text format (Ctrl+C) with samples

### Structure (HIGH, EE2 `Parser.ts`)

- Sections are separated by a line of exactly `--------` (8 dashes). The parser splits on that line and drops empty sections.
- Section 0 is the name plate: `Item Class: <X>`, `Rarity: <Y>`, then 1 or 2 name lines.
  - 2 lines (name, then base): identified Rare and Unique.
  - 1 line: Normal (the base), Magic (base wrapped in affix words), Currency, Gem, and **unidentified** Rare / Unique (base only).
- The later sections are order-independent for our purpose. Match each by its line prefix: `Quality: `, `Armour: `, `Evasion Rating: `, `Energy Shield: `, `Requires: `, `Sockets: `, `Item Level: `, `Stack Size: `, `Level: ` (gems), `Waystone Tier` (see below), and the bare lines `Corrupted`, `Twice Corrupted`, `Unmodifiable`, `Mirrored`, `Unidentified`, `Unidentified (Tier N)`.
- Numbers carry decorations to strip: `Quality: +20% (augmented)`, `Armour: 3075 (augmented)`, `Requires: Level 65, 121 (unmet) Str`. Stack sizes can carry a thousands separator (`2,448/40`): strip every non-digit except `/`.
- A trailing `Note: ~b/o 10 divine` section can appear (price note). Ignore it.
- Mod sections are out of scope. Everything under the first mod section can be ignored.

### Ctrl+C versus Ctrl+Alt+C (HIGH for existence, MEDIUM for exact differences)

Ctrl+Alt+C is the "advanced" copy. EE2 uses it so that it can read mod tiers. It prepends `{ Prefix Modifier "Crackling" (Tier: 7) — Damage, Elemental }` headers and shows rolls as `103(101-110)%`. The name plate and all property lines we need are identical in both. **Recommendation:** send plain Ctrl+C only (matches the milestone), and write the parser to skip any line starting with `{ ` so that a pasted advanced copy also works. This also avoids Alt in the synthetic chord. Do not rely on the position of sections.

### Localisation (HIGH)

The `Item Class:` and `Rarity:` prefixes are translated. EE2 keeps a detector table: `Classe d'objet:` and `Rareté:` (fr), `Gegenstandsklasse:` and `Seltenheit:` (de), `Класс предмета:` (ru), `Clase de objeto:` (es), `Classe do Item:` (pt), `アイテムクラス:` (ja), `아이템 종류:` (ko), `物品種類:` and `物品类别:` (zh), `ชนิดไอเทม:` (th). **Recommendation:** English only in v0.8. If the first line starts with a known non-English prefix, show "Item text is not in English (detected: Deutsch). Switch the game language to English." and do not build a rule. Reuse the table as data. Note that EE2 itself checks `Item Class` first, then the rarity line. The picker should do the same.

Exception (HIGH): meta skill gems have **no `Item Class:` line** and start at `Rarity: Gem`. Treat a missing class line with `Rarity: Gem` as a gem.

### Samples

Verified samples come from EE2's `renderer/specs/Parser/items.ts` (2026). The mod sections are trimmed.

**Normal armour with quality (VERIFIED).** A `Superior ` prefix is added when quality > 0. Strip it to get the base.
```
Item Class: Helmets
Rarity: Normal
Superior Divine Crown
--------
Quality: +9% (augmented)
Armour: 174 (augmented)
Energy Shield: 60 (augmented)
--------
Requires: Level 75, 67 (augmented) Str, 67 (augmented) Int
--------
Item Level: 81
```
This is AR/ES (Simple Defences "AR/ES"). The values are modified, so use the presence of the line only, never the number.

**Magic weapon (VERIFIED).** The base is wrapped: `Crackling` (prefix) + `Temple Maul` + `of the Brute` (suffix).
```
Item Class: Two Hand Maces
Rarity: Magic
Crackling Temple Maul of the Brute
--------
Physical Damage: 35-72
Critical Hit Chance: 5.00%
Attacks per Second: 1.20
--------
Requires: Level 28, 57 (augmented) Str
--------
Item Level: 32
--------
(mods)
```

**Rare weapon, identified (VERIFIED).** Name line, then base line.
```
Item Class: Bows
Rarity: Rare
Oblivion Strike
Rider Bow
--------
Physical Damage: 36-61
...
```

**Unique (VERIFIED).** Name line (`The Eternal Spark`), then base line (`Crystal Focus`). Class `Foci`. A filter cannot target a unique by name, so the picker offers `BaseType == "Crystal Focus"` plus `Rarity == Unique` and nothing else.
```
Item Class: Foci
Rarity: Unique
The Eternal Spark
Crystal Focus
--------
Energy Shield: 44 (augmented)
--------
Requires: Level 26, 43 (augmented) Int
--------
Item Level: 81
```

**Rare body armour with quality, sockets, AR only (VERIFIED).** `Sockets: S S S` are rune sockets: one `S` token per socket, space separated. A `(rune)` suffix marks mod lines granted by inserted runes.
```
Item Class: Body Armours
Rarity: Rare
Hate Pelt
Soldier Cuirass
--------
Quality: +20% (augmented)
Armour: 3075 (augmented)
--------
Requires: Level 65, 121 (unmet) Str
--------
Sockets: S S S
--------
Item Level: 80
--------
54% increased Armour, Evasion and Energy Shield (rune)
...
Note: ~b/o 10 divine
```
This is Full AR. Quality and Sockets >= 1 hit the repo's Recycle rule: the picker would produce a rule similar to it.

**Shield (VERIFIED).** AR/EV with `Block chance: 25%`. Shields are in `armourClasses`, so the defence chip applies.
```
Item Class: Shields
Rarity: Normal
Polished Targe
--------
Block chance: 25%
Armour: 71
Evasion Rating: 64
--------
Requires: Level 54, 42 Str, 42 Dex
--------
Item Level: 54
--------
Grants Skill: Raise Shield
```

**Unidentified rare (VERIFIED).** One name line (the base). The mods are hidden. The last section is the bare word `Unidentified`, with **no tier line** here.
```
Item Class: Wands
Rarity: Rare
Volatile Wand
--------
Requires: 113 Intelligence
--------
Item Level: 69
--------
Grants Skill: Level 15 Volatile Dead
--------
Unidentified
```

**Unidentified with tier (VERIFIED).** The tier is present on this magic ring: `Unidentified (Tier 4)`. A bare `Unidentified` carries no tier, so the tier chip must be optional (the regex in EE2 is `^Unidentified(?:\s*\(Tier\s*(\d+)\))?$`). A visible implicit mod is possible on unidentified jewellery.
```
Item Class: Rings
Rarity: Magic
Sapphire Ring
--------
Item Level: 54
--------
{ Implicit Modifier ... }
+23(20-30)% to Cold Resistance
--------
Unidentified (Tier 4)
```
Note that the magic name here is the bare base: an unidentified magic item has no affix words to strip.

**Charm, magic, with quality (VERIFIED).** Class is `Charms`. Flasks use `Life Flasks` / `Mana Flasks` (class names are HIGH from this repo's `flaskCharmClasses`; no flask sample was in the EE2 fixtures).
```
Item Class: Charms
Rarity: Magic
Sprouting Silver Charm of the Bountiful
--------
Quality: +14% (augmented)
Lasts 3.40 (augmented) Seconds
Consumes 20 of 60 (augmented) Charges on use
Currently has 0 Charges
--------
Requires: Level 37
--------
Item Level: 80
```
The base `Silver Charm` is a contiguous run of words inside the name.

**Waystone (VERIFIED).** The tier is part of the **base line**: `Waystone (Tier 14)` (`Waystones` class). EE2 also has a `Waystone Tier: ` client string, which suggests a property line exists in some versions. Read both: the tier from `Waystone Tier: N` if present, otherwise from `(Tier N)` on the base line. The `BaseType` for the rule is `Waystone`, **not** `Waystone (Tier 14)`.
```
Item Class: Waystones
Rarity: Rare
Desolate Route
Waystone (Tier 14)
--------
Revives Available: 2 (augmented)
Pack Size: +34% (augmented)
--------
Item Level: 80
--------
(mods)
```
Blighted / Ravaged waystones wrap the base with a prefix, which EE2 strips by regex. LOW confidence on the exact PoE2 wording: capture one.

**Tablet, corrupted (VERIFIED).** Class is singular, `Tablet`. This repo's filters use `Class == "Tablet"` (22 uses), so the item-text class and the filter class agree. `Corrupted` is its own section.
```
Item Class: Tablet
Rarity: Rare
Planar Challenge
Delirium Precursor Tablet
--------
Item Level: 84
--------
...
Can be used in a personal Map Device...
--------
Corrupted
```
`Twice Corrupted` and `Unmodifiable` exist too. All three count as `Corrupted True` for a filter. `Mirrored` is its own bare section line.

**Uncut gem (VERIFIED).** Rarity is `Currency` and the level is **in the name**.
```
Item Class: Uncut Skill Gems
Rarity: Currency
Uncut Skill Gem (Level 19)
--------
Creates a Skill Gem or Level an existing gem to level 19
```
The repo's filters use `Class == "Uncut Skill Gems" "Uncut Spirit Gems" "Uncut Support Gems"`. The BaseType is `Uncut Skill Gem` (strip ` (Level N)`). Whether the filter's `GemLevel` matches an uncut gem is **unverified**: do not offer a level chip on uncut gems until the author tests it.

**Meta skill gem (VERIFIED).** No `Item Class` line, `Rarity: Gem`, `Level: 14`, and `Sockets: G G G G`. The gem sockets must **not** be offered as the `Sockets` chip.
```
Rarity: Gem
Mirage Archer
--------
Buff, Persistent, Trigger, Duration, Meta
Level: 14
...
Sockets: G G G G
```

**Stackable currency (RECONSTRUCTED, MEDIUM).** `Rarity: Currency` and a `Stack Size: n/max` section. EE2 parses it as `Stack Size: ` + digits with `/`. Class `Stackable Currency` (688 uses in this repo's filters). There is no Item Level line.
```
Item Class: Stackable Currency
Rarity: Currency
Chaos Orb
--------
Stack Size: 12/20
--------
(description)
```

**Jewel, flask, relic, quest item (RECONSTRUCTED, LOW).** No fixture exists in EE2 for these. Class strings that appear in this repo's filters and so are valid filter values: `Jewels`, `Relics`, `Quest Items`, `Life Flasks`, `Mana Flasks`. Jewel and flask follow the standard rarity/ilvl/quality layout. Quest items use `Rarity: Quest` in EE2's client strings (EE2 maps it to Normal). **Do not emit a Rarity condition for any rarity text that is not Normal / Magic / Rare / Unique** (Currency, Gem, Quest, Divination Card).

### Fixture capture (needed before the parser phase)

The author should copy 12-15 items in game and commit them as `tests/fixtures/items/*.txt` (a data fixture directory): a stackable currency, a rune / soul core, a life flask, a jewel, a relic, a quest item, a normal / magic / rare / unique weapon, a corrupted and a mirrored item, an unidentified unique, a skill gem, a support gem, a waystone, and a socketed item with an inserted rune. This both pins the format and tells us the real `Item Class` for runes and soul cores, which is the biggest known mismatch (see section 4).

## 2. Property to filter-condition mapping

Rule of thumb: every chip is a **ladder** of states, the strict state first, `off` last. A state that produces the same condition as the previous one is skipped (no dead clicks). A chip whose property is absent from the item does not appear at all.

### Table stakes

| Chip | Source line | Ladder (strict first) | Filter output | Complexity | Notes |
|------|-------------|----------------------|---------------|------------|-------|
| Base type | name plate (base) | `BaseType == "X"` → `Class == "<item class>"` → class group → off | `BaseType == "Crystal Focus"`; `Class == "Foci"`; `Class == "Bows" "Crossbows" ...` | Med | The group step exists only when the item's class belongs to a group in `ClassCatalog` (WEAPONS, ARMOUR, JEWELLERY, FLASKS & CHARMS); skip it otherwise. Use the picker groups, not the documentation-only `classGroups` aliases. Strictest-first for unique and rare and magic alike. |
| Rarity | `Rarity:` | `== X` → `>= X` → `<= X` → off | `Rarity == Rare`, `Rarity >= Rare`, `Rarity <= Rare` | Low | Skip `>= Unique` (same as `==`) and `<= Normal` (same as `==`). Chip absent for Currency / Gem / Quest. The existing Rarity card in `conditions.rs` already writes these operators. |
| Item level | `Item Level:` | `>= ilvl` → `>= floor to 5` → off | `ItemLevel >= 81`, `ItemLevel >= 80` | Low | Only for gear, jewellery, flasks, charms, jewels, tablets, relics. Absent on currency. Not shown for waystones (tier is the signal) or uniques (noise). Skip the 5-step when equal. Use `>=` for the first state rather than `==`: a rule that matches only one exact ilvl is almost never wanted. |
| Quality | `Quality: +N%` | `>= N` → `>= 1` → off | `Quality >= 20`, `Quality >= 1` | Low | Absent for 0 quality (no chip). `>= 1` is the Recycle-style "any quality". Applies to gear, flasks, charms, gems. |
| Sockets | `Sockets: S S S` (non-gem) | `>= n` → `>= 1` → off | `Sockets >= 3`, `Sockets >= 1` | Low | Count the tokens. **Ignore** when the item is a gem (`G` sockets). LOW confidence on whether filled sockets are counted by `Sockets`; the repo's Recycle rule already uses `Sockets >= 1`, so same semantics. |
| Corrupted | bare `Corrupted` / `Twice Corrupted` / `Unmodifiable` | `Corrupted True` → off | `Corrupted True` | Low | **Chip appears only when the item is corrupted.** An uncorrupted item gets no chip (starting every item at `Corrupted False` adds a condition nobody asked for). |
| Defences | `Armour:` / `Evasion Rating:` / `Energy Shield:` present | Simple Defences chip for the exact type → broader union → off | `BaseArmour > 0` etc. through the existing Simple Defences card (blocks written as `# ff:group` runs) | Med | Map the presence set {AR, EV, ES} to one of the seven chips: Full AR, Full EV, Full ES, AR/EV, AR/ES, EV/ES, AR/EV/ES. Only on armourClasses (shields and bucklers included). Reuse the card and the group writer; **pair it with a Class condition** (the card's own warning: no-defence items also pass). The base ladder must keep at least `Class` while this chip is on, or the picker should warn. |
| Unidentified tier | `Unidentified (Tier N)` | `UnidentifiedItemTier == N` → `>= N` → off | `UnidentifiedItemTier >= 4` | Low | Chip only when the tier is present. Author uses it with the `kite` locator style (CLAUDE.md). |
| Waystone tier | `(Tier N)` on base line or `Waystone Tier: N` | `WaystoneTier == N` → `>= N` → off | `WaystoneTier >= 14` | Low | Base is `Waystone`. Class `Waystones`. |
| Stack size | `Stack Size: n/max` | `StackSize >= n` → off | `StackSize >= 12` | Low | Only when max > 1. Strict first state is the useful "show me stacks of at least this many" rule. |
| Style picker | `styles.json` | the picker's last row | `# ff:style <id> <name>` (preset) or Custom | Low | Reuse the Rules tab STYLE picker. Default: the first non-hidden built-in? **Open decision**: recommend the rule starts as `unchanged` Show so Confirm without a choice only makes the item visible, not styled. |

### Differentiators (worth it, small)

| Chip | Ladder | Complexity | Why |
|------|--------|------------|-----|
| Identified | `Identified False` → off (when the item says `Unidentified` with no tier line) | Low | An unidentified rare with no tier line has no other handle. The keyword exists. |
| Gem level | `GemLevel >= n` → off | Low | Skill and support gems show `Level: n`. Verify `GemLevel` works in PoE2 first (CLAUDE.md says "verify PoE2 applicability"). Keep it OFF the uncut gems. |
| Defence union loosening | Full AR → "any armour" (the 4 chips containing AR selected) → off | Low | The Simple card already supports multi-select. One extra rung gives "all armour bases with AR". |
| Item-name display only | show the unique's name and flavour but never filter on it | Low | Avoids the false expectation that a unique name can be targeted. Pair with a tooltip: "matches every unique on this base" (the existing CLAUDE.md caveat). |
| Class alias table | data row: `item-text class → filter class(es)` | Low | The edge cases in section 4 live in one editable table. |

### Anti-features

| Anti-Feature | Why avoid | Instead |
|--------------|-----------|---------|
| Mod matching (`HasExplicitMod`, tiers, rolls) | Out of scope for v0.8; unidentified items hide mods; large mod-name translation problem | Keep the Rules editor for hand-added mods |
| AreaLevel chip | Not part of the item | The user adds it in the rule editor |
| Mirrored chip | Mirrored items are practically never seen; a filter rule is not the right tool | Defer. If a mirrored item is copied, ignore the line silently |
| Armour / evasion / ES numeric thresholds | The text shows the modified value (quality and mods), not the base; a threshold would be wrong | Only the Simple Defences presence chips |
| Item-name based unique rules | PoE2 filters cannot target a unique by name | Base + Rarity only |
| Exact `Sockets == n` | Matches nothing useful | `>=` ladder |
| Requirements (level, Str / Dex / Int) | Not filterable except via base; noise | Skip |
| Price lookup in the picker | A different feature (EE2 / Awakened territory) | Out of milestone |
| Multi-language parsing | Large translation table; filter strings are English | Detect and refuse politely |
| Auto-sending Ctrl+Alt+C | Alt in synthetic chord, no gain | Plain Ctrl+C |

## 3. Interaction patterns from comparable tools

(MEDIUM. Based on EE2 and the PoE trade widget's behaviour, FilterBlade's "Filter Item" lookup and the author's brief; I did not re-run those tools today.)

- **Chip per property, click to toggle or cycle, value shown on the chip** (EE2 price-check, Awakened PoE Trade). Disabled filters are greyed with their value still visible, so the user sees what they dropped. Recommend: every chip shows its current state text (`BaseType: Crystal Focus` → `Class: Foci` → `Armour group` → muted `Base: any`) and never hides itself when turned off.
- **Start strict, loosen on click** matches EE2's "default on for the properties that identify the item". Order the chips by importance: Base, Rarity, then item properties, then style.
- **Live preview of the result** is the strongest pattern. FilterBlade's item lookup shows which existing rule catches the item. The brief's "pending rule at the top of RULES" achieves this and goes further, because the rule is already editable.
- **Cancel must be safe.** The milestone spec removes only the picked rule. Recommend that the picked rule be inserted as one revertible edit so Cancel is a clean undo.
- **Show the item art and name** so the user knows what was copied (EE2 shows the item header). The icon atlas covers this; the fallback icon keeps the picker usable.
- **One-key to confirm, Escape to cancel.** Enter confirms, Escape cancels, as in the existing popups.
- **Keep the game focus in mind.** The hotkey fires while the game is foreground, then the picker window takes focus. After Confirm the existing Apply flow sends the in-game reload, which needs the game focused again. Hide the picker before the reload runs (the same ordering as the Apply path).
- **Sticky memory (differentiator, optional):** remember the last strictness per chip across picks (the author tends to want "class only" for armour). Defer until after the POC.

## 4. Class names, base recovery and edge cases

### Item class to filter Class

The `Item Class:` text and the filter `Class` use the **same display strings** for the common cases: `Bows`, `Body Armours`, `Helmets`, `Gloves`, `Boots`, `Shields`, `Rings`, `Amulets`, `Belts`, `Jewels`, `Charms`, `Life Flasks`, `Mana Flasks`, `Stackable Currency`, `Waystones`, `Uncut Skill Gems`, `Relics`, `Tablet` (singular), `Quest Items`. This repo's `.filter` files (reference and generated, greppable) use exactly these in `Class ==` lines. Recommend that the picker emit `Class == "<text>"` with the exact operator (a `==` class never matches by substring).

Edge cases to put in the alias table (data, editable):

| Case | Problem | Handling |
|------|---------|----------|
| Runes and soul cores | The repo's `mapping.json` types them as `Augment` and `Socketable` both appear in filters (147/80 uses); the text may say one of them. LOW. | Capture a fixture. Trust the item text; if `mapping.json` `classOverrides` disagrees, prefer the override. |
| Omens, Vault Keys, Pinnacle Keys, Trial Coins, Map Fragments, Incubators | Class strings differ from the plural pattern | Trust the text; add to the table only if a capture disagrees |
| Meta skill gems | No Item Class line | Treat as `Rarity: Gem`; the class is `Skill Gems` or `Support Gems` (unverified, MEDIUM) |
| Currency feed items with another class | `classOverrides` exists for this reason (Vaal Siphoner → Incubators) | Read the copied class, not poe.ninja's |
| Class absent / unknown | The item has no usable class | The base chip starts at `BaseType` only, the Class and group rungs are skipped |
| Uniques | The name is not a base | `BaseType` takes the **second** name line. A single-name-line unique is unidentified: the one line is the base |

### Recovering the base from a magic item name

A magic name is `[prefix] <base> [of suffix]`. EE2's `magic-name.ts` enumerates every contiguous word run of the name and keeps the longest one that is a known base type. **Recommendation:** do the same against the known base list that the `ff-art` atlas index already provides (base type → cell), plus `mapping.json` bases, so there is no second list to maintain. Cases to test:

- `Crackling Temple Maul of the Brute` → `Temple Maul` (longest run that is a base).
- Normal items: `Superior ` prefix (quality) is stripped; no other wrapping.
- Unidentified magic items show the bare base, so a name that already equals a known base wins immediately.
- Longest-match matters when a shorter base is nested in a longer one. A prefix word that is also a base word (`Silver`, `Sapphire`) must lose to the longer run (`Silver Charm`, `Sapphire Ring`).
- A new-league base missing from the list: no match. Then offer **Class only** as the strictest rung and show a visible note ("base not recognised"). The picker still works, as the milestone requires.
- Waystone prefixes (Blighted, Ravaged) and ` (Tier N)` suffix are stripped (see sample).
- Uncut gems: strip ` (Level N)` to get the base.
- Rarity `Gem` names: the name is the base.

### Dependencies on existing code

| Existing piece | Used for |
|----------------|----------|
| `src/overlay/classes.rs` (`ClassCatalog`, borrowed from `config.json`) | The class-group rung and the group membership test |
| `src/overlay/conditions.rs`, `src/filter/keywords.rs` | The condition cards and keyword table (all of `ItemLevel`, `Quality`, `Sockets`, `UnidentifiedItemTier`, `WaystoneTier`, `StackSize`, `Corrupted`, `GemLevel`, `Identified` exist) |
| Simple Defences card and `# ff:group` writer (`src/filter/group.rs`, `rule_list.rs`) | The defence chip's output, multi-block written correctly |
| `src/overlay/chat.rs` (clipboard paste / restore) | The Ctrl+C send and clipboard read-and-restore; the same foreground-game check |
| `src/overlay/hotkey.rs`, `chord.rs` (`RESERVED`) | The second hotkey: same reserved / in-use checks. Note `Ctrl+Shift+F` is not reserved today |
| `src/overlay/apply_all.rs`, `rules.rs` | Confirm = the normal Apply; the picked rule inserted as the first block (same insert as `+ Add rule`); Cancel removes only that rule |
| `styles.json` + `src/styled.rs` | The style picker and `# ff:style` tagging |
| `mapping.json` (`classOverrides`) and the `ff-art` atlas index | Class corrections and the known base list for magic-name recovery |
| `src/overlay/screenshot.rs` | Add `--screenshot ... --picker` states for tests |

### Data-driven design (the author's requirement)

Define each picker entry as one data row: `{id, label, source (line prefix or computed), ladder: [state...], keyword, applies_to (class set or predicate id), hidden_when_absent}`. A TOML or JSON file embedded with `include_str!` (the same model as `styles-default.json`) holds the table, with parser extractors as a small closed set of named functions (`item_level`, `quality`, `socket_count`, `tier_from_base_line`, ...). Adding an entry after the POC is then a data edit plus, at most, one extractor. A ladder state is `{op, value_template}` or `class_group` / `off`, so the same code cycles every chip.

## Feature dependencies

```
Hotkey + Ctrl+C capture -> Item text parser -> Property ladders (data table)
Item text parser -> Base recovery (needs known base list: atlas index / mapping.json)
Property ladders -> Picker window chips -> Rule builder (conditions + Simple Defences groups) -> pending rule at top of RULES
Rule builder + style picker -> Confirm (normal Apply + in-game reload) / Cancel (remove picked rule only)
ff-art atlas -> Picker icon + known base list (fallback icon when absent)
Fixture capture (author) -> parser tests, class alias table
```

## MVP recommendation

Prioritize:
1. Hotkey, Ctrl+C capture with clipboard restore, and the parser for the name plate, rarity, ilvl, quality, sockets, defences, `Corrupted`, `Unidentified (Tier N)`, waystone tier, stack size (covers all table stakes).
2. Base ladder (BaseType → Class → group → off) with magic-name recovery and the alias table.
3. Data-driven chip table and rule builder reusing the Simple Defences card.
4. Picker window, live pending rule on RULES, Confirm / Cancel.
5. Icon atlas with fallback icon (last, because the picker works without art).

Defer: Mirrored chip, gem level (until `GemLevel` is verified in PoE2), sticky strictness memory, non-English text, mod matching, any price lookup.

## Open questions for the author

- Default style for a new picked rule (recommend `unchanged` so Confirm is non-destructive).
- Whether the picker should inject `Class == "<class>"` automatically whenever the Defences chip is on (recommend yes, with the base chip then never going below Class while Defences is on).
- Exact class strings for runes / soul cores, flasks, jewels, relics, quest items (fixture capture).

## Sources

- Exiled Exchange 2 parser: https://github.com/Kvan7/Exiled-Exchange-2/blob/dev/renderer/src/parser/Parser.ts (HIGH: header, rarity, Unidentified, Stack Size, Sockets, Quality, Corrupted, language detector)
- EE2 parser test fixtures: https://github.com/Kvan7/Exiled-Exchange-2/blob/dev/renderer/specs/Parser/items.ts (HIGH: the verified samples above)
- EE2 client strings: https://github.com/Kvan7/Exiled-Exchange-2/blob/dev/renderer/public/data/en/client_strings.js (HIGH: line prefixes, `UNIDENTIFIED` regex)
- EE2 magic base recovery: https://github.com/Kvan7/Exiled-Exchange-2/blob/dev/renderer/src/parser/magic-name.ts (HIGH)
- This repo: `CLAUDE.md`, `config.json`, `mapping.json`, `src/overlay/classes.rs`, `src/filter/keywords.rs`, and the `.filter` files for the filter Class strings (HIGH)
- poe2wiki.net / poe2db.tw were searched, but no copied currency / jewel / flask / quest sample text was found there (LOW coverage; samples for those are reconstructed)
- Interaction patterns from FilterBlade, Awakened PoE Trade and the PoE1 Filtration: from general knowledge, not re-verified today (LOW to MEDIUM)

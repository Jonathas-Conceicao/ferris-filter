# Phase 52: Item Parser and Picker Core - Research

**Researched:** 2026-12-06
**Domain:** Pure Rust (lib crate): item-text parser, data-driven chip table, headless pick session over `overlay::rules::WorkingFilter`
**Confidence:** HIGH for the rule-model integration (read from code and confirmed by throwaway probe tests, since deleted); MEDIUM for item-text shape (verified EE2 samples are advanced-copy; plain Ctrl+C is unverified); LOW for in-game class strings of runes / soul cores / waystone BaseType.

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

**Parser**
- English only; text that is not PoE2 item text (no `Item Class:` / `Rarity:` header) or looks localised is refused with a reason string.
- Tolerant: unknown lines skipped, CRLF handled, `(augmented)` / `(unmet)` / `(rune)` style suffixes stripped, `{ ... }` advanced-description lines skipped.
- Base recovery per research: identified rare / unique -> second name line; magic -> longest known base inside the name (dictionary behind a trait; Phase 52 ships a dictionary from `mapping.json` plus the known base lists in the repo, and Phase 54's pack index plugs in later); `Superior ` stripped; waystones -> `Waystone` (tier read from the base / tier line); uncut gems KEEP `(Level N)` in the BaseType (this repo's v0.3 finding); unknown base -> the class only.
- Sockets: rune sockets only (gem `G` sockets do not count).
- Class alias table as data (item-text class -> filter `Class`), e.g. runes / soul cores.

**Entry table**
- One Rust table in `picker/entries.rs` (module path at the planner's discretion under `src/overlay/picker/` or `src/picker/` if it must stay UI-free): one row per entry = id, label, applies-when, ladder of stages. Adding or removing an entry is a one-row edit. Not a runtime JSON.
- Ladders (strict -> loose -> off), skipping stages that produce the same condition as the previous one:
  - **Base**: `BaseType == "<base>"` -> `Class == "<class>"` -> the overlay class picker's group (`overlay::classes::ClassCatalog::groups()`, the groups RULES shows; NOT config.json's documentation-only `classGroups`) -> off.
  - **Item level**: `>= ilvl` -> `>= ilvl rounded down to a multiple of 5` -> off. Hidden for currency, waystones and uniques.
  - **Quality**, **Sockets**: `>= n` -> `>= 1` -> off (only when present).
  - **Stack size**: `>= n` -> off (stackables).
  - **Unidentified tier**, **Waystone tier**: `== N` -> `>= N` -> off.
  - **Corrupted**: only on corrupted items; `Corrupted True` -> off.
  - **Defences**: the item's Simple Defences type (Full AR / Full EV / Full ES / AR/EV / AR/ES / EV/ES / AR/EV/ES, from the base's defence facts when known, else from non-augmented text values) -> off, written through the existing Simple Defences group writer.
- **Rarity is NOT a ladder** (author): two pickers, an operator (`==`, `>=`, `<=`, and off) and a rarity value (Normal / Magic / Rare / Unique), defaulting to `==` and the item's own rarity. Absent for currency, gems and quest items. A combination that matches every rarity (`>= Normal`, `<= Unique`) is written as no Rarity line (or offered as equivalent to off), never as a tautology line.
- **Defences need a class**: while Defences is on, the Base chip skips its "off" stage (the rule keeps at least a class / group condition).
- Chip interaction model (UI in Phase 55, the model here): `advance()` = one stage looser (left-click), `retreat()` = one stage stricter (right-click); wraps from off back to strictest.
- Every chip starts at its strictest stage. Default style `unchanged`. Name `Picked: <base>` (base as shown; class when the base is unknown), user-editable; an edited name survives chip changes.
- A rule with no conditions is reported as not confirmable (reason string), never written as such.

**Session against the rule model**
- Built through the existing row-action path (AddRule at the top, SetName, AddLine, SetDefenceSelection, ApplyStyle, Delete), not a parallel writer. Each change rewrites the rule in one batch; the session tracks the rule by its block id (from the action outcome), never by row index or name. If the id no longer resolves (Revert, Reload, filter switch, row deleted), the session ends without deleting anything.
- Cancel deletes the whole picked rule (all blocks of a `# ff:group` run). Tests: Cancel restores the document bytes exactly (incl. a multi-block Simple Defences pick, and with other pending edits present), and the unapplied indicator clears when the pick was the only change.
- Every stage of every fixture passes the grammar gate (test).

### Claude's Discretion
- Module boundaries, type names, whether the dictionary trait lives in the parser or the model.

### Deferred Ideas (OUT OF SCOPE)
- Mods, GemLevel, Identified chip, defence-union stage, remembering stages between picks.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| PARSE-01 | Parse class, rarity, name, base, ilvl, quality, rune sockets, defences, unidentified (+tier), waystone tier, stack, corrupted; skip unknown; CRLF / suffixes; refuse non-English | "Item-text format" and "Parser design"; corpus is data-driven (36 samples, 4 negatives) |
| PARSE-02 | Base recovery for every rarity (second line, longest known base in magic name, `Superior `, waystone, uncut gem `(Level N)`, class fallback) | "Parser design" step 5; `BaseDictionary` trait; seed-dictionary gap (Open Question 1) |
| PARSE-03 | Item class -> filter `Class` via data alias table | "Class alias table" (alias, then dictionary class, then verbatim) |
| CHIP-01 | One data table, one row per entry | "Entry table shape" (`picker/entries.rs`) |
| CHIP-02 | Base chip: `BaseType ==` -> `Class ==` -> group -> off | `ClassCatalog::groups()` mapping; Defences-needs-class rule |
| CHIP-03 | Rarity chip cycles `== R` -> `>= R` -> `<= R` -> off | **Conflict:** REQUIREMENTS CHIP-03 / ROADMAP say a ladder; 52-CONTEXT (governs) says two pickers (operator + value). Plan per CONTEXT; model exposes `rarity_op`, `rarity_value`, `rarity_line()` with tautology -> no line. Requirement text should be updated by the orchestrator. |
| CHIP-04 | Numeric ladders (ilvl, quality, sockets, stack, unid tier, waystone tier), only when present | Ladder builders with dedupe; rounding edge cases |
| CHIP-05 | Corrupted chip; Defences chip via Simple Defences group writer | `RowAction::SetDefenceSelection`; single chip = one block (probe), multi-block via mask |
| CHIP-06 | Strictest start; style picker last, default `unchanged`; name `Picked: <base>` editable | `PickerState` defaults; `ApplyStyle` / `SetName` order verified |
</phase_requirements>

## Summary

Phase 52 is pure library code with a clean seam: the whole pick rule can be built, rewritten and cancelled headlessly through `WorkingFilter::apply_action` (no egui), exactly as the in-module tests and `tests/overlay_rules.rs` already do. `AddRule` returns the new `BlockId` in `ActionOutcome.focus` (`src/overlay/rules.rs:1759-1764`), `AddLine` accepts every condition the ladders need (verified by probe), `SetDefenceSelection` writes the Simple Defences blocks / `# ff:group` run, `ApplyStyle("unchanged")` writes `# ff:style builtin:unchanged unchanged`, and `Delete(leader)` removes a whole group run. The unapplied indicator is `WorkingFilter::is_dirty()` (serialize != last applied text, `rules.rs:952`), and the app reads exactly that (`app.rs:2110`), so a byte-exact Cancel clears it for free.

Three findings need planning attention. (1) **`Delete` after `AddRule` is not always byte-exact**: with `Import "x.filter"` (a non-comment, non-blank line) directly above the first block, `insert_rule_at_top` adds a separator blank line (`src/filter/structure.rs:245-247`) that `remove_block` does not remove. Every other probed shape (empty file, CRLF, no final newline, free header + blank, attached comment, section banner first, `# ff:name` above first block, a group pick, a 511-rule FilterBlade fixture) was exact. (2) **`BlockId`s restart at 0 on every re-parse** (`filter/mod.rs:49-55`, `revert_rules` / `on_applied` re-parse), so "the id no longer resolves" is an unsafe test alone: after Revert a new rule can reuse the old id. The session must also compare content. (3) **There is no equipment base list anywhere in the repo** (only 205 priced currency-like bases in `prices-fallback.json`, classes from `mapping.json`), and no per-base defence facts. Magic-name recovery and base-derived defences therefore depend on a dictionary that Phase 54's index will supply; Phase 52 must ship the trait, a small seed implementation and test data, and degrade to class-only.

**Primary recommendation:** Put everything in a new UI-free `src/picker/` module (one `pub mod picker;` line in `src/lib.rs`, no edit to `overlay/app.rs`), drive the rule model only through `RowAction`s with a Delete + AddRule full rewrite per change, verify the session by id AND content, validate each stage's lines on a scratch `filter::parse` document before touching the real model, and make parser tests data-driven from the corpus sidecars.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Item-text parsing, base recovery | Library core (`src/picker/parse.rs`) | Dictionary (trait) | Pure string logic, no IO |
| Entry table + ladders + chip state | Library core (`entries.rs`, `state.rs`) | `ClassCatalog` (input) | Phase 55 only draws it |
| Rule lines from chip state | Library core (`state.rs::rule_spec`) | grammar gate | Output is condition strings + defence mask + style + name |
| Session lifecycle (insert / rewrite / cancel) | Library core (`session.rs`) | `overlay::rules::WorkingFilter` | Must use the existing row-action path |
| Dirty indicator | `WorkingFilter::is_dirty` (existing) | App | Already derived from text; no new state |
| Base facts for icons / defences | Phase 54 index (later) | Seed dictionary (now) | Trait lets it plug in |

## Standard Stack

No new crates (milestone decision "no new dependencies" holds; there is no `regex` crate, parse by hand).

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| std only | - | Parser, ladders, session | Pure string / state logic |
| `serde_json` (existing) | 1 | Tests read sidecars; optional seed JSON | Already a dependency and used by `tests/item_corpus.rs` |
| `crate::overlay::rules` (existing) | - | `WorkingFilter`, `RowAction`, `LineKind`, `ActionOutcome` | The mandated row-action path |
| `crate::overlay::classes::ClassCatalog` (existing) | - | Class -> group | The groups RULES shows |
| `crate::filter::{parse, group}` and `dynamic::blocking_errors` (existing) | - | Grammar gate, defence combos | The Apply gate itself |

**Package Legitimacy Audit:** none required, no external packages are installed by this phase. (slopcheck not run: nothing to check.)

**Version verification:** `cargo 1.100.0-nightly (2026-09-02)`, `edition = "2024"`, `rust-toolchain.toml` = floating nightly [VERIFIED: local]. First build of the test target in a fresh `CARGO_TARGET_DIR` took ~3 minutes; incremental ~10 s.

## Architecture Patterns

### Module placement (recommendation)

Use **`src/picker/`** (lib, UI-free), not `src/overlay/picker/`.
- `src/lib.rs` has `pub mod overlay;` at line 21; add one line `pub mod picker;` (lib.rs is the only shared edit). `overlay/mod.rs` is hot for Phase 53 (hotkey) and Phase 54; avoid it.
- `picker` may `use crate::overlay::{rules, classes}` (both are free of egui types; `rules.rs` header says "no GUI types, no file IO"). Phase 55 draws the view under `src/overlay/` and imports `crate::picker`.
- The milestone ARCHITECTURE.md sketches `src/overlay/picker/{mod,entries,model,view,atlas}.rs` (lines 135-139); CONTEXT leaves this to the planner. Parallel worktrees 53 / 54 favour the separate top-level module.

```
src/picker/
  mod.rs          pub mod + re-exports
  item.rs         Item, ItemRarity, DefenceKind (mask newtype), ParseError, BaseRecovery
  parse.rs        parse_item(text, &dyn BaseDictionary) -> Result<Item, ParseError>
  dictionary.rs   BaseDictionary trait, BaseInfo, SeedDictionary, ChainDictionary
  aliases.rs      CLASS_ALIASES data table + resolve_class()
  entries.rs      the table (one row per entry)
  state.rs        PickerState (stage index per entry, rarity op/value, style, name), advance/retreat, rule_spec()
  session.rs      PickSession against WorkingFilter
tests/picker_corpus.rs    data-driven parser tests over tests/fixtures/item-text
tests/picker_session.rs   session tests over WorkingFilter (+ filterblade fixture)
```

### System flow

```
clipboard text (Phase 53) --> parse_item(text, dict) --> Item | ParseError(reason)
Item + ClassCatalog + entries table --> PickerState (all chips strictest, style unchanged, name "Picked: <base>")
PickerState --> rule_spec(): { name, condition_lines: Vec<String>, defence_mask: Option<u8>, style }  (pure)
rule_spec --> validate lines on scratch Document (filter::parse + dynamic::blocking_errors)  -- refuse before touching the model
PickSession::start / sync(wf) --> [Delete(old)] AddRule -> AddLine* -> SetName -> ApplyStyle -> SetDefenceSelection
PickSession::cancel(wf) --> Delete(leader) --> text == before (byte-exact), is_dirty() back to prior value
```

### Row-action path (answers Q1) [VERIFIED: code + probe]

- `RowAction` enum: `src/overlay/rules.rs:113-173`; `action_target` `:176`; `ActionOutcome { changed, status, focus, line, section }` `:230-238`.
- `WorkingFilter::apply_action` `:1558` = `dispatch` `:1566` + one `rebuild()` per changed action. Group-aware: an action aimed at a group leader acts on all members and `group::resync`s the copies; an action aimed at a follower is refused (`:1567-1571`).
- `AddRule` `:1759`: `doc.insert_rule_at_top(["Show"])`, returns `focus = Some(BlockId)`. Inserts above the first block's leading comments, outside every section and above a leading banner (`structure.rs:274-298`). This **is** the stable id; no addition needed to read it.
- `AddLine { id, kind: LineKind::Condition, text }` `:1912`: text is bare (`BaseType == "Soldier Cuirass"`), inserted after the last condition line; indentation follows the document (two spaces in the probe). Refuses an action keyword in a Condition add and (via `style_lock`) any action line on a styled rule. All ladder lines were accepted: `BaseType ==`, `Class ==`, `ItemLevel >=`, `Rarity == Rare`, `Sockets >=`, `Quality >=`, `Corrupted True`, `WaystoneTier ==`, `StackSize >=`, `UnidentifiedItemTier ==`.
- `SetName(id, s)` `:1847`: trimmed; empty removes the `# ff:name` line.
- `ApplyStyle(id, "unchanged")` `:1802`: needs the style set loaded (`WorkingFilter::set_styles`), else refused with `styles_unavailable_message`; writes `# ff:style builtin:unchanged unchanged` and rewrites actions via `styled::rewrite_block`; a `hidden` style flips the keyword to `Hide`.
- `SetDefenceSelection { id, mask }` `:1726` -> `group::set_selection` (`filter/group.rs:640`): leader keeps its id; n = 1 block for any single combo (probe: each of the seven single-bit masks gave exactly one block: Full AR = `BaseEvasion 0` + `BaseEnergyShield 0`; AR/EV = `BaseArmour > 0`, `BaseEvasion > 0`, `BaseEnergyShield 0`; AR/EV/ES = three `> 0` lines); a multi-bit mask gives n > 1 blocks with `# ff:group <random id> k/n` (probe mask `0b101` -> two blocks, `rows().len()` counted the group once). Group ids are random (`fresh_gid`, `group.rs:262`): never assert group-id bytes, assert structure (regex-free: `# ff:group ` prefix + `1/2`, `2/2`).
- Combo bit order = `group::COMBOS` (`group.rs:~50`): bit0 Full AR, 1 Full EV, 2 Full ES, 3 AR/EV, 4 AR/ES, 5 EV/ES, 6 AR/EV/ES; `ALL_COMBOS = 0x7F`.
- `Delete(leader)` removes the whole group (probe: exact bytes, rows 1 after).
- Order verified end-to-end in the probe: AddRule, AddLine x N, SetName, ApplyStyle, SetDefenceSelection (selection last so the group copies are made once; later AddLine on a group still works via `resync`).
- Cost: 10 actions on the 511-rule FilterBlade fixture took ~410 ms in a **debug** build (~40 ms per action; `rebuild` is O(rules)); Delete ~47 ms. Acceptable per chip click in release; keep the rewrite to one Delete + ~8-14 actions and do not call it per frame.
- Headless: yes. `WorkingFilter::from_text(text)`, `set_styles(Ok(loader::load_styles_str(defaults::STYLES_DEFAULT.text, "styles-default.json")?))`, then `apply_action`. Both items are `pub` from the lib (`ferrisfilter::overlay::rules`, `ferrisfilter::defaults`, `ferrisfilter::loader`), so integration tests under `tests/` can do it (as `tests/overlay_rules.rs` does).

### Session design

```rust
pub struct PickSession { id: BlockId, fingerprint: Fingerprint, before_text: String, ... }
impl PickSession {
    pub fn start(wf: &mut WorkingFilter, spec: &RuleSpec) -> Result<Self, String>;
    pub fn sync(&mut self, wf: &mut WorkingFilter, spec: &RuleSpec) -> Result<(), String>; // Delete + rebuild
    pub fn is_live(&self, wf: &WorkingFilter) -> bool;   // id resolves AND fingerprint matches
    pub fn cancel(self, wf: &mut WorkingFilter) -> CancelOutcome; // Ended | Deleted
}
```
- **Rewrite strategy: Delete(old leader) + AddRule + lines**, updating `id` from the new `focus` each time. Deterministic output regardless of change history; no per-line diffing. Phase 55 must re-expand the row by `session.id()` after each sync (id changes per rewrite; note this in the plan's interface section). In-place alternative (one new `WorkingFilter` method using `Document::splice_body`, `lineedit.rs:196`, public) keeps the id but edits shared `rules.rs`; recommended only if the id churn is felt in Phase 55.
- **Pre-validate before mutating** (there is no transactional batch API and a mid-sequence refusal cannot be rolled back except by Delete): render `Show\n  <line>...\n` + defence lines, `filter::parse` it, and require no `Severity::Error` from `dynamic::blocking_errors`. Refuse (return `Err(reason)`) before any action runs. This is also the "every stage passes the grammar gate" test hook.
- **Identity check** (id alone is unsafe, see Pitfalls): `Fingerprint` = (`row.name`, `row.group_size`, `body_view(id)` entry texts, `row.simple_mask`) captured after each successful write; `is_live` requires `wf.row(id)` and equal fingerprint. All are public API (`rules.rs:1259`, `:1455`, `RuleRow` fields `:310-358`).
- **Cancel**: if `!is_live` -> `Ended` (delete nothing). Else `apply_action(Delete(id))`. Compare `wf.text()` to `before_text` only in tests; production returns `Deleted`.
- Revert / Reload / filter switch are caught by `is_live` (Revert re-parses; Reload and filter switch replace the `WorkingFilter`, so the session sees a different object: Phase 55 must call `is_live` on the current one each frame).

### Entry table shape (CHIP-01)

```rust
pub struct Entry {
    pub id: EntryId,                       // enum or &'static str
    pub label: &'static str,
    pub applies: fn(&Item, &Ctx) -> bool,  // only chips the item supports
    pub ladder: fn(&Item, &Ctx) -> Vec<Stage>, // strict -> loose -> off, deduped
}
pub enum Stage { Off, Lines { label: String, lines: Vec<String> }, Defences { label: &'static str, mask: u8 } }
pub struct Ctx<'a> { classes: &'a ClassCatalog, dict: &'a dyn BaseDictionary }
pub const ENTRIES: &[Entry] = &[ /* Base, ItemLevel, Quality, Sockets, StackSize, UnidentifiedTier, WaystoneTier, Corrupted, Defences */ ];
```
- `fn` pointers (not closures capturing state) keep the table `const`, one row per entry, matching PITFALLS #21. Rarity is **not** a table ladder row; it is `PickerState.rarity: Option<(RarityOp, ItemRarity)>` with `rarity_line() -> Option<String>` returning `None` for `>= Normal` / `<= Unique` / off.
- Dedupe: after building a ladder, drop any stage whose `lines` equal the previous kept stage; Off always last. Edge cases: ilvl < 5 rounds to 0 (`>= 0` is a tautology: drop it); ilvl already a multiple of 5 collapses stage 2; Quality / Sockets of 1 collapse; Class stage equal to nothing when class unknown is skipped; group stage skipped when the class is in no `ClassCatalog` group or the group equals the single class (not possible in config.json, still guard).
- `PickerState`: `stage: Vec<usize>` per applicable entry, `advance(entry)` = +1 mod len (wraps Off -> strictest), `retreat(entry)` = -1 mod len; Base chip with Defences on has no Off stage (skip it in `advance`/`retreat`, and when Defences is switched on while Base is at Off, move Base to its loosest non-off stage).
- `rule_spec()` returns `RuleSpec { name, condition_lines, defence_mask: Option<u8>, style, confirmable: Result<(), String> }`; confirmable fails with a reason when `condition_lines` is empty and `defence_mask` is `None` (Defences alone is not a condition set: the Class requirement already forces a class line, but check anyway).
- Line order (stable, aids tests): Base/Class line, Rarity, ItemLevel, Quality, Sockets, StackSize, UnidentifiedItemTier, WaystoneTier, Corrupted, then defence selection last.
- Unique default: rarity `== Unique` (item's own rarity) is strictest; summary text is Phase 55's job but expose `RuleSpec::summary()` (plain English, one line) cheaply, since PITFALLS #9 requires the consequence be visible.

### Class -> group (answers Q3) [VERIFIED: src/overlay/classes.rs]

- `ClassCatalog::groups() -> &[(&'static str, Vec<String>)]` (`classes.rs:31`): labels `WEAPONS`, `ARMOUR`, `JEWELLERY` (includes `Jewels`), `FLASKS & CHARMS`; members from `config.json` (`weaponClasses` 12 names, `armourClasses` 6, `jewelleryClasses` 4, `flaskCharmClasses`: `Life Flasks`, `Mana Flasks`, `Charms`). `contains(class)` exists; no class->group method: add a local helper `group_of(&ClassCatalog, class) -> Option<&(&str, Vec<String>)>` in `picker` (find the group whose list holds the class); do not edit `classes.rs`.
- Group condition line: `Class == "A" "B" "C"` (all members, config order, double-quoted, `==` as the single-class stage). `AddLine` accepted `Class == "Body Armours"`; multi-value quoting is the same codec as `grammar::encode` (`grammar.rs:577`, `quote` `:490`).
- Constructing a catalogue in tests: `ClassCatalog::from_config(&loader::load_config(config.json path, tests/fixtures/seed-styles.json path)?)` exactly as `classes.rs` tests do; in production Phase 55 passes the app's catalogue (`app.rs:460 load_classes_at`).
- Classes outside any group (Stackable Currency, Tablet, Waystones, Skill Gems ...) simply have no group stage.

### Base dictionary (answers Q4)

Sources actually in the repo [VERIFIED: grep + python over the files]:
| Source | Content | Use |
|--------|---------|-----|
| `mapping.json` | 12 `overviewTypes` with filter `class` (`Stackable Currency`, `Augment` for Runes / Soul Cores / Abyssal Eyes / Idols, `Omen`, `Map Fragments`), `gemFilters` classes (`Uncut Skill/Spirit/Support Gems`, `Support Gems`), `classOverrides` (Vaal Siphoner -> `Incubators`) | class of priced bases; class alias evidence |
| `prices-fallback.json` | 205 priced bases (`baseType`, `class`, `category`): currency, omens, runes / soul cores / idols (`Augment`), keys | seed dictionary (name -> class); embedded as `defaults::PRICES_FALLBACK` |
| `tests/fixtures/seed-prices.json` | 358 items, same shape | not needed |
| `config.json` rules | **no** `baseType` lists at all (0 found); only class lists | none |
| equipment bases / defence facts | **absent everywhere** | gap |

External data confirmed [VERIFIED: downloaded 2026-12-06, 3.1 MB, 5496 entries]: `https://repoe-fork.github.io/poe2/base_items.min.json` has per base `name`, `item_class` (internal, e.g. `Body Armour`), `properties.armour/evasion/energy_shield` and `release_state`; it matches the corpus on defence *type sets* (Soldier Cuirass AR, Divine Crown AR/ES, Polished Targe AR/EV, Dunerunner Sandals ES, Crystal Focus ES). ~1717 released equipment bases would trim to ~85 KB. Its licence is `NOASSERTION` and the values are from a newer patch than the EE2 fixtures (Polished Targe armour 94 vs 71 in the sample), so only the *types* are trustworthy. **Do not commit it without the author's say** (Open Question 1); Phase 54's index (class, defence bits from the author's own install) is the intended production source.

Proposed trait (the Phase 54 index implements only `lookup`):
```rust
pub struct BaseInfo { pub name: String, pub class: Option<String> /* filter Class */, pub defences: Option<DefenceBits> }
pub trait BaseDictionary {
    fn lookup(&self, name: &str) -> Option<BaseInfo>;
    /// Longest base whose name occurs in `text` at word boundaries (default impl: try every word n-gram, longest first, via lookup).
    fn longest_base_in(&self, text: &str) -> Option<BaseMatch /* BaseInfo + byte range */> { /* default */ }
}
pub struct SeedDictionary { /* fallback prices + mapping classes + small equipment seed */ }
pub struct ChainDictionary(pub Vec<Box<dyn BaseDictionary>>); // first hit wins; Phase 55 chains [icon index, seed]
```
- `DefenceBits { ar: bool, ev: bool, es: bool }` -> `mask()` bit via `COMBOS` (`None` for a no-defence base).
- Keep the trait object-safe and `Send + Sync`-free (Phase 55 decides). The Phase 54 adapter (`impl BaseDictionary for IconIndex`) must be written in Phase 55 (or by whoever merges last), not in 54, because 54 cannot depend on a trait that is not merged yet (parallel worktrees).
- Class precedence for the filter `Class`: alias table hit -> `BaseInfo.class` from the dictionary (covers priced runes, soul cores) -> item-text class verbatim -> none.
- Magic-name recovery without a dictionary hit: `class-only` (decision already allows it). Unidentified magic items show the base alone (`Sapphire Ring`, sidecar `unidentified-base`): when `Unidentified` is present use the single name line as the base without the dictionary.

### Class alias table (PARSE-03)

Data, e.g. `pub const CLASS_ALIASES: &[(&str, &str)]`. Identity for everything not listed. Known facts: the generator's runes / soul cores / idols class is `Augment` [CITED: mapping.json]; the corpus' `Socketables` (runes, soul cores) is `[ASSUMED]` (the sample README says "class string unverified"). Recommended seed: `("Socketables", "Augment")` flagged `[ASSUMED]`, resolved *after* a dictionary class hit (a priced base such as `Iron Rune` already gives `Augment`), and a test that every alias target is a class string used in `mapping.json` or `config.json` so a typo cannot ship. `Tablet`, `Relics`, `Waystones`, `Skill Gems`, `Uncut ... Gems` pass through unchanged (unverified in game).

## Item-text format (answers Q5, Q7) [VERIFIED: corpus files read]

Corpus: `tests/fixtures/item-text/` has 36 `.txt` (byte-exact CRLF, `.gitattributes` `-text`) + 36 `.expected.json`; 21 verified (EE2, advanced-copy style), 8 category reconstructions, 3 plain reconstructions (`*-plain`), 4 negatives. `tests/item_corpus.rs` only checks well-formedness (no parser).

Sidecar keys (all always present, `null` = absent): `provenance`, `source`, `flavour`, `item_class`, `rarity` (`Normal|Magic|Rare|Unique|Currency|Gem`), `name`, `base_line`, `base_type`, `base_recovery` (`second-line|single-line|magic-name|unidentified-base|waystone|uncut-gem|gem-name|class-only`), `item_level`, `quality`, `rune_sockets`, `stack_size`, `unidentified`, `unidentified_tier`, `waystone_tier`, `corrupted`, `gem_level`, `defences` (`Full AR|...|AR/EV/ES|null`), `refused` (lowercase substring of the refusal reason; negatives only: `empty`, `localised`, `not poe2 item text`, `truncated`).

Format facts:
- Sections separated by a line `--------`; first section = header. Header: optional `Item Class: X` (**absent on the meta gem**: `Rarity: Gem` first), `Rarity: X`, then name lines.
- Name lines: Normal / Magic / Currency / Gem / unidentified = one line; identified Rare / Unique = name + base. Normal quality items are `Superior <base>` (strip, `normal-helmet-superior`). Waystone base line is `Waystone (Tier 16)`; uncut gem name is `Uncut Skill Gem (Level 19)` (keep whole).
- Property lines (anchor each to `^Key: <digit or +digit>`): `Quality: +20% (augmented)`, `Item Level: 80`, `Stack Size: 1/10` (current/max; thousands separators appear elsewhere, e.g. `1,043`), `Level: 5` (gem; distinct from `Requires: Level N`), `Sockets: S S S` (count only `S`; `G G G G` on the meta gem counts 0; no line = 0), bare lines `Corrupted`, `Unidentified`, `Unidentified (Tier 4)`, `Fractured Item`; tolerated noise: `Requires: ...`, `Note: ~b/o ...`, `Currently has ...`, `(implicit)/(rune)/(enchant)/(desecrated)/(augmented)/(unmet)` suffixes, `{ ... }` lines.
- Defence property lines: `Armour: N`, `Evasion Rating: N`, `Energy Shield: N` (numbers may carry `(augmented)`). **Pitfall:** `rune-iron.txt` ends with the mod line `Armour: +10 to Armour`; anchor on `^(Armour|Evasion Rating|Energy Shield): \d` (a `+` after the colon is a mod) and only consider the property section(s) of non-Currency, non-Gem items.
- Sidecar `rune_sockets` is `0` for equipment without a `Sockets:` line and `null` for items that cannot have sockets (tablet, waystone, currency). Model it as `u8` (0 when no line) and compare `expected.unwrap_or(0)`.
- `U+200B` (zero-width space; gems) and a UTF-8 BOM must be stripped before parsing; CRLF and LF both accepted.
- Localisation: first lines of the localised negative are `Objektklasse: Helme` / `Seltenheit: Selten`. Rule: if the first non-empty line is not `Item Class: ` / `Rarity: ` but the first two lines both look like `Key: Value`, refuse as `localised`; no colon-pair shape -> `not poe2 item text`; `Item Class` + `Rarity` with no name line -> `truncated`; blank -> `empty`; cap input (e.g. 64 KB) -> refuse `too long`.

Defences from text vs CONTEXT: CONTEXT says "else from non-augmented text values". The corpus sidecars contradict that: `normal-helmet-superior` (AR/ES) and `rare-body-armour-sockets` (Full AR) have **only** `(augmented)` defence lines, and `normal-shield` / `unique-focus` expect types from lines too. Quality alone marks base values `(augmented)`. So a text fallback must use **line presence regardless of suffix**; the sidecar tests pass either through the dictionary (seed the corpus bases) or presence. Record `defences_source: Base | Text` on `Item` so Phase 55 can soften the Defences chip for text-derived types (a local flat defence mod can add a type the base lacks, PITFALLS #8). See Open Question 2.

### Parser design (algorithm)

1. Normalise: strip BOM and U+200B, `\r\n` -> `\n`, split on lines equal to `--------`; reject empty / oversize.
2. Header detection and refusal reasons as above (return `ParseError { kind, reason: String }`; Phase 53 shows the reason).
3. Parse header: class (optional), rarity (map `Currency` and `Gem` to non-filter rarities, keep `Normal/Magic/Rare/Unique` expressible), name lines.
4. Scan remaining sections once; match anchored property patterns by hand (`strip_prefix` + leading-integer parser that ignores trailing annotations); whole-line match for flags.
5. Base recovery by case: gem rarity -> name; uncut gem (class starts `Uncut`) -> name verbatim; waystone class -> `"Waystone"` with tier from `(Tier N)` in a name line (property line `Waystone Tier:` fallback `[ASSUMED]`); Rare / Unique with two name lines -> second line (strip `Superior ` only for Normal); unidentified -> the single line; Normal -> name minus `Superior `; Magic -> `dict.longest_base_in(name)`, else class-only; Currency -> name. Reject a base containing `"` or control characters (turn it into class-only with a note) and cap length.
6. Return `Item` with `Option` fields plus `unrecognised` count; never fail on unknown lines.

Data-driven corpus test: iterate `*.txt`, read sidecar, `parse_item(text, &test_dict)`; for `refused != null` assert `Err` and `reason.to_lowercase().contains(refused)`; else compare each non-null expected field (`defences` via a mask-to-label helper). `test_dict` = `SeedDictionary` plus a test-only table with the corpus bases (Soldier Cuirass, Divine Crown, Polished Targe, Dunerunner Sandals, Crystal Focus and the magic bases `Temple Maul`, `Silver Charm`, `Greater Life Flask`, `Sapphire Jewel`). Note the reconstructed `jewel-magic` base `Sapphire Jewel` is invented (real RePoE jewel bases are `Ruby` / `Emerald` / `Sapphire`), do not mirror it into production data.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Writing the rule text | A string builder for `Show ...` blocks | `RowAction::{AddRule, AddLine, SetName, ApplyStyle, SetDefenceSelection, Delete}` | Gate, `# ff:style`, `# ff:name`, groups all behave as for hand-made rules |
| Simple Defences blocks / group ids | Own `BaseArmour 0` lines | `SetDefenceSelection { mask }` + `group::COMBOS` | Minimal cover + `# ff:group` plumbing exists |
| Grammar validation | Own checks | `filter::parse` on a scratch doc + `dynamic::blocking_errors` | It is the Apply gate |
| Quoting values | `format!("\"{}\"")` with unchecked input | Validate no `"` / control chars first, then format; AddLine re-validates (`check_text`) | Item names come from an untrusted clipboard |
| Class groups | Hard-coded class lists or `config.json classGroups` | `ClassCatalog::groups()` | `classGroups` is documentation-only |
| Dirty tracking | A pick-owned dirty flag | `WorkingFilter::is_dirty()` | Already text-derived |
| Regex | New `regex` dependency | `strip_prefix` / `split` helpers | No-new-dependency decision |

## Common Pitfalls

### 1. Delete after AddRule is not byte-exact for some documents
**What goes wrong:** `Import "x.filter"\nShow\n  Class "Rings"\n` -> pick -> Cancel gives `Import "x.filter"\n\nShow...` (an extra blank line), `is_dirty()` stays true. [VERIFIED: probe 2026-12-06.]
**Why:** `insert_rule_at_top` pushes a separator blank when the previous line is non-blank (`structure.rs:245-247`); `remove_block` removes only the block's own span and the blanks after it.
**Avoid:** Wave 0 test enumerating document shapes (empty, CRLF, no final newline, Import above, free header, attached comment, section banner first, economy only, group pick, FilterBlade fixture) asserting exact restore. For the `Import` shape either fix `insert_rule_at_top` (do not add the leading blank when the previous line is non-blank; two lines, but it is a shared lower layer: run the whole `cargo test --locked` and confirm no structure test pins the old blank) or have `PickSession` record the pre-insert text and, on a text mismatch after Delete, report `exact: false`. CONTEXT demands exactness, so recommend the two-line fix with its own test.

### 2. `BlockId` is a per-parse counter, not a stable identity
**What goes wrong:** `revert_rules` / `on_applied` re-parse with ids from 0 (`rules.rs:2039-2048`, `filter/mod.rs:49`). A stale session id can resolve to a different rule after Revert (e.g. a later "+ Add rule" reuses the number), so Cancel would delete a user rule. (The probe's stale id returned `None` only because it was past the end.)
**Avoid:** `is_live` = id resolves **and** fingerprint (name, group_size, body entry texts, simple_mask) matches what the session last wrote. Test: pick, `revert_rules`, add rule, assert `!is_live` and Cancel deletes nothing.

### 3. Defence type derived from text misclassifies; CONTEXT's "non-augmented" rule cannot satisfy the sidecars
See Item-text section. Base facts first (dictionary), text presence second, record the source.

### 4. All chips strictest = overfit, and no-condition rules
Strictest-first writes `ItemLevel >= 80`, `Quality >= 20` ... by design; `RuleSpec::confirmable` must fail with a reason for zero conditions. Unique default rarity `== Unique`. `Rarity >= Normal` / `<= Unique` -> no line (CHIP-03 tautology rule). Currency / Gem / Quest Items (class `Quest Items` has `Rarity: Normal` in the corpus) get no Rarity picker: decide by class + rarity (`Currency`, `Gem`, class `Quest Items`).

### 5. Substring semantics
Use `==` for BaseType and Class (CLAUDE.md: bare `Class "Bows"` matches by substring). Waystone `BaseType == "Waystone"` is `[ASSUMED]` to match in game: RePoE lists bases named `Waystone (Tier N)` [VERIFIED: base_items.min.json], so exact `==` may match nothing; flag for the author's in-game check and keep CONTEXT's decision.

### 6. Per-action rebuild cost and mid-sequence failure
~40 ms per action on 511 rules in debug. Pre-validate, then run the fixed sequence; if an unexpected refusal occurs mid-way, `Delete` the half-built rule and return `Err`.

### 7. Untrusted text into filter lines
Clipboard text can hold quotes, `#`, control characters, enormous input. Refuse bases containing `"` or controls (PITFALLS #30), cap name length for `# ff:name`, rely on `AddLine`'s `check_text` for newlines. A `#` inside quotes is handled by the tokenizer (`disabled.rs` `quoted_hash_respected`), still add a test with an apostrophe (`Kurgal's Gaze`) and an accented name.

### 8. Group-id randomness in tests
`# ff:group <id>` is random per call; compare structure, not bytes. Cancel byte-exactness is unaffected (the group is deleted).

### 9. Styles not loaded
`ApplyStyle` is refused without a style set; `start` must return that status as `Err`. Default style constant `unchanged` is a required built-in.

### 10. Parallel-phase merge conflicts
Phase 53 / 54 run in other worktrees. Keep edits to shared files to: `src/lib.rs` (+1 line), optionally `src/filter/structure.rs` (Pitfall 1 fix). New tests in new files. CLAUDE.md edits (a layout row for `src/picker/`) are deferred to the Release Review / orchestrator merge to avoid three-way conflicts. Do not mention in-milestone bugs outside `.planning/` (CLAUDE.md rule) and do not add CHANGELOG entries.

## Code Examples

Headless session skeleton (verified sequence from the probe):
```rust
// Source: probe test run 2026-12-06 against src/overlay/rules.rs (file deleted afterwards)
let mut wf = WorkingFilter::from_text(&text);
wf.set_styles(Ok(loader::load_styles_str(defaults::STYLES_DEFAULT.text, "styles-default.json")?));
let id = wf.apply_action(RowAction::AddRule).focus.ok_or("add refused")?;
for line in &spec.condition_lines {
    let o = wf.apply_action(RowAction::AddLine { id, kind: LineKind::Condition, text: line.clone() });
    if !o.changed { /* delete half-built rule, return Err(o.status) */ }
}
wf.apply_action(RowAction::SetName(id, spec.name.clone()));
wf.apply_action(RowAction::ApplyStyle(id, "unchanged".into()));
if let Some(mask) = spec.defence_mask { wf.apply_action(RowAction::SetDefenceSelection { id, mask }); }
// ... later
wf.apply_action(RowAction::Delete(id));      // whole group
assert_eq!(wf.text(), before); assert!(!wf.is_dirty());
```
Resulting rule text (probe): `# ff:name Picked: Soldier Cuirass` / `# ff:style builtin:unchanged unchanged` / `Show` / indented condition lines, blank line, next rule.

Rarity line:
```rust
fn rarity_line(op: Option<RarityOp>, r: ItemRarity) -> Option<String> {
    match (op?, r) {
        (RarityOp::Ge, ItemRarity::Normal) | (RarityOp::Le, ItemRarity::Unique) => None, // matches everything
        (op, r) => Some(format!("Rarity {} {}", op.symbol(), r.word())),
    }
}
```

## State of the Art

| Old Approach | Current Approach | Impact |
|--------------|------------------|--------|
| CHIP-03 rarity ladder (REQUIREMENTS / ROADMAP) | Operator picker + value picker (52-CONTEXT, author) | CONTEXT governs; requirement text is stale |
| `src/overlay/picker/` (milestone ARCHITECTURE sketch) | `src/picker/` (recommended here) | Fewer shared-file edits in parallel phases |
| Defences "only from non-augmented text" (PITFALLS #8, CONTEXT) | Presence of defence property lines when no base facts | Sidecars require it |

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Item-text class for runes / soul cores is `Socketables` and the filter class is `Augment` | Alias table | Wrong class stage; alias is data, one-row fix |
| A2 | Plain Ctrl+C text has the same property lines as the advanced samples minus `{ }` lines and ranges | Parser | A property line differs; parser skips unknown lines, so degrade is graceful |
| A3 | `BaseType == "Waystone"` matches waystones in game | Pitfall 5 | Rule matches nothing; author in-game check |
| A4 | Unidentified Unique shows its base only, like rares | Parser step 5 | Base recovery falls back to class-only |
| A5 | `Waystone Tier: N` property line may exist as fallback | Parser | Harmless if absent |
| A6 | Class strings `Tablet`, `Relics`, `Skill Gems` equal the filter class | Alias table | Class stage misses; data fix |
| A7 | Trimmed RePoE-fork data may be committed | Dictionary | Licence `NOASSERTION`; needs author decision |

## Open Questions (RESOLVED)

Resolved by the "Orchestrator Decisions" section at the end of this file.

1. **Where does the equipment base list come from in Phase 52?**
   - Known: no equipment bases or defence facts exist in the repo; Phase 54's index will carry name -> class + defence bits but runs in parallel and lives behind an optional pack; RePoE-fork data exists but has an unclear licence.
   - Recommendation: Phase 52 ships the trait + `SeedDictionary` (priced bases from `prices-fallback.json`/`mapping.json`, plus a small hand-listed equipment seed covering the corpus) and `ChainDictionary`; magic recovery degrades to class-only without a hit. Phase 55 chains the Phase 54 index in. Ask the author whether to commit a trimmed base list now (~85 KB) for pack-independent magic recovery.
2. **Text-derived defences policy.** Recommend presence-based fallback with `defences_source`, and let Phase 55 decide whether a `Text` source starts the Defences chip at Off (the strictest-start rule says on). Needs the author's nod.
3. **Pitfall 1 fix scope.** Fix `insert_rule_at_top` (shared layer) or accept `exact: false` for the `Import`-above shape.
4. **Id churn per rewrite.** Accept (Phase 55 re-expands by `session.id()`), or add an in-place `WorkingFilter` method.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| cargo nightly | build / tests | yes | 1.100.0-nightly (2026-09-02) | - |
| Network / game / OS APIs | none (pure code) | n/a | - | - |

Use `CARGO_TARGET_DIR` outside the repo (e.g. `%TEMP%\ff-target-52`); a first test build is ~3 min.

## Validation Architecture

(`workflow.nyquist_validation` is `false` in `.planning/config.json`; included because the orchestrator asked for it.)

### Test Framework
| Property | Value |
|----------|-------|
| Framework | built-in `cargo test` (+ `serde_json` for sidecars) |
| Config file | none |
| Quick run | `cargo test --locked --lib picker` |
| Corpus | `cargo test --locked --test picker_corpus` |
| Session | `cargo test --locked --test picker_session` |
| Full suite | `cargo test --locked` and `cargo fmt --check` (and `cargo clippy` if CI runs it) |

### Phase Requirements -> Test Map
| Req | Behavior | Test | Command |
|-----|----------|------|---------|
| PARSE-01 | every non-negative sample matches every non-null sidecar field; 4 negatives refused with the expected reason substring | integration, data-driven | `cargo test --locked --test picker_corpus` |
| PARSE-01 | unknown lines, LF vs CRLF, BOM, U+200B, oversize, NUL tolerated or refused | unit | `cargo test --locked --lib picker::parse` |
| PARSE-02 | each `base_recovery` kind recovered; unknown magic base -> class-only; waystone `Waystone`; uncut keeps `(Level N)` | corpus + unit | same |
| PARSE-03 | alias table targets exist in `mapping.json` / `config.json`; identity default | unit | `cargo test --locked --lib picker::aliases` |
| CHIP-01 | table rows applicable per item; adding a row needs no other edit (test iterates `ENTRIES`) | unit | `... picker::entries` |
| CHIP-02..05 | ladder contents and dedupe per entry; `advance` / `retreat` wrap; Defences-on removes Base Off; tautology rarity -> no line | unit | `... picker::state` |
| CHIP-06 | fresh state = strictest stages, `unchanged`, `Picked: <base>`, name survives chip change | unit | same |
| Session | for every corpus item x every stage of every chip (single-chip sweeps + all-strictest + all-loosest): lines pass the grammar gate and `wf.blocking()` is empty, row has no errors | integration | `cargo test --locked --test picker_session` |
| Session | Cancel restores bytes: doc shapes list (Pitfall 1), group pick (mask `0b101`), with a prior pending edit present; `is_dirty()` back to its prior value | integration | same |
| Session | stale-id after Revert / re-add; Reload object swap; row deleted -> `is_live` false, Cancel deletes nothing | integration | same |
| Session | rewrite twice keeps exactly one pick rule; name edit survives; styles missing -> `Err` | integration | same |
| Perf | 511-rule fixture rewrite within a loose budget (like `tests/overlay_rules.rs`) | integration | same |

### Sampling Rate
- Per task commit: `cargo test --locked --lib picker` (+ the touched integration file).
- Per wave / phase gate: `cargo test --locked` and `cargo fmt --check` green.

### Wave 0 Gaps
- [ ] `tests/picker_corpus.rs`, `tests/picker_session.rs` (new files)
- [ ] test-only dictionary seeding the corpus bases
- [ ] Pitfall 1 shape-enumeration test written first (decides whether `structure.rs` needs the two-line fix)
- No new framework; tests never spawn `ff` / `ferrisfilter` and never touch `FERRISFILTER_HOME` / game folders, so `tests/isolation_guard.rs` (spawn scan, `dirs` only in `locations`, no env mutation) stays green; load fixtures with `env!("CARGO_MANIFEST_DIR")` and use `ClassCatalog::from_config(&loader::load_config(...))` with `tests/fixtures/seed-styles.json`.

## Security Domain

### Applicable ASVS Categories
| Category | Applies | Control |
|----------|---------|---------|
| V5 Input Validation | yes | Clipboard text is untrusted: size cap, refuse `"` / control chars in bases and names, anchored parsing, no `unwrap` on slices, pre-validate lines on a scratch doc |
| V2 / V3 / V4 / V6 | no | no auth, sessions, access control or crypto here |

| Threat | STRIDE | Mitigation |
|--------|--------|------------|
| Filter-line injection via item name (`"`, `#`, newline) | Tampering | Reject / sanitise before formatting; `AddLine` `check_text`; grammar gate |
| Oversized / pathological clipboard text | DoS | Input cap, linear scans, bounded n-gram dictionary lookups (<= ~12 words) |
| Wrong-rule deletion via stale id | Tampering | id + fingerprint check (Pitfall 2) |

## Sources

### Primary (HIGH)
- Code read: `src/overlay/rules.rs` (113-238, 310-358, 1258-1260, 1455, 1558-1770, 1802-1860, 1912-1990, 2007-2050), `src/overlay/classes.rs`, `src/overlay/grammar.rs`, `src/filter/{group,structure,lineedit,mod,keywords}.rs`, `src/dynamic.rs:333`, `src/loader.rs`, `src/defaults.rs`, `src/sync/mapping.rs`, `src/lib.rs`, `tests/{item_corpus,isolation_guard,overlay_rules}.rs`, `mapping.json`, `prices-fallback.json`, `config.json`.
- Probe tests run 2026-12-06 (created and deleted; worktree clean): add / rewrite / cancel across 9 document shapes, single and multi mask group output, 511-rule timing, stale id.
- `tests/fixtures/item-text/*` and README; `51-SPIKE.md`; 52 / 53 / 54 / 55 CONTEXT; `.planning/REQUIREMENTS.md`; `.planning/research/PITFALLS.md` (#8-11, 21, 30) and `ARCHITECTURE.md` (picker module sketch).

### Secondary (MEDIUM)
- https://repoe-fork.github.io/poe2/base_items.min.json (downloaded, structure and defence types checked against corpus); repo licence reported `NOASSERTION` by the GitHub API.

### Tertiary (LOW)
- In-game class strings for runes, soul cores, relics, tablets; waystone BaseType; plain Ctrl+C shape (all author-capture items).

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH (std + existing modules, no new packages)
- Architecture / session: HIGH (exercised headlessly)
- Parser format: MEDIUM (advanced-copy samples verified, plain copy not)
- Dictionary / class aliases: LOW-MEDIUM (data gap, unverified in-game strings)
- Pitfalls: HIGH for 1, 2 (reproduced / read), MEDIUM for the rest

**Research date:** 2026-12-06
**Valid until:** 2026-12-20 (the code under `src/overlay/rules.rs` moves with Phases 53-55; re-grep line numbers before editing)

## Orchestrator Decisions (autonomous run, author unavailable)

Recorded 2026-12-06 by the plan-phase orchestrator; CONTEXT.md still governs where it speaks.

1. **Base dictionary source:** Phase 52 ships only a seed dictionary built from the repo's own data
   (`mapping.json`, `prices-fallback.json`, base names already in `config.json`). No RePoE-fork data
   is committed (licence unclear; the author's call later). A magic item whose base is not in the
   dictionary falls back to the class (CONTEXT: unknown base -> the class only). The `BaseDictionary`
   trait needs only `lookup` (plus a name iterator if the longest-match search needs it) from an
   implementer, so Phase 54's icon-pack index can plug in.
2. **Text-derived Defences:** the chip starts at its strictest stage (the derived Simple Defences
   type) like every chip. Derivation uses defence-line presence, augmented or not, because the corpus
   sidecars require it; the source (base facts / text) is recorded on the item.
3. **Cancel byte-exactness with a non-comment line above the first block:** fix it at the smallest
   possible point, test-first (shape-enumeration test). Do not change "+ Add rule" output for the
   other shapes; if the shared layer must change, keep the `src/filter/structure.rs` diff minimal.
4. **Block id changes on rewrite / re-parse:** accepted. The session exposes the current id after
   every change and guards with a content fingerprint before trusting or deleting by id.
5. **CHIP-03 vs CONTEXT:** CONTEXT governs (Rarity = operator picker + value picker, not a ladder);
   the REQUIREMENTS wording is stale and the plans note it.

# Phase 52: Item Parser and Picker Core - Pattern Map

**Mapped:** 2026-12-06
**Files analyzed:** 14 (new) + 2 (modified)
**Analogs found:** 14 / 16 (the entry table and the session have only partial analogs)

Line numbers are from the worktree at HEAD. `src/overlay/rules.rs` moves with Phases 53-55, so re-grep before editing.

## File Classification

| New / Modified File | Role | Data Flow | Closest Analog | Match Quality |
|---|---|---|---|---|
| `src/lib.rs` (+ `pub mod picker;`) | config | n/a | `src/lib.rs:12-33` (alphabetical `pub mod` list) | exact |
| `src/picker/mod.rs` | module root | n/a | `src/lib.rs` header comment + `pub mod` style | role-match |
| `src/picker/item.rs` | model (types) | transform | `src/models/prices.rs:1-37` (plain data structs with doc comments) | role-match |
| `src/picker/parse.rs` | utility (pure parser) | transform | `src/filter/tokenize.rs` / `src/overlay/grammar.rs` (hand-rolled string parsing, no regex). No text-format parser analog with `Result<_, reason>` | partial |
| `src/picker/dictionary.rs` | service (trait + seed) | lookup / `include_str!` data load | `src/defaults.rs:21-60` (embedded data) + `src/models/prices.rs` (`PricesFile` / `PriceItem`) | role-match |
| `src/picker/aliases.rs` | config (data table) | transform | `src/filter/group.rs:48-71` (`COMBOS` const table + a doc'd index constant) | role-match |
| `src/picker/entries.rs` | config (table of rows) | transform | `src/filter/group.rs:48` `COMBOS` (const table, one row per option); `src/overlay/classes.rs` for the group source | partial |
| `src/picker/state.rs` | model (state machine) | request-response | `src/overlay/classes.rs` (small catalogue struct with in-file tests); `RuleRow` fields in `rules.rs:310-358` | partial |
| `src/picker/session.rs` | service | event-driven (row actions) | `tests/overlay_rules.rs:63-100` + `src/overlay/rules.rs:2310-2330` (`styled_wf`) + `rules.rs:1759-1767` (`AddRule`) | role-match |
| `src/filter/structure.rs` (maybe, minimal fix at lines 245-247) | model | CRUD | itself; pinned by `tests/filter_structure.rs:209,256,300,310` and unit tests at `structure.rs:619-689` | exact |
| `tests/picker_corpus.rs` | test | file-I/O, data-driven | `tests/item_corpus.rs:1-67` | exact |
| `tests/picker_session.rs` | test | CRUD over `WorkingFilter` | `tests/overlay_rules.rs` | exact |
| in-module `#[cfg(test)]` in `parse/aliases/entries/state` | test | n/a | `src/overlay/classes.rs:42-103` | exact |
| `src/picker/*` isolation compliance | guard | n/a | `tests/isolation_guard.rs` (scans `src/` and `tests/`) | exact |

## Pattern Assignments

### `src/lib.rs` (one line)

Insert `pub mod picker;` in the alphabetical block after `pub mod overlay;` (line 21):
```rust
pub mod overlay;
pub mod picker;   // new
pub mod run;
```
This is the only shared-file edit besides the optional `structure.rs` fix. Do not edit `src/overlay/mod.rs`.

---

### `src/picker/dictionary.rs` (service, embedded-data lookup)

**Analog:** `src/defaults.rs` and `src/models/prices.rs`

**Embedded data** (`defaults.rs:31-45, 47-51`):
```rust
pub static PRICES_FALLBACK: Builtin = Builtin {
    file_name: "prices-fallback.json",
    text: include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/prices-fallback.json")),
};
pub static MAPPING: Builtin = Builtin { file_name: "mapping.json", text: include_str!(...) };
```
Do not add a second `include_str!`. Read `crate::defaults::PRICES_FALLBACK.text` and `crate::defaults::MAPPING.text` (both `pub`).

**Parse shape** (`models/prices.rs:8-33`): `PricesFile { league, fetched_at, items: Vec<PriceItem> }`, `PriceItem { name, base_type, class, category, exalt, chaos, div }`, `#[serde(deny_unknown_fields, rename_all = "camelCase")]`. Seed lookup = `base_type -> class` over `serde_json::from_str::<PricesFile>(PRICES_FALLBACK.text)`. A parse failure of embedded data should be a unit test, not a runtime panic path. `lookup` is the only required trait method (decision 1); keep the trait object-safe.

**Seed test dictionary:** test-only table of the corpus bases (Soldier Cuirass, Divine Crown, Polished Targe, Dunerunner Sandals, Crystal Focus, Temple Maul, Silver Charm, Greater Life Flask, Sapphire Jewel) lives in the test files, not in production data.

---

### `src/picker/aliases.rs` and `src/picker/entries.rs` (config tables)

**Analog:** `src/filter/group.rs:48-71`
```rust
pub const COMBOS: [(&str, &str, [bool; 3]); 7] = [
    ("Full AR", "Armour bases", [true, false, false]),
    ("Full EV", "Evasion bases", [false, true, false]),
    ...
];
pub const ALL_COMBOS: u8 = 0x7F;
```
Copy: a `const` table, one tuple or struct row per option, bit i = `COMBOS[i]` (bit0 Full AR ... bit6 AR/EV/ES). Reuse `crate::filter::group::COMBOS` and `ALL_COMBOS` for Defences labels and masks; do not duplicate the labels. `CLASS_ALIASES: &[(&str, &str)]` follows the same style. `ENTRIES: &[Entry]` uses `fn` pointers in each row (`applies`, `ladder`) so the table stays `const` and one row per entry is obvious for the author's review.

**Test that the alias targets exist** (RESEARCH PARSE-03): follow `classes.rs` tests below for loading `config.json`; also read `crate::defaults::MAPPING.text`.

**Class group lookup** (no `class -> group` method exists; add a local helper in `picker`, do not edit `classes.rs`). Source API (`src/overlay/classes.rs:31-39`):
```rust
pub fn groups(&self) -> &[(&'static str, Vec<String>)] { &self.groups }
pub fn contains(&self, class: &str) -> bool {
    self.groups.iter().any(|(_, v)| v.iter().any(|c| c == class))
}
```
Helper: `catalog.groups().iter().find(|(_, v)| v.iter().any(|c| c == class))`. Group stage line: `Class == "A" "B" ...` over `v` in config order.

---

### `src/picker/parse.rs` (pure parser)

**Analog:** no text-format parser exists in the repo returning a refusal reason. Closest style: hand-rolled `strip_prefix` / `split` helpers (no `regex` crate; there is none in `Cargo.toml`). Follow RESEARCH "Parser design" steps 1-6.

**Data-driven expectations** are the sidecars (`tests/fixtures/item-text/*.expected.json`, keys listed in RESEARCH "Item-text format"). The parser output must satisfy them; this is the oracle.

**Doc header convention** (`classes.rs:1-7`, `defaults.rs:1-5`): a `//!` block stating what the module is and what it deliberately does not do ("no GUI types, no file IO"). Copy that for each `picker` file.

---

### `src/picker/session.rs` (service over `WorkingFilter`)

**Analog:** `tests/overlay_rules.rs` for the public-API usage, `src/overlay/rules.rs` for the action semantics.

**Imports from the lib** (`tests/overlay_rules.rs:5-8`; inside the crate use `crate::overlay::rules::...`):
```rust
use ferrisfilter::filter::{BlockKeyword, MoveDest};
use ferrisfilter::overlay::rules::{RowAction, WorkingFilter};
```
Needed from `crate::overlay::rules`: `WorkingFilter`, `RowAction`, `LineKind`, `ActionOutcome`, `RuleRow` (fields at `rules.rs:310-358`), `BlockId` from `crate::filter`.

**Stable id from AddRule** (`rules.rs:1759-1767`):
```rust
RowAction::AddRule => match self.doc.insert_rule_at_top(vec!["Show".to_string()]) {
    Ok(id) => { focus = Some(id); Ok(()) }
    Err(e) => Err(e.to_string()),
},
RowAction::Delete(id) => self.doc.remove_block(id).map_err(|e| e.to_string()),
```
`ActionOutcome { changed, status, focus, line, section }` is at `rules.rs:230-238`. Read the new id from `outcome.focus`; read a refusal reason from `outcome.status` when `!changed`.

**Action sequence** (verified in RESEARCH "Code Examples", lines 303-318): `AddRule`, `AddLine { id, kind: LineKind::Condition, text }` x N, `SetName(id, name)`, `ApplyStyle(id, "unchanged".into())`, then `SetDefenceSelection { id, mask }` last. Rewrite = `Delete(old)` + the sequence; update the held id from the new `focus`. `RowAction` variants: `rules.rs:113-173`; `action_target` at `rules.rs:176-195` (`AddRule` has no target).

**Styles must be loaded** (`rules.rs:979 set_styles`; test helper `rules.rs:2302-2314`):
```rust
fn test_styles() -> StyleSet {
    crate::loader::load_styles(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/seed-styles.json")).expect("styles.json")
}
fn styled_wf(text: &str) -> WorkingFilter {
    let mut wf = WorkingFilter::from_text(text);
    wf.set_styles(Ok(test_styles()));
    wf
}
```
Integration tests cannot use `StyleSet::committed_for_tests()` (it is `pub(crate)`, `models/config.rs:1021`); use `ferrisfilter::loader::load_styles(...)` on `tests/fixtures/seed-styles.json` or `loader::load_styles_str(defaults::STYLES_DEFAULT.text, "styles-default.json")`. Without styles `ApplyStyle` is refused: `start` must return that status as `Err`.

**Dirty / liveness API:** `is_dirty()` (`rules.rs:2007`), `row(id)` (`rules.rs:1259`), `text()` (`2026`), `blocking()` (`2022`), `revert()` (`2031`), `revert_rules()` (`2039`). `BlockId`s restart at 0 on re-parse, so `is_live` = id resolves AND fingerprint (name, group_size, `body_view(id)` texts, simple_mask) matches (RESEARCH Pitfall 2).

**Pre-validation on a scratch document** (do this before mutating): `crate::filter::parse(text.as_bytes())` then `crate::dynamic::blocking_errors(&doc)` (`src/dynamic.rs:333`). Same pair the Apply gate uses. `tests/overlay_rules.rs:152` shows `ferrisfilter::filter::parse(wf.text().as_bytes()).expect("parse")`.

**Error style:** return `Result<_, String>` with the user-facing reason (as `ActionOutcome.status` does); no panics, no `unwrap` on clipboard-derived data.

---

### `src/filter/structure.rs` (optional minimal fix)

**Location** `structure.rs:245-247` in `insert_rule_at_top`:
```rust
if new.last().is_some_and(|l| !is_blank(l)) {
    new.push(Line::new(String::new(), eol));
}
```
This adds a separator blank when the line above is non-blank (an `Import "x.filter"` line), which `remove_block` (`structure.rs:301-318`, removes only `lines[unit.start..unit.end]`) does not remove, so Cancel is not byte-exact for that shape. Write the shape-enumeration test first. Other `insert_rule_at_top` users that pin the current output: `tests/filter_structure.rs:209,256,300,310` and unit tests `structure.rs:619-689`. Run `cargo test --locked` after any change. Keep the diff to the smallest point (orchestrator decision 3); alternative is recording pre-insert text in the session.

---

### `tests/picker_corpus.rs` (test, data-driven over the corpus)

**Analog:** `tests/item_corpus.rs:1-67` (exact). Copy the helpers verbatim:
```rust
use std::fs;
use std::path::PathBuf;
use serde_json::Value;

fn manifest() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")) }
fn corpus_dir() -> PathBuf { manifest().join("tests/fixtures/item-text") }

fn samples() -> Vec<(String, Vec<u8>)> {
    let mut v: Vec<(String, Vec<u8>)> = fs::read_dir(corpus_dir())
        .expect("read tests/fixtures/item-text")
        .map(|e| e.expect("dir entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "txt"))
        .map(|p| { let stem = p.file_stem().unwrap().to_string_lossy().into_owned();
                   let bytes = fs::read(&p).expect("read sample"); (stem, bytes) })
        .collect();
    v.sort();
    v
}
fn sidecar(stem: &str) -> Value { /* read_to_string + serde_json::from_str with panic message naming the file */ }
fn text(bytes: &[u8]) -> &str { std::str::from_utf8(bytes).expect("sample is UTF-8") }
```
Samples are CRLF (`.gitattributes` `-text`), zero-byte sample = a negative with non-null `refused`. For `refused != null` assert `Err` and `reason.to_lowercase().contains(refused)`. Each failing assertion should name `tests/fixtures/item-text/{stem}.txt` as `item_corpus.rs` does.

---

### `tests/picker_session.rs` (test, headless WorkingFilter)

**Analog:** `tests/overlay_rules.rs`

**Fixture loader** (lines 10-17):
```rust
fn fixture() -> String {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/parser/filterblade.filter")).expect("fixture readable");
    String::from_utf8(bytes).expect("fixture is utf-8")
}
```
**Byte-exact revert + dirty pattern** (lines 94-100): `wf.revert(); assert_eq!(wf.text(), text); assert!(!wf.is_dirty());`. Use the same shape for Cancel (`assert_eq!(wf.text(), before)`; `assert!(!wf.is_dirty())` when the pick was the only change; and the prior dirty value when other edits are pending).

**Timing budget style** (lines 54-61, 99): loose `Duration::from_secs(..)` bounds with the measured value in the message, "catch accidental quadratic behaviour, not machine speed".

**Catalogue in tests** (`classes.rs:46-53`):
```rust
let dir = env!("CARGO_MANIFEST_DIR");
crate::loader::load_config(&format!("{dir}/config.json"), &format!("{dir}/tests/fixtures/seed-styles.json")).unwrap()
```
then `ClassCatalog::from_config(&cfg)` (in an integration test use `ferrisfilter::loader` / `ferrisfilter::overlay::classes`).

**Assert group structure, not bytes:** `# ff:group <random id> k/n` ids are random (`group.rs fresh_gid`); check the `# ff:group ` prefix and `1/2`, `2/2`.

---

### In-module unit tests (`parse`, `aliases`, `entries`, `state`)

**Analog:** `src/overlay/classes.rs:42-103` (exact): `#[cfg(test)] mod tests { use super::*; fn committed() -> Config {...} #[test] fn descriptive_snake_case_name() {...} }`. Includes a source-scan guard worth copying for the alias table so no class literal is hardcoded outside the table:
```rust
let src = include_str!("classes.rs");
let prod = src.split("#[cfg(test)]").next().unwrap();
for lit in ["\"Rings\"", "\"Jewels\""] { assert!(!prod.contains(lit), "hardcoded {lit}"); }
```

## Shared Patterns

### UI-free library module
**Source:** `src/overlay/rules.rs` header ("no GUI types, no file IO"), `classes.rs:1-7`.
**Apply to:** every `src/picker/*` file: no `egui`, no `std::fs`, no OS calls, no `dirs` (only `src/locations.rs` may ask the OS for a folder).

### Isolation guard
**Source:** `tests/isolation_guard.rs` (scans every `.rs` under `src/` and `tests/`: the spawn needle `cargo_bin(` must set `FERRISFILTER_HOME`/`FERRISFILTER_GAME_DIR`; the old `paths::app_root` / `crate::paths` needles are banned; no env mutation).
**Apply to:** all new tests. Phase 52 tests spawn nothing and read nothing but `env!("CARGO_MANIFEST_DIR")` fixtures, so the guard stays green. Do not call any folder resolver from `picker`.

### Rule edits go through `RowAction`
**Source:** `src/overlay/rules.rs:113-195, 1558 (apply_action), 1759-1767`.
**Apply to:** `session.rs`. Never write filter text directly; never address a rule by row index or name.

### Grammar gate
**Source:** `crate::filter::parse` + `crate::dynamic::blocking_errors` (`dynamic.rs:333`).
**Apply to:** `session.rs` pre-validation and the "every stage of every fixture passes the grammar gate" test.

### Simple Defences
**Source:** `crate::filter::group::{COMBOS, ALL_COMBOS}` (`group.rs:48-71`), `RowAction::SetDefenceSelection { id, mask }` (`rules.rs:1726`).
**Apply to:** the Defences chip stage (`Stage::Defences { mask }`) and the item's derived defence type.

### Doc comments and in-repo conventions
`//!` module headers explaining intent and non-goals; `Result<_, String>` for user-facing refusals; edition 2024 (let-chains such as `if let Some(s) = span && ...` are used, `dynamic.rs:342`); `cargo fmt` clean; no CHANGELOG/README/CLAUDE.md edits in this phase, and no in-milestone bug mentions outside `.planning/`.

## No Analog Found

| File | Role | Data Flow | Reason |
|---|---|---|---|
| `src/picker/parse.rs` (the item-text grammar itself) | parser | transform | No existing parser of free text with refusal reasons; use RESEARCH steps and the corpus sidecars as the spec |
| `src/picker/entries.rs` (ladder + stage builders, dedupe) | table + logic | transform | No existing table of `fn`-pointer rows; `COMBOS` covers only the const-table style |
| `src/picker/state.rs` (advance / retreat wrap, rarity op + value) | state machine | event-driven | No existing chip or cycling-stage model; design from CONTEXT and RESEARCH "Entry table shape" |
| `PickSession` fingerprint / `is_live` | service | event-driven | No existing session tied to a `BlockId`; built from `WorkingFilter::row` and `body_view` |

## Metadata

**Analog search scope:** `src/`, `src/overlay/`, `src/filter/`, `src/models/`, `tests/`
**Files scanned/read:** about 14 (`lib.rs`, `defaults.rs`, `models/prices.rs`, `overlay/classes.rs`, `overlay/rules.rs` excerpts, `filter/structure.rs` excerpts, `filter/group.rs` excerpts, `dynamic.rs` excerpt, `tests/item_corpus.rs`, `tests/overlay_rules.rs`, `tests/isolation_guard.rs`)
**Pattern extraction date:** 2026-12-06

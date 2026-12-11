# Item text corpus

Sample item texts (what the game puts on the clipboard when an item
is copied) that the item parser is built and tested
against. Each `<name>.txt` has a `<name>.expected.json` oracle next
to it.

The `.txt` files are **byte-exact CRLF**, like the Windows
clipboard. `.gitattributes` marks `tests/fixtures/item-text/*.txt`
as `-text` so git never converts them; do not open and re-save
them in an editor that changes line endings. The test
`tests/item_corpus.rs` checks the bytes, the sidecars and this
README, with no parser involved.

## Sidecar keys

Flat JSON, snake_case, `null` for absent. The parser tests may add keys.

- `provenance` (`verified` / `reconstructed`), `source`,
  `flavour` (`advanced` / `plain` / `unknown`)
- `item_class`, `rarity`, `name`, `base_line`
- `base_type`: the filter BaseType the parser must recover
  (`Superior ` stripped, magic base through the dictionary,
  waystones as `Waystone`, uncut gems keep `(Level N)`)
- `base_recovery`: `second-line`, `single-line`, `magic-name`,
  `unidentified-base`, `waystone`, `uncut-gem`, `gem-name` or
  `class-only`
- `item_level`, `quality`, `rune_sockets` (only `S` counts),
  `stack_size`, `unidentified`, `unidentified_tier`,
  `waystone_tier`, `corrupted`, `gem_level`
- `defences`: `Full AR`, `Full EV`, `Full ES`, `AR/EV`, `AR/ES`,
  `EV/ES`, `AR/EV/ES` or null
- `refused`: a lowercase part of the expected refusal reason, for
  the negative samples only

Modifier tiers (`Tier: N`) and roll ranges are never expected
values.

## Samples

Every sample is either `verified (<source>)` or `reconstructed`.
Verified ones are the author's own in-game captures
(`verified (author)`); reconstructed ones are written for
FerrisFilter in the shape of the game's clipboard text and are not
proof of what the game prints.

| File | Provenance | Note |
|------|------------|------|
| `currency-divine-orb.txt` | reconstructed | description text invented |
| `flask-life-magic.txt` | reconstructed | invented wording |
| `jewel-magic.txt` | reconstructed | invented wording |
| `magic-charm-quality.txt` | reconstructed | written for FerrisFilter, 2026-12-07 |
| `magic-two-hand-mace.txt` | reconstructed | written for FerrisFilter, 2026-12-07 |
| `meta-gem-mirage-archer.txt` | reconstructed | written for FerrisFilter, 2026-12-07 (no Item Class line) |
| `negative-empty.txt` | reconstructed | zero bytes, must be refused |
| `negative-localised-header.txt` | reconstructed | German header, must be refused |
| `negative-plain-sentence.txt` | reconstructed | not item text, must be refused |
| `negative-truncated-header.txt` | reconstructed | header only, must be refused |
| `normal-helmet-superior.txt` | reconstructed | written for FerrisFilter, 2026-12-07 |
| `normal-shield.txt` | reconstructed | written for FerrisFilter, 2026-12-11 (1.0 class Targes) |
| `quest-item.txt` | reconstructed | invented wording |
| `rare-amulet-enchant.txt` | reconstructed | written for FerrisFilter, 2026-12-07 (enchant, implicit, fractured) |
| `rare-body-armour-sockets.txt` | reconstructed | written for FerrisFilter, 2026-12-07 |
| `rare-bow.txt` | reconstructed | written for FerrisFilter, 2026-12-07 |
| `rare-bow-plain.txt` | reconstructed | plain flavour, made by script from rare-bow |
| `rare-crossbow-corrupted-enchant.txt` | reconstructed | written for FerrisFilter, 2026-12-07 (enchant, runes, implicit, fractured, corrupted) |
| `rare-gloves-corrupted.txt` | verified (author) | in-game capture, 2026-12-07 |
| `unique-talisman-unusable.txt` | verified (author) | in-game capture, 2026-12-07 (a unique the character cannot use: a notice line under the rarity) |
| `rare-crossbow-runes-fractured.txt` | reconstructed | written for FerrisFilter, 2026-12-07 (runes, implicit, a fractured mod line) |
| `rare-ring-implicit.txt` | reconstructed | written for FerrisFilter, 2026-12-07 (implicit) |
| `rare-ring-implicit-plain.txt` | reconstructed | plain flavour, made by script from rare-ring-implicit |
| `rare-quarterstaff.txt` | verified (author) | in-game capture, 2026-12-07 |
| `rare-quarterstaff-inactive-set.txt` | verified (author) | in-game capture, 2026-12-07 (the inactive weapon set: a notice line under the rarity) |
| `skill-gem-devour.txt` | verified (author) | in-game capture, 2026-12-07 |
| `skill-gem-temporal-chains.txt` | verified (author) | in-game capture, 2026-12-07 |
| `relic.txt` | reconstructed | class string unverified, base unknown |
| `rune-iron.txt` | reconstructed | class string unverified |
| `skill-gem.txt` | reconstructed | class string unverified |
| `soul-core.txt` | reconstructed | class string unverified |
| `tablet-rare-corrupted.txt` | reconstructed | written for FerrisFilter, 2026-12-07 |
| `uncut-skill-gem-l19.txt` | reconstructed | written for FerrisFilter, 2026-12-07 |
| `uncut-spirit-gem-l16.txt` | reconstructed | written for FerrisFilter, 2026-12-07 |
| `uncut-support-gem-l5.txt` | reconstructed | written for FerrisFilter, 2026-12-07 |
| `unidentified-magic-ring-tier4.txt` | reconstructed | written for FerrisFilter, 2026-12-07 (`Unidentified (Tier 4)` line) |
| `unidentified-rare-boots.txt` | reconstructed | written for FerrisFilter, 2026-12-07 (a Requires line with one attribute only) |
| `unidentified-rare-wand.txt` | reconstructed | written for FerrisFilter, 2026-12-07 |
| `unique-focus.txt` | reconstructed | written for FerrisFilter, 2026-12-07 |
| `unique-focus-plain.txt` | reconstructed | plain flavour, made by script from unique-focus |
| `waystone-rare-t14.txt` | reconstructed | written for FerrisFilter, 2026-12-07 |
| `waystone-rare-t16-corrupted.txt` | reconstructed | written for FerrisFilter, 2026-12-07 (synthetic: every waystone property line at once) |
| `rare-one-hand-sword-sockets.txt` | reconstructed | written for FerrisFilter, 2026-12-11 (1.0 class One Hand Swords) |
| `normal-two-hand-sword-superior.txt` | reconstructed | written for FerrisFilter, 2026-12-11 (1.0 class Two Hand Swords) |
| `magic-dagger.txt` | reconstructed | written for FerrisFilter, 2026-12-11 (1.0 class Daggers) |
| `rare-trap.txt` | reconstructed | written for FerrisFilter, 2026-12-11 (1.0 class Traps) |
| `normal-tower-shield.txt` | reconstructed | written for FerrisFilter, 2026-12-11 (1.0 class Tower Shields) |
| `rare-crest-shield.txt` | reconstructed | written for FerrisFilter, 2026-12-11 (1.0 class Crest Shields) |

## Plain Ctrl+C vs advanced copy

Most samples carry `{ ... }` advanced-description lines and roll
ranges such as `Adds 14(12-17) to 25(20-28)`: that is the
Ctrl+Alt+C flavour. The pick sends plain Ctrl+C, whose exact
content in the current game patch is unverified. The three
`*-plain` samples are mechanical reconstructions (every line
starting with `{` dropped, every `(a-b)` range removed,
`(implicit)` / `(rune)` / `(augmented)` suffixes kept). The
parser must not depend on `(Tier: N)` or ranges anywhere.

## Capture in game

A real capture beats any reconstruction. Please capture, plain
Ctrl+C first and Ctrl+Alt+C second where it matters:

1. currency (a stack of Divine Orbs)
2. a rune
3. a soul core
4. a flask
5. a jewel
6. a relic
7. a quest item
8. an unidentified item with, and one without, an
   `Unidentified (Tier N)` line
9. a waystone
10. a skill gem (watch for an invisible U+200B in the text)
11. an uncut gem
12. a socketed item
13. a corrupted item
14. a ground label (with and without Alt held; it is not yet known
    whether Ctrl+C works on one)
15. one item of each 1.0 class: One Hand Swords, Two Hand Swords,
    Daggers, Traps, Tower Shields, Crest Shields, Targes (the
    samples are reconstructions)

How: hover the item in the inventory or stash and press Ctrl+C
(plain). Paste into a new file in this folder, keep CRLF (check
with a hex viewer), add a `.expected.json`, and change the line in
the table above to `verified (author)`.

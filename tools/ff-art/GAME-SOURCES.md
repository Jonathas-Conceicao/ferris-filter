# Where our game art comes from

Notes for finding the art again after a game update. `assets/poe2/manifest.toml` names the
exact file behind every extracted PNG; this file records how each was found, the related
files we looked at, and what to search for if a path disappears. Paths are the game's
virtual paths (`cargo ff-art list <pattern>` prints them; matching is case-insensitive).

Exploring commands (write to a scratch folder, never the repo):

```
cargo ff-art list <pattern>          # find virtual paths
cargo ff-art dump <pattern> <dir>    # .dds -> PNG to look at
cargo ff-art sheet <list.txt> <png>  # contact sheet of dumped PNGs
cargo ff-art raw <pattern> <dir>     # copy any file byte for byte (.datc64 tables, ...)
```

## Item icons (`assets/poe2/items/`)

Built by `cargo ff-art items` from the tables `data/balance/baseitemtypes.datc64` ->
`ItemVisualIdentity.DDSFile`, plus `ArmourTypes` and `ItemClasses` (see
`tools/ff-art/src/items.rs`). The dat-schema is fetched at run time; after a large update,
check the schema matches (`items` refuses schema skew) before trusting the output.

## Item tooltip headers and separators (found 2026-12-07, for the item picker)

The game picks a tooltip's header from the item's **frame type**, a row of
`data/balance/itemframetype.datc64` (17 rows as of 2026-12-07). Each row holds the frame
name, the header art base name (a single-line and a two-line variant for Rare, Unique and
Foil), a Hardmode variant, the separator path and the name colour:

| Frame | Header (two-line / single-line) | Separator | Name colour |
|---|---|---|---|
| Normal | ItemsHeaderWhite | ItemsSeparatorWhite | 200 200 200 |
| Magic | ItemsHeaderMagic | ItemsSeparatorMagic | 123 151 255 |
| Rare | ItemsHeaderRare / ItemsHeaderRareSingleLine | ItemsSeparatorRare | 255 225 87 |
| Unique | ItemsHeaderUnique / ItemsHeaderUniqueSingleLine | ItemsSeparatorUnique | 241 107 34 |
| Gem | ItemsHeaderGem | ItemsSeparatorGem | 27 162 155 |
| Currency | ItemsHeaderCurrency | ItemsSeparatorCurrency | 170 158 130 |
| DivinationCard | ItemsHeaderDivinationCardFrame | ItemsSeparatorDivinationCardFrame | 14 186 255 |
| Quest | ItemsHeaderQuest | ItemsSeparatorQuest | 74 230 58 |
| Foil | ItemsHeaderFoil / ItemsHeaderFoilSingleLine | ItemsSeparatorFoil | 130 173 106 |
| SupporterFoil | ItemsHeaderSupporterFoil / ...SingleLine | ItemsSeparatorSupporterFoil | 255 255 255 |
| RunicNormal/Magic/Rare/Unique/SupporterFoil | RunicItemsHeader* (blue glow) | (none listed) | |
| Prophecy, Sentinel | PoE1 leftovers | | |

Each header base name is three files, `<name>Left`, `<name>Middle` (tiles horizontally) and
`<name>Right`, under `art/textures/interface/2d/2dart/uiimages/ingame/` (1080p) and
`.../ingame/4k/` (4K, sharper; the 4K Rare pieces are 80x84 / 88x84). Separators are one file
each, e.g. `.../ingame/4k/itemsseparatorrare.dds` (500x28). Also present: `ItemsHeaderDouble*`
(Normal, Magic, Gem, Currency, Quest), and `mobile/hovers/itemheaderbutton*` (console UI,
not used).

**Extracted (2026-12-07, `assets/poe2/tooltip/`):** the 4K Left / Middle / Right of
ItemsHeader White, Magic, Rare, RareSingleLine, Unique, UniqueSingleLine, Gem, Currency and
Quest (`header_<frame>_<piece>.png`, trimmed: 71x74 / 79x74 for the single-line plates,
104x119 / 112x119 for the two-line Rare and Unique ones), and ItemsSeparator White, Magic,
Rare, Unique, Gem, Currency and Quest (`separator_<frame>.png`, cropped `[16, 3, 468, 12]` to
the line and its glow). The item picker draws them (`skin::Skin::tooltip`). The `...Anarchy` /
`...Onslaught` left caps, the `ItemsHeaderDouble*` set and the Foil, DivinationCard,
Prophecy and Sentinel frames are not extracted.

Search terms if a path moves: `itemsheader`, `itemsseparator`, `itemframetype`. To read the
frame table: `cargo ff-art raw itemframetype <dir>`; its strings are UTF-16 in the variable
section after the `0xBB` x8 marker.

Not found yet: a header for **desecrated** items. No frame-type row names one (searched
`desecrat`, `abyss`, `corrupt`); the Runic headers are the only unexplained set.

## Item filter keywords (not art, but found the same way)

The game's own list of filter keywords is a run of UTF-16 strings in `PathOfExileSteam.exe`
(install folder, not the bundles): search the exe's wide strings for `FracturedItem` and read
the neighbours (`TwiceCorrupted`, `Imbued`, `CorruptedMods`, `UnidentifiedItemTier`, ...).
Short keywords (`Rarity`, `Quality`, `Corrupted`) are stored elsewhere in the same exe. As of
2026-12-07 there is no keyword for desecrated items (ROADMAP 999.29).

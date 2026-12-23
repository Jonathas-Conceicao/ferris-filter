# ff-art

Dev tool that extracts the Path of Exile 2 UI art FerrisFilter's skin uses. It reads the game
install **read-only** and writes the files listed in `assets/poe2/manifest.toml` (which game file
becomes which PNG) into `assets/poe2/`: PNGs, the packed minimap icon atlas and the Fontin fonts.
It also renders the Ferris background (`assets/ui/ferris-bg.png`) and the orange ABOUT Ferris
(`assets/ui/ferris-about.png`) from `assets/ferris/`.

It is never a dependency of `ff`. It is a member of the repo's Cargo workspace but not a default
member, so `cargo build` / `cargo test` at the root never build it. It uses the `poe_data_tools`
library, which needs nightly; the root `rust-toolchain.toml` selects the nightly channel (set a
dated nightly there if a new one breaks `poe_data_tools`).

## Running

From any folder in the repo (`cargo ff-art` is an alias for `cargo run -p ff-art --release --`,
in `.cargo/config.toml`):

```bash
cargo ff-art                                       # extract everything in the manifest
cargo ff-art --game "D:\Games\Path of Exile 2"     # non-default install folder
cargo ff-art list optionsmenu                      # find virtual paths
cargo ff-art dump "uiimages/common/" <scratch-dir> # convert matches to PNG to look at
cargo ff-art dump minimap/player <scratch-dir>     # the whole minimap icon sheet
cargo ff-art raw itemframetype <scratch-dir>      # copy any game file as is (tables, layouts)
cargo ff-art ferris                                # only re-render the Ferris images
cargo ff-art icon                                  # render assets/ferris/ferris.ico (7 sizes)
cargo ff-art items                                 # refresh the item icon pack (assets/poe2/items/)
```

`sheet`, `info` and `zoom` help inspect candidates (see `--help`). Outputs always land in the
repo's `assets/` (override with `--root`). The default install folder is
`C:\Program Files (x86)\Steam\steamapps\common\Path of Exile 2`. Re-run it after a game patch.

If `ff.exe` is running, set `CARGO_TARGET_DIR` to a folder outside the repo: the workspace shares
one `target/`, which the running exe locks.

`assets/custom/` holds hand-made art and is never written by this tool.

## `items`: the item icon pack

`cargo ff-art items` writes `assets/poe2/items/item-icons.pack` and `item-icons.json`: the
inventory icon of every named base type (gems included), keyed by name (first row wins, the
`Id` is kept), with class, defence bits and footprint. It is not part of the default run. The
index is built into `ff.exe`, so rebuild `ff` after a new run; only the pack ships as a file.

- **Reads** `BaseItemTypes` -> `ItemVisualIdentity.DDSFile`, plus `ArmourTypes` and
  `ItemClasses`, from the install (read-only). Unique items come from `UniqueStashLayout`
  (`Words.Text` -> `ItemVisualIdentity`): alternate art is skipped, the first row per name
  wins, and their icons follow the base icons in the pack, listed under `uniques` in the
  index. A unique whose art file is missing from the client is reported and left out. A unique
  the client has a name and art for but no `UniqueStashLayout` row (Goldshaper in 1.0.1) is listed by
  hand in `UNLISTED_UNIQUES` (`src/items.rs`); a row the table gains later wins.
  Unique relics are not in that table: the game draws one unique art per relic size
  (`RelicUnique<size>` beside `RelicBase<size>`), packed as the base's `unique_icon`; a size
  whose file is missing (1x2 today) is noted and its uniques draw the base. Unique precursor
  tablets work the same way, one art per kind (`PrecursorTablet<Kind>Unique1`; the Overseer
  tablet's art is named `Boss`; Temple has none).
  Flask and charm art (`Art/2DItems/Flasks/`) is three frames side by side (front glass, back,
  liquid); they are stacked into one icon, the front on top. The column layout comes from the community
  dat-schema, fetched at run time and cached in `%TEMP%\ff-art-schema` (never committed). Pass
  `--schema <file>` to pin a known `schema.min.json` offline.
- **Encodes** each distinct art once at 64 px per inventory cell (premultiplied Lanczos3),
  lossy WebP quality 85. Runs are deterministic: a second run leaves both files byte-identical.
- **Checks** run before anything is written and fail the run: schema row widths and the
  Chaos / Divine / Exalted Orb anchors must match the game files, bases and icons must not
  fall below 90% of the previous index (uniques too, with a floor of 100) (`--accept-drop` allows it, the absolute floors of 3000
  bases and 1500 icons still apply), and at most 2% of bases may lack art. Files are written
  as temp + rename, so a failed run keeps the old pack.
- **Flags:** `--out <dir>` (default `assets/poe2/items`), `--sheet-dir <dir>` (contact sheets,
  default `%TEMP%\ff-art-items`: paged `items-sheet-NN.png` and one `items-sheet-review.png`).
- Refresh once per game patch or league: each refresh adds about 10 MB to git history.
- `ITEM-ICONS-NOTICE.txt` is hand-written, committed beside the pack and never regenerated.
See `GAME-SOURCES.md` for where each asset was found in the game files.

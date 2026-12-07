# Technology Stack: v0.8.0 Item Picker (additions only)

**Project:** FerrisFilter
**Researched:** 2026-12-06
**Scope:** only what the NEW picker features need. Existing capabilities (egui/eframe 0.36, global-hotkey, windows-sys, chat.rs key sending, clipboard restore) are not re-researched.
**Overall confidence:** HIGH for the icon pipeline (prototyped against the author's real install), MEDIUM for the second window (API verified in source, behaviour on Windows needs a spike), MEDIUM for Ctrl+C (mechanism proven by EE2, PoE2 ground-label behaviour unverified).

## Bottom line

The milestone needs **almost no new runtime dependencies**.

| Where | Change |
|-------|--------|
| `ff` (runtime) | `image`: add feature `webp` (decode only, pure Rust). No new crates. No `windows-sys` feature additions. No eframe upgrade. |
| `ff-art` (dev tool) | Add `webp = "0.3"` (lossy WebP encoder, C libwebp), `arrow-array = "56.2"` (read the dat tables), `serde_json`. Use `poe_data_tools::dat` already in 4.0.1. |
| Second window | `ctx.show_viewport_immediate` (egui 0.36.1). No crate. |
| Ctrl+C | Existing `win::send_chord`, `clipboard_sequence`, `read_clipboard_text`, `modifiers_held`. No crate. |
| Icon "atlas" | Ship a **pack file** (concatenated lossy WebP blobs + JSON index), not a GPU texture atlas. See D. |

Do NOT upgrade eframe/egui to 0.38 (released 2026-12-01, five days ago) inside this milestone, and ignore the newer `windows-sys` / `global-hotkey` majors on crates.io: nothing here needs them.

## Recommended Stack

### A. Copy the item (Ctrl+C) and read it

| Technology | Version | Purpose | Why |
|------------|---------|---------|-----|
| existing `win::send_chord(VK_CONTROL, 'C')` | in repo | Send Ctrl+C to the game | One atomic `SendInput` batch already used for Ctrl+V. Plain Ctrl+C carries everything the picker offers (class, rarity, name/base, item level, quality, sockets, defences, unidentified tier, waystone tier, stack size, corrupted). **Do not send Ctrl+Alt+C**: the advanced description only adds mod tiers/ranges, which are out of scope, and a 3-key chord would need a new `send_batch` shape plus another Alt-held hazard. |
| existing `win::clipboard_sequence()` + `read_clipboard_text` + `write_clipboard_text` | in repo | Detect and read the copy; restore the clipboard | `GetClipboardSequenceNumber` is already wrapped. |
| `chat.rs` plan/`InputSink` pattern | in repo | Testable step list | Add a `copy_item_steps()` next to `reload_steps()`; same fake-sink tests. |

Sequence (mirrors Exiled Exchange 2 `Shortcuts.ts` / `HostClipboard.ts`, which are the de-facto reference):
1. Hotkey fires on key-down, so the user is **still holding Ctrl+Shift (default chord Ctrl+Shift+F)**. EE2 releases the held modifiers itself; `chat.rs` instead refuses to touch user keys (`VerifyModifiersUp`, polling). Keep that policy: poll `modifiers_held()` until the chord's keys are released (about 300 ms cap), then send plain Ctrl+C. Otherwise the game sees Ctrl+Shift+C.
2. `FocusGame` is unnecessary (the hotkey only fires while the game or the overlay is foreground, `foreground_is_game_or_overlay`), but run `VerifyForeground` against the game before sending. If the overlay is the foreground (the user pressed the hotkey with the window focused) there is no hovered item to copy: report it, send nothing.
3. Save clipboard text, remember `clipboard_sequence()`, send Ctrl+C.
4. Poll every ~48 ms up to ~500 ms (EE2 constants `POLL_DELAY = 48`, `POLL_LIMIT = 500`) until the sequence number changes AND the text starts with `Item Class: ` (EE2's `isPoeItem`). A changed sequence alone is not enough (another app may write).
5. Restore the saved text (EE2 `RESTORE_AFTER = 120` ms in `restoreShortly` for paste; for copy EE2 restores right after the read). Prefer not clearing the clipboard first (EE2 does; the sequence number makes that unnecessary and avoids a visible empty-clipboard window for clipboard managers).
6. Parse on the caller's thread; the key send + poll runs on a worker thread like the reload does (chat.rs already runs off the UI thread; reuse that mechanism).

Confidence: HIGH for the mechanism (EE2 source). **LOW (needs a manual check at the end of the milestone)** for "does PoE2's Ctrl+C copy an item lying on the ground by hovering its label?" The community tools (EE2, Awakened PoE Trade) document Ctrl+C on items in inventory/stash/vendor/tooltips; I found no source confirming ground-label hover. The milestone goal (copy the item under the cursor) hinges on it, so the first phase should verify it in game before building the picker UI. The clipboard text is in the client language; EE2 detects 11 languages. Scope v0.8 to English clients and say so.

### B. Second centred window

**Verdict: feasible, use an immediate viewport inside the existing `eframe` app. Do not draw the picker inside the 660pt docked window** (it cannot be centred over the game from there), and keep an embedded `egui::Window` only as the automatic fallback.

| Technology | Version | Purpose | Why |
|------------|---------|---------|-----|
| `egui::Context::show_viewport_immediate` | egui/eframe **0.36.1** (already locked) | The picker window | Callback is `FnMut(&mut Ui, ViewportClass) -> T` (0.34+ gives a `Ui`, not a `Context`). It runs inside the parent's frame, so it can borrow `&mut self` (pending rule, `styles.json` set, config catalog) with no `Arc<Mutex<..>>`. A deferred viewport would need `Send + Sync + 'static` shared state for no benefit: the picker is tiny and transient, so the "parent and child both repaint" cost documented on `show_viewport_immediate` is irrelevant. |
| `ViewportBuilder` | 0.36.1 | `.with_always_on_top()`, `.with_decorations(false)`, `.with_resizable(false)`, `.with_taskbar(false)`, `.with_inner_size([w, h])` | Same options `native_options()` already uses for the main window (all verified in `viewport.rs`). `with_monitor(index)` exists since 0.35 but takes winit's index, which does not match the `HMONITOR` that `win::target_monitor()` already resolves; not needed. |
| existing `win.rs` monitor helpers + `SetWindowPos` | in repo | Centre over the game's monitor, DPI-correct | `target_monitor()`, `monitor_work_area_px()`, `monitor_scale()` and `SetWindowPos(HWND_TOPMOST, SWP_NOACTIVATE)` already do exactly the left-dock job; add a `centre` variant using the **game window rect** (or the monitor work area when the game rect is unavailable). Positioning in physical pixels avoids egui's logical-point/mixed-DPI trap that `skin/window.rs` documents. |

Integration facts the roadmap must know:
- **HWND of the child.** `eframe::Frame` only exposes the main window handle (`win::from_frame`). For the picker, find the HWND with `EnumWindows` filtered by own PID + the unique title (`win.rs` already imports `EnumWindows`, `GetWindowTextW`, `GetWindowThreadProcessId`). Give it a title no other window has (for example "FerrisFilter Item Picker").
- **The parent must be visible and repainting.** Immediate viewports are drawn from the parent's `update`; a parent hidden with `ShowWindow(SW_HIDE)` (what `win::conceal` does) gets no redraw events on Windows (egui issue 5229, the reason eframe has a workaround), so the picker would never paint. This fits the design ("the overlay docks on RULES at the same time"): reveal the overlay first, then show the picker. Call `show_viewport_immediate` on every frame the picker should exist; stop calling it to close it. Check `viewport().close_requested()` for Escape/close.
- **Focus.** Show with `SW_SHOWNOACTIVATE`-style behaviour (do not steal focus from the game mid-fight), accept that the first click activates it, and expect Escape to work only after that. `ViewportBuilder::with_active(false)` is what the main window uses today. Confirm/Cancel buttons are mouse targets, so this is fine; flag keyboard Escape/Enter as a nice-to-have.
- **Initial scale factor.** A new window is created on the default monitor, then moved; egui-winit updates `pixels_per_point` on the scale-change event, so the first frame may render at the wrong scale on a mixed-DPI setup. Create it with the target position first (`with_position` from the converted physical rect) and verify at 100/150/200% (the same matrix `skin::window` is tested against).
- **Do not use** transparency or mouse passthrough for the picker (the main window deliberately avoids both: egui #4451/#4446/#2537, see `native_options()` comment).
- **Backend.** eframe default features are in use (`wgpu` is the default renderer in 0.36.1, see `Cargo.toml` of eframe: `default = [.., "wgpu", ..]`); multiple viewports work on both wgpu and glow.
- **Test seam.** `--screenshot` mode renders one viewport; add a picker screenshot flag that renders the picker body in the main viewport (the body fn takes `&mut Ui`, so it is viewport-agnostic), instead of opening a real second window under test.

Spike required (first picker phase): window appears centred on the game's monitor at 100%/150%/200%, stays on top of a windowed-fullscreen game, does not flash on the taskbar, closes cleanly. Confidence: MEDIUM.

Fallback if the spike fails: render the picker as an `egui::Window` embedded in the main viewport (set `ctx.set_embed_viewports(true)`-style behaviour is what egui does automatically when viewports are unsupported, `ViewportClass::EmbeddedWindow`) and widen the dock for the duration of the pick. Not centred on the game, but functionally complete.

### C. Extracting icon art with `poe_data_tools`

| Technology | Version | Purpose | Why |
|------------|---------|---------|-----|
| `poe_data_tools` | **4.0.1** (current, 2026-10-09; already in ff-art) | Read Bundles2, read `.datc64`, read `.dds` | Its `dat` module is a public API: `fs.load_dat_table(&SchemaCollection, path, &Patch::Two)` (trait `poe_data_tools::dat::table::FSDatEx`) returns an Arrow `RecordBatch`. No hand-written offset parsing. |
| `arrow-array` | **56.2** (must match the version `poe_data_tools` depends on) | Downcast columns (`StringArray`, `UInt64Array`, `Int32Array`) | The RecordBatch type is Arrow. Already compiled transitively; add it as a direct ff-art dependency. |
| dat-schema `schema.min.json` | release `latest` (version 7, 2026-11) from `poe-tool-dev/dat-schema` | Column names/types so offsets are right | `poe_data_tools::dat::schema::fetch_schema(cache_dir)` downloads and caches it (its own blocking reqwest, no extra dependency) or `load_schema(path)` reads a local copy. The schema moves with the game: a game patch plus a stale schema gives wrong columns, so always fetch fresh when refreshing the atlas and fail loudly on a parse error. |

**Verified chain (prototype run against the author's Steam install, 2026-12-06):**

1. `data/balance/baseitemtypes.datc64` (schema `validFor: 2`): 5496 rows, **5075 with a non-empty `Name`**, 4637 distinct names. Columns used: `Id` (string), `ItemClass` (foreignrow -> `ItemClasses`), `Width`, `Height` (i32, inventory cells), `Name` (string, what `BaseType` in a filter matches), `ItemVisualIdentity` (foreignrow, row index into the next table).
2. `data/balance/itemvisualidentity.datc64`: 17,269 rows; `DDSFile` (string) is the inventory icon path, for example `art/2ditems/currency/currencyrerollrare.dds` for Chaos Orb. (Greater and Perfect Chaos Orb point at the same file.)
3. `data/balance/itemclasses.datc64`: 118 rows; `Id` string (`"Body Armour"`, `"StackableCurrency"`, `"Support Skill Gem"`, ...) lets ff-art filter by class and map to the `config.json` class names if wanted.
4. Foreign rows are 0-based row indexes (column type `UInt64`); a null foreignrow is `0xFE..FE` and comes back as `None` in the parsed batch. Handle `None` (some bases have no visual identity).
5. The `.dds` files are **separate, standalone textures, not sprite sheets**, under `art/2ditems/**`. All 5075 named bases resolve to **2750 unique DDS files** (art is heavily shared: for example 369 body armour bases use 73 images), all present in the install. There is no `4K/` variant for `2ditems` (0 of 23,528 listed entries).
6. Reading uses the same `FS::from_steam` + `image_extras::register()` + `image::load_from_memory` path ff-art's `read_dds` already uses, so no new decoder.
7. Image sizes are not uniform: roughly 104 px per inventory cell plus a 4 px margin for most items (108x108 for 1x1, 212x212 for 2x2, 212x316, 212x420, 108x420, ...) and roughly 78 px per cell (+2) for gems and some others (80x80, 156x156, 80x156). So normalise from the table's `Width`/`Height` cells, not from pixel sizes (`resize_exact(W*cell, H*cell)`).
8. Name collisions: 182 names appear on more than one base row, 45 of them with different art (Maven's Invitation tiers, "Runeforged ..." variants, relics). Key the index by `Name`, first row wins (deterministic by row order), and keep `Id` in the index if a later phase wants the exact variant.

Caveat on item classes: the 5075 include things a filter author will never pick (HiddenItem 74, Heist and Incursion classes, Microtransaction, `_OLD` gem classes). Add an optional `exclude_classes` (or `include_classes`) list in the manifest so the pack stays lean; skill and support gems (about 770 unique images) are the largest optional group and do drop as items, so keep them unless the size budget bites.

Where it goes in ff-art: a new `[[item_icons]]` section in `assets/poe2/manifest.toml` (output path, cell size, quality, class filters) plus a new step in `extract`; keep `ff-art` the only thing that touches the game install. Subcommand `items` (list name -> class -> dds) helps debugging, same spirit as `list` and `info`.

### D. Packing and shipping the icons

**Recommendation: one pack file of independent lossy-WebP blobs plus a JSON index, loaded lazily, one icon at a time. Not a texture atlas.**

Why not an atlas: the picker shows exactly one icon per pick. A texture atlas only pays off when many sprites are drawn per frame. A single sheet of all 2750 icons at 64 px per cell would be roughly 2750 x ~2 cells x 64 x 64 x 4 B (about 90 MB RGBA) to decode into RAM and GPU memory to show one image, and wgpu's default texture size limit (8192 or 16384 per side) forces multiple pages anyway. A pack gives constant memory (decode one blob, upload one small texture) and de-duplicates shared art for free.

Measured on 392 sampled icons from the real install, resized to `cells x 64 px` (Lanczos3):

| Encoding | Avg per icon | Projected for 2750 icons | Notes |
|----------|-------------|--------------------------|-------|
| PNG (the `image` crate, already enabled) | 14.2 KB | ~39 MB | No new feature, but too big for an installer asset |
| Lossless WebP via `image` `webp` feature (image-webp encoder) | 11.5 KB | ~31 MB | image-webp encodes lossless only |
| Lossless WebP via libwebp | 10.1 KB | ~28 MB | |
| **Lossy WebP q85 with alpha via libwebp** | **3.9 KB** | **~11 MB** | Round-trip decoded OK through `image::load_from_memory_with_format(.., WebP)` (pure Rust) in the prototype, dimensions and alpha path intact |
| Native-size PNG (no resize) | 32 KB | ~88 MB | rejected |

Pick **64 px per cell, WebP q85**, and have the author eyeball a contact sheet (`ff-art sheet`-style) before accepting it; q85 on soft rendered art with hard alpha edges is expected to be fine but was not visually reviewed. The picker shows the item at about 1x to 1.5x of 52 to 78 px per cell, so 64 is sufficient; raise to 78 (about 1.5x the size, ~16 MB) only if it looks soft at 200% DPI.

| Technology | Version | Where | Purpose | Why |
|------------|---------|-------|---------|-----|
| `webp` (crate, libwebp-sys) | **0.3.1** (2025-08-29) | ff-art only | Lossy WebP encode with alpha (`Encoder::from_rgba(..).encode(85.0)`) | The `image` crate's WebP encoder is lossless-only; this is 3x smaller. It builds a C library with `cc`: compiled fine on this machine (MSVC, nightly) in the prototype. Confined to the dev tool, so it never touches the shipped exe or release CI. |
| `image` | 0.25.10 (current) | ff | Add feature **`webp`** (pulls `image-webp` 0.2.5, pure Rust, decodes lossy VP8 + alpha) | Zero C code in the shipped binary; keeps the static CRT build (v0.7.1) untouched. |
| `serde_json` | 1.0 (already in ff) | ff and ff-art | The index | Already a dependency; no binary format crate needed for ~4.6k entries (about 250 KB). |

**File layout** (shipped beside `ff.exe`, not embedded, as the milestone requires):
- `item-icons.pack`: concatenated WebP blobs, no framing.
- `item-icons.json`: `{ "version": 1, "cell": 64, "icons": [ { "off": 0, "len": 3912, "w": 64, "h": 64 }, ... ], "bases": { "Chaos Orb": 3, ... } }`. `bases` maps `Name` to an index into `icons`, so shared art is stored once. Optionally also `"classes"` if the picker should fall back to a class-level icon.
- `ITEM-ICONS-NOTICE.txt`: the GGG art notice (milestone requirement), next to the pack. README Credits already covers `assets/poe2/`.
- Runtime: resolve the folder from `std::env::current_exe()` (not the FerrisFilter folder: it is install content, not user data), read the JSON once when the picker first opens (about 250 KB), `File::seek` + `read_exact` the one blob, `image::load_from_memory_with_format(.., WebP)`, `egui::ColorImage::from_rgba_unmultiplied`, `ctx.load_texture(name, img, TextureOptions::LINEAR)`, keep a small LRU (a handful of entries). A missing pack, missing index or unknown base all return `None` and the picker draws the existing fallback icon (milestone requirement). Never panic on a corrupt pack.
- Tests: ship a tiny committed fixture pack (3 icons) for lib tests; the real pack is only read in manual checks. `isolation_guard` rules still apply (no real folder resolution in lib tests).

**Repo and release integration (flag for the roadmap):**
- The pack must be **committed** (CI `release.yml` has no game install), under `assets/poe2/` next to the existing art (manifest entry decides the name). It is about 11 MB of binary; every refresh adds another 11 MB to git history. Refresh only once per game patch/league and say so in the ff-art README. Do not use Git LFS: the release workflow checks out with the default action settings and one more moving part is not worth it for an infrequent refresh.
- `installer/ferrisfilter.iss` currently installs `ff.exe` + `LICENSE.txt` only: add the pack, index and notice to `[Files]` and to the zip assembled by `installer/package.sh`; `installer/verify-exe.sh` / `release-check.sh` should gain a presence check so a release cannot ship without them. The pack is read-only install content, so the uninstaller needs no special handling and `%APPDATA%\FerrisFilter` stays untouched.
- `ff-art`'s `[[atlas]]` entry type is not reused: it packs a fixed grid of equal cells from one sheet (the minimap icons). The icon pack is a new, separate entry type.

### Supporting libraries (summary of NEW dependency lines)

```toml
# Cargo.toml (ff)
image = { version = "0.25", default-features = false, features = ["png", "webp"] }

# tools/ff-art/Cargo.toml
arrow-array = "56.2"     # match poe_data_tools' arrow version; check Cargo.lock for a single copy
webp = "0.3"             # lossy WebP encoder (C libwebp), dev tool only
serde_json = "1.0"
```

## Alternatives Considered

| Category | Recommended | Alternative | Why Not |
|----------|-------------|-------------|---------|
| Second window | Immediate viewport | Deferred viewport | Needs `Send + Sync + 'static` state and an `Arc<Mutex>` around the pending rule; the performance advantage is irrelevant for a tiny window. Revisit only if the spike shows the parent's repaint cadence hurts. |
| Second window | Immediate viewport | Draw inside the docked 660pt window | Cannot be centred over the game; would need to widen/move the dock. Kept only as fallback. |
| Second window | Immediate viewport | Raw Win32 popup window | Loses the skin/egui rendering for no gain. |
| Icon storage | Pack of lossy WebP blobs | One big PNG/WebP texture atlas | About 90 MB of decoded RGBA to show one icon, GPU texture-size limits, whole-file decode at start. |
| Icon storage | Lossy WebP | PNG with the existing `png` feature | 3.5x bigger (about 39 MB vs 11 MB), same code complexity. |
| Icon storage | Lossy WebP (libwebp, ff-art only) | Lossless WebP via the `image` crate | No C dependency at all, but about 31 MB; choose it if the C build in ff-art becomes a problem on the CI or the author's machine. |
| Icon storage | WebP | KTX2/Basis, raw RGBA, DDS passthrough | Extra decoders in the shipped exe, or huge raw files (raw 64 px RGBA across 2750 icons is about 45 MB). The source DDS total 314 MB. |
| Dat reading | `poe_data_tools::dat` + dat-schema | Hand-parse `.datc64` rows | Rows are fixed-width with an offset-based variable section (strings, lists); the library already handles it and tracks schema changes. |
| Dat reading | Fetch latest schema at run time | Commit `schema.min.json` (2.5 MB) | Stale schema silently misreads columns after a game patch. Fetch each refresh; the cached copy lives outside the repo. |
| Item copy | Plain Ctrl+C | Ctrl+Alt+C (advanced description) | Only adds mod tier detail that v0.8 does not offer; riskier input chord. |
| Item copy | Clipboard sequence number + `Item Class:` prefix | EE2's clear-then-poll | Same reliability, no empty-clipboard window. |
| Atlas format index | JSON | Custom binary / `bincode` | 250 KB is parsed once in a few ms; JSON is inspectable and the project already uses serde_json everywhere. |

## What NOT to add

- No `arboard` / `clipboard-win` / `enigo` / `rdev`: `win.rs` already has clipboard and `SendInput`.
- No `windows` crate and no new `windows-sys` features (`Win32_System_DataExchange`, `Win32_UI_Input_KeyboardAndMouse` and `Win32_UI_WindowsAndMessaging` are already enabled and cover everything above; `GetWindowRect` is in `Win32_UI_WindowsAndMessaging`).
- No `egui_extras` image loaders / `egui::Image` URI loaders: they cache by URI and re-decode, while the pack needs explicit `load_texture` with an LRU.
- No `texture_packer` / `rect_packer` / `oxipng` / `imagequant`: not packing a sheet.
- No `zstd` / `lz4` wrapper around the pack: WebP is already compressed.
- No `reqwest` in ff-art: `poe_data_tools::dat::schema::fetch_schema` carries its own.
- No `image` `dds` feature in `ff`: DDS stays a dev-tool concern (ff-art uses `image-extras`).
- No eframe/egui 0.38 upgrade during this milestone.
- No second `GlobalHotKeyManager`: the pick chord must be a second registration on the **same** manager (the manager owns a hidden message window bound to its creating thread, see `hotkey.rs` header). `HotkeyRuntime` currently models one chord; the pick hotkey needs a second runtime sharing the registrar, and the reserved/in-use checks (`chord::RESERVED`, `begin_swap`) reused for it. `GlobalHotKeyEvent::id` already distinguishes chords. The two chords must also be checked against each other (cannot be equal).

## Installation

```bash
# ff: the only new runtime feature
#   Cargo.toml: image features = ["png", "webp"]

# ff-art (dev tool; needs the PoE2 install, nightly toolchain as today)
cargo add -p ff-art arrow-array@56.2 webp@0.3 serde_json
cargo ff-art            # runs the existing extract plus the new item-icon step
```

## Sources

- poe_data_tools 4.0.1 source (`src/dat/table.rs` `FSDatEx::load_dat_table`, `src/dat/schema.rs` `fetch_schema`, `Patch`), crates.io, 2026-10-09 (HIGH) https://crates.io/crates/poe_data_tools , https://github.com/adamthedash/poe_data_tools
- dat-schema `schema.min.json` release `latest` (version 7), tables `BaseItemTypes`, `ItemVisualIdentity` (`DDSFile`), `ItemClasses` (HIGH) https://github.com/poe-tool-dev/dat-schema
- Prototype against the author's PoE2 install (5496 BaseItemTypes rows, 17,269 ItemVisualIdentity rows, 2750 unique DDS, size tests on 392 icons; scratch program, not committed) (HIGH for counts, MEDIUM for projected sizes, extrapolated from the sample)
- Exiled Exchange 2 `main/src/shortcuts/Shortcuts.ts` (key sequence, modifier release, 10 ms release timer) and `HostClipboard.ts` (`POLL_DELAY` 48, `POLL_LIMIT` 500, `RESTORE_AFTER` 120, `isPoeItem` prefix `Item Class: `) (HIGH) https://github.com/Kvan7/Exiled-Exchange-2
- Exiled Exchange 2 `renderer/src/parser/Parser.ts` for the section keys the PoE2 parser handles (MEDIUM; constant values live in its data assets, not read here)
- egui 0.36.1 source: `Context::show_viewport_immediate` (`FnMut(&mut Ui, ViewportClass)`), `ViewportBuilder::{with_taskbar, with_position, with_window_level, with_monitor}`; egui CHANGELOG for 0.34 (viewport callback gets `Ui`), 0.35 (`with_monitor`), 0.38 released 2026-12-01 (HIGH) https://github.com/emilk/egui/blob/main/CHANGELOG.md
- egui issues referenced by the repo's own comments (#4451, #4446, #2537) and the hidden-window redraw issue (#5229) (MEDIUM, via search results, not opened individually)
- crates.io versions checked 2026-12-06: eframe/egui 0.38.0, image 0.25.10, image-webp 0.2.5, webp 0.3.1, poe_data_tools 4.0.1, image-extras 0.1.1 (HIGH)
- Repo reading: `src/overlay/chat.rs`, `src/overlay/win.rs` (clipboard, `send_chord`, monitor helpers, `foreground_is_game_or_overlay`), `src/overlay/hotkey.rs`, `src/skin/window.rs`, `tools/ff-art/`, `assets/poe2/manifest.toml`, `installer/package.sh`, `Cargo.toml`

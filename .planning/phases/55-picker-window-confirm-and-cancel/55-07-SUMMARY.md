---
phase: 55-picker-window-confirm-and-cancel
plan: 07
subsystem: overlay
tags: [picker, tooltip, art, uat-gap]
requires: [55-06]
provides:
  - "item picker drawn as the game's item tooltip (header plate per frame type, separators, centred lines, icon under the tooltip)"
  - "picker lines: cycles that wrap through Any, >= sliders for Quality / Sockets / Unidentified tier, Corrupted Any/No/Yes, Rarity operator and value zones"
  - "assets/poe2/tooltip/ (9 header plates x 3 pieces, 7 separators)"
affects: [55-HUMAN-UAT]
tech-stack:
  added: []
  patterns:
    - "picker window fitted to its lines with a Win32 move (bottom edge fixed); the viewport builder never changes"
key-files:
  created:
    - assets/poe2/tooltip/ (34 PNGs)
    - tests/fixtures/item-text/rare-gloves-corrupted.txt
    - tests/fixtures/item-text/rare-gloves-corrupted.expected.json
    - .planning/phases/55-picker-window-confirm-and-cancel/55-pick-corrupted.png
  modified:
    - src/picker/entries.rs
    - src/picker/state.rs
    - src/picker/spec.rs
    - src/overlay/picker_view.rs
    - src/overlay/app/picker_host.rs
    - src/overlay/app/picker_glue.rs
    - src/overlay/app.rs
    - src/overlay/screenshot.rs
    - src/overlay/win.rs
    - src/skin/textures.rs
    - src/skin/window.rs
    - assets/poe2/manifest.toml
    - tools/ff-art/GAME-SOURCES.md
    - tests/picker_pipeline.rs
    - tests/item_corpus.rs
    - tests/fixtures/item-text/README.md
    - CLAUDE.md
    - README.md
    - docs/screenshots/item-picker.png
key-decisions:
  - "The picker viewport stays opaque: eframe 0.36's wgpu painter only offers a transparent surface when the root window is transparent, and a scratch test showed a transparent child viewport drawn white on Windows even then (the opaque fallback the plan allows)."
  - "Because the window is opaque it is fitted to its lines: Win32 SetWindowPos resizes it when a slider opens or closes, its bottom edge fixed 260pt below the monitor centre, so the icon stays put and the tooltip grows upwards."
  - "Stack size and Waystone tier stay cycling ladders (decision 4); only Quality, Sockets and Unidentified tier get sliders (decision 10's 'slider right under it' applies to the slider lines)."
  - "`==` is drawn as `=` in the Rarity line."
  - "A slider line's click on an item without its own value (Unidentified tier on an identified item) goes to the smallest real stop (1)."
  - "Unidentified tier counts stackable Normal-rarity items as not gear-like (no line on a stack)."
  - "Verified corpus samples may name `author: ...` as their source; the gloves capture is `verified (author)`."
requirements-completed: [PWIN-01, PWIN-02, PWIN-03, PWIN-04, PWIN-05, PWIN-06]
duration: 40min
completed: 2026-12-07
---

# Phase 55 Plan 07: Picker redesign as a game item tooltip Summary

The item picker is now drawn like the game's item tooltip: the frame type's 4K header plate and separators extracted with ff-art, centred click-to-cycle lines with `Any` everywhere, `>=` sliders for Quality / Sockets / Unidentified tier, and the item icon under the tooltip.

## Commits

| Commit | What |
|--------|------|
| 5b35363 | feat: extract the tooltip headers and separators (manifest, `assets/poe2/tooltip/`, GAME-SOURCES.md) |
| 49ba586 | style: `cargo fmt` of the ff-art `raw` command (pre-existing drift, needed for a clean `cargo fmt --check`) |
| 9afd414 | feat: picker lines model, tooltip view, host sizing, skin art, `--pick-stage` targets, tests |
| cbb7258 | test: the author's corrupted gloves capture as a corpus sample |
| c3a3ab0 | docs: CLAUDE.md, README wording, the seven screenshots, the plan file |

## What changed, per decision

1. **Item Level removed**: `EntryId::ItemLevel`, its ladder and `--pick-stage itemlevel` are gone (an `itemlevel=1` stage is now a parse error).
2. **Quality / Sockets sliders**: `ChipKind::Slider` (`>=`, range from `grammar::slider_range`, real minimum 1, the stop left of it is Any). Click or right-click on the line toggles Any <-> the item's value; dragging to the left end is Any. A value beyond the editor's range (corrupted quality) widens the slider.
3. **Unidentified tier** always shown on Normal / Magic / Rare / Unique items that are not stacks, waystones or quest items; starts at the item's tier when unidentified, else Any.
4. **Cycles wrap** both ways (click next, right-click previous) and the off stage reads **Any** in dim grey. Base walks base -> class -> group -> Any (skipping Any while Defences is on, as before). Corrupted is always shown, Any -> No -> Yes (`Corrupted False` / `Corrupted True`), defaulting to Yes on a corrupted item. Stack size and Waystone tier keep their ladders.
5. **Rarity**: one line, two click zones; operator cycles `==` `!=` `<` `<=` `>` `>=` (drawn `=`, `!=`, ...), value cycles Normal -> Magic -> Rare -> Unique -> Any. Tautologies (`>= Normal`, `<= Unique`) still write no line. Every combination passes the grammar gate (`every_stage_passes_the_gate`).
6. Desecrated: not added.
7. **No frame / close button / stone box**: a near-black tooltip ground, header plate, separators, centred lines. Transparency: see Deviations (opaque fallback).
8. **Header** from the frame type: Normal / Magic / Gem / Currency / Quest single-line plates with the full name; Rare / Unique two-line plate (name, base) when identified with a name, single-line plate with the base when unidentified. Name colours from the frame table. The header's base line is the clickable Base line; one-line headers put the Base line right under the plate.
9. **Art**: 27 header pieces + 7 separators via 34 new manifest entries (`prefer_4k`, `trim`; separators cropped `[16, 3, 468, 12]`), 344 KB total, embedded as `Skin::tooltip`; size asserts added to `every_embedded_texture_decodes`. GAME-SOURCES.md lists what was extracted and what was not.
10. **Line order**: header, Rarity, Defences, separator, Quality / Sockets / Stack size / Waystone tier / Unidentified tier (slider under each slider line while not Any), separator, Corrupted (red when not Any), separator, Style (dropdown + the item's name drawn in that style via `ff_item_label`, unstyled text in the frame colour), Name, summary, Cancel / Confirm. Label grey 127, value 136 136 255, Any 80 grey; hover band and tooltips (`Click: next · Right-click: previous`, sliders `Click: Any / item value`).
11. **Icon** below the tooltip, centred, its top quarter covered; the fallback `?` tile for unknown bases.
12. Keys and behaviour unchanged (Escape / Enter only with picker focus, Alt+F4 = Cancel via `CancelClose`). The two fixes in `picker_host.rs` / `chat.rs` are untouched: the viewport is still only first created when `root_on_screen` was set at frame start, and the builder is constant every frame (`PICKER_SIZE` 420x600 as the creation size only; the real size is set with Win32).

## Deviations from Plan

### Transparency fallback (decision 7)

- **Found during:** Task "window".
- **Issue:** eframe 0.36's wgpu painter decides the surface alpha mode once, from the **root** viewport's `transparent` flag, and paints immediate viewports with a `[0,0,0,0]` clear. A scratch eframe 0.36.1 program (`scratchpad/transp`) showed: root opaque -> the transparent child viewport is black; root transparent -> the child's transparent area is **white**, not see-through. Making the root transparent would also re-open the defects the overlay avoids by design (egui #4451 / #4446).
- **Fix:** the opaque fallback the plan names. No `with_transparent` anywhere; the picker paints its own ground (`WINDOW_GROUND` 24 24 28 around the icon, the tooltip plate over it). To avoid a large opaque slab, the window is fitted to its lines: `picker_size()` is computed every frame and `win::move_window` (new, SetWindowPos without hide or activation) resizes it when it changes, bottom edge fixed (`skin::window::bottom_anchored_rect_px`, tested).

### Other

- **[Rule 3] `cargo fmt` drift in `tools/ff-art/src/main.rs`** from the previous ff-art commit: formatted in its own `style(55-07)` commit so `cargo fmt --check` is clean.
- **[Rule 1] `picker_view` Rarity zones overlapped** (the widened `=` zone ran into the value zone): zones now meet halfway between operator and value; covered by `rarity_zones_step_the_operator_and_the_value`.
- **Corpus test**: `tests/item_corpus.rs` accepted only `https://` sources for verified samples; it now also accepts `author: ...` so the gloves capture could be `verified (author)` as the plan asked.

## Tests

- `picker::entries` / `picker::state` rewritten for the new kinds (wrapping cycles, sliders, Corrupted Any/No/Yes, six operators, Rarity value Any, line order).
- `overlay::picker_view`: frame types and colours over the corpus, header kinds, row order, slider row shows only while not Any (height changes by `SLIDER_H`), tooltip covers a quarter of the icon, line click / right-click for Base, Defences, Quality, Corrupted, the header Base line, Rarity operator / value zones (both buttons), slider drag to Any, Escape / Enter, buttons, name typing / Escape in the field, style dropdown.
- `tests/picker_pipeline.rs`: defaults per sample (Corrupted always present, Unidentified tier on gear-like items), every position of every line passes the gate, every line wraps back both ways, session sweep + byte-exact cancel, no-condition state never written, degenerate numbers.
- Session coverage unchanged (`tests/picker_session.rs`, `picker_glue` / `picker_host` app tests updated only where the PickEdit API changed).
- `cargo fmt --check` clean, `cargo build` no warnings, `cargo test --locked` green (full run). `cargo clippy --all-targets` reports only warnings that predate this plan (the repo is not clippy-clean; the one new warning in `state.rs` was fixed).

## Screenshots (panel mode over RULES, clean temp filter so Confirm is live)

- `C:\Users\jonat\Repositories\poe2_myfilter\.planning\phases\55-picker-window-confirm-and-cancel\55-pick-armour.png` (Hate Pelt, two-line Rare plate, Quality / Sockets sliders)
- `C:\Users\jonat\Repositories\poe2_myfilter\.planning\phases\55-picker-window-confirm-and-cancel\55-pick-currency.png` (Divine Orb, Currency plate, Base line under it, no Rarity)
- `C:\Users\jonat\Repositories\poe2_myfilter\.planning\phases\55-picker-window-confirm-and-cancel\55-pick-waystone.png` (Desolate Route, Waystone tier ladder)
- `C:\Users\jonat\Repositories\poe2_myfilter\.planning\phases\55-picker-window-confirm-and-cancel\55-pick-unidentified.png` (unidentified magic Sapphire Ring, Unidentified tier slider at 4)
- `C:\Users\jonat\Repositories\poe2_myfilter\.planning\phases\55-picker-window-confirm-and-cancel\55-pick-fallback-icon.png` (Ancient Relic, fallback tile)
- `C:\Users\jonat\Repositories\poe2_myfilter\.planning\phases\55-picker-window-confirm-and-cancel\55-pick-corrupted.png` (Rift Grip gloves, Corrupted: Yes in red)
- `C:\Users\jonat\Repositories\poe2_myfilter\docs\screenshots\item-picker.png` (the gloves with style S, showing the label preview)

## Not done / for the live check

- The real picker window (Win32 resize on slider open/close, the bottom-anchored placement, the opaque ground over the game) cannot be seen in screenshot mode; it belongs on the author's in-game UAT list with the existing `55-HUMAN-UAT.md` items.
- The header plate's middle tiles are clipped at the right cap; at 420pt this shows no seam in the renders, but other DPI scales were not checked.

## Self-Check: PASSED

- FOUND: assets/poe2/tooltip/header_rare_left.png, separator_quest.png (34 files)
- FOUND: tests/fixtures/item-text/rare-gloves-corrupted.txt / .expected.json
- FOUND: 55-pick-corrupted.png and the six re-shot PNGs
- FOUND commits: 5b35363, 49ba586, 9afd414, cbb7258, c3a3ab0

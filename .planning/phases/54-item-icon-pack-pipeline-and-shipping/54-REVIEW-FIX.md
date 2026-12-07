---
phase: 54-item-icon-pack-pipeline-and-shipping
fixed_at: 2026-12-06T00:00:00Z
review_path: .planning/phases/54-item-icon-pack-pipeline-and-shipping/54-REVIEW.md
iteration: 1
findings_in_scope: 5
fixed: 5
skipped: 0
status: all_fixed
---

# Phase 54: Code Review Fix Report

**Fixed at:** 2026-12-06
**Source review:** .planning/phases/54-item-icon-pack-pipeline-and-shipping/54-REVIEW.md
**Iteration:** 1

**Summary:**
- Findings in scope: 5 (Warnings; Info findings out of scope)
- Fixed: 5
- Skipped: 0

Verification after all fixes: `cargo fmt --check`, `cargo test --locked` (all suites green,
lib 1968 passed) and `cargo test -p ff-art` (21 passed).

Worktree note: this run worked directly on the assigned worktree branch
`worktree-agent-a7cbe79985cb760a2`, as the run instructions require. No nested review-fix worktree
or temp branch was made, so no recovery sentinel was written and there was nothing to clean up.

## Fixed Issues

### WR-01: WebP blob is fully decoded before its dimensions are checked

**Files modified:** `src/item_icons/mod.rs`
**Commit:** 075a50a
**Applied fix:** `ItemIcons::rgba` now decodes through `image::ImageReader` with `Limits` set
from the table entry (`max_image_width/height` = `w_px/h_px`, `max_alloc` = `w*h*8`). image 0.25's
WebP decoder uses the default `set_limits`, which checks the header dimensions before decoding, so
an oversized blob is refused without allocating for it. The check after decoding stays, for
smaller-than-declared images. New test `blob_larger_than_its_entry_is_refused`: a valid 256x256
WebP in a 64x64 entry gives `None`, and its neighbours still decode.

### WR-02: Anchor check runs before failed icons are removed

**Files modified:** `tools/ff-art/src/items.rs`
**Commit:** 9b7d316
**Applied fix:** `check_anchors` runs again right after `remove_failed_icons`, before the count
checks, so a lost Chaos/Divine/Exalted Orb fails before anything is written. The early check
stays, so a bad run still stops before the slow encode. New test
`anchor_lost_to_a_failed_icon_fails_the_check`.

### WR-03: An unreadable previous index silently disables the drop guard

**Files modified:** `tools/ff-art/src/items.rs`
**Commit:** 8ed6060
**Applied fix:** New `previous_counts(index_path, accept_drop)`. A missing index returns `None`.
An index that cannot be read or parsed is an error ("... (use --accept-drop to skip the drop
check), nothing written"). With `--accept-drop` it prints a warning and skips the drop check.
New test `previous_index_absent_or_unusable`. It uses a folder under `std::env::temp_dir()`
because ff-art has no `tempfile` dev-dependency, and I did not want to change the lockfile.

### WR-04: First row without art shadows a later same-name row that has art

**Files modified:** `tools/ff-art/src/items.rs`
**Commit:** 6fa8e33
**Applied fix:** `build_records` first collects the names that have art in at least one row. An
art-less row of such a name is counted as a duplicate and never claims the name, so the first row
*with art* wins. A name is counted as `no_art` once, and only when none of its rows has art. The
doc comment is updated. New test
`art_less_first_row_does_not_shadow_a_later_row_with_art`. On the real install this changed
nothing: kept bases stay 4637 and the index is byte-identical apart from what WR-05 changed.
**Status:** fixed: requires human verification (logic change to the dedupe rule).

### WR-05: Shared art is stretched to each footprint, distorting one of them

**Files modified:** `tools/ff-art/src/items.rs`, `assets/poe2/items/item-icons.pack`,
`assets/poe2/items/item-icons.json`, `.planning/phases/54-item-icon-pack-pipeline-and-shipping/54-contact-sheet.png`
**Commits:** 60a2217 (code), f6cf307 (regenerated pack, index and contact sheet)
**Applied fix:** New `fit_resize`, used in place of the plain resize. Art within
`ASPECT_TOLERANCE` (4 %) of its footprint's aspect is stretched to fill it exactly, as before.
Anything further off is scaled uniformly to fit inside `cells * 64` and centred on a transparent
canvas. The 64 px per cell footprint sizing is unchanged. The run report now prints
`fitted icons: N` and lists each fitted art file. New test `fit_keeps_aspect_and_centres`.

Decision (author unavailable): I chose the tolerance after a first scout run with exact matching.
That run letterboxed 413 icons, but about 360 of them were game art a few pixels off whole cells
(e.g. 212x316 for 2x3, 212x420 for 2x4, 108x316 for 1x3), all within 3 %. Letterboxing those would
leave a 1-2 px band on hundreds of icons for no visible gain, so they keep the old exact fill.
With the 4 % tolerance, 56 of 2670 icons (2 %) are fitted. These are real distortions, for
example:
- 316x212 art in 1x2 slots (18)
- round 212x212 Focus art in 2x3 slots (10)
- 108x420 art in 2x4 slots (10)
- 156x312 Heist art in 1x1 slots (2)

I checked the new contact sheet: the round foci are round.
**Status:** fixed: requires human verification (look at the fitted icons on the paged contact
sheets).

**Pack regeneration (after WR-04 and WR-05):** I ran `cargo ff-art items` twice against the
default Steam install (read-only), and both runs gave byte-identical files.
- bases 4637 (unchanged), unique icons 2670 (unchanged), no art 0, duplicates 438, empty names 421
- pack 10,820,754 bytes (was 10,957,656), index 950,150 bytes (size unchanged)
- build id `606dd199ebca099f`
- `ITEM-ICONS-NOTICE.txt` unchanged

`54-contact-sheet.png` is replaced by the new review sheet. I re-rendered `54-icon-gallery.png`
with the item-4 command from 54-HUMAN-UAT.md, using fresh `FERRISFILTER_HOME` and
`FERRISFILTER_GAME_DIR` folders under `%LOCALAPPDATA%\Temp`. The result is byte-identical to the
committed one, because none of the gallery's nine icons is a fitted one, so there was no gallery
commit.

---

_Fixed: 2026-12-06_
_Fixer: Claude (gsd-code-fixer)_
_Iteration: 1_

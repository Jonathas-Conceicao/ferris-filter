---
phase: 54-item-icon-pack-pipeline-and-shipping
reviewed: 2026-12-06T00:00:00Z
depth: standard
iteration: 2
files_reviewed: 23
files_reviewed_list:
  - .gitattributes
  - .github/workflows/ci.yml
  - .github/workflows/release.yml
  - Cargo.toml
  - installer/ferrisfilter.iss
  - installer/package.sh
  - installer/portable-readme.txt
  - installer/verify-icons.sh
  - installer/verify-icons.test.sh
  - src/item_icons/format.rs
  - src/item_icons/mod.rs
  - src/lib.rs
  - src/locations.rs
  - src/overlay/app.rs
  - src/overlay/icon_gallery.rs
  - src/overlay/mod.rs
  - src/overlay/screenshot.rs
  - src/skin/item_icon.rs
  - src/skin/mod.rs
  - tests/item_icons_pack.rs
  - tools/ff-art/Cargo.toml
  - tools/ff-art/src/items.rs
  - tools/ff-art/src/main.rs
findings:
  critical: 0
  warning: 0
  info: 12
  total: 12
status: clean
---

# Phase 54: Code Review Report (re-review after WR-01..WR-05 fixes)

**Reviewed:** 2026-12-06
**Depth:** standard
**Files Reviewed:** 23
**Status:** clean

## Narrative Findings (AI reviewer)

## Summary

Re-review of the fix commits 075a50a, 9b7d316, 8ed6060, 6fa8e33, 60a2217 and f6cf307 (diff
`83d0388..HEAD`: `src/item_icons/mod.rs`, `tools/ff-art/src/items.rs`, the regenerated pack,
index and contact sheet). Everything else in scope is unchanged since the first review.
`cargo test -p ff-art` (21 passed), `cargo test --lib item_icons` (23 passed) and
`cargo test --test item_icons_pack` (5 passed) are green with the regenerated pack.

All five warnings are fixed correctly:

- **WR-01:** checked against the image 0.25.10 / image-webp 0.2.4 sources. `ImageReader::decode`
  calls `limits.reserve(decoder.total_bytes())` and then the default `set_limits`
  (`check_dimensions`) before `DynamicImage::from_decoder`. `WebPDecoder::new` only parses chunk
  headers; the pixel buffers (`decoder.rs:687, 809, 816, 840, 870`) are allocated in
  `read_image`, after those checks. An oversized header is refused before allocation. The
  post-decode size compare stays for smaller-than-declared blobs. `max_alloc = w*h*8` cannot
  overflow (u16 inputs in u64).
- **WR-02:** `check_anchors` runs again inside the `failed.any()` branch, after
  `remove_failed_icons` and before `previous_counts` / `check_counts` / any write. Correct.
- **WR-03:** `previous_counts` returns `None` only for `NotFound`. Any other read or parse failure
  is an error, or a warning when `--accept-drop` is given. That is consistent with
  `check_counts`, which skips the drop check under `--accept-drop` anyway.
- **WR-04:** an art-less row of a name in `has_art` is counted as a duplicate before it can claim
  `seen`. A name with no art in any row reaches `seen.insert` once and is counted `no_art` once.
  I traced the test (`duplicates 3, no_art 1`) by hand and it holds. Class tallies still come
  only from kept rows.
- **WR-05:** `fit_resize` keeps the exact-fill path within the 4 % tolerance. Outside it, the
  scaled size is clamped to `1..=w` / `1..=h`, so `(w - nw) / 2` cannot underflow. Rounding to
  the full box falls back to a plain fill.

No new blocker or warning. The three new Info items below are small precision and ordering
details. The nine Info items from the first review are still open, because those lines were not
touched. They are carried over in short form.

## Info

### IN-10: `overlay` blends instead of copying, so it shifts letterboxed edge colours by one step

**File:** `tools/ff-art/src/items.rs:421-427`
**Issue:** `image::imageops::overlay` alpha-blends each pixel onto the transparent canvas through
`Rgba::blend` (f32 maths, truncating `NumCast` back to u8; image 0.25.10 `color.rs:868-927`).
Over a zero-alpha background this is meant to be an identity. A float32 emulation of that code
path changes about 5 % of colour values on semi-transparent pixels by -1 (alpha stays exact).
It is visually negligible, but the 56 fitted icons get slightly different edge pixels than the
plain-resize path would give.
**Fix:** The canvas is fully transparent, so copy instead of blending:
`image::imageops::replace(&mut canvas, &small, x, y);`

### IN-11: The WR-01 test passes without the decoder limits

**File:** `src/item_icons/mod.rs:571-608` (test `blob_larger_than_its_entry_is_refused`)
**Issue:** `blob_larger_than_its_entry_is_refused` puts a 256x256 blob in a 64x64 entry. The old
post-decode dimension compare already returns `None` for that, so the test would pass if the
`Limits` were removed. It does not pin the property the fix adds: refusal before allocation.
**Fix:** Also assert on the reader itself, e.g. build the same `ImageReader` with those limits
and check that `decode()` returns `Err(ImageError::Limits(_))`. That error is only produced by
the limits path.

### IN-12: An unusable previous index is reported only after the full encode

**File:** `tools/ff-art/src/items.rs:669`
**Issue:** `previous_counts` runs after encoding about 2,700 icons (step 3). A corrupt
`item-icons.json` without `--accept-drop` fails only after that slow step, even though nothing in
it depends on the encode. Nothing is written, so the behaviour is still correct.
**Fix:** Call `previous_counts(&index_path, opts.accept_drop)?` right after `build_records` /
the first `check_anchors`, and pass the result to `check_counts` later.

### Carried over from iteration 1 (unchanged code, still open)

- **IN-01** `src/item_icons/format.rs:117`, `src/item_icons/mod.rs:229-236`: no upper bound on
  the header icon count. Fix: cap it, e.g. `count <= 100_000`.
- **IN-02** `src/item_icons/format.rs:154-169`: `write_pack` accepts entries that `decode_table`
  rejects (empty or oversized blobs, 0 or >1024 px). Fix: return `Err` from `write_pack` for the
  same conditions.
- **IN-03** `src/item_icons/mod.rs:226`: the pack body is not integrity-checked (lazy by
  design). The build id only covers the header and index.
- **IN-04** `tools/ff-art/src/items.rs:705-712`: a failed write leaves `.tmp` files behind, and
  the pack/index pair is not replaced atomically. Fix: remove the temp files on error or
  git-ignore `*.tmp`.
- **IN-05** `tools/ff-art/src/items.rs:221-249`: `remove_failed_icons` does not recompute the
  class default footprints. Fix: recompute the tallies from the final `bases`.
- **IN-06** `src/skin/item_icon.rs:18, 117-120`: the 64-entry LRU thrashes when one frame paints
  more than 64 icons, which matters for Phase 55's grid.
- **IN-07** `src/overlay/icon_gallery.rs:136-138`: the load warning is drawn for one frame only.
  Fix: store it in `IconGallery`.
- **IN-08** `src/skin/item_icon.rs:274-288`: an `if let` makes the assertion conditional, and the
  class-default branch is never tested with a non-2x2 class.
- **IN-09** `installer/verify-icons.sh:17-42`, `installer/verify-icons.test.sh:18`: only the
  header is checked (no `icon_count` / minimum size check), the test calls the script by a path
  relative to the working directory, and there is no `"format": 2` case.

---

_Reviewed: 2026-12-06_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_

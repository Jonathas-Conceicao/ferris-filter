# Phase 51: Spikes and Item Sample Corpus - Context

**Gathered:** 2026-12-06
**Status:** Ready for planning

<domain>
## Phase Boundary

Settle whether the picker can be a second centred OS window (egui immediate viewport) and seed
the item-text corpus that Phase 52's parser is built against. Record what is known about Ctrl+C on
ground items. No user-facing feature ships from this phase; the spike code is debug-only and is
removed (or absorbed) in Phase 55.

</domain>

<decisions>
## Implementation Decisions

### Window spike: fully automated, no human in the loop
- The author will NOT interact during the autonomous run. The spike must reach a go / no-go by
  itself. Anything only a human can see (the look over the live game, focus feel) goes to the
  end-of-milestone manual list, not into this phase's gate.
- Shape: a debug-only flag `ff --spike-picker` (compiled out of release, like `--screenshot`) that
  opens a bare immediate viewport (`show_viewport_immediate`), finds its HWND (EnumWindows by our
  pid + title), centres it with physical-pixel `SetWindowPos` on the target monitor, and then
  self-checks and exits with a report: window exists, extended styles (topmost, no-activate,
  tool window = no taskbar entry), the foreground window did not change to it, its rect is centred
  on the target rect within 1 px, it repaints (frame counter advances) while the root window is
  shown. Exit code 0 = go.
- Run the self-check at the machine's current DPI; the centring math is a pure function
  (`center_rect_px`) unit-tested for 100 / 125 / 150 / 200% and multi-monitor offsets.
- With the game not running, centre on the primary monitor's work area (same rule as the dock).
- Verdict recorded in `51-SPIKE.md`: GO (viewport) or NO-GO (draw the picker inside the docked
  window). Either way Phase 55 writes the picker view against `&mut Ui` so it can be re-hosted.
- If the viewport cannot be made to pass the automated checks within the phase, record NO-GO and
  move on; do not spend the phase fighting it.

### Item sample corpus
- `tests/fixtures/item-text/*.txt`, one item per file, CRLF line endings kept (a `.gitattributes`
  entry so git never normalises them).
- Seeded from the Exiled Exchange 2 parser fixtures / samples researched in
  `.planning/research/FEATURES.md` (normal / magic / rare / unique gear, shield, unidentified rare,
  magic charm, waystone, tablet, uncut gem, meta gem) plus reconstructed ones for the categories
  without a verified sample.
- `tests/fixtures/item-text/README.md` lists each file as `verified (source)` or
  `reconstructed`, and lists the categories the author should capture in game (currency, rune,
  soul core, flask, jewel, relic, quest item, unidentified with and without a tier line, waystone,
  skill gem, uncut gem, socketed item, corrupted item), with how to capture (hover, Ctrl+C, paste
  into a file).
- Each sample has an expected-values sidecar (or a table in a test) so Phase 52 has an oracle.

### Ground-label Ctrl+C
- Not checkable without the author. Record it as unknown in `51-SPIKE.md` and in the end-of-run
  manual list; the docs (Phase 56) say picking works from inventory, stash and item tooltips, with
  ground labels to be confirmed.

### Claude's Discretion
- Exact report format of the spike, file names of samples, the sidecar format.

</decisions>

<code_context>
## Existing Code Insights

See `.planning/research/STACK.md` (viewport API in eframe 0.36.1), `ARCHITECTURE.md` (spike
gate), `PITFALLS.md` (#12 second window), `FEATURES.md` (samples).

### Reusable Assets
- `src/overlay/win.rs` (Win32 helpers, `find_game_window`, window rect), `src/skin/window.rs`
  (monitor-aware docking math, DPI), `src/overlay/screenshot.rs` (debug-only flag pattern, temp-only
  guards).

### Integration Points
- `src/bin/ff.rs` / `overlay::launch()` argument parsing for the debug flag.

</code_context>

<specifics>
## Specific Ideas

- The author: "if this works for your testing without human interaction fine, if not you can
  either cut or rethink this step".

</specifics>

<deferred>
## Deferred Ideas

- Visual check of the picker window over the live game (end-of-milestone manual list).

</deferred>

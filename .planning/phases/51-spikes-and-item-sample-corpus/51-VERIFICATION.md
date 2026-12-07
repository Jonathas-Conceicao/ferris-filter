---
phase: 51-spikes-and-item-sample-corpus
verified: 2026-12-06T22:30:00Z
status: passed
score: 4/4 success criteria verified for everything code can check (live 150/200% DPI and ground-label Ctrl+C go to the author)
overrides_applied: 0
deferred:
  - truth: "the docs say where picking works (inventory / stash / tooltips; ground labels as verified or pending)"
    addressed_in: "Phase 56"
    evidence: "56-CONTEXT.md: 'CLAUDE.md: rows / notes for ... where picking works (inventory / stash / tooltips; ground labels as verified or pending)'. The picking feature itself does not exist until Phases 53-55, so there is nothing user-facing to document yet; 51-SPIKE.md and tests/fixtures/item-text/README.md already record the ground label as unknown."
human_verification:
  - test: "Run `ff --spike-picker` (folder variables pinned to temp folders) with PoE2 in windowed-fullscreen"
    expected: "A bare centred window appears over the live game and the run exits 0"
    why_human: "The game was not running on the build machine; the game-monitor path was never exercised live"
  - test: "Run the spike with the game on a monitor at 150% and 200% scale (125% optional)"
    expected: "The picker is centred on that monitor and sized correctly"
    why_human: "Roadmap SC1 names 100/150/200%; only 100% was exercised live, 125/150/200% are covered by center_rect_px unit tests only"
  - test: "While the spike window is up, look at the taskbar and hold Alt+Tab"
    expected: "No taskbar entry and no Alt+Tab entry for the picker"
    why_human: "The no-taskbar check reads back bits the spike itself set (51-REVIEW WR-01); an egui re-show was measured to drop WS_EX_TOOLWINDOW"
  - test: "Watch focus when the picker appears, then click into it; watch the first frame"
    expected: "Game keeps focus on appearance; a click gives the picker keyboard focus; no objectionable flash"
    why_human: "Focus feel and visual flash are not observable from code"
  - test: "In game, hover an item's ground label (with and without Alt), press Ctrl+C, paste into a text box"
    expected: "Record whether item text is copied, for the Phase 56 docs"
    why_human: "SPIKE-03: needs the author at the game; currently recorded as unknown"
  - test: "Capture plain Ctrl+C text for the 14 kinds on the capture list in tests/fixtures/item-text/README.md and check the line endings"
    expected: "Real samples replace the reconstructions; clipboard text is CRLF as the corpus assumes"
    why_human: "Needs the game; 15 of 36 samples are reconstructions and the plain Ctrl+C shape is unverified"
  - test: "Read decision OD-1 in 51-SPIKE.md (WS_EX_NOACTIVATE not required; 'picker is not foreground' is the check)"
    expected: "The author accepts the deviation from CONTEXT's 'no-activate' wording"
    why_human: "Design decision needing the author's nod"
---

# Phase 51: Spikes and Item Sample Corpus Verification Report

**Phase Goal:** The open technical unknowns are settled and the parser has real item text to be built against
**Verified:** 2026-12-06T22:30:00Z
**Status:** human_needed
**Author UAT:** the author's UAT (51-HUMAN-UAT.md) passed on 2026-12-07 (skipped: item 4, other monitors / scales).
**Re-verification:** No, initial verification

Source of the contract: the v0.8.0 `ROADMAP.md` / `REQUIREMENTS.md` are not on
`milestone/v0.8.0-item-picker` (they were committed as d067449 / ed65c64 on
`milestone/v0.8.0-milestone`, which this branch does not contain). They were read
from commit d067449.

## Goal Achievement

### Observable Truths (Roadmap Success Criteria)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | A throwaway debug build shows a second centred, always-on-top, non-activated window over the game at 100/150/200% DPI, or the attempt is ruled out, and a written go / no-go says where the picker is drawn | VERIFIED (live part), 150/200% and over-the-game to human | `src/overlay/spike_picker.rs` (709 lines) uses `show_viewport_immediate`, asserts `ViewportClass::Immediate`, finds its HWND, places with `SetWindowPos` via `center_rect_px`, 8 hard checks, exit 0/1/2. Gated `#[cfg(debug_assertions)]` on the module and the dispatch in `overlay::launch()`. I re-ran it with temp folder pins: all 8 PASS, `verdict GO`, exit 0, temp folders left empty. `51-SPIKE.md` has one `**Verdict:** GO` line saying Phase 55 hosts an immediate viewport (fallback: `&mut Ui` view re-hosted in the dock). `center_rect_px` unit tests at 100/125/150/200%, negative origin, taskbar monitor: 9/9 pass. Only 100% DPI was live and the game was not running. |
| 2 | `tests/fixtures/item-text/` holds item-text samples with CRLF kept, seeded from the researched Exiled Exchange 2 samples | VERIFIED | 36 `.txt` + 36 `.expected.json`; `.gitattributes` line 13 `tests/fixtures/item-text/*.txt -text`; `git ls-files --eol`: 35 `i/crlf w/crlf attr/-text`, 1 `i/none` (the intentionally empty negative); `od -c` shows `\r\n`. 21 samples verified from Kvan7/Exiled-Exchange-2 `items.ts` at a pinned commit (sidecar `source` URLs). `tests/item_corpus.rs` 7/7 pass (CRLF only, sidecars, README provenance, headers vs sidecars, gitattributes, category coverage). |
| 3 | A list names every category still needing a real in-game capture (currency, rune / soul core, flask, jewel, relic, quest item, unidentified with and without a tier, waystone, gems, socketed, corrupted) | VERIFIED | `tests/fixtures/item-text/README.md` "Capture in game": 14 items covering every listed category (rune and soul core separately, skill gem and uncut gem separately, plus the ground label) with how-to (hover, Ctrl+C, paste, keep CRLF, add a sidecar). Also HUMAN-UAT item 7. |
| 4 | Whether Ctrl+C on a hovered ground item copies is recorded and the docs say where picking works accordingly | VERIFIED (recorded as unknown), docs part deferred to Phase 56 | `51-SPIKE.md` "Ground-label Ctrl+C: Status: unknown", README capture item 14, HUMAN-UAT item 6. No picking feature exists yet; 56-CONTEXT.md commits CLAUDE.md to "where picking works (inventory / stash / tooltips; ground labels as verified or pending)". |

**Score:** 4/4 (with the human and deferred parts above)

### Deferred Items

| # | Item | Addressed In | Evidence |
|---|------|-------------|----------|
| 1 | User docs say where picking works | Phase 56 | 56-CONTEXT.md CLAUDE.md bullet quoted in frontmatter |

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `src/overlay/spike_picker.rs` | debug-only window spike | VERIFIED | substantive, wired through `overlay::launch()` `--spike-picker`, 3 verdict unit tests pass |
| `src/skin/window.rs` `center_rect_px` | pure centring math | VERIFIED | used by the spike (line 224), 9 tests pass |
| `src/overlay/win.rs` wrappers | ChildWindow, readbacks, EX_* | VERIFIED | used by the spike; smoke tests pass |
| `tests/fixtures/item-text/*.txt` + sidecars + README | CRLF corpus with oracles | VERIFIED | 36 + 36 + README |
| `tests/item_corpus.rs` | parser-free guard | VERIFIED | 7/7, rustfmt clean |
| `51-SPIKE.md` | written go / no-go | VERIFIED | GO, plus Phase 53/55 notes (keep root shown, never use egui visibility for the picker, re-apply tool-window style) |
| `CLAUDE.md` | fixtures row, spike note | VERIFIED | `tests/fixtures/item-text/` row; `--spike-picker` note in the `ff` row |

### Key Link Verification

| From | To | Via | Status |
|------|----|-----|--------|
| `overlay::launch()` | `spike_picker::run()` | `--spike-picker` arg, `#[cfg(debug_assertions)]` | WIRED |
| `spike_picker` | `center_rect_px` | expected rect for the centred check and placement | WIRED |
| `spike_picker` | `win.rs` wrappers | HWND lookup, style readback, foreground | WIRED |
| corpus README | sample files | `readme_lists_every_sample_with_matching_provenance` test | WIRED |
| Spike findings | Phase 55 | 4884c75 adds them to 55-CONTEXT.md | WIRED |

### Data-Flow Trace (Level 4)

Not applicable: no user-facing component renders dynamic data in this phase.

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Full suite | `cargo test --locked` (target dir outside repo) | lib 1935 passed, every integration test binary ok, exit 0 | PASS |
| Corpus + isolation guard | `cargo test --locked --test item_corpus --test isolation_guard` | 7 + 6 passed | PASS |
| Centring / spike / win tests | `cargo test --locked --lib -- center_px spike_picker win::` | 21 passed | PASS |

### Probe Execution

| Probe | Command | Result | Status |
|-------|---------|--------|--------|
| Window spike | `FERRISFILTER_HOME=<temp> FERRISFILTER_GAME_DIR=<temp> ff.exe --spike-picker` (debug build) | 8 PASS lines, `verdict GO`, exit 0; same info results as 51-SPIKE.md (toolwindow lost after egui re-show, 8 frames/s with root hidden); temp folders untouched | PASS |

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
|-------------|-------------|-------------|--------|----------|
| SPIKE-01 | 51-01, 51-03 | Debug spike proves or rules out a second centred, topmost, non-activated viewport at 100/150/200% with a written go / no-go | SATISFIED (live 150/200% to human) | Truth 1 |
| SPIKE-02 | 51-02 | CRLF corpus seeded from EE2 samples, categories needing capture listed | SATISFIED | Truths 2, 3 |
| SPIKE-03 | 51-03 | Ground-item Ctrl+C recorded (check queued for the author); docs describe where picking works | SATISFIED (recorded unknown; docs deferred to Phase 56) | Truth 4 |

Note: the plans' `requirements-completed` fields list CONTEXT decision ids
(D-01.., OD-..) rather than SPIKE-01..03. No orphaned requirement: all three
SPIKE ids are covered above.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| phase source files | - | TBD / FIXME / XXX / TODO | - | none found |
| `spike_picker.rs` | - | `topmost` / `no-taskbar` hard checks read back bits the spike set itself | Info | Acknowledged (51-REVIEW WR-01), compensated by the info re-show step and HUMAN-UAT items 2 and 11 |
| `tests/fixtures/item-text/README.md` | Credits | MIT copyright line kept, but not the MIT permission notice text | Warning | MIT asks that the notice go with "substantial portions"; short fixture excerpts are arguably not that, but adding the full notice (or a LICENSE file in the folder) is cheap. Worth settling in the Phase 56 credits pass |
| planning | - | v0.8.0 ROADMAP.md / REQUIREMENTS.md missing on this branch | Warning | The SPIKE checkboxes and traceability table cannot be ticked here; merge `milestone/v0.8.0-milestone` (d067449) into this branch or move them over |

### Human Verification Required

1. **Picker over the live game:** run the spike with PoE2 in windowed-fullscreen; a bare centred window appears over the game, exit 0.
2. **Multi-DPI:** run with the game on a 150% and a 200% monitor; picker centred and sized correctly.
3. **No taskbar / Alt+Tab entry** while the spike window is up.
4. **Focus feel and first frame:** game keeps focus, a click gives the picker focus, no objectionable flash.
5. **Ground label Ctrl+C:** hover a ground label (with and without Alt), Ctrl+C, paste; record the result for the Phase 56 docs.
6. **Real captures:** the 14 kinds on the README capture list, plain Ctrl+C; confirm CRLF.
7. **OD-1 nod:** accept "not foreground" in place of `WS_EX_NOACTIVATE`.

(These match 51-HUMAN-UAT.md items 1-9 and 11; item 10 is not needed since the verdict is GO.)

### Gaps Summary

No blocking gaps. Everything code can check is in place and I reproduced it:
the spike runs and gives GO, the corpus is byte-exact CRLF with oracles and a
capture list, and the full test suite is green. What is left is in-game and
visual: 150/200% DPI live, the picker over the real game, the ground-label
Ctrl+C answer, and real captures. Two warnings to settle outside this phase:
the v0.8.0 roadmap and requirements are missing from this branch, and the EE2
MIT notice is only partly reproduced.

---

_Verified: 2026-12-06T22:30:00Z_
_Verifier: Claude (gsd-verifier)_

---
phase: 54-item-icon-pack-pipeline-and-shipping
plan: 03
subsystem: installer
tags: [installer, release, ci, item-icons]
requires: ["54-01", "54-02"]
provides:
  - "installer/verify-icons.sh and its test"
  - "tests/item_icons_pack.rs guard"
  - "icon pack shipped by installer and zip"
key-files:
  created:
    - tests/item_icons_pack.rs
    - installer/verify-icons.sh
    - installer/verify-icons.test.sh
  modified:
    - installer/ferrisfilter.iss
    - installer/package.sh
    - installer/portable-readme.txt
    - .github/workflows/release.yml
    - .github/workflows/ci.yml
requirements-completed: [ICON-02]
completed: 2026-12-06
---

# Phase 54 Plan 03: Shipping and guarding the item icon pack Summary

The installer and portable zip now carry item-icons.pack, item-icons.json and ITEM-ICONS-NOTICE.txt beside ff.exe, and cargo test, package.sh, release.yml and ISCC all fail when any of them is missing or inconsistent.

## Commits
- 21bf0d2: Rust guard, verify-icons.sh, its test cases
- c1c7965: .iss Source lines, package.sh, portable readme, release.yml and ci.yml steps

## Verification
- `cargo test --test item_icons_pack --test isolation_guard`: 6 + 5 pass.
- `bash installer/verify-icons.test.sh`: 9 PASS (1 good + 8 bad), `all cases passed`; `verify-icons.sh assets/poe2/items` prints `ok: ... (build 5746d1c4a38aa18b)`. `release-check.test.sh` still passes.
- Local package.sh with `FF_SKIP_INSTALLER=1`: zip lists all six names. With the notice temporarily moved away, package.sh exited 1 (restored, tree clean for assets/).
- ISCC 6 was available (`%LOCALAPPDATA%\Programs\Inno Setup 6`): a full package.sh run compiled the setup.exe with the three Source lines. setup.exe never run; `dist/` deleted.
- .iss has no non-ASCII bytes; no `skipifsourcedoesntexist`.

## Deviations
- A dummy file stood in for ff.exe in the package.sh runs (package.sh only copies it), so the full release build was not needed locally. The setup.exe from that run is not a real release.
- Plan's `cargo test --locked`/`cargo fmt --check` over the whole tree were not run here because plan 54-04 is editing src/ concurrently; only my own files were checked (`rustfmt --check` ok).
- During editing a Python escape mangled `\a` in the .iss into a BEL byte; found and fixed before commit.

## Decisions
- verify-icons.sh does not recompute the content hash (the Rust guard does that in cargo test); it checks magic, format, header build id vs JSON build id, format 1 in JSON and the credit line.
- package.sh runs verify-icons.sh before `rm -rf dist` so a bad pack fails fast.

## Known Stubs
None.

## Self-Check: PASSED

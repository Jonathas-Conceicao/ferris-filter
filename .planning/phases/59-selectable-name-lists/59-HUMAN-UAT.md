---
status: partial
phase: 59-selectable-name-lists
source: [59-VERIFICATION.md, 59-REVIEW-FIX.md]
started: 2026-12-11T00:00:00Z
updated: 2026-12-11T00:00:00Z
---

## Current Test

[awaiting human testing]

## Tests

### 1. Select and copy a quoted-list entry in an editable rule
expected: Dragging over a BaseType / mod entry shows the I-beam and the gold selection; Ctrl+C puts the full name on the clipboard; the rule is not edited and nothing shows as unapplied (no ` *`, indicator unchanged).
result: [pending]

### 2. Same in an expanded read-only economy rule
expected: Entries select and copy the same way, dimmed as before; clicks elsewhere in the row (remove X, add field, other controls) stay inert, nothing takes focus, no popup opens.
result: [pending]

### 3. Leftover classes line (classes outside config.json's groups)
expected: Several such classes (e.g. a hand-written `Class "Foo" "Bar" "Baz"`) sit level on one line with their remove X; each is selectable and copyable, in an editable and in a read-only rule.
result: [pending]

### 4. Long hand-written leftover class
expected: A very long class name wraps inside the card with its remove X still visible, and copies whole.
result: [pending]

### 5. Long quoted-list entry
expected: A cut entry shows its full name in exactly one tooltip (editable and read-only) and copies whole.
result: [pending]

### 6. Ctrl+V picker gate
expected: After selecting / copying an entry, Ctrl+V in the shown overlay behaves as before (opens the picker only for copied item text, no stray edit).
result: [pending]

## Summary

total: 6
passed: 0
issues: 0
pending: 6
skipped: 0
blocked: 0

## Gaps

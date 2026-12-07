#!/usr/bin/env bash
# Test cases for installer/verify-icons.sh. Run from the repo root:
#   bash installer/verify-icons.test.sh
set -uo pipefail

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fails=0

pass() { echo "PASS $1"; }
fail() { echo "FAIL $1${2:+: $2}"; fails=$((fails + 1)); }

mkgood() { # dir
  mkdir -p "$1"
  # FFIP, format 1, build id 0x0123456789abcdef (little endian), count 0, reserved 0, filler
  printf 'FFIP\001\000\000\000\357\315\253\211\147\105\043\001\000\000\000\000\000\000\000\000filler' > "$1/item-icons.pack"
  printf '{\n  "format": 1,\n  "build_id": "0123456789abcdef",\n  "icon_count": 0\n}\n' > "$1/item-icons.json"
  printf 'Icons (c) Grinding Gear Games.\n' > "$1/ITEM-ICONS-NOTICE.txt"
}

run() {
  bash installer/verify-icons.sh "$1" > "$tmp/out" 2> "$tmp/err"
  rc=$?
}

expect_ok() { # name dir
  run "$2"
  if [ "$rc" -eq 0 ] && grep -q '^ok:' "$tmp/out"; then pass "$1"; else fail "$1" "rc=$rc err=$(cat "$tmp/err")"; fi
}

expect_fail() { # name dir stderr-substring
  run "$2"
  if [ "$rc" -ne 0 ] && grep -q -F -- "$3" "$tmp/err"; then pass "$1"; else fail "$1" "rc=$rc err=$(cat "$tmp/err")"; fi
}

mkgood "$tmp/good"
expect_ok "good" "$tmp/good"

mkgood "$tmp/nopack"; rm "$tmp/nopack/item-icons.pack"
expect_fail "missing-pack" "$tmp/nopack" "missing or empty"
mkgood "$tmp/nojson"; rm "$tmp/nojson/item-icons.json"
expect_fail "missing-json" "$tmp/nojson" "missing or empty"
mkgood "$tmp/nonotice"; rm "$tmp/nonotice/ITEM-ICONS-NOTICE.txt"
expect_fail "missing-notice" "$tmp/nonotice" "missing or empty"
mkgood "$tmp/empty"; : > "$tmp/empty/item-icons.json"
expect_fail "empty-file" "$tmp/empty" "missing or empty"
mkgood "$tmp/magic"; printf 'XXXX' | dd of="$tmp/magic/item-icons.pack" bs=1 conv=notrunc 2> /dev/null
expect_fail "bad-magic" "$tmp/magic" "bad pack magic"
mkgood "$tmp/fmt"; printf '\002' | dd of="$tmp/fmt/item-icons.pack" bs=1 seek=4 conv=notrunc 2> /dev/null
expect_fail "wrong-format-byte" "$tmp/fmt" "unsupported pack format"
mkgood "$tmp/bid"; sed -i 's/0123456789abcdef/fedcba9876543210/' "$tmp/bid/item-icons.json"
expect_fail "build-id-mismatch" "$tmp/bid" "build id mismatch"
mkgood "$tmp/nogg"; printf 'nothing here\n' > "$tmp/nogg/ITEM-ICONS-NOTICE.txt"
expect_fail "notice-without-credit" "$tmp/nogg" "Grinding Gear Games"

if [ "$fails" -ne 0 ]; then echo "$fails case(s) failed"; exit 1; fi
echo "all cases passed"

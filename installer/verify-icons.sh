#!/usr/bin/env bash
# Usage: verify-icons.sh <dir>
#
# Checks that <dir> (the repo's assets/poe2/items) holds the item icon pack: item-icons.pack,
# item-icons.json (built into ff.exe) and ITEM-ICONS-NOTICE.txt, all non-empty, with a
# consistent header and build id. Only the pack and the notice ship beside ff.exe.
set -euo pipefail

dir="${1:?usage: verify-icons.sh <dir>}"

for f in item-icons.pack item-icons.json ITEM-ICONS-NOTICE.txt; do
  if [ ! -s "$dir/$f" ]; then
    echo "missing or empty: $dir/$f" >&2
    exit 1
  fi
done

pack="$dir/item-icons.pack"
if [ "$(head -c 4 "$pack")" != "FFIP" ]; then
  echo "bad pack magic in $pack" >&2
  exit 1
fi
fmt="$(head -c 8 "$pack" | tail -c 4 | od -An -tx1 | tr -d ' \n')"
if [ "$fmt" != "01000000" ]; then
  echo "unsupported pack format in $pack ($fmt)" >&2
  exit 1
fi

# Bytes 8-15 are a little-endian u64; reverse them into the {:016x} string.
id=""
for b in $(od -An -tx1 -j8 -N8 "$pack"); do
  id="$b$id"
done

json_id="$(grep -a -o '"build_id": *"[0-9a-f]*"' "$dir/item-icons.json" | head -n1 | sed 's/.*: *"\([0-9a-f]*\)"/\1/' || true)"
if [ "$json_id" != "$id" ]; then
  echo "build id mismatch: pack $id, index ${json_id:-none}" >&2
  exit 1
fi
if ! grep -a -q '"format": *1[^0-9]' "$dir/item-icons.json"; then
  echo "index $dir/item-icons.json is not format 1" >&2
  exit 1
fi
if ! grep -a -F -q -- "Grinding Gear Games" "$dir/ITEM-ICONS-NOTICE.txt"; then
  echo "notice lacks the Grinding Gear Games credit" >&2
  exit 1
fi

echo "ok: $dir holds the item icon pack (build $id)"

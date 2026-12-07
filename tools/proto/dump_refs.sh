#!/usr/bin/env bash
# dump_refs.sh — regenerate the reference oracle under
# crates/sim-core/tests/reference/ from the archived JS prototype.
# Rerun whenever docs/reference/js-prototype/ changes (it shouldn't — D3).
set -euo pipefail
cd "$(dirname "$0")/../.."

OUT=crates/sim-core/tests/reference
mkdir -p "$OUT/static"

COURSES=(GAP-WIDE GAP-NARROW BOULDERS CHANNEL OPEN-RANKS OVERTAKE FRIEND-LINE CONVOY CROSS)
for c in "${COURSES[@]}"; do
  for l in 1 2; do
    node tools/proto/run_course.mjs --static "$c" "$l" > "$OUT/static/$c-L$l.json"
    echo "static $c L$l"
  done
done
for l in 1 2 3; do
  node tools/proto/run_course.mjs --field "$l" > "$OUT/static/FIELD-L$l.json"
  echo "static FIELD L$l"
done
du -sh "$OUT/static"

#!/usr/bin/env bash
# dump_replays.sh — regenerate the state-replay fixtures for plan 01b's gate
# (tests/reference/replay/).  The K points are mid-march states of the LIVE
# engine; the replay tick itself runs with anchors/traffic/morale neutralized
# (the 01b slice), and astar/buildPath throw if they ever fire.
set -euo pipefail
cd "$(dirname "$0")/../.."

OUT=crates/sim-core/tests/reference/replay
mkdir -p "$OUT"

for spec in \
  "GAP-WIDE 1 30" "GAP-WIDE 1 150" "GAP-WIDE 1 400" \
  "GAP-WIDE 2 30" "GAP-WIDE 2 150" \
  "GAP-NARROW 1 30" "GAP-NARROW 1 150" "GAP-NARROW 1 400" \
  "GAP-NARROW 2 150"; do
  read -r c l k <<<"$spec"
  node tools/proto/run_course.mjs --replay "$c" "$l" "$k" > "$OUT/$c-L$l-K$k.json"
  echo "replay $c L$l K$k"
done
du -sh "$OUT"

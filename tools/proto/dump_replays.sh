#!/usr/bin/env bash
# dump_replays.sh — regenerate the state-replay fixtures for the plan-01c gate
# (tests/reference/replay/).  The K points are mid-march states of the LIVE
# engine; the replay tick runs with updateAnchor + routes + updateCohesion
# LIVE on both sides, and traffic (01e), morale (03) and charges neutralized.
# astar/buildPath throw if they ever fire (GAP-WIDE never calls them — probed;
# GAP-NARROW joins the replay suite at plan 01f/01d: its straight line routes
# via astar and its way needs the passage squeeze).
set -euo pipefail
cd "$(dirname "$0")/../.."

OUT=crates/sim-core/tests/reference/replay
mkdir -p "$OUT"

for spec in \
  "GAP-WIDE 1 30" "GAP-WIDE 1 150" "GAP-WIDE 1 400" \
  "GAP-WIDE 2 30" "GAP-WIDE 2 150" "GAP-WIDE 2 400"; do
  read -r c l k <<<"$spec"
  node tools/proto/run_course.mjs --replay "$c" "$l" "$k" > "$OUT/$c-L$l-K$k.json"
  echo "replay $c L$l K$k"
done
du -sh "$OUT"

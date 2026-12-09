#!/usr/bin/env bash
# dump_replays.sh — regenerate the state-replay fixtures for the plan-01c/d gate
# (tests/reference/replay/).  The K points are mid-march states of the LIVE
# engine; the replay tick runs with updateAnchor + routes + updateCohesion
# LIVE on both sides, and traffic (01e), passage (01f — with a capture guard
# that throws if it would mutate), morale (03) and charges neutralized.
# astar/buildPath throw only on the GAP courses (they never call them —
# probed); on BOULDERS/CHANNEL the plan running inside the replay tick is the
# very thing under test.
set -euo pipefail
cd "$(dirname "$0")/../.."

OUT=crates/sim-core/tests/reference/replay
mkdir -p "$OUT"

for spec in \
  "GAP-WIDE 1 30" "GAP-WIDE 1 150" "GAP-WIDE 1 400" \
  "GAP-WIDE 2 30" "GAP-WIDE 2 150" "GAP-WIDE 2 400" \
  "BOULDERS 1 0" "BOULDERS 1 100" "BOULDERS 1 300" "BOULDERS 1 500" \
  "BOULDERS 2 0" "BOULDERS 2 100" \
  "CHANNEL 1 0" "CHANNEL 2 0"; do
  read -r c l k <<<"$spec"
  node tools/proto/run_course.mjs --replay "$c" "$l" "$k" > "$OUT/$c-L$l-K$k.json"
  echo "replay $c L$l K$k"
done
echo "(BOULDERS/CHANNEL K0 = the fresh-order plan: planRoute->astar->string-pull"
echo " runs inside the replay tick; K100 = a review tick (tick%45==11). All chosen"
echo " K are pre-boundary — BOULDERS passage engages @551, CHANNEL @22."
echo " GAP-NARROW joins at 01f: its straight line routes via astar AND its way"
echo " needs the passage squeeze — the two land together.)"
du -sh "$OUT"

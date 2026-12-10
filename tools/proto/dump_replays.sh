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

# derive the fixture list from the directory itself — the set grows as the
# net widens, and a stale list here means stale schemas in the oracle
shopt -s nullglob
for f in "$OUT"/*.json; do
  b=$(basename "$f" .json)
  c=$(echo "$b" | sed -E 's/-L[0-9]+-K[0-9]+$//')
  l=$(echo "$b" | sed -E 's/.*-L([0-9]+)-K.*/\1/')
  k=$(echo "$b" | sed -E 's/.*-K([0-9]+)$/\1/')
  node tools/proto/run_course.mjs --replay "$c" "$l" "$k" > "$f"
  echo "replay $c L$l K$k"
done
echo "(BOULDERS/CHANNEL K0 = the fresh-order plan: planRoute->astar->string-pull"
echo " runs inside the replay tick; K100 = a review tick (tick%45==11). All chosen"
echo " K are pre-boundary — BOULDERS passage engages @551, CHANNEL @22."
echo " GAP-NARROW joins at 01f: its straight line routes via astar AND its way"
echo " needs the passage squeeze — the two land together.)"
du -sh "$OUT"

#!/usr/bin/env bash
# check.sh — THE GATE.  Nothing lands that doesn't pass this.
# fmt → comment law + map → clippy → tests → boundary audit → credits
# → headless Godot smoke; the a11y audit runs over every interactive node.
set -euo pipefail
cd "$(dirname "$0")/.."

echo "── fmt ──"
cargo fmt --all -- --check

echo "── comment law + project map (CONVENTIONS §3) ──"
node tools/projectmap.mjs --check

echo "── clippy ──"
cargo clippy --workspace --all-targets --quiet -- -D warnings

echo "── tests ──"
cargo test --workspace --quiet

echo "── boundary audit (sim crates must not depend on godot) ──"
if cargo tree -p sim-core -p sim-data -e normal --no-dedupe 2>/dev/null | grep -qi 'godot'; then
  echo "BOUNDARY LAW VIOLATION: a sim crate depends on godot" >&2
  exit 1
fi
echo "boundary clean"

echo "── headless godot smoke ──"
GODOT="$(./tools/godot_headless.sh)"
echo "using: $GODOT"
mkdir -p godot/bin
# godot/bin/libchess_sim.so is a symlink into target/ (02a editor-demo slice).
# Whatever is linked must be FRESH — the two-flavor stale-.so trap (dev log
# 0.14) — so the gate builds the flavor the symlink actually names.
if [ ! -e godot/bin/libchess_sim.so ]; then
  ln -sfn ../../target/debug/libchess_sim.so godot/bin/libchess_sim.so
fi
if readlink godot/bin/libchess_sim.so | grep -q release; then
  cargo build --release -p sim-gdext --quiet
else
  cargo build -p sim-gdext --quiet
fi

"$GODOT" --headless --path godot --import > /tmp/cts_import.log 2>&1 || true
# judge the import by evidence (headless --import may abort after completing):
# the bridge must initialize and no load errors may appear
if ! grep -q 'Initialize godot-rust' /tmp/cts_import.log; then
  echo "the chess_sim extension did not load; log tail:"; tail -15 /tmp/cts_import.log; exit 1
fi
if grep -Eiq 'SCRIPT ERROR|GDExtension.*not (found|valid)|Error loading extension|Failed to load' /tmp/cts_import.log; then
  echo "extension errors on import:"; grep -Ei 'error|failed' /tmp/cts_import.log | head -10; exit 1
fi

# NOTE: this smoke CANNOT catch shader compile errors (--headless uses a
# dummy RenderingServer that never compiles shaders) — shader edits are
# verified in the editor or a windowed run.  See techContext 02d-tweaks.
"$GODOT" --headless --path godot --quit-after 3000 > /tmp/cts_smoke.log 2>&1 || true
if ! grep -q 'Initialize godot-rust' /tmp/cts_smoke.log; then
  echo "the chess_sim extension did not load in the smoke run; log tail:"; tail -15 /tmp/cts_smoke.log; exit 1
fi
if grep -Eiq 'SCRIPT ERROR|GDExtension.*not (found|valid)|Error loading extension|Failed to load' /tmp/cts_smoke.log; then
  echo "smoke run errors:"; grep -Ei 'error|failed' /tmp/cts_smoke.log | head -10; exit 1
fi
if grep -Eq '^E [0-9]+:' /tmp/cts_smoke.log; then
  echo "engine errors in the smoke run:"; grep -E '^E [0-9]+:' /tmp/cts_smoke.log | head -10; exit 1
fi

# every course × level through the same SimHost path the scene uses, plus
# the camera-rig fps-independence law (smoke_courses.gd prints SMOKE_COURSES_OK)
"$GODOT" --headless --path godot --script res://tests/smoke_courses.gd > /tmp/cts_courses.log 2>&1 || true
if ! grep -q 'SMOKE_COURSES_OK' /tmp/cts_courses.log; then
  echo "the course-cycle smoke failed; log:"; tail -20 /tmp/cts_courses.log; exit 1
fi
if grep -Eq 'SCRIPT ERROR|^E [0-9]+:' /tmp/cts_courses.log; then
  echo "errors in the course-cycle smoke:"; grep -E 'SCRIPT ERROR|^E [0-9]+:' /tmp/cts_courses.log | head -10; exit 1
fi

# the D27 trial ladder through the bridge: every trial × level built and
# stepped, the style dial round-trip + a real BASE-vs-DRILL divergence
# witness, PARADE_T30 unchanged (smoke_trials.gd prints SMOKE_TRIALS OK)
"$GODOT" --headless --path godot --script res://tests/smoke_trials.gd > /tmp/cts_trials.log 2>&1 || true
if ! grep -q 'SMOKE_TRIALS OK' /tmp/cts_trials.log; then
  echo "the trials smoke failed; log:"; tail -20 /tmp/cts_trials.log; exit 1
fi
if grep -Eq 'SCRIPT ERROR|^E [0-9]+:' /tmp/cts_trials.log; then
  echo "errors in the trials smoke:"; grep -E 'SCRIPT ERROR|^E [0-9]+:' /tmp/cts_trials.log | head -10; exit 1
fi

# the determinism witness through the 3D view path: the 3D scene's tick-30
# h1 must match the PARADE_T30 constant (the scene's default showcase course;
# pinned by order_roundtrip.rs::parade_is_deterministic — battle_3d.gd prints
# it at tick 30).  The courses' behavioral coverage lives in the courses gate.
WANT="169d799ae0fb1493"
if ! grep -q "HASH $WANT" /tmp/cts_smoke.log; then
  echo "the 3D scene's tick-30 hash did not match PARADE_T30 (want $WANT)"
  grep 'HASH' /tmp/cts_smoke.log | head -3
  exit 1
fi

# the order round-trip (plan-02 gate #3): the scene's own input controller
# issues the mid-march order the Rust order_roundtrip.rs test pins as H_ORDER;
# both paths must land the same hash (smoke_orders.gd prints ORDER_WITNESS_OK)
"$GODOT" --headless --path godot --script res://tests/smoke_orders.gd > /tmp/cts_orders.log 2>&1 || true
if ! grep -q 'ORDER_WITNESS_OK' /tmp/cts_orders.log; then
  echo "the order round-trip smoke failed; log:"; tail -20 /tmp/cts_orders.log; exit 1
fi
if grep -Eq 'SCRIPT ERROR|^E [0-9]+:' /tmp/cts_orders.log; then
  echo "errors in the order round-trip smoke:"; grep -E 'SCRIPT ERROR|^E [0-9]+:' /tmp/cts_orders.log | head -10; exit 1
fi
if ! grep -q 'HUD_LEG_OK' /tmp/cts_orders.log; then
  echo "the HUD leg failed (cards/strength/help); log:"; tail -20 /tmp/cts_orders.log; exit 1
fi
if ! grep -q 'ORDERS_READ_OK' /tmp/cts_orders.log; then
  echo "the D34 orders-read leg failed; log:"; tail -20 /tmp/cts_orders.log; exit 1
fi
if ! grep -q 'CARD_LINK_OK' /tmp/cts_orders.log; then
  echo "the D34 card-link leg failed (card click select / field hover highlight); log:"; tail -20 /tmp/cts_orders.log; exit 1
fi
if ! grep -q 'PICKER_LEG_OK' /tmp/cts_orders.log; then
  echo "the D34r picker leg failed (trial_ids ladder + separator routing); log:"; tail -20 /tmp/cts_orders.log; exit 1
fi
if ! grep -q 'PICK_LEG_OK' /tmp/cts_orders.log; then
  echo "the preview leg failed (pick_ground/space arm); log:"; tail -20 /tmp/cts_orders.log; exit 1
fi
# the 02e legs: the formation orders (merge/split/place) through the view
# path — the witnesses pinned in sim-core/tests/formation_orders.rs
for leg in MERGE_LEG_OK SPLIT_LEG_OK PLACE_LEG_OK PLACE2_LEG_OK PLACE3_LEG_OK; do
  if ! grep -q "$leg" /tmp/cts_orders.log; then
    echo "the 02e $leg leg failed; log:"; tail -20 /tmp/cts_orders.log; exit 1
  fi
done
if grep -Eq 'SCRIPT ERROR|^E [0-9]+:' /tmp/cts_orders.log; then
  echo "errors in an 02e leg; log:"; grep -Ei 'error|mismatch' /tmp/cts_orders.log | head -10; exit 1
fi

# the slice-9 combat smoke: the demo scene loads (blue armed, red player-
# driven), steps the window past first contact, and asserts the real reads —
# kills, the pressure climb, the player cards; prints COMBAT_SMOKE_OK
"$GODOT" --headless --path godot --script res://tests/smoke_combat.gd > /tmp/cts_combat.log 2>&1 || true
if ! grep -q 'COMBAT_SMOKE_OK' /tmp/cts_combat.log; then
  echo "the combat smoke failed; log:"; tail -20 /tmp/cts_combat.log; exit 1
fi
if grep -Eq 'SCRIPT ERROR|^E [0-9]+:' /tmp/cts_combat.log; then
  echo "errors in the combat smoke:"; grep -E 'SCRIPT ERROR|^E [0-9]+:' /tmp/cts_combat.log | head -10; exit 1
fi

echo "── credits (the attribution ledger) ──"
python3 tools/asset_attribution_check.py

echo "── a11y stub ──"
python3 tools/godot_a11y_audit.py --project-dir godot
echo "a11y: the godot audit over every interactive node"

echo "GATE GREEN"

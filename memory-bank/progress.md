# Progress

## Working now (plan 01b — men move, 2026-12-07)

- **State-replay parity GREEN**: 9 fixtures (GAP-WIDE/NARROW × L1/L2 ×
  K ∈ {30,150,400}) — load a live-engine mid-march state, one
  `update(1/30)`, every member & formation field **byte-exact** (f64 bits):
  positions, velocities, steering intent (dv), stuck clocks, side-step
  biases, avoid state, wall refusals, cohesion/shock/meanDev, slot
  feed-forward — through crowding, wall slides and gap walls
- `movement.rs`: moveMember + integrate + lineWalkable + stamina_step
- `contacts.rs`: resolveContacts (2 sweeps, weights/brace/right-of-way,
  wall-share probe, bump + friction, sidestep politics)
- `battle.rs`: update(dt) pipeline in the prototype's exact order (anchors/
  traffic/combat/morale are ordered stubs, each tagged with its slice);
  updateCohesion; grid on Battle
- grid: `query_ordered` — the JS iteration order (row-major cells, insertion
  order, dead+distance pre-filter), replacing the sort+dedup for the core
- harness: `run_course.mjs --replay C L K` (live K ticks → neutralized tick
  → before/after state dumps; astar/buildPath throw if they ever fire)

## Working (plan 01a — the reference harness, 2026-12-07)

- **The oracle exists**: `tools/proto/run_course.mjs` runs the archived JS
  engine headless (course builders mirrored verbatim from 09_courses.js);
  `tools/proto/dump_refs.sh` dumped 21 static reference layouts
  (`crates/sim-core/tests/reference/static/`, 2.2 MB)
- **Byte-exact ports**: field.rs (Field + ground lookups, nearestClearPoint,
  nearestOpenTile), terrain.rs (genTerrain, buildClearance — f32-exact),
  layout.rs (deployLayout + muster types), battle.rs (the faithful
  Battle/Formation/Member core), lattice.rs (recomputeStats, computeSlots,
  assignSlotsNearest, adoptMembers, orderMove, latticeFits/fit), courses.rs
  (all nine builders + run_setup)
- **`tests/ref_parity.rs` GREEN**: 9 courses × 2 levels + FIELD ×3 — tiles,
  clearance, borders byte-exact; slots/members f64-exact (FIELD L3: 7,504 men)
- serde_json `float_roundtrip` dev-dep — mandatory for the parity tests
- Gate green with the full suite

## Working (founding session, 2026-12-07)

- Repo founded: git `main`, remotes (gitea primary + github mirror), repo-local
  identity, `.gitignore`
- JS prototype archived read-only under `docs/reference/js-prototype/`
- `sim-data`: full CONFIG / TYPES / TERRAIN / SCENARIOS / chess_sides port,
  parity-tested against 02_data.js values
- `sim-core`: Mulberry32 (bit-exact, Node-vector-pinned), F64x2 math,
  SpatialGrid, Member/Formation components, fixed 30 Hz world — bodies
  wheel/walk (TURN_INPLACE, WALK_ANCHOR, ANCHOR_ACCEL/DECEL), men arrive
  (ARRIVE_GAIN/DEAD, HURRY_MAX)
- `sim-gdext` + Godot: SimHost bridge (reset/step/tick/member_count/
  member_positions/mean_slot_dev); battle.tscn steps 30 Hz fixed, draws the
  snapshot; gdextension wiring (compat 4.5 → runtime 4.7.2)
- Gate: `tools/check.sh`; docs: README, CONVENTIONS, memory-bank ×7, design
  canon, dev log, plans 00–05

## Not yet ported (the prototype's mountain, in order)

- member velocity ramp, collisions (BODY_K, slop, friction, right-of-way),
  dressRanks, hold/stall laws
- terrain generation + clearance map (genTerrain, buildClearance)
- route search (work budget, fees, look-ahead)
- traffic laws (lanes, yield, follow, goal-wait) and passages
  (close-up/glide/squeeze)
- combat (03b_battle: blows, charges, morale events, inspiration), live
  cohesion bands
- Army/Battle orchestration, scenarios I–III, menu → deployment → battle loop
- the course harness (17 courses, 132 checks) reborn as `cargo test` + a Godot
  watch scene
- audio — `docs/design/music_notes.md` is curated, nothing implemented

## Plan 01c — the body moves (DONE, gate green)
- ports: updateAnchor in full (goal selection, holdback/goal-wait, route planning +
  review, pursue, the body vote, the march + wheel law + braking, exact arrival,
  fitLattice sidle, stall clock), _pursue/_setRoute/_routePoint, planRoute straight-line
  surface (work budget, lastPlan, friendFees, routeCost), blocksOverlap/unitBlocker,
  nearestEnemyFormation, nearestPassableTile/cellAt.
- gates: 6 anchor-live replay fixtures (GAP-WIDE L1/L2 × K∈{30,150,400}) byte-exact;
  **1500-tick full-liveness trace parity on GAP-WIDE L1 — zero hash divergence**;
  L2 trace parity through tick 670 with the divergence pinned at 671 (passage glide — 01f).
- watch report: arriveT 49 s, cohMin 98.7, stuckMax 0.77 s, walked 1400 px — matches the
  live engine to the dump's precision.
- deferred with evidence: astar (01d — unreachable on the gate course), traffic (01e),
  passages/dressing (01f — GAP-WIDE L2 joins the trace suite there).

## Plan 01d — the route search (gate green with documented pins)
- ports: astar (Float32Array scratch, generation counters, hand-rolled heap), _planRoute's
  astar half (cells→pts, cumulative cost, string-pull by halving), buildPath, plus the
  v8_hypot port (Node's scaled form — 404-case parity).
- gates: astar parity 127/127 live calls byte-exact; BOULDERS L1 K∈{0,100,300,500} replays
  byte-exact (incl. two review-tick astar plans); CHANNEL L1 K0 (the fresh-order plan down
  the winding channel) byte-exact; standing gates all green.
- pinned out (v8-trig, D9): BOULDERS L2 K0/K100, CHANNEL L2 K0 — 1-ulp atan2 divergences.
- boundary probes: astar fires ~30×/run on both courses; first passage mutation at
  BOULDERS tick 551 / CHANNEL tick 22 / GAP-WIDE L2 tick 671 (all pinned in the suite).


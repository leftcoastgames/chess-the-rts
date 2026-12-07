# Progress

## Working now (plan 01a — the reference harness, 2026-12-07)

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

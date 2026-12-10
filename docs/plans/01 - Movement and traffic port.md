# Plan 01 — Movement & traffic port (sim-core)

**Goal:** 03_sim.js's movement engine, faithfully — men keep their places
through wheels, stalls, friends and narrow ground.

**Scope:**

- member velocity ramp (ACCEL/DECEL × walk), stuck clocks, dressRanks
- body hold/stall laws (HOLD_MAX, STALL_CREEP/FREE), short orders translate
  without turning (SIDE_*)
- collisions: BODY_K hard bodies, COLL_SLOP, FRICTION_FRIEND/ENEMY,
  RIGHT_OF_WAY, SIDE_PUSH/HOLD
- terrain: `genTerrain` + `buildClearance` ports (parity-tested against the JS
  output for the level-I seed)
- route search: work budget (PLAN_BUDGET_WORK), fees (TIGHT_COST,
  FRIEND_COST), LOOK_*
- traffic: LANE_*, YIELD_*, FOLLOW_*, GOAL_WAIT_MAX; passages: PASS_*, GLIDE_*,
  SQUEEZE_*, ASSIGN_*
- the course harness reborn: 17 courses as data × 2 levels, checks as cargo
  tests — GAP-WIDE → GAP-NARROW → CHANNEL → BOULDERS → OPEN-RANKS → OVERTAKE →
  FRIEND-LINE/CONVOY/CROSS first (the prototype's sixteen 0/0 courses)

**Gate:** the sixteen non-FIELD courses pass their bars at both levels in
`cargo test`; FIELD runs and reports honestly (it is *expected* to fail —
that is plan 05's work, not a regression to hide).

**Out of scope:** combat (plan 03); Godot-side polish (plan 02).

## Slice 01e — v8 trig + the trace net (DONE 2026-12-09)
- v8_trig.rs: fdlibm transliteration (ieee754.cc @ 13.6.233.17), bit-exact on live engine
  calls + 49k battery; 35 sites swapped; the three pinned L2 fixtures unpinned, byte-exact.
- Trace net widened to six course/level pairs, boundary pins corrected by probe:
  GAP-WIDE L1 full; GAP-WIDE L2 @671; BOULDERS L1 @551; BOULDERS L2 @470 (not 551);
  CHANNEL L1 @23 (flag 22); CHANNEL L2 @3.
- 01f (passages) is the critical path: it unlocks all five pinned traces.  Traffic/lanes
  follows (nothing waits on it).

## Slice 01d — the route search (DONE 2026-12-09, with documented pins)
- astar + string-pull + buildPath ported; 127/127 live astar calls byte-exact;
  BOULDERS L1 K∈{0,100,300,500} + CHANNEL L1 K0 replays byte-exact.
- v8_hypot ported (Node's scaled form; 404-case parity fixture).
- Boundary probes recorded (boundary table in techContext).  GAP-WIDE never calls astar.
- Pinned out pending the v8-trig port (D9): BOULDERS L2 K0/K100, CHANNEL L2 K0 —
  1-ulp atan2 divergences (glibc vs llvm-libc, ~19% of inputs).
- Two route-port bugs fixed: JS `|| 1` zero-guard; _pursue look reads post-update state.


## Slice 01f — passages (DONE 2026-12-09)
- edgeDist/_freeSide/glideTime/glideWeight/glideLead, assignSlotsLeastWalking +
  _dealPlaces (Jonker–Volgenant), redeal + the computeSlots glide branch, updatePassage
  (probe cache, fold/unfold, latShift), route_point with direction — ~560 JS lines.
- All five boundary pins unpinned; eight course/level pairs at full 1500-tick trace
  parity + watch reports; GAP-NARROW joined.  23 replay fixtures byte-exact.
- Two real bugs the net caught: impulse masses (speed vs weight) and the missing
  bodyDrag reset.  01g (traffic) is the last movement slice.

## Slices 01g + the finish (DONE 2026-12-09)
- traffic/dress/lane machinery ported (01g); the five multi-cohort traces then
  closed one root cause at a time, each caught by a different net:
  1. `|| 1` sqrt-norm guards ported as clamps (3 sites) — the h2 full-state
     hash named avx/avy; the tv-chain instrumentation found the site.
  2. the `held` gate missing from the route-planning block (OVERTAKE L2 630).
  3. the goal-wait probe's skip path wiping stored wait points (OVERTAKE L2 631).
  4. the straggler + pocket-escape shared paths — "probed dead" branches that
     CONVOY L2 603 woke (the work counter's +16 = the escape buildPath) —
     ported with a phase-invariant prebuild pass in update().
- The h2 full-state per-tick hash now gates every trace tick (the h1 position
  hash alone missed the unhashed-state class twice).
- 18/18 course-level pairs at 1500-tick parity, 27 replay fixtures byte-exact,
  the bars gate green with every reference cited (course_bars.rs), and the
  FIELD standing-muster smoke under RUN_FIELD=1 (L1/L2 1500, L3 600 — the
  perf measurement; morale/charges neutralized, plan 03 owns them).

**PLAN 01 COMPLETE.** The movement engine IS the prototype, bit for bit.

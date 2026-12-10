# Plan 02 — the ECS core, the 3D view, selection and orders

**Decisions locked:** D10 (the sim core migrates to bevy_ecs now),
**D10.1 (revised: every man — and formation — is its own entity)**, D11 (the
view is real 3D: MultiMesh3D billboards over a terrain mesh; the sim stays 2D,
mapped (x, y) → (x, h(x, y), y)), D12 (input scope), D13 (the perf budget
tracked via RUN_BENCH), **D14 (the parity constitution: byte-identical is a
diagnostic, closely-matched behavior is the law; JS assumptions are
retireable debt — see techContext's debt list)**.  See decision-log +
CONVENTIONS §6.5-6.8.

**Goal:** the slice becomes playable in Godot 3D — load a course, watch the
real movement engine march, select a cohort, drag an order — with the sim
core living in bevy_ecs as D1 intended and the perf budget tracked from day
one.

## 02a — the ECS migration (under the oracle)

**02a-0 — lock + baseline (this commit):** D10-D13 recorded; the bench
(`tests/bench.rs`, RUN_BENCH=1, release) timing the pure tick at L1/L2/L3 +
the opt-in `BENCH_PHASES=1` per-phase timers in update(); numbers →
techContext.

**02a-1 — the component cut:** components PosVel (~40 B: x/y/vx/vy/r/dead/
formation) + Steer (~200 B: the movement working set) + MemberCold (~150 B:
hp/kills/target/charge — plan 03's home) + MemberId(u32), all spawned as ONE
fixed archetype at muster; Formation as a component on its own entity (one
per formation entity); Battle holds the World + the muster-order entity lists
(`members: Vec<Entity>`, `formations: Vec<Entity>`) + field/grid/rng/clocks;
accessors `m(i)`/`f(fi)` so the ~500 sites and the test side adopt the final
access shape once.  The test-side serializer/loader reworked through the
accessors with the h2 JSON shape frozen *for the fixtures*.  *Gate (D14):
REQUIRED — bars 18/18, watch reports closely matched, determinism, the
pure-function oracles, check.sh, the Godot smoke, the bench delta recorded.
PREFERRED diagnostic — all 27 replays + 18 traces byte-green; a red fixture
is diagnosed, then fixed (regression) or deliberately re-baselined/retired
(recorded idiomatic divergence).*

**02a-2 — the schedule:** the phase pipeline as a bevy Schedule (systems in
the JS order, explicit edges, SingleThreadedExecutor).  *Gate: fixtures.*

**02a-3 — the parallel pass:** moveMember + integrate as parallel systems
(reads a grid snapshot, writes self — bit-identical by construction, proven
by the fixtures); contacts stays sequential (pair order is load-bearing).
Bench before/after → techContext + D13's number.

**02a-4 — the bridge:** SimHost's view surface (load_course / load_scenario /
formation + member snapshots / order_move / pick_formation /
position_hash) + the Godot smoke asserting position_hash after 1500 steps
== the fixture (determinism through the view path, mechanically).

## 02b — the 3D watch scene

Terrain mesh from the field (04_world's heightfield port), MultiMesh3D
billboards + the billboard shader, the Camera3D rig (pan/zoom/orbit/pitch —
04_world's camera), the LOD bands (LOD_INDIVIDUAL/LOD_COHORT with LOD_HYST
on the camera's ppu; band 2 = cohort rectangles only), cohesion brightening
(BRIGHT_MIN), the course/level UI, Play/Pause/Step/speed.

## 02c — selection and orders (D12)

Ray-pick via SimHost.pick_formation (pickRadius: 14 screen px → world,
clamped 10..60 — 06_input's rule), selection + highlight, drag-box, R-click
→ order_move per selected formation.

## 02d — HUD

Army strength, selected-cohort cards (name, men, cohesion bar, morale via
the coh bands), course/phase banner, the keys line, live watch readouts.

## Gates

1. (D14) **Required:** bars 18/18 · watch reports closely matched ·
   determinism · the pure-function oracles · check.sh · the bench delta
   recorded.  **Preferred diagnostic:** the byte fixtures green through every
   step — a refactor should change nothing.
2. The headless smoke asserts the position hash through the view path.
3. The order round-trip: the same order at the same tick through SimHost
   lands the same hash as the harness expectation.
4. The boundary audit + the D13 bench, tracked not blocking.

## Out of scope

Facing/merge/split orders (03/04) · attack orders + enemies (03) ·
deployment/menu/audio (04) · view interpolation + the sim worker thread
(04).

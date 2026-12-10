# Plan 02 — the ECS core, the 3D view, selection and orders

**Decisions locked:** D10 (the sim core migrates to bevy_ecs now — SoA
components, the Schedule, Battle stays the orchestrator), D11 (the view is
real 3D: MultiMesh3D billboards over a terrain mesh; the sim stays 2D, mapped
(x, y) → (x, h(x, y), y)), D12 (input scope), D13 (the perf budget tracked
via RUN_BENCH).  See decision-log + CONVENTIONS §6.5-6.8.

**Goal:** the slice becomes playable in Godot 3D — load a course, watch the
real movement engine march, select a cohort, drag an order — with the sim
core living in bevy_ecs as D1 intended and the perf budget tracked from day
one.

## 02a — the ECS migration (under the oracle)

**02a-0 — lock + baseline (this commit):** D10-D13 recorded; the bench
(`tests/bench.rs`, RUN_BENCH=1, release) timing the pure tick at L1/L2/L3 +
the opt-in `BENCH_PHASES=1` per-phase timers in update(); numbers →
techContext.

**02a-1 — the component cut:** SimHost::reset rehomed onto a real course
FIRST (the Godot smoke watches a true sim throughout); then the components
(PosVel / Steer / MemberCold / Formation / MemberOf), Battle holding the
World + the muster-order entity lists, the ~400 member-field sites renamed,
the skeleton (world.rs's SimWorld, systems.rs, formation.rs, member.rs)
deleted, and the test-side serializer/loader reworked component-wise with
the h2 JSON shape frozen.  *Gate: every fixture green + check.sh + the
Godot smoke.*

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

1. Every fixture stays green through every step (the oracle).
2. The headless smoke asserts the position hash through the view path.
3. The order round-trip: the same order at the same tick through SimHost
   lands the same hash as the harness expectation.
4. The boundary audit + the D13 bench, tracked not blocking.

## Out of scope

Facing/merge/split orders (03/04) · attack orders + enemies (03) ·
deployment/menu/audio (04) · view interpolation + the sim worker thread
(04).

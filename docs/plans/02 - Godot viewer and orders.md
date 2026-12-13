# Plan 02 — the ECS core, the 3D view, selection and orders

**Decisions locked:** D10 (the sim core migrates to bevy_ecs now),
**D10.1 (revised: every man — and formation — is its own entity)**, D11 (the
view is real 3D: MultiMesh3D billboards over a terrain mesh; the sim stays 2D,
mapped (x, y) → (x, h(x, y), y)), D12 (input scope), D13 (the perf budget
tracked via RUN_BENCH), **D14 (the parity constitution: byte-identical is a
diagnostic, closely-matched behavior is the law; JS assumptions are
retireable debt — see techContext's debt list)** — *amended by D23: the JS
oracle is retired as a gate; the Rust sim is canonical (determinism +
measured behavioral bars), the parity machinery is deleted, and the ONE
table carries the cohort ladder 40/80/160/320.*  See decision-log +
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

## 02c — selection and orders (D12) — DONE

Ray-pick via SimHost.pick_formation (pickRadius: 14 screen px → world,
clamped 10..60 — 06_input's rule), selection + highlight, drag-box, R-click
→ order_move per selected formation.  The order round-trip is a mechanical
gate: H_ORDER `748bb1ee5760c5e1` pinned in `order_roundtrip.rs` (pure Rust)
and asserted through the scene's input path by `smoke_orders.gd`.

## 02d — HUD

Army strength, selected-cohort cards (name, men, cohesion bar, morale via
the coh bands), course/phase banner, live watch readouts, **H help toggle**
(the 06_input help overlay at watch scope).

## 02e — the remaining formation orders (D20) — DONE

The sim ports (no JS oracle — the courses never exercise them; Rust-native
gates per D14: determinism + behavioral tests, the 18 course traces must
stay green):
- `orderPlace(dest, facing, files)` — 03_sim:621: sets filesOrdered/files/
  slotCount, recompute + assign, the latticeFitsAt/fitLattice ground check,
  destFacing + hold, clears path/attack/goal-wait, computeSlots.
- `Battle.merge(list)` (03b:206) and `Battle.split(f, chosen)` (03b:229).
The bridge: `order_place(fi, x, y, facing, files)`, `merge(list) → new fi`,
`split(fi, members) → new fi`.
The view (06_input flows): **R-drag sets a front line** (orderPlacement: the
drag defines the front — facing perpendicular, files = length/spacing,
front rank anchored on the line; gated to individual LOD like the JS),
**G merge**, **Alt+L-drag split-select → R-click detaches and orders**.

Landed 2026-12-11: gates in `tests/formation_orders.rs` (behavioral bars +
H_PLACE `af7c735a8a9e924e` / H_PLACE2 `6a3cfda733f4008d` / H_MERGE
`bba8009f89951dca` / H_SPLIT `ed8859f6310f0624`, mirrored through the
scene's input path by smoke_orders.gd's MERGE/SPLIT/PLACE/PLACE2 legs in
check.sh); the anchor's settle-then-wheel destFacing path (01c, dormant
until now) went live under orderPlace and is test-barred; the trace net
stayed green untouched.  Removed sources stay index-stable in
`core.formations` (`removed` + an army-roster splice); `adopt_members`
gained the JS's `m.f = this` line.

Tweaked same-day (02e-tweaks, D22 — see the decision log + dev log 0.12):
the drag spreads the selected cohorts into equal shares left→right along it
(the drag is normalized to screen left→right, the facing away from the
camera — H_PLACE re-pinned, PLACE2 added for the two-cohort spread); the
drag preview draws the sim's own predicted slots (`preview_place_shape`,
parity-tested against the completed placement); the movement preview's
arrows stand in front of the final spot and every friendly cohort's intent
is always visible (standing cohorts draw their own lattice); cohort-LOD
symbols wear facing chevrons; multi-select R-clicks spread their cohorts
around the click; and the goal-wait cut is retired — the player's target is
the single source of truth (CONVOY/OVERTAKE re-scripted in both twins,
fixtures re-dumped, bars re-derived, the parked-friend gate added).

Tweaked again post-D23 (D24 — see the decision log + dev log 0.14): the
arrival pipeline got honest — a cohort never stand-holds for a friend that
itself has an order (the probe-caught packed-ball deadlock), no holds at
all within half a body length of the goal, and the ordered destination is
FROZEN at order time (`dest_slots`/`dest_anchor`) so the intents read and
the order flash stay the final answer through arrival and the wheel
instead of snapping to the moving body's lattice.  The frontage-drag
facing is the clockwise perpendicular of the raw drag (L→R away, R→L
toward, front/back sideways — supersedes D22's half; the smoke's L→R
witnesses are bit-identical, PLACE3 pins the reversal).  Orbit/tilt moved
to the middle-drag (the press does nothing).  Facing chevrons stand IN
FRONT of what they mark, per-man marks only on the outer edge, the
strength label lifted clear of the ground.  LINE-UP joined the demo
dropdown (the course carries its own share plan; view/gate/tests issue
the identical placement); its L1 gate asserts orders cleared + wheeled +
dressed by tick 2400 (measured 1680/1920).

## 02f — the drill handbook + the URBAN course (D20)

**Opens with the design pass** (`docs/design/drill_handbook.md` — done; a
separate research agent feeds the play catalog) reviewed before engine work.
Then: the play interface + the scheduler skeleton + the **training mask** in
`sim-data` (poor training disables plays — the missing play IS the jam, the
botched corner, the disordered arrival; today's engine is canonically the
untrained baseline) + the first drill tranche (the D19 pins: interleaving,
wheel-by-ranks, column→line, facing movements, passage of lines, movement
noise) + the **URBAN test course** (dense streets/plazas/fortified corners —
no JS oracle: bars + determinism per D14).

**Status (the turn-3 landing, 2026-12-12):** P16 (passage of lines) and
P15's interleave pass landed engine-side with the D27 drop — as styles on
the dial (`styles.rs`'s DRILL overlay, `passage.rs`), measured by the
PASSAGE-* trials and `contested_gate.rs`.  Still open in 02f: the play
interface + scheduler skeleton, the training mask, the remaining D19 pins
(wheel-by-ranks, column→line, facing movements, movement noise), the URBAN
course.

## 02g — the movement batteries (D20)

The optimization pass, measured: jam scenarios (N cohorts converging),
corner drills (90°/180° in corridors), passage drills (crossing streams in
streets), dense-muster perf (L3-class numbers in urban density), and the
smoothness-vs-training-mask plot.  **The bar: dense urban/fortified marching
as smooth as open field.**  Chunky formations, competent commanders — no
slippery modern-RTS movement.

**Status (the turn-3 landing, 2026-12-12):** the batteries landed as the
trials ladder + bench (`trials.rs`, `tests/movement_bench.rs`,
`tests/contested_gate.rs` — 32 courses × 4 levels × 7 styles at D28,
per-cohort arrive/pace/cohesion/stuck/contact/cost) plus the course gate's
re-based bars.  **D28's SMOOTH is 02g's smoothness half, landed as a
movement law** — the world-relative places + two-orientation march are
exactly the "no slippery modern-RTS movement" bar, gated in
`tests/smooth.rs`.  Still open: the smoothness-vs-training-mask plot (needs
02f's mask) and the scale rungs beyond L4 (plan 06's proposal — NOT
LOCKED).

## The controls table (every 06_input control, and its home)

| control | JS | home |
|---|---|---|
| WASD/arrows pan · wheel zoom · Q/E turn · Z/X tilt | cam | ✅ 02b |
| L-drag select · L-click select | boxSelect/clickSelect | ✅ 02c |
| R-click move | orderMoveAttack (move leg) | ✅ 02c |
| Esc clear · Space center · P pause | keys | ✅ 02c |
| H help toggle | hud.toggleHelp | ✅ 02d |
| **R-drag sets a front line** | orderPlacement → orderPlace | ✅ 02e |
| **G merge** | mergeSelected → Battle.merge | ✅ 02e |
| **Alt+L-drag split-select → detach** | altSelect → Battle.split | ✅ 02e |
| R-click attack | orderMoveAttack (attack leg) | 03 |
| Deploy drags · Enter start · R restart · 1/2/3 | deploy phase | 04 |
| Minimap click · middle-drag orbit | mmCanvas / cam | 04 |

## Gates

1. (D14, amended D23) **Required:** the courses gate (determinism ×
   L1–L4 + the measured bars) · the ball-to-line gate ·
   determinism · the pure-function oracles · check.sh · the bench delta
   recorded.  **Preferred diagnostic:** the byte fixtures green through every
   step — a refactor should change nothing.
2. The headless smoke asserts the position hash through the view path.
3. The order round-trip: the same order at the same tick through SimHost
   lands the same hash as the harness expectation (H_ORDER — DONE in 02c).
4. The boundary audit + the D13 bench, tracked not blocking.
5. 02e adds its own: the orderPlace/merge/split determinism + behavioral
   tests; the trace net stays green.
6. 02f/02g add theirs: the urban bars + the smoothness-vs-mask batteries.

## Out of scope

Attack orders + enemies, morale flow, deaths (03) · deployment/menu/audio,
minimap, view interpolation + the sim worker thread (04) · FIELD's
arrival/deployment work (05).

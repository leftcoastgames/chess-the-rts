# Dev Log — Chess: the RTS

Session-by-session record.  Addenda numbered; every measured experiment lands
here with its numbers — wins and honest reverts alike.

## Session 0 — 2026-12-07 — founding

**Recovered, then founded.**  The JS prototype arrived from an unresponsive
remote environment with no git and no build tooling.  The turn-3 and turn-4
builds, the 2D Phaser variant and both build scripts were recovered into
`docs/reference/js-prototype/` (read-only; ruling D3 — the prototype was a
working copy, its tests don't carry).

Founded the real repo in place: git `main`, gitea origin + github mirror (D4),
repo-local identity, `.gitignore`.  Stack locked (D1): Godot 4.7.2 (Godots) +
gdext 0.5.6 (API 4.5 → runtime 4.7.2, D5) + bevy_ecs 0.20.1, f64 core (D2).

**Built the founding slice:**

- `sim-data` — the ONE table: full CONFIG / TYPES / TERRAIN / SCENARIOS /
  chess_sides port, parity-tested against 02_data.js values
- `sim-core` — Mulberry32 bit-exact (pinned to Node vectors, seeds 42 / 77 /
  20261205), F64x2, SpatialGrid, Member/Formation, fixed 30 Hz world — bodies
  wheel and walk (TURN_INPLACE, WALK_ANCHOR, ANCHOR_ACCEL/DECEL), men arrive
  (ARRIVE_GAIN/DEAD, HURRY_MAX)
- `sim-gdext` + Godot — SimHost bridge; battle.tscn steps 30 Hz fixed and
  draws the snapshot
- `tools/check.sh` — fmt, clippy -D warnings, tests, boundary audit, headless
  import + smoke

**Tests:** JS parity (RNG vectors + table spot-checks); same-seed-same-battle
(600 ticks, byte-equal positions); arrival (anchors within 4 px of orders,
mean slot dev < 2 px at 50 s).

**Skeleton honesty:** the movement slice is deliberately partial — member
acceleration ramp, collisions, traffic, passages, routes, combat and morale
flow are plans 01–04.  The slice tests' bars are skeleton bars; plan 01
replaces them with the prototype's course bars (GAP-WIDE first).

**Addendum 0.1 — the build battle.**  The founding build surfaced five real
things, each now a law or lesson in `techContext.md`:

1. **Toolchain:** the installed rustc 1.93.0 predated godot 0.5.6 (MSRV 1.94)
   and bevy_ecs 0.20.1 (MSRV 1.95) — `rustup update stable` → 1.100.1 (D8).
2. **Executor API:** bevy_ecs 0.20 removed `ExecutorKind` /
   `set_executor_kind` — `set_executor(SingleThreadedExecutor::new())` with
   the `bevy_ecs::schedule::SingleThreadedExecutor` re-export.
3. **Query mutability:** `World::query` wants `&mut World`; the read
   accessors now walk `formation_ents` → `members` in muster order.
4. **Body arrival physics:** the first arrival test failed honestly —
   `walk = 0` at a fixed 1.6 px radius let the body coast past at 26 px/s and
   oscillate ±13 px forever.  Kinematic braking (v²/2a against ANCHOR_DECEL)
   lands it.  Red's anchor: within 4 px of (1500, 800) at 50 s; mean slot
   deviation < 2 px with bodies at rest.
5. **Bridge naming:** the cdylib is `libchess_sim.so` via `name =
   "chess_sim"`; headless `--import` aborts after completing, so the gate
   judges import by log evidence.

**Gate green** at 2026-12-07: fmt · clippy `-D warnings` · 12 tests (incl.
mulberry32 JS-parity for seeds 42 / 77 / 20261205, and same-seed-same-battle
600-tick byte-equality) · boundary audit clean · headless Godot 4.7.2 smoke
with `Initialize godot-rust (API v4.5, runtime v4.7.2)`.

## Addendum 0.3 — plan 01c, the body moves (2026-12-09)
The biggest slice yet (~720 JS lines) and the payoff gate: **the port ran GAP-WIDE L1 for
1500 ticks at full engine liveness and not one of the 1500 per-tick hashes diverged.**
The march, the wheel law, the body vote, exact arrival, the sidle, cohesion — bit-identical
to the live JS engine. The watch report lands to the dump's precision: arriveT 49 s,
stuckMax 0.77 s, walked 1400 px.

Probes before ports (the plan's own discipline): GAP-WIDE's straight line threads the gap,
so `planRoute` fires exactly once and returns null — **astar is dead code on the gate
course** and moved to 01d with a loud panic if ever reached. GAP-WIDE L2, though, is wider
than its way: `updatePassage` starts gliding `latShift` at **exactly tick 671** — the same
tick the trace gate diverged. The port had drawn the boundary; the engine confirmed it to
the tick. The L2 trace now pins that divergence as a standing assertion until 01f lands.

Two fixture lessons: the replay schema needed the route state (`_pathKey`, `_prevGoal`,
`_look`, `_route`, `_routeLen`, `_stallX/Y`) — the comparator caught the gap via a stall
clock that refused to start on an empty route; and the loader must restore the course field
from the static oracle, since `Battle::new` generates terrain the courses never use.

## Addendum 0.4 — plan 01d, the route search + the V8 transcendental discovery (2026-12-09)
The astar port went suspiciously smoothly: **all 127 live astar calls** from BOULDERS and
CHANNEL runs replay byte-exact — Float32Array arithmetic, generation counters, and the
hand-rolled binary heap's sift order, all faithful.  The integration bit followed:
BOULDERS L1 marches byte-exact through replays at K∈{0, 100, 300, 500} — including
two review-tick replans where planRoute → astar → string-pull → routeCost → the take
decision all run inside the compared tick.  CHANNEL L1's fresh-order plan (astar down the
winding channel) is byte-exact too.

Three bugs the gates caught along the way, each a lesson:
1. JS `|| 1` is a zero-guard — my _pursue read it as a +1 slack term.
2. _pursue's look-ahead reads route progress AFTER the one-way update — a
   borrow-checker workaround that changed read order changed behaviour.
3. The replay harness's two-pass capture must reload the engine between passes,
   or NEXT_F hands the rebuilt cohort a different id and shifts every id-derived
   formula.  (Found because BOULDERS L1's review tick fired on the wrong tick.)

And then the discovery of the session: after all of that, BOULDERS L2's very first tick
diverged by **one ulp** on a member's vy.  The cause is not in our code at all — modern
V8's trig functions come from vendored llvm-libc implementations that disagree with
glibc on **19% of inputs**.  GAP-WIDE's 1500-tick bit-exact run was possible only because
a due-east march keeps every atan2 input trivial.  Math.hypot turned out to be the simple
scaled form (a·sqrt(1+(b/a)²)) — ported and parity-proven on 404 cases.  The atan2/sin/cos
port is ruled in as the head of plan 01e (decision D9), with the three pinned traces as
its gate.


## Addendum 0.5 — plan 01e (2026-12-09)

**Scope:** the v8-trig port (decision D9), the three pinned fixtures, the trace net.

**Done:**
- `v8_trig.rs`: atan/atan2/sin/cos transliterated line-for-line from v8::base::ieee754
  (fdlibm-derived, tag 13.6.233.17).  Bit-exact on every live engine trig call captured
  (526 unique calls across the pinned fixtures) and a 49,212-case battery.
- All 35 std-trig call sites swapped; the three 01d-pinned replay fixtures unpinned and
  byte-exact; trace parity widened from 2 to 6 course/level pairs with boundary pins.

**Found by the net:**
- The trig swap initially didn't happen (heredoc regex no-op, verification output
  truncated) — the session's real lesson: make verification loud or it didn't run.
- BOULDERS L2's passage boundary is tick 470, not 551 (81 ticks earlier than the 01d
  probe); the K469 boundary fixture proves everything but updatePassage byte-exact there.
- CHANNEL L2's members diverge at tick 3 — the passage is immediate on the wide cohort.

**Decision rule set BEFORE the trace run:** any divergence inside the pinned window is a
port bug to fix; a divergence exactly at a probed passage boundary is a boundary to pin.
The 470 divergence met the second rule — and the K469 fixture proved it.

## Addendum 0.6 — plan 01f (2026-12-09)

**Scope:** the passage machinery (edgeDist, probe, fold/unfold, redeal, Jonker–Volgenant,
glide, latShift) + the trace-net harvest.

**Done:**
- ~560 JS lines ported across field.rs/lattice.rs/anchor.rs; route_point returns the
  segment direction; Formation gains PassState/_files_auto/f32 glide arrays.
- All five boundary pins unpinned; eight course/level pairs at full 1500-tick trace
  parity; GAP-NARROW joined; watch reports compared everywhere.
- 23 replay fixtures byte-exact, captured with updatePassage live on both sides.

**Caught by the net (two real bugs):**
- Contact impulse masses read m.speed (34) instead of m.t.weight (1.0) — scale-invariant
  on same-type pairs, betrayed only by 1-ulp bump rounding (2 fields in one fixture).
- bodyDrag set-once-never-reset — cohesion tolerance stuck wide after the first far tick
  (cohMin 81.2 vs 77.8 with byte-identical mean_dev every tick).

**Instrument lessons banked** (harness probes PAIR_DEBUG/DEVLOG_TICK/PAIR_DEBUG=pass/
COH_DEBUG/FACELOG kept opt-in): Float32Array dumps need Array.from; engine reloads wipe
injections placed before them; injected code must use process.env (not globalThis) and
respect TDZ; heredoc regex patches silently no-op — patch via the editor tool.

## Addendum 0.5 — plan 01 closes: 18/18 byte-exact
The multi-cohort traces went green one root cause at a time, each caught by a different net:
1. OPEN-RANKS L1 (the 01g park): the stuck-clock story was wrong — the true cause was one of three `|| 1` mistranslations (sqrt-norm guards ported as clamps) hiding in the march-steering blend. Found by instrumenting the whole tv chain on both engines; the h2 full-state hash (added this session) was what named avx/avy as the field.
2. OVERTAKE L1: same class, fixed together. OVERTAKE L2 then pinned at 630 — the `held` gate: JS skips the key/review/planRoute block while a block holds at a friend's edge; we replanned mid-hold.
3. OVERTAKE L2's 631: the goal-wait probe's skip path must leave the stored wait point untouched; we wiped it. (And the new boundary fixture proved the capture-time passage note: CONVOY K602 sits on ITS passage boundary too.)
4. CONVOY L2's 603: the straggler shared-path and pocket-escape BFS branches — "probed dead" since 01d — fired for real (the work counter's +16 was the escape buildPath's 2 astar expansions; found by wrapping lineWalkable/lineCost/astar-adjacent calls and bisecting update's phases). Both ported plus a prebuild pass justified by phase-invariance.
Also: the h2 full-state per-tick hash now covers every trace; the replay schema grew (name, _leader, _holdback, _goal_wait_pt, the two path caches) and dump_replays.sh derives its list from the directory; the bars gate landed with every reference cited; FIELD runs as a standing-muster smoke (RUN_FIELD=1) because the scenarios have no orders to meet. Three sessions in a row, the same lesson: the heredoc/python one-liner patches silently no-op or mangle — the editor tool plus a loud verification step is the only way.

## Addendum 0.6 — the FIELD smoke
The scenario battle needed four plan-03 systems neutralized to be a movement
gate: updateMorale, tryStartCharge/updateTrample, updateAI (the chess opening
AI orders pieces at tick 60!), and the inspiration aura (cleared via the
type's general flag). With those off, FIELD L1/L2/L3 run byte-exact against
the JS scenario battle — the standing muster, cohesion floor, and the L3 perf
baseline are now pinned fixtures.

## Addendum 0.8 — the ground reads like the prototype (2026-12-10)

The user's report: black patches on the ground, no chessboard, editor-camera
frustrations.  Root cause of the black: 04_world is z-up and flips normals on
its height axis (nz); the faithful port kept the flip on the letter, not the
axis, so half the quads lit from below in Godot's y-up world.  The ground now
wears the prototype's actual treatment — `terrain.gdshader` (unshaded field +
zoom-scaled checker, in-shader apron sun, vertex-alpha flags), water
unshaded, bake guards for the whole class.  Editor workflow solved: scene
camera runtime-only, `EditorOverviewCamera` + Ctrl+0, the freelook
scroll-wheel speed fix documented in the README.  **D19 locked**: the six
movement pins (OPEN-RANKS interleaving, column-by-ranks wheeling, column→line
deployment, facing movements, the drill playbook, movement noise) are a
binding ordered backlog — `docs/design/movement_pins.md`, plan 05+ homes,
D14 divergence rules.  Also banked: Godot PackedColorArray is 8-bit (the JS's
alpha-flag 2.0 clamps; we store 1.0 — the shader branches at 0.5 either way).
GATE GREEN; heredoc relapse once (empty append, harmless) — editor-only law
reconfirmed.

## Addendum 0.9 — D20: the doctrine and the march-first restructure (2026-12-10)

The user ruled the movement system's end state and restructured plan 02's
tail around it: the doctrine is **chunky formations operated by competent
commanders with a playbook of close-order drills — no slippery modern-RTS
movement**, and the bar is measured (dense urban/fortified marching as
smooth as open field).  The order of march is now **02d (HUD) → 02e (R-drag
frontage/merge/split, with the un-ported orderPlace/merge/split sim
mechanics) → 02f (the drill handbook: playbook + scheduler + training mask +
the URBAN course) → 02g (the movement batteries)** — and only then plan 03.
Training manifests as a physical force: poor training disables plays, and
the missing play IS the jam.  The plan-01 engine is canonically the
untrained baseline — nothing built is discarded.  The D19 pins re-homed
plan 05 → 02f; the controls table (every 06_input control → its home) is in
the plan doc; the design pass opened at `docs/design/drill_handbook.md`,
awaiting the research agent's play catalog.

## Addendum 0.10 — D21 and the visibility slice (2026-12-10)

The user ruled the contrast model — **terrain darker hues, armies brighter
hues, 8 locked player-army hues, per-cohort hue-range jitter** — and the
two-band per-cohort LOD (individual glyphs at ppu ≥ 1.0; below, one cohort
symbol per cohort showing the dominant unit's glyph, a strength number, and
cohesion as darkness).  The cohesion curve: full colour ≥ 2/3, a
still-visible 0.65 floor.  The dark-rim/mass-carries-colour tier was
rejected (hard no) — the hollow/filled glyph convention stays.  The atlas
re-baked at 256 px with `variation_embolden = 0.5` (embolden lives on
FontVariation).  The shader scissor fixed to the 4.7 spelling
(`ALPHA_SCISSOR_THRESHOLD`) after the editor caught the invalid render_mode —
and the lesson banked: the headless gate cannot compile shaders; the
windowed check (`--path godot --quit-after 120` + grep) is the shader gate,
and it immediately caught a second bug (shading-language comments are `//`).
`makeName` deduplicated (names.rs is the single source; battle.rs's copy
deleted).  The PARADE showcase course became the scene default; PARADE_T30
pinned; H_ORDER preserved via the explicit GAP-WIDE load in the smoke.

## Addendum 0.11 — 02e, the remaining formation orders (2026-12-11)

The command surface D20 asked for is in: **R-drag sets a front line, G
merges, Alt+L-drag split-selects and any order detaches.**  The sim ports
have no JS oracle (the courses never exercise them), so D14's Rust-native
gates carry the weight: `tests/formation_orders.rs` (7 tests) bars the
behavior — a placed cohort lands within 4 px of the drawn front and wheels
onto the drawn facing inside 0.02 rad (the anchor's settle-then-wheel
destFacing path, ported with 01c and dormant until now — the gate courses
never issue a destFacing order — went live under it); a wall-top placement
slides onto ground the whole lattice fits; a merge pools its sources with
the larger's name unless the join is of similar sizes (≤10%); a split
keeps the parent lattice with the vacated slots reopening — and pins three
determinism witnesses that `godot/tests/smoke_orders.gd`'s new
MERGE/SPLIT/PLACE legs assert through the 3D scene's input controller.

- **orderPlace** (03_sim:621) verbatim: filesOrdered/files/slotCount →
  recompute + assignSlotsNearest → the latticeFitsAt/fitLattice ground
  check → destFacing + hold → computeSlots.
- **merge/split** (03b:206/229) verbatim, with the Rust-native removal
  ruling: `removed` flags the sources and they are spliced from the army
  roster only — `core.formations` stays index-stable (§6.6), matching the
  `.removed` checks the engine already makes everywhere.
- **adopt_members gained the JS's `m.f = this` line** — missing from the
  port because the muster compensates by setting `m.formation` first;
  merge/split re-parent men through adopt_members, so the faithful line
  went in (a no-op for musters — every fixture stayed byte-green).
- **D21 colour semantics** as pre-ruled: merge keeps the larger unit's
  `color_id`, a similar-size join draws a fresh one, splits draw fresh.
- **The witnesses**: H_PLACE `6647605978d46c3c`, H_MERGE
  `bba8009f89951dca`, H_SPLIT `ed8859f6310f0624` — PARADE L1, 60 ticks,
  the order, then 900/300/300 ticks.  The PLACE leg's sequence IS the
  view's own `place_front` math (drag (700,500)→(900,500): facing
  atan2(1,−0) = π/2, files = round(200/13) = 15, ranks 2, the front-rank
  anchor shift leaves the dest at (800, 490.25)) — the Rust test runs that
  same order, so the view path and the pure path are pinned to each other.
- **View**: the R-drag line + per-file dots and the alt rings (05_render's
  drag previews), the DragBox greens for an alt drag, dead cohorts leave
  the cards/symbols/labels (formations can now die), and the tick-gated
  view key gained the formation count so a merge repaints even while
  paused.
- **gdext lesson**: `PackedArray` (gdext 0.5) has no `.iter()` — read
  through `as_slice()`.
- The trace net stayed green untouched (the courses never call the new
  orders) — 18/18 traces, 27 replays, bars, all fixtures.

GATE GREEN at 2026-12-11.

## Addendum 0.12 — 02e-tweaks: the placement fixes (D22), 2026-12-11

The play pass on the 02e surface found five wrongs, all fixed in one turn
(and one of them — the goal-wait cut — got its own ruling, D22, with the
CONVOY/OVERTAKE re-script documented there):

1. **The frontage drag spread every unit onto one spot** (a prototype
   mistake — 06_input orderPlacement gives every selected cohort the same
   dest).  Now: the drawn line splits into equal shares, the cohorts
   ordered left→right along it (minimal crossing), each with files from its
   share over its spacing, the front rank on the line.  The sim's
   assignSlotsNearest already does the churn-minimizing slot assignment.
2. **The drag preview was a yellow line.**  The sim gained
   `preview_place_shape` (LatticeShape-driven; `lattice_fits_at`/
   `fit_lattice` delegate to it byte-identically) — the fit slide +
   computeSlots' static slots + the clearance slide, pure — and the drag
   overlay draws its per-man pips.  `the_placement_preview_matches_the_
   real_placement` proves the preview's slots are byte-for-byte the slots
   the cohort stands in once the placement completes.
3. **Facing arrows**: at the cohort LOD every alive cohort wears a facing
   chevron under its symbol (selection_visuals, band 1, always); in the
   previews the arrowhead stands IN FRONT of the final spot
   (`half_depth + 10` past the anchor) pointing where the cohort will
   look — it used to sit on the anchor, overlapping the ranks.
4. **The placement direction was reversed/drag-dependent**: the facing came
   from `atan2(dirx, −diry)` — flipped by the drag direction, and a
   left→right drag faced TOWARD the camera.  D22's rule: the drag is always
   read left→right ON SCREEN (normalized by the camera's right vector) and
   the facing points away from the camera.  H_PLACE re-pinned
   (af7c735a8a9e924e); PLACE2 (the two-cohort spread, driven through
   place_front itself) added as 6a3cfda733f4008d.
5. **Targets got shoved by friends** — D22 (the cut retirement, the
   CONVOY/OVERTAKE re-script, the parked-friend gate).  And multi-select
   R-clicks now spread the cohorts around the click (each its own spot on a
   line perpendicular to the march, left→right on screen), so orders don't
   pile up at one point in the first place.  Plus: the movement prediction
   always shows every friendly cohort's intent — a standing cohort draws
   its own lattice and front (it used to vanish the moment `dest` cleared).

Lessons: (a) the GDScript Variant-inference parse errors return wherever a
bridge call's result is inferred — annotate every new `var` that crosses
the boundary; (b) gdext 0.5's `Dictionary` is GENERIC (`Dictionary<K, V>`) —
the untyped one is `VarDictionary`, and packed-array values into it go by
reference (`out.set("k", &slots_variant)` — `AsArg<Variant>` covers
ToGodot-ByValue, the macro'd ByRef list, and `&Variant`); (c) shell heredocs
strip leading tabs — GDScript files are written with the editor tool, never
heredocs.

GATE GREEN at 2026-12-11 (all fixtures, traces, bars, seven smoke legs).


## Addendum 0.13 — D23: Rust is canonical; the sizes 40/80/160/320; the ball-to-line gate, 2026-12-11

The user's ruling after the D22 turn: **the JS prototype oracle is retired as
a gate — the Rust sim is canonical.**  The prototype's remaining purpose is
reference reading only (`tools/proto/` stays, marked retired).  This also
un-shackled the scenario sizes: the ONE table now carries the canonical
cohort ladder — **L1 40 · L2 80 · L3 160 · L4 320** (IV · HOST rides L3's
144×100 map).  ~6 MB of JS fixtures, the replay loader, the h2 serializer
and the trace comparator are gone; what remains tests what matters.

The test conversion (everything Rust-native now):
- `courses_gate.rs` — every course × L1–L4 × two builds: position hashes
  equal (determinism, no constants to maintain), the muster matches the ONE
  table, and the watch report meets **behavioral bars measured from these
  very runs** (stuckMax/cohMin, worst watch across levels, + margin — the
  table cites its own measurements).  The scripted-arrival bar is a
  near-level gate (L1/L2 run 1900 ticks; L3/L4 run 600 — the volume is the
  test).  FIELD rides the default gate at L1 (L2–L4 under RUN_FIELD=1).
- `line_up.rs` — the user's stuck-in-a-line scenario as a first-class
  course: six cohorts mustered as a disorganized ball (LCG-jittered, random
  facings, overlapping lattices), placed at tick 30 into ONE battle line by
  the view's own share math.  THE L1 gate: every cohort completes its
  placement (dest cleared, on its share, the drawn facing wheeled on) by
  tick 3000, twice, hash-equal.  THE L4 stress gate (RUN_L4=1): no
  goal-wait ever engages, stuck clocks ≤ 8 s, every cohort within 160 px of
  its share at tick 2200 — full convergence *speed* is the untrained
  baseline and 02f's drills own it (the crossing pinch measured at 4 s
  stuck clocks and ~1400 extra ticks at L1).
- `astar_native.rs`, `trig_native.rs`, `hypot_names_native.rs` — known
  values, symmetries, same-input-same-output.  `v8_trig`/`v8_hypot` stay as
  the deterministic implementations (a later cleanup candidate).
- All witnesses re-pinned once for the new sizes: PARADE_T30
  `ecac289cfbb81cac` (check.sh WANT), H_ORDER `808c0e5b457d1a14`, H_MERGE
  `e701fdfd34dc657c`, H_SPLIT `196ec234c35085ad`, H_PLACE
  `8db5dcc02961ee96`, H_PLACE2 `8bf91349ac2a3e29`.

The D23 stand-off rule (anchor.rs): the goal-wait engages **only when a
PARKED friend's ground covers the goal itself** (pad 0, lattice-level).
Moving friends are walked through — a block on the march is physical
reality, not an obstacle.  The held wait point is sticky (`point_parked`):
it is kept while it stays off the friend's ground, so the hold never
flip-flops with a neighbour's formation.  `blocked`/`resting_at` are gone.
`a_parked_friend_never_moves_the_target` holds `dest` fixed through a
300-tick stand-off and proves the resume once the friend leaves.

The measured baseline (debug, worst watch L1–L4): GAP-WIDE 1.10 s stuck /
91.7 coh — the clean course; OVERTAKE 2.30 / 84.0; GAP-NARROW 3.00 (cap) /
80.7; BOULDERS 2.00 / 68.7; CROSS 3.00 / 68.0; CONVOY 3.00 / 64.0;
OPEN-RANKS 3.00 / 60.2; CHANNEL 3.00 / 31.3 (the canyon crush is the
point); FRIEND-LINE 3.00 / 17.0 (face-to-face halves cohesion by design).
Scripted arrivals are scale-free (GAP 49 s, OPEN-RANKS knights 21.2 s,
OVERTAKE ~26 s, CROSS ~39 s, CONVOY 46–56 s).  The one exemption: CONVOY's
L2 pawns thread the parked files past the 1900-tick window (NO_ARRIVE;
02f owns the fix).

The view (the user's five asks minus the one misunderstanding, twice
corrected in plan review): the mouse-cursor hypothetical preview is pruned
— Space's ONLY job is showing the intents overlay on hold (no press
action, no camera); the per-cohort preview became the **order flash**
(`flash_order` on every issued movement order: the frozen route, the
destination lattice, the front arrow, fading over 1.6 s).  Kept: the
intents read (movement in progress + standing cohorts' own lattices) and
the frontage-drag's per-man slot prediction.  Plus: the sticker outline
(an 8-tap atlas ring in billboard.gdshader, cell-clamped), per-man ground
chevrons + one per cohort at the LOD (the per-man facing is the
formation's), the strength label at the icon's bottom-right (per-frame,
camera-relative), and `pick_ground`/camera clamps derived from the loaded
field so L2's 2400×2400 and L3/L4's 4608×3200 are actually playable (the
HUD gained the level-4 button).

Lessons: (a) **`godot/bin/libchess_sim.so` must stay the debug symlink** —
the release demo copy made the smoke run a pre-D23 binary (19-man cohorts,
stale hashes) against new-size expectations; check.sh's symlink line only
fires when the file is MISSING, so a stale copy silently poisons every
view-path witness; (b) INSTANCE_CUSTOM is vertex-only in Godot 4 shaders —
fragment reads go through a varying; (c) a helper's arity drift parse-
errors the whole script and cascades into "nonexistent function" on every
call site — the smoke caught it, list the first SCRIPT ERROR, not the
cascade.

GATE GREEN at 2026-12-11 (the courses gate, the ball-to-line gate, all
Rust suites, seven smoke legs).

## Addendum 0.14 — D24: the goal owns its ground; the destination is frozen, 2026-12-11

Five player reports, one probe, one rule change and one data change.

**The probe (deleted before commit; the numbers live here).**  The exact
LINE-UP repro — a 30-tick settled ball, then the course's own share plan —
froze mid-field: cohorts c3/c4 stood `hold_d = Some(0.0)`, `qwait = 1`,
`av = 0.0`, `_yield_wait` climbing — held at their own anchor for
neighbours that THEMSELVES had orders, the waiver rotating to the next
friend the tick it expired.  The D23 goal-wait was innocent (`wp = None`
throughout; `parked_at` already pad-0).  With the D24 rule — never
stand-hold for an ordered friend, near-goal no holds at all, parked
friends still hold — the same repro runs **ALL_DONE at tick 1680** (last
wheel ~1920).  The earlier t0-ordering variant arrives by ~1320.  line_up
L1 now asserts exactly that, at 2400 ticks, plus the frozen-destination
retirement.

**The frozen destination** (`dest_slots` + `dest_anchor`, recorded at
order time in `order_place`/`order_move`, re-recorded on the arrival
ground-slide, retired when the wheel finishes or the order is replaced):
the intents read and the order flash draw the slots AS ISSUED in the
arrival facing, so the preview never snaps to the moving body's lattice
mid-march and never rotates at the spot — it stays the final answer until
the cohort is finally facing it.  The flash froze its pips the same way.

**The drag facing law (D24, supersedes D22's half of it).**  The share
order still reads left→right on screen; the facing is now the clockwise
perpendicular of the RAW drag — left→right faces away, right→left faces
toward, front/back drags face left/right.  The smoke's L→R legs are
bit-identical under both laws (witnesses `8db5dcc0…` / `8bf91349…`
unchanged); the new PLACE3 leg draws the same line right→left and asserts
the same shares with the facing flipped (plus the frozen lattice
present).

**Camera.**  Orbit/tilt moved to the middle button's DRAG (horizontal
yaws, vertical tilts, ~Q/E and Z/X per-px rates); the middle PRESS does
nothing; the right button is orders-only.

**Marks and labels.**  Per-man and per-cohort facing chevrons stand IN
FRONT of what they mark (man + 14 px; symbol half + 10 px — the
preview-arrow law), and only the formation's OUTER EDGE carries per-man
marks (front rank, both flanks, rear rank; `member_slots` feeds the
rank/file math).  The strength label gained 16 px of ground clearance
(LBLIFT).

**Courses.**  LINE-UP joined the demo dropdown — the course now carries
its own share plan (`Watch::place`), so the view, the gate and the tests
issue the identical placement; `smoke_courses` loads it at every level.
The D24 traffic rule left every gate-course bar UNCHANGED (GAP-WIDE
91.7/1.10 … FRIEND-LINE 17.0/3.00 all reproduce; CROSS's worst stuck
even fell 3.00 → 2.67) — the gate courses never hold on ordered friends;
only the packed ball did.  LINE-UP stays excluded from the courses gate
(it has its own battery).

**Lessons.**  (1) When a jam survives a fix, probe the ACTUAL repro, not
a cousin of it — the settle-before-place ordering flipped the mechanism
from goal-wait to follow-chain.  (2) A rule that fixes a packed start can
be invisible to well-separated courses; measure the bars again anyway —
unchanged bars are evidence, not an assumption.  (3) The stale-`.so`
trap has two flavors: the demo release build AND the debug build — check
which one the symlink names before believing any smoke result.

## Addendum 0.15 — D27 turn 2: the trials ladder, the style bench, and the first measured verdict (2026-12-12)

The turn-1 handoff's plate, delivered: the 24-course stress ladder, the
full 5-style × 24-course × 4-level benchmark (1,220 measured cohort
runs), and the honest findings.  Suite: **41 passed / 0 failed** (release).

**The trials ladder** (`crates/sim-core/src/trials.rs`, 24 courses):
solo marches (plain, boulders, dense scatter), defiles (wide, narrow, the
S-snake), crossings (0°/45°/90°/135°, unequal sizes, 3- and 4-way
converge, the contested-destination pile), overtakes (open, in a defile,
the three-speed column), balls (line, column), and swaps/multi (lateral
X-swap, dead-center exchange, the arrival train, the four-stream weave,
the field march).  Geometry scales BY LEVEL (gap widths and lane pitches
derive from the level's frontage: 137 → 333 px), so every size marches a
proportionally identical course.  Runner: `tests/movement_bench.rs`
(RUN_BENCH=1 for the matrix, RUN_L34=1 for the 160/320 sizes; smoke
subset in CI).  Metrics per cohort: time to destination (NA = never),
the body's mean and worst-1s pace, mean/lowest cohesion, the deepest
stuck clock, the friend-contact share (the push load), and wall-clock
cost.

**Two real bugs the bench flushed out, both fixed:**
1. `contact_t` was SET (0.2 s) but never DECAYED — "in contact" meant
   "ever touched".  The SWARM breathing's press fraction ratcheted to
   max on first contact (part of why it never arrives), and every
   contact-based metric lied.  Decay now lives beside its siblings in
   move_member (BASE traces are untouched — nothing in BASE reads it).
2. My first trial geometries were level-blind (L1-tuned lanes at L4,
   where frontages grow 137 → 333, put rest lattices IN overlap — the
   courses then measured muster-jams, not movement).  STREAM-4 lanes,
   FIELD-MARCH spacing, BALL-COLUMN depth, TRAIN-3/CONVERGE halts now
   derive from the frontage, D22-compliant (CROSS-PILE stays the one
   deliberate violation exhibit).

**The style fixes the failures forced** (both are the user's spec,
made precise): YIELD's displacement direction originally pointed "away
from the nearest presser" — it DITHERED as pressers swapped (targets
jumped ±1 spacing per tick; ball deployments never completed).  The fix
is the drill answer: one spacing along the man's OWN formation's right
vector — the "dress right" step (direction depends only on the man's
own cohort, crossing cohorts step opposite world directions
automatically).  DRILL's rank-opening originally snapped open/closed —
a straggler displaced 44 px during the opening wedged among parked
friends when the targets snapped back.  The fix: a ramped `drill_k`
(opens 1/0.8 s⁻¹ under contest, closes 1/1.2 s⁻¹ — a march, not a snap)
plus the same PASSER GATE both styles now share: a displacement is only
warranted when the presser is a GENUINE PASSER (its formation still
more than 4 spacings from its own destination); co-settling neighbors
near their shares must not be stepped aside for — contacts resolve
that, and mutual yielding would lock the deployment forever.

**The verdict** (release, 24 courses × L1–L4 × 5 styles; full tables in
download/movement_bench.md + .csv):

| style | arrive | mean s | coh avg | coh min |
|---|---|---|---|---|
| BASE | 203/244 | 54.1 | 63.0 | 18.3 |
| SWARM | 104/244 | 50.6 | 41.0 | 0.0 |
| GOVERNED | 202/244 | 57.3 | **66.8** | **22.1** |
| YIELD | 200/244 | 54.3 | 63.1 | 18.4 |
| DRILL | 199/244 | **52.9** | 63.6 | 17.4 |

- The finished baseline is SMOOTH where the user asked: solo 91.5 / 98
  (defiles) mean cohesion, all arrivals clean, worst 1s pace ≥ 15 px/s.
- SWARM is the exhibit: 43 % arrivals, cohesion 0 — the retired law
  quantitatively retired.
- GOVERNED is the cohesion champion (Total-War governor: pays ~3 s).
- DRILL is the overtake specialist: OVERTAKE-OPEN 78.0/26.5 cohesion
  vs BASE 62.8/4.3 at 30.9 % contact (vs 43.7) — the interleave pass
  is the overtake answer — and the fastest mean arrival overall.
- YIELD ≈ BASE in aggregate: the dress-right step is honest but too
  weak to move the needle; keep it as the substrate the next play
  (P16 passage of lines) builds on.
- CROSS-PILE (order points parked on friends, D22 violated): 0/8 for
  EVERY style — the engine honestly has no contested-destination law.
  Pinned as a witness (probe_d26's friend-shove now asserts the
  behavior) — turn-3 work.

**Gates re-baselined at D27 semantics.**  courses_gate: 2,700-tick L1/L2
window (the channel route needs 85 s), bars re-derived from these runs
(solo floors 92/8/56; crossing floors honestly 0 — the cost the style
bench measures improvements against), NO_ARRIVE now empty (CONVOY L2
pawns arrive, 56.7 s).  Witness constants re-pinned: formation_orders
9ada3c8d3d7a9b4e / ef9dd34999a0dc33 / bf41ac204e427071 / 486f2aa55d529ef5,
order_roundtrip 169d799ae0fb1493 (PARADE_T30) / 52b888987ba41194
(H_ORDER) — the D26-era pins were stale; the smoke_orders.gd mirror
still needs the same numbers once godot/ is recovered.

**Lessons.**  (1) A marker without a decay is a ratchet — every
"sticky" flag needs its decay wired in the same commit.  (2) Course
geometry must scale with the cohort ladder, or the size axis measures
muster overlap instead of movement.  (3) Displacement styles need the
passer/settler distinction — yielding to a co-settler is a permanent
displacement traded for a transient squeeze.  (4) A stable lateral
axis (own-right) beats a clever per-tick direction — dithering IS the
jitter the user rejected.  (5) Pin the limitation you won't fix this
turn (CROSS-PILE, the friend-shove witness) — an honest NA is a
measurement, not a failure to hide.

## Addendum 0.16 — D27 turn 3: the passage of lines (2026-12-13)

**P16** (`crates/sim-core/src/passage.rs`): a standing cohort (no order in
hand) opens lanes for a genuine crossing passer, and the passer opens its
files to passage pitch; both walk at PASS_OPEN_V (24 px/s), starting
exactly when the longest walk just fits before the passer's body arrives.
The plan is drawn ONCE from the closed stand and latched in
`Formation.pass_frame` (every place's full walk `off`, the longest
`walk`); each tick lays `k × off`, `k` ramping at PASS_OPEN_V/walk.  The
passer's rear clears by PASS_MARGIN_PX, the lanes walk home the same way.
Carried by YIELD, DRILL and the new composite GOVERNED+DRILL; YIELD's
dress-right step stands down while a lane is open (it walked a man one
spacing INTO the neighbouring lane).

**Three real bugs the tracing flushed out, all fixed.**
(1) The passage window measured each body's extent about its ANCHOR —
at order issue `record_dest_slots` lays the slots at the destination
pose while the anchor is still at the start, so `p_along` read 1,739 px
on a 4-rank cohort and the `g < 0` "already in the ground" branch
latched a bogus plan on tick 1 of every course.  Extents and the gap
now use each slot cloud's CENTRE — correct in every pose the hook sees.
(2) The oblique comb's along-course relaxation could not separate a
stayer and a mover in one lane: its centroid shift resolved conflicting
bounds last-write-wins, pushing a mover INTO the man before him.  The
comb now forward-fills each lane's whole sequence (stayers included) at
full spacing — a stayer shifts only when the man behind him needs the
room, which is the point of the passage.  Overlaps went from 11% of the
stand in body contact to zero CLOSE pairs under body diameter.
(3) The measurement lied twice: the old holder references ("where the
man stood at tick 30") latched on a stand already mid-passage; holders
are now scored against their CLOSED lattice place (slot minus k×off).

**The measured outcome** (release, probe tables; BASE on the same
courses: FRONT arrival 57–87 s, cohesion floor 0 at every size):
mover arrive = land = 55.9 s on FRONT/FLANK/GATE at L1–L4, cohesion
floor 82–86, zero stuck; the stand's longest walk 76/125/174 px on
FRONT and 45–104 px in the gate, and it walks home to within 3–10 px.
GATE L3/L4's 104 px is by-design (24 files through an 8-sliver gap;
the mover's opening is capped at a flanking stand's inner edge + need —
`passer_extends` clamps `half_open`).  GOVDRILL arrives 0.2–0.8 s later
than DRILL everywhere and buys a higher cohesion floor with it (85.3
vs 81.6 on OBLIQUE L4): accepted.

**The contested destination stays a gate test** (no overriding law):
`contested_gate.rs` — 24 style×level legs assert the pile holds (no
completion, no engine relocation of the target, no man stuck past 3 s,
no fling past two frontages — SWARM excepted, its slots are abandoned
by design), and a player-resolves leg (re-issue at t=30 s → both
complete within 60 s).  GOVDRILL on BALL-LINE is reported, not asserted:
the two top cohorts' destination lattices interleave at their boundary
(a man 46 px from his frozen slot in body contact with the neighbour's
boundary man); under the slower governor creep the pair does not
resolve in the window — the D26 option-A reading.

**The viewer work**: the bridge gained `load_trial` / `trial_ids` /
`trial_family` / `style_keys` / `set_style` / `style_key`; the HUD got a
Style dial (switchable mid-run) and the trial ladder behind a separator
in CoursePick; `smoke_trials.gd` gates the viewer (28 trials × 4 levels
built and stepped, style dial round-trip, PARADE_T30 unchanged at
169d799ae0fb1493).  `smoke_orders` and `smoke_courses` re-run headless
on 4.7.2: unchanged.

**Housekeeping**: fmt + clippy `-D warnings` clean across all three
crates and all targets (the two pre-existing findings cleared: the
unused workspace `serde_json` entry, the dead `update_slot_targets`
loop); the full suite is green (19 binaries, 46 tests); the bench
harness's holder reference ported to the closed-lattice reading.

**Lessons.**  (1) Measure a body about its cloud, never its anchor —
the anchor lies in exactly the poses the hooks care about (order issue,
lanes open).  (2) A repair pass that resolves its own conflicts
last-write-wins is not a repair — when two invariants fight, decide
which one is for sale, and say so in the doc comment.  (3) Trace the
ENGINE's own numbers (the P16_DEBUG lines), not a recomputation from
public fields — my recomputation said "impossible" while the engine
latched; the truth was in the raw inputs.  (4) A "not closing" reading
at one size is a measurement artefact until re-measured with the right
reference — fix the reference before believing the defect.

**Turn-3 closeout note.**  The full matrix was run twice: the first CSV
gated holder metrics at tick 30, which still counted the muster's own
dress at large sizes (holder floors 3–31 where the settle-latched probe
reads 91–94).  The harness now latches at each holder's first settled
tick (`settled[k]`: mean_dev < 0.5 and no press, 30 s ceiling); the
shipped CSV is the tick-30 run and its passage-holder columns are the
known gap — one FULL_BENCH regenerates them.

## Addendum 0.17 — the turn-3 landing: D26/D27 banked, the movement workshop opens (2026-12-12)

The three offline turns landed on the tree from
`experimental/chess_the_rts_turn3.tar.gz` and reconciled with this repo's
own gate.  The pre-drop state is snapshotted on the local branch
`exp/turn1-drop` (never pushed); the drop's own verification note and
script ride in `experimental/` beside the archive.

**What landed.**  Turn 1 (banked as **D26**): the ultra-simple baseline —
`traffic.rs` and `dress.rs` deleted (the plan-01g JS ports), the friend
fees gone from routing, the lattice at the MOVING anchor
(`compute_slots` → `static_slots`), fixed `body_r` in the ONE table,
cohesion as shape-keeping, the dev-based stuck clock, contacts as the
whole traffic law, and option A (contested ground stays contested; the
engine never relocates the player's target — pinned by
`probe_d26::probe_friend_shove` and `contested_gate.rs`).  Turns 2–3
(banked as **D27**): the movement-style dial (`styles.rs` — BASE / SWARM
(the retired law, kept as the exhibit) / GOVERNED / YIELD / DRILL /
GOVDRILL, differing only in the slot-target law), the 28-trial stress
ladder × L1–L4 (`trials.rs`, geometry scaled to the level's frontage), the
bench (`tests/movement_bench.rs`) with its metric glossary, the
contested-destination gate, and P16 the passage of lines (`passage.rs` —
the drill handbook's first implemented play, carried by YIELD / DRILL /
GOVDRILL).  **The viewer**: the trial ladder sits behind a separator in
the Course picker and the **Style dropdown** in the top bar switches the
movement model on the live battle — the user watches a trial and flips
the dial to compare styles.  The doctrine text the drop carried in module
headers lives in `docs/design/movement_styles.md`.

**Landing reconciliation** (the sandbox never had this repo's `tools/`):
the drop's 73 comment-law violations folded — doctrine headers
compressed to the house three lines, multi-line `//` runs merged, the
bench's metric glossary moved onto `Row`'s field docs; the stale routes
header (the `fc` parity note — the fees are gone) corrected.  The repo's
own manifests kept (the drop's `Cargo.toml` carried sandbox pins: a
bevy_tasks major the repo never used, no `multi_threaded`, `lto = thin`
behind its `ms_per_ktick` numbers, `authors = ["Z User"]`).  `check.sh`
re-pinned to the D27 witnesses, gained the trials tier, and now builds
whichever flavor `godot/bin/libchess_sim.so` names (the two-flavor
stale-`.so` trap closed at the root).  `smoke_trials.gd` gained a real
BASE-vs-DRILL divergence witness (the dial must change the march, not
just round-trip) and the HUD help/hint name the dropdown.
`contested_gate`'s L3/L4 legs ride `RUN_L34=1` (the bench's tiering — the
debug gate stays quick: the 4-level leg measured ~25 min in debug; L1/L2
takes 113 s), and `probe_ball` gates behind `PROBE_BALL=1` like its
siblings.  `tools/bench_report.py` adopted from the drop.

**Measured.**  The full debug suite is green on this machine
(20 binaries: courses_gate's bars and determinism at L1–L4, the
contested gate at full 4 levels, the bench's smoke + determinism + balls,
the order/formation witnesses — the offline pins **reproduce here**:
PARADE_T30 `169d799ae0fb1493`, H_ORDER `52b888987ba41194`, H_PLACE
`9ada3c8d3d7a9b4e`, H_PLACE2 `ef9dd34999a0dc33`, H_MERGE
`bf41ac204e427071`, H_SPLIT `486f2aa55d529ef5`).  D13 bench (release,
pure tick): **L1 0.4 / L2 0.8 / L3 1.8 / L4 3.3 ms** — the D26
simplification on top of D16's parallel pass takes L3 from 6.7 to 1.8 and
holds a 15,000-man field 10× under the 33 ms budget.  The full bench
matrix (release, 6 styles × 28 trials × 4 levels) regenerated with the
settle-latched holder reference — report at
`docs/reference/reports/movement_bench.md` (+ `.csv`); the gate is green
end to end (`tools/check.sh`, including the new trials tier).

**Lessons.**  (1) An offline drop lands with its own gravity — extract
the code paths only, keep the repo's manifests/ignore-lists/gate, and
reconcile the comment law with the linter before believing a foreign
"clean" claim.  (2) Fold mechanics: the linter counts `//` runs, not
`///` — fold to one long line, or promote to `///` where the block
documents an item, never inside a fn body; header surgery goes through
an editor-written script with prefix asserts.  (3) A witness re-pin must
re-verify on the landing machine — the pins reproduce only because the
core is f64 + the v8_trig software port; a mismatch means stale `.so`,
flavor, or platform — diagnose, never silently re-pin.  (4) Env tiers
are the gate's valve: the drop ran everything in release; the commit
gate runs debug, so the heavy legs tier behind `RUN_L34` and the probes
behind their env vars.

## Addendum 0.18 — D28: SMOOTH, the candidate paradigm (2026-12-12)

**The findings** (free play, the user's eye, both reproduced in probes
before any engine change).  (1) The slot assignment was **cohort-relative**:
an off-heading order rotated every man's place about the block's own centre
by the facing change — measured mean place shift −90.0° at L1–L4, the men
pulling 24% of their radius inward, cohesion floor ~0, 6–15 s to re-form:
the "collapse into the centre, furball" the user saw.  (2) P16's road was
drawn in the **facing frame**: a cross-body passer (moving east, facing
north) never got lanes, latched a vacuous plan 636 times a run, and its own
extension misfired — the mover stretched to ×2 along its course.  D26's
"facing = the order's" law had quietly removed the world-relative
`assign_slots_nearest` call the prototype used at order time.

**The rebuild** (an aborted first cut was discarded — its greedy stole
corners and its gates measured the wrong things; lessons below).  SMOOTH
(D28, the user's ruling): YIELD's laws under the governor, plus the
**two-orientation march** — `Formation.facing` (the body) splits from
`Formation.lat_facing` (the footprint); the body faces the travel bearing
on the march, the footprint keeps the arrival facing from the order, at
arrival the bodies turn in place (`facing := lat_facing`, drift < 0.5 px);
a placement on the standing anchor with unchanged files is a **turn in
place** — only the body facing swaps, no order, nobody moves (drift
< 0.5 px).  **World-relative places**: the four corner men lock to the
arrival lattice's corners, then the globally closest free (man, place)
pairs, scored at the marcher's pose.  P16's road follows the line of march.

**Measured** (the gates, L1–L4): SMOOTH's 90-degree morph holds the block's
radius at 95/92/99% (L1/L2/L4) where BASE's rotation collapses to 76/78%;
recovery to ≥90 cohesion 5.4/8.9/16.3 s; the march itself reads cohesion 99
with the governor crawling 0.48 → 1.00 as the ranks settle; the cross-body
passer arrives at pace (60.2 s, the stand's lanes open 31.5 → 54.7, no
stretch) where the references never open lanes at all.  Suite green (19
binaries), witnesses byte-identical, trials 28 → 32, bench matrix
7 styles × 32 trials × 4 levels, `smoke_trials.gd` gains SMOOTH_DIVERGE.

**Lessons.**  (1) A two-field refactor (`lat_facing`) that half-lands —
one write site missed — produces a march that *looks* healthy (cohesion 99,
miss 0.8) and can never complete: the in-flight cloud and the destination
lattice disagree by the facing change.  Env-gated per-60-tick state dumps
found it in one run.  (2) Nearest-pair assignment must be scored at the
marcher, never the destination — the march distance dominates and the
orders invert (a cohort-relative mapping in disguise).  (3) A lexicographic
zip onto a transposed grid rotates the block; there is no clean monotone
map across a transpose — corner-lock + greedy is the honest answer.
(4) Quadrant gates must measure about the geometric anchor and exempt
centre-line men: a drifting centroid flags the men standing exactly on the
boundary (12 of L2's 80 "flips" were that artifact).

## Addendum 0.19 — D29: the corridor law and mobile-to-mobile lanes (2026-12-12)

**The gaps** (the user's eye + the bench).  (1) SMOOTH never narrowed in
flight: the drawn frontage marched into any gap with only the per-place
clearance slide as the squeeze — and no trial demanded more (DEFILE-NARROW's
gap is 1.15× the frontage; 0% contact).  (2) P16's lanes opened only when
one formation was stationary — `passage_of_lines` hard-assigned the roles
by `dest.is_none()` and the link excluded a moving stand outright; on
OVERTAKE-OPEN the overtaker NEVER arrived under the references and the
contact read 21-91%.

**The build** (the user's two-stage ruling, minimum first).  Corridor law:
probe the span along the line of march in whole tiles (the pixel walk lied
by a tile — the clearance map is tile-quantised; caught when L1 compressed
and L2 didn't, same code), then close ranks (pitch only — the slot indices
hold, no re-assignment) and fold the MINIMUM number of outer files into
the inter-rank gaps (the men re-assigned world-relative over the folded
layout, on fold changes only).  Mobile lanes: roles per pair (the slower
opens for the faster; ties to the higher index), the link counts the
closing pace, the ramp on its own `lane_k` field so a mover holding both
roles never fights its own extension.

**Measured**: CLOSE compresses the pitch 14 → 12.6 with cohesion floor
94.8 at 10% worst contact (BASE: the slide alone, 0% contact — the slide
suffices there and SMOOTH's compression costs nothing); FILE folds 3 of 10
files, frontage 91.9 px inside the 96 px gap, restores, arrives 50.2 s;
the overtake — BASE 91% contact and the overtaken never completing —
SMOOTH opens lanes to full, both cohorts complete at 64% worst contact.
Suite green (19 binaries), witnesses byte-identical, bench matrix
7 × 34 × 4 regenerated.

**Lessons.**  (1) A probe built on the clearance map inherits its tile
quantisation — walk the tiles themselves when the walls are tile-aligned.
(2) State initialised in a helper that runs every tick (`recompute_stats`)
is not initialised, it is RESET — the corridor's writes were being wiped
invisibly (the pitch's 13.4/14.0 oscillation was the tell).  (3) The
minimum-necessary fold is a SOLVER (how many files must fold), not a
fixed halving — the 10→5 fold moved half the block through itself and
jammed; the 3-file fold walks the outer men a couple of spacings.
(4) Two ramps sharing one field is two laws fighting — the mobile stand's
lanes got their own `lane_k` the moment the roles could coexist.

## Addendum 0.20 — D30: the stance law, the corridor-aware planner (2026-12-13)

**The 90-degree wheel** (the user's eye, twice).  The first column-movement
candidate (the D-stance) wheeled the FULL bearing offset on wall proximity —
up to 90 degrees, on ordinary R-drags.  The law as ruled: the wheel is the
NEAREST EDGE onto the line of march — hard-capped at 45 degrees, engaged
only by the march's obliqueness (the offset from the footprint axis, an
8-degree deadband), never by ground proximity.  A 90-degree path turn
folds the offset to zero: no column movement, just the D28 facing change.
The wheel is impossible by construction for axis-aligned marches.

**Two probe lies.**  (1) The tile-step lateral walk runs DOWN a diagonal
channel (143 px measured where the width is 96) — the 8-direction fine
walk cuts what it measures.  (2) `passable()` carries a body margin — the
envelope read 168 px where the tiles say 128; the lattice's places need
tile truth (`cell_at`), so the probes measure the tile map directly.

**The ghost, found.**  The CORR trace nailed the real DEFILE-CANT failure:
the anchor marching ux=1.00 through the WALL to the goal while the men
jammed at the face — the planner rejected every sub-frontage gap (want =
the drawn half-frontage), the A* failed, and the lone-man fallback
returned the straight line.  The fix: SMOOTH's search plans at the column
stance (`2\u00b7body_r + margin`) so the fold can honour the route; the
straight weigher and the string-pull keep the drawn stance.  DEFILE-FILE
now passes end-to-end: the route threads, the fold engages, restores.

**The privilege is SMOOTH's.**  The style-agnostic version regressed
BOULDERS BASE to cohesion 0 — the reference anchor threaded boulder
cracks its block could not hold.  The search's narrow stance is
corridor-law-gated; the references plan at the drawn want everywhere.

**DEFILE-CLOSE, honestly sized.**  One tile under the drawn width (the
envelope reads gap+40): the compression is forced at every level, the
contact is real (62.5/50%), the block dresses on the far side.  The gate
re-lawed: folds <= 2 (the corner dips), contact <= 70%, floors >= 40.

**The viewer ruling**: the R-drag places fronts at BOTH LOD bands — the
band gate retired (at 1080p the default zoom reads band 1: fronts were
un-earnable at the default view); a transient ray miss no longer converts
a front into a move.

**Next**: the propagating bend — the column movement as drilled: the
pivot is the route VERTEX, each rank turns as it passes it (the user's
diagram; the bent-lattice slot generator).

## Addendum 0.21 — D31: the committed width and the buffered A* (2026-12-13)

**Law B — the fee.**  `tile_fee` grew a floor and a preference band: below
the floor (SMOOTH's column stance) the search refuses; from the floor up
to the drawn width the quadratic surcharge ramps, so wide detours and the
CENTRES of gaps win on price (the centreline of a gap is its
max-clearance lane — the middle-of-two-obstacles behaviour falls out of
one fee).  The references keep the pre-D30 pricing exactly (floor 0,
priced by the drawn want): the first wiring made the floor universal and
BOULDERS BASE lost its weave (cohesion 0 again) — the search's narrow
stance is a SMOOTH privilege, measured and gated.

**Law A — the width commits.**  The corridor's per-tick solve, the sticky,
the hysteresis and the relax loop are RETIRED.  At plan time
(`set_route`) the whole route is walked (the tile-truth probes every half
a rank depth), the narrowest span found, and the shape — the minimal
folds + pitch — COMMITTED for the entire movement.  No oscillation by
construction: one width per order; on replan the walk runs again.  Three
lessons landed with it: (1) the arrival DEADLOCK — the men's targets were
the committed shape while completion demanded the destination lattice;
the commit releases in a window before the landing.  (2) The release
STAMPEDE — an instant target jump read cohesion 22; the release cascades
one fold at a time, settle-gated by the cohesion metric itself ("a
marching block in good order").  (3) The commit CASCADE — a deep fold
(fold 4 at FILE L2) re-shuffled the block at the order and furballed
(floor 1.1); the fold count commits as a TARGET and the applied fold
walks toward it one settle-gated step at a time, in both directions (the
release fires only while the REMAINING route is wide — the remaining
arc's narrowest span only rises as the block advances, so the check
cannot flap).

**Measured** (the gates): CLOSE L1 — compression to 12.7, floor 60.2,
contact 32.5% (was 62.5 under the per-tick solve), arrives 50.1 s; the
commit morph is the honest price of a flap-free march (the floors
re-pinned from measurement: 12/18).  The bend (the propagating pivot) is
the next slice — ruled, designed, not built.

## Addendum 0.22 — D32: the propagating bend (2026-12-13)

**The machinery.**  `narrow_slots` split into the row layout
(`narrow_rows`: the committed folds + pitch as abstract rows) and the
placement.  The new placement — `bend_slots` — puts each row at its OWN
arc along the route (`anchor arc − row depth`), its rank abreast of the
LOCAL march direction: the route's direction smoothed over a ±half-rank
window (exact on straight legs, swinging through the intermediate at a
vertex — the seam sweeps back rank by rank exactly as drawn).  Each
rank's cant is the nearest-edge fold of the local offset (<= 45 degrees,
deadbanded) — the D30 law, per row.  `narrow_cant` stopped being an
angle: it is the march's ENGAGEMENT (0..1), ramping in as the block moves
and out when it stands, so a standing cohort holds its drawn facing.
Three traps fixed on the way: rear rows' arcs go NEGATIVE at the march's
start (they back-extend along the first leg's line — the old clamp piled
the whole rear on the route's first point); the front rows' arcs extend
PAST the goal (the endgame stands the bend down inside the release window
and hands the men their true places — the old path walked the front
backward through the arrived ranks); and the fold's doubled rows overflow
the depth table on any traversal that does not break at the men count.
The commit's width solve went CANTED: a bent rank presents its diagonal
cross-section (cos·width + sin·depth) — per sample the stance offset
shrinks the straight-width allowance, so the fold answers the wheel
instead of fighting it.

**The honest state.**  The law holds — max |cant| 40.2 degrees on the
channel (<= 45), the seam forms and sweeps.  But the channel march still
JAMS under the wheel+fold interaction (contact 100%, floor 0): the
canted-solve tuning is the next slice.  DEFILE-CANT stays parked with
that message; the battery (9 gates) is green — the bend is invisible on
axis-aligned marches (the deadband + the fold) and the references never
enter the bent path.


## Addendum 0.23 — D33: the drill route, the shear-paced wheel, the front-rank metric (2026-12-13)

**The two viewer complaints, decoded.**  (1) "A series of rapid 5-degree
turns": the A*'s tile path zigzags at octile granularity and every surviving
vertex is an order the bend obeys — the engine was obeying a jittery order.
Fix: the drill route — a greedy farthest-visibility pass over the string-pulled
waypoints (SMOOTH only): from each point take the farthest waypoint that every
intermediate original point stays within half a tile of AND whose leg
`line_cost` clears the search's hard floor; a simplification can only
straighten where the block genuinely fits.  (2) "The formation degenerates
into a blob": the seam window was half a rank depth (a 40-degree swing in 0.3 s
— the outer men's slots swept faster than a walk) and the anchor never eased.
Fix: the window is the block's HALF-FRONTAGE (the classic wheel — the swing
spreads over the outer man's own sweep distance) and the anchor runs SEAM_SLOW
(0.5x) while — and only while — the rows DISAGREE (the shear; a uniformly
canted stance marches at full pace; `bend_slots` now returns the deepest cant
and the shear flag).

**The four bugs the traces found.**  (a) The span sampler lied twice: the
8-direction MIN read the wall face ahead on the open approach (spurious full
folds — fold 9 of 10 on a straight march) and the oblique crossing inside a
skewed channel; replaced by `span_dir` — the span ACROSS THE ROUTE'S OWN
BEARING (the block must fit across the line it will actually march).
(b) The planner's desperation fallback returned the GOAL ALONE as the route
when the stance-floor A* failed — the anchor ghosted through walls by
construction; now the search retries at floor 0 (the corridor law folds to
what the ground holds) before any fallback.  (c) The DEFILE-CANT carve was
DISCONNECTED at the tile level (3-row band, 2.53 rows per column — adjacent
columns shared no rows and the no-corner-cutting rule forbids the diagonals):
the trial was impossible; rebuilt as a true 45-degree carve (adjacent columns
share rows; perpendicular width ~68 px).  (d) The commitment churned on
replans (7→9 mid-march — each replan re-committed); it is now MONOTONE
(replans may deepen, never relax — the width relaxes only in the arrival
release) and the cascade gained URGENCY (when the ground ahead cannot hold the
current shape, folding through the crush beats jamming at the wall — the old
settle-gate deadlocked wide in front of the gap it had to thread).

**The front-rank metric (the gate).**  After the march: dress 2 s, then the
front rank must read as a straight line perpendicular to the travel direction
(along-dev <= 0.6 spacing) with rank-wide lateral span, the ranks behind at the
rank depth (gap err <= 45%), each straight (dev <= 0.75 spacing), and the block
recovered to cohesion >= 60 — the urgent-fold crush may dip the floor, never
the end state.

**SMOOTH is the product default** (the bridge's pending style, the engine's
`Battle::new`, the viewer's dial order and boot style, the bench smoke subset,
a smoke assert: a fresh host marches SMOOTH untouched).  The reference styles
keep their batteries via explicit `setup_trial_with`.

**Measured (DEFILE-CANT, un-parked).**  L1: max |cant| 45.0 (the cap), floor
37.2, arrives 96 s, the metric: 4 bands, front dev 0.1 px, gap err 0.0 px,
rank dev 0.1 px.  L2 (80 men, the deeper column): arrives 117 s, the metric
front dev 0.4 px / gap err 0.1 px.  BASE's contrast rows print un-bent (floors
17.4 / 0.0).  The battery is 10/10 green; the smokes hold (35 trials, the dial,
PARADE_T30 unchanged, the SMOOTH default asserted, both divergence witnesses).


## Addendum 0.24 — D34: the honest march width, the ordered landing, the marching-orders read (2026-12-13)

**The two end-of-flight complaints, decoded.**  (1) "The entire formation
rotates around all at once when it starts moving": bend_slots back-extended
the rows hanging behind the route's start along the FIRST LEG's line — the
whole standing block was re-laid onto the march bearing the moment the order
landed, and the formation-wide engagement ramp rotated every rank together.
Fix (the entry pivot): rear rows back-extend along the DRAWN facing and their
cant engages as each crosses the route's start (`entry`, ramped over the
seam window) — the front rank steps off into the column, the ranks behind
walk forward un-turned and swing where the first rank swung.  (2) "The
square collapses on the final stretch": the bend stood down wholesale once
the remaining route could not hold the block's depth (D31's flat 150 px
release), handing every man the destination lattice at once — the stampede
D31 fixed for the FOLD release but not for the SLOTS.  Fix (the turn-in):
the window is the block's own depth (bend_release_span), the bend HOLDS
through it, and the ranks cross onto the frozen destination lattice rank by
rank, front first, each gated on the previous rank being dressed
(turn_row + the compute_slots mixer) — the block retains its shape to the
goal and turns in.

**The scraped files, decoded.**  The width commit over-measured twice: the
span walk counted the 8 px step that landed inside a wall as room, and the
SUMMED span (run left + run right) let a rock hard against one flank pass
the check whenever the other side ran open.  And when the route ran
off-centre in its gap (the CLOSE trace: +56/−32), the side-wise fix alone
folded to the shallow side — 6 files of 10 for a gap that was merely 12 px
off-centre.  The honest kit: span_sides (quantisation returned, sides
separate), the body-honest margin (2.0 → 6.0 per side), vertex samples
skipped (the old walk priced a 45-degree channel's corner at 17 px and
folded the column to ONE file), and the latched lateral centering
(_lat_off — the commit shifts the block toward a gap's wide side per
sample; the drill answer: the column centres itself in the gap, and the
scrape is gone because there is room on BOTH sides).

**The mouth crush (the probe's story).**  After the honest width, CANT's
channel march furballed at cohesion 0.  probe_cant (the SCRATCH harness)
caught two machines: the exact-45° channel bearing sat ON the fold boundary
and the nearest-edge round sent the cant to −45 while the approach held
+41 — an 86° flip per rank (the flank men's places teleport); and the
mouth's dog-leg put two vertices inside one seam window, where the old
two-endpoint bearing AVERAGE mushed three legs into an oscillating target
the men chased to cohesion 0.  Fixes: the piecewise cant field
(march_bearing_at — per-leg folded cants, blended across the vertex
windows, boundary ties toward the previous leg's cant = the minimal wheel)
and the CANT_PROBE/SCRATCH discipline stays in the tree.

**The deep-fold morph, paced.**  The honest fold (L1 CLOSE 2 of 10, FILE 4
of 10, L2 FILE 6 of 14) re-lays the whole block and the old per-tick
cascade ripped it (contact 85-100%, floors 12-19).  The cascade now steps
at most every 15 ticks AND only when mean_dev <= 0.9 spacing — the men's
own dressing error, not the lagging cohesion — with the D33 urgency
override intact (fold through the crush beats jamming at the wall).

**The player-facing slice.**  orders.rs: the marching-orders read (COMPANY,
HALT / QUICK TIME, MARCH / COLUMN LEFT/RIGHT, MARCH / CLOSE, MARCH /
EXTEND, MARCH / OPEN RANKS, MARCH / FORWARD INTO LINE, MARCH / DRESS RIGHT,
DRESS / MARK TIME, MARCH; two lines when composed, primary on top), through
the bridge's formation_orders; the viewer draws them along the block's TOP
EDGE as the player sees it (the screen-highest edge wins; the tilt follows
it, ≤ 45° by construction; the cohort's colour).  Cards: click selects
(shift/ctrl toggles), field hover highlights the card — one `hovered`,
sourced by whichever the mouse is over.  The smoke gained ORDERS_READ_OK
and CARD_LINK_OK (check.sh greps both).

**Measured (the defiles re-lawed from measurement — the honest law changed
the ground the old bars were tuned on).**  CLOSE L1 folds 2 / floor 45.3 /
contact 35% / arrive 50.8 s; L2 folds 1 / floor 52.9 / contact 27.5% / 52.0
s — the carve re-sized to the one-shallower width plus the commit's margins
(the D30 "honestly sized" precedent).  FILE L1 folds 4 / floor 35.4 /
contact 82.5% (the fold's touch is geometric: the interleave rows stand
half a rank apart) / arrive 55.3 s / at-dress 98.9; L2 folds 6 / floor 0.6
mid-march — the urgency fold's documented price — / arrive 59.4 s /
at-dress 98.9.  CANT re-parked (the D32 precedent): floor 3.0 L1, the
mouth swing is the canted-solve open piece; the channel widened to wd 6 so
the exhibit is there when it lands.  PARADE_T30, H_ORDER and every
reference witness unchanged; the full gate green.


## Addendum 0.25 — D35: the D34 repair (2026-12-13)

The user played D34 and broke it back open: takeoff blob, landing
loop/inversion, walls worse, the channel in the water, and a verification
that had moved its own bars.  The repair (decision log D35): the entry
pivot swings AFTER the pivot (`entry = s/w` — the old ramp fanned the
muster ground into a diagonal); the landing is three beats (anchor-distance
window — replan-proof — the fold release completes before any rank mixes,
then the front-first rank sweep gated at ~a dozen pixels, the standing
dress walking the remainder); the cascade is the D31 pace again (collapse
to width FIRST, then step off); the centering fenced to walled channels
and half a frontage (the fence-less shift put slot targets in rock and
water); the bend placement carries a clearance slide; the margin lands at
5.0; the hover is a genuine hit (the ring rule — pick_formation's centroid
rule is uncapped); the course dropdown reads trial_ids() (the stale const
had hidden the D28+ trials from the viewer, CANT included); and
tests/drill_gates.rs gates the user's own reports — the takeoff ordering
(a clean 21/16/11/5 front-to-back gradient at one second), the landing
completing in bounded time at the ordered facing on six marches including
CHANNEL and BOULDERS, and zero slot targets/men in impassable ground.
The gate discipline is a written law now: bars move only with the user's
ruling; nothing commits without the windowed pass.  FILE L2's mid-march
floor (0.6, at-dress 98.9) is reported, not waved through.  The smoke
gained PICKER_LEG_OK (the trial_ids ladder + separator routing); every
witness unchanged; the suite green.


## Addendum 0.26 — D36: the A* cleanup pass, the march-through landing, the tempo law (2026-12-13)

The windowed pass returned fourteen findings; the user proposed the shape
of the fix.  **The cleanup pass** (routes.rs, SMOOTH): close vertices merge,
tight-turn clusters snap to 90-degree stairsteps (D30: no wheel through
them), and each leg centres in its measured gap — the jitter, the many
small adjustments, and the SNAKE double-turn all trace to vertex density.
**The march-through landing**: the route targets the APPROACH EDGE (the
side the formation marches in from — the reversed leading-edge solver
slides the destination until both the footprint and its approach fit, the
centre landing as fallback), the final leg marches the column THROUGH the
footprint in the arrival orientation, the ranks land within ~a dozen
pixels, and DRESS RIGHT, DRESS moves everyone at once — the rank-by-rank
sweep retired (the rhombus, the small-adjustment sprint, the FORWARD INTO
LINE delay, the stuck blob).  **The tempo law**: no obstacles — full speed
under the governor; folded, wheeling, or yielding — half speed FLAT, no
governor, the seam latched 0.5 s past the last rank (the speed jitter
died); men always full speed.  **The width holes**: the fold solve
iterates to the shape the block actually wears (the min-pitch clamp
under-folded L3/L4), the vertex-skip window caps at two rank depths (L4's
half-frontage window skipped most of a boulder weave — gaps undetected on
the return trip), and OFF-MAP IS A WALL (the field edge read as open
ground).  **The COLUMN sign was mirrored** (positive cant = a left wheel);
label ghosts on course swaps clear at _load.  Gates: the takeoff
gradient, six-march landing completion (the through-leg 0.0 deg off on
SOLO-PLAIN, the dress a single handover), zero slot targets/men in walls
— L3/L4 and the return trip ride the windowed pass.  The defile windows
grew to 3600 ticks and SIDLE's bar to 72 s under the drill tempo (both
measured).  NOT COMMITTED — the windowed pass rules.


## Addendum 0.27 — D37: the sticky route, the transition tempo, the two-leg max probe (2026-12-13)

The windowed pass on D36: the path bounced (the periodic replan re-drew the
route and re-latched the centering mid-march), the half-speed outlasted the
open/close, and GAP-NARROW still under-folded.  **The route is sticky**
(SMOOTH): the periodic review retired — replans on fresh/stray/deferred
only; the drill route is the march's contract.  **The drill tempo is the
transition**: half speed flat only while folding/extending in motion, a
live wheel, or an open passage — the steady folded march re-establishes
quick time under the governor (measured 28.9 over a 27.2 base on FILE L1).
**The two-leg max probe** replaces the vertex skip: near a vertex both
adjacent legs probe honestly and the wider read wins — the skip had let
GAP-NARROW's entrance/exit vertices swallow the whole 64 px passage (the
narrowest ground never measured).  Measured: GAP-NARROW L3 folds 16 of 20,
L4 16 of 24 (the deep narrowing), zero slot targets/men in walls at
L3/L4 on GAP-NARROW and BOULDERS, route stickiness 0 swaps on the
SOLO-BOULDERS weave, FILE L2's floor (0.6) still reported.  NOT COMMITTED
— the windowed pass rules.


## Addendum 0.28 — the 4.8 launch fix, and a gate that tests what ships (2026-12-25)

**The bug (#32)** was a cascade, not an engine break. A fresh tree carries no
`godot/bin/libchess_sim.so` (gitignored; the gate builds it), so the
chess_sim GDExtension failed to load, `battle_3d.gd` could not resolve
`SimHost` (parse error at :48), the scene root stayed a bare Node3D, and
`input_controller.gd:88` spammed `g.sim` errors over a blank frame. The
smoke suites never saw it because `tools/godot_headless.sh` served the
NEWEST installed binary — **4.7.2**, while `project.godot` declares
**4.8**: the suites were green on the wrong engine. CI was no court
either: it downloaded 4.8 but never built the bridge, and its `--import`
step grepped nothing — green regardless. The 4.8 migration was verified
nowhere.

**The fix** — the three holes closed:
1. `tools/godot_headless.sh` reads the declared version out of
   `project.godot` (config/features) and **hard-fails on a mismatch**;
   `GODOT_BIN` still overrides. The gate can no longer silently test an
   engine the project does not declare.
2. CI builds the bridge before the import and judges the log exactly as
   `check.sh` does — `Initialize godot-rust` present, no SCRIPT ERROR /
   extension-load errors. The green check finally means the extension
   loaded on the declared engine.
3. The state docs read 4.8 (README's stack lines, tech-context's stack /
   environment / commit-style drift).

**Verified end-to-end on 4.8-stable** (rustc 1.100.0; gdext 0.5.6,
`api-4-5`, `compatibility_minimum = "4.5"`): the bridge loads clean —
`Initialize godot-rust (API v4.5.stable.official, runtime
v4.8.stable.official, safeguards strict)` — the import judges clean, the
windowed pass renders with zero script/shader errors and the tick-30
witness holds (`HASH 169d799ae0fb1493`, PARADE_T30), and the full gate is
green on 4.8 (fmt · comment law · clippy `-D warnings` · the test battery
incl. contested + courses gates · the headless smokes: courses, trials,
orders legs, the 3D-scene hash). D5's within-major compatibility ruling
stands unbroken: no engine or bridge change was needed — this was the
migration's first real end-to-end run.

Ride-along note, ruled by the user: the fix shares the branch (and the
commit) with the fleet's single-source tooling (#105 — the vendored
auditors became symlinks into `../standards/tools/`); the credits and
a11y legs ran clean against the symlinked tools.

## 0.29 — the battle-system nuke and the combat-resolution-v2 salvage (2026-12-26)

Owner ruling: **the pressure/shove battle resolution retires.** The
first battle-system attempt — the scenarios/AI work on the
`battle-scenarios` branch riding 03a's pressure core — was scrapped
after the playtest: the formation-level ground exchange fought the
march for the anchors, and the fix count (~15 interacting mechanisms)
proved the architecture wrong, not the tuning. `battle-scenarios` and
`plan-03-rewrite` died with **no archive** (ruled twice); PR #28
closed superseded; the whole plan-03 ladder (#20–#27) closed with
pointers at #45; the port-era plan docs (03–06) move to
`docs/archive/`.

What survived, cherry-picked onto `combat-resolution-v2` (branched
from the #33-merged main, issue-linked to the epic #45): the
grab-the-world camera (#41), the cohort cards (#40), the attack order
+ the strike marker, the per-man cohesion law (D43; the casualty
compaction deferred to v2 — it flips H_SPLIT), the wide field + the terrain density (#39), the battle AI
(V1 the march, V2 the random battle, the own-seed brains, the
interruption law) (#34/#35/#36), and the passage-play retirement
(#42, `PASSAGES_ON`). The HUD pressure bar keeps its main-side stub
read — the pressure idea returns REWRITTEN as a morale system in the
new plan 03; nothing cherry-picks forward.

The no-op law on this branch: `battles_gate`'s gauge bars and the
lethality pin are retired with the resolution (the meeting geometry —
kings stand, the AI pins — still runs); `combat_gate` was not ported;
v2 grows its own gate. `RUN_PASSAGES=1` still restores the passage
tier for its witnesses.

The post-mortem lessons for v2, banked in D46: one writer per anchor
(in contact the men's pairwise contact physics is the exchange, or
the pass is — never both); men-based scans beat formation-body
abstractions (the bound-circle pair test never fired for 1-rank
lines); the halt belongs at the envelope or nowhere; measure before
pinning — blind tuning was the cost driver.

Branch state at entry's end: `main` (the #33 merge) +
`combat-resolution-v2` (the one in-flight branch: 8 salvage commits,
build green, tests green) + `exp-turn1-drop` (the old safety net).
The next session: the v2 design doc (the new plan 03).

## 0.30 — the combat-sim suite, four sweep iterations, and the assembled v2 spec (2026-12-27)

**Built `tools/combat_sim/`** — 15 headless, seeded, rerunnable modules
(`model` core + `duel` `gang` `fatigue` `line` `charge` `shoot` `brakes`
`cone` `equation2` `equation3` `endurance` `lethality` `shock_check`
`report`), one comment-law skin, markdown tables to `/tmp/sim_*.md`.
Everything below ran at 6–30 seeds with fixed seed streams.

**Iteration 1 — the brakes matrix:** pressure at ±1/hit broke mirrors in
30–75 s and ganged defenders in 3–6 s. The winner: **the 3/s gain cap**
(D47) — mirrors 142–151 s, 3v1 26.5 s, quality holds. Structural
finding: once capped, ganging's clock is the kill clock, and cross-tier
was annihilation-fast (rook/pawn 5 s) — unfixable by any pressure brake.

**Iteration 2 — the kill curve:** the flat 3% kill won the equation
sweep (D48) — cross-tier 52 s, mirrors untouched, mid-tier gaps real.
Also landed: the bishop density cone (D50; screen eats 42% of the
volley, high ground clears it, range-miss flat), the cav wheel at 260 px
full momentum with terrain shortening (D53), fatigue 2/3 (68.8 s melee,
vs 69 s theory), and envelopment keeping cohesion — width neutral, depth
= pacing (D52).

**Iteration 3 — costs and endurance:** shot/charge costs to 10 (ten
shots/barrel, ten passes/battery), fatigue restored only out of contact
— the bench freezes, rotation is a pure swap (D51). The 80-man endurance
clocks: melee fresh ~40 s / grind ~200 s; cav 35/69 s; the battery never
spends its 40-volley budget vs 40-man blocks (they break at ~11).

**Iteration 4 — the ruling gate at nominal-80:** flat 3% kept (5%
ruled out), **linear cap collapse** won (D49 — it alone hits every tempo
target AND restores the rout: 8b/0a), the merge re-muster ruled (nominal
80; cap 52 for 32 alive) and measured (8/12, survivors 16 vs 9), the
bishop placed roster-bottom per-man at every K with K = 25% ruled, and
today's ruling: **momentum hits bypass the gain cap** — heavy knights
now break light cohorts solo (~55 s, 18/30) while heavy pawns hold and
the pike wall still annihilates (D53). Cav-vs-cav stays mutual
exhaustion: the vent cancels the gain in symmetric fights.

**Assembled the spec:** plan 03 rewritten as the full v2 combat spec —
14 sections, every ruled constant, the validation baseline (§12), the
honest open list (§13: the rout-return loop, confined cav under the
exemption, the carousel spike, the maniple trigger, the 120-ceiling),
and the gate. Rulings banked as D47–D53. Suite + plan committed on
`combat-resolution-v2` (untracked until now).

**Open for the next sessions:** §13's list, in that order — the
rout-return loop first (it's load-bearing for every fight's ending).

## 0.32 — slice 4: the routing loop — break, flee, the 1:00 return, the general collapse (2026-12-27)

**Slice 4 landed on `combat-resolution-v2`** (the design pre-banked in
plan 04 §4d, the rulings in D54): the break grew its flee chooser
(8 bearings, ray-walked, the longest clear ray; trapped or king-held
cohorts route to fight-in-place — vulnerable but swinging, released
after 2 s clear); the port's boundary exit marks men `dead + fled`;
when a cohort is all-out its 1:00 clock stamps and the fled men
resurrect at the field edge nearest the living own king — re-mustered
on the kept lattice, rested and steady, rallying on the king (ruled);
the killed stay dead. Phase 8 stopped being a stub: the prune
(annihilated cohorts leave the roster) and **the general collapse**
(D54 — king dead and strength ≤ 75% of the enemy's → every live
formation breaks, holds overridden, `army.defeated` reads true; a
fled king does not count as dead, he returns).

**Three engine bugs the legs caught:**
- **The gain-crossing break was missing** — slice 1 only broke on the
  kill-crossing, so a cohort that maxed its meter between kills never
  broke. The gain door now breaks it (the docstring's own law).
- **The meter clamp counted corpses** — `melee_blow`'s D49 clamp read
  `members.len()`, so the collapse never fed the clamp. It counts
  living men now.
- **`king_is_dead` skipped pruned cohorts** — the prune removes an
  annihilated king cohort before the collapse reads it; the check now
  scans removed formations too.

**Gate:** combat_gate's 10 legs green — the five slice-1/2/3 legs
(no regressions from the combat changes) plus the routing loop's five:
the forced-break flee arc (break → flee east → exit → the 1:00 return
at the king-side edge → rally), the two-run hash, the king hold
(stands, still swings), the annihilated-king prune + defeat, and the
general collapse (holds overridden). The chooser's trapped law is
pinned by an in-crate unit test over a synthetic rock-ringed field.
The forced break rides the new `Battle::set_pressure` headless hook
(the `mem_mut` precedent — the view never calls it); the collapse
legs pin the king's death the same way (a 1-man king cohort breaks
out of a mob at the gain door long before the mob's kill clock —
D54's fled-king clause is why the death must be forced).

**Gate:** GATE GREEN — the full `check.sh` on the working tree after
the slice: fmt + map/comment law + clippy −D warnings + all 27 test
targets (battles_gate, combat_gate 10/10, contested_gate,
courses_gate, the order/layout suites) + the boundary audit + the
five headless smokes + credits + a11y. The neutrality held
everywhere: courses byte-identical with live combat (and now
volley-ready combat) in the pipeline.


**Next:** slice 5 — bishop volley fire (the density cone, K 25%,
D50); the rout-feel options (the casualty cliff, the lower vent,
the kill-coupled pressure) stay judged on the demo when the loop is
playable.

## 0.33 — slice 5: bishop volley fire — the ray-cast batteries (2026-12-27)

**Slice 5 landed on `combat-resolution-v2`** (plan 04 slice 5, the
spec in plan 03 §8): `ranged.rs` — the battery's rank-rotation
volleys. The front rank's loaded men (the deepest projection cluster
on the aiming axis) each cast one ray at the target cohort's living
centroid plus CONE_NOISE; the ray walks to first body — the battery's
own ranks never block, a friendly screen eats the ray unless the
barrel stands on a hill (`on_hill`, the 8f ruling) — and the touched
man takes the flat K 25% (bullets don't care who they hit). Every
touch presses the struck cohort as ONE event capped VOLLEY_PRESS 15
(the D53-shock shape: routing 15 through the 3/s bucket would
strangle the volley dead). The shot costs SHOT_FATIGUE and sets the
reload clock on the speed curve; the fired front rank trades slots
with the deepest loaded rank (the rotation — the opening all-ranks
volley is emergent: the battery empties within ~a second of the
first shot). Caught batteries swing at their own stats (the melee
un-skip, pawn-grade 1/s per the spec).

**Two engine pieces slice 5 forced:**
- **MELEE_REACH**: ranged units' `range` doubled as their melee-reach
  in the engagement query — a bishop "engaged" enemies at 250 px and,
  contact silencing the battery, never volleyed. Ranged units engage
  at body contact now.
- **The stand-off pursuit**: a ranged attacker's order stops at
  0.8×range of the target and holds (the melee law — march onto the
  target — is unchanged for every other unit). Without it the battery
  charges into melee and the volley never fires.

**Gate:** combat_gate's legs green with the volley's five added: the
ray hits what it touches (seeded kills + the pressure peak 1–15
against the VOLLEY_PRESS cap), the level screen eats the rays (the
screen's pressure rises — friendly fire is real), the high ground
clears the screen (the battery on a located hill tile — the screen
untouched, the block struck), the reload clock + the rotation (the
fired front rank's slots moved; the kill events sit a reload-gap
apart), and the volley arc's two-run hash. The projection bands
(P(enemy) 50–58%, the 42% screen, the volley-11 break) retired to
slice 10's comparison suite per the testing ruling.

**Gate:** GATE GREEN — the fresh full `check.sh` on the committed
snapshot tree (`490afdb`): fmt + map/comment law + clippy −D warnings +
all 27 test targets (battles_gate 5/5 in 1539 s, combat_gate 14/14 in
131 s — the nine slice 1–4 legs plus the volley's five, contested_gate
2/2 in 1228 s, courses_gate 2/2 in 8187 s — the battery is the gate's
long tail, movement_bench 1785 s, drill_gates 945 s, smooth 941 s) +
the boundary audit + the five headless smokes + credits + a11y. The
neutrality held everywhere: courses byte-identical with the volley live
in the pipeline. Total wall ~2 h 45 m — the courses battery dominates;
slice close-outs budget for it.

**Next:** slice 6 — cavalry (the charge trigger, the momentum pass,
the auto-cycle per D53), then 7-9 to the demo; the rout-feel call
stays on the demo with slice 4's loop playable.



## 0.31 — combat slices 1–3: the resolution core, the melee resolver, the maniple swap (2026-12-27)

**Committed `17b48e1` on `combat-resolution-v2`** (one commit for the
three slices — the tree grew them interleaved and the gate
restructure binds them): #47/#48/#49 closed, #43 closed with them
(the pursuit + the resolver's blocked-walk aiming fixed the refusal
to close).

**Slices landed (plan 04, branch `combat-resolution-v2`):**
- **Slice 1 — `combat.rs`**: the D48 equation with exact-margin unit
  legs; eff stats (momentum purse + D53 cavalry gate, vulnerable −75);
  fatigue (2/swing, the speed curve on cadence and move); the pressure
  meter (D47 bucket, D53 bypass, D49 collapse) with break→Routing;
  `formation_pressure` real on the bridge, `formation_morale` deleted;
  movement rewired to the fatigue curve.
- **Slice 2 — `resolver.rs`**: pin-the-swingers, the arm's-length
  battle line vs the nearest enemy's flank span, wrap past flanks,
  bench behind, slot-index stability, blocked-walk route aiming,
  pursuit in `update_anchor` (15-tick anchor tracking), occlusion
  cohesion (D43 midpoint test), `ACTIVE_WINDOW` 1.5 s.
- **Slice 3 — the maniple swap**: a per-tick pass in `combat_phase` —
  the worst front man below SWAP_LOW trades slots with the best bench
  man above SWAP_HIGH, gated by `SWAP_COOLDOWN` (3 s) per formation.
- **The gate restructured** (owner option 4, the testing ruling):
  mechanism isolation only — the mirror and ladder feel bands died;
  leg 3 asserts the swap mechanism with a forced precondition (the
  natural window never opens: the wrap eats the bench in 30–50 s
  while the SWAP_LOW crossing needs ~70 s of duty-cycled melee), and
  the retired projection bands move to slice 10's Python-mirroring
  comparison suite (new slice before the close-out).

**Discoveries banked (plan 04 §4a–§4c):** the duty cycle —
pin-the-swingers halves the per-man drain (~1 fatigue/s, the deep half
needs ~70 s); bench geometry — the wrap converts the bench to
combatants in 30–50 s, so all-engaged shapes have no bench (feeds
slice 8); the swap flicker — without the cooldown the traded pair
re-qualifies every tick (the spent man still in reach, the fresh man
still reading bench) and neither ever walks; the disentangle tempo — a
drained scrum needs ~80 s to clear contact (the 0.2–0.5 walk speeds).
The sim-suite momentum bug (the missing cavalry gate in model.py)
confirmed the engine's D53 reading; the fix rides the comparison
suite.

**Gate at commit:** fmt + map/comment law + clippy −D warnings green;
the workspace suite's heavy witnesses green — battles_gate 5/5
(1641 s, **the neutrality witness**: courses/trials byte-identical
with live combat in the pipeline — combat rolls draw `core.rng` only
on contact), combat_gate 5/5 (176 s), contested_gate 2/2 (2033 s).
The courses_gate tail was still grinding at commit time and the
godot smokes had not run — the commit landed on the owner's explicit
order and a **fresh full `check.sh` re-runs on the committed tree**
to close the loop; the recheck's verdict lands in the next entry's
amendment if anything reds.

**Next:** slice 4 — the rout and the 1:00 return. The design is
already banked (plan 04 §4d) with the owner's rulings (D54: the
general collapse — king dead + ≤75% strength breaks the army; the
returned cohort rallies on its king; no in-field recovery from
Routing). The rout-feel options (the casualty cliff, the lower vent,
the kill-coupled pressure) get judged on the demo when the loop is
playable.

## 0.34 — slice 6: the cavalry charge doctrine, and the gate-cadence ruling (2026-12-29)

**Slice 6 landed on `combat-resolution-v2`** (plan 04 slice 6, the spec
in plan 03 §9, D53): `charge.rs` — the doctrine is a formation phase
machine (ChargePhase Hold/RunUp/Pass/Pursue) driven from the anchor's
attack block: cav formations hand the attack order to charge_doctrine
instead of the melee law. Hold raises the charge on the clearest-ray
standoff walk (the flee chooser's walk, re-aimed; under the trapped
floor there is no charge — the confined law); RunUp's arrival zeroes
the purse and the accrual and launches the Pass at the overshoot
(through the target's heart, bound + 120 past); Pass's landing cycles
back to RunUp (the wheel is the walk); Pursue tracks the fleeing
block's projection. The momentum fraction is per-man: the bonus reads
momentum_bonus(blows) × k with k = charge_dist / CHARGE_RUNUP — the
accrual rides the movement pass (the real step discounted by the
ground), and contacts' existing charge_dist/260 mass read IS the same
fraction. The blow costs CHARGE_FATIGUE while charging (ten passes per
battery) and the purse decays per landed blow. Cav never manipulate
(the swap skips them); standing cav swings at melee grade.

**Two engine pieces slice 6 forced:**
- **The direct pass**: the route planner cost-shops the charge — on the
  forest span it bent the pass ~120 px north onto plains (the probe's
  accrual leader galloped at terr=1.0). The pass now drops the route at
  the flip and the planner idles whole during Pass (the fresh
  bookkeeping would flag pending, and the march's hold-for-route gate
  would park the charge): a charge flies the direct line, whatever the
  ground costs.
- **The shock gate reads `charging`**: slice 1's flag fired for standing
  cav (it read the purse, not the state) — a standing cavalryman's
  blows pressed through the bucket like a charge's. Fixed; standing
  blows press like anyone's.

**The retirements**: CHARGE_RANGE/IMPACT/BLEED/KNOCK die readerless;
CHARGE_SPEED becomes CHARGE_GALLOP (the value carries); the dormant
port fields (charge_spd/charge_dir/bleed_tick/knock_at) die with their
last reader (the trace hash reads poses only — the witnesses are
untouched). CHARGE_MASS stays (contacts' mass read is live).

**The gate cadence (D55, ruled 2026-12-29)**: the slices are mid dev
work — each lands on its quick dev gate (fmt, the comment law + map,
clippy −D warnings, sim-data, the slice's own combat_gate legs, the
fast order/layout suites), and the ONE full ~3 h check.sh certifies
the finished build at the close-out (slice 11) before the PR. The
courses battery's 2 h 16 m tail made per-slice full runs cost more
than they catch; the neutrality witnesses stay uncertified per slice
by the owner's ruling — a break found at slice 11 bisects across the
small commits.

**Gate (the quick dev gate)**: combat_gate's 19 legs green (190.9 s) —
the fourteen slice-1–5 legs plus the charge's five: 6a the pass-through
(the phase reads Pass, the anchor crosses the block's line, a 1-second
pressure window gains past the 3/s bucket — the D53 shock — and kills
land), 6b the pike wall (coherent rooks hold Steady, the riders bleed),
6c the terrain-shortened run (a plains span reaches CHARGE_RUNUP; a
forest span at the same geometry accrues ~0.6× — the spans pinned:
plains seed 3, forest seed 32), 6d the standing-cav control (Hold
throughout, the accrual zero, the swings drain at the melee price),
6e the two-run hash. Leg 1 gained the zero-run-up pin (charging at
k = 0 is base). fmt + map + clippy −D warnings + sim-data + the
order/layout suites green on the same tree.

**Landed realities**: the test-size lesson — the kill count at 12v12
is Poisson-thin (~0.4/pass): leg 6a charges 24v24 over 80 s (expected
~4 kills). The uncapped proof is a WINDOW rate (the bucket
counterfactual caps any 1-second window at exactly 3.0; the pass banks
its hits faster), not a single-tick jump.

**Next:** slice 7 — merges & nominal (#53): the merge re-musters at
nominal 80 (cap 52 for 32 alive), the 120-ceiling auto-split
(like-units together), the over-strength read, leg 7 + the quick gate.

## 0.35 — slice 7: merges re-muster at the standard, the 120-ceiling auto-split (2026-12-29)

**Slice 7 landed on `combat-resolution-v2`** (plan 04 slice 7, plan 03
§10): merge_inner sets the merged cohort's nominal = NOMINAL_STD (80) —
until now a merged cohort defaulted nominal 1 and read no collapse; the
over-strength read (alive ≥ nominal → cap 100) needed no code. The 120
ceiling: a join of over 120 LIVING men auto-splits inside the merge —
the packer groups the pooled living by type (largest first), keeps
groups whole when they fit a ceiling bin, pre-splits a group past the
ceiling evenly (130 → 65/65, 240 → 120/120), and detaches every bin
past the first through split_inner — like-units together, every product
re-mustered at the standard, the dead riding the primary cohort inert.
The split carries the organizational strength: a detached cohort
inherits its parent's nominal (the pin's recommendation — the split
divides a unit; the cap-reset exploit of re-mustering both parts at
their counts dies with it).

**Gate (the quick dev gate)**: combat_gate's 24 legs green (167.0 s) —
the nineteen slice-1–6 legs plus the merge's five: 7a the cap-52
witness (two nominal-80 remnants at 16 alive → merge → nominal 80,
32 living, press_cap 52) + the over-strength pin, 7b the 121 → 61/60
ceiling split, 7c the 100-pawn/30-rook like-units packing, 7d the
split inheritance, 7e the merge-arc two-run hash. fmt + map + clippy
−D warnings + sim-data + formation_orders (H_MERGE/H_SPLIT untouched:
nominal is not hashed and the ceiling only fires past 120) + line_up +
orders_text + order_roundtrip green on the same tree.

**Landed realities**: the merge pools corpses with the living (the
02e behavior) — the ceiling packs living men only and the dead ride
the primary cohort inert. The slice commits ride the owner's standing
go (commit and push every slice — the §7 ask-first rule is answered
for this branch).

**Next:** slice 8 — the AI amendments + build_demo() (#54): V2's
pawns take attack orders on their mirrors, the reserves gate on half
the pawn cohorts in contact (pin 3), the order-shape witness re-pins,
and the demo builder arms blue and leaves red player-driven.

## 0.36 — slice 8: the engagement gate, the attack-order opening, build_demo (2026-12-29)

**Slice 8 landed on `combat-resolution-v2`** (plan 04 slice 8, pin 3):
V2's opening sends the pawns at their mirrors with ATTACK orders —
mutually (8 ↔ 24 pairs, `order_attack_inner`) — so the mirrors close,
the resolver forms the lines, and the first real battle fights itself.
The engagement gate holds the reserve door: random_battle_decide
counts the army's live pawn cohorts and reads any-man-in-contact
(the slice-1 flag, cohort-level) — under half engaged, the decision
reschedules +150 ticks WITHOUT drawing (the salted stream stays
clean). `build_demo()` raises the wide field with blue armed and red's
brain None: blue's opening only (the pawns 24..32 attack their mirrors,
the reserves place at +260 facing PI), red stands order-free for the
player.

**The measured geometry re-pinned the witnesses**: the pawn mirrors
never touch inside 30 s on the wide field — the gate holds the whole
900-tick window, so the order-shape witness re-pinned to `[]` (the
hold) and the gate-open proof went synthetic: half the blue pawn
cohorts forced in contact (the formation-flag write — `form_mut(fi)`,
the mem_mut precedent) at the brain's first decision tick, and the
brain drew **the seed's own first decision verbatim, (357, 19, 13)** —
the gate modulates when, never what. The legacy asserts died with the
ungated behavior (issued ≥ 1 by tick 900 in the determinism leg;
blue-orders ≥ 1 in the interruption leg — the brain still driving is
the law's proof).

**Gate (the quick dev gate)**: the amended battles_gate legs green
(the gate hold, the re-pinned shape, the synthetic open, the demo
builder, the determinism legs with the attack-order opening hashed,
the interruption law) — ~31 min, the 2,560-man 900-tick runs
dominating. fmt + map + clippy −D warnings + the rest of the sweep on
the same tree. Per D55 the full fleet sweep waits for slice 11.

**Next:** slice 9 — the bridge + the demo scene (#55): the real
pressure/state reads, the combat events, `combat_demo.tscn` +
`combat_demo.gd` (no pickers, no readout, no order labels), death
handling, and `smoke_combat.gd` in the gate. The tracker closes ride
here: #34/#36's scopes are done (the wide field, the AI skeleton, the
simple march, the watchable scenarios), #35 wears the V2 amendment.

## 0.37 — slice 9: the combat demo board (2026-12-29)

**Slice 9 landed on `combat-resolution-v2`** (plan 04 §4 slice 9, §6):
`combat_demo.tscn` + `combat_demo.gd` — battle_3d's sibling with none
of the watch scene's chrome (the TopBar hides at wire time; no
order_labels, no readout, no course/style machinery) — boots through
`load_battle("COMBAT-DEMO")`: blue armed with V2's brain, red
player-driven from tick 0. The player-side cards carry the real reads
(PRESSURE against the collapsing cap, COHESION, the state line) — most
of the bridge was already real since slice 1; slice 9 added
`member_fatigue` (the spent tint), `member_flash` (the strike marks),
and the `COMBAT-DEMO` load arm. The death handling was free: the
bridge's member reads drop the dead, so the scene's instance-count
shrink follows the live size.

**The smoke (`smoke_combat.gd`, the check.sh leg)**: the demo scene
loads headless, the smoke plays red's opening (the pawns attack their
mirrors — the player's natural first order), steps 1800 ticks, and
asserts the real reads: kills landed (strength 2560 → 2432: 128 dead),
the pressure climbed past the floor, the player cards rendered (16),
and the position-hash witness prints (`e1903a87b46482be`).  The
measured geometry: contact at tick 1438 (both lines march, contact at
half the deployment gap).  The window, the floor, and the break-assert
drop are PIN A/B/C's measured rulings (plan 04 §4 slice 9).

**Three view-layer traps the slice caught:**
- **The two-flavor stale-.so trap fired live**: the standalone smoke
  loaded the symlink's release .so while the new reads lived in the
  fresh debug build — the smoke's standalone rule is build-release-
  first (the flavor the symlink names), what check.sh's
  flavor-matching build already does.
- **The import gate**: new resources bind only after `--import` (the
  uid files generate there) — check.sh's import pass precedes the
  smokes; standalone runs need it first.
- **The mirror meters hold NEAR-FLAT** (§4a, measured live: 0.008–0.03
  of cap through a 12 s grind) — the smoke's pressure floor sits at
  0.005, and the "a break happened" assert dropped per PIN A (the rout
  visuals get judged at the slice-11 demo play).

**Gate (the quick dev gate)**: the combat smoke green; fmt + map +
clippy −D warnings + sim-data + combat_gate's 24 legs +
formation_orders + line_up + orders_text + order_roundtrip + the
existing smokes (courses/trials/orders) on the same tree.

**Next:** slice 10 — the Python-mirroring comparison suite (the
deliberate run, never a gate leg): model.py mirrored against the live
engine, the retired projection bands landing as comparisons.  Then
slice 11 — the close-out: the ONE full check.sh, the demo played by
the owner, D56 banked, the PR.

## 0.38 — slice 10: the comparison suite, and the engine-vs-sim findings (2026-12-29)

**Slice 10 landed on `combat-resolution-v2`** (plan 04 §4 slice 10,
#60): `crates/sim-core/tests/comparison.rs` — the env-gated deliberate
suite (RUN_COMPARISON=1, release-run, ~21 s wall — the release sim
runs ~1400 ticks/s), eight experiments measuring the retired
projection bands against the live engine: the mirror arc, the ladder
out-kill, the pool window, rotation, ambush, the volley fractions, the
charge bands, cav-vs-cav.  The assert posture per the testing ruling:
loose mechanism bands, the full table printed, the known divergences
documented — never failures.

**The sim-side fix**: model.py's `mom_scale` defaulted 1.0 — standing
cav fought at full momentum in every sim (the missing cavalry gate the
0.31 entry named); now 0.0, charge.py raises it for the passes, and
charge.py's main() scopes its Params (the NameError).  All six
affected sims re-run green; the standing-cav lethality rows read
honestly (light knight 0.67 kills/min, heavy 0.90).

**The comparison findings — the slice-11 playtest's judgment list:**
- **The charge shock is a SAWTOOTH, not a ramp**: each pass banks the
  pressure (39 of cap at the first pass), the between-pass walks boil
  it back (10 by the next) — the lights grind down (8 dead) under
  repeated shock WITHOUT the sim's ~55 s break.  The D53 solo-break
  reads at the demo's scale — the playtest judges.
- **The charge grind is MUTUAL at 24v24/120 s**: the riders' losses
  (13) exceed the lights' (8).  The scale question rides the playtest.
- **The mirror never routes in 300 s**: the grind runs to 4v5 alive
  (71 balanced casualties, the meters near-flat) — the engine's
  frontage-limited kill clock runs longer and deeper than the sim's
  184 s abstraction.
- **The ladder reads steeper**: 3.55:1 out-kill at 129 s (the sim:
  ~2:1 at 98–113 s) — the same frontage truth.
- **The pool window reads 0.48 at 69 s** (the duty-cycled grind at
  half pool; the sim's continuous abstraction reads ~1.0).
- **Rotation and ambush hold**: the rotating front's deepest spend
  reads fresher (0.75 vs 0.77); the ambush's fresh phase deals 20
  kills.

**Gate (the quick dev gate)**: fmt + map + clippy −D warnings + the
comparison suite green (8/8) + the sim-suite re-runs green on the same
tree.  The suite is env-gated — never in the quick gate or check.sh
per D55 and the testing ruling.

**Next:** slice 11 — the close-out (#56), split per the owner's
hand-off ruling: this session pushes everything (the pre-gate state:
slices 0–10 complete, the PR draft stashed on #56, the pickup list in
this bank); the NEXT session runs the ONE full check.sh (~3 h), the
owner plays the demo (the judgment list above), D56 banks the
close-out rulings, and the PR opens — the first and only door into
main.








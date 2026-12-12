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

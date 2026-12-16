# Progress


## Working now (D37 — the sticky route, the transition tempo, the two-leg max probe, 2026-12-13)

- **The route is STICKY** (SMOOTH): the periodic REPLAN_TICKS review retired
  — replans on fresh/stray/deferred only.  The cleanup-passed drill route is
  the march's contract; the mid-march re-draws shifted the vertices,
  re-latched the centering, and bounced the block (the D36 bounce report).
- **The drill tempo is the TRANSITION**: half speed flat only while folding
  or extending in motion (or a live wheel / an open passage) — the steady
  folded march re-establishes quick time under the catch-up governor
  (measured 28.9 over a 27.2 base on FILE L1, never pinned at half).
- **The two-leg max probe** replaces the vertex skip in the width commit:
  near a vertex both adjacent legs probe honestly, the wider read wins —
  the skip had let GAP-NARROW's entrance/exit vertices swallow the whole
  passage (the narrowest ground never measured).
- **Measured**: GAP-NARROW L3 folds 16 of 20, L4 16 of 24 (the deep
  narrowing the user asked for); zero slot targets/men in impassable ground
  at L3/L4 on GAP-NARROW and BOULDERS (the walls gate now covers them);
  route stickiness 0 swaps on the SOLO-BOULDERS weave; FILE L2's floor 0.6
  (at-dress 98.9) still reported to the user.
- **NOT COMMITTED** — the user's windowed pass rules.  D37 banked; dev log
  0.27.  Open: the canted solve (CANT's mouth), the windowed pass on this
  build, the bench regeneration.


## Working now (D36 — the A* cleanup pass, the march-through landing, the tempo law, 2026-12-13)

- **The windowed pass on D35 returned fourteen findings**; the user proposed
  the shape of the fix.  **The A\* cleanup pass** (routes.rs, SMOOTH): close
  vertices merge (column movements separated by a minimum), near-right
  turns snap to axis stairsteps (D30: no wheel through them — the SNAKE
  fix), and each leg centres in its measured gap (the straightish line down
  the middle of multi-width runs).
- **The march-through landing** (the landing v3; the sweep retired): the
  route targets the APPROACH EDGE — the side the formation marches in from
  — via the reversed leading-edge solver (`fit_lattice_with_approach`: the
  destination slides until the footprint AND its approach both fit; the
  centre landing is the fallback), the final leg marches the column THROUGH
  the footprint in the arrival orientation, the ranks land within ~a dozen
  pixels, and DRESS RIGHT, DRESS moves EVERYONE at once (the rhombus, the
  small-adjustment sprint, the FORWARD INTO LINE delay, the stuck blob: all
  the sweep's children, gone).
- **The tempo law**: no obstacles — full speed × the catch-up governor;
  folded, wheeling, or yielding (the slower of the pair) — HALF SPEED FLAT,
  no governor; men always full speed.  The seam latches 0.5 s past the last
  rank's clearance (the speed jitter died); the orders read flips COLUMN
  LEFT/RIGHT, MARCH → QUICK TIME, MARCH with it.
- **The width holes**: the fold solve iterates to the shape the block
  actually wears (the min-pitch clamp under-folded L3/L4 into the
  mountain); the vertex-skip window caps at two rank depths (L4's
  half-frontage window skipped most of a boulder weave — the undetected
  gaps on the return trip); OFF-MAP IS A WALL (the field edge read as open
  ground and the block bunched on it).
- **The COLUMN sign was mirrored** (positive cant = a left wheel — flipped);
  label ghosts on course swaps clear at _load.
- **The gates** (drill_gates.rs): the takeoff gradient (21/16/11/5 deg at
  one second, the rear never leading), six-march landing completion
  (2.5-9.2 s past the anchor's arrival, 0.00 deg off, the through-leg 0.0
  deg on SOLO-PLAIN, the dress a single handover), zero slot targets/men in
  walls on the trials and courses.  The defile windows grew to 3600 ticks
  and SIDLE's bar to 72 s under the drill tempo (both measured).  FILE L2's
  mid-march floor (0.6, at-dress 98.9) still reported, not waved through.
- **NOT COMMITTED** — the user's windowed pass rules.  D36 banked (decision
  log); dev log 0.24-0.26.  Open: the canted solve (CANT's mouth), the L3/L4
  windowed re-run, the bench regeneration.


## Working now (D35 — the D34 repair: the pivot-side swing, the three-beat landing, the fenced centering, 2026-12-13)

- **The user played D34 and broke it open** — takeoff blob, landing
  loop/inversion, walls worse, the channel in the water, self-certifying
  verification.  **The repair** (decision log D35): the entry pivot swings
  AFTER the pivot (`entry = s/w`); the landing is three beats — the
  anchor-distance window (replan-proof; the arc window reset on every
  replan: the loop), the fold release completes before any rank mixes (the
  index-space scramble: the inversion), the front-first rank sweep gated at
  ~a dozen pixels, the standing dress finishing — the cascade is the D31
  pace again (collapse to width first, then step off); the centering is
  fenced to walled channels and half a frontage (the fence-less shift put
  slot targets in rock and water); the bend placement carries a clearance
  slide; the margin lands at 5.0/side.
- **The new drill gates** (`tests/drill_gates.rs`) gate the user's own
  reports: the takeoff ordering (the front-to-back cant gradient
  21/16/11/5 deg at one second, the rear never leading), the landing
  completing in bounded time at the ordered facing on six marches
  (CHANNEL 80.2->84.7 s, BOULDERS 68.1->81.3, SOLO-BOULDERS 81.0->90.2 —
  the drill landing costs ~26 s over the old collapse-landing, the user
  owns that trade), and **zero slot targets/men in impassable ground** on
  the trials and the courses.
- **The viewer**: the course dropdown reads `trial_ids()` (the stale
  hand-copied const had hidden the D28+ trials — CANT was never
  selectable); _load routes by the separator; the hover is a genuine hit
  (the ring rule — the centroid pick is uncapped).  The smoke gained
  ORDERS_READ_OK, CARD_LINK_OK, PICKER_LEG_OK; check.sh greps all three.
- **The gate discipline is law**: bars move only with the user's ruling;
  nothing commits without the user's windowed pass.  FILE L2's mid-march
  floor (0.6, at-dress 98.9) reported, not waved through.  Open: the
  canted solve (CANT's mouth), the windowed pass, the bench regeneration.
- D35 banked (decision log); dev log 0.24-0.25.


## Working now (D34 — the honest march width, the ordered landing, the marching-orders read, the card links, 2026-12-13)

- **The column movement's two ends, fixed**: the start-of-march now drills
  (the front rank steps off into the column; the rear ranks walk the drawn
  line and swing where the first rank swung — the entry pivot), and the
  final stretch holds the shape to the goal, then turns in rank by rank,
  front first, settle-gated (the turn-in sweep; D31's flat 150 px release
  and its wholesale slot hand-out are gone).
- **The width is honest**: sides-separate spans with the walk's
  quantisation returned, the body-honest margin (6.0/side), vertex samples
  skipped, and the latched lateral centering (`_lat_off`) that walks the
  block into the middle of an off-centre gap — the scraped edge files are
  gone because there is room on both sides.
- **The bend law refined**: the piecewise cant field (`march_bearing_at` —
  per-leg folded cants; boundary ties toward the previous leg's cant, the
  minimal wheel) killed the two mouth-crush machines (the ±45-boundary
  cant flip and the close-vertex bearing mush); the fold cascade paces
  itself (15-tick steps, mean_dev settle-gate) under the D33 urgency
  override.  DEFILE-CLOSE re-carved/re-lawed (L1 folds 2, floor 45.3,
  contact 35%); DEFILE-FILE re-lawed (L1 folds 4, at-dress 98.9); DEFILE-
  CANT re-parked (the honest mouth swing = the canted-solve open piece;
  channel wd 6).
- **The player-facing slice**: `orders.rs` — the marching-orders read per
  state (HALT / QUICK TIME, MARCH / COLUMN LEFT/RIGHT, MARCH / CLOSE,
  MARCH / EXTEND, MARCH / OPEN RANKS, MARCH / FORWARD INTO LINE, MARCH /
  DRESS RIGHT, DRESS / MARK TIME, MARCH; two lines when composed) through
  the bridge's `formation_orders`; the viewer draws them along the block's
  screen-highest edge (tilt ≤ 45° by construction, the cohort's colour).
  **Card links**: click a card → select (shift/ctrl toggles); hover the
  field → the card highlights.  The smoke gained ORDERS_READ_OK and
  CARD_LINK_OK; check.sh greps both.
- The full gate green; PARADE_T30, H_ORDER and every reference witness
  unchanged; the suite green including the new orders_text gate and the
  probe_cant SCRATCH harness.  D34 banked (decision log); dev log 0.24.
  Open: the canted solve (CANT's mouth), the windowed-editor pass for the
  D34 visuals, the bench regeneration.


## Working now (D29–D33 — the drill route, the shear-paced wheel, the front rank; SMOOTH the default, 2026-12-13)

- **The corridor law + the stance + the committed width + the propagating
  bend + the drill route landed on SMOOTH**, each gated: close ranks →
  the fold (D29); the nearest-edge wheel ≤45° and the corridor-aware
  planner (D30); the committed march width — one shape per order,
  monotone against replans, the release cascades at the landing — and the
  buffered A* (D31); the propagating bend — each rank turns at its own
  arc (D32); the A* simplified to the fewest legs that clear the ground,
  the half-frontage seam easing the pace only while the rows disagree,
  the front-rank metric as the end-state gate, the span measured across
  the route's own bearing, the floor-0 A* retry (the goal ghost is dead),
  and **SMOOTH promoted to the product default** (D33).
- **The column movement is DONE and gated**: DEFILE-CANT un-parked — L1
  96 s / L2 117 s through the diagonal at the 45° cap, the front rank
  reading straight-and-perpendicular to 0.1-0.4 px, the ranks behind at
  the rank depth.  The battery is 10/10; the full suite 21 binaries
  green; PARADE_T30 and every reference witness unchanged.
- **The bench** (levels 1–2, 7 styles × 35 trials): SMOOTH coh avg
  84.3 / min 53.1 — the best shape-keeping in the game — contact 17.3%
  (lowest), arrivals 134/156 (tied BASE; +2.9 s mean), 110.9 ms/ktick
  (+12%).  Regenerated into `docs/reference/reports/movement_bench.{md,csv}`.
- The R-drag zoom-band gate is retired (fronts place at both LODs); the
  pick hardening keeps a transient ray miss from converting a front into
  a move.  D29–D33 banked (decision log); dev log 0.19–0.23.


## Working now (D28 — SMOOTH, the candidate paradigm, 2026-12-12)

- **SMOOTH landed** (the user's ruling, D28): YIELD's laws under the
  governor plus the **two-orientation march** — `Formation.facing` (the
  body) split from `Formation.lat_facing` (the footprint); world-relative
  places (corner-lock + the globally closest free pairs, scored at the
  marcher's pose); P16's road on the line of march; the turn in place
  swaps only the body facing.  The five laws are the user's spec verbatim
  (decision log D28).
- **The measured verdict**: the 90-degree morph holds the block's radius at
  92-99% where the references' cohort-relative rotation collapses to 76-78%;
  the cross-body passage (PASSAGE-SIDLE) reads 59.5 s / cohesion floor 55 /
  contact 10% where the best reference (GOVDRILL) reads 74.7 s / 39.3 / 22%
  and YIELD/DRILL/GOVERNED stall outright (v_min 0.0).  PASSAGE-FRONT:
  SMOOTH matches GOVDRILL (56.5 s, cohesion floor 89.0).  Full matrix
  (release, 7 styles × 32 trials × 4 levels) in
  `docs/reference/reports/movement_bench.{md,csv}`.
- **The battery**: 32 trials (the turn trio + PASSAGE-SIDLE joined),
  `tests/smooth.rs` gates the laws (corner, quadrant, order preservation,
  no-collapse, arrival turn, turn in place, march-frame road,
  determinism), the smoke gained SMOOTH_DIVERGE.  Suite green (19
  binaries), witnesses byte-identical.  Promotion to BASE (and retiring
  the turn-3 references) awaits the user's eye on the viewer.
- See dev log 0.18 for the findings, the rebuild story and the lessons.

## Working now (the turn-3 landing — D26/D27 banked, 2026-12-12)

- **The offline turns landed**: turn 1 (D26 — the ultra-simple baseline:
  traffic/dress deleted, moving-anchor lattice, fixed `body_r`, contacts as
  the traffic law, contested ground stays contested), turns 2–3 (D27 — the
  six-style dial, the 28-trial ladder + bench, the contested gate, P16 the
  passage of lines).  Pre-drop snapshot: local branch `exp/turn1-drop`.
- **The viewer**: the trial ladder behind a separator in the Course picker;
  the **Style dropdown** switches the movement model on the live battle;
  `smoke_trials.gd` gates 28 trials × 4 levels, the dial round-trip, a real
  BASE-vs-DRILL divergence, and PARADE_T30.
- **Landing reconciliation**: the drop's 73 comment-law violations folded
  (doctrine → `docs/design/movement_styles.md`); the gate re-pinned to the
  D27 witnesses and gained the trials tier; check.sh builds whichever flavor
  the `.so` symlink names; contested-gate L3/L4 legs + the bench's deep
  levels ride `RUN_L34=1`; `probe_ball` gated; PROJECT_MAP regenerated;
  D26/D27 banked (decision log), plan 02's 02f/02g annotated.
- See dev log 0.17 for the measured numbers.

## Working now (D24 — the goal owns its ground, the destination frozen, 2026-12-11)

- **The D24 traffic rule** (anchor.rs): a cohort never stand-holds for a
  friend that itself has an order (the probe caught the packed-ball
  deadlock: everyone holding for everyone, `hold_d = 0`, the waiver
  rotating); within half a body length of the goal no hold applies at all
  (the seam freeze); a PARKED friend still holds (D23 intact).  LINE-UP
  full deployment measured at tick 1680 (last wheel ~1920).
- **The frozen destination** (`dest_slots`/`dest_anchor`): recorded at
  order time in both orders, re-recorded on the arrival ground-slide,
  retired when the wheel finishes; the intents read and the order flash
  draw the slots AS ISSUED in the arrival facing — no preview snap.
- **The drag facing law** (D24, supersedes D22's half): facing = the
  clockwise perpendicular of the raw drag; share order unchanged
  (left→right on screen).  L→R witnesses bit-identical; PLACE3 pins the
  R→L reversal + the frozen lattice.
- **Camera**: middle-DRAG orbits/tilts; the middle press does nothing;
  right button orders-only.
- **Marks/labels**: facing chevrons in front of what they mark (man +14,
  symbol half +10); per-man marks only on the outer edge
  (`member_slots`); the strength label lifted (LBLIFT 16).
- **LINE-UP in the demo** (`Watch::place` carries the share plan; the
  view, the gate and the tests issue the identical placement);
  smoke_courses loads it at every level; line_up L1 at 2400 ticks with
  the frozen-destination retirement asserted.
- Course bars reproduce UNCHANGED under the new rule (CROSS stuck
  3.00 → 2.67) — dev log 0.14.
- Still open: 02f's CONVOY L2 pawn arrival (the one NO_ARRIVE
  exemption); the windowed editor pass for D24's visual changes.

## D23 (2026-12-11) — Rust canonical, the sizes, the ball-to-line

- **D23 — the JS oracle retired**: Rust is canonical; `tools/proto/` is
  reference reading only.  The ONE table carries 40/80/160/320 (+L4 HOST on
  L3's map); the parity machinery (fixtures, replay loader, h2 serializer,
  trace comparator) is deleted; CONVENTIONS §2.2/§6.2 updated.
- **`courses_gate`**: every course × L1–L4 × two builds hash-equal; the
  behavioral bars are measured from these runs (GAP-WIDE 1.10 s/91.7 coh
  cleanest → FRIEND-LINE 3.00/17.0 face-to-face) + margin; the arrival bar
  gates L1/L2 at 1900 ticks; FIELD rides L1 (L2–L4 under RUN_FIELD=1).
- **`line_up` — the ball-to-line gate**: the disorganized ball placed into
  one line by the view's share math; L1 every cohort completes its
  placement by tick 3000 (deterministic); L4 (RUN_L4=1) no stand-offs,
  stuck ≤ 8 s, within 160 px at 2200; the L1 crossing pinch (~1400 extra
  ticks) is the documented untrained baseline 02f tightens.
- **The D23 stand-off rule** (anchor.rs): goal-wait only on a PARKED
  friend's ground (pad 0, lattice-level), the wait point sticky
  (`point_parked`), moving friends walked through; `blocked`/`resting_at`
  gone; the parked-friend gate proves walk → wait → resume with `dest`
  unmoved.
- **The view**: the mouse hypothetical pruned (Space = the intents overlay
  on hold only), the order flash (frozen route + lattice + front arrow,
  1.6 s fade), the sticker outline (8-tap atlas ring), per-man ground
  chevrons + one per cohort at the LOD, the strength label bottom-right,
  pick_ground/camera clamps from the loaded field (L2–L4 playable), the
  HUD level-4 button.
- **All witnesses re-pinned once** for the new sizes (PARADE_T30,
  H_ORDER, H_MERGE, H_SPLIT, H_PLACE, H_PLACE2); the smoke's constants
  aligned; all seven legs green.  `godot/bin/libchess_sim.so` MUST stay
  the debug symlink (the release demo copy poisoned the view witnesses —
  dev log 0.13 lesson (a)).

## Working now (02e — the formation orders, 2026-12-11)

- **order_place** (03_sim:621): sets filesOrdered/files/slotCount, recompute
  + assignSlotsNearest, the latticeFitsAt/fitLattice ground check,
  destFacing + hold, computeSlots.  The anchor's settle-then-wheel
  destFacing path (dormant since 01c — the courses never order a facing)
  went live under it and is test-barred: the placed cohort lands within
  4 px of the drawn front and wheels onto the drawn facing inside 0.02 rad.
- **merge/split** (03b:206/229): pool at the men's centroid, the larger's
  name unless the join is of similar sizes (≤10%), the strength-weighted
  morale, shock 0.15/0.1, the parent keeps its slot lattice with the
  vacated slots reopening.  Rust-native removal: `removed` + an army-roster
  splice; `core.formations` stays index-stable (§6.6).
- **adopt_members gained the JS's `m.f = this` line** (the muster masked its
  absence; merge/split need it) — a no-op for musters, all fixtures
  byte-green.
- **D21 colour semantics as pre-ruled**: merge keeps the larger's
  `color_id` (fresh for a similar-size join), split draws a fresh one.
- **The gates**: `tests/formation_orders.rs` — 7 tests: the drawn front
  landed + faced, the wall slide, determinism + changed-the-run for each
  order, the refusals touch nothing.  Witnesses **H_PLACE
  `6647605978d46c3c`**, **H_MERGE `bba8009f89951dca`**, **H_SPLIT
  `ed8859f6310f0624`** mirrored by smoke_orders.gd's MERGE/SPLIT/PLACE
  legs (check.sh greps them).  The PLACE leg's sequence is the view's own
  `place_front` math — the view path and the pure path pin each other.
- **The view**: R-drag front line (yellow + per-file dots, 05_render:730),
  alt rings (05_render:695), the DragBox greens for an alt drag, G merge,
  Alt+L-drag split-select → detach via move or front line; dead cohorts
  leave the cards/symbols/labels; the tick-gated view key gained the
  formation count (a merge repaints even while paused).  The 06_input LOD
  gates hold: no front lines or cutting in the cohort band.
- **Bridge**: `order_place`, `merge`, `split` + `formation_files`,
  `formation_spacing`, `member_indices`, `member_positions_of`;
  `mean_slot_dev` skips removed cohorts.  gdext lesson: `PackedArray` has
  no `.iter()` — read through `as_slice()`.
- The trace net stayed green untouched (the courses never call the new
  orders): 18/18 traces, 27 replays, bars.  **GATE GREEN.**

## Working now (02d-tweaks-3 — bake fix, zoom LOD, halt, preview, 2026-12-10)

- **The half-sprite bake bug fixed**: the 256-px re-bake blitted into the
  leftover 128-px atlas (`_store_cell` loaded any existing png).  The baker
  now always creates a fresh atlas; the guard prints every cell's alpha
  bbox and fails on viewport-clipped glyphs.  Atlas: 2560×256, 10 cells.
- **The LOD is all-or-nothing by zoom** (02d-tweaks-3 ruling): one global
  band from the camera's ppu (±0.05 hysteresis) toggles every cohort
  between individual glyphs and the cohort symbol — no half-and-half.
- **The halt order** (`order_stop`, Backspace): resets the order state to
  fresh-muster values; the goal-less anchor brings the cohort to rest.
  Deterministic + come-to-rest + changed-the-run tests green.
- **The route-honest move preview** (Space hold): route polyline + lattice
  pips + the curved facing arrowhead per ordered cohort; the selected
  cohorts' hypothetical to the mouse point at half opacity.  `preview_route`
  runs the REAL planner against a snapshot and restores work/plan_work/
  plan_tick/lastPlan/fc/astar_scratch — the sim is byte-identical after
  (order_roundtrip's preview test; the wall-bypass route proven non-empty).
- **The view reads are tick-gated** (per-man pass rebuilds on
  tick/band/hover/selection changes, not per render frame).
- **The jam probe**: PARADE's overtake costs 0.02 ms/tick in release (flat
  across the contact) — the demo dive was the debug .so + the old per-frame
  rebuild.  The D15 lever's evidence instrument lives in bench.rs.

## Working now (02d-tweaks-2 — visibility, 2026-12-10)

- **D21, the palette law**: terrain darker (dark olive / deep green / umber /
  slate / deep blue in view_terrain.rs + the darker water), armies brighter
  (8 locked hues in `palette.gd`), the per-cohort hue-range jitter
  (`Formation.color_id`, no rng draw, serializer-excluded, 02e merge/split
  semantics recorded).
- **The cohesion curve**: full colour ≥ 2/3, a 0.65 lit floor below
  (`Palette.lit_for`); the shader takes the finished factor in COLOR.a.
- **The two-band per-cohort LOD**: individual glyphs at ppu ≥ 1.0; below,
  ONE cohort symbol per cohort (dominant glyph, army × cohesion-darkness,
  64-unit) + a strength-number Label3D; ±0.05 hysteresis; men zero-scaled in
  cohort band.  Scene nodes: `CohortSymbols` + `CohortLabels`.
- **The atlas re-baked**: 256 px cells, `variation_embolden = 0.5` (the
  embolden lives on FontVariation, not FontFile) — thicker strokes, mips on.
- **The shader scissor fix**: `ALPHA_SCISSOR_THRESHOLD` in fragment (no
  alpha_scissor render_mode in 4.7); the windowed shader check banked — the
  headless gate cannot compile shaders.
- The PARADE showcase (default course) now shows two DF-named pawn cohorts —
  heavy parked, light overtaking — with the card table + cohort LOD live.

## Working now (02d — the HUD, 2026-12-10)

- **The strength line** (`♙ n · ♟ m`, live per-army counts via
  `army_member_count`) and the **H help overlay** (the controls list, flips
  visibility).
- **The selected-cohort cards** (`card.tscn`, max 6 like the JS): glyph ·
  name · ×men, the colored `STEADY/WAVERING/ROUTING · coh-band` line, the
  morale bar (green/amber/red by >60/>30), the cohesion bar.  Rebuilt only
  on `fi:men` membership change (the 07_hud card-key trick); bars update on
  the 0.25 s tick.  No stamina/vet by the revised design canon (D14).
- **Bridge reads**: `formation_cohesion/morale/state/glyph/coh_label` +
  `army_member_count` — glyph and coh label straight from the ONE table
  (`tables::unit(f.dominant).glyph`, `tables::COH_BANDS`); sim-gdext gained
  the sim-data dep (a downward read, boundary-legal).
- **The HUD smoke leg**: `HUD_LEG_OK` in check.sh (1 card for the selected
  cohort, strength 19, H flips Help).

## Working now (docs — D20, the movement doctrine + plan-02 restructure, 2026-12-10)

- **D20 locked**: the doctrine (chunky formations + competent commanders +
  close-order drill playbook; no slippery modern-RTS movement; the bar =
  dense urban marching as smooth as open field, measured) and the slice
  order **02d → 02e → 02f → 02g → plan 03**.
- **`docs/design/drill_handbook.md` opened** (the 02f design pass): the
  three-layer model (actuator / playbook / scheduler), the play catalog
  skeleton awaiting the research agent's pass, the scheduler's decision
  inputs, the training model.  Key framing: **the plan-01 engine is the
  untrained baseline** — the prototype's measured jams are what an empty
  playbook looks like; plays add competence on top, nothing discarded.
- **02e scoped**: orderPlace/merge/split sim ports (no JS oracle — Rust-native
  gates) + R-drag frontage / G merge / Alt-split in the view.
- **02f scoped**: playbook + scheduler + training mask + first drill tranche
  (the D19 pins, re-homed from plan 05) + the URBAN course.
- **02g scoped**: the movement batteries (jams, corners, passages, dense
  perf, smoothness-vs-mask).
- The controls table (every 06_input control → its named home) landed in
  `docs/plans/02`.

## Working now (02c — selection and orders, 2026-12-10)

- **Selection**: L-click picks (sim-side `pick_formation` — the 06_input
  formationAt rule: nearest member via the grid wins outright, else
  `centroid() − bound_radius`), L-drag box projects members and selects their
  player cohorts, Esc clears, selection prunes dead cohorts per frame;
  selected men whiten, selection rings + fading order pings draw from one
  ImmediateMesh.
- **Orders**: R-click moves every selected cohort (`order_move` through the
  controller's one `issue_move` path); Space centers on the selection (new
  `camera_rig.center_on`), P pauses via the shared `set_paused`.
- **Gate #3 mechanical**: H_ORDER `748bb1ee5760c5e1` — pinned in
  `order_roundtrip.rs` (deterministic + differs from the no-order run) and
  asserted through the scene's real input path by `smoke_orders.gd`
  (ORDER_WITNESS_OK + zero engine errors, wired into check.sh).
- **Godot quirk banked**: `--script` SceneTree runs fire no `_ready` during
  `_initialize` — scene work belongs in the script's `_process` hook.

## Working now (02b-fix-2 — ground + editor nav, 2026-12-10)

- **The black patches fixed**: 04_world is z-up; its normal flip (`nz < 0`)
  ported verbatim points normals sideways/down in Godot's y-up world.  The
  flip now rides the height axis (`ny < 0` in `view_terrain.rs push_tri`).
- **The prototype's ground treatment, faithful**: `terrain.gdshader` —
  unshaded field tiles + the zoom-scaled checker (cell = TILE·[2/4/8] by the
  camera's ppu band, driven per frame in `battle_3d.gd`), the in-shader sun
  on the apron only; vertex alpha carries the JS flag (field 0 / apron 1 —
  Godot colors are 8-bit; the JS's 2.0 would clamp).  Water unshaded.
- **Bake guards**: `bake_terrain.gd` fails on any down-facing normal or
  non-flag alpha (this bug class is gate-caught now); meshes re-baked.
- **Editor navigation**: the scene camera claims the view at runtime only;
  `EditorOverviewCamera` (scene data) frames the field via select + Ctrl+0;
  README's "The Godot editor" section documents the freelook scroll-wheel
  speed fix and all of it.
- **D19 locked**: the six movement pins (interleaving, column-by-ranks,
  column→line, facing movements, the drill playbook, movement noise) are a
  binding ordered backlog in `docs/design/movement_pins.md`; they execute in
  plan 05+ under D14's deliberate-divergence rules.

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


## Plan 01e — v8 trig + the trace net (gate green)
- **v8_trig.rs**: atan2/sin/cos (+atan, kernels, rem_pio2, scalbn) transliterated from
  v8::base::ieee754 (fdlibm-derived, tag 13.6.233.17 = Node v24.23.0's V8).  Oracle:
  every live engine trig call in the pinned fixtures' first ticks (526) + a 49,212-case
  battery — all bit-exact (tests/trig_parity.rs).
- All 35 std-trig call sites swapped; the three 01d-pinned replay fixtures (BOULDERS L2
  K0/K100, CHANNEL L2 K0) unpinned and byte-exact.
- Trace net widened to six course/level pairs; boundary pins corrected by probe:
  GAP-WIDE L1 full 1500; GAP-WIDE L2 @671; BOULDERS L1 @551; **BOULDERS L2 @470** (the
  01d "551" was the first glide, not the first mutation — the replay-capture guard tripped
  at 470, and the K469 boundary fixture proves all but updatePassage byte-exact there);
  CHANNEL L1 @23 (column flag 22); CHANNEL L2 @3.
- Instruments: run_course.mjs --replay now records `passage_boundary: true` (instead of
  refusing) when the capture tick sits on the boundary; gen_trig_battery.mjs generates the
  trig battery.
- 01f (passages) is the critical path — it unlocks all five pinned traces.  Traffic/lanes
  follows; nothing waits on it.

## Plan 01f — passages (gate green)
- **The passage machinery is in**: edgeDist, _freeSide, glideTime/glideWeight/glideLead,
  assignSlotsLeastWalking + _dealPlaces (Jonker–Volgenant, f32 arrays), redeal + the
  computeSlots glide branch, updatePassage (probe cache, fold/unfold, latShift glide),
  route_point with direction.
- **All five boundary pins UNPINNED** — full 1500-tick trace parity on eight course/level
  pairs (GAP-NARROW joined), watch reports compared on all of them.
- **Two real port bugs caught by the widened net**: the contact impulse masses read
  speed instead of the type weight (invisible on all-pawn pairs, 1-ulp betrayals); the
  body vote never reset bodyDrag (cohesion tolerance stuck wide after the first far tick).
- The replay fixture set grew to 23 (boundary captures at every fold/glide/open-out),
  all byte-exact with updatePassage LIVE on both sides.
- 01g remains: traffic/lanes (03b 757-1055) — nothing waits on it; the sixteen-course
  bars gate needs the multi-cohort courses it unlocks.

## Plan 01g — traffic + dress (partially gated)
- traffic.rs: updateTraffic (bookkeeping/lanes/follow-yield/queue) + laneRoom +
  yieldPoint; lane branch of computeSlots; Holdback struct; _traffic_t.
- dress.rs: dressNeeded + dressRanks (chain-and-fill, Float32Array u/v,
  stable sorts); the 03_sim 1323-1335 gate wired into update_anchor.
- friendFees' lane branch wired (the stander-parting fee; the 01e unimplemented
  panic gone).
- 24 replay fixtures byte-exact (traffic + dress live); 10 multi-cohort trace
  fixtures captured + committed; their hash gates PENDING on the OPEN-RANKS
  stuck-clock divergence (see techContext 01g lessons). Standing gates green:
  statics, 01b-f replays, GAP traces, astar/trig/hypot, check.sh GATE GREEN.

## Plan 01 finish — the movement port closes (01g-finish)
- All five multi-cohort trace gates UNPINNED and green: **18/18 course-level pairs at 1500-tick full-state (h2) + position (h1) + watch-report parity**. OPEN-RANKS, OVERTAKE (both), FRIEND-LINE, CONVOY, CROSS all byte-exact against the live JS engine.
- Root causes closed: the `|| 1` clamp mistranslations (3 sites), the `held` gate missing from the route-planning block, the goal-wait probe wiping stored wait points when skipped, and the straggler/pocket-escape shared paths (unported "dead" branches — now ported with a phase-invariant prebuild pass in `update()`).
- The h2 full-state per-tick hash (walked canonical state) added to every trace; 27 replay fixtures (all courses, boundary ticks, leader/hold/gwp/path-cache state) byte-exact.
- The bars gate landed (`tests/course_bars.rs`): evidence-derived per-course thresholds with every JS reference cited inline; 18/18 non-FIELD runs pass.
- FIELD: standing-muster determinism smoke under RUN_FIELD=1 (L1/L2 1500 ticks, L3 600 — the perf measurement), morale/charges neutralized like the courses. No arrival bars exist to meet (no scripted orders — the original 132-check harness is lost).
- Remaining movement work: none for plan 01. Plan 02 (Godot viewer) and plan 03 (combat/morale — which retires the updateMorale/charge neutralizations and unlocks full FIELD) are unblocked.

## FIELD smoke results (RUN_FIELD=1)
- L1 (~600 men): 1500 ticks byte-exact, 35.0 ms/tick (debug build)
- L2 (~2,400 men): 1500 ticks byte-exact, 134.5 ms/tick
- L3 (~15,000 men): 600 ticks byte-exact, 826.5 ms/tick — the plan-04 perf
  budget's baseline.  (All with morale/charges/AI/inspiration neutralized —
  plan 03/04 own them; the AI orders pieces at tick 60 otherwise.)

## 02a-1 step 1 — the bridge rehome (the skeleton retires)
- SimHost now drives the REAL Battle: reset() loads GAP-WIDE L1 posed+ordered
  (the seed arg is vestigial — course fields are painted); the Godot smoke
  runs the true movement engine headless.
- The foundation skeleton is deleted (world.rs's SimWorld, systems.rs,
  formation.rs, member.rs, tests/slice.rs) — superseded by the FIELD smoke's
  same-seed-same-battle proof.  MoraleState re-exports from battle.
- Interim state: Battle is still plain structs; bevy_ecs is an (unused-for-
  now) dependency — 02a-1's component cut wires it in next.

## Plan 02a-1c — formations as entities (2026-12-09)
Every cohort is its own bevy Entity (D10.1 complete): `formations: Vec<Entity>`
+ `form`/`form_mut` accessors + the `form2_q` optional-component pair query for
mixed sites; muster spawns the cohort; the loader spawns; the serializer reads
through accessors (h2 shape frozen).  The three borrow patterns (accessor /
fetch-late two-phase / pair-per-iteration) carried ~400 formation sites across.
All fixtures byte-green through the change (traces 226 s, replays, statics,
astar, bars); bench perf-neutral (~10.7–11.2 ms at L3 — recorded, with the
single-sample-fluke lesson); GATE GREEN.  D15 (individual-units contract,
cohort-graduation as the first perf lever) locked in the decision log.

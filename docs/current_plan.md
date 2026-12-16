# activeContext.md — the working state

**Session (2026-12-13, D37 — the sticky route, the transition tempo, the
two-leg max probe)**: the windowed pass on D36 returned three findings.
**The path bounced**: the periodic replan re-drew the route from the moved
anchor every 45 ticks and re-latched the centering offsets — the vertices
shifted and the slots jumped (SMOOTH's review is retired: replans on
fresh/stray/deferred only; the drill route is the march's contract).
**The half-speed outlasted the open/close**: the drill state is now the
TRANSITION (`narrow_fold != target`, or the extension's pitch still
opening) — the steady folded march re-establishes quick time under the
governor (measured 28.9 over a 27.2 base on FILE L1).  **GAP-NARROW still
under-folded**: the vertex-skip let the gap's entrance/exit vertices
swallow the whole 64 px passage — the narrowest ground never measured.
Replaced by the TWO-LEG MAX PROBE: near a vertex both adjacent legs probe
honestly at the same point and the wider read wins (never the corner's
wall-face read).  Measured: GAP-NARROW L3 folds 16 of 20 and L4 16 of 24
(the deep narrowing), zero slot targets/men in walls at L3/L4 on
GAP-NARROW and BOULDERS (the walls gate covers them), route stickiness 0
swaps on the SOLO-BOULDERS weave.  FILE L2's mid-march floor (0.6,
at-dress 98.9) still reported to the user.  D37 banked; dev log 0.27.
**NOT COMMITTED — the windowed pass rules.  Open**: the canted solve
(CANT's mouth), the windowed pass on this build, the bench regeneration.

**Session (2026-12-13, D36 — the A\* cleanup pass, the march-through landing,
the tempo law)**: the windowed pass on D35 returned fourteen findings; the
user proposed the shape of the fix.  **The cleanup pass** (routes.rs,
SMOOTH): close vertices merge (column movements separated by a minimum),
near-right turns snap to axis stairsteps (D30: no wheel through them — the
SNAKE fix), and each leg centres in its measured gap (the straightish line
down the middle of multi-width runs) — the channel's many small adjustments,
the boulders jitter, and the CANT/SNAKE blobs all traced to vertex density.
**The march-through landing** (the sweep retired): the route targets the
APPROACH EDGE — the side the formation marches in from — via the reversed
leading-edge solver (`fit_lattice_with_approach`: the destination slides
until the footprint AND its approach both fit; the centre landing is the
fallback), and the final leg marches the column THROUGH the footprint in
the arrival orientation — the ranks land within ~a dozen pixels and DRESS
RIGHT, DRESS moves EVERYONE at once (the rhombus, the small-adjustment
sprint, the FORWARD INTO LINE delay, the stuck blob: the sweep's children,
gone).  **The tempo law**: no obstacles — full speed × the catch-up
governor; folded, wheeling, or yielding (the slower of the pair) — half
speed FLAT, no governor; men always full speed; the seam latched 0.5 s
past the last rank (the speed jitter died; the orders read flips COLUMN →
QUICK TIME with it).  **The width holes**: the fold solve iterates to the
shape the block actually wears (the min-pitch clamp under-folded L3/L4
into the mountain), the vertex-skip window caps at two rank depths (L4's
half-frontage window skipped most of a boulder weave — the undetected gaps
on the return trip), and OFF-MAP IS A WALL (the field edge read as open
ground).  **The COLUMN sign was mirrored** (positive cant = a left wheel —
flipped); label ghosts on course swaps clear at _load.  The drill gates
now cover the takeoff gradient, six-march landing completion (the
through-leg 0.0 deg on SOLO-PLAIN, the dress a single handover), and zero
slot targets/men in walls; the defile windows grew to 3600 ticks and
SIDLE's bar to 72 s under the drill tempo (both measured).  FILE L2's
mid-march floor (0.6, at-dress 98.9) still reported, not waved through.
D36 banked; dev log 0.26.  **NOT COMMITTED — the windowed pass rules.
Open**: the canted solve (CANT's mouth), the L3/L4 windowed re-run, the
bench regeneration.

**Session (2026-12-13, D35 — the D34 repair)**: the user played D34 and
broke it back open — the takeoff blobbed into a diagonal line, the landing
looped and inverted itself, the width estimate put half the formation in
the walls (worse than before), the channel course marched into the water,
and the verification had moved its own bars.  **The repair**: the entry
pivot swings AFTER the pivot (`entry = s/w` — the old ramp rotated the
ranks while they still stood on the drawn line); the landing is three
beats — the bend holds to the goal behind an ANCHOR-DISTANCE window (the
arc-based window reset on every replan: the loop), the fold release
completes before any rank mixes (mixing across the folded/drawn index
spaces: the inversion), then the ranks turn in front-first, each gated on
the previous rank being within ~a dozen pixels, and the parked anchor's
standing dress walks the remainder; the cascade is the D31 pace again
(collapse to width first, then step off); the centering is fenced to
walled channels and half a frontage (the fence-less shift put slot targets
in rock and water — the channel course's water march-in); the bend
placement carries a clearance slide; the margin lands at 5.0/side.  **The
viewer**: the course dropdown reads `trial_ids()` (the stale const had
hidden the D28+ trials — CANT was never selectable), _load routes by the
separator, and the hover is a genuine hit (the ring rule —
pick_formation's centroid rule is uncapped and lit cards from across the
map).  **The verification** (drill_gates.rs) now gates the user's own
reports: the takeoff ordering (a clean 21/16/11/5 front-to-back gradient
at one second, the rear never leading), the landing completing in bounded
time at the ordered facing on six marches (CHANNEL 80.2->84.7 s,
BOULDERS 68.1->81.3, SOLO-BOULDERS 81.0->90.2 — the drill landing costs
~26 s over the old collapse-landing; the user owns the trade), and zero
slot targets/men in impassable ground on the trials and the courses.  The
gate discipline is a written law: bars move only with the user's ruling;
NOTHING COMMITS WITHOUT THE USER'S WINDOWED PASS.  FILE L2's mid-march
floor (0.6, at-dress 98.9) is reported, not waved through.  D35 banked;
dev log 0.25.  **Open**: the canted solve (CANT's mouth swing), the user's
windowed pass on this build, the bench regeneration.

**Session (2026-12-13, D34 — the honest march width, the ordered landing, the marching-orders read, the card links)**: the user's four free-play findings
on the boulders map, decoded and fixed.  **The start of flight**: bend_slots
back-extended the rear rows along the FIRST LEG (the whole standing block
re-laid onto the march bearing the moment the order landed) and the
engagement ramp canted every rank together — now the rear rows walk the
DRAWN line and each rank's cant engages as IT crosses the route's start
(the entry pivot; the front rank steps off into the column).  **The end of
flight**: the flat 150 px release handed every man the destination lattice
at once (the collapse) — now the window is the block's own depth
(bend_release_span), the bend holds through it, and the ranks turn in rank
by rank, front first, settle-gated (`turn_row` + the compute_slots mixer).
**The scraped files**: the span walk counted wall steps as room, summed the
sides (a rock on one flank passed whenever the other ran open), and the
off-centre route punished the shallow side — now `span_sides` (quantisation
returned), the body-honest margin (6.0/side), vertex samples skipped (a
45° corner priced at 17 px once folded a column to ONE file), and the
latched lateral centering (`_lat_off` — the block centres itself in the
gap).  **The mouth crush** the honest law surfaced in DEFILE-CANT: the
exact-45° bearing sat on the fold boundary (an 86° cant flip) and the
dog-leg's two vertices mushed the old bearing AVERAGE into an oscillating
target — fixed by the piecewise cant field (`march_bearing_at`, per-leg
folded cants, boundary ties toward the previous leg = the minimal wheel);
the fold cascade paces itself (15-tick steps, mean_dev settle-gate).
**CANT re-parked** (the D32 precedent): the mouth swing demands the
wheel-zone width (the canted solve); the channel widened to wd 6 for when
it lands.  **The player-facing slice**: `orders.rs` — the drill command
lines per state (COMPANY, HALT / QUICK TIME, MARCH / COLUMN LEFT/RIGHT,
MARCH / CLOSE, MARCH / EXTEND, MARCH / OPEN RANKS, MARCH / FORWARD INTO
LINE, MARCH / DRESS RIGHT, DRESS / MARK TIME, MARCH; two lines when
composed), through the bridge's `formation_orders`, drawn along the block's
TOP EDGE as the player sees it (screen-highest edge wins, tilt ≤ 45° by
construction, the cohort's colour); **card links**: click selects
(shift/ctrl toggles), field hover highlights the card.  CLOSE/FILE re-lawed
from measurement (the honest law changed the ground the old bars were
tuned on).  The full gate green — the smoke gained ORDERS_READ_OK and
CARD_LINK_OK; PARADE_T30, H_ORDER and every reference witness unchanged.
D34 banked; dev log 0.24.  **Open**: the canted solve (the CANT mouth), the
windowed-editor pass for the D34 visual changes, the bench regeneration.

**Session (2026-12-13, D29–D33 — the corridor law, the stance, the committed width, the propagating bend, the drill route; SMOOTH is the default)**: five
slices landed on SMOOTH, each gated.  **D29** the corridor law (close ranks
→ the fold — the minimum necessary, world-relative over the folded layout)
+ the fold/mobile-to-mobile lanes; **D30** the stance law (the wheel =
the nearest edge onto the path, ≤45°, obliqueness-triggered — a 90° turn
is a facing change, never a wheel) and the **corridor-aware planner**
(SMOOTH searches at the column stance — the goal-ghost through walls died);
**D31** the committed march width (Law A: the route walked at plan time,
one shape per order, monotone against replans, the release cascades at the
landing — the boulders oscillation is dead) and the buffered A* (Law B:
the fee's prefer band centers gaps and prices wide detours); **D32** the
propagating bend (each rank turns at ITS OWN arc — the seam sweeps front to
back; the row abstraction `narrow_rows` + `bend_slots`); **D33** the drill
route (the A* simplified to the fewest legs that clear the ground — the
octile jitter dies), the half-frontage seam at the walk (the shear, not the
uniform stance, eases the pace), the **front-rank metric** (the end state
gated: the front rank straight and perpendicular to the march, the ranks
behind at the rank depth — DEFILE-CANT un-parked, L1 96 s / L2 117 s with
0.1-0.4 px front dev), the span measured across the route's own bearing,
the floor-0 A* retry (never the goal ghost), and **SMOOTH promoted to the
product default** (the bridge, the engine ctor, the viewer's dial and
boot, the bench smoke subset; the reference batteries pin BASE explicitly —
the leak the default flip exposed).  The ladder is 35 trials; the battery
10/10; the full suite 21 binaries green; PARADE_T30 and every reference
witness unchanged; the bench regenerated (levels 1–2: SMOOTH coh avg
84.3 / min 53.1, contact 17.3% — the best shape in the game at +2.9 s and
+12% tick cost vs BASE).  D29–D33 banked; dev log 0.19–0.23.



**Session (2026-12-12, D28 — SMOOTH, the candidate paradigm)**: the
user's two free-play findings were reproduced in probes (the cohort-relative
slot assignment rotating blocks through their own centre on any
off-heading order; P16's facing-frame road never opening lanes for a
cross-body passer) and rebuilt into the **SMOOTH** style per the ruling:
YIELD's laws under the governor + **world-relative places** (corner-lock +
globally nearest free pairs, scored at the marcher's pose) + the
**two-orientation march** (`facing` the body / `lat_facing` the footprint;
the travel-bearing march; the arrival turn in place; the turn in place
moves nobody).  P16's road follows the line of march for SMOOTH.  The
ladder grew to **32 trials** (TURN-90, MARCH-TURN, TURN-IN-PLACE,
PASSAGE-SIDLE), `tests/smooth.rs` gates the laws (6 tests), the bench
matrix is 7 styles × 32 × 4 (regenerated into
`docs/reference/reports/movement_bench.{md,csv}` — SMOOTH wins the
cross-body passage outright: 59.5 s / coh floor 55 / contact 10% vs the
references' 70-82 s / 15-39 / 21-27%), `smoke_trials.gd` gates 32 × 4 with
7 keys + SMOOTH_DIVERGE, and the references stay byte-identical (the
witnesses hold).  D28 banked (decision log), doctrine in
`docs/design/movement_styles.md`, dev log 0.18, plan 02 annotated, README
current.  **Awaiting the user's eye**: the promotion call (SMOOTH becomes
BASE; the turn-3 reference styles retire) is deliberately not taken by the
engine.

**Session (2026-12-12, the turn-3 landing — D26/D27 banked)**: the three
offline turns landed on the tree from
`experimental/chess_the_rts_turn3.tar.gz` (the pre-drop snapshot is the
local branch `exp/turn1-drop`).  **Turn 1 (D26)**: the ultra-simple
baseline — `traffic.rs`/`dress.rs` deleted, the friend fees gone, the
lattice at the MOVING anchor, fixed `body_r`, contacts as the whole traffic
law, contested ground stays contested (option A; D24's goal-wait politics
retired with the machine).  **Turns 2–3 (D27)**: the movement workshop —
the six-style dial (`styles.rs`; BASE/SWARM/GOVERNED/YIELD/DRILL/GOVDRILL,
differing ONLY in the slot-target law), the 28-trial stress ladder × L1–L4
(`trials.rs`) with its bench (`tests/movement_bench.rs`), the
contested-destination gate (`tests/contested_gate.rs`), and P16 the
passage of lines (`passage.rs`, carried by YIELD/DRILL/GOVDRILL).
**The viewer** (the user's ask): the trial ladder sits behind a separator
in the Course picker and the **Style dropdown** switches the movement
model on the live battle, mid-run — pick a trial, flip the dial, compare.
`smoke_trials.gd` gates the ladder, the dial round-trip, a real
BASE-vs-DRILL divergence, and PARADE_T30 (`169d799ae0fb1493`).  Landing
work: the drop's 73 comment-law violations folded (the doctrine relocated
to `docs/design/movement_styles.md`), the gate gained the trials tier and
builds whichever flavor the `.so` symlink names, contested-gate L3/L4 legs
ride `RUN_L34=1` (the bench's tiering — the debug gate stays quick),
`probe_ball` gated, PROJECT_MAP regenerated, D26/D27 banked in the
decision log.

**Next in the plan (D17, in order)**: 02f proper — the play interface +
the scheduler + the training mask + the remaining D19 pins (wheel-by-ranks,
column→line, facing movements, movement noise) + the URBAN course (P15/P16's
engine primitives exist as styles; the scheduler hangs plays on them) —
then plan 03 (combat/morale/charges).

## Where the project is
Plan 01 (the JS-parity movement port) closed and retired with D23 — the
Rust sim is canonical, the prototype is design reference.  02a (the ECS
migration: every man and formation an entity, the one-system frame_gate,
the parallel movement pass), 02b (the 3D watch scene), 02c (selection +
orders), 02d (HUD, atlas, palette, LOD), 02e (place/merge/split) and the
D24 arrival/preview polish are closed.  D26 replaced the ported traffic
machine with the contact-physics baseline; D27 added the style bench and
P16 — 02g's batteries and 02f's first plays, in full.  The courses gate
runs at the D27 semantics (2700-tick L1/L2 windows, bars measured from
these runs, NO_ARRIVE empty); the trial ladder + bench are the movement
battery.

## Standing rituals
- `./tools/check.sh` before every commit; push, then verify BOTH remotes
  with ls-remote (a failed first push URL does not fail git push).
- The `.so` the editor loads must be FRESH — check.sh builds whichever
  flavor `godot/bin/libchess_sim.so` names (release by default).
- Memory-bank: state → projectMap/techContext, activity →
  activeContext/progress, decisions → decision-log at the moment of
  ruling.

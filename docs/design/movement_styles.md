# movement_styles.md — the movement models and the trials ladder (D27; D28 adds SMOOTH, the candidate paradigm)

> The doctrine behind `crates/sim-core/src/styles.rs`, `passage.rs` and
> `trials.rs`, relocated here from the turn-3 drop's module headers (the
> comment law keeps module headers to three lines).  The code is the source
> of truth; this document is the design record.  Measured verdicts live in
> `docs/dev_log.md` (addenda 0.15/0.16).

## The style dial (styles.rs)

D27 — six slot-target laws that pit RTS movement doctrines directly against
one another on the SAME engine: anchor march, routes, arrive laws and hard
contacts stay shared — the styles differ ONLY in where a man's target says
he should be.  Every style is deterministic and state-light; a benchmark
difference is attributable to the slot law alone.  The dial rides
`update_anchor`'s slot-target hook (after the anchor's march, before the men
steer) and is switchable per battle (`Battle::set_style`; the bridge's
`set_style`; the HUD's Style dropdown).

- **BASE** — the finished ultra-simple baseline (D26/D27): the close-order
  lattice at the MOVING anchor, per-place clearance slide (`compute_slots`).
  Shape-keeping by construction; crossing is resolved by contact physics
  alone — per-man, just-in-time, only-as-much-as-needed, only-by-who-needs-it.
- **SWARM** — the retired D26 law verbatim (formation-wide `space_k`
  breathing around the DESTINATION anchor).  Kept so the bench can PROVE
  the jitter the design rejected.
- **GOVERNED** — BASE plus the cohesion governor (Total-War lineage): the
  anchor's cruise speed scales with the fraction of men actually in their
  places (`creep_mul` ∈ [0.35, 1.0], applied to the march's pace and its
  braking; never speeds up).  A cohort that loses its shape slows down until
  it re-forms.
- **YIELD** — BASE plus the local-yield law: for each man carrying a live
  inter-cohort press (`mover_t`) whose own place is overlapped by a man of
  ANOTHER cohort, the place takes a local one-spacing displacement along his
  OWN formation's right vector — the "dress right" step.  The direction
  depends only on the man's own cohort (stable — no dithering as the nearest
  presser swaps; two crossing cohorts step opposite world directions
  automatically), and the displacement exists only while the press does.
  No formation-wide state, no early displacements.  Plus P16.
- **DRILL** — the marching-orders scheduler (drill handbook P15/P14): while
  in flight and contested by a GENUINE PASSER (an other-cohort press whose
  formation is still more than 4 spacings from its own destination), the
  whole lattice opens to pitch ×1.6 laterally about the anchor with a
  half-place phase offset — the pair's two cohorts take OPPOSITE sides,
  keyed by pair order — the interleaving pass.  The opening is RAMPED
  (`drill_k`: up at 1/0.8 s⁻¹ under contest, down at 1/1.2 s⁻¹ — a march,
  not a snap, so the men glide with their places instead of chasing jumping
  targets).  Close order returns the moment the contest clears; internal
  squeeze and co-settling neighbors never open ranks.  Plus P16.
- **GOVERNED+DRILL** (key `GOVDRILL`) — the composite: the governor's pace
  on DRILL's open ranks and P16's lanes.

The PASSER GATE YIELD and DRILL share: a displacement is warranted only when
the presser is a genuine passer; co-settling neighbors near their shares
must not be stepped aside for — contacts resolve that, and mutual yielding
would lock the deployment forever.

## P16 — the passage of lines (passage.rs)

A standing cohort (no order in hand) that a genuine passer will cross opens
lanes for it, and the passer extends its files on approach.  Carried by
YIELD, DRILL and GOVERNED+DRILL; YIELD's dress-right step stands down while
a lane is open (it would walk a man one spacing INTO the neighbouring lane).

- **plan** — the passer's files, opened to the passage pitch and projected
  on its own frontage axis, are the road's "bands".  The plan is drawn ONCE
  — the tick the opening can no longer wait, from the closed stand — and is
  never re-solved while the passage runs (latched in `Formation.pass_frame`:
  every place's full walk `off`, the longest `walk`).
- **lanes** — a stand dressed on the passer's axis moves file by file: an
  order-preserving assignment (least-walk DP on a half-pixel grid; walking
  charged linearly plus a quadratic term so one file is never sent far to
  spare the others) gives every file the free place that costs it the least
  walking — the sliver between two bands, or open ground beyond the outer
  bands at the stand's own pitch — and no file crosses the road's centre
  line (each half of the stand opens its own way).  An oblique stand moves
  man by man: each takes the nearest free place on his side, and the lane
  forward-fills its whole sequence (stayers included) at full spacing along
  the course.  Men off the road never move unless a file in motion needs
  their ground.
- **march** — the places walk out at `PASS_OPEN_V` (24 px/s) — the men keep
  their places as they go (the shape deforms, it does not dissolve) — and
  the opening begins exactly when the longest walk just fits before the
  passer's body arrives (each tick lays `k × off`, `k` ramping at
  PASS_OPEN_V/walk).
- **close** — the passer's rear clears the stand by `PASS_MARGIN_PX` → the
  places walk home the same way.  Collisions stay on throughout.

The passer's opening is CAPPED by the ground it needs: a stand flanking the
road bounds the files at its inner edge + need (`passer_extends` clamps
`half_open`); a stand the road runs through is passed at full passage pitch.
A just-landed passer's extension ramp never leaks into a stand's lanes, and
a stand that takes an order drops its lanes (the men dress home on the
march).  Tuning lives in the ONE table (`cfg::PASS_*`).

## SMOOTH (D28) — the candidate paradigm, the two-orientation march

The promotion candidate (D28): if it survives measured scrutiny it becomes
the new BASE and the reference styles retire.  Definition: BASE's
moving-anchor lattice + the governor + YIELD's laws (dress-right + P16),
with P16's road drawn on the **line of march** and two SMOOTH-only laws:

- **World-relative places**: the four world-corner men are locked to the
  arrival lattice's world corners, then the rest take the globally closest
  free places (one greedy pass scored at the marcher's pose).  The block
  translates into the drawn shape — it never rotates through its own
  centre (the cohort-relative indices did: measured radius 76-78%, cohesion
  floor ~0, 6-15 s to re-form).
- **The two-orientation march**: `facing` (the body) vs `lat_facing` (the
  footprint).  On the march the body faces the travel bearing
  (`SMOOTH_MARCH_SPEED2`); the footprint keeps the arrival facing from the
  moment the order is given, so the in-flight cloud IS the destination
  lattice in transit; at arrival `facing := lat_facing` — the bodies turn
  in place, nobody moves.  A placement on the standing anchor with
  unchanged files is a **turn in place**: only the body facing swaps, no
  order is issued.

Gates: `tests/smooth.rs` — the corner law, the quadrant law (about the
anchor; centre-line men exempt), order preservation, the no-collapse bar
(radius ≥ 90% through the morph), the arrival turn, the turn in place, the
march-frame road, determinism.  Trials: TURN-90, MARCH-TURN,
TURN-IN-PLACE, PASSAGE-SIDLE join the ladder (32 total); the smoke's
SMOOTH_DIVERGE witness proves the viewer sees the laws.

## The corridor law (D29) — narrow in flight, by the minimum necessary

A marching SMOOTH cohort reads the ground ahead (the span walked in whole
tiles along the line of march, out to the look-ahead) and narrows by the
minimum that fits, as a just-in-time transformation:

- **Close ranks** — the lateral pitch compresses (`NARROW_PITCH_RATE`,
  continuous); no man changes his relative place, so no re-assignment
  runs.  The per-place clearance slide stays underneath for sub-place
  obstructions.
- **The fold** — when even the closed ranks cannot fit, the minimum number
  of OUTER files steps back into the inter-rank gaps and in to the inner
  edge (`narrow_slots`): the frontage narrows by exactly the folded count,
  the ranks opening to hold the bodies (`min_row` = the body diameter +
  skin — tighter overlaps the contact distance and jams), the men
  re-assigned world-relative over the folded layout on each fold-count
  change.  Restore in reverse as the corridor widens (`NARROW_WIDEN`
  hysteresis).
- The destination lattice is never narrowed — the arrival shape is the
  drawn one, and the arrival morph (D28) restores it exactly.

Trials: DEFILE-CLOSE (the pitch compresses, no fold) and DEFILE-FILE (the
fold fires, restores after).  The bench scores both for every style.

## Mobile-to-mobile lanes (D29) — P16 between two movers

P16's roles are per-pair, not per-formation: a MOVING SMOOTH cohort yields
to a FASTER mover on its course (ties to the higher index) and opens lanes
on the line of march while both keep marching.  The link counts the
closing pace (the stand's own motion), the plan's per-place offsets ride
the moving cloud, and the mobile stand's ramp lives on its own field
(`lane_k`) so a mover holding both roles never fights its extension.
Exhibit: OVERTAKE-OPEN, where the references' overtaker never arrives at
all.

## The trials ladder (trials.rs)

32 stress courses (D27's 28 + D28's turn trio and the sidle passage) in
seven families, × levels L1–L4 (40/80/160/320 men per
cohort).  Geometry scales WITH the level (gap widths and lane pitches derive
from the level's frontage: 137 → 333 px), so every size marches a
proportionally identical course.  Conventions are `courses.rs`' own: plain
field (tiles 0), rock walls (3), `muster_at` + Watch with order/place, paint
before orders.  A watch with neither order nor place is a HOLDER: a standing
cohort the movers must get past — the bench scores its displacement, not an
arrival.

- solo marches (3) — SOLO-PLAIN, SOLO-BOULDERS, SOLO-SCATTER
- defiles (3) — DEFILE-WIDE, DEFILE-NARROW, DEFILE-SNAKE
- crossings (8) — CROSS-0/45/90/135, CROSS-UNEQUAL, CONVERGE-3/4, CROSS-PILE
- overtakes (3) — OVERTAKE-OPEN, OVERTAKE-DEFILE, OVERTAKE-COLUMN
- balls (2) — BALL-LINE, BALL-COLUMN (deploy from disorder; the balls settle
  30 ticks inside `setup_trial`, then the share plan is applied as
  `order_place`)
- swaps + multi (5) — SWAP-LATERAL, SWAP-THROUGH, TRAIN-3, STREAM-4,
  FIELD-MARCH
- passage (4, P16) — PASSAGE-FRONT/FLANK/OBLIQUE/GATE: a mover through a
  STANDING holder (through its front, flank-to-flank, the 45° oblique, and a
  gap narrower than the mover)

`window_ticks` bounds each run (`base + (level−1)×300`).  D22 discipline:
halt points are spaced so no order lands inside a parked friend's ground —
CROSS-PILE is the one deliberate violation exhibit (the contested
destination).

## The bench (tests/movement_bench.rs)

Per watch (a measured cohort) the bench records:

- **role** — mover (an ordered/placed watch) or holder (a standing cohort
  the movers must get past — the P16 passage courses)
- **arrive_s** — time to destination (order completed + at rest; NA = jam,
  and NA BY DESIGN on contested ground — D26 option A keeps the contested
  order live; the engine never relocates the player's target)
- **land_s** — time the body first lands ON the destination point (the
  march's own length — dressing after it is the rest)
- **v_avg** — the cohort body's mean pace while the order is live
- **v_min** — the body's LOWEST pace — the worst 1-second window mean
  (windowed so the order-issue planning pause does not read as a stall; a
  real jam still floors it)
- **coh_avg / coh_min** — mean/lowest cohesion while live (shape-keeping,
  D27 semantics); holders: over the whole window
- **stuck_max** — the deepest stuck clock any man rode (jam evidence)
- **contact_pct** — mean share of men in friend-contact while live (the
  push load)
- **disp_max_px** — mover: the worst man's slot error at its worst (shape
  loss).  holder: how far the worst man ever was from his CLOSED place — his
  lattice slot with any passage lane taken out
- **disp_end_px** — holder only: the worst man's distance from his closed
  place at the window's end (0 = the holder's shape survived)
- **ms_per_ktick** — wall-clock cost per 1000 ticks (the style's price)

A holder's place is its closed lattice slot — never "where the man stood at
tick 30" (under P16 the places themselves walk while a lane is open) — and
holders are scored from their first SETTLED tick (mean_dev under half a
spacing, no press on; 30 s ceiling): a fresh 320-man muster takes up to 19 s
to dress, and that dress is the muster's own, not a mover's doing.

Gating: `RUN_BENCH=1` runs the default matrix (levels 1–2); `RUN_L34=1`
extends to levels 3–4 (the 160/320 stress sizes); without env vars a smoke
subset keeps CI honest.  Artifacts: `movement_bench.csv` (+ `BENCH_OUT`),
reported by `tools/bench_report.py`.  Determinism witness:
`style_trials_are_deterministic` (every style × two trials, twice, hash
equal).  `the_balls_deploy` gates the ball completions under every working
style (SWARM exempt — its failure is the exhibit; GOVDRILL on BALL-LINE is
reported, not asserted — the boundary-interleave + governor-creep reading,
D26 option A).

## The contested-destination gate (tests/contested_gate.rs)

CROSS-PILE orders two cohorts onto the SAME point from opposite sides.  By
design (D26 option A): while both orders stay live, the engine keeps them
contested — each body presses the other, neither completes, and the engine
NEVER relocates the player's target.  The player resolves the pile by
re-issuing; the second a cohort's order changes, the pile breaks.

- leg 1 (all styles × levels): both orders live → arrive NA for both, no
  stuck man past 3.0 s, no slot error past one frontage (SWARM excepted —
  its slots are abandoned by design), the two dest fields are EXACTLY the
  point both were given.
- leg 2 (DRILL, L2): at t = 30 s the east cohort re-issues east of the
  point — within a second both orders complete (≤ 60 s).


### The stance law (D30) — column movements

The wheel presents the nearest block EDGE to the line of march: capped at
45 degrees, engaged only when the march itself is oblique (an 8-degree
deadband keeps axis-aligned marches silent).  A right-angle path turn is
two edge-on segments — no wheel at all, just the D28 facing change and a
new leading edge.  On exit the cant runs equal-and-opposite back to zero;
at arrival the bodies take the ordered facing in place.

The planner draws SMOOTH's route at the column stance (the deepest fold's
width), so the A* may thread a gap no drawn frontage can fit — and the
corridor law narrows the block to honour it.  The references plan at
their drawn width: they have no fold to hold a threaded line with.

### The committed width (D31 law A)

The marching width is not negotiated on the way.  At the order the whole
route is walked and the narrowest span fixes the shape — folds and pitch —
for the entire movement: the block dresses for the corridor before it
sets out, holds that width to the far side, and restores in a window
before the landing.  The folds cascade one settle-gated step at a time
(both directions), gated by the cohesion metric itself; the release fires
only while the remaining route is wide, a check that cannot flap.  The
A* prices its preference the same way: the middle of a gap is the
cheapest lane, and anything tighter than the column stance is not a
route at all.

### The propagating bend (D32)

The column movement as drilled: the pivot is a place on the route — the
vertex — and each rank turns as it passes it.  The front cants to the new
leg's skew while the rear still runs the old one; the seam sweeps back
rank by rank; the straighten on the far side is free.  Every rank's cant
is the nearest-edge fold of its own march offset (<= 45 degrees,
deadbanded), and the whole thing engages only on the march — a standing
cohort holds its drawn facing.  A canted rank presents its diagonal
cross-section, so the committed width answers the wheel (the fold deepens
where the march bends).

### The drill route, the wheel's tempo, the front rank (D33)

Three refinements and a promotion.  The march executes against the route
SIMPLIFIED to the fewest straight legs that clear the ground — the column
movement fires once per real turn, never at the A*'s octile jitter.  The
wheel's tempo is the classic one: the seam window is the block's
half-frontage and the anchor eases only while the rows disagree (the
shear) — a uniformly canted stance marches at full pace.  The gate is the
front rank: after the march it reads as a straight line perpendicular to
the travel direction, the ranks behind at the rank depth and straight, the
block recovered to good order (DEFILE-CANT, un-parked on it).  And SMOOTH
is the product's default march — the dial's first entry, the engine's
default, the viewer's boot style — the references marching on as exhibits.

### The honest width, the ordered landing (D34)

Four laws and a read.  The width commit measures the ground HONESTLY:
`span_sides` walks the across-route axis both ways separately (a summed
span let a rock hard against one flank pass whenever the other side ran
open — the scraped edge files), a wall-stopped run gives back the walk's
8 px quantisation, the per-side margin is the body's radius + slack, and
vertex samples are skipped (across a vertex the block never presents — a
45-degree corner priced at 17 px once folded a column to one file).  The
commit latches a per-sample LATERAL CENTERING (`_lat_off`): the block
centres itself in an off-centre gap — the drill answer — so both sides
keep room and the capacity is the sides' sum.  The entry pivot: rear rows
back-extend along the DRAWN facing and each rank's cant engages as IT
crosses the route's start — the front rank steps off into the column, the
ranks behind swing where the first rank swung.  The turn-in: the final
stretch is the block's own depth, the bend holds through it, and the
ranks cross onto the destination lattice rank by rank, front first, each
rank gated on the previous being dressed (`turn_row`).  The march
bearing is a PIECEWISE field of per-leg folded cants (boundary ties
toward the previous leg's cant — the minimal wheel); blending raw
bearings across the ±45 fold boundary flips the cant 90 degrees in a
tick, and blending across two close vertices mushes the swing.  The fold
cascade paces itself (15 ticks between steps, gated on mean_dev) with the
urgency override intact.  DEFILE-CLOSE re-carved to the one-shallower
width plus the honest margins; DEFILE-CANT re-parked — the mouth's dog-leg
demands the wheel-zone width (the canted solve), the channel widened (wd 6)
for when it lands.

### The marching-orders read (D34)

`orders.rs` composes the drill command lines a formation is executing from
live state — COMPANY, HALT (standing) / QUICK TIME, MARCH (the march) /
COLUMN LEFT/RIGHT, MARCH (the bend seam, the side named) / CLOSE, MARCH /
EXTEND, MARCH (the fold cascade and the passages) / OPEN RANKS, MARCH (the
P16 stand) / FORWARD INTO LINE, MARCH (the rank-by-rank turn-in) / DRESS
RIGHT, DRESS (the arrival dress) / MARK TIME, MARCH (the standing pause).
A composed movement (a column turn WHILE compressing) shows two lines,
primary on top.  Pure read, the view-reads law: the bridge's
`formation_orders`, drawn by the viewer along the block's TOP EDGE as the
player sees it — the screen-highest edge wins, so the tilt follows that
edge and never reads steeper than 45 degrees (the orbiting camera
re-anchors to an adjacent edge); the text is the cohort's colour.



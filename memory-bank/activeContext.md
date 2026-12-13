# activeContext.md — the working state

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

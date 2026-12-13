# activeContext.md — the working state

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

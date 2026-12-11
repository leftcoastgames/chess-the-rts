# Movement pins — the drill handbook's first tranche

Binding per D19 (homes **re-homed to 02f by D20**): these are the movement
system's design backlog — the playbook's first tranche, executed inside
**02f** after the design pass (`docs/design/drill_handbook.md`) is reviewed.
They are **post-port design changes** (D14 territory): behavior expectations
change deliberately, each behind a recorded decision, verified by the course
bars + determinism tests, with the affected plan-01 fixtures re-baselined or
retired with a note.  They execute in order (D17) and none starts before 02f
opens (which requires 02e closed).

## 1. OPEN-RANKS: smooth interleaving
Two units passing one another should **spread evenly by increasing individual
spacing** and pass through the gaps they create — not split into two smaller
blocks that open and close like a gate (the current lattice-division behavior;
visually striking, not the spec'd feel).
**Home:** 02f (playbook play: the interleaving pass; the passage/lattice
machinery it modifies is exactly the plan-01 certified core).

## 2. Column movement by ranks
A column moves and turns by **wheeling one rank at a time** instead of the
whole formation wheeling as a block — much more agile for narrow marching
columns.
**Home:** 02f (playbook play: wheel by ranks).

## 3. Column → battle-line deployment
Going from marching column to battle line **smoothly by a column turn**: the
ranks at the front of the column end up at one end of the line, the back
ranks at the other end.
**Home:** 02f (playbook play: column → line).  The *manual* counterpart —
the player draws the line with R-drag — lands earlier, in 02e.

## 4. Facing movements
Turn the whole formation 180° **without disturbing where the individuals
stand** (each man turns in place).
**Home:** 02f (playbook play: facing movements).

## 5. The marching-drill playbook (umbrella)
The end state: a playbook of drills — columns, lines, facings, interleaving
passes — that units **smartly apply to their situation** (the scheduler reads
the field — way width, corners, friends — and schedules plays; see
`docs/design/drill_handbook.md`).
**Home:** 02f builds the play interface + scheduler; 02g's batteries tune
it.  This is the movement system's "done" (D20's bar: dense urban/fortified
marching as smooth as open field, measured).

## 6. Movement noise (feel)
Some movements are too perfectly synchronized and read robotic — add per-man
noise so the drill keeps its shape but the individuals breathe.
**Home:** a feel pass inside 02f/02g, after the mechanics above land;
deliberately last.
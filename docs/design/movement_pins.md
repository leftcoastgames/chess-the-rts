# Movement pins — the marching-drill backlog

Binding per D19: these are the movement system's design backlog, in order.
They are **post-port design changes** (D14 territory): behavior expectations
change deliberately, each behind a recorded decision, verified by the course
bars + determinism tests, with the affected plan-01 fixtures re-baselined or
retired with a note.  They execute in order (D17) and none starts before the
plan that owns it says so.

## 1. OPEN-RANKS: smooth interleaving
Two units passing one another should **spread evenly by increasing individual
spacing** and pass through the gaps they create — not split into two smaller
blocks that open and close like a gate (the current lattice-division behavior;
visually striking, not the spec'd feel).
**Home:** plan 05 (the movement-design backlog; the passage/lattice machinery
it modifies is exactly the plan-01 certified core).

## 2. Column movement by ranks
A column moves and turns by **wheeling one rank at a time** instead of the
whole formation wheeling as a block — much more agile for narrow marching
columns.
**Home:** plan 05.

## 3. Column → battle-line deployment
Going from marching column to battle line **smoothly by a column turn**: the
ranks at the front of the column end up at one end of the line, the back
ranks at the other end.
**Home:** plan 05.

## 4. Facing movements
Turn the whole formation 180° **without disturbing where the individuals
stand** (each man turns in place).
**Home:** plan 05.

## 5. The marching-drill playbook (umbrella)
The end state: a playbook of drills — columns, lines, facings, interleaving
passes — that units **smartly apply to their situation** (the movement AI
chooses drills, not raw orders).
**Home:** the movement AI plan that follows 05; this is the movement system's
"done".

## 6. Movement noise (feel)
Some movements are too perfectly synchronized and read robotic — add per-man
noise so the drill keeps its shape but the individuals breathe.
**Home:** a feel pass after the mechanics above land; deliberately last.
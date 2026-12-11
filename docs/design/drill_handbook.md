# The Drill Handbook — the playbook, the scheduler, and training as a physical force

**Status: DESIGN PASS — under construction.**  The research pass (a separate
agent) feeds the play catalog (§3); nothing here is implemented until 02f
opens, and 02f does not open until 02e closes (D17).  This document is the
spec the 02f implementation builds against and the 02g batteries measure.

## 1. The doctrine (D20)

> I don't want slippery "modern RTS" movement.  I want chunky formations —
> operated by competent commanders who navigate traffic jams, tight corners,
> and dense terrain with a playbook of orders based on actual close-order
> drill.

The final shape: **a playbook of drill movements and a system for scheduling
them**, where formations smartly route themselves around obstacles and each
other to reach the place the player ordered — and **poorly trained units have
certain plays switched off**, manifesting their poor training as a physical
force on the battlefield: jams, botched corners, disordered arrivals.  No
stat multiplier, no hidden roll — a play the unit doesn't know is a play it
cannot perform.

## 2. The three layers

| layer | what it answers | where it lives |
|---|---|---|
| **The engine (actuator)** | what a formation *physically can* do: lattice, slots, anchor march, traffic, passages | the plan-01 port — certified, byte-exact |
| **The playbook** | what *plays* exist: parameterized drills the actuator can perform | `sim-core` (02f) — play definitions + execution |
| **The scheduler** | which plays, in what order, when — the competent commander | `sim-core` (02f/02g) — decomposes a player order into a play schedule |

**Today's engine IS the untrained baseline.**  The plan-01 port — one raw
order, formations shoving through traffic by contact physics alone — is
exactly what a unit with an empty playbook does.  The prototype's measured
jams (OPEN-RANKS' 2.1 s close-ranks stall, CROSS riding the stuck cap) are
not bugs under this model: **they are what zero training looks like.**  The
playbook adds competence on top, play by play; the raw march remains the
fallback when no play applies or the mask is empty.

**The bars become a dial.**  The same course marched with N plays enabled
produces measurably different smoothness — the 02g batteries plot it.  A
course that is "failed" at zero training may pass at full training, and the
delta IS the training system's physical effect.

## 3. The play catalog (skeleton — the research pass fills this)

Each play entry, when specified, carries: **mechanics** (what the actuator
does — lattice/slot/anchor changes), **trigger** (the scheduler's condition:
way width, corner geometry, friends in path, order intent), **mask bit**
(which training level unlocks it), **test** (the 02g battery that proves it).

| play | mechanics (from the D19 pins + close-order drill) | pin |
|---|---|---|
| **Column of route** | shrink frontage to a narrow column for streets/gaps; march | — |
| **Wheel by ranks** | turn by pivoting one rank at a time — agile in tight corners | pin 2 |
| **Column → battle line** | deploy by a column turn; front ranks to one end, rear to the other | pin 3 |
| **Facing movements** | turn 180° in place, individuals keep their ground | pin 4 |
| **The interleaving pass** | spread evenly by widening spacing; pass through own gaps | pin 1 |
| **Passage of lines** | cross through a friendly formation cleanly (yield + re-form protocol) | — |
| **Form to a drawn frontage** | the manual order: R-drag defines the line (02e's manual counterpart) | — |
| *(research pass adds here)* | | |

## 4. The scheduler

Decision inputs (the commander reads the field): way width vs frontage;
corner angle ahead; friends in or crossing the path (crossing → passage
plays; converging → yield/interleave); destination intent (move vs hold
facing); training mask (what this unit knows).  Output: an ordered schedule
of plays, each executed to completion (or aborted by re-planning when the
situation shifts).  Re-planning cadence and precedence rules are open — for
the research pass.

## 5. The training model

A unit's training level selects its **play mask** — a set of enabled plays.
The scheduler may only schedule masked plays.  Mask sources: unit type
(pawns/levies thin, veterans thick — the chess-army theme), later campaign
growth via the per-cohort XP hook (D15).  Balance lives in `sim-data` (the
ONE table) once 02g tunes it.

## 6. What this touches (the 02f/02g contract)

- 02f: the play interface + scheduler skeleton + the training mask in
  `sim-data` + the first drill tranche + the **URBAN course** (dense
  streets/plazas — the proving ground, no JS oracle: bars + determinism
  gates per D14).
- 02g: the batteries — jam scenarios, corner drills, passage drills,
  dense-muster perf — and the smoothness-vs-mask measurements.  **The bar:
  dense urban/fortified marching as smooth as open field**, measured, not
  vibes.
- The course traces are safe: plays are additive order paths the plan-01
  courses never invoke — the 18-trace net must stay green throughout.

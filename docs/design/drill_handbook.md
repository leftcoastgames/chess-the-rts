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
  
## 7. The Drill Handbook — Research Drop

Everything below is organized around the skeleton you gave: the playbook (parameterized drills driving your lattice/slots/anchor actuator), the scheduler (the competent commander decomposing orders into schedules of plays), and the play mask (training as capability, not stat). Every number is either sourced or computed — the arithmetic was done in scripts/tempo_calcs.py, and the source list at the end says honestly what I read directly versus what I could only confirm via search snippets.
0. Orientation: your stack is the canonical decomposition

Your three layers map almost one-to-one onto how both academia and shipped games have decomposed group motion for 30 years:

    Craig Reynolds' GDC '99 paper explicitly divides motion into three levels — locomotion (the lower level), steering behaviors (the middle), and goal setting and strategy (the higher) [15]. Your actuator is locomotion+steering; your playbook is the middle-level vocabulary; your scheduler is goal setting.
    Shogun: Total War shipped exactly your shape in 2000: per-unit behavior systems (they used pre-defined neural nets per objective: formation movement, avoiding fire, attacking) sitting above pathfinding, with formation-keeping as an expected unit behavior even in bad terrain [17]. The lesson from their postmortem: formation movement through mountains and forests was "tricky" — the failure mode you're designing against.
    Continuum Crowds (Treuille/Cooper/Popović, SIGGRAPH 2006) is the reference for the layer under the scheduler: a dynamic potential field integrating navigation, crowd density, and terrain cost in one field [16]. You don't need fields — your corridors-and-plays approach is more "drill" and more legible — but it's the right citation for why per-man steering inside a reserved corridor works.

One framing insight before the catalog: the historical drill manual IS a playbook. The 1791 French règlement is literally organized as a tree of parameterized maneuvers by echelon — School of the Soldier → School of the Company → School of the Battalion → Line Evolutions — with named, numbered articles like Changement de direction, Marche oblique par bataillon, Déploiement, Passage des lignes, Contremarche, Passage du défile, Formations par échelon [3]. Steuben's 1779 Blue Book was written precisely because untrained Continental soldiers physically could not execute these plays, and training was the act of installing them [4][5]. Your play-mask mechanic isn't a game abstraction — it's what drill manuals were for.
1. The era-scan: the same atoms recur for 2,000 years

This is the evidence for "timeless." The same ~15 movement atoms reappear whenever people walk briskly in sync, because they're forced by three invariants: human gait mechanics (one foot at a time, finite stride), rigid-body math (the outer man of a wheel must move faster than the inner — that's geometry, not culture), and hierarchy (one brain can't micro-manage 80 bodies, so instructions must be composable named maneuvers).
Movement atom
	
Roman (attested)
	
French 1791
	
US 1855 / modern TC 3-21.5
	
Band & DCI
March in column	agmen (march column)	colonne de route / par file	column of route; march by files (Steuben) [4]	block band, 8-to-5 grid [12][13]
Turn in place, per man	— (facing evidence thin)	face / demi-face	Left/Right/About FACE	(unused — bands turn by marching)
45° shift, dress kept	—	Marche oblique (Art 4) [3]	oblique march	diagonal / slide (uncited vocabulary)
Wheel on a pivot	conversio (secondary †)	wheeling, School of Company	To Wheel (Hardee); TC wheel	rolling turn
Column turn at a point, rank by rank	—	Changement de direction by peloton [3]	Column Right, MARCH — successive execution [1]	gate turn per file
Line → column	—	prise de intervalle / march by flank	By the right flank, MARCH	company front → block
Column → line	column to acies	Déploiement en avant / sur le flanc [3]	Forward into line / On right into line (Hardee) [6][7]	company front expansion
Spacing modulation	quincunx intervals (debated) [11]	colonne serrée / ouverte	Open Ranks / Close Ranks [1][2]; Extend/Close interval	step-sizing: 16-to-5 … 4-to-5 [13]
One unit through another's gaps	velites retire through manipular gaps (Polybius/Livy, debated) [11]	Passage des lignes [3]	passage of lines (forward/rearward, FM 3-90 family)	shared diagonal / push-through
Narrow-gap crossing	march through camp streets/gates	Passage du défile [3]	by file / by twos	single-file tunnel
Reverse in place	—	Contremarche [3]	countermarch; About FACE	(rare)
Reverse while marching	—	conversion sur place	To the rear, MARCH	reversé / turn-around
Emergency compact	orbis (circle), agmen quadratum (square) †	forme the carré	form square (Civil War era)	n/a
Rally point	the standard (signa) as rally anchor †	drapeau/étoile	assemble to the right	form block on the drum major
Wait in place	halt	Marquer le temps (halt in march)	Mark time, MARCH	mark time in place

† = Roman cells marked from secondary literature/convention rather than a fetched primary text; the Polybius/Livy gap question I could read directly, and the scholarly consensus per Brueggeman is that legions probably closed and re-opened gaps rather than marching into combat with them open [11]. Treat "gaps in the line" as a design permission, not a historical certainty.

Two useful convergences the table hides:

    Tempos barely changed in 2,300 years. Vegetius' common step = 20 Roman miles in 5 hours ≈ 1.65 m/s, full step 24 miles ≈ 1.98 m/s [8][10] (and since Roman "summer hours" were seasonal — roughly 1.1–1.25 modern hours near the solstice — the real speeds are if anything a bit lower, closer to 1.4–1.5 m/s). US quick time = 1.52 m/s. A band at 160 bpm on 8-to-5 = 1.52 m/s — identical to US quick time [12][13]. Humans plus packs plus formation dressing converge on ~1.3–1.7 m/s for "brisk in formation" and ~2.2–2.3 m/s for "hurried."
    The wheel's speed profile is physics. In any pivot wheel, each man's speed is proportional to his radius. Across a 20-file cohort front that's a 19:1 speed ratio between the pivot man (marking time in place) and the outer file. Every era invented the same countermeasures (pivot man halts; everyone dresses to the wheeling flank; step length shrinks as radius shrinks) because the math leaves no alternative.

2. The playbook: a catalog of 20 parameterized plays

Each play below is written to sit directly on your actuator. The actuator contract every play assumes (your plan-01 core, as I understand it):

    an anchor — the formation frame (position + facing) slots hang off;
    a lattice — per-man slots as offsets in that frame, re-indexable;
    spacing scalars — lateral interval and front-to-back distance per rank pair;
    a tempo clock — shared cadence phase + per-man step length;
    a dress vector — where each man takes his alignment from.

A play is then just a parametrized trajectory of these five things over time, plus preconditions and tolerance bands. That's the closed finite vocabulary claim: ~20 plays cover essentially everything armies, marching bands, and civilians-in-a-hurry did for two millennia. Entries marked [your #N] answer your original six points.

Timing figures use the worked cohort: 80 men, battle line 4 ranks × 20 files → frontage 10.6 m (34.8 ft), depth 3.0 m at 22" file spacing / 40" rank distance; route column 2 × 40 → 39.6 m long; quick time 1.52 m/s.
A. Locomotion primitives

P1 — ROUTE COLUMN ("Forward, MARCH")
The baseline. Column of 2 files (or 4), loose-ish distance, quick time. Parameters: column width (2/4 files), tempo, distance scalar. No constraints beyond corridor width ≥ frontage. Scheduler hook: default march formation whenever corridor < 1.5× battle frontage — which is the historical default too (armies marched in column of route and deployed near the objective).

P2 — MARK TIME ("Mark time, MARCH")
March in place. This is the queue primitive: it looks like drill, not like a parked unit — men keep stepping, keep their phase, keep their shape. Parameters: duration/until-event. Scheduler hook: the "holding pattern" for traffic — a unit waiting for a crossing or a gap marks time instead of standing still, which reads as competent and keeps them ready to step off on one beat.

P3 — HALF STEP / CHANGE STEP ("Half step, MARCH" / "Change step, MARCH")
Two tempo primitives. Half step (15" instead of 30" at the same cadence = half speed) is how drill narrows a formation's footprint mid-move — finishing a wheel, squeezing past an obstacle, dressing up. Change step is the resync primitive: each man adjusts his stride so his next left foot lands on the beat. Engine reading: a global phase clock plus per-man phase offsets; change step is a one-beat phase rewarp that the scheduler can call on any man or rank whose phase drifted. You get this for free with your noise system if noise is phase-based (§5).

P4 — HALT & DRESS ("Platoon…HALT" → "Dress right, DRESS")
Two-phase: stop, then align. The stop should cascade front-to-back (front rank plants its halt step first, rear ranks complete their final step) — one step of ripple ≈ 0.6 s at quick time through the whole 4-rank line, more in column. Then a dressing pass: each man steers to rank-neighbor alignment with small corrective steps. Parameters: dress direction (toward which guide), correction aggressiveness. Untrained signature: no dressing pass → unit arrives "roughly in shape" but visibly not dressed — the strategic "arrives disordered" state.
B. Turns & shifts

P5 — FACING ("Left FACE" / "About FACE") [your #4]
The whole formation rotates 90°/180°/45° without moving any man's position: anchor rotates in place, slots stay fixed in the frame, each man just turns his body (heel-toe pivot, ~0.5–1 s). Nothing about the lattice changes — this is the cheapest play in the book, and that's the point: it's free mobility without translation. Params: angle, direction. Noise: trivial (tiny per-man start offset, 0.2–0.4 s). Untrained signature: a fraction of men face late or face the wrong way — a shiver through the formation rather than a crisp snap. Scheduler note: facings are the correct answer when a stationary unit needs to change its watch direction; reserve translation plays for actual displacement.

P6 — OBLIQUE MARCH ("Right oblique, MARCH")
March at 45° while keeping the dress perpendicular to the original front — each man's body angles 45°, his feet make the oblique step, his eyes stay on his guide. It's the "sidle" play: shift the whole line one or two file-widths sideways without turning it. Params: angle (45° standard; 30°/60° variants), duration or lateral distance, then "Forward, MARCH" to resume. Engine reading: anchor translates laterally, facing unchanged; slots unchanged. Timing: one file-width (22") at oblique ≈ 0.5 s… realistically a half-dozen steps with ripple. Use cases: micro-corrections before contact (gap-filling against an enemy frontage), lateral dodging around small obstacles without breaking the line. Untrained signature: the oblique degenerates into a drift — men turn fully instead of half-facing, and the line's facing wanders.

P7 — WHEEL (line wheel: "…wheel, MARCH")
The whole line turns on a fixed pivot flank. Mechanics: pivot man marks time; every other man's speed ∝ radius: v_i = ω · r_i; everyone dresses to the wheeling flank continuously. Params: pivot flank, angle (usually 90°), arc radius (frontage). Timing (computed): for your 20-file cohort the outer man covers a 16.7 m arc ≈ 10.9 s at quick time; the pivot man covers ~0. This play is where "chunky" is earned — the wheel visibly bends the line through the turn, unlike a rigid-block rotation. Untrained signature: men on the far flank lag (they're asked to sprint ~1.5 m/s while the inner files shuffle), the line bows backward, and the completed front is undressed — a curved, straggled corner instead of a clean new front.

P8 — CHANGE DIRECTION ("Column right/right-oblique, MARCH") [your #2] — the corner play, executed rank by rank
A marching column turns at a point not as a block but by successive wheels: each rank (or element) executes its own small wheel when it reaches the same pivot point. This is exactly TC 3-21.5's Column Right in successive execution [1] and the 1791 règlement's Changement de direction by peloton [3]. Mechanics in engine terms:
text

# P8: successive column turn at corner point C, turn angle θ
# column = list of rank-groups, front to back; each has width w (files*spacing)
for rank in column:                       # front to back, naturally ordered by motion
    trigger(rank): when rank.leader crosses arc-entry point of C
    on trigger:
        rank.wheel(pivot = C projected onto rank's inner file line,
                   angle = θ,                    # usually 90°
                   pivot_man = mark_time()       # turns in place, ~0 displacement
                   others = speed ∝ radius, dress toward wheeling flank)
        after θ: rank resumes straight march on new bearing (auto "Forward, MARCH")

Every rank follows the same arc family around the same corner, so the column comes out of the corner the same width, same order, same distances — traffic-law compliant, no clipping. Per-rank wheel arc for a 2-file column ≈ 1.8 m ≈ 1.15 s each, but ranks overlap in time, so the column's total delay vs. a straight march is tiny; the visual is a wave of small wheels rounding the corner. Params: θ (45/90/135), pivot side, whether trailing ranks half-step to hold gaps. Untrained signature (mask LOCKED): no successive machinery → your engine falls back to rotating the anchor as a rigid block → the block-skid: the column pivots around its centroid like a bus, sliding sideways, clipping the corner. That one fallback behavior is the entire "no slippery modern RTS movement" pitch, negatively defined.

P9 — TO THE REAR ("To the rear, MARCH")
In-motion 180° reversal. Each file turns back on itself while marching (the modern command has each rank make a ~4-count move stepping back through its own file line); files keep their lateral spacing, ranks invert front-to-back. Params: side (left/right file crossing). Timing: ~2–3 beats plus ripple down the column. Untrained signature: the most collision-prone play in the catalog — a masked unit doing a naive 180° anchor flip interpenetrates its own files. If you want one play to gate behind training to make low-quality units feel dumb in retreats, this is it.
C. Formation transitions

P10 — MARCH BY THE FLANK ("By the right flank, MARCH")
Line → column (or column → line) in one simultaneous beat: every file turns 90° at once (it's a facing executed in motion), so the line collapses into a column whose head is the old right (or left) file. Timing: ~1 beat + a couple of straightening steps. This is the fast transition — used to vacate a position or enter a road. Its sibling the column → line is slower (P11/P12); the asymmetry is real and should exist in-game: collapsing is quick, deploying is a project.

P11 — FORWARD INTO LINE ("…deploy forward") [your #3] — column → battle line, en avant
The classic deployment [3][6]: the head of the column marches onto (or is halted on) the target line; each successive element wheels onto the line at its own pivot point as it arrives, marching up to dress on the guide. The front of the column ends at one flank of the line, the rear at the other — exactly the end-state you described. Engine version:
text

# P11: deploy column forward onto line L (a ray through anchor_target)
assign target slots on L in column order: head-of-column -> leftmost (or rightmost) slot
for elem in column:                        # front to back
    trigger(elem): when elem reaches its pivot point
                   (intersection of L with elem's lane, offset by prior elems)
    on trigger:
        elem.wheel(pivot = its pivot point, angle = ±90°)   # small local wheel
        elem.march_to(dress_line = L, guide = prior elem's guide)
    on arrival: elem.dress(toward guide); elem.halt()
done when all elems dressed & halted

Params: direction (deploy left or right → which column-end becomes which flank), halt-vs-roll-through, target line (from player-drawn frontage or scheduler default). Timing (computed): lower bound = column length / speed = 26 s for a 2×40 route column at quick time, 17 s at the double-quick (Hardee's 165 spm/33" ≈ 2.31 m/s [6]) — and historical drillnet commentary notes late-war US drill pushed deploying at the double-quick without halting precisely to compress this window. Untrained signature: without successive wheeling, masked men funnel toward the head of the line and straggle in — "arrives disordered" as an emergent property, not a debuff.

P12 — INTO LINE ON THE FLANK ("On right into line" — sur le flanc)
Column → line perpendicular to the march direction, formed to a flank: each column element, on reaching the pivot zone, faces the line direction and marches up behind the element ahead. Slower than P11 (elements travel the full frontage lengthwise), used when the arrival direction is wrong for a forward deploy — e.g., coming down a road that runs along where you want the front. Params: flank side, halt-vs-roll. Pair P11+P12 = the scheduler's two answers to "deploy here," chosen by the angle between march direction and desired front.

P13 — CLOSE / DOUBLE FILES ("Close intervals" / doubling the files)
Frontage modulation: halve frontage, double depth by pairing files (one file steps behind the other — Steuben's doubling the files family [4]), or the reverse. Lattice re-index with a short ramp. Use: squeeze from 20-file frontage to 10 for a gate, or expand back on the far side. Timing: a few steps of lateral shuffle ≈ 2–4 s for the cohort. Untrained signature: pairs form unevenly, depth distances sag, and the unit comes out of the gate ragged — or jams in the gate (which is really P17 territory).
D. Spacing & passage

P14 — EXTEND / CLOSE ("Extend to the left/right, MARCH" / "Close, MARCH"; Open/Close Ranks for depth) [your #1's primitive]
The pure spacing-scalar play: ramp interval (lateral) and/or distance (depth) by a factor while holding the anchor. TC 3-21.5's open-ranks procedure is the canonical choreography — ranks move different amounts (in the standard inspection version the front rank takes 3 steps forward, the next 2, the next 1, rear stands fast, and Close Ranks reverses it) [1][2]. Params: factor (×1.5, ×2…), direction of expansion (toward which flank / which rank), ramp duration. This is the primitive half of your interleaving pass: opening gaps is what lets another unit through. Historically licensed: extend/close interval is standard drill [1], the quincunx debate [11] shows the Romans thought in the same terms (whether they opened them mid-battle or not), and bands literally train a ladder of step sizes (16-to-5, 8-to-5, 6-to-5, 4-to-5) so spacing can be modulated without breaking cadence [13].

P15 — THE INTERLEAVING PASS [your #1]
A composed play, not a single historical command — the honest framing is "two timeless atoms glued together": P14 (extend) + P1 (march through) + P4 (redress). Conditions: bearings roughly opposed or oblique; corridor wide enough that both frontages fit at extended interval; neither unit masked-out of P14. Mechanics:
text

# P15: unit A and unit B pass through each other, opposite bearings
plan:
  gapFactor = smallest f such that A.frontage*f + B.frontage*f <= corridor.width
  A.schedule(P14, factor=f, expand="outward", phase="ramp 2 beats")
  B.schedule(P14, factor=f, expand="outward", phase="ramp 2 beats")
  # phase-offset the files so A's files slot into B's gaps:
  lateral_offset = one extended lane per unit  (A shifts half a lane right, B half left)
  both: march straight through the overlap window at unchanged tempo
  exit: both schedule(P14, factor=1) + P4 dress

Timing (computed): the true interleave window — one depth plus one rank, at combined relative speed 3.05 m/s — is about 1.3 s of shared space; the pass is over fast, which is why it works: neither unit ever has to stop. The expensive parts are the ramps (extend ~2 beats, redress ~2 s). Untrained signature: either unit missing P14 → no gaps → the two units meet as solid walls and the per-man avoidance layer takes over → blob, jam, stall. That's your training-as-physics mechanic exactly, and it needs zero special-case code: it falls out of primitives being unavailable.

P16 — PASSAGE OF LINES (passage des lignes [3]; modern forward/rearward passage of lines)
More constrained than P15: a moving unit passes through a specific friendly unit that is holding a position (forward passage) or retires through one (rearward). Historical order of operations, which is a good algorithm: coordinate → the stationary unit opens gaps (its own P14, possibly asymmetric, opening only where the passer will cross) → the passer picks a gap per file (bipartite assignment of passer-files to gaps), moves through at reduced tempo with half-steps, re-forms and dresses on the far side.
text

# P16: passer X through holder H
gaps = H.open_gaps(P14, lanes = where X will cross)      # H keeps its own shape per rank
assignment = min_cost_match(X.files, gaps,               # cost = lateral travel
                             forbid = out-of-mask lanes) # mask check lives HERE
X.march(corridor_lanes = assignment, tempo = half_step_until(clear))
X.dress(P4, guide = far-side guide)                      # exit state: formed, not straggled

Coordination events (contact point = where file-leaders confirm the gap line; release point = where X is formed again) map directly to your scheduler's trigger vocabulary. Untrained signature: no P14 in H → no gaps; no assignment machinery in X → files pile at the nearest gap → a jam that propagates backwards through X's column. If you want training to visibly decide battles at chokepoints, this play is the centerpiece.

**Implemented (D27, landed 2026-12-12):** `crates/sim-core/src/passage.rs` — the plan/lanes/march/close algorithm (the plan drawn once from the closed stand and latched; least-walk lane assignment, no centre-line crossing; places march at PASS_OPEN_V and walk home on the rear-clear), carried by the YIELD/DRILL/GOVDRILL styles.  P15's interleave pass is DRILL's `drill_overlay` (ramped, pair-offset).  Measured in the PASSAGE-* trials (`trials.rs`) and `tests/contested_gate.rs`; doctrine in `docs/design/movement_styles.md`.  Still primitives-to-build: P14 as a schedulable play (the training-mask slice owns the scheduler).

P17 — DEFILE (Passage du défile [3]; "by file, left/right" / by twos)
Cross a narrow gap (bridge, gate, ravine throat): close/double files (P13) to the width that fits, funnel through with the head maintaining order, expand back to march or battle formation on the far side. Params: minimum width, file count in the throat (1 or 2), whether ranks hold order through (military) or compress freely (mob). Timing: a 39.6 m route column takes ~26 s to pass a point at quick time — a bridge is a queue, and the drill answer is "the queue is shaped." Untrained signature: throat jam — frontage doesn't reduce in time, men arrive at the gap abreast, per-man avoidance scrambles them, and the far side fills disordered.
E. Recovery & emergency

P18 — ROUTE STEP ("Route step, march")
The loose-march state: no dress, no locked phase, step lengths individualized, noise maxed. It's not a failure state — it's the correct play for broken ground and long approaches, and every army used it on the march. Engine importance: it's the universal fallback. Any masked-out play degrades to some primitive, and the bottom primitive of everything is route step. It should look comfortable — men in route step should read as veterans strolling, not as robots glitching.

P19 — ASSEMBLE ON THE STANDARD (rally)
After disorder: men converge on the anchor point (the standard — the Roman signa were literally the rally coordinates † [10]) in route-step, then dress (P4) into whatever formation the mask allows. Engine reading: this is the "re-seat the anchor" play — the one play whose precondition is that the lattice is broken. Params: target formation (whatever the unit can hold), converge radius. The two-phase structure (loose converge → tight dress) is what makes recovery look organic rather than teleporty.

P20 — FORM SQUARE / ORBIS (emergency compact; optional)
Lattice morph to a perimeter (ring or box), facing outward. Roman orbis/square †, Napoleonic carré. In your engine it's mostly a stress test of lattice morphing, and a mask-gated panic button. Deprioritize unless cavalry exists.
3. The scheduler: the competent commander

The scheduler decomposes a player order into a schedule of plays keyed by triggers, reserves space-time corridors for them, resolves conflicts between units with traffic rules, and replans when the world argues. Design targets: it thinks slowly (a few Hz is plenty — plays run themselves on the actuator), it speaks only in plays, and it is the only layer that knows about other units.
3.1 Order grammar and decomposition
text

Order ::= MoveTo(dest)
        | MoveToFrontage(dest, center, facing|width)   # the player drew a line
        | RallyTo(point, formation)
        | Posture(...)                                  # garrison, hold, refuse flank

decompose(order, unit):
    path = route(unit, order, cost = terrain + traffic + mask_penalties)
    return compile_plays(unit, path, order)

compile_plays walks the path polyline and classifies features, emitting plays with triggers:
text

compile_plays(unit, path, order):
    f_march = choose_march_formation(unit, path, order)
        # survey corridor width along path vs unit footprints;
        # route column default; line only if corridor allows AND combat imminent
        # mask check: a unit that can't P11 shouldn't be marched as a column
        # it must deploy from — pick the formation it can exit cleanly
    s = [(P1, f_march, trigger=now)]
    for corner, defile, gate in features(path):
        if corner.angle >= 45°:  s += [(P8, theta=corner.angle, trigger=at(corner))]
        if gate.width < unit.depth_footprint: s += [(P17, trigger=before(gate))]
    if order is MoveToFrontage:
        s += [(P11 or P12, target_line=order.line, trigger=at(deploy_point))]
    s += [(P4, trigger=on_arrival)]
    return Schedule(s)   # triggers: path-progress s, time, event

Deploy point placement is a real decision: give the deploy enough runway (the 26 s / 39.6 m figure) that the unit isn't still forming when it contacts the enemy; the scheduler should back the deploy point up the path until column_length + safety fits.
3.2 Traffic control — where the "competent" lives

Multi-unit deconfliction is the scheduler's core job, and the historical answers map to clean rules:

    Corridor reservation. Each scheduled play declares a swept region (polyline corridor × time window, widened by formation footprint). Reservations are checked pairwise at schedule time. This is Continuum Crowds' insight (congestion is knowable before bodies collide) [16] implemented at play granularity instead of per-agent.
    Precedence, in order: (a) units in contact or ordered to hold outrank movers; (b) the unit with the narrower required corridor outranks (it's cheaper to yield the wide one); (c) tie-break by order seniority, then a fixed convention (right of way to the right — arbitrary but consistent, and consistent conventions look like drill).
    Yield means a play, not a slowdown. The yielding unit doesn't brake — that's the slippery-RTS sin. It executes: P2 mark time at a holding point short of the conflict (if the conflict is a crossing), or P6 oblique to slide its line clear (if it's an overlap), or P14 close to pull depth in. Three yield-plays, chosen by geometry.
    Pass vs. wait (the traffic light decision for opposing/oblique flows): if 2 × extended frontage ≤ corridor width and both units have P14 in mask → schedule P15 interleave. Otherwise the lower-precedence unit holds (P2) at the last clearing before the pinch. The decision is computable at plan time from geometry and masks.
    Deadlock policy. Two units each waiting for the other: resolve by precedence (rule 2), with a timeout that escalates to replanning the route, not a nudge. A commander who can't resolve traffic reroutes; that behavior reads as competence too.

3.3 The mask reaches the scheduler

Two couplings worth building deliberately:

    Mask → cost, not just capability. A unit lacking P16 can still be routed through a friend's position — but at a huge traffic cost and with a predicted jam. That makes bad training visible in the plan arrows, not just in execution.
    Formation choice respects the exit. Never schedule a unit into a formation it can't leave. A levy unit (no P11) gets routed to arrive in line-ish formation from the start, or arrives and blobs deliberately — the scheduler plans around the jam it knows will happen.

3.4 Interruption and replanning

Every play declares clean abort states (e.g., P8: "after any rank completes its wheel"; P11: "after any element is dressed"). On order change or obstruction: finish the current clean state → P4 dress (cheap, stabilizes) → recompose from actual pose. On play failure (tolerance breach — e.g., a wheel took too long, corridor blocked mid-execution): unit drops to P18 route step, scheduler replans from the disordered-but-localized state, P19 if the lattice itself is lost. The point of always landing somewhere legal (route step, then dress) is that there is no state the system can't recover from by composing plays — no special-case "stuck" logic.
4. Training = the play mask

The mask is a per-unit (by type and/or training level) map: play → {LOCKED, DEGRADED, DRILLED}. No stat multipliers anywhere in the movement system. The semantics:

    DRILLED: nominal tolerances, nominal tempo, standard noise amplitude.
    DEGRADED: same play executes, but with wider tolerance bands, capped tempo (frequent half-steps), higher noise amplitude, and narrower corridor competence (the scheduler routes it through wider gaps). Mid-grade units are mid-grade because their corners are sloppier, not because a hidden die rolled worse.
    LOCKED: the play is not in the grammar. The scheduler treats it as unavailable (§3.3). Execution falls to the nearest primitive, and the symptom is emergent.

The degradation ladder — this table is the whole mechanic:
Play
	
DRILLED
	
DEGRADED
	
LOCKED fallback
	
Observable symptom
P8 change direction	successive rank wheels, hugs the corner	same, wider dressing bands, slower	rigid anchor rotation	block-skids corners
P11 forward into line	successive element wheels, dresses on guide	same, sagging depth, slower	march to line & per-man drift	arrives straggled/disordered
P14 extend/close	crisp ramps on the beat	slow, uneven ramps	none (scalar ramp)	gaps open late/unevenly
P15 interleave pass	clean pass, nobody stops	sloppy pass with bumps	P2 + wait	blob & jam on meeting
P16 passage of lines	gap assignment, half-step through	partial gaps, off-tempo	P2 + wait or jam	friendly-traffic jam
P17 defile	orderly funnel, order held	ragged funnel	no frontage reduction	throat jam
P7 wheel	speed ∝ radius, line stays dressed	bowed but recovers	rigid-block rotate	bowed, undressed corner
P9 to the rear	files cross cleanly	shuffling, slow	naive 180° anchor flip	self-interpenetration
P4 halt & dress	cascaded stop, dressed	ragged stop, half-dressed	all-stop	arrives "rough," not dressed

Three design consequences worth stating:

    The symptom list is the tutorial. Players learn unit quality by reading traffic: a levied unit skidding around a corner says more than any stat panel.
    Progression is visible. Unlocking P8 for a unit doesn't change a number; it changes what corners look like. Training montages become cinematography.
    It's historically exact. Steuben's Valley Forge problem was precisely that untrained troops couldn't execute the evolutions — the 1779 regulations were the mask, taught by rote, so that the army gained maneuver capabilities, not attack bonuses [4][5]. Frederick's edge was the same thing at scale. Drill was always capability-gating, not buffing.

5. Noise & feel: perturbation plus correction, never a random walk [your #6]

The single most important principle, borrowed from how real drill works: the formation is an attractor, and noise is something the system actively corrects. Men don't jitter randomly around their slots; they deviate (foot placement, fatigue, attention) and then continuously correct toward their dress point. Random walk noise reads robotic because nothing corrects it; correction-armed noise reads human because the shape "breathes."

Per-man state and update (per render frame, cadence-locked):
text

# per-man noise/dressing model
phi_i    # step phase, nominally locked to unit beat + personal offset o_i
len_i    # step length target (set by slot scheduling — see step-sizing below)
e_i      # vector: slot error (me, vs anchor frame)
dress_i  # alignment reference = projected rank-neighbor line (or guide)

each beat:
    inject:  o_i += N(0, sigma_start)   on step-off;   o_i decays toward unit beat
             foot_jitter = N(0, sigma_foot)            # placement, not heading
    correct: e_i += -k_dress * (e_i + k_align * misalign_to(dress_i))   # small real steps
    clamp:   |e_i| < tolerance_band(training level)     # DEGRADED = wider band

What this buys you, specifically:

    Dressing is the anti-noise force and it's directional (everyone aligns toward a guide), so corrections are coherent — lines visibly tighten after a play, which is the drilled look.
    Halts and step-offs cascade. Step-off: rank k starts on beat k (or half-beats) — the formation gets moving like a wave, not a teleport. Halt: front rank plants first, rear completes its step (P4). Both are 1–2 s of ripple across an 80-man cohort and both are the feel of chunk.
    Cadence-locked, stride-modulated motion — the marching-band trick [13]. Bands keep the drumbeat constant and solve every spacing problem by changing step length (16-to-5 through 4-to-5 [13]). Engine version: the unit beat never wobbles; slot-scheduling changes stride targets. Constant drumbeat + variable stride = rhythmic, human, and it makes your scheduler's timing arithmetic trivial (position = integral of stride, on a known clock). Audio can drive it: a per-unit cadence beat is literally the global phase clock, and units that fight alongside each other get their beats nearly in sync (phase-lock via hearing) — free cross-unit coherence, very Total War.
    Noise levels by mask: DRILLED ≈ 10–15% of slot spacing in placement jitter, small phase spread; DEGRADED ≈ 25–40%, visible ripple on every turn; LOCKED fallbacks produce structural disorder (no dressing at all) which no amount of jitter fakes.

6. Real → game mapping table

All speeds computed (Roman mile = 1,481.5 m convention; seasonal-hour caveat noted in §1):
Real anchor
	
Number
	
m/s
	
Suggested game mapping
US quick time (TC 3-21.5): 120 spm × 30" [1]	—	1.52	unit base speed ("march")
US double time: 180 spm × 30" [1]	—	2.29	run; costs stamina; mask-gated by fitness
US half step: 120 × 15" [1]	—	0.76	congestion/finishing tempo; inside plays
Hardee quick: 110 spm × 28" (86 yd/min) [6]	—	1.30	"heavy" units / packed formations
Hardee double-quick: 165 × 33" (151 yd/min) [6]	—	2.31	assault/deploy-at-the-run
Vegetius common step: 20 mi/5 h [8]	—	1.65	validates the base-speed band 1.3–1.7
Vegetius full step: 24 mi/5 h [8]	—	1.98	upper bound for forced march
Band 8-to-5: 22.5" step [12][13]	120–180 bpm	1.14–1.71	your tempo band for "drill" feel
8-to-5 sanity: 5 yd / 8 steps	—	0.5715 m	natural tile size: 0.57 m ≈ one man-slot
File spacing 22" / rank distance 40" [1]	—	0.56 / 1.02 m	lattice defaults (interval / distance)
Cohort 4×20 frontage / depth	10.6 / 3.0 m	—	footprint for corridor math
Route column 2×40 length	39.6 m	—	deploy runway requirement
Wheel 90°, 20-file line	16.7 m outer arc	—	10.9 s at quick time (outer man); radius-profile: 19:1
Successive column turn	1.8 m arc/rank	—	1.15 s per rank-pair wheel
Column passes a point	39.6 m @ 1.52	—	26 s (queue/defile baseline)
Deploy-forward lower bound	39.6 m @ 1.52/2.31	—	26 s / 17 s
Interleave pass window	4.1 m @ 3.05 rel.	—	~1.3 s of shared space

The headline for tuning: one world unit ≈ 0.57 m (the 8-to-5 step) makes every historical number land on small integers — file spacing 1 unit, rank distance ~1.8, frontage ~19, column ~70.
7. Prototype plan

Seven scenarios, ordered to build the stack bottom-up. Each has a pass gate that's checkable in-engine, not vibes.

    S1 — Corner (P8): route column takes a 90° corridor corner. Gate: column exits same width, zero corner clipping, per-rank wheel visible at ≤ 1.3 s/rank; mask-OFF build shows block-skid for contrast.
    S2 — Crossroads (scheduler): two columns conflict at a junction. Gate: precedence rule fires, loser executes P2 (not a brake), total delay < 1 column-length of travel.
    S3 — Bridge (P17): 2×40 column through a 1.5 m gap. Gate: frontage reduces before the throat (P13 ramp completes ≥ 1 rank-distance upstream), no interpenetration, exit re-expands.
    S4 — Deployment (P11): route column deploys onto a player-drawn frontage. Gate: time within 1.4× of the 26 s analytic bound; end state dressed (slot RMSE < tolerance); mask-OFF build arrives straggled.
    S5 — Interleave (P15): two cohorts, opposite bearings, wide street. Gate: zero inter-unit collision resolutions; pass completes with neither unit's speed dropping below 80% of march tempo.
    S6 — Passage of lines (P16): passer crosses a halted holder. Gate: gap assignment completes at plan time (no runtime groping); holder's shape survives (its slot RMSE stays in band); passer dresses within 3 s of clearing.
    S7 — Rally (P19): blob a unit (delete its anchor), then rally. Gate: convergence in route-step, dress completes, final shape = nearest legal formation for its mask.

Tunables to expose from day one: spacing scalars (interval/distance factors), wheel speed law gain, tolerance bands per mask state, noise amplitudes (start/foot/dress gain), cascade rates (step-off & halt ripple), tempo table. Debug overlays that earn their keep: corridor reservations, scheduled-play timelines per unit, per-man slot-error heatmap, per-unit beat phase.
8. Sources

Read directly (fetched): [3] 1791 Règlement table of contents — https://www.napoleon-series.org/military-info/organization/France/Infantry/reg1791/c_regtitle.html · [11] Brueggeman, "Gaps in the Formation" — https://www.karwansaraypublishers.com/en-us/blogs/gary-brueggemans-the-roman-army-ancient-warfare/gaps-in-the-formation · [13] Corps-Style Marching, step sizes — https://en.wikibooks.org/wiki/Corps-Style_Marching/Technique/Step_Sizes · [15] Reynolds, Steering Behaviors — https://www.red3d.com/cwr/steer/ and https://www.red3d.com/cwr/papers/1999/gdc99steer.pdf · [16] Treuille/Cooper/Popović, Continuum Crowds — https://grail.cs.washington.edu/projects/crowd-flows/continuum-crowds.pdf and https://dl.acm.org/doi/10.1145/1179352.1142008 · [17] "The Road to War: The AI of Total War" — https://www.gamedeveloper.com/programming/the-road-to-war-the-ai-of-total-war-part-1-

Verified via search snippets (quotes confirmed, full-text fetch blocked): [1] TC 3-21.5 Drill and Ceremonies (May 2021) — https://www.usarcent.army.mil/Portals/1/Documents/regs/TC%203-21.5%20Drill%20and%20Ceremonies%20May%202021.pdf and https://www.milsci.ucsb.edu/sites/default/files/sitefiles/tc3_21x5.pdf · [4] Steuben's Blue Book — https://ig.army.mil/Portals/101/Documents/IG%20History/Von-Steuben-Blue-Book.pdf (PDF not text-extractable; command-level quotes are from my working knowledge of the manual, not verified wording) · [5] https://www.americanrevolutioninstitute.org/steubens-blue-book-manual · [6] Shiloh Staff Ride Handbook (US Army War College) — https://www.armyupress.army.mil/Portals/7/educational-services/staff-rides/StaffRideHB_Shiloh.pdf · [7] https://acws.co.uk/archives-reenact-gilhams · [8] Vegetius translation — https://www.roman-britain.co.uk/classical-references/vegetius ("common military step twenty miles in five summer-hours… full step… twenty-four miles") · [10] https://penelope.uchicago.edu/encyclopaedia_romana/gladiators/vegetius.html · [12] Marching Fundamentals Ch. 5 — https://marchingartseducation.com/wp-content/uploads/2017/07/Ch.5_MarchFund.pdf · [14] DCI glossary — https://www.dci.org/news/do-you-speak-drum-corps

Honest gaps: 1791 tempo numbers (pas ordinaire/accéléré/de-charge spm) — I located the règlement's structure but couldn't verify tempos, so none are stated; band turn vocabulary (gate turn, military turn, slide) is standard technique terminology but my source for it got rate-limited, so treat those names as informal; Roman cells marked † rest on secondary literature; FM 3-90's passage-of-lines chapter sits behind a license wall, so P16's doctrine detail is built from the 1791 chapter structure plus general doctrine knowledge.

# Plan 04 — Combat implementation (combat system v2 on the live engine)

**Goal:** implement plan 03's spec on the engine — moves, attacks, the
melee formation handler, ranged volleys, momentum charges with the
auto-cycle, pressure, fatigue, break and rout — functioning on the
combat demo board: the wide field, red fully player-controlled, blue on
the random AI. Everything except special abilities (out of cut 1).

**Status:** in progress 2026-12-27. Slices land in order (D17); each
lands with its gate leg green and committed on
`combat-resolution-v2`. **No PR until the build is complete** (ruled
2026-12-27); slice commits stay individually green for bisecting.

**The working law:** this doc is the implementation's source of truth —
amend it in place as slices reveal realities (a re-measured constant, a
reordered phase), so it never drifts from the code. The spec of record
is plan 03; the measured baseline is its §12; the rulings are D47–D53.

---

## 0 — The ruled pins (2026-12-27)

1. **Queens are cavalry** — the better jockeys: light queen 150/125,
   heavy queen 200/175, `kind: cav`, both charge. Rooks counter her
   automatically: the anti-cav rule doubles vs `kind == cav`, and she is
   inside it.
2. **Both sides field heavy king + light queen** on the demo board.
   Light king and heavy queen stay roster entries for later scenarios —
   the muster is data.
3. **The reserve-attack gate**: half the side's pawn cohorts have any
   man in contact (cohort-level, not a man count).
4. **No PR until the V2 build is complete.**

---

## 1 — The constant table (transcribed to `config.rs`, values are LAW)

Every constant carries its ruling cite. The sim suite's measured numbers
are the source (`tools/combat_sim/`, outputs in `/tmp/sim_*.md`).

### Equation (plan 03 §2, D48)

```
HIT_SPAN        400.0   // P(hit) = clamp(0.5 + M/HIT_SPAN, floor, ceil)
HIT_FLOOR       0.05
HIT_CEIL        0.95
KILL_FLAT       0.03    // P(kill|hit) — flat, no margin term
```

### Modifiers (plan 03 §3)

```
COHESION_MAX    100.0   // attack AND defense, scaled by coherence 0..1
MOMENTUM_MAX    100.0   // cav; attack AND defense
MOMENTUM_DECAY  0.25    // fraction of max lost per blow the man lands
VULNERABLE_DEF  75.0    // broken / routing / running
ANTI_CAV        kind-keyed: rooks' cohesion bonus DOUBLES vs kind==cav
```

### Pressure (plan 03 §4, D47/D49/D53)

```
PRESS_GAIN      1.0     // per landed attack against the cohort
PRESS_VENT      1.0     // per landed attack the cohort strikes
PRESS_BOIL      1.0/s   // only while out of contact
PRESS_GAIN_MAX  3.0/s   // the token bucket (D47)
MOM_UNCAPPED    true    // momentum hits bypass the bucket (D53)
PRESS_BASE      100.0   // regular; conscript 50 later
PRESS_PER_VET   50.0    // +50/vet tier, max 250
CAP_COLLAPSE    1.0     // cap −1 per dead man (D49, linear)
CAP_FLOOR       10.0
NOMINAL_STD     80      // the muster standard (D49)
MERGE_CEILING   120     // over this, the merge auto-splits (§10, game-side)
```

### Fatigue (plan 03 §5, D51)

```
ATTACK_INTERVAL 1.0 s   // every kind; divided by the man's speed mult
MELEE_FATIGUE   2.0
SHOT_FATIGUE    10.0
CHARGE_FATIGUE  10.0    // per momentum blow
FATIGUE_BASE    100.0   // regular; conscript 50 later
FATIGUE_PER_VET 50.0    // +50/vet tier, max 250
REST_RATE       3.0/s   // only while the WHOLE cohort is out of contact
SPEED_MIN       0.5     // attack + move speed 100%→50% linear in f/C
SWAP_LOW        0.3     // maniple swap thresholds — swept later (§13)
SWAP_HIGH       0.9
```

### Ranged (plan 03 §8, D50)

```
BISHOP_RELOAD   20.0 s  // nominal; ÷ the speed multiplier when spent
BULLET_K        0.25    // flat, whatever the ray touches
VOLLEY_PRESS    15.0    // the volley's pressure cap (the D47 cap on volleys)
CONE_NOISE      4.0 deg // the ray's angular noise (the cone sim's flat middle)
```

Ranges ride the roster (light 250 / heavy 185, carried from the port).
The volley spreads as wide as the battery (derived, not a constant);
ally risk is always other units — the battery's own ranks never block
their own volley; high ground clears friendly screens.

### Charge (plan 03 §9, D53)

```
CHARGE_RUNUP    260.0 px  // full momentum = min(1, gap × terrain_speed / 260)
CHARGE_GALLOP   1.35      // × walk (the port's CHARGE_SPEED, carried)
```

Charge cost is `CHARGE_FATIGUE` above (ten passes per battery). Terrain
shortens the run-up through the existing TERRAIN speed mults (plains
1.0 / hill 0.85 / forest 0.6). Confined cav (a short gap) gets weak
passes — no room to cycle, no charge.

### Retirements (in the slice that kills the last reader)

`ROUTE_AT / WAVER_AT / RALLY_AT` (the old morale thresholds), the
`INSPIRE_*` block, `MAX_ACC / MIN_ACC`, `STAMINA_PER_PX` (v2 drains on
attacks only), `CHARGE_RANGE 170` (→ `CHARGE_RUNUP 260`),
`CHARGE_IMPACT / CHARGE_MASS / CHARGE_BLEED / CHARGE_KNOCK` as the v2
charge replaces their readers. `BRACE_CHARGE` stays (contacts read it
for charging bodies).

## 2 — The roster migration (10 → 12 types, `tables.rs`)

Movement stats (speed/spacing/body_r/weight/range) carry verbatim where
a prototype ancestor exists. Attack/defense are the v2 ladder. Dead
fields (`hp / dmg / interval / acc / morale_base`) are DELETED per the
comment law — their readers die in slice 0. `COH_BANDS` SURVIVES: it is
the HUD's cohesion display vocabulary (the bridge's
`formation_coh_label` iterates it) — a view concern, not combat.

| key | name | atk | def | kind | anti-cav | speed | spacing | body_r | weight | range |
|:---|:---|---:|---:|:---|:---|---:|---:|---:|---:|---:|
| pawnL | Pawns (light) | 50 | 50 | foot | – | 34 | 14 | 5.460 | 1.00 | 26 |
| pawnH | Pawns (heavy) | 100 | 100 | foot | – | 31 | 14 | 5.460 | 1.15 | 26 |
| bishopL | Bishops (light) | 50 | 50 | bishop | – | 34 | 17 | 6.720 | 0.60 | 250 |
| bishopH | Bishops (heavy) | 100 | 100 | bishop | – | 30 | 17 | 6.720 | 0.80 | 185 |
| knightL | Knights (light) | 100 | 75 | cav | – | 82 | 20 | 7.980 | 1.00 | 34 |
| knightH | Knights (heavy) | 150 | 150 | cav | – | 88 | 22 | 8.820 | 1.50 | 36 |
| rookL | Rooks (light) | 150 | 125 | foot | yes | 30 | 15 | 5.880 | 1.30 | 30 |
| rookH | Rooks (heavy) | 200 | 200 | foot | yes | 27 | 15 | 5.880 | 1.60 | 30 |
| kingL | King (light) | 100 | 75 | foot | – | 24 | 16 | 6.300 | 1.20 | 28 |
| kingH | King (heavy) | 150 | 150 | foot | – | 22 | 16 | 6.300 | 1.35 | 28 |
| queenL | Queen (light) | 150 | 125 | cav | – | 84 | 21 | 8.400 | 1.50 | 34 |
| queenH | Queen (heavy) | 200 | 175 | cav | – | 88 | 21 | 8.400 | 1.65 | 34 |

New-type movement stats are PROPOSED (ruled on slice-0 review): kingH
follows the foot-heavy pattern (−8% pace, +weight); queenH follows the
cav-heavy pattern (the heavy knight is the faster heavy: 88). Glyphs:
♔/♚ kings, ♕/♛ queens. The unit atlas re-bakes to 12 cells
(`godot/tests/bake_atlas.gd`).

The `chess_sides` muster keeps 16 cohorts a side with the wings'
light↔heavy point symmetry, and BOTH sides field **kingH** ("The King",
e-file) and **queenL** ("The Queen", d-file) per pin 2.

---

## 3 — The pipeline (the combat slots, `battle.rs frame_gate`)

The certified frame order is law (§6.1 bugs-if-broken). Combat fills
the slots the port left commented:

```
ai_phase                                   // exists (D45)
1. anchors (slot targets — the styles hook) // exists
1b. RESOLVER (slice 2): engaged formations' slot targets are OVERWRITTEN
    by the melee resolver — pin-the-swingers writes slot targets only;
    it reads LAST tick's contact bookkeeping (one-tick latency, standard)
2. grid rebuild                            // exists
3. movement (+ the charge trigger, slice 6 wires it)
3b. grid + contacts
4. COMBAT (slices 1/5/6): engagement refresh → melee attack rolls (the
   1/s cadence, nearest enemy in reach) → charge pass blows (momentum,
   uncapped) → ranged volleys → deaths cleanup
   tail: fatigue restore (out-of-contact men, REST_RATE)
7. formation systems: cohesion + update_morale — pressure clocks refresh
   lazily on hits (sim-style); break checks fire at the exceeding hit
   (immediate); the meter's boil runs here per formation
8. prune empty formations + victory        // slice 4 gives it teeth
```

**The rng:** combat rolls draw from `core.rng` (the battle's own
Mulberry32, seeded by the scenario) — courses never fight, so courses
draw nothing and every existing witness stays byte-identical (§5). The
AI keeps its salted stream (D45). Single-threaded schedule ⇒ same seed,
same battle.

## 4 — The slice map (in order — each lands green and committed)

### Slice 0 — the table + this doc + the issues

- `config.rs`: the §1 block verbatim. `tables.rs`: the §2 roster, the
  muster (kingH/queenL), `UnitType` gains `attack / defense / anti_cav`
  and keeps `melee / ranged / cavalry / general` as the kind read;
  `hp / dmg / interval / acc / morale_base` deleted; `COH_BANDS /
  coh_mul` deleted. The atlas re-bakes (12 glyphs).
- Gate: `sim-data` unit tests updated to the v2 surface; the whole
  existing suite green (movement stats untouched ⇒ courses, trials,
  benches, smokes all byte-identical).
- Done-when: the table compiles, the suite is green, this doc is
  committed, the slice issues are filed under #45.

### Slice 1 — the resolution core (`combat.rs`, new)

- The equation: `eff_attack / eff_defense` (cohesion ×coherence, the
  doubled anti-cav kind rule, momentum with per-blow decay, vulnerable
  −75), `p_hit / p_kill`. The blow: roll hit on the flat 3% for the
  kill; pressure ±1 per landed attack (gain capped 3/s via the token
  bucket, momentum hits uncapped; vent uncapped); fatigue −cost on the
  attacker.
- Formation state: `pressure`, `pressure_clock`, `pressure_budget`,
  `nominal` (set at muster; the standard 80), `coherence` (the men's
  mean `coh` / 100 — D43's read feeds the bonus). Per-man: `fatigue`
  (repurposes the `stamina` field — one field, one concept), capacity
  by vet, the speed mult = 1 − 0.5 × (1 − f/C) reading into both the
  attack cadence and the move speed.
- The attack phase (pipeline §3-4): engagement refresh → per man with a
  living enemy within melee reach and `cd` ready: roll one blow at the
  nearest enemy man (grid query, battle-order tie-break). Kills set
  `dead` (hp never chips). Break: the exceeding hit flips
  `MoraleState::Routing` immediately + `vulnerable`.
- Gate (`combat_gate.rs` leg 1): the equation unit tests (exact
  p_hit/p_kill values at ladder margins); a duel witness — two 40-man
  pawn cohorts ordered onto each other fight to a break inside the
  measured band (90–240 s), kill trickle not annihilation, two runs
  hash-equal; courses stay byte-identical.

### Slice 2 — engagement + the melee resolver (`resolver.rs`, new)

- Per-man contact flags (8-adjacent, from the grid), melee clusters =
  contact components, refresh each tick in phase 4's head.
- The resolver (pipeline §3-1b, foot only — cav never members): for
  each engaged formation, **pin-the-swingers** — men whose `cd` recently
  fired (the active flag) keep their slot target where they stand; idle
  men flow to contact slots: face-to-face against the enemy line, the
  wider side's extras wrap toward the flank, the rest bench behind.
  Hysteresis (the 1.2 s persistence precedent) stops flicker. Move-order
  aware: a passing unit is handled while its men swing, released when
  its active flags decay. Cohesion occlusion: neighbors blocked by other
  friendlies don't count in D43's law (the overlap punisher).
- The attack order's pursuit: `attack_target` chases the target's live
  anchor until contact (the anchor's `nearest_enemy_formation` read
  feeds it) — closes #43 (units refusing to close).
- Gate (leg 2): two cohorts ordered onto each other form a battle line —
  engaged counts ≈ frontage, no man inside the enemy block, the wider
  side wraps, both sides keep their lines; #43's repro (an attack order
  against a standing block ends in contact, not a standoff);
  determinism.

### Slice 3 — fatigue practice (inside `combat.rs`)

- The restoration ban: rest only while NO man of the cohort is in
  contact; then 3/s to capacity. The speed curve verified on both the
  cadence and the move. The maniple swap: a pure swap — the front's most
  spent man below SWAP_LOW trades places with the freshest bench man
  above SWAP_HIGH; the bench NEVER restores in contact.
- Gate (leg 3): the 69 s grind (a no-bench cohort's pool empties at
  cost 2 inside the measured window); rotation keeps the 4-rank front's
  mean fatigue above the no-bench's through 200 s; ambush (fresh beats
  spent decisively); determinism.

### Slice 4 — the rout and the return

- Break behavior: at the cap the cohort flips Routing — vulnerable
  (−75 D, reads in eff_defense), flees (the anchor takes a flee goal:
  away from the nearest enemy, toward a clear field edge — the port's
  routing exit machinery carries), **fights in place if trapped (no
  clear flee path) or its king is in contact with the same enemy**.
  Off the field edge: the cohort is OUT (not dead) and **returns after
  1:00** from the edge nearest the living own king, re-mustering and
  marching back. Phase 8's prune gains the victory check (one army's
  live cohorts at zero → the battle is over).
- Gate (leg 4): a beaten cohort breaks (Routing state), leaves the
  field, returns ~1:00 later ± a tick from the king-side edge; the
  trapped-hold fires; determinism. THE SPEC'S UNMEASURED PIECE —
  implement to spec, judge on the demo (plan 03 §13).

### Slice 5 — bishop fire (`ranged.rs`, new)

- The volley clock per bishop: reload 20 s ÷ the man's speed mult; a
  loaded front-rank man fires when his clock is up. The battery fires by
  **rank rotation**: the front rank discharges (the opening all-ranks
  volley is emergent), those men cycle to the back.
- The ray: one per firing barrel, aimed at the target block's centroid +
  `CONE_NOISE` of angular noise; the volley's rays **spread across the
  battery's own width**. Walk the ray to first contact: an enemy man's
  body circle → hit (K = 25% flat kill + pressure, capped VOLLEY_PRESS
  per volley per target), a FRIENDLY man of another cohort → ally risk
  (K applies — friendly fire is real), own battery ranks never block,
  else ground/sky miss at max range. High ground: rays from a hilltop
  pass OVER level-ground screens (the 8f ruling).
- Pressure: a volley presses the struck cohort up to VOLLEY_PRESS (the
  gain cap governs the volley as one event).
- Gate (leg 5): unscreened volley fractions in the cone sim's bands
  (P(enemy) ~50–58% at the demo geometry), a level screen eats ~42%,
  high ground clears it, a battery breaks a 40-man block near volley 11,
  ally kills occur when screened; determinism.

### Slice 6 — cavalry (`charge.rs`, new)

- The trigger: the attack order IS the charge — gallop (×1.35 walk)
  THROUGH the target's block; in-transit contact blows at momentum
  (one blow per rider per pass — the sub-second contact window and the
  1/s cadence make it geometric), cost 10 fatigue, **momentum hits
  bypass the gain cap** (D53), −25% momentum per blow.
- The auto-cycle: exit past the block to a clear area (the overshoot),
  wheel, take the run-up (momentum = min(1, gap × terrain / 260)), go
  again — until the target breaks; then **pursuit**: run down routing
  men individually at the vulnerable rate. Never resolver members, no
  maniple swap. Standing cav swings normally (the control case).
- Contacts: charging riders keep pass-through rights (the port's
  BRACE_CHARGE weight handles the shove; riders are never pinned).
- Gate (leg 6): heavy knights vs lights break them in the measured band
  (~55 s, kills ≈ 30 across the battery); vs heavy pawns no break in ten
  passes; the coherent pike wall annihilates the riders; a broken rook
  bleeds; terrain shortens momentum (hill/forest pass momentum below
  full); standing cav dies; determinism.

### Slice 7 — merges & nominal

- The existing merge (D21) gains v2 semantics: the merged cohort's
  `nominal` = the 80 standard (survivors re-muster), over-strength caps
  the meter at 100; the **120 ceiling**: a merge producing > 120 men
  auto-splits into equal under-ceiling units (like-units kept together).
  The split keeps its existing behavior (the parent lattice reopens).
- Gate (leg 7): two 16-man remnants merge → 32 men, nominal 80, pressure
  cap 52 (collapsed); a 121-man merge splits; determinism.

### Slice 8 — the AI amendments + the demo builder (`ai.rs`)

- V2's opening: pawns take **attack orders** on their mirrors (not
  move-to-position); the reserves line up behind as now. The reserve
  decision gates on pin 3: **no reserve attacks until half the side's
  pawn cohorts have any man in contact**. The order-shape witness
  re-pins (slice 1 changed what a battle IS — the old witness dies with
  its battle).
- `build_demo()`: the wide field (scenario 5), **blue armed with V2,
  red's brain None**, red receives no opening orders (the armies stand
  in deployment; the player commands red from tick 0).
- Gate: amended battles_gate legs (the new witness, the gate's trigger
  tested — no reserve orders while the pawns stand apart).

### Slice 9 — the bridge + the demo scene

- Bridge reads: `formation_pressure` (real, 0..cap), `formation_state`
  (real), per-man `fatigue` (the spent tint), the combat events for
  visuals (strike flashes ride `flash_t`; volley/charge events as a
  per-tick read), `formation_nominal`/cap for the card bars.
- `combat_demo.tscn` + `combat_demo.gd`: a self-contained sibling of
  the 3D scene — terrain/water/members/symbols/labels/camera/HUD/
  input/selection/preview visuals REUSED, **no TopBar pickers, no
  readout, no style dial, no order_labels** (the D34 drill-command
  labels are what "no orders on top" drops). Death handling: the
  MultiMesh hides dead indices (instance pool ≥ the last live count).
  HUD as the player sees it: strength line (blue's AI tag on), the
  player-side cards with PRESSURE (vs the collapsing cap) and COHESION
  bars and the state line.
- `smoke_combat.gd` + the check.sh leg: load the demo, step ~90 s,
  assert kills occurred, pressure climbed, a break happened, print the
  position-hash witness; the plain headless boot runs the demo scene.
- Gate: the smoke green; the full `./tools/check.sh` green.

### Slice 10 — the close-out

- The full gate; the demo played by the user; deviations judged and
  amended (this doc + the decision ledger); `D54` banked (the
  implementation rulings); dev_log entry; the PR (the first and only
  one — pin 4).

---

## 5 — The neutrality contract (binding on every slice)

1. Courses, trials, and benches never fight: no enemies in reach ⇒ no
   attack rolls ⇒ `core.rng` draws nothing at tick time ⇒ every pinned
   hash (H_ORDER / H_PLACE / H_MERGE / H_SPLIT / the smoke witnesses)
   stays byte-identical untouched.
2. New Member/Formation fields are ADDITIVE — iteration order and
   positions don't change; archetype law holds (bool fields, never
   marker components).
3. Determinism: combat draws ride the single-threaded schedule; the AI
   stream stays salted; same seed, same battle — certified per slice by
   the two-run hash legs.
4. Boundary law: combat lives in `sim-core`; the bridge only reads
   snapshots and carries orders.

---

## 6 — The demo board spec (the combat demo scene)

- **Board**: the wide field (scenario "5" — 110×110, seed 31415926,
  16+16 cohorts × 80 men, 2,560 soldiers, OPEN terrain per D44). Red
  musters west, blue east; kings face kings on the e-file.
- **Red (player)**: full command from tick 0 — select (click/box),
  move (R-click, multi-select spread), attack (R-click an enemy — the
  D42 red arrow), halt (Backspace), front-line placement (R-drag),
  merge (G), split (alt-drag). No brain, no scripted orders.
- **Blue (AI, V2)**: pawns attack their mirrors (attack orders — the
  chase lives), reserves form the line, then random reserve attacks at
  5–15 s once **half the pawn cohorts are in contact** (pin 3). Salted
  stream, seeded, deterministic.
- **The UI**: the cards (player side only, D40) — name, sprite, men,
  state line (STEADY/WAVERING/ROUTING), PRESSURE bar against the
  collapsing cap, COHESION bar; the strength line with blue's AI tag;
  the flash line for order feedback. No debug chrome.
- **The visuals combat adds**: kill flashes (`flash_t`), strike marks
  (D42, exists), spent men tinting darker (fatigue), routing cohorts
  reading red, volleys as brief tracer marks (a later polish pass if
  the demo reads unclear without them).

---

## 7 — The gate ledger (`combat_gate.rs`, built across slices)

| Leg | Slice | Asserts |
|---:|---:|:---|
| 1 | 1 | equation values; the duel witness band; two-run hash |
| 2 | 2 | the battle line forms; the wrap; #43's repro closes |
| 3 | 3 | the 69 s window; rotation keeps the front fresh; ambush |
| 4 | 4 | break→flee→return ~1:00; the trapped hold; the king hold |
| 5 | 5 | the volley fractions; the screen eats 42%; high ground clears; volley-11 break |
| 6 | 6 | the shock bands; the pike wall; terrain shortening; standing-cav control |
| 7 | 7 | the merge witness (cap 52); the 121 split |
| 8 | 8 | the amended V2 witness; the engagement gate |
| — | 9 | `smoke_combat.gd`: kills, pressure, a break, the hash witness |

Every slice ALSO runs: the untouched existing suite (courses, trials,
orders, smokes) — byte-identical per §5 — and `./tools/check.sh`.

---

## 8 — The tracker map

- Epic #45 (combat system v2) carries one child issue per slice
  (imperative + outcome titles), filed at slice 0.
- #43 (units refuse to walk into enemy formations) closes with slice 2.
- #35 (the random battle AI) gets the V2 amendment noted at slice 8;
  #34/#36 close at slice 8's green (their scopes are done by then).
- #37 (V3, the tactical AI) stays deferred behind the slices.






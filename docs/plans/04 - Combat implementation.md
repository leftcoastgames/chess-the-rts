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
**The gate cadence (ruled 2026-12-29, D55):** every slice is mid dev
work — it lands on its QUICK DEV GATE (fmt, the comment law + map,
clippy −D warnings, sim-data, the slice's own combat_gate legs, the
fast order/layout suites), never the full check; the ONE full ~3 h
run certifies the finished build at the close-out (slice 11) before
the PR. The accepted risk: the neutrality witnesses (courses/trials
byte-identity, the smokes' pins, battles/contested) stay uncertified
per slice — a break found at slice 11 bisects across small commits.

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
`CHARGE_IMPACT / CHARGE_BLEED / CHARGE_KNOCK` (their readers died with
the old combat; the v2 charge replaces them — slice 6 deleted them).
`CHARGE_MASS` STAYS (the contacts pass reads the charging rider's mass).
`BRACE_CHARGE` stays (contacts read it for charging bodies).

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

### Slice 1 — the resolution core (`combat.rs`, new) — LANDED (see §4a)

- The equation: `eff_attack / eff_defense` (cohesion ×coherence, the
  doubled anti-cav kind rule, momentum with per-blow decay, vulnerable
  −75), `p_hit / p_kill`. The blow: roll hit, then the flat 3% kill;
  pressure ±1 per landed attack (gain capped 3/s via the token bucket,
  momentum hits uncapped; vent uncapped); fatigue −cost on the attacker.
- Formation state: `pressure`, `press_clock`, `press_budget`, `nominal`
  (= the muster's men; merges re-muster in slice 7), `contact` (any man
  engaged this tick). Per-man: `fatigue` (the `stamina` field
  repurposed, 0..`fatigue_cap`), `fatigue_cap` (100 + 50×vet, grows on
  vet gain — vet = min(3, kills>>1), the port's own rule), `blows`,
  `in_contact`, and `cd` now carries the attack cadence. The bridge's
  `formation_pressure` reads pressure ÷ the collapsing cap;
  `formation_morale` died (no reader).
- The attack phase (pipeline §3-4): engagement refresh → per man with a
  living enemy within melee reach (`range`, grid query, battle-index
  tie-break) → roll if `cd` ready. Kills set `dead` (hp never chips).
  Break: the hit that crosses the collapsing cap flips
  `MoraleState::Routing` immediately.
- Gate (`combat_gate.rs` leg 1): the equation unit tests (exact
  p_hit/p_kill values at ladder margins); a duel witness — two 40-man
  pawn cohorts ordered onto each other fight to a break inside the
  measured band (60–300 s), kill trickle not annihilation, two runs
  hash-equal; courses stay byte-identical.

### §4a — slice 1's landed realities (amendments to the plan above)

1. **Momentum gates on `charging`** — a standing cavalryman is base
   stats; `momentum_bonus` reads only while the charge state is live
   (slice 6 raises it). The eff reads take the man, not loose fields.
2. **The formation cap reads vet 0** (regulars) — per-man vet raises
   FATIGUE caps only. The demo musters regulars; a per-vet formation
   cap returns when veterancy musters (a later slice).
3. **The interim Routing behavior**: the flip drops the cohort's orders
   and the port's routing exit carries the men off-field (320 px along
   the rout vector, `fled` at the edge — gone until slice 4's return
   loop lands).
4. **The kill/break interplay**: the kill that crosses the collapsed
   cap breaks the victim cohort in the same tick (alive counted with
   the fresh corpse still in the member list — saturating_sub).
5. **Reach is the roster's `range`** (26–36 px) — the resolver (slice
   2) tightens the geometry to arm's-length lines.
6. **The mirror truth — RULED (2026-12-27, option 4)**: symmetric fights
   do NOT rout early — each side's vent cancels the capped 3/s gain, so
   both meters stay near-flat and the grind runs long.  The engine's
   frontage-limited kill clock also beats the meter in UNEVEN fights (the
   sim's 48 s all-attack break does not reproduce at real frontage — the
   loser's ranks thin faster than the meter climbs).  **The owner accepts
   the grind**: the gate gates the early-stability law (an even fight
   holds — no rout in the first 80 s, meters under half the falling cap
   at the 40 s mark, the kill trickle runs) and the ladder's 2:1
   out-kill.  The rout feel is REVISITED AT SLICE 4 when the flee/return
   loop lands (options then: the casualty cliff, a lower vent, or
   kill-coupled pressure — filed with the slice-4 work).  Note the drift
   asymmetry: late in a grind the losing side's meter DOES climb (its
   thinned ranks vent under 3/s) and it breaks at the collapsed cap —
   the meter working as designed.

### Slice 2 — engagement + the melee resolver (`resolver.rs`, new) — LANDED (see §4b)

- Per-man contact flags (8-adjacent, from the grid), the per-formation
  `contact` read (slice 1's), refresh each tick in phase 4's head.
- The resolver (pipeline §3-1b, foot only — cav never members): for
  engaged formations without a live move order, **pin-the-swingers** —
  men who swung within ACTIVE_WINDOW hold their ground (slot = current
  position); idles flow to the battle line: front rank at arm's length
  across the enemy's flank span, files past the span **wrap the
  flanks** when this cohort is wider, the rest **bench** behind at
  1.5× pitch.  Slot indices never reassign — only positions rewrite.
  Hysteresis = the pin window itself.  Move-order aware: passing units
  are skipped.  Cohesion occlusion: the midpoint test in
  update_cohesion (a neighbor screened by another friendly doesn't
  count).
- The pursuit (update_anchor): a live attack order tracks its target's
  anchor every 15 ticks until contact; on contact the body parks (the
  resolver holds the line); a move order clears the attack target
  (already true in order_move_inner).  **Closes #43** (units refusing
  to close).
- Gate (leg 2): the line forms (engaged ≥ 8 per side, no
  interpenetration, contact inside 20 s of the order); the wider side
  wraps (wide engaged > narrow engaged); two runs hash-equal;
  neutrality.

### §4b — slice 2's landed realities

1. **The cut-1 simplifications held**: one enemy per formation (gangs
   form independent lines), passing units skip the resolver, no merged
   ally battle line yet (multiple allies on one enemy line up
   independently — the contacts keep their bodies apart; the merged
   line is a later refinement when the demo shows it mattering).
2. **The arm's-length stand-off**: line positions target one spacing
   short of the enemy's face; the contact pass settles the last
   pixels.  If the gate shows jitter, the fix is a stand-off constant
   — noted, not needed at first landing.
3. **Churn control**: slot indices are frozen at muster (the resolver
   never reassigns), so the line's only motion is positional — the
   arrive law paces the men and the HURRY jog covers real stragglers.

### Slice 3 — fatigue practice (inside `combat.rs`) — LANDED (see §4c)

- The restoration ban: rest only while NO man of the cohort is in
  contact; then 3/s to capacity. The speed curve verified on both the
  cadence and the move. The maniple swap: a pure swap — the front's most
  spent man below SWAP_LOW trades places with the freshest bench man
  above SWAP_HIGH; the bench NEVER restores in contact.
- Gate (leg 3): the 69 s grind (a no-bench cohort's pool empties at
  cost 2 inside the measured window); rotation keeps the 4-rank front's
  mean fatigue above the no-bench's through 200 s; ambush (fresh beats
  spent decisively); determinism.

### §4c — the testing ruling + slice 3's landed realities

**The testing ruling (owner, option 4, 2026-12-27):** gates test
MECHANISM ISOLATION ONLY — no projection-vs-result sweating, no
feel bands (the mirror ≥ 20-dead, the ≥ 15-engaged line, the 2:1
ladder all die). The mirror truth stands ruled: the engine's
frontage-limited melee grinds long and flat (kill clock ≫ meter), and
rout feel is judged at slice 4 with the flee/return loop in hand.
A **Python-mirroring comparison suite** becomes its own pass AFTER
slice 9 (the new slice 10) — that is where projection-vs-result
asserts live if they live anywhere.

**Landed realities (slice 3):**
- The swap is a pass-level rule in `combat_phase` (one swap per
  formation per tick, Steady formations in contact only): the worst
  front man below SWAP_LOW trades `slot` with the best bench man above
  SWAP_HIGH — the resolver's slot geometry is untouched; the men just
  trade who holds each slot (the one deliberate unpin, working as
  designed).
- Bench geometry (measured, feeds slice 8): an all-engaged formation
  has NO bench — the wrap converts rear men into combatants on the
  flanks, so the swap only breathes in deep/wide-asymmetric shapes
  (column vs line). The AI slice owns the engagement management that
  keeps benches alive.
- The swap carries a per-formation cooldown (`SWAP_COOLDOWN` 3 s,
  `Formation.swap_cd`): without it the traded pair re-qualifies every
  tick — the spent man still stands in reach (in contact until he walks
  clear), the fresh man still reads as bench (out of contact until he
  arrives) — so the two flicker their slots forever and neither walks.
  The natural window lesson: in a live battle the wrap eats the bench in
  30–50 s while the SWAP_LOW crossing needs ~70 s of duty-cycled melee,
  so the gate forces the precondition (one front man set to 20) and
  asserts the mechanism: the spent man vacates the front slot, a fresh
  man holds it, and he joins the front inside 20 s.
- Gate leg 3 rebuilt as `fatigue_practice_and_the_swap`: the front mean
  falls in contact (the ban), a spent man crosses SWAP_LOW (the drain,
  now measured through the duty cycle: pin-the-swingers' 1.5 s on / 1.5 s
  off halves the per-man drain to ~1 fatigue/s, so the deep half needs
  ~70 s of even melee), the swap's mechanism asserted structurally (see
  below), and a disengaged cohort restores to ~cap in 30 s (REST_RATE).
  The 69 s window / rotation / ambush bands retired to slice 10's
  comparison suite.
- Gate legs 1–2 restructured per the ruling: leg 1 = the equation +
  determinism + the momentum purse; leg 2 = contact inside 50 s, no
  interpenetration, mutual contact, resolver slot geometry (every
  ACTIVE man's slot == position ± 2px; idle slots hug the enemy anchor
  within bound + 40px), the wide side engages more men than the narrow
  (the wrap's observable). `the_ladder_grinds` and
  `the_mirror_holds_its_meters` deleted (their laws → slice 10).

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

### §4d — slice 4 — the rout and the return — LANDED (the amendments below)

**The flee chooser** (`combat.rs`, called from `break_cohort`): the
nearest living enemy cohort's centroid gives the away vector; sample
the 8 bearings around it; each bearing's ray is walked with the
field's `passable`/`clearance_at` in ~16 px steps up to 96 px; the
longest clear ray wins → `f.rout_x/rout_y` (normalized). No ray ≥
60 px → trapped → `f.rout_hold = true`. The army's king cohort (first
cohort whose men are `kingL`/`kingH`) in contact → the king hold →
the same flag. `f.rout_t` stamps the break.

**The hold**: `Routing && rout_hold` stands in `movement.rs`; the blow
loop swings for `Steady || (Routing && rout_hold)` (they fight in
place, vulnerable); 2 s out of contact releases the hold (the
direction recomputes; the rout resumes). No in-field recovery — the
only way out of Routing is the exit→return loop or death (ruled).

**The exit + the return**: the port's boundary exit marks men
`dead + fled` — kept. When every member is dead with ≥1 fled,
`f.fled_t` stamps once. At `fled_t + 60`: resurrect the fled men only
(the killed stay dead — casualties permanent), re-muster on the
cohort's kept slot lattice at the field-edge point nearest the living
own king (the king cohort's anchor → the nearest boundary point,
inset 40 px; the king cohort dead → the army centroid fallback),
facing inward; `state = Steady`, `pressure = 0`, `fatigue = cap`,
`dest = the king's anchor` (ruled: rally on the king; slice 8
re-orders).

**The general collapse (ruled 2026-12-27, replaces the zero-cohort
victory as the primary loss rule)**: each tick's phase 8 — if an
army's king is DEAD (the king cohort removed or all its men killed;
fled does not count — he returns) AND its on-field living strength is
≤ 75% of the enemy's (living men on the field only; fled/killed
excluded), that army is defeated: `army.defeated = true` and every
live formation of the army breaks — forced Routing with the flee
direction computed, holds overridden. Zero-live-cohorts still ends
the battle (an annihilated army trivially satisfies the collapse:
its king is dead and its strength is 0%).

**Phase 8 real**: the prune (all members killed, none fled →
`removed` + the roster splice; awaiting-return cohorts are never
pruned) runs before the collapse check. The bridge reads
`army.defeated` in slice 9.

**The gate (leg 4, isolation)**: 4a the forced-pressure break (the
new `Battle::set_pressure` headless hook, the `mem_mut` precedent) →
Routing + the flee direction points away (dot > 0); 4b exit → +60 →
the return state (the king-side edge lattice, the fled alive, the
killed dead, meter 0, fatigue cap, dest = the king); 4c the king
hold (the king ordered into contact, then the break → the cohort
holds and still swings); 4d the trapped branch as an in-crate unit
test of the chooser over a synthetic `Field` (rock ring, tile id 3,
`terrain::build_clearance` rebuilt) → hold; 4e the prune + the
collapse (a 1-man cohort dies → pruned; its army defeated when the
king reads dead and the strength ratio holds); 4f the whole arc
deterministic (hashed twice). The rout-feel options (the casualty
cliff, the lower vent, the kill-coupled pressure) stay a DEMO
judgment at the slice's end — not a gate leg.

**Landed realities (slice 4, the amendments to the sketch above):**
- **The gain-crossing break was missing**: slice 1 only broke on the
  kill-crossing (the kill collapses the cap under the meter) — a
  cohort that maxed its meter between kills never broke. The break
  now fires on the gain crossing too (the docstring's own law: the
  gain door, the kill-crossing feed).
- **The meter clamp read the uncollapsed cap**: `melee_blow`'s gain
  clamp counted `members.len()` — corpses included — so the D49
  collapse never fed the clamp. It counts living men now.
- **`king_is_dead` must see pruned cohorts**: the prune removes an
  annihilated king cohort before the collapse reads it — the check
  scans every formation (removed included) and reads a removed king
  cohort as dead.
- **The chooser's ties**: on open ground all 8 rays read the cap —
  the first (directly-away) bearing wins, so the flee is deterministic
  and points at the enemy's mirror bearing.
- **A fled king is not a dead king** (D54): the collapse legs pin the
  death with the `mem_mut` hook — a 1-man king cohort breaks out of a
  mob (the gain door at ~33 s) long before the mob's kill clock
  lands, so the legs pin the law with the death itself.
- **The collapse legs force the death through the hook**: the honest
  path — dead with fled None is exactly what a landed kill sets.

### Slice 5 — bishop fire (`ranged.rs`, new) — LANDED (the amendments below)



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

**Landed realities (slice 5, the amendments to the sketch above):**
- **MELEE_REACH was the hidden trap**: ranged units' `range` doubled as
  their melee-reach in the engagement query — a bishop "engaged"
  enemies at 250 px and never volleyed (contact silences the battery).
  Ranged units now engage at `MELEE_REACH` 26 (body contact).
- **The stand-off pursuit**: a ranged attacker's order stops at
  0.8×range of the target and holds — the pursuit's melee law (march
  onto the target) is unchanged for every other unit.
- **The opening volley is TICK-staggered, not seconds**: the rotation
  makes the next loaded rank the front each tick, so the whole battery
  empties within ~a second of the first shot — and every ~20 s after
  (the rank's reload). The reload law is pinned by the KILL
  TIMESTAMPS: the volley events (kills grouped within 100 ticks) sit
  ≥ ~17 s apart.
- **The volley pressure reads as the D53 shape**: the touches press the
  struck cohort as ONE event capped VOLLEY_PRESS 15, bypassing the
  per-second bucket — routing 15 through the 3/s bucket would strangle
  the volley dead (the sim's measured volley-11 break needs the 15
  landing). The ledger counts living men for the cap, like the melee
  path.
- **The projection bands retired per the testing ruling**: P(enemy)
  50–58%, the 42% screen band, and the volley-11 break moved to slice
  10's comparison suite. Leg 5 gates the mechanisms: the ray hits what
  it touches (seeded kills + the pressure peak 1–15), the level screen
  eats rays (the screen's pressure rises), the high ground clears the
  screen (the battery on a located hill tile — the screen untouched,
  the block struck), the stand-off (nobody closes), the rotation, the
  reload silence, and the arc's two-run hash.

### Slice 6 — cavalry (`charge.rs`, new) — LANDED (the amendments below)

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

**Landed realities (slice 6, the amendments to the sketch above):**
- **The doctrine is a formation phase machine** (`ChargePhase` Hold /
  RunUp / Pass / Pursue — a Formation field, additive per §5), driven
  from the anchor's attack-order block: cav formations hand the order to
  `charge_doctrine` (phase 1) instead of the melee law.  Hold raises the
  charge (the clearest-ray standoff walk — the flee chooser's walk,
  re-aimed); RunUp's arrival zeroes the purse and the accrual (the fresh
  run-up) and launches the Pass at the overshoot (the target's centroid
  through the far side, bound + 120); Pass's landing cycles back to
  RunUp; Pursue tracks the fleeing block's projection (the anchor + the
  rout bearing × 320) — no fresh charges on a rout.  A clearest ray
  under FLEE_MIN_CLEAR means no charge at all (boxed in); a short ray is
  a weak pass (k < 1, the confined law).
- **The momentum fraction is per-man**: the bonus reads
  `momentum_bonus(blows) × k` with `k = charge_dist / CHARGE_RUNUP`
  capped 1 — the accrual rides the movement pass (the real step
  discounted by the ground's terrain mult), and contacts' existing
  `charge_dist/260` mass read IS the same fraction (the port anticipated
  the design).  One blow per rider per pass stays geometric (the 1/s
  cadence against the sub-second window).
- **The shock gate reads `charging`** — slice 1's flag fired for standing
  cav (it read the purse, not the state); fixed in this slice.  The
  pass's price: any swing while charging costs CHARGE_FATIGUE (the pass
  is the unit — hit or miss); the purse decays per LANDED blow.
- **The standoff is a fixed real 260 px gap** — no terrain compensation:
  the accrual's terrain discount is what shortens momentum (forest
  k ≈ 0.6 at the same gap); compensating the standoff would cancel the
  law.
- **The retirements**: `CHARGE_RANGE/IMPACT/BLEED/KNOCK` die readerless;
  `CHARGE_SPEED` becomes `CHARGE_GALLOP` (the value carries); the
  dormant port fields (`charge_spd/charge_dir_x/charge_dir_y/
  bleed_tick/knock_at`) die with their last reader (the trace hash reads
  poses only — the witnesses are untouched).  `CHARGE_MASS` stays
  (contacts' mass read is live — the retirement list above over-counted).
- **The gate (mechanism isolation)**: leg 6 is five legs — 6a the
  pass-through (the phase reads Pass, the anchor crosses the block's
  line, a single-tick pressure jump past PRESS_GAIN_MAX, kills ≥ 1);
  6b the pike wall (coherent rooks hold Steady, the riders bleed);
  6c the terrain-shortened run (the plains control reaches CHARGE_RUNUP;
  a forest-seeded map at the same geometry never does — the seed scanned
  deterministically); 6d the standing-cav control (Hold throughout, the
  accrual zero, the swings drain at the melee price); 6e the two-run
  hash.  Leg 1 gained the zero-run-up pin (charging at k = 0 is base).

### Slice 7 — merges & nominal — LANDED (the amendments below)

- The existing merge (D21) gains v2 semantics: the merged cohort's
  `nominal` = the 80 standard (survivors re-muster), over-strength caps
  the meter at 100; the **120 ceiling**: a merge producing > 120 men
  auto-splits into equal under-ceiling units (like-units kept together).
  The split keeps its existing behavior (the parent lattice reopens).
- Gate (leg 7): two 16-man remnants merge → 32 men, nominal 80, pressure
  cap 52 (collapsed); a 121-man merge splits; determinism.

**Landed realities (slice 7, the amendments to the sketch above):**
- **The re-muster is one write**: merge_inner sets the merged cohort's
  nominal = NOMINAL_STD (80); press_cap's math already reads the
  over-strength case (alive ≥ nominal → no collapse) — no code beyond
  the write.
- **The ceiling packs LIVING men only** — the corpses ride the primary
  cohort inert (the prune owns them); a join of 32 living + 128 dead
  packs 32.
- **The packer**: type groups largest-first (first-encounter order),
  whole when they fit a ceiling bin, a group past the ceiling pre-split
  evenly across the pieces it needs (130 → 65/65; 240 → 120/120); the
  first bin stays with the merged cohort, the rest detach through
  split_inner (the machinery wholesale — adopt_members gives every
  product the stats/lattice treatment), each re-mustered at the
  standard.
- **The split inheritance (the pin, ruled by recommendation)**: the
  detached cohort inherits the parent's nominal — the split divides a
  unit, the organizational strength follows; the cap-reset exploit (a
  split re-mustering both parts at their counts) dies with it.
- **Gate leg 7** (structural, seconds): the cap-52 witness (two
  nominal-80 remnants at 16 alive via the mem_mut hook → merge →
  nominal 80, 32 living, press_cap 52), the over-strength pin,
  the 121 → 61/60 auto-split, the 100-pawn/30-rook like-units packing,
  the split inheritance, the merge-arc two-run hash.

### Slice 8 — the AI amendments + the demo builder (`ai.rs`) — LANDED (the amendments below)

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

**Landed realities (slice 8, the amendments to the sketch above):**
- **The opening attack orders are mutual** — both sides' pawns assault
  their mirrors (`order_attack_inner`, 8 ↔ 24 pairs): the pursuit
  closes, the resolver forms the lines, and the mirrors fight (the
  demo's first real battle).
- **The measured geometry**: the pawn mirrors never touch inside 30 s on
  the wide field — the gate holds the whole 900-tick window, so the
  order-shape witness re-pinned to `[]` (the hold; the old 357/641 head
  was the ungated brain firing immediately) and the gate-open proof
  moved to a synthetic leg: half the blue pawn cohorts forced in contact
  (the formation-flag write, the mem_mut precedent) at the brain's first
  decision tick — the brain draws **the seed's own first decision
  verbatim, (357, 19, 13)**: the gate modulates when, never what (the
  blocked decisions draw nothing — the salted stream stays clean).
- **`build_demo()`**: blue's opening only (the pawns 24..32 attack their
  mirrors 8..16; the reserves 16..24 place behind the pawn front at
  +260 facing PI); red stands order-free; `core.ai = [None, armed]`.
- **The legacy asserts died with the ungated behavior**: issued ≥ 1 by
  tick 900 (the determinism leg keeps the hash + the order-count
  equality) and blue-orders ≥ 1 in the interruption leg (the brain
  still driving is the law's proof).
- **The cadence note**: battles_gate's wide-field legs are this slice's
  own quick gate (~31 min — the 2,560-man 900-tick runs dominate); the
  full fleet sweep still waits for slice 11 per D55.

### Slice 9 — the bridge + the demo scene — LANDED (the amendments below)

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

**Landed realities (slice 9, the amendments to the sketch above):**
- **Most of the bridge was already real**: `formation_pressure` reads
  the meter normalized against the collapsing cap (slice 1's real
  read), `formation_state`/`formation_cohesion`/`formation_men`/
  `formation_alive` were live — the HUD's cards needed NO new wiring.
  Slice 9 added: `member_fatigue` (the spent fraction, parallel to the
  positions), `member_flash` (the flash_t strike marks), and the
  `COMBAT-DEMO` arm in `load_battle` (routes to `build_demo`).
- **The death handling was free**: the bridge's member reads DROP the
  dead — the scene's handling is the instance-count shrink
  (`mm.instance_count = pts.size()`, the pool follows the live size).
- **The scene**: `combat_demo.gd` is battle_3d's sibling minus the
  chrome — the TopBar hides at wire time, no order_labels, no readout,
  no course/style machinery; the v2 deltas are the death shrink, the
  spent tint (fatigue lerps the man toward the dirt), the strike flash
  (flash_t lerps toward white), and the strength line's AI tag reading
  BLUE (`ai_active(1)` — red is the player).
- **PIN A held**: the smoke asserts kills + the pressure climb + the
  cards — the "a break happened" assert dropped (the demo's fights are
  mirror grinds: §4a's near-flat meters never break in an honest
  window; the rout visuals get judged at the slice-11 demo play).
- **PIN B held**: the main scene stays `battle_3d` (the PARADE_T30
  boot-hash witness survives); the demo runs via its explicit smoke.
- **PIN C measured**: contact lands at tick 1438 (the smoke plays red's
  opening — the player's natural first order: red's pawns attack their
  mirrors, both lines march, contact at half the deployment gap); the
  window pins at 1800 (contact + 12 s of grind: 128 kills landed). The
  pressure floor sits at 0.005 — the mirror fights hold NEAR-FLAT
  meters (0.008–0.03 read; the vent cancels the gain, §4a).
- **The two-flavor trap fired live**: the standalone smoke loaded the
  symlink's release .so while the new reads lived in the fresh debug
  build — the smoke's standalone rule: build release first (the flavor
  the symlink names), exactly what check.sh's flavor-matching build
  does. And the new resources import before they bind: the standalone
  runs need `--import` first (check.sh's import pass precedes the
  smokes).
- **The gate**: `smoke_combat.gd` green (contact 1438, 128 kills, 16
  cards, the hash witness `e1903a87b46482be` printed); the check.sh leg
  in place (the sentinel + the error greps, after the orders smoke).

### Slice 10 — the Python-mirroring comparison suite (NEW, the testing ruling) — LANDED (the amendments below)

- The projection-vs-result pass: `tools/combat_sim/model.py` mirrored
  against the live engine — the mirror-arc bands (the grind's casualty
  bleed), the ladder's out-kill ratios, the 69 s pool window, rotation
  and ambush projections land HERE as a deliberate suite, not in the
  gate. Fixes the sim-side first (the momentum cavalry gate already
  found and fixed the engine's way).
- The suite is env-gated or a separate test target — never part of
  `check` (a long deliberate run, not a gate leg).

**Landed realities (slice 10, the amendments to the sketch above):**
- **The suite**: `crates/sim-core/tests/comparison.rs` — env-gated
  (RUN_COMPARISON=1), release-run (~21 s wall — the release sim runs
  ~1400 ticks/s), eight experiments: A the mirror arc, B the ladder
  out-kill, C the pool window, D rotation, E ambush, F the volley
  fractions, G the charge bands (three sub-fights), H cav-vs-cav.
- **The sim-side fix**: model.py's `mom_scale` defaulted 1.0 — standing
  cav fought at full momentum in every sim; now 0.0 (the engine's
  charging gate), charge.py raises it for the passes, and charge.py's
  main() scopes its Params (the NameError).  All six affected sims
  re-run green post-fix; the standing-cav lethality rows read honestly
  (light knight 0.67 kills/min, heavy 0.90).
- **The measured findings — the comparison table (the slice-11
  playtest's judgment list):**
  - **The charge shock is a SAWTOOTH, not a ramp**: each pass banks the
    pressure (39 of cap at the first pass), the between-pass walks boil
    it back (10 by the next) — the lights grind down (8 dead) under
    repeated shock WITHOUT the sim's ~55 s break (the all-attack
    abstraction banked whole-block shock per pass).  The D53 solo-break
    reads at the demo's scale — the playtest judges.
  - **The charge grind is MUTUAL at 24v24/120 s**: the riders' losses
    (13) exceed the lights' (8) — the pass-through lands ~one blow per
    rider per pass, and the pawns' return swings bite.  The scale
    question rides the playtest.
  - **The mirror never routes in 300 s**: the grind runs to 4v5 alive
    (71 balanced casualties, the meters near-flat) — the engine's
    frontage-limited kill clock runs longer and deeper than the sim's
    184 s abstraction.
  - **The ladder reads steeper**: 3.55:1 out-kill at 129 s (the sim:
    ~2:1 at 98–113 s) — the same frontage truth.
  - **The pool window reads 0.48 at 69 s** (the duty-cycled grind at
    half pool; the sim's continuous abstraction reads ~1.0).
  - **Rotation and ambush hold**: the rotating front's deepest spend
    reads fresher (0.75 vs 0.77); the ambush's fresh phase deals 20
    kills.

### Slice 11 — the close-out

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
| 1 | 1 | equation values at the exact margins; the momentum purse; two-run hash |
| 2 | 2 | contact inside 50 s; no interpenetration; mutual contact; slot geometry (ACTIVE slot == pos, idles hug the enemy); the wrap's wide > narrow |
| 3 | 3 | the drain in contact (the ban); the swap: the spent man vacates, a fresh man holds and joins the front; the deep SWAP_LOW crossing; REST_RATE restores a disengaged cohort |
| 4 | 4 | break→flee→return ~1:00; the trapped hold; the king hold |
| 5 | 5 | the volley fractions; the screen eats 42%; high ground clears; volley-11 break |
| 6 | 6 | the pass-through + the uncapped shock; the pike wall holds; the terrain-shortened run; the standing-cav control; determinism |
| 7 | 7 | the merge witness (cap 52); the 121 split |
| 8 | 8 | the amended V2 witness; the engagement gate |
| — | 9 | `smoke_combat.gd`: kills, pressure, a break, the hash witness |
| — | 10 | the Python-mirroring comparison suite (the retired projection bands: the mirror arc, the ladder ratios, the 69 s window, rotation, ambush) — a deliberate run, never a gate leg |

Per slice, the QUICK DEV GATE runs (D55, 2026-12-29): fmt, the comment
law + map, clippy, sim-data, the slice's own legs, and the fast
order/layout suites. The untouched existing suite (courses, trials,
orders, smokes) — byte-identical per §5 — and the ONE full
`./tools/check.sh` certify the finished build at the close-out
(slice 11), not per slice.
**The testing ruling (2026-12-27):** the gate asserts MECHANISM
ISOLATION ONLY; all projection-vs-result and feel bands moved to slice
10's comparison suite or to the slice-4 rout-feel judgment.

---

## 8 — The tracker map

- Epic #45 (combat system v2) carries one child issue per slice
  (imperative + outcome titles), filed at slice 0.
- #43 (units refuse to walk into enemy formations) closes with slice 2.
- #35 (the random battle AI) gets the V2 amendment noted at slice 8;
  #34/#36 close at slice 8's green (their scopes are done by then).
- #37 (V3, the tactical AI) stays deferred behind the slices.






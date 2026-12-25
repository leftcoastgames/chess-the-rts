# Plan 03 — Combat: the pressure model

**Goal:** the armies fight — blows, pressure, the crack, the king — per the
design bible, not the prototype. Canon: [01-battlefield-combat.md](../design/01-battlefield-combat.md)
(revision 3); roster [02-unit-roster.md](../design/02-unit-roster.md); the
rulings D39–D45 in [decisions.md](../decisions.md).

**Branch:** `plan-03-rewrite` (the port plan that once lived here is retired —
9940ddd; the prototype's combat is not the design's combat). The JS reference
(`docs/reference/js-prototype/03b_battle.js`) remains the structural oracle
for pipeline order only (the §6.1 law): acquisition → attacks → projectiles →
deaths — never for values.

**Owner rulings folded in (2026-12-23, D39–D44):**

- **D39 — parallel tracks.** Movement (#6, #7) and combat develop on separate
  branches simultaneously; D17's in-order queue steps aside for this pair and
  the two branches reconcile at the merge. Consequence: combat's only movement
  touch is the contact-split bias below (additive, flagged for the merge).
- **D40 — hp/dmg re-seeded.** The roster's relative values carry: `hp` is
  **per-man pressure capacity**, `dmg` is **the pressure a hit applies**, and
  a kill is a **small chance that scales with the pressure the hit applied**.
  The hp-decrement damage path and the port's `Math.random` lethality retire.
- **D41 — individuals roll, cohorts carry.** Individuals roll attacks and
  take the hit/kill rolls; **pressure accumulates on the cohort**, whose
  **capacity is the sum of its live members' per-man capacities** (count ×
  type). A ground-down cohort sits nearer its break — that is the design
  intent, not a bug.
- **D42 — the ten types.** Combat v1 runs on the ported ten-type roster;
  relays, grenadiers, cataphracts, dragoons, amazons, flying artillery,
  cannons, elephants are deferred (their cadence derives automatically from
  weight/weapon when they land; their special modifiers get their own slices).
- **D43 — inspiration dropped.** `INSPIRE_*`/`GENERAL_FALL` and the 6b phase
  retire; a steady-king buff radius is an aura and auras are `[REJECTED]`.
  The king's presence arrives through the king-death mechanics (03e) and the
  no-king disadvantage.
- **D44 — cadence derived.** Attack cadence is **weight × weapon-class
  derived**, the design ladders (01 §1) the guideline: `interval =
  CLASS_BASE × weight`. The ported per-type `interval` constants retire —
  three of ten contradicted the ladders (pawnH 1.0 < pawnL 1.2; queen 0.95
  fast; rookL 1.1). The `stamina` term on cadence is gone with stamina.

## The model in one paragraph

Two cohorts meet; every man rolls his blows on his own clock (cadence from
weight and weapon, D44). A hit lands **pressure** — the attacker type's `dmg`
— on the **target cohort's gauge** (D41), and rolls a **small kill chance**
`KILL_K × pressure_applied / target per-man capacity` (D40). While the gauge
sits below capacity the pressure expresses as **displacement**: the contact
split (D26 weights, brace, right of way) is **biased** by the relative
pressure fractions — the more-pressed formation yields. A full gauge is the
**pressure break** (03d): the vulnerable rate turns up, the unit gives ground.
Melee requires contact; ranged (03f) applies pressure and slow but never
pushes alone. Nothing checks morale until a king falls (03e).

## The first constants tranche (D23 discipline: bars measured, never inherited)

`sim-data` block, values first-tranche, each re-tuned only with a measured
dev_log entry:

| Constant | First value | Meaning |
| --- | --- | --- |
| `KILL_K` | 0.005 | per-hit kill chance coefficient (the a2 small chance) — measured: the 0.02 guess ran hot (5 dead in ~20 s of grind), 0.005 reads 3 dead over 80 s (dev_log 0.28) |
| `VULN_K` | 6.0 | the vulnerable rate multiplier vs routing/broken (consumed 03d/03e) |
| `PRESS_SHOVE` | 2.0 | the enemy contact-split bias at full pressure-fraction difference |
| `PRESS_RECOVER` | 0.08 | gauge recovery, fraction of capacity per second, off the line |
| `PRESS_HOLD_T` | 0.6 | in-contact hold (the blow's refresh; the JS meleeAttack value) |
| `ACQUIRE_R` | 90.0 | melee acquisition reach (03b `acquire`) |
| `VET_HIT` | 0.08 | to-hit per veterancy step (03b meleeAttack; vet = `kills >> 1`, cap 3) |
| `CAD_MELEE` / `CAD_CAVALRY` / `CAD_RANGED` | 1.2 / 0.9 / 3.2 | cadence at weight 1.0 per weapon class (D44) |

Derived cadence, weight × class (the port's `interval` field retires):

| Type | weight | derived | ported | note |
| --- | --- | --- | --- | --- |
| pawnL | 1.00 | 1.20 | 1.2 | anchor — unchanged |
| pawnH | 1.15 | 1.38 | 1.0 | contradicted the ladder (heavy after light) |
| king | 1.20 | 1.44 | 1.4 | ladder: between heavy pawns and light rooks |
| rookL | 1.30 | 1.56 | 1.1 | ladder |
| rookH | 1.60 | 1.92 | 1.3 | ladder |
| knightL | 1.00 | 0.90 | 0.9 | anchor |
| knightH | 1.50 | 1.35 | 1.0 | ladder |
| queen | 1.50 | 1.35 | 0.95 | ties knightH — the ladder's light-queen-before-heavy-cavalry needs the fairy variants (D42); re-read when they land |
| bishopL | 0.60 | 1.92 | 1.9 | ranged fire lands 03f; cadence already derived |
| bishopH | 0.80 | 2.56 | 2.5 | ranged fire lands 03f |

## Slices (each lands green: fmt, clippy, tests, boundary, movement witnesses)

- **03a — contact, blows, and the pressure core** (#20). Phase 4: seeded
  stagger (`cd`/`acquire_off` from `core.rng` at muster — D45), target
  acquisition (grid, engage-capped, staggered windows), the to-hit
  composition (acc × vet × cohesion bands, **both sides, cohesion-club only —
  cavalry excluded**, 01 §4), steady cadence, the pressure gauge + capacity,
  the small kill roll, phase 6 deaths cleanup (the dead leave their
  formation; corpse display pools are 03h). The shove composition: the enemy
  contact-split bias (additive to D26 — the one movement-branch touch,
  flagged for the D39 merge). **Melee only** — bishops idle until 03f.
  `formation_pressure` on the bridge goes live (the card bar stops reading
  0). **Gate:** the press course (40 pawnL marching into 40 standing braced
  rookH, seed 20261225) — twice-identical trace hashes, both gauges engage
  and max, the standing rook block holds its ground to within a pixel while
  the pawn block's advance stalls at the face (the shove, read on the
  bodies), casualties pinned at the measured count (3 of 80 over 80 s), the
  gauge recovers on disengage; the full movement battery green.
- **03b — lethality endgame, veterancy, victory** (#21). Phase 8: prune empty
  formations, `winner`, army defeat. The kill→vet→hit feedback measured
  (a vet cohort measurably out-hits a green one). Casualty-rate bar from
  runs. `MAX_CORPSES` pools stay view-side (03h).
- **03c — momentum, charges, the counter web** (#22). Momentum = weight ×
  approach speed in the pre-attack window; momentum-scaled pressure and
  shove; the `charge_*` bookkeeping wakes (the contacts charge-bleed/knock
  block, the trample); rook straight-bonus vs momentum users; the
  `CHARGE_*`/`BRACE_*` port constants get their ruling moment. Attack orders
  (R-click enemy) ride here — the anchor goal-selection surface is the
  movement-branch reconciliation point (D39).
- **03d — the pressure break + the pressure stances** (#23). The break event
  (gauge maxed): vulnerable-rate lethality, give ground, the "surrounded"
  definition, recovery curve; fighting retreat (the toggle), discovered
  attack (pursuit, default on).
- **03e — morale, the king, battle end** (#24). King-death switch
  (wing-scoped), true rout = white flash + permanent removal, off-map
  returns while the king lives, battle end, the minimal blue AI. The ported
  always-on morale drain retires (canon 01 §6: no morale checks before a
  king falls). Ruling moments: morale-test mechanics, cavalry shock, kill vs
  capture, wing returns, kingless-at-t0.
- **03f — ranged combat and LOS** (#25). Bishop fire: pressure + the
  movement slow + rare kills; the ranged constraint (no push without melee);
  LOS (bishops) vs over-friendlies (cannons, D42-deferred); projectile
  resolution (phase 5) or instant — the ruling moment.
- **03g — stances: double move / en passant, castle** (#26). Pawn double
  move (cohesion cost, en passant window + bonus), rook castle (the square
  as lattice morph, drill-handbook P20), king shelter.
- **03h — view and audio (pillar 7)** (#27). Cracking-glass pressure
  rendering, hover meter, casualties visible on the formation, the true-rout
  white flash, glass-crack audio (procedural-first, Godot-driven, 08 §9),
  corpse display pools. The windowed pass owns the verdict.

## Retired surface (each retirement is a decision-ruled change, dev_log'd)

- The `interval` field per type (D44 — derived now); the `stamina_step`
  combat terms and every `stamina` read on cadence/accuracy ([SUPERSEDED],
  canon 01 §2 — the field itself stays for movement's `move_member` until
  that branch retires it).
- `INSPIRE_ACC`/`INSPIRE_DMG`/`INSPIRE_RADIUS`/`GENERAL_FALL` and the 6b
  phase (D43); the `inspired` flag stays dormant on `Formation` until 03h
  prunes the port surface.
- The JS `meleeAttack` flank/morale/shock block (canon 01 §4: flanking is
  diegetic — the squeeze IS the bonus, no scripted flank hit).
- The hp-decrement `damage()` path (D40).
- `ROUTE_AT`/`WAVER_AT`/`RALLY_AT` as an always-draining morale (03e will
  re-rule their role under the king-death gate; until then nothing reads
  them).

## Open items → their ruling moment

Pressure accumulation balance and recovery curve, kill-chance bars (03a/03b);
momentum window/decay, repeated charges (03c); break give-ground speed,
"surrounded", pursuit (03d); the whole morale block (03e); LOS universality,
slow duration, projectile-vs-instant (03f); en passant magnitude/window,
castle mechanics (03g). Everything stays `[OPEN → 07]` in the design docs
until its slice measures it.

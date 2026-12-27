# Plan 03 — Combat resolution v2

**Goal:** replace the prototype's acc/hp/damage combat with pairwise
TW-style resolution: every man rolls against the man in front of him;
formation state (cohesion, momentum, pressure) decides fights; pressure
stays as the morale system. The spec below is the locked design,
assembled from four sweep iterations; the headless suite in
`tools/combat_sim/` validated the numbers before any Rust lands.

**Status:** designed, swept, and ruled 2026-12-27. Every constant below
is measured against the validation baseline (§12) except the items in
§13, which are design intent, not yet simulated. The Rust implementation
is a later phase; it carries only measured constants.

---

## 1 — Stats (ruled)

u8 attack/defense, range 1–256, +1 floor, top band (200–256) and the
inter-tier gaps reserved for the fairy units. The ladder, first cut:

| Tier | Type | Attack | Defense | Kind |
|---:|:---|---:|---:|:---|
| 1 | light pawn | 50 | 50 | foot |
| 1 | light bishop | 50 | 50 | bishop |
| 2 | light knight | 100 | 75 | cav |
| 2 | light king | 100 | 75 | foot |
| 3 | heavy pawn | 100 | 100 | foot |
| 3 | heavy bishop | 100 | 100 | bishop |
| 4 | light rook | 150 | 125 | foot (anti-cav) |
| 4 | light queen | 150 | 125 | foot |
| 5 | heavy knight | 150 | 150 | cav |
| 5 | heavy king | 150 | 150 | foot |
| 6 | heavy queen | 200 | 175 | foot |
| 7 | heavy rook | 200 | 200 | foot (anti-cav) |

## 2 — The equation (ruled: option C, flat kill)

```
M = A_eff − D_eff
P(hit)        = clamp(0.5 + M/400, 0.05, 0.95)
P(kill | hit) = 3% flat
```

The margin-scaled kill curve of the first draft was swept
(`equation2.py`: margin-scaled, clamped, and squared variants) and ruled
out — the flat kill is the winner (ruled 2026-12-27, kept at 3%): it
fixed cross-tier tempo (rook/pawn 5 s → 52 s) while leaving mirrors and
gangs untouched, and mid-tier gaps stay real (heavy pawn beats light
pawn in ~98–113 s, not coin flips). Kills never hard-zero: every landed
blow can kill at 3%, so there are no unkillable matchups. Tier dominance
lives in the hit rate and the pressure game, not per-blow lethality.

## 3 — The modifier stack (ruled)

| Modifier | Effect | Who | Notes |
|:---|:---|:---|:---|
| Cohesion | 0..+100 to attack **and** defense | foot & bishops | scales with formation coherence 0..1 |
| Momentum | 0..+100 to attack **and** defense | cav | −25% of max per blow the man lands; a proper run-up restores it |
| Anti-cav | doubles the cohesion bonus vs cav targets | rooks | coherent rook = pike wall (A/D +200 vs cav); disorderly rook = easy pickings |
| Vulnerable | −75 defense | broken / routing / running | the "2× death rate" through the curve |
| Veterancy | capacity only (fatigue + pressure) | all | no attack bonus (ruled) |

At full coherence the cohesion club cancels foot-vs-foot — the ladder
ranks raw tiers. The interesting cells are cross-kind: coh-vs-momentum,
and the doubled rook bonus.

## 4 — Pressure (ruled: ±1 meter, gain cap, shock exemption, linear collapse)

Per-formation meter, not per-man: **+1 per landed attack against your
cohort** (from any attacker), **−1 per landed attack your cohort strikes
on any enemy cohort**. Capacity 50 conscript / 100 regular / +50/vet
tier (250 max). Boils off 1/s when out of contact — moving allowed,
unlike stamina. Clamped at 0.

**The gain cap (D2):** a cohort's pressure can climb at most **3 per
second**, metered by a token bucket refreshed in or out of contact. This
is what holds mirrors at 184 s and gangs at 28–52 s instead of seconds.

**Shock exemption (ruled 2026-12-27):** attacks carrying a momentum
bonus **bypass the gain cap** — a charge pass banks its ~15–25 hits at
full rate. The cap was tuned for melee trickle; the charge is a burst.
Measured: solo breaking returns against lights (§9, §12); symmetric
cav-vs-cav stays pressure-neutral (the vent cancels the gain), so
carousels still end by exhaustion, not rout.

**Cap collapse (ruled linear):** the break ceiling shrinks with
casualties — **cap = base − 1 per dead man**, floored at 10, casualties
measured against the cohort's **nominal strength** (§10). This is what
restores the rout: dying units hit shrinking ceilings and break with
survivors fleeing instead of dying to a man (8 breaks / 0 annihilations
under collapse vs 0/8 annihilation with a fixed cap).

Break at capacity: defense collapse (vulnerable), flee any clear
direction, fight in place if trapped **or** if their king is in contact
with the same enemy. Rout returns after **1:00** from the field edge
nearest the living own king. Losing badly = a literally shorter timer.

## 5 — Fatigue (ruled: costs 2/10/10, no in-contact restoration)

One attack per second for every kind; attack speed **and** move speed
fall 100%→50% linearly as fatigue drains (the bishop's reload = nominal
÷ the speed multiplier: 20 s → 40 s spent). Restores 3/s. Attacks are
the only drain — running pays in vulnerability (the pawn stance), not
fatigue. **No restoration while any man of the cohort is in contact**:
the bench freezes, rotation is a pure swap, and "sustainable frontage"
is retired — depth paces the pool's burn, it never refills it.

| Attack | Cost | Budget per full bar |
|:---|---:|:---|
| Melee swing | 2 | 69 s of continuous fighting (C·ln2; 68.8 s measured) |
| Bishop shot | 10 | 10 shots per barrel |
| Momentum blow | 10 | 10 passes per battery |

A 4-rank 80-man cohort holds a ~50–65% front through ~200 s of grind
where an unbenched cohort collapses; the fresh window is ~40 s either
way (endurance.py). Capacity 100/150/200/250 by vet tier, conscripts 50.

## 6 — Maniples (ruled: rotation is a pure swap)

While in contact the formation rotates fresh men into active slots
(active = attacked recently); tired men back to the bench. Because
restoration requires the whole cohort out of contact (§5), the swap
**spreads the spend — it never refills it**. Sweep objective (ruled):
maximize the average stat of outgoing attacks. The swap threshold is
tuned per unit in headless sweeps (open, §13).

## 7 — The melee resolver (ruled)

Foot-only joint solver per melee cluster. Actively swinging men are
**pinned anchors**; idle men flow around them — envelopment by wrapping
the wider side's offsets, face-to-face otherwise, or back to the bench.
Multiple allies merge into one battle line. Lifetime = first attack to
last; member move orders are respected (a passing unit is handled while
its men swing, released when their active flags decay). Cohesion
occlusion: neighbors blocked by friendlies don't count — overlapping
formations both collapse. Cav are never members; their run-throughs
scatter the pins and the resolver re-forms after. Contact bookkeeping is
8-adjacent (ruled). Envelopment keeps cohesion — it is an intentional
movement of the formation, coherent while the physical law holds.

## 8 — Bishops (ruled: the density cone, K = 25%)

Reload 20 s nominal → 40 s spent; 10 fatigue per shot (10 shots per
barrel); in melee 1/s at pawn-grade stats — being caught exhausts them
far faster than shooting. Ranged shot selection is **ray-cast, not
target-locked**:

- The **front rank fires**, then rotates to the back; the second rank
  steps forward. Individual reload clocks are respected — the opening
  all-ranks volley is emergent.
- Each barrel casts a ray with angular noise; the volley **spreads as
  wide as the battery itself**. Whatever a ray touches — enemy man,
  friendly man, ground/sky — is marked, and P(enemy)/P(ally)/P(miss)
  fall out of the geometry.
- Whatever a ray touches dies at the **flat K = 25%** — bullets don't
  care who they hit (ruled 2026-12-27; the sweep found K saturates ~30%,
  flat region around 25%).
- **Ally risk is always other units** — the battery's own ranks never
  block their own volley.
- **High ground clears friendly screens**; a level-ground screen eats
  ~42% of the volley.
- Miss-vs-range is flat (frontage overlap rules — accepted); density
  matters mildly (pitch 10 → ~52% on-target vs pitch 21 → ~33%).
- Volley pressure capped at 15 per volley (the gain cap on volleys).

Measured: ~25–28 kills per engagement against a 40-man block at 120 px,
which breaks at volley ~11 of the 40-volley budget (cone.py). Per-man
placement (lethality.py): **0.39 kills/min per barrel at K 25** — bottom
of the roster per-man (the ladder swings 0.45–1.12 kills/min in melee);
the bishop's trade is reach, safety, and battery simultaneity.

## 9 — Cavalry (ruled: shock pressure, ten-pass battery)

Run-through doctrine vs foot: on the attack order gallop **through** the
target, striking men in reach in transit; exit past to a clear area;
re-form; take the run-up; repeat until the target breaks; then run them
down individually at the vulnerable rate. One blow per rider per pass at
full momentum. No maniple swap, never resolver members — pass-by
strikes only.

- **Full momentum at a 260 px run-up** (momentum = gap/260, capped);
  terrain shortens it: plains 1.0, hill 0.85, forest 0.6. Confined cav
  (130 px of wheel room) delivers weak passes and grinds riders — no
  room to cycle, no charge.
- **Cost 10 per momentum blow** (ruled 2026-12-27) → ten passes per
  battery.
- **Shock pressure**: momentum hits bypass the gain cap (§4). Measured
  under the exemption (charge.py): heavy knights vs light pawns deliver
  31 kills in 9 passes and **break the cohort at ~55 s (18/30 seeds)**;
  heavy pawns hold (18 kills, no break in ten passes); the coherent pike
  wall still annihilates riders (0 kills, riders dead); a broken rook
  loses 15 men. Cavalry breaks lights solo; heavies need combined arms.
- Standing cav dies to a man (0–6 kills, all riders lost).
- Cav vs cav: simple boids — maintain separation, attempt flybys;
  circling, spikes and pairing emergent from the rules, not scripted.
  Symmetric exchanges are pressure-neutral (§4), so carousels end by
  mutual exhaustion — the geometry spike is still pending (§13).

## 10 — Merges and nominal strength (ruled)

**Nominal is organizational**, never fewer by damage: the muster size,
with the standard at 80. Casualties = nominal − alive; the pressure cap
collapses off that (§4). **A merge re-musters the survivors as a
nominal-80 cohort**: two 16-man remnants (caps 36 under linear) join
into one 32-man unit of nominal 80 — 48 dead — cap 52. Over-strength
merges cap at 100. The merge is a real trade: a merged 32 beats the same
men as two fragments 8/12 with median survivors 16 vs 9 (equation3).

The **120-man cohort ceiling** with auto-split — like-units kept
together, only below-strength units merging into others — is game-side
grouping logic; the sim's spot-check obligation is only that a merged
cohort fights at its collapsed cap (§13).

## 11 — Scope

First cut: the basic 12, the equation, pressure, fatigue, maniples, the
melee resolver, bishop fire, both cav doctrines. Out: fairy units,
castling, all special abilities (called shots etc.), en passant,
cannons.

## 12 — Validation baseline (measured 2026-12-27, final constants)

| Measurement | Value | Source |
|:---|:---|:---|
| Cross-tier ends at 3% + linear (rook/lp, queen/lp, hp/lp) | 45.7 / 52.1 / 98.4 s | equation3 |
| Rout split on cross-tier | 8 breaks / 0 annihilations | equation3 |
| Mirrors (light, heavy pawns) | 184 / 184 s | equation3 |
| Gangs 2v1 / 3v1 | 52.4 / 28.1 s | equation3 |
| Merge value (32 merged vs 16+16) | 8/12, survivors 16 vs 9 | equation3 |
| Roster per-man melee vs cohesion-1 lights | 0.45–1.12 kills/min | lethality |
| Bishop per-barrel at K 25 | 0.39 kills/min (roster-bottom per-man) | lethality |
| Melee fresh window / grind length | ~40 s / ~200 s | endurance |
| Cav battery (foot) | 35 s fresh, 69 s spent, 10 passes | endurance |
| Battery fire budget | 40 volleys; 40-man blocks break at ~11 | endurance |
| Cav vs cav | mutual exhaustion, 4/9 kills | endurance |
| Charge shock (heavy knights vs lights) | 31 kills in 9 passes, breaks ~55 s (18/30) | charge + shock_check |
| Pike wall control | coherent rook annihilates riders | charge |
| Standing cav control | 0–6 kills, all riders dead | charge |

All runs seeded (fixed seed streams), medians over 6–30 seeds; outputs
in `/tmp/sim_*.md`, re-runnable via `python3 tools/combat_sim/<name>.py`.

## 13 — Open items (design intent, not yet measured)

1. **Break → flee → return after 1:00** — the routing loop (direction,
   the edge, re-formation) has never been simulated.
2. **Confined-cav doctrine under the shock exemption** — does a 130 px
   wheel now break things it shouldn't?
3. **The cav-vs-cav carousel geometry spike** (boids, flybys, emergent
   pairing) — the one novel mechanic that needs isolation.
4. **Maniple swap thresholds** — the per-unit trigger sweep.
5. **The 120-ceiling auto-split** — the game-side spot-check.
6. **Resolver occlusion band and maniple objective** at game scale
   (80–320-man cohorts).

## 14 — Gate

The suite (`model`, `duel`, `gang`, `fatigue`, `line`, `charge`, `cone`,
`shoot`, `brakes`, `equation2`, `equation3`, `endurance`, `lethality`,
`shock_check`, `report`) re-runs under the final constants; the rulings
land in the decision ledger (D47–D53); only then does the implementation
phase port the spec to Rust with measured constants. Sims are evidence
for rulings — pinned numbers get a dev_log entry.


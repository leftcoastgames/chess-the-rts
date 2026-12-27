# Battle scenarios — the wide field, the AI variants, the watchable loop

The battle-scenarios epic (#34) design note. Ruling D45 carries the
laws; this note carries the specs. Branch: rides the combat branch
(plan-03-rewrite, #28) after #33 merges. The field is 110×110 tiles at
the canonical cohort (80 men/cohort, 16 a side, 2,560 soldiers) — D45.

## The determinism contract (all variants)

The AI's decisions come from a dedicated seeded stream — the battle's own
combat rng is untouched, so every existing witness stays byte-identical
(the neutrality law). Every AI decision is a pure function of
(tick, battle state, ai_rng): same seed → the same orders at the same
ticks → the same battle. Verified the repo's way: two runs, identical
trace hashes.

## The interruption law

The moment the player issues any order to any formation of a side, that
side's AI is off for the rest of the battle (the AI's own orders travel
the internal path and never trip the switch; there is no re-arm). The
viewer is the natural surface: watch the battle, step in whenever, and
the other side keeps driving.

## The variants

### V1 — the simple march (the beauty shot)

The two armies swap sides and whatever happens happens. Both armies are
ordered onto the OPPOSING deployment zones at load — kings face kings,
32 cohorts grind through each other across the lake and the rocky spine.
Scripted orders only; no AI decisions after the load.

### V2 — the random battle

Each side's pawns attack the other side's pawns (mirrored pairs at
load). The non-pawns (rooks, knights, bishops, king, queen — 8 cohorts
a side) form a battle line in reserve behind them. Then each side
randomly generates attack orders for the reserve units at random
intervals (~5–15 s uniform, drawn from ai_rng): a random reserve unit
attacks a random opponent unit. The orders are random; replaying the
same battle with the same orders gives the same results.

### V3 — the attempt at tactics (DEFERRED, D45 — until the v2 combat scopes land)

Pawns walk forward while maintaining their battle line; any pawns that
get broken up by the terrain route around the terrain and try to get
back in line. Bishops stay behind the pawns, find gaps in the formation,
and shoot through the gaps. Knights and queens charge enemy units that
are close to a pressure break to push them over the edge, run down
enemies that are currently pressure broken, and beeline for the enemy
king if they have a clear path to him. Rooks stay behind the pawns, and
move to support friendly units that are being threatened by enemy
knights/queens, attack the knights/queens when they get close enough,
and interpose themselves between the king and the enemy knights/queens
as a top priority. The king stays behind the pawns near the center of
his overall army. Determinism contract is the same as V2's — orders
have a random element, but replaying the battle with the same orders at
the same timestamps produces the same battle.

The behavior-to-slice map (what unlocks when):
- pawns-in-line + reform around terrain — the movement layer, NOW
- bishops shooting through gaps — 03f (ranged + LOS, #25)
- knights/queens charging near-break units — 03d (the break, #23) for
  the read, 03c (charges, #22) for the charge itself
- running down pressure-broken units — 03d
- rooks supporting/interposing/counter-attacking — 03c/d for the threat
  reads; the moves themselves ride the movement layer, NOW
- the king's positioning — the movement layer, NOW
- routed-off units returning (the edge elimination's dead are gone for
  good; a later epic owns the return-and-reform) — parked future

## The gates (per variant)

- **Determinism** — two runs, identical trace hashes. Short window by
  default (the battery's budget); the full-length meeting behind
  `RUN_FIELD=1`.
- **The meeting bars** — measured first, pinned with the user's
  ratification: both armies' gauges engage, the lines close (mean-x
  bounds), casualties in a measured band, no cohort wholesale dead in
  the window.
- **The neutrality witness** — the AI no-ops when unasked: every
  existing witness stays byte-identical (the whole existing suite is
  this gate).
- **The interruption test** — one player order on red → red's brain is
  gone, zero red AI orders after; blue's brain survives.
- **The order-shape witness** (V2) — the first N drawn decisions pinned
  by seed: the randomness itself is certified, not just the outcome.

## The slice map

- Slice A (#36): the wide-field scenario, ai.rs (the skeleton +
  interruption), V1, the bridge loader, the viewer picker, the law
  gates (cadence-is-weight-derived, capacity-is-the-live-sum, the
  shove-bias unit test, recovery-is-linear).
- Slice B (#35): V2 + the order-shape witness.
- Slice C (#37): V3, after 03c/03d/03f.

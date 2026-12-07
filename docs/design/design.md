# Chess: the RTS — Design Canon

> v0.1 — founding draft, distilled from the JS prototype's *implemented*
> truth.  The prototype's behavior IS the spec until a ruling changes it
> (record in `memory-bank/decision-log.md`).

## The pitch

Chess, played as a real-time battle: each player's chess army musters as
sixteen cohorts of soldiers, marches across a generated field, and the battle
is decided by morale, terrain and maneuver — not by captures alone.  Total
War's field with chess's army book.

## The battle loop

menu → deployment (drag cohorts into their muster) → battle (real-time,
orders by drag) → outcome (morale collapse, the king's fall, or annihilation).
The prototype exposed `?level=1..3` and `?course=`; the Godot port grows its
own equivalents.

## Morale law (CONFIG)

steady ≥ 60 · wavering < 60 · routing < 30 · rally at 45.  Cohesion bands
multiply attack/defense ×0.75–1.25.  The king's fall costs −25 army morale
(queen −15).  Inspiration: a steady general within 280 px steadies and
empowers (+15 % accuracy, +12 % damage).

## Movement law (the soul of the game — the port's mountain)

- **Bodies:** an anchor pose + fixed lattice; wheel rate
  = clamp(0.9·walk / boundRadius, 0.22, 0.9) rad/s; wheel-before-step-off past
  1.05 rad; the block walks at 0.85 × its men's pace; orders under 110 px
  translate without turning.
- **Men:** seek their slot — approach ∝ distance (gain 4/s), dead at 0.4 px,
  hurry capped at 1.3 × walk; accelerate 4×walk/s, decelerate 12×walk/s.
- **Collisions:** bodies are hard (radius 0.42 × spacing); friends rub
  (friction 0.1), enemies grip (0.3); right-of-way 0.5; step-aside laws.
- **Traffic:** lanes part for faster friends (cavalry through foot), with
  yield / follow / goal-wait rules (LANE_*, YIELD_*, FOLLOW_*).
- **Passages:** blocks narrower than their frontage close up (squeeze to
  0.5 ×), glide their lattice per-place (0.45–1.15 × walk, 0.6–16 s), then
  open out.
- **Routes:** cost = length + tight-ground fees + friendly-block fees; work
  budget 40 000 tile-evals/tick; replan every 45 ticks, swap only for 10 %
  cheaper.
- **Terrain:** plains 1.0 · forest 0.6 · hill 0.85 · rock/water impassable;
  fields generate per scenario with clean deployment bands (540 px).

## Combat law (03b_battle — plan 03)

Melee contact radius = `range`; blows every `interval` s at accuracy ×
cohesion band × inspiration; cavalry charges (×1.35 speed, impact momentum,
90 px/s knock-back, brace 3×/9× mass); stamina is spent only on a hurry.

## Victory

Army morale collapse, the general's fall, or cohort annihilation.  (Exact
outcome rules live in 03b_battle/08_main — port with plans 03/04.)

## The courses (the measured discipline)

17 courses × 2 levels — 132 checks (arrival ratio, cohesion, stuck-time
bars).  The prototype ended at 6/132 failing, all in FIELD.  The harness is
reborn as Rust tests + course data (plan 01); FIELD's fix (staggered starts or
lane assignment) is plan 05.

## Music

~80 curated CC0/CC-BY/PD tracks in `docs/design/music_notes.md` (march /
battle / victory / defeat / strategy).  Nothing implemented — plan 04.  The
notes file's paste-ready credit section was truncated in recovery; re-curate
at implementation.

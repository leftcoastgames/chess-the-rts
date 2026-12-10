# 07 — Open Questions, Rejected & Superseded

Every unresolved item from the design notes, grouped by doc. **For coding agents:** treat these as undecided — surface the gap instead of picking silently. The rejected / superseded / skipped lists at the end are *decisions*: do not reintroduce them.

## 1. Combat math (→ [01](01-battlefield-combat.md))

- **Attack cadence.** Attack speed was tied to stamina; stamina is cut. What sets how often units attack now?
- **Combat rolls.** Exact skill-vs-skill to-hit resolution; how a hit's "result based on relative weight" scales.
- **Kill chance.** "Small chance of a kill" per hit — value and modifiers. Routing targets are explicitly more susceptible; confirm whether pressure-broken units are too.
- **Pressure numbers.** Accumulation per hit; weight-derived caps; pressure-break event behavior and recovery; the cannon-shot penalty magnitudes.
- **Push formula.** Displacement from relative pressure difference × weight.
- **Momentum.** Definition of the "moments leading up to the attack" window; decay; repeated-charge behavior.
- **Cohesion.** Desired-formation definitions per unit type; density curves (crowd crush / scattered); flank-squeeze math; pass-through cost; open-ranks spec (stance or automatic?).
- **Morale tests.** Mechanics of the tests forced by combat losses and cavalry shocks; what counts as a "cavalry shock"; failure and rally behavior.
- **Pre-king-death morale.** The morale system "turns on" at king death — whether tests (losses, cavalry shocks) have any effect before that is unspecified.
- **King: kill vs capture.** The notes say "killing/capturing the king" — whether capture is mechanically distinct (e.g., an intact king cohort taken whole) is unspecified.
- **Battle end state.** What ends a battle after the king falls (total rout, annihilation, timer — unspecified).
- **Multi-king battles.** King-death morale check with several kings on a side (→ 03 §5).
- **Ranged slow.** Duration/magnitude of the movement slow applied by ranged hits.
- **En passant.** What the double-moved pawn's vulnerability concretely grants the enemy, and its window.
- **Routed returns.** Exact return-time rule ("a minute or two, depending on map size"); whether returners reset pressure/cohesion state.

## 2. Units (→ [02](02-unit-roster.md))

- **Elephant 𓃰.** On the short list; role, tier, and glyph handling unspecified.
- **Fairy-unit tuning.** Identities are fixed (cataphract, knight-bishop, knight-queen, rook-bishop, knight-cannon); numbers, cohort counts, and regiment sizes are open.
- **Fairy cavalry and momentum.** Cataphracts, knight-bishops, and knight-cannons are cavalry-shaped; their formal momentum-user status (vs cohesion club) is implied but not stated.
- **Queen regiment.** Composition and mechanics beyond "elite cavalry that can dominate the field".
- **King cohort.** "Heavy pawn / light rook equivalent" — exact stat mapping.
- **Legions.** Referenced once ("full size regiments and legions"); definition relative to regiments unspecified.
- **Hieroglyph props.** "A bunch of hieroglyphics and stuff" — nothing specified.

## 3. Strategy layer (→ [03](03-strategy-map.md))

- **Relay destruction.** What sniping a relay does to its LOC ray; relay build/cost rules.
- **LOC interactions.** Whether rays are blocked by terrain or contestable by enemies, beyond Debord's base rules.
- **Supply.** Invaders have "supply issues" (campaign 4) and intrigues reference supply-chain maintenance — no supply system is specified.
- **Battle-assembly visibility.** Whether both sides see which enemy regiments will join a picked hex before committing.
- **Delegation.** How the "lesser result" for a delegated intrigue is computed.
- **Recruitment & production systems.** The promotion economy names the levers (recruitment quality → recruit count; production quality → options) but no system spec exists.

## 4. Intrigues (→ [04](04-intrigues.md))

- **Full mini-game catalog** beyond chess capture, Go life-or-death, dominoes, checkers.
- **Domino production mapping** — how pips and colors determine quality.
- **Critical-intrigue catalog** — which types are must-answer, and each one's defined setback.
- **Spawn rules and token durations.**

## 5. Campaigns & content (→ [05](05-campaigns.md))

- **Campaign 6 (large peer conflict)** details.
- **Campaign 2 naval/raid mechanics** (implied by "island raiders", unspecified).
- **Province variants** — counts, authoring format, assembly rules.
- **Scoring thresholds** per campaign.

## 6. Engine (→ [06](06-engine-tech.md))

- **Determinism** of ECS resolution; replay/netcode ambitions are themselves unaddressed.
- **Performance budget** for the tens-of-thousands target.
- **Glyph rendering pipeline** (atlas vs font, tint, zoom).

## 7. Art (→ [02 §8](02-unit-roster.md))

- Custom graphics owed: cannon, knight-cannon, knight-rook, knight-bishop, rook-bishop.
- Faction palette; glyph legibility at gameplay zoom.

## 8. Rejected — do not reintroduce

| Rejected | Why (from the notes) |
| --- | --- |
| **Spells** | "Avoid 'spells' as much as possible" — abilities are stances with trade-offs. |
| **Auras** | "Not a fan of auras... too 'magicy'." |
| **Tech trees** | "No tech trees in this game" — everything is available; how much / what quality is resolved via recruitment, production, intrigues. |
| **Shogi drops** | "Too much of a 'win harder' mechanic." (Shogi *glyphs* for walls/barriers stay.) |
| **Cannon screens** | Continuous screen-fire rejected; cannons are discrete, high-impact, long-cooldown, manually committed (auto-fire allowed but sloppy). |
| **Stamina stat** | Redundant with pressure; disengage-and-recover replaces it. |
| **Grand campaign** | Deferred — maybe expac or sequel; shipping tightly designed match-sized campaigns. |
| **Procgen noise** | Maps are randomized only within hand-authored boundaries. |

## 9. Explicitly skipped topics

- **LOC degrade ladder and arrival times** — the notes say "skip". Not designed and not rejected: parked.

## 10. Superseded

- **Stamina** (attack speed + drain while fighting) → replaced by the pressure gauge with deliberate-disengage recovery (→ [01 §2](01-battlefield-combat.md)).

# 07 — Open Questions, Rejected & Superseded

Every unresolved item from the design notes, grouped by doc. **For coding agents:** treat these as undecided — surface the gap instead of picking silently. The rejected / superseded / skipped lists at the end are *decisions*: do not reintroduce them.

## 1. Combat math (→ [01](01-battlefield-combat.md))

- **Combat rolls.** Drivers are now named — hit chance is driven by unit type, veterancy, and cohesion for both attacker and defender (→ 01 §1); how exactly they combine is unspecified.
- **Pressure per attack.** Drivers are named — attacker unit type, target unit type (where the anti-cavalry bonus lives), and other modifiers (en passant vs a double-moving pawn; cannon vs a castled rook) (→ 01 §1). Magnitudes are unspecified.
- **Lethality check.** Scales off pressure per attack with two multipliers — low in normal fighting, high against a routing target (→ 01 §1). Values unspecified; whether **pressure-broken units** get their own multiplier is still unconfirmed.
- **Cadence ladders.** Settled in structure: cadence is weight-and-weapon derived via the ranged / melee / cavalry ladders; the attack-speed drop is gone with stamina (→ 01 §1). Still open: the **direction** of the ladders (fastest-first is the working reading, not stated in the notes) and the **duplicate "heavy cavalry" entry** in the cavalry ladder.
- **Pressure numbers.** Weight-derived caps are decided; accumulation, break behavior, recovery rates, and the cannon-shot penalty magnitudes are unspecified.
- **Push formula.** Displacement from relative pressure difference × weight.
- **Momentum.** Definition of the "moments leading up to the attack" window; decay; repeated-charge behavior.
- **Cohesion.** Desired-formation definitions per unit type; density curves (crowd crush / scattered); flank-squeeze math; pass-through cost; open-ranks spec (stance or automatic?).
- **Morale tests.** Mechanics of the tests forced by combat losses and cavalry shocks; what counts as a "cavalry shock"; failure and rally behavior.
- **Pre-king-death morale.** The morale system "turns on" at king death — whether tests (losses, cavalry shocks) have any effect before that is unspecified.
- **King: kill vs capture.** The notes say "killing/capturing the king" — whether capture is mechanically distinct (e.g., an intact king cohort taken whole) is unspecified.
- **Battle end state.** What ends a battle after the king falls (total rout, annihilation, timer — unspecified).
- **No-king disadvantage bundle.** A battle against a kingless opponent starts with the disadvantage from the first second (→ 01 §6, 03 §5); whether it includes active morale from turn zero, no returns, or both is unspecified.
- **Wing routing.** In a multi-king battle, what happens to routing/returns for a wing whose king died while the side's other kings live (→ 01 §6, §7).
- **Ranged slow.** Duration/magnitude of the movement slow applied by ranged hits.
- **Universal ranged LOS?** The lethality-geometry rule says ranged units need clear LOS, but only bishops state it explicitly, and cannons "shoot over friendly units" — what that means for LOS is unspecified (→ 01 §5).
- **En passant.** Located: a pressure-per-attack modifier against double-moving pawns (→ 01 §1, §8). Magnitude and window unspecified.
- **Grenadier shock attack.** First-melee-attack extra pressure + the cavalry-lite shove/exploit (→ 01 §2, 02 §4); magnitude, and the exact scope of "exploit openings", are unspecified.
- **Routed returns.** Exact return-time rule ("a minute or two, depending on map size"); whether returners reset pressure/cohesion state.

## 2. Units (→ [02](02-unit-roster.md))

- **Elephant 𓃰.** On the short list; role, tier, and glyph handling unspecified.
- **Fairy-unit tuning.** Names are fixed — Cataphracts (knight-rook), Dragoons (knight-bishop), Amazons (knight-queen), Grenadiers (rook-bishop), Flying Artillery (knight-cannon); numbers, cohort counts, and regiment sizes are open. The second "Bishop-Knights" in the naming sentence is read as "Rook-Knights" (→ 02 §4) — confirm.
- **Fairy cavalry and momentum.** Cataphracts, Amazons, and flying artillery are cavalry-shaped; their formal momentum-user status (vs cohesion club) is implied but not stated. Dragoons' melee behavior (they appear only on the ranged ladder) is likewise unstated.
- **Queen regiment.** Composition and mechanics beyond "elite cavalry that can dominate the field".
- **King cohort.** "Heavy pawn / light rook equivalent" — exact stat mapping.
- **Light vs heavy kings.** The ladder lists both tiers, but with no generated kings it is unspecified what makes a king light or heavy now (command-regiment quality, veterancy, equipment) (→ 03 §5).
- **Command regiment composition.** "A king plus a few fighting cohorts" — exact size, cost, and build rules unspecified.
- **Legions.** Referenced once ("full size regiments and legions"); definition relative to regiments unspecified.
- **Hieroglyph props.** "A bunch of hieroglyphics and stuff" — nothing specified.

## 3. Strategy layer (→ [03](03-strategy-map.md))

- **Relay destruction.** What sniping a relay does to its LOC ray; relay build/cost rules.
- **LOC interactions.** Whether rays are blocked by terrain or contestable by enemies, beyond Debord's base rules.
- **Supply.** Invaders have "supply issues" (campaign 4) and intrigues reference supply-chain maintenance — no supply system is specified.
- **Battle-assembly visibility.** Whether both sides see which enemy regiments will join a picked hex before committing.
- **Defender wing assignment.** The initiator assigns wings (→ 03 §4); whether the defending side assigns its own wings when it did not initiate is unspecified (the even default presumably applies).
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
- **State-on-formation rendering** — cracking-glass pressure effect, hover/select meters, formation-based cohesion/casualty display.

## 7. Art (→ [02 §8](02-unit-roster.md))

- Custom graphics owed: cannon, flying artillery, cataphracts, dragoons, grenadiers.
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
- **Attack-speed drop** → gone with stamina; cadence is steady and weight/weapon derived via the ladders (→ [01 §1](01-battlefield-combat.md)).
- **Light king generation** ("each side always gets a king before the battle; kingless sides receive a light king") → replaced by the command-regiment rule: kings are never generated, the initiator needs a king present, and a kingless defender starts with the no-king disadvantage (→ [03 §5](03-strategy-map.md)).
- **"One battle per strategic turn"** (as originally framed) → replaced by **mover picks battles**: one battle initiation per strategic turn, by the player whose turn just ended; a player can end up fighting two battles per full turn cycle, which is accepted (→ [03 §1](03-strategy-map.md), [03 §4](03-strategy-map.md)).
- **Whole-army king-death morale** → in multi-king battles, each king's death rolls morale for **their wing only**; each king is assigned an equal share of units, assigned at battle assembly (→ [01 §6](01-battlefield-combat.md)).
- **Fairy-unit working labels** (knight-bishop, rook-bishop, knight-queen, knight-cannon as names) → proper fairy names: **Dragoons, Grenadiers, Amazons, Flying Artillery** (Cataphracts unchanged) (→ [02 §4](02-unit-roster.md)).

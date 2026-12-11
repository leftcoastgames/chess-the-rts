# 07 — Open Questions, Rejected & Superseded

Every unresolved item from the design notes, grouped by doc. **For coding agents:** treat these as undecided — surface the gap instead of picking silently. The rejected / superseded / skipped lists at the end are *decisions*: do not reintroduce them. Items the revision-3 brainstorm settled are listed in §11.

## 1. Combat math (→ [01](01-battlefield-combat.md))

- **Combat rolls.** Drivers are now named — hit chance is driven by unit type, veterancy, and cohesion for both attacker and defender (→ 01 §1); how exactly they combine is unspecified.
- **Pressure per attack.** Drivers are named — attacker unit type, target unit type (where the anti-cavalry bonus lives), and other modifiers (en passant vs a double-moving pawn; cannon vs a castled rook) (→ 01 §1). Magnitudes are unspecified.
- **Lethality check.** Scales off pressure per attack with two multipliers — low in normal fighting, high against a routing target; **pressure-broken units are confirmed (rev 3) to die at the same increased rate — the "vulnerable rate"** (→ 01 §1, §2). Values unspecified.
- **Cadence ladders.** Settled in structure: cadence is weight-and-weapon derived via the ranged / melee / cavalry ladders; the attack-speed drop is gone with stamina (→ 01 §1). Still open: the **direction** of the ladders (fastest-first is the working reading, not stated in the notes) and the **duplicate "heavy cavalry" entry** in the cavalry ladder.
- **Pressure numbers.** Weight-derived caps are decided; break **behavior** is now sketched — broken units give ground rapidly and die where they stand only if surrounded (→ 01 §2) — but accumulation, the give-ground specifics (retreat speed, recovery curve, the mechanical definition of "surrounded"), recovery rates, and the cannon-shot penalty magnitudes are unspecified.
- **Push formula.** Displacement from relative pressure difference × weight.
- **Momentum.** Definition of the "moments leading up to the attack" window; decay; repeated-charge behavior.
- **Cohesion.** Desired-formation definitions per unit type; density curves (crowd crush / scattered); flank-squeeze math; pass-through cost; open-ranks spec (stance or automatic?).
- **Morale tests.** Confirmed (rev 3) to exist **only after king death** — before that, units make **no morale checks at all** (→ 01 §6). Mechanics of the tests forced by combat losses and cavalry shocks, what counts as a "cavalry shock", failure and rally behavior: all unspecified.
- **King: kill vs capture.** The notes say "killing/capturing the king" — whether capture is mechanically distinct (e.g., an intact king cohort taken whole) is unspecified.
- **Battle end state.** What ends a battle after the king falls (total rout, annihilation, timer — unspecified).
- **No-king disadvantage bundle.** A battle against a kingless opponent starts with the disadvantage from the first second (→ 01 §6, 03 §5). The **no-returns half is confirmed (rev 3)** — returns require a living king (→ 01 §7); whether the kingless side's **morale is active from turn zero** is still unspecified.
- **Wing routing.** Returns are tied to "the king is alive" (rev 3); **whose** king counts for a wing whose king died while the side's other kings live — that wing's own dead king (no returns) or any living king on the side — is unspecified (→ 01 §6, §7).
- **Two-king loyalty mechanics.** "Neither breaks if the other does" (→ 01 §6): what this means mechanically for wing morale rolls when one king of a two-king regiment dies.
- **Command visibility.** The two-king bluff — assign everyone to one king, then "show" the one commanding nobody (→ 01 §6, 03 §4) — implies wing/command assignment is visible to the opponent; whether assignment is always displayed or only discoverable is unspecified.
- **Battle-joining rays.** The six-ray rule (→ 03 §4): whether "falls along one of those lines" includes hexes adjacent to a ray, and whether blocked hexes (mountains, enemy regiments — the LOC blockers, → 03 §3) also block a joining ray.
- **Routed returns.** Confirmed (rev 3): off-map units **always** return while their king lives. Exact return-time rule ("a minute or two, depending on map size") and whether returners reset pressure/cohesion state remain unspecified.
- **Ranged slow.** Duration/magnitude of the movement slow applied by ranged hits.
- **Universal ranged LOS?** The lethality-geometry rule says ranged units need clear LOS, but only bishops state it explicitly, and cannons "shoot over friendly units" — what that means for LOS is unspecified (→ 01 §5). (Rev 3 confirms *vision* is LOS-based at all times; that is fog-of-war vision, not ranged-fire LOS.)
- **En passant.** Located: a pressure-per-attack modifier against double-moving pawns (→ 01 §1, §8). Magnitude and window unspecified.
- **Grenadier shock attack.** Scope confirmed (rev 3): **one momentum shock per battle**, vs cavalry's all-game resource (→ 01 §2, §3). Magnitude, and the exact scope of "exploit openings", are unspecified.
- **Battle command UX details.** The RTW-remastered control set is fixed (→ 01 §10); the split control's selection semantics (individuals vs cohort fragments) and front/formation interaction are unspecified.

## 2. Units (→ [02](02-unit-roster.md))

- **Elephant 𓃰.** On the short list; size 4 in the regiment budget and movement 5 (light) / 4 (heavy) under the working reading (→ 02 §4, §9); role, tier, and glyph handling otherwise unspecified.
- **Fairy-unit tuning.** Names are fixed — Cataphracts (knight-rook), Dragoons (knight-bishop), Amazons (knight-queen), Grenadiers (rook-bishop), Flying Artillery (knight-cannon); **regiment sizes are now fixed (rev 3)** — pawns to 16 cohorts, the rook-tier units to 4, kings/queens/amazons to 2, via the size-1/4/8 budget (→ 03 §2). Per-unit stats beyond that remain open. The second "Bishop-Knights" in the naming sentence is read as "Rook-Knights" (→ 02 §4) — confirm.
- **Fairy cavalry and momentum.** Cataphracts, Amazons, and flying artillery are cavalry-shaped; their formal momentum-user status (vs cohesion club) is implied but not stated. Dragoons' melee behavior (they appear only on the ranged ladder) is likewise unstated.
- **Kings' movement speed.** Kings are absent from the revision-3 speed lists (→ 02 §9); regiment speed comes from the slowest member regardless, but the king's own speed band is unstated.
- **Queen regiment.** Composition and mechanics beyond "elite cavalry that can dominate the field".
- **King cohort.** "Heavy pawn / light rook equivalent" — exact stat mapping (its size-8 budget cost is fixed, → 03 §2).
- **Light vs heavy kings.** The ladder lists both tiers, but with no generated kings it is unspecified what makes a king light or heavy now (command-regiment quality, veterancy, equipment) (→ 03 §5).
- **Command regiment composition.** "A king plus a few fighting cohorts" — exact size, cost, and build rules unspecified (the two-king variant is fixed as a special case, → 01 §6, 03 §5).
- **Legions.** Referenced once ("full size regiments and legions"); definition relative to regiments unspecified — the **legion builder** UI is specified (→ 03 §2), the unit concept is not.
- **Hieroglyph props.** "A bunch of hieroglyphics and stuff" — nothing specified.

## 3. Strategy layer (→ [03](03-strategy-map.md))

- **Relay destruction.** What sniping a relay does to its LOC ray; relay build/cost rules.
- **Supply.** Invaders have "supply issues" (campaign 4) and intrigues reference supply-chain maintenance — no supply system is specified.
- **Battle-assembly visibility.** Army **makeup** is visible before battle and **deployment is hidden** until battle start (rev 3, → 01 §9, 03 §4). Whether the game also displays the **computed joiner set** (which enemy regiments can reach the picked hex via the six rays) before committing is unspecified.
- **Defender wing assignment.** The initiator assigns wings (→ 03 §4); whether the defending side assigns its own wings when it did not initiate is unspecified (the even default presumably applies).
- **Delegation.** Quantified (rev 3): delegate/autoresolve yields roughly **1/3 of successful manual play** (→ 04 §1, §6). Per-intrigue application, and whether "autoresolve" is exactly the delegate mechanic, are unconfirmed.
- **Recruitment & production systems.** The promotion economy names the levers (recruitment quality → recruit count; production quality → options; both confirmed **individual-level**, → 03 §2, §6) but no system spec exists.
- **Deployment zones.** Size, shape, and placement constraints of the pre-battle deployment zone (→ 01 §9, 03 §4).
- **Muster pool & recycling.** How muster-pooled cohorts are stored and rebuilt; what "recycling" does exactly (→ 03 §2).
- **Size budget vs the old examples.** "3 dragoons *or* 3 light knights + 3 heavy knights" and the Guilded Cheeses (six knight cohorts) predate the size-4-per-cohort budget, under which they cost 24 of 16 (→ 03 §2). Retune the examples, or do rook-tier cohorts cost less than 4?

## 4. Intrigues (→ [04](04-intrigues.md))

- **Full mini-game catalog** beyond chess capture, Go life-or-death, dominoes, checkers.
- **Domino production mapping** — how pips and colors determine quality.
- **Critical-intrigue catalog** — which types are must-answer, and each one's defined setback.
- **Spawn rules and token durations.**
- **ELO-tuned puzzles.** Generation vs borrowing sources; the rating pool; how scenario / reward / turn-number feed the difficulty dial (→ 04 §6).

## 5. Campaigns & content (→ [05](05-campaigns.md))

- **Campaign 6 (large peer conflict)** details.
- **Campaign 2 naval/raid mechanics** (implied by "island raiders", unspecified).
- **The five factions.** Identities, tints, and any faction-specific mechanics are unspecified beyond the count (→ 05 §1).
- **Multiplayer details.** Seat order is fixed; simultaneous-vs-sequential resolution, teams, and diplomacy outside campaign 5's intrigue-driven wars are unspecified (→ 05 §1).
- **Province variants** — counts, authoring format, assembly rules.
- **Scoring thresholds** per campaign.

## 6. Engine (→ [06](06-engine-tech.md))

- **Determinism** of ECS resolution — now **load-bearing** (multiplayer seat order confirmed, → 05 §1); replay/netcode details unaddressed.
- **The Godot ↔ bevy_ecs boundary** — what lives where across the split (→ 06 §1); how Godot-driven SFX stay in sync with the sim.
- **Procedural SFX scope** — which effects are generated vs OGG (→ 08 §9).
- **Performance budget** for the tens-of-thousands target; the 600–3,000-individual test sweep is the current data point (→ 06 §1, §2).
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
- **"The regiment is the player-facing abstraction; cohorts are simulation detail"** → **corrected in rev 3**: *cohorts* are the player-facing unit size, *individuals* are the simulation detail, regiments organize armies on the strategy map (→ [00](00-overview.md) glossary, [03 §2](03-strategy-map.md), [06 §1](06-engine-tech.md)).
- **"The player deals with regiments only on the battlefield"** → superseded by cohort-level battle command: fronts, splits, merges, and groups on cohorts, RTW-remastered style (→ [01 §10](01-battlefield-combat.md), [03 §2](03-strategy-map.md)).
- **Radial battle joining** ("all regiments within movement distance of the hex join") → replaced by **linear joining** on the six rays from the battle square, plus the movement-range requirement (→ [03 §4](03-strategy-map.md)).
- **The earlier movement-speed sketch** (cavalry around 5, infantry 3/2, artillery 2/1) → **bumped** in rev 3: cavalry 6/5/4, infantry 4/3, cannons 5/4/3 (→ [02 §9](02-unit-roster.md), [03 §2](03-strategy-map.md)). The "move 5" Guilded Cheeses example survives under the new ladder (heavy knights = 5, slowest-member rule).
- **The delegate's unspecified "lesser result"** → quantified in rev 3: roughly **1/3 of successful manual play** (→ [04 §1](04-intrigues.md), §6).

## 11. Resolved in revision 3

Previously-open items the third brainstorming round settles:

- **Pre-king-death morale** → before a king dies, units make **no morale checks at all**. Mid-battle give-ground comes from pressure breaks, which read as a mini-rout but are recoverable (→ [01 §2](01-battlefield-combat.md), §6).
- **True routs & returns** → a unit pushed off the map **always returns while its king lives**; a **true rout** — morale dropping to zero, possible only once the morale system is on — flashes **white** and is one-way, no return (→ [01 §6](01-battlefield-combat.md), §7).
- **Pressure-broken lethality** → broken units die at the same increased rate as routers — the **vulnerable rate** (→ [01 §1](01-battlefield-combat.md), §2).
- **LOC interactions** → the LOC network exists on the campaign map only (never on the battle map, so battle-map terrain like rivers never touches it); campaign-map **mountain hexes** and **hexes containing an enemy regiment** block rays (→ [03 §3](03-strategy-map.md)).
- **Regiment size system** → a **16-point size budget** per regiment; cohorts cost 1 (pawns), 4 (rook-tier), 8 (kings/queens/amazons); mixed regiments allowed (→ [03 §2](03-strategy-map.md)).
- **Cohort pops** → **80 individuals per cohort** at standard battle size; 80 troops counts as one full cohort against the regiment limit, and the limit **rounds up** (→ [03 §2](03-strategy-map.md)).
- **Movement speeds** → the bumped ladder (→ [02 §9](02-unit-roster.md)).
- **Battle joining geometry** → linear six-ray joining plus movement range (→ [03 §4](03-strategy-map.md)).
- **Battle outcomes** → targeted-square regiments destroyed outright on attacker victory; all contributors keep their battle damage; the attacker/defender asymmetry; pawn-regiments-in-front doctrine; the AI's no-mop-up policy (→ [03 §8](03-strategy-map.md)).
- **Intrigue difficulty** → ELO-tuned puzzles, difficulty scaled by scenario / reward / turn number, the campaign 1 → 5 onboarding arc; delegate/autoresolve ≈ 1/3 of manual (→ [04 §1](04-intrigues.md), §6).
- **Factions & multiplayer** → five factions; more than two players supported in seat order; campaign 5's wars start per intrigue outcomes (→ [05 §1](05-campaigns.md), §2).
- **Grenadier matchups** → beats cavalry outright, loses straight fights to specialists, wins the indirect ones (bishops in melee, rooks at range); one momentum shock per battle (→ [02 §4](02-unit-roster.md), §7).
- **Two-king regiments** → both kings loyal only to themselves, neither breaks if the other does; the assignment bluff (→ [01 §6](01-battlefield-combat.md), [03 §5](03-strategy-map.md); loyalty mechanics remain open, §1).
- **Command UX** → the "Rome: Total War remastered" control set (→ [01 §10](01-battlefield-combat.md)).
- **SFX policy** → procedural-first, OGGs where necessary, Godot-driven; glass-crack audio confirmed (→ [08 §9](08-music-design.md)).
- **Engine split** → bevy_ecs for the battle simulation, Godot for everything else (→ [06 §1](06-engine-tech.md)).

# Chess: The RTS — Design Bible

> Consolidated design documentation for *Chess: The RTS* (working title).
> Strict consolidation: everything in these docs comes from the design notes; nothing has been invented.
> Gaps are not papered over — they are quarantined in [07-open-questions.md](07-open-questions.md).
> **Revision 2:** incorporates the follow-up design notes — lethality geometry, wings & multi-king morale, attack-cadence ladders, pressure readability ("cracking glass"), battle-assembly ownership, the king/command-regiment overhaul, "Chess is Timeless" theming, fairy-unit names, and the music kit's conversion into [08-music-design.md](08-music-design.md).
> **Revision 3:** incorporates the third brainstorming round — the pre-king-death morale rule (no checks at all), true routs & the white flash, the "vulnerable rate", pressure-break give-ground behavior, grenadier matchups, TW-style deployment & explicit non-perfect-information, five factions & seat-order multiplayer, ELO-tuned intrigue puzzles & the ~1/3 autoresolve target, the "Rome: Total War remastered" command UX, the corrected command model (regiments → cohorts → individuals), the regiment size budget, the bumped movement-speed ladder, linear (six-ray) battle joining, battle outcomes & the AI's no-mop-up policy, 80-strong cohorts, fighting-retreat baiting, the discovered-attack stance, tabletop-legible terrain, two-king regiments & the king bluff, the bevy_ecs/Godot engine split, the SFX policy, and the JavaScript-prototype test scenario. Items this round settles are listed in [07 §11](07-open-questions.md); the full change list is in [09-revision-3-changelog.md](09-revision-3-changelog.md).

## About this document set

- **Primary audience:** future agentic coding agents. The prototype is currently being built in Bevy ECS; once the basics are working, the mechanics described here are ported into it. These docs are written so an agent can tell, for every claim, whether it is decided, open, or rejected.
- **Fidelity rule:** if a statement is not in these docs, it is not part of the design. Where the source notes were ambiguous, the ambiguity is preserved and flagged rather than silently resolved.
- **Qualitative only:** no tuning numbers. The figures that do appear (cohort pops, the regiment size budget, movement-speed bands, "3–5 intrigue tokens", the ~1/3 autoresolve target, "10–15 minute" pacing targets, the "move 5" example regiment, the 600–3,000-individual test sweep) are the designer's own statements — directional intent, not balanced values. Do not treat them as final spec.

### Status markers used throughout

| Marker | Meaning |
| --- | --- |
| *(no marker)* | Decided — canon from the design notes. |
| **[OPEN → 07]** | Unresolved question, tracked in [07-open-questions.md](07-open-questions.md). Do not pick a side silently. |
| **[REJECTED]** | Explicitly rejected in the notes. Do not reintroduce. |
| **[SUPERSEDED]** | An earlier idea that a later decision replaced; kept for history. |
| *(working label)* | A convenience name introduced by this doc set, not by the designer. Rename freely. |

## Pitch

A real-time tactics game in the Total War mold, rendered entirely in Unicode glyphs. The classic chess pieces are unit classes: pawns are light infantry, rooks heavy infantry, knights cavalry, bishops ranged skirmishers. The king is the general the whole fight hangs on — the units in his regiment are heavy-pawn/light-rook equivalents — and the queen leads an elite cavalry regiment that can dominate the field.

Combat is deliberately low-lethality. Units in contact roll to hit with their skill against the enemy's, and hits mostly generate *pressure* rather than corpses. Pressure shoves formations around the field — cavalry shoving with momentum, heavy rooks resisting the shove — and only turns lethal at the extremes: a unit whose pressure gauge maxes out, or an army whose king has fallen. The battle layer resolves autobattler-like, with the player directing at the regiment level. The strategy layer is a Total War-style turn loop on a hex grid whose unique hooks are Debord-style lines of communication and *intrigues* — board-game mini-games (chess puzzles, Go life-and-death, dominoes, checkers) played for campaign bonuses.

Unlike classic chess, this is explicitly **not a perfect information game**: both sides can see each other's army makeup, but pre-battle deployment is Total War-style — each side places its cohorts inside a deployment zone, and the enemy army is revealed only at battle start. Vision is line-of-sight based at all times (→ 01 §9).

**Theme: "Chess is Timeless."** The roster is a pastiche of eras of warfare rather than a strictly medieval one: pawns are medieval infantry, bishops fire arquebuses, cannons belong to the enlightenment. Cavalry looks timeless because it *is* — and rooks carrying pikes are equally timeless, because cavalry has always needed an answer. The eras mix on purpose; the board is the constant. The bishops' arquebuses do mechanical work too: they show the player *why* the line-of-sight requirement exists, and make shots read as dramatic, deliberate events rather than weather (→ 01 §5).

## Design pillars

Each pillar traces directly to the notes; the linked docs elaborate.

1. **Push, don't shoot.** The core battle loop is a pushing game. Hits produce pressure; pressure moves formations; death is rare until pressure or the king says otherwise. (→ 01)
2. **The king is the game.** While kings live, armies hold. When a king is killed or captured, the morale system switches on for the slain king's army and the battle becomes a rout race. A kingless player can still win — but every second without their king is a massive disadvantage. (→ 01)
3. **Everything is a stance, nothing is a spell.** Unit abilities are stances with explicit trade-offs (double move, castle). No spells, no auras, no tech trees. (→ 01, 02)
4. **Emergent, diegetic tactics.** Flanking, combined arms, and scouting are consequences of the simulation — space, cohesion squeeze, lines of sight — not scripted bonuses. (→ 01)
5. **Board-game DNA.** Chess supplies the roster; Go, checkers, dominoes, and chess puzzles supply the intrigue mini-games; hand-authored province variants give the "board you assemble before play" feel. (→ 02, 04, 05)
6. **Spectacle scale in the engine.** The engine targets tens of thousands of battlefield entities as an upper limit. Design may pull back for fun; the spectacle stays available for those who seek it (and for trailers). (→ 06)
7. **Readable at a glance.** No hidden grind stats: pressure reads off the formation itself (the "cracking glass" effect) with an exact meter on select/hover; cohesion and casualties are visible in the formation; and with stamina gone there is no hidden decay stat — a unit's effectiveness needs no second panel to interpret. (→ 01 §2, 06 §3)

## The two layers

| | Battle layer (→ 01, 02) | Strategy layer (→ 03–05) |
| --- | --- | --- |
| Question it answers | Who wins this fight? | Who wins this match-sized campaign? |
| Scale | Cohorts fight (built of simulated individuals); the player commands cohorts on the field, regiments organize the army | Regiments, one per hex, no stacking |
| Core loop | Push, pressure, break the king | Recruit, promote, position on the LOC, pick battle hexes, play intrigues |
| Session target | ~10–15 minute battles | ~10–15 minute turns |

**The mover picks battles** is a load-bearing rule: one battle may be initiated per strategic turn, chosen by the player whose turn just ended — so a player can end up fighting **two battles per full turn** (one they initiate on their move, one initiated against them by the opponent's move). Accepted by design; it shapes relay-sniping economics (→ 03), battle assembly (→ 03), and intrigue pacing (→ 04).

## Non-goals and explicit rejections

- **No spells.** Abilities are stances with trade-offs. (→ 01)
- **No auras.** Too "magicy". (→ 01)
- **No tech trees.** Everything is available; the open questions are *how much* and *at what quality*, answered by recruitment, production, and intrigues. (→ 03, 04)
- **No shogi-style drops** (deploying held pieces mid-battle). A "win harder" mechanic. The shogi *glyphs* are still borrowed for barriers and walls. (→ 02)
- **No cannon screens.** Cannon fire is a discrete, high-impact, long-cooldown commitment; auto-fire is allowed but sloppy. (→ 01)
- **No grand campaign** — at least not yet (possibly an expac or sequel). The game ships as tightly designed, match-sized campaigns. (→ 05)
- **No stamina stat.** Superseded by pressure: a unit deliberately pulled off a fight recovers its pressure gauge instead. (→ 01)
- **No attack-speed drop.** Gone with stamina: cadence is steady and weight/weapon derived; effectiveness moves with cohesion and relative unit quality instead. (→ 01 §1)
- **No generated kings.** The old "every side gets a king before the battle" grant is removed: a king must be present in the army (fielded in command regiments) for a side to initiate a battle, and a kingless defender starts the battle with the no-king disadvantage. (→ 03 §5)
- **No procgen noise.** Strategy maps are randomized only within hand-authored boundaries. (→ 05)

## Glossary

Terms are used consistently across the doc set.

| Term | Meaning |
| --- | --- |
| Cohort | The player-facing battlefield unit, built of individuals — **80 per cohort at standard battle size** ("3 heavy knights and 3 light knights" = six cohorts). Cohorts fight, split, merge, and take orders directly (→ 01 §10); undersized cohorts still count as full ones against the regiment limit, which **rounds up** (→ 03 §2). |
| Cohesion | Per-formation measure of how well members conform to their desired formation positions. Grants a fighting bonus; drops when packed too tight (crowd crush) or spread too thin (scattered), under flank pressure, and when moving through other units. |
| Cohesion club | The units that benefit from cohesion — the non-momentum units (pawns, rooks, the king, and ranged infantry such as the bishop; the bishop's membership is explicitly confirmed in the notes; rook-bishop is a member by category). Excluded: all momentum users. |
| Cadence | How often a unit attacks. Weight-and-weapon derived, ordered by the ranged / melee / cavalry cadence ladders (→ 01 §1); constant during a fight — there is no attack-speed drop. |
| Command regiment | The dedicated regiment that fields a king (a king plus a few fighting cohorts); how kings are present in armies now that kings are not generated (→ 03 §5). |
| Cracking glass | The pressure display: the more pressure a regiment is under, the more visibly "cracked" it appears; the exact value sits behind a meter shown on select/hover (→ 01 §2, 06 §3). |
| Delegate | The skip option for an intrigue — the revision-3 notes call it **autoresolve**: take a lesser result without playing the mini-game, roughly **1/3 of what successful manual play would have yielded** (→ 04 §1, §6). |
| Deployment zone | The pre-battle staging area where each side places its cohorts Total War-style; the enemy's placement stays hidden until battle start, though army **makeup** is visible beforehand (→ 01 §9, 03 §4). |
| Diegetic | Emerging from the simulated world rather than from scripted bonuses (e.g., the flanking penalty arises from physical squeezing). |
| Dragoon | The knight-bishop fairy unit: ranged cavalry, the ultimate skirmisher (→ 02 §4). |
| Discovered attack | The pursuit toggle, inverted from Total War's "defensive mode": **on by default** — units automatically pursue routing and pressure-broken enemies; off means units stay put and do not even take the ground they push enemies off. Leaving it on is standard operating procedure (→ 01 §8). |
| En passant | The vulnerability attached to the pawn double-move stance: attacks against a double-moving pawn gain the **en passant bonus**, a pressure-per-attack modifier (→ 01 §1). Magnitude and window unspecified. **[OPEN → 07]** |
| Faction tint | A color applied to unit glyphs so players can tell sides apart (independent of the light/heavy glyph tier). |
| Fairy unit | A unit from fairy chess / chess variants: knight-rook (**Cataphract**), knight-bishop (**Dragoon**), knight-queen (**Amazon**), rook-bishop (**Grenadier**), knight-cannon (**Flying Artillery**); the elephant (chess-variant unit) is on the short list. |
| Fighting retreat | Deliberately giving ground to relieve pressure; a **toggleable stance** in which the unit moves backwards *faster*, risking being run off the field edge without support. Mainly protection for a losing unit, but it can be turned on proactively to bait a chase — e.g., a Cannae-style double envelopment (→ 01 §2, §8). |
| Grenadier | The rook-bishop fairy unit: the "flex" infantry — king-grade melee, a shot, an anti-cavalry bonus — whose **first melee attack of a battle deals extra pressure** (shock training and bomb-throwing), giving it a **one-per-battle momentum shock** where cavalry's is an all-game resource (→ 02 §4, 01 §2). Loses to the specialists in straight fights (weaker than equivalent-weight rooks in melee, less range than bishops) but **outright beats cavalry**, and wins the indirect matchups: **bishops in melee, rooks at range**. |
| Hammer and anvil | The combined-arms pattern the notes name: cavalry shoves with momentum, a supporting unit does the sustained pushing; unsupported cavalry gets pushed back. |
| Individual | The simulation-level entity — a single soldier, one ECS entity in the battle sim (→ 06 §1). Never commanded directly; a standard cohort contains 80 of them (→ 03 §2). |
| Intrigue | A board-game-inspired mini-game, played from a map token, that yields a campaign bonus. (→ 04) |
| King-death morale check | The moment a king is killed or captured: the slain king's **wing** starts rolling morale (in a single-king battle, the wing is the whole army); the winner's side never does. |
| Lethality check | The per-hit kill roll: scales off pressure per attack with two multipliers — low in normal fighting, high against a routing target (→ 01 §1). |
| LOC (line of communication) | The Debord-inspired movement network: a straight ray in six hex directions from the capital and from every relay; regiments move only on an active LOC or adjacent to a regiment that is. Campaign-map only — battle-map terrain never touches it; campaign-map **mountain hexes** and **hexes containing an enemy regiment** block rays (→ 03 §3). |
| Legion builder | The dedicated strategy-map UI for splitting, merging, promoting, and reassigning cohorts and regiments, with saved formations (→ 03 §2). |
| Momentum | Cavalry-style attack resource, derived from weight and movement speed in the moments leading up to an attack; spent by shoving, replenished by moving. |
| Mover picks battles | The battle-assembly rule: the player whose turn just ended chooses whether to fight, and where (→ 03 §4). |
| Muster pool | The holding area for cohorts too damaged to be battlefield-viable; new cohorts are formed from promotion, splitting, merging, and "recycling" (→ 03 §2). |
| No-king disadvantage | Starting a battle with no king on the field: the kingless rules apply from the first second (→ 01 §6, 03 §5). |
| Open ranks | Movement-system behavior letting friendly units pass through each other efficiently (movement through units costs cohesion at the point of movement). |
| Pressure | Accumulation placed on a unit by hits and ranged fire. Per-attack pressure is driven by the attacker's unit type, the target's unit type (the anti-cavalry bonus lives here), and modifiers (en passant, cannon vs castled rook). Below its weight-derived cap it shoves the unit around; at the cap, lethality turns up. Displayed via the cracking-glass effect and the hover meter (→ 01 §2). |
| Pressure break *(working label)* | The discrete event when a unit's pressure maxes out — "the lethality dial turns up": the unit now dies at the **vulnerable rate** and **gives ground rapidly** to recover pressure, dying where it stands only if surrounded. Explicitly conceived as a miniature version of the king-death morale check (→ 01 §2). |
| Promotion | Strategy-layer progression: every recruit arrives a light pawn and is upgraded via XP, equipment, and training into advanced or heavy units. (→ 03) |
| Regiment | The strategy-layer organization: a named group of cohorts within a **size budget of 16** (pawns cost 1 per cohort, the rook-tier units 4, kings/queens/amazons 8; mixed regiments allowed), one strategy hex, with a move rating equal to its slowest member's speed. Regiments split, merge, and reassign cohorts freely (→ 03 §2). |
| Relay | ⚐ light / ⚑ heavy strategic unit that extends the LOC with its own six-direction ray; on the battlefield, a low-weight pawn with cavalry movement, kept for vision. |
| Routing | Being pushed off the field edge. While the unit's king lives, off-map units **always return** (near their own king's map edge after a map-size-dependent delay). **True routs** — morale dropping to zero, possible only once the morale system is on (king death) — are signalled by the classic **white flash** and are one-way, with no possibility of return (→ 01 §6, §7). |
| Skill | The to-hit attribute of the original notes: units rolled to hit with their own skill against the enemy's. **[SUPERSEDED]** as a standalone stat — to-hit chance is driven by unit type, veterancy, and cohesion for both attacker and defender (→ 01 §1). |
| Seat order | Multiplayer turn order: games with **more than two players** are fully supported and proceed in seat order (→ 05 §1). |
| Stance | A unit ability with a built-in trade-off rather than a spell: pawn double move, rook castle, fighting retreat, discovered attack. |
| True rout | A morale rout: morale drops to zero, the unit flashes **white**, and it is gone for good — no possibility of return. Only possible once the morale system is on (after king death); before that, units make no morale checks at all (→ 01 §6). |
| Weight | A unit's heft: sets how much pressure it can absorb, how hard it is to push, its shove force and momentum, and how a hit's result scales against relative weight. |
| Vulnerable rate | The increased lethality rate applied to routing **and** pressure-broken units alike — both die at the same increased rate (→ 01 §1, §2). |
| Wing | The share of the army assigned to one king in a multi-king battle; that king's death rolls morale for the wing only. Regiments are assigned to wings at battle assembly; a regiment containing a king is always loyal to its own king — except the **two-king command regiment**, whose kings are each loyal only to themselves (→ 01 §6, 03 §4, §5). |

## Document map

| File | Contents |
| --- | --- |
| [00-overview.md](00-overview.md) | Pitch, pillars, non-goals, glossary (this file) |
| [01-battlefield-combat.md](01-battlefield-combat.md) | Combat resolution, pressure & shoving, momentum, cohesion, morale & king death, routing, ranged combat, stances, vision, command UX |
| [02-unit-roster.md](02-unit-roster.md) | Glyph conventions, every unit type, counter web, movement ratings, art debts |
| [03-strategy-map.md](03-strategy-map.md) | Regiments, cohorts & the size budget, LOC network, battle assembly & joining, kings, promotion economy, battle outcomes |
| [04-intrigues.md](04-intrigues.md) | Intrigue tokens, lifecycle, unit gating, delegate, canonical mini-games, ELO difficulty tuning |
| [05-campaigns.md](05-campaigns.md) | Match structure, factions & multiplayer, the six campaigns, provinces, scoring axes |
| [06-engine-tech.md](06-engine-tech.md) | bevy_ecs/Godot split, scale target, rendering, test scenario |
| [07-open-questions.md](07-open-questions.md) | Every unresolved question, plus the rejected / superseded / skipped record and the revision-3 resolutions |
| [08-music-design.md](08-music-design.md) | Audio direction: the licensed track kit organized by game moment, licensing and credit rules, SFX policy |
| [09-revision-3-changelog.md](09-revision-3-changelog.md) | What revision 3 changed, per doc, and the new questions it raised |

## How to use this bible (for coding agents)

1. Before implementing any system, read its doc **and** the relevant section of [07-open-questions.md](07-open-questions.md). Anything marked **[OPEN]** is undecided — surface the gap rather than choosing silently.
2. Never reintroduce anything in the rejected / superseded / skipped lists (→ 07).
3. Never invent tuning numbers; the doc set is qualitative by design.
4. **Cohorts are the player-facing battlefield unit; individuals are the simulation detail; regiments organize armies on the strategy map** (→ 03 §2, 06 §1). The pre-revision-3 claim that "the regiment is the player-facing abstraction" is corrected (→ 07 §10).

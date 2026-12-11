# 09 — Revision 3 Changelog

What the third brainstorming round changed, per doc. Canon lives in the docs themselves; this file is the traceability record. Resolved former open questions are also listed in [07 §11](07-open-questions.md).

## 00 — Overview

- Added the Revision 3 header note and updated the doc map (including this file).
- Pitch: added the explicit **not-a-perfect-information-game** statement (makeup visible, deployment hidden, LOS-based vision at all times).
- Glossary: corrected **Cohort** (player-facing battlefield unit, 80 individuals) and **Regiment** (strategy-layer organization, 16-point size budget); added **Individual, Vulnerable rate, True rout, Discovered attack, Muster pool, Legion builder, Deployment zone, Seat order**; updated **Delegate** (~1/3), **Pressure break** (give-ground), **Fighting retreat** (toggle + baiting), **Routing** (white flash / no return), **Grenadier** (matchups), **Wing** (two-king exception), **LOC** (campaign-map only, blockers).
- "How to use this bible" item 4 rewritten per the designer's explicit correction: **cohorts are the player-facing unit size; individuals are the simulation detail** — the old "regiment is the player-facing abstraction" claim is retracted (recorded in 07 §10).
- Two-layers table: battle-layer command is now at cohort level.

## 01 — Battlefield Combat

- §1: command level corrected to cohorts; lethality's high multiplier renamed the **vulnerable rate** and extended to pressure-broken units.
- §2: pressure break now specifies behavior — **give ground rapidly, die where it stands only if surrounded**, dying at the vulnerable rate; fighting retreat marked a **toggleable stance** with the proactive **Cannae-bait** use; cracking-glass **audio confirmed**; grenadier shock is **one per battle**.
- §5: firing into pressure-broken units shares the routers' vulnerable rate.
- §6: **no morale checks at all before king death**; true routs = morale zero = **white flash, one-way**; two-king loyalty exception and the bluff; no-king disadvantage's no-returns half confirmed.
- §7: off-map units **always return while the king lives**; true rout exception spelled out.
- §8: new **discovered attack** stance (pursuit toggle, on by default, ground-taking dependency).
- §9: army-makeup visibility, TW-style deployment zones, LOS-based vision at all times, tabletop-legible terrain (forests slow, mountains/rivers impassable), destructible treelines under bishop fire.
- §10 (new): the **"Rome: Total War remastered"** command UX — the full key list.

## 02 — Unit Roster

- §2: king row gains the two-king special case and its size-8 budget cost.
- §4: grenadier row gains the full matchup profile (loses straight fights to specialists, outright beats cavalry, beats bishops in melee / rooks at range, one momentum shock per battle); elephant gains size 4 and the 5/4 speed reading.
- §7: counter web updated with the grenadier-vs-specialist detail.
- §9 (new): the **bumped movement-speed table** — cavalry 6/5/4, infantry 4/3, cannons 5/4/3 — with the elephants-in-two-bands and kings-missing flags.

## 03 — Strategy Map

- §2: the **16-point size budget** (sizes 1/4/8, mixed regiments), **80-individual cohort pops** with the rounding-up rule, free split/merge/reassignment, the **muster pool**, "recycling", the **legion builder**, the bumped speed ladder with the slowest-member rule, individual-level progression with the combined-arms conversion example. The "player deals with regiments only" bullet marked **[SUPERSEDED]**.
- §3: LOC **resolved to campaign-map only**; mountain hexes and enemy-occupied hexes block rays; rivers don't (battle-map terrain).
- §4: joining is **linear — six rays from the battle square plus movement range** (radial reading superseded); deployment-zone bullet added; wing-assignment bullet notes the two-king exception.
- §5: **two kings in one regiment** — independent loyalty, the "show the uncommanded king" bluff.
- §6: recruitment/promotion counted at the individual level.
- §8 (new): **battle outcomes** — targeted-square regiments destroyed outright, contributors keep damage, the attacker/defender asymmetry, the pawn-regiments-in-front doctrine, and the AI's no-mop-up merge-and-rebuild policy.

## 04 — Intrigues

- §1: delegation (= **autoresolve**) quantified at roughly **1/3 of successful manual play**.
- §6 (new): **ELO difficulty tuning** — puzzles tuned to specific ELOs, difficulty scaled by scenario / reward / turn number, the campaign 1 → 5 onboarding arc.

## 05 — Campaigns

- §1: **five factions**; **multiplayer beyond two players in seat order**.
- §2: campaign 1 marked the onboarding campaign (easy puzzles); campaign 5 gains its intent — not everyone starts at war, **intrigue outcomes determine when wars start and who allies with whom**.

## 06 — Engine & Technology

- §1: **bevy_ecs = battle simulation, Godot = everything else** (SFX Godot-driven); the command-abstraction claim corrected to cohorts-facing; the **JavaScript-prototype test scenario** documented (chess match, bumpy field, water and mountains; 8 pawn cohorts + 2 rook/knight/bishop + queen + king per side; 600–3,000-individual cohort-size sweep; validated abandoning JS).
- §2: the test sweep as the pipeline benchmark; 80 per cohort.
- §3: glyph-driven, player-responsive terrain (destructible trees).
- §4: determinism now load-bearing (multiplayer confirmed); Godot↔bevy_ecs boundary and procedural-SFX scope added as open items.

## 07 — Open Questions, Rejected & Superseded

- §1: pressure-broken lethality resolved (vulnerable rate); morale tests re-scoped to post-king-death; pre-king-death morale removed (resolved); no-king bundle and wing routing narrowed to their remaining unknowns; new items: pressure-break give-ground specifics, two-king loyalty mechanics, command visibility, battle-joining ray details, battle-command UX details.
- §2: regiment sizes resolved; elephant sizing/speed noted; kings' speed band new; king cohort and command-regiment entries updated; legions split from the legion builder.
- §3: LOC interactions removed (resolved); visibility and delegation updated; new items: deployment zones, muster pool & recycling, **size budget vs the old 3+3-knight / Guilded Cheeses examples** (24 of 16 — flagged, needs a decision).
- §4: ELO puzzle sources new. §5: five-faction identities and multiplayer details new. §6: determinism re-scoped; Godot boundary and procedural SFX new.
- §10: five new superseded entries (regiment-facing claim, regiments-only command, radial joining, old speed sketch, unspecified delegate result).
- §11 (new): the full resolution record for revision 3.

## 08 — Music Design

- §9 (new): the **SFX policy** — glass-crack audio yes (procedural first, else sourced), generated-where-possible/OGG-where-necessary, Godot-driven.

## New open questions raised by this round

1. Pressure-break give-ground specifics (speed, recovery curve, "surrounded" definition).
2. Two-king loyalty mechanics for wing morale rolls.
3. Whether wing/command assignment is always visible to the opponent.
4. Whether joining rays are blocked by mountain/enemy hexes like LOC rays; whether adjacent-to-ray hexes count.
5. Deployment-zone size/shape/placement constraints.
6. "Recycling" definition; muster-pool storage/rebuild rules.
7. The size-budget clash with the "3+3 knights" / Guilded Cheeses examples.
8. Elephants listed in both speed bands (light/heavy reading proposed); kings missing from the speed lists.
9. Whether "autoresolve" is exactly the delegate mechanic; ELO puzzle sources.
10. Faction identities beyond the count; multiplayer resolution details.
11. The Godot ↔ bevy_ecs boundary; procedural-SFX scope.
12. Split-control selection semantics; front/formation interaction.

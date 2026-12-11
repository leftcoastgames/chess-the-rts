# 03 — Strategy Map

Battlefield rules: [01-battlefield-combat.md](01-battlefield-combat.md). Roster: [02-unit-roster.md](02-unit-roster.md). Intrigues: [04-intrigues.md](04-intrigues.md). Campaigns: [05-campaigns.md](05-campaigns.md). Open items: [07-open-questions.md](07-open-questions.md).

## 1. Overview

- Between battles, the game plays out a **Total War-style strategic turn** on a **hex grid**: recruit units, level them up, move armies.
- **Match-sized, not a grand campaign:** a series of tightly designed campaigns (→ 05); in every campaign the player can elect to play as either side.
- **The mover picks battles.** One battle may be initiated per strategic turn — chosen by **the player whose turn just ended**. A player can therefore end up fighting **two battles per full turn cycle**: one they initiate after their own move, one initiated against them by the opponent's move. That is accepted — Total War runs far more battles per turn than this, and this game will *read* as having fewer, because players are directed toward intrigues (→ 04). This rule shapes battle assembly (§4), relay sniping (§3), and intrigue pacing (→ 04).

## 2. Regiments and cohorts

- Armies are organized into **regiments**; each regiment contains **cohorts** (the player-facing battlefield units, built of simulated individuals), and has a **fielded number of cohorts** plus a **movement rating in hexes**.
- **One regiment per hex; no stacking.** Consequence: **the limit on cohorts per single regiment is a vital balancing lever** — it is how the design controls local force density.
- **The size budget.** Every unit type has a **size per cohort**, and a regiment holds a budget of **16**:
  - **Pawns are size 1** — pawn regiments stack up to **16 cohorts**;
  - The **rook-tier units** — rooks, bishops, knights, grenadiers, relays, dragoons, cataphracts, cannons, flying artillery, elephants — are **size 4** (up to four cohorts);
  - **Kings, queens, and amazons are size 8** (up to two).
  - **Mixed regiments are possible**: the notes' example is 1 king (8) + 1 rook (4) + 4 pawns (4×1) = a full budget of 16.
- **Cohort pops.** A cohort is **80 individuals at standard battle size**. The player can split and merge freely, but **80 troops counts as one full cohort** against the regiment limit, and the limit **rounds up** — undersized cohorts can't cheese the density cap.
- **Free reorganization.** Regiments can be **split and grouped at will**, and **cohorts freely split and reassigned**: units go to the **muster pool** when a cohort takes too much damage to be battlefield-viable, and new cohorts are formed from a combination of **promotion, splitting, merging, and "recycling"** (recycling's exact definition is **[OPEN → 07]**). The **legion builder** — a dedicated UI — keeps this snappy while letting the player organize the army however they want and **save specific formations** for later.
- **Composition drives the move rating — at the speed of the slowest member.** Unit speeds were **bumped** in revision 3 (full table → 02 §9): **cavalry 6 / 5 / 4**, **infantry 4 (light) / 3 (heavy)**, **cannons 5 (light flying) / 4 (heavy flying, light foot) / 3 (heavy foot)**. The stated intent: artillery keeps up with the infantry it supports, and flying artillery deploys alongside cavalry.
- **High-power units come in smaller regiments.** Fairy chess units (→ 02 §4) field as small regiments within the size budget. Given the battle-assembly limits, the player is in some cases making a distinct choice between, e.g., **3 dragoons *or* 3 light knights + 3 heavy knights**. *(Tension: under the size budget those six knight cohorts would cost 24 of 16 — the example predates the budget; **[OPEN → 07]**)*
- **Example from the notes:** the **"Guilded Cheeses"**, a cavalry regiment containing **3 heavy knights and 3 light knights**, gets **"move 5"** as a stat — the slowest member (heavy knights, 5) sets it. It can join any battle that starts on one of the six joining rays within 5 hexes (§4). *(Same budget tension as above — **[OPEN → 07]**.)*
- **Legions** are mentioned (relay-integrated "full size regiments and legions", §3); their exact definition relative to regiments is unspecified **[OPEN → 07]** — the **legion builder** UI is specified, the unit concept is not.
- **Command regiments** are the dedicated regiments that field kings — a king plus a few fighting cohorts (§5). A **two-king command regiment** is a legal special case (§5, → 01 §6).
- **Individual-level progression.** Recruitment and promotion are counted at the **individual** level, and the player's regiments **sort themselves out based on their composition** — the notes' example: a regiment of 6 light pawns that receives equipment or training could turn into **bishops, cavalry, rooks, or a self-contained combined-arms force with a little of everything**. How to spend experience and production is the player's choice (§6).
- **[SUPERSEDED]** "The player deals with regiments only on the battlefield" → the player commands **cohorts** directly in battle — fronts, splits, merges, groups (→ 01 §10). Regiments organize armies on the strategy map (→ 07 §10).

## 3. Lines of communication (LOC)

- Borrowed from **Guy Debord's *Le Jeu de la Guerre*** (the designer knows it well: they wrote **pykrieg**, a Python version of it). The headline mechanic is **lines of communication** — you can only move a unit if it is connected back to your home base.
- Network rules on the hex map:
  - Your **capital city shoots a straight line in six directions**.
  - Every **relay** (⚐ / ⚑) **shoots a straight line in six directions from wherever it is**.
  - To move, a regiment must **be on an active LOC, or adjacent to another regiment that is**.
- This makes **relay placement the campaign's positional game**. Relays can be a **small number of isolated pieces** on the command map, or **fully integrated as cohorts** of full-size regiments and legions — more protected but more expensive; also a lever to distinguish army types (→ 02 §5).
- **Rays and the map.** The LOC network lives on the **campaign map only** — it is **not live on the battle map**, so battle-map terrain like rivers never touches it. On the campaign map, **impassable hexes block rays**: **mountain hexes** and **hexes containing an enemy regiment** (resolved in revision 3, → 07 §11).
- **[OPEN → 07]** What destroying a relay does to its ray; relay build/cost rules.

## 4. Battle assembly

- **The player whose turn just ended makes the choice.** After their move, if they want to fight, they **pick any hex on the board**; **all of their regiments that can join do so** — and vice versa for the enemy side.
- **Joining is linear, not radial — the same geometry as the LOC rays** (resolved in revision 3; the earlier radial "within movement distance" reading is recorded in 07 §10): **six straight lines run from the targeted battle square**, and a regiment **joins if it falls along one of those lines *and* has the movement range necessary**.
- Battles are therefore **meeting engagements** whose participant list is the set of regiments that can reach the chosen hex along its six rays.
- **Deployment.** After assembly, pre-battle deployment is **Total War-style**: each side places its **cohorts** within a **deployment zone**, and the **enemy army is revealed on battle start**. Army *makeup* is visible beforehand (→ 01 §9) — the game is explicitly **not a perfect information game**.
- **Wing assignment.** When initiating a battle with multiple kings, the initiator **assigns regiments to wings** (→ 01 §6). The **default — and the CPU player's preference — is to divide the numbers evenly** between kings; stacking every regiment into a single king's wing is the player's prerogative. A regiment that **contains a king is always loyal to that specific king** and cannot be assigned elsewhere — except the **two-king command regiment**, whose kings are each loyal only to themselves and which enables the assign-everyone-then-show-the-empty-king bluff (→ 01 §6, §5).
- **Relay sniping** (§1) has a direct tactical consequence: **sniping a relay costs you your battle initiation for the turn** — the sniping player must go out of their way to set it up with their own relays and then forgo the offensive, so the tactic is viable only if it extracts real value (→ 02 §5).

## 5. Kings before every battle

- **Kings are never generated.** The old grant — "each side always gets a king before the battle, kingless sides receive a light king" — is **[SUPERSEDED]**: no king appears that the army did not bring.
- **A side needs at least one king present to initiate a battle.** The initiator's participating regiments must contain a king.
- **Fighting a kingless opponent is the point.** If the player initiates a battle where the opponent has no king among their joining regiments, the opponent **starts the battle with the no-king disadvantage** (→ 01 §6) — the whole "every second without their king is a massive disadvantage" state, from the first second. **Finding openings on the campaign map where the opponent's leadership is not present is a big part of the game.**
- **Kings are fielded in command regiments** — a king plus a few fighting cohorts — which makes kings a somewhat common unit. That is fine: kings are a cornerstone of the mechanics, and it is a natural extension of the "lines of communication" theme. **Your army doesn't just need comms, it also needs agitation** — *very* Situationist (the LOC game is Debord; the kings are the agitation that keeps it alive).
- **Multi-king battles** are expected, and are handled by **wings**: each king is assigned an equal share of units, and each king's death rolls morale for their wing only (→ 01 §6). Wing assignment happens at battle assembly (§4).
- **Two kings in a single (command) regiment** is a special case: **both are loyal only to themselves, so neither breaks if the other does** (→ 01 §6). When the regiment joins a battle, its side's regiments can be assigned to **either** king — setting up the bluff play: **assign everyone in the battle to a single king, then "show" the one that isn't in command of anybody**.
- **[OPEN → 07]** What differentiates **light and heavy kings** now that none are granted (command-regiment quality, veterancy, equipment — the melee ladder still lists both tiers, → 01 §1); command-regiment composition specifics; whether the defending side assigns its own wings when it did not initiate.

## 6. The promotion economy (pawn promotion)

- The strategy map is where **"pawn promotion" plays out**:
  - **Every soldier the player recruits arrives as a "light pawn"**, and must be upgraded via **XP and equipment** to an advanced unit type or a heavy variant.
  - The quality of the player's **recruitment** determines **how many recruits they see**.
  - The quality of their **production** gates **what they can do with them**.
  - Either **experience or training** — training via intrigues (e.g., the checkers puzzle, → 04 §4) — **unlocks their potential**.
- This replaces a tech tree entirely: **everything is available; the questions are how much, and at what quality** — and both are answered by recruitment, production, and intrigues. **[REJECTED]** Tech trees, auras.
- **Counted at the individual level** (revision 3): recruitment and promotion are individual-level, and regiments sort themselves out from their composition — a 6-light-pawn regiment given equipment or training can become bishops, cavalry, rooks, or a combined-arms mix (§2).

## 7. Scenario power levers

- The cohort-limit and composition system doubles as the **scenario author's lever**: an invading **high-tech** force is made up of many high-power units, while a defending **low-tech** force makes do with a **higher number of lower-powered units** — "the dialectic between the two armies being the entire identity of the scenario" (→ 05, campaign 4).

## 8. Battle outcomes on the campaign map

- **Winning an attack:** the defeated side's **regiments in the targeted square are destroyed outright**. All regiments that **contributed** to the battle — either side — **keep the damage they took** on the battle map.
- **The attacker/defender asymmetry.** If the **defender wins**, the attacker **doesn't see an outright loss in the same way** — an **attacker advantage**. It is countered by the inherent **defender advantage**: the targeted hex is most likely **closer to the rest of the defender's armies** than to the attackers', and linear joining (§4) makes defenders easier to reinforce.
- **Strategic doctrine:** on the strategy map you want to keep **pawn regiments in front to take the damage of lost battles**, supported by your other regiments **behind and around them**.
- **The AI avoids mop-up farms.** It is specifically designed **not to feed the player lots of small lame "mop-up" battles**: after a loss it **merges and rebuilds** its forces as much as it can, **yielding ground if necessary**, so that it is properly dangerous at the next clash.

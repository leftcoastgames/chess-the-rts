# 03 — Strategy Map

Battlefield rules: [01-battlefield-combat.md](01-battlefield-combat.md). Roster: [02-unit-roster.md](02-unit-roster.md). Intrigues: [04-intrigues.md](04-intrigues.md). Campaigns: [05-campaigns.md](05-campaigns.md). Open items: [07-open-questions.md](07-open-questions.md).

## 1. Overview

- Between battles, the game plays out a **Total War-style strategic turn** on a **hex grid**: recruit units, level them up, move armies.
- **Match-sized, not a grand campaign:** a series of tightly designed campaigns (→ 05); in every campaign the player can elect to play as either side.
- **The mover picks battles.** One battle may be initiated per strategic turn — chosen by **the player whose turn just ended**. A player can therefore end up fighting **two battles per full turn cycle**: one they initiate after their own move, one initiated against them by the opponent's move. That is accepted — Total War runs far more battles per turn than this, and this game will *read* as having fewer, because players are directed toward intrigues (→ 04). This rule shapes battle assembly (§4), relay sniping (§3), and intrigue pacing (→ 04).

## 2. Regiments and cohorts

- Armies are organized into **regiments**; each regiment contains **cohorts** (the individual soldier units), and has a **fielded number of cohorts** plus a **movement rating in hexes**.
- **One regiment per hex; no stacking.** Consequence: **the limit on cohorts per single regiment is a vital balancing lever** — it is how the design controls local force density.
- **Composition drives the move rating.** Example from the notes: the **"Guilded Cheeses"**, a cavalry regiment containing **3 heavy knights and 3 light knights**, gets **"move 5"** as a stat — it can join any battle that starts within 5 hexes of itself.
- **High-power units come in smaller regiments.** Fairy chess units (→ 02 §4) most likely field as small regiments. Given the battle-assembly limits, the player is in some cases making a distinct choice between, e.g., **3 dragoons *or* 3 light knights + 3 heavy knights**.
- **Legions** are mentioned (relay-integrated "full size regiments and legions", §3); their exact definition relative to regiments is unspecified **[OPEN → 07]**.
- **Command regiments** are the dedicated regiments that field kings — a king plus a few fighting cohorts (§5).
- The player deals with **regiments only** on the battlefield; cohorts fight but are not directly ordered (→ 01, 06).

## 3. Lines of communication (LOC)

- Borrowed from **Guy Debord's *Le Jeu de la Guerre*** (the designer knows it well: they wrote **pykrieg**, a Python version of it). The headline mechanic is **lines of communication** — you can only move a unit if it is connected back to your home base.
- Network rules on the hex map:
  - Your **capital city shoots a straight line in six directions**.
  - Every **relay** (⚐ / ⚑) **shoots a straight line in six directions from wherever it is**.
  - To move, a regiment must **be on an active LOC, or adjacent to another regiment that is**.
- This makes **relay placement the campaign's positional game**. Relays can be a **small number of isolated pieces** on the command map, or **fully integrated as cohorts** of full-size regiments and legions — more protected but more expensive; also a lever to distinguish army types (→ 02 §5).
- **[OPEN → 07]** What destroying a relay does to its ray; relay build/cost rules; whether terrain or enemies interact with rays beyond the Debord base rules.

## 4. Battle assembly

- **The player whose turn just ended makes the choice.** After their move, if they want to fight, they **pick any hex on the board**; **all of their regiments within movement distance of that hex join the battle** — and vice versa for the enemy side.
- Battles are therefore **meeting engagements** whose participant list is the set of regiments that can reach the chosen hex.
- **Wing assignment.** When initiating a battle with multiple kings, the initiator **assigns regiments to wings** (→ 01 §6). The **default — and the CPU player's preference — is to divide the numbers evenly** between kings; stacking every regiment into a single king's wing is the player's prerogative. A regiment that **contains a king is always loyal to that specific king** and cannot be assigned elsewhere.
- **Relay sniping** (§1) has a direct tactical consequence: **sniping a relay costs you your battle initiation for the turn** — the sniping player must go out of their way to set it up with their own relays and then forgo the offensive, so the tactic is viable only if it extracts real value (→ 02 §5).

## 5. Kings before every battle

- **Kings are never generated.** The old grant — "each side always gets a king before the battle, kingless sides receive a light king" — is **[SUPERSEDED]**: no king appears that the army did not bring.
- **A side needs at least one king present to initiate a battle.** The initiator's participating regiments must contain a king.
- **Fighting a kingless opponent is the point.** If the player initiates a battle where the opponent has no king among their joining regiments, the opponent **starts the battle with the no-king disadvantage** (→ 01 §6) — the whole "every second without their king is a massive disadvantage" state, from the first second. **Finding openings on the campaign map where the opponent's leadership is not present is a big part of the game.**
- **Kings are fielded in command regiments** — a king plus a few fighting cohorts — which makes kings a somewhat common unit. That is fine: kings are a cornerstone of the mechanics, and it is a natural extension of the "lines of communication" theme. **Your army doesn't just need comms, it also needs agitation** — *very* Situationist (the LOC game is Debord; the kings are the agitation that keeps it alive).
- **Multi-king battles** are expected, and are handled by **wings**: each king is assigned an equal share of units, and each king's death rolls morale for their wing only (→ 01 §6). Wing assignment happens at battle assembly (§4).
- **[OPEN → 07]** What differentiates **light and heavy kings** now that none are granted (command-regiment quality, veterancy, equipment — the melee ladder still lists both tiers, → 01 §1); command-regiment composition specifics; whether the defending side assigns its own wings when it did not initiate.

## 6. The promotion economy (pawn promotion)

- The strategy map is where **"pawn promotion" plays out**:
  - **Every soldier the player recruits arrives as a "light pawn"**, and must be upgraded via **XP and equipment** to an advanced unit type or a heavy variant.
  - The quality of the player's **recruitment** determines **how many recruits they see**.
  - The quality of their **production** gates **what they can do with them**.
  - Either **experience or training** — training via intrigues (e.g., the checkers puzzle, → 04 §4) — **unlocks their potential**.
- This replaces a tech tree entirely: **everything is available; the questions are how much, and at what quality** — and both are answered by recruitment, production, and intrigues. **[REJECTED]** Tech trees, auras.

## 7. Scenario power levers

- The cohort-limit and composition system doubles as the **scenario author's lever**: an invading **high-tech** force is made up of many high-power units, while a defending **low-tech** force makes do with a **higher number of lower-powered units** — "the dialectic between the two armies being the entire identity of the scenario" (→ 05, campaign 4).

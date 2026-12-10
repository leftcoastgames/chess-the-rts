# 03 — Strategy Map

Battlefield rules: [01-battlefield-combat.md](01-battlefield-combat.md). Roster: [02-unit-roster.md](02-unit-roster.md). Intrigues: [04-intrigues.md](04-intrigues.md). Campaigns: [05-campaigns.md](05-campaigns.md). Open items: [07-open-questions.md](07-open-questions.md).

## 1. Overview

- Between battles, the game plays out a **Total War-style strategic turn** on a **hex grid**: recruit units, level them up, move armies.
- **Match-sized, not a grand campaign:** a series of tightly designed campaigns (→ 05); in every campaign the player can elect to play as either side.
- **One battle per strategic turn.** When a battle is fought that turn, it is the only one. This rule shapes battle assembly (§4), relay sniping (§3), and intrigue pacing (→ 04).

## 2. Regiments and cohorts

- Armies are organized into **regiments**; each regiment contains **cohorts** (the individual soldier units), and has a **fielded number of cohorts** plus a **movement rating in hexes**.
- **One regiment per hex; no stacking.** Consequence: **the limit on cohorts per single regiment is a vital balancing lever** — it is how the design controls local force density.
- **Composition drives the move rating.** Example from the notes: the **"Guilded Cheeses"**, a cavalry regiment containing **3 heavy knights and 3 light knights**, gets **"move 5"** as a stat — it can join any battle that starts within 5 hexes of itself.
- **High-power units come in smaller regiments.** Fairy chess units (→ 02 §4) most likely field as small regiments. Given the battle-assembly limits, the player is in some cases making a distinct choice between, e.g., **3 knight-bishops *or* 3 light knights + 3 heavy knights**.
- **Legions** are mentioned (relay-integrated "full size regiments and legions", §3); their exact definition relative to regiments is unspecified **[OPEN → 07]**.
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

- At the end of a strategic turn, **if the player wants to fight a battle they pick any hex on the board**; **all of their regiments within movement distance of that hex join the battle** — and vice versa for the enemy side.
- Battles are therefore **meeting engagements** whose participant list is the set of regiments that can reach the chosen hex.
- **One battle per turn** (§1) has a direct tactical consequence: **sniping a relay costs you your attack for the turn** — the sniping player must go out of their way to set it up with their own relays and then forgo the offensive, so the tactic is viable only if it extracts real value (→ 02 §5).

## 5. Kings before every battle

- **Each side always gets a king before the battle**, whatever the map looks like:
  - A side that **started the battle with no king cohort in any of the fighting regiments** gets a **light king**.
  - Every **king-carrying regiment** in the fight contributes a **heavy king**, potentially with a **veterancy bonus or equipment bonus**.
- This **potentially creates multi-king battles**. How the king-death morale check (→ 01 §6) behaves when a side has several kings is unspecified **[OPEN → 07]**.

## 6. The promotion economy (pawn promotion)

- The strategy map is where **"pawn promotion" plays out**:
  - **Every soldier the player recruits arrives as a "light pawn"**, and must be upgraded via **XP and equipment** to an advanced unit type or a heavy variant.
  - The quality of the player's **recruitment** determines **how many recruits they see**.
  - The quality of their **production** gates **what they can do with them**.
  - Either **experience or training** — training via intrigues (e.g., the checkers puzzle, → 04 §4) — **unlocks their potential**.
- This replaces a tech tree entirely: **everything is available; the questions are how much, and at what quality** — and both are answered by recruitment, production, and intrigues. **[REJECTED]** Tech trees, auras.

## 7. Scenario power levers

- The cohort-limit and composition system doubles as the **scenario author's lever**: an invading **high-tech** force is made up of many high-power units, while a defending **low-tech** force makes do with a **higher number of lower-powered units** — "the dialectic between the two armies being the entire identity of the scenario" (→ 05, campaign 4).

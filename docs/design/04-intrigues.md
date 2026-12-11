# 04 — Intrigues

The strategy layer's unique gameplay hook: board-game mini-games played for campaign effect. Layer context: [03-strategy-map.md](03-strategy-map.md). Open items: [07-open-questions.md](07-open-questions.md).

## 1. Concept

- An **intrigue** plays out as a **short screen** where the player must solve **a capture puzzle or some other board-game-inspired action** in order to get a bonus on the campaign map.
- **Skippable by delegation:** the player may **delegate** any intrigue — the revision-3 notes call it **autoresolve** — which gives a **lesser result than actually playing it**: roughly **1/3 of what the player would have gotten from successful manual play**. Players who learn every contributing game get better results than those that don't.
- Intrigues are the game's entire "special content" layer — **no spells, no auras, no tech trees** (→ 00); the bonuses they grant are the only such lever, and they are board games, not magic.

## 2. Tokens on the map

- An **intrigue is a token that appears on the map**; the player plays it by **moving onto it with a relevant unit type** (§3).
- **Placement follows board conditions:**
  - **Safe parts of the map** host intrigues representing **army modernization and training, supply-chain maintenance**, etc.
  - **Dangerous parts of the map** host **scouting and spying opportunities**, etc.
- **Predictable spawning:** tokens **generate predictably based on board conditions**, so mindful players can **pre-position regiments** to catch a token on the first turn it's available.
- **Lifecycle:** a token **persists for a number of turns**; expiry is failure.
- **Failure consequences are type-based:** **most** failed intrigues just represent a lost opportunity, but **some are critical** and must be addressed before they expire or the player **suffers a major setback** — this setback is **clearly communicated to the player** in advance.
- **Load and pacing:** about **3–5 tokens active on the map at a time**. Playing all of them is about **5-ish minutes**, since they are intended to be short; with the rest of the strategy-map movement this pushes a full turn toward **10–15 minutes**, matching the intended **10–15 minute battle** pacing (→ 00).
- **[OPEN → 07]** Spawn-rate rules, token durations, the critical-intrigue catalog.

## 3. Unit-type gating

The required unit type is event-based (the gate references the moving force's composition):

| Intrigue flavor | Demands |
| --- | --- |
| Political | **King or queen** |
| Scouting / spying | **Knight or bishop** |
| Production; unrest pacification | **Pawns or bishops** |

## 4. Canonical mini-games (from the notes)

These four are explicitly designed examples; the full catalog is open **[OPEN → 07]**.

- **Chess capture puzzle — branching sacrifice.** A capture puzzle with **two solutions**: one where you **sacrifice a bishop**, one where you **sacrifice a rook**. **The effect of the intrigue is determined by which branch the player plays.**
- **Go life-or-death — city siege.** The siege resolves as a Go life-or-death puzzle: **make two eyes and your city holds out for another turn; prevent your opponent from doing so and you capture the city immediately.**
- **Dominoes — production line.** **The more you stack, the more you produce**, but **the quality of what you're producing is based in some way on the pips and colors that you match up**. Exact mapping unspecified **[OPEN → 07]**.
- **Checkers — training.** Pawns can gain XP via a checkers puzzle: **make a king within a certain number of turns** (→ 03 §6).

## 5. Design rules

- **Short and skilful:** intrigues are intended to be short (the notes budget ~5 minutes for playing all active tokens); mastery of the contributing games is rewarded, delegation keeps them optional.
- **Readable stakes:** critical intrigues announce their setback before expiry; ordinary intrigues failing costs only the missed opportunity.

## 6. Difficulty tuning (ELO)

- The intent: balance intrigues by **generating (or borrowing) puzzles tuned to specific ELOs**.
- Difficulty **scales up with the scenario, the intrigue's reward, and the turn number in the scenario**.
- **Onboarding arc:** players get onboarded by **easy puzzles in campaign 1**, and by **campaign 5** have advanced to harder ones (→ 05 §2).
- **[OPEN → 07]** Puzzle sources (generated vs borrowed) and the ELO pool; the reward-to-difficulty mapping. Whether "autoresolve" is exactly the delegate mechanic (they are read as the same here, §1) is unconfirmed.

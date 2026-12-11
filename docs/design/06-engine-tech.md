# 06 — Engine & Technology

Gameplay docs: [01](01-battlefield-combat.md)–[05](05-campaigns.md). Roster/rendering: [02-unit-roster.md](02-unit-roster.md). Open items: [07-open-questions.md](07-open-questions.md).

## 1. Architecture

- **bevy_ecs for the battle simulation, Godot for everything else** (resolved in revision 3): every battle entity goes into **bevy_ecs** and combat resolves from there; the rest of the game — including **SFX, which is Godot-driven** (→ 08 §9) — lives in **Godot**.
- **Cohorts are the player-facing unit; individuals are the simulation detail.** Individuals are the ECS entities; cohorts (80 individuals at standard battle size, → 03 §2) are what unit cards show and what the player commands (→ 01 §10). *(The pre-revision-3 claim that "the regiment is the command abstraction" is corrected — 07 §10.)*
- **Project status:** the prototype is currently being built in bevy_ecs. **Once the basics are working, the game mechanics in this doc set are ported into it.** These docs are written to be agent-implementable: decided vs. open vs. rejected is explicit everywhere (→ 00).
- **The test scenario.** The predecessor prototype was **JavaScript**; the test scenario currently under construction — first made in that JS prototype — is a **"chess match" on a bumpy field with water and mountains**: each side fields **8 pawn cohorts, 2 rooks, 2 knights, 2 bishops, 1 queen, 1 king**. **Cohort size is a testable variable**, producing test battles from **~600 to ~3,000 individuals** to exercise the pipeline — and the high-count runs **validated the decision to abandon JavaScript** at higher individual counts.

## 2. Scale target

- The stated ambition: **the upper limit is tens of thousands of units on the battlefield.**
- Honesty clause from the notes: **it might not be fun**, and the number may be pulled back in practice — but the designer wants that **spectacle available in the engine** for those who seek it (and for trailers).
- **Scale does not multiply danger.** Lethality is bounded by geometry — melee needs contact, ranged needs clear LOS — so every individual unit in a 20,000-strong line is subject to the same kills-per-second as in a small battle (→ 01 §1). Big battles are big, not meaningfully deadlier per unit.
- Design consequence: nothing in the mechanics docs may assume a small unit count; the regiment abstraction exists precisely so simulation scale stays invisible to the player (→ 03 §2).
- The test scenario's **600–3,000-individual sweep** (§1) is the current pipeline benchmark; standard battle size is **80 individuals per cohort** (→ 03 §2).

## 3. Rendering

- All battlefield units and props render as **Unicode characters** (→ 02 §1): light/heavy glyph pairs (white glyph = light, black glyph = heavy), faction tinting, and borrowed glyph sets (Xiangqi cannons, shogi pieces, suit symbols, hieroglyphs).
- **Terrain is glyph-driven the same way units are**, and some of it **responds to player actions** — bishops shooting into a treeline damage the trees too (→ 01 §9, 02 §6).
- **State is rendered on the formations themselves** (pillar 7, → 00):
  - **Pressure → the "cracking glass" effect:** the more pressure a regiment is under, the more visibly **cracked** it appears; the exact value sits behind a **meter shown on select/hover** (→ 01 §2).
  - **Cohesion and casualties are visible from the formation itself** — shape and completeness carry the information, not a panel.
- **Thematically, the pastiche is art direction** (→ 00): medieval pawns, arquebus-firing bishops (which make the LOS rule and each shot legible), enlightenment cannons, timeless cavalry, pike-wielding rooks.
- Several units need **custom glyphs/sprites** regardless (→ 02 §8).

## 4. Open technical questions

- **Simulation determinism.** Unaddressed in the notes — and now **load-bearing**: multiplayer with **more than two players in seat order** is confirmed support (→ 05 §1), so any netcode ambition leans on deterministic resolution. **[OPEN → 07]**
- **The Godot ↔ bevy_ecs boundary.** What exactly lives on each side of the split (§1), and how Godot-driven SFX stay in sync with the sim (→ 08 §9). **[OPEN → 07]**
- **Performance budget** for the tens-of-thousands target (entity layout, formation position solving at scale, pressure/push resolution); the 600–3,000-individual test sweep is the current data point (§1). **[OPEN → 07]**
- **Glyph rendering pipeline** (atlas or font rendering, tint application, zoom levels, field sizes). **[OPEN → 07]**
- **State-on-formation rendering**: the cracking-glass pressure effect, hover/select meters, and formation-based cohesion/casualty display (§3). **[OPEN → 07]**

# 06 — Engine & Technology

Gameplay docs: [01](01-battlefield-combat.md)–[05](05-campaigns.md). Roster/rendering: [02-unit-roster.md](02-unit-roster.md). Open items: [07-open-questions.md](07-open-questions.md).

## 1. Architecture

- **Bevy ECS:** every entity goes into **bevy-ecs**, and combat resolves from there.
- The **player only needs to deal with individual regiments** — the regiment is the command abstraction; cohorts are ECS entities underneath it (→ 03 §2).
- **Project status:** the prototype is currently being built in bevy-ecs. **Once the basics are working, the game mechanics in this doc set are ported into it.** These docs are written to be agent-implementable: decided vs. open vs. rejected is explicit everywhere (→ 00).

## 2. Scale target

- The stated ambition: **the upper limit is tens of thousands of units on the battlefield.**
- Honesty clause from the notes: **it might not be fun**, and the number may be pulled back in practice — but the designer wants that **spectacle available in the engine** for those who seek it (and for trailers).
- Design consequence: nothing in the mechanics docs may assume a small unit count; the regiment abstraction exists precisely so simulation scale stays invisible to the player (→ 03 §2).

## 3. Rendering

- All battlefield units and props render as **Unicode characters** (→ 02 §1): light/heavy glyph pairs (white glyph = light, black glyph = heavy), faction tinting, and borrowed glyph sets (Xiangqi cannons, shogi pieces, suit symbols, hieroglyphs).
- Several units need **custom glyphs/sprites** regardless (→ 02 §8).

## 4. Open technical questions

- **Simulation determinism.** Unaddressed in the notes; relevant for an autobattler-style resolver, and for any replay or multiplayer ambitions — which are themselves unaddressed. **[OPEN → 07]**
- **Performance budget** for the tens-of-thousands target (entity layout, formation position solving at scale, pressure/push resolution). **[OPEN → 07]**
- **Glyph rendering pipeline** (atlas or font rendering, tint application, zoom levels, field sizes). **[OPEN → 07]**

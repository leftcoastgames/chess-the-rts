# Project Brief — Chess: the RTS

> Distilled identity.  Canon: `docs/design/design.md`.  Rulings:
> `memory-bank/decision-log.md`.  This file answers "what is this?".

## What Chess: the RTS is

**Chess: the RTS** — chess armies fought as Total-War-style field battles.
Each side musters a full chess army as **sixteen equal cohorts** (8 pawn
cohorts in the front rank; rooks, knights, bishops, the king and the queen in
the back), marches them over a terrain field, and breaks the enemy's **morale**
until it routs.  Built on **Godot** (presentation) with a **Rust `bevy_ecs`
simulation core** (via GDExtension), ported from the measured JavaScript
prototype archived in `docs/reference/js-prototype/`.

## The roster (locked, from the prototype)

- **pawns** — numerous, cheap, the battle's filler · **bishops** — ranged ·
  **knights** — cavalry shock · **rooks** — heavy infantry, the grinding anvil ·
  **king** — a general worth 25 army morale while alive · **queen** — a combat
  general.  Light and heavy variants; armies are **red** (player, west) and
  **blue** (AI, east), point-symmetric like a real board (kings face kings).

## The three levels (locked, from the prototype)

| Level | Name | Scale | Cohort | Seed | Field |
|---|---|---|---|---|---|
| I | SKIRMISH | ~600 soldiers | 19 men | 20261205 | 75×50 |
| II | BATTLE | ~2,400 soldiers | 75 men | 77 | 75×75 |
| III | CARNAGE | ~15,000 soldiers | 469 men | 4242 | 144×100 |

## The pillars

1. **The chess muster is the army** — sixteen cohorts named after the board.
2. **Bodies are rigid** — an anchor pose and a fixed lattice; men keep their
   places; the block walks slower than its men so holding a slot never means
   running.
3. **Morale decides, not annihilation** — steady → wavering → routing.
4. **Terrain is a place** — forest slows, rock and water block, the field is
   generated per level with clean deployment bands.
5. **Determinism is sacred** — same seed, same battle; the core runs headless
   under `cargo test`.
6. **Measured tuning is the starting truth** — the prototype's constants carry
   over verbatim; every change after that is an experiment with a decision rule
   set beforehand, honestly reverted when unmet.

## Status

Repo founded 2026-12-07 (stack ruling D1).  The JS prototype is archived
reference (D3) — its movement/traffic/combat engine is being ported to Rust
plan by plan; see `docs/plans/` and `memory-bank/progress.md`.

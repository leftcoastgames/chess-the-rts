# System Patterns — how the pieces work

## The sim/view boundary

```
Godot (GDScript)  ──reads snapshots, sends orders──▶  SimHost (sim-gdext)
      ──owns──▶  SimWorld (sim-core, bevy_ecs)  ──reads──▶  sim-data (the ONE table)
```

- The view NEVER mutates sim state except through SimHost's API.
- sim-core NEVER imports godot (enforced by the gate's audit).
- f64 → f32 happens exactly once, in `member_positions()`.

## JS prototype → Rust port dictionary

| 03_sim.js / 03b_battle.js / 08_main.js | Rust |
|---|---|
| `Member` class fields | `Member` component (`member.rs`) |
| `Formation` class | `Formation` component (`formation.rs`) |
| `U.CONFIG` | `sim_data::cfg` constants |
| `U.TYPES` / `U.TERRAIN` / `U.SCENARIOS` | `sim_data::tables` |
| `mulberry32` | `sim_core::Mulberry32` (bit-exact, parity-pinned) |
| `SpatialGrid` | `sim_core::SpatialGrid` |
| `Game.frame`'s fixed-step loop | `SimWorld::step()` — the view accumulates dt |
| `Battle.update*` per-tick methods | systems in `systems.rs`, ordered in SimWorld's Schedule |

## Fixed-tick discipline

- 30 Hz (`cfg::SIM_HZ`); the view accumulates and calls `step()` whole times.
- System order IS the law: `update_bodies` writes `BodyPoses` →
  `members_seek_slots` reads them (write-before-read).

## Determinism checklist

1. same seed → same Mulberry32 sequence (pinned to JS vectors)
2. same spawn order (archetype iteration follows it)
3. single-threaded executor
4. no wall-clock reads in the core
5. f64 end to end (f32 at the boundary only)

## The muster (`chess_sides`)

16 cohorts a side: back rank a→h = rook, knight, bishop, **queen, king**,
bishop, knight, rook; front rank = 8 pawn cohorts.  Red runs
light-queenside/heavy-kingside; blue is mirrored, so the armies are
point-symmetric.  Scenarios scale men per cohort: 19 / 75 / 469.

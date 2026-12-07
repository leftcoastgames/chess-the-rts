# Project Map — what the code IS

Keep current on structural changes (CONVENTIONS §5).  Current at founding,
2026-12-07.

## Rust workspace (root `Cargo.toml`, edition 2024)

- `crates/sim-data` — pure data, zero dependencies
  - `src/config.rs` — `cfg` module: ~100 tuning constants (02_data.js port) +
    parity test
  - `src/tables.rs` — UnitType ×10, TerrainType ×5, CohBand ×4, Scenario ×3,
    `chess_sides()` + parity test
- `crates/sim-core` — bevy_ecs 0.20 + sim-data; `#![forbid(unsafe_code)]`
  - `src/math.rs` — F64x2 vector, `wrap_angle`
  - `src/rng.rs` — Mulberry32 (bit-exact 01_util.js port) + Node-vector parity
    tests
  - `src/grid.rs` — SpatialGrid uniform hash (insert / query_circle)
  - `src/member.rs` — Member component, MoraleState enum
  - `src/formation.rs` — Formation component + lattice geometry helpers
  - `src/systems.rs` — `update_bodies` (wheel/walk laws) →
    `members_seek_slots` (arrive law)
  - `src/world.rs` — SimWorld (World + single-threaded Schedule, 30 Hz),
    SimClock, BodyPoses resource, `demo()` muster
  - `tests/slice.rs` — determinism, muster count, arrival gates
- `crates/sim-gdext` — godot 0.5.6 (api-4-5) + sim-core; cdylib
  - `src/lib.rs` — ChessSimExtension entry + SimHost node (reset / step /
    tick / member_count / member_positions / mean_slot_dev)

## Godot 4.7 project (`godot/`)

- `project.godot` — main scene battle.tscn, 1920×1080 canvas_items/expand
- `bin/chess_sim.gdextension` — bridge wiring (compatibility_minimum 4.5);
  `bin/*.so` built, not committed
- `scenes/battle.tscn` — Node2D + Camera2D posed at (1200, 800) ×0.8
- `scripts/battle.gd` — fixed-step accumulator (30 Hz), snapshot draw
  (red/blue squares)

## Tools

- `tools/check.sh` — the gate · `tools/godot_headless.sh` — binary resolver

## Docs

- `README.md`, `CONVENTIONS.md`
- `memory-bank/`: projectbrief · techContext · decision-log · systemPatterns ·
  projectMap · activeContext · progress
- `docs/design/design.md` — the canon · `docs/design/music_notes.md` — curated
  music (unimplemented)
- `docs/plans/00–05` · `docs/dev_log.md`
- `docs/reference/js-prototype/` — archived prototype (11 sources, 2 build
  scripts, 3 built pages)
- `docs/reference/reports/turn4-final-report.md` — the prototype's final
  measured state

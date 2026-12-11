# Project Map — what the code IS

Keep current on structural changes (CONVENTIONS §5).  Refreshed at 02e,
2026-12-11.  (The generated per-item map lives in `docs/PROJECT_MAP.md` —
never hand-edited, written by `tools/projectmap.mjs`.)

## Rust workspace (root `Cargo.toml`, edition 2024)

- `crates/sim-data` — pure data, zero dependencies
  - `src/config.rs` — `cfg`: the tuning constants (02_data.js port) + parity test
  - `src/tables.rs` — UnitType ×10, TerrainType, CohBand, Scenario,
    `chess_sides()` + parity test
- `crates/sim-core` — bevy_ecs 0.20 + sim-data; `#![forbid(unsafe_code)]`
  - `src/battle.rs` — Battle (world + schedule), CoreState, the Formation /
    Member / Army structs, the muster (`muster_at`), the 02e merge/split,
    `preview_route`, `trace_hash`, the frame_gate pipeline
  - `src/lattice.rs` — recomputeStats, computeSlots, assignSlotsNearest /
    LeastWalking, redeal, adoptMembers, the order entries (order_move /
    order_stop / order_place), latticeFitsAt / fitLattice, the glide
  - `src/anchor.rs` — updateAnchor (goal selection, holdback, route review,
    the march/wheel law, arrival, dressing, the stall clock)
  - `src/movement.rs` — moveMember, integrate, lineWalkable, stamina
  - `src/contacts.rs` — resolveContacts (2 sweeps, right-of-way, sidestep)
  - `src/traffic.rs` — updateTraffic, laneRoom, yieldPoint (plan 01e)
  - `src/dress.rs` — dressNeeded / dressRanks (plan 01g)
  - `src/routes.rs` — planRoute, astar + buildPath, friendFees, work budget
  - `src/courses.rs` — the course builders (09_courses twins) + PARADE
  - `src/field.rs`, `src/terrain.rs`, `src/grid.rs`, `src/layout.rs`,
    `src/math.rs`, `src/rng.rs`, `src/names.rs`, `src/v8_trig.rs`,
    `src/view_terrain.rs` — field/clearance, terrain gen, spatial hash,
    deploy layout, F64x2, Mulberry32, DF names, the V8 trig port, the
    terrain mesh for the view
  - `tests/` — ref/replay/trace parity, bars, order_roundtrip (H_ORDER,
    PARADE_T30), formation_orders (02e: H_PLACE/H_MERGE/H_SPLIT), astar/trig/
    hypot/names parity, bench (D13), h2check
- `crates/sim-gdext` — godot 0.5.6 (api-4-5) + sim-core; cdylib
  - `src/lib.rs` — the SimHost node: reset / step / reads / orders
    (order_move, order_stop, order_place, merge, split, preview_route)

## Godot 4.7 project (`godot/`)

- `project.godot` — main scene battle_3d.tscn, 1920×1080
- `bin/chess_sim.gdextension` — bridge wiring (compatibility_minimum 4.5);
  `bin/*.so` built, not committed (a symlink into target by default)
- `scenes/battle_3d.tscn` — the 3D watch scene (terrain/water/members/
  cohort symbols/labels, camera rig, input controller, HUD)
- `scenes/hud.tscn`, `scenes/card.tscn`, `scenes/battle.tscn` (the 2D
  founding scene, kept)
- `scripts/` — battle_3d.gd (the scene driver), input_controller.gd
  (selection + the 06_input order flows: move/halt/front/merge/split),
  camera_rig.gd, hud.gd, palette.gd (D21), selection_visuals.gd,
  preview_visuals.gd, mesh_builder.gd, battle.gd
- `tests/` — smoke_courses.gd, smoke_orders.gd (ORDER/HUD/PREVIEW +
  MERGE/SPLIT/PLACE legs), bake_atlas.gd, bake_terrain.gd
- `shaders/billboard.gdshader`; `assets/` — the baked terrain + unit atlas

## Tools

- `tools/check.sh` — THE GATE · `godot_headless.sh` — binary resolver ·
  `demo.sh` / `build_demo.sh` — the editor demo · `bake_*.sh` — the terrain
  and atlas bakes · `projectmap.mjs` — the comment-law linter + PROJECT_MAP

## Docs

- `README.md`, `CONVENTIONS.md`
- `memory-bank/`: projectbrief · techContext · decision-log ·
  systemPatterns · projectMap · activeContext · progress
- `docs/design/` — the canon (00-09) + drill_handbook.md (the 02f design
  pass) + movement_pins.md (D19)
- `docs/plans/00–05` · `docs/dev_log.md` · `docs/PROJECT_MAP.md` (generated)
- `docs/reference/js-prototype/` — archived prototype (read-only) ·
  `docs/reference/reports/`

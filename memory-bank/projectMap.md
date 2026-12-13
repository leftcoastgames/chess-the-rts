# Project Map — what the code IS

Keep current on structural changes (CONVENTIONS §5).  Refreshed at 02e,
2026-12-11.  (The generated per-item map lives in `docs/PROJECT_MAP.md` —
never hand-edited, written by `tools/projectmap.mjs`.)

## Rust workspace (root `Cargo.toml`, edition 2024)

- `crates/sim-data` — pure data, zero dependencies
  - `src/config.rs` — `cfg`: the tuning constants (02_data.js port) + the D26 SPACE_* block + the P16 PASS_* block + parity test
  - `src/tables.rs` — UnitType ×10 (with the fixed `body_r`, D26), TerrainType, CohBand, Scenario, `chess_sides()` + parity test
- `crates/sim-core` — bevy_ecs 0.20 + sim-data; `#![forbid(unsafe_code)]`
  - `src/battle.rs` — Battle (world + schedule), CoreState (with the `movement_style` dial, D27), the Formation / Member / Army structs (Formation carries `drill_k` / `pass_k` / `pass_frame`), the muster (`muster_at`), the 02e merge/split, `preview_route`, `trace_hash`, the frame_gate pipeline, `update_cohesion` (shape-keeping, D27)
  - `src/lattice.rs` — recompute_stats, compute_slots / static_slots (the moving-anchor lattice law, D26), record_dest_slots, assign_slots_nearest, adopt_members, the order entries (order_move / order_stop / order_place), lattice_fits_at / fit_lattice / preview_place_shape
  - `src/anchor.rs` — update_anchor (goal selection, route review, the march with the GOVERNED creep, exact arrival) + the D27 slot-target style hook (`apply_style_slot_targets`)
  - `src/movement.rs` — move_member, integrate, line_walkable + the contact-marker decays (contact_t, D27)
  - `src/contacts.rs` — resolve_contacts (2 sweeps, right-of-way, sidestep) + the D26 press markers (contact_t / mover_t)
  - `src/styles.rs` — the movement-style dial (D27): the BASE / SWARM / GOVERNED / YIELD / DRILL / GOVDRILL slot-target laws
  - `src/passage.rs` — P16, the passage of lines (plan / lanes / march / close; the latched `PassFrame`)
  - `src/trials.rs` — the 28-course stress ladder × L1–L4 (`build_trial` / `setup_trial` / `window_ticks`)
  - `src/routes.rs` — plan_route, astar + build_path, work budget (the friend fees removed, D26)
  - `src/courses.rs` — the course builders (09_courses twins) + PARADE + LINE-UP, the `Watch`
  - `src/field.rs`, `src/terrain.rs`, `src/grid.rs`, `src/layout.rs`, `src/math.rs`, `src/rng.rs`, `src/names.rs`, `src/v8_trig.rs`, `src/view_terrain.rs` — field/clearance, terrain gen, spatial hash, deploy layout, F64x2, Mulberry32, DF names, the V8 trig port, the terrain mesh for the view
  - `tests/` — courses_gate (determinism × levels + the behavioral bars), line_up (the ball battery), contested_gate (the D26 option-A gate), movement_bench (the style bench + the determinism witness + the balls), order_roundtrip (H_ORDER, PARADE_T30), formation_orders (H_PLACE / H_MERGE / H_SPLIT), astar/trig/hypot/names natives, bench (D13), probe_* (env-gated diagnostics: PROBE_PASSAGE / PROBE_TRACE / PROBE_BALL / RUN_L4)
- `crates/sim-gdext` — godot 0.5.6 (api-4-5) + sim-core; cdylib
  - `src/lib.rs` — the SimHost node: reset / load_course / load_trial / trial_ids / trial_family / style_keys / set_style / style_key / step / reads / orders (order_move, order_stop, order_place, merge, split, preview_route)

## Godot 4.7 project (`godot/`)

- `project.godot` — main scene battle_3d.tscn, 1920×1080
- `bin/chess_sim.gdextension` — bridge wiring (compatibility_minimum 4.5);
  `bin/*.so` built, not committed (a symlink into target by default)
- `scenes/battle_3d.tscn` — the 3D watch scene (terrain/water/members/
  cohort symbols/labels, camera rig, input controller, HUD)
- `scenes/hud.tscn`, `scenes/card.tscn`, `scenes/battle.tscn` (the 2D
  founding scene, kept)
- `scripts/` — battle_3d.gd (the scene driver: terrain/water/members, the
  transport, the course + trial pickers and the **Style dial** — the
  movement model, D27), input_controller.gd (selection + the 06_input order
  flows: move/halt/front/merge/split), camera_rig.gd, hud.gd, palette.gd
  (D21), selection_visuals.gd, preview_visuals.gd, mesh_builder.gd,
  battle.gd
- `tests/` — smoke_courses.gd, smoke_orders.gd (ORDER/HUD/PREVIEW +
  MERGE/SPLIT/PLACE legs), smoke_trials.gd (the D27 viewer gate: 28 trials
  × 4 levels, the style dial round-trip + divergence, PARADE_T30),
  bake_atlas.gd, bake_terrain.gd
- `shaders/billboard.gdshader`; `assets/` — the baked terrain + unit atlas

## Tools

- `tools/check.sh` — THE GATE (fmt → comment law → clippy → tests →
  boundary audit → headless Godot: import, scene smoke, courses cycle,
  trials ladder, witnesses) · `tools/bench_report.py` — the movement bench's
  CSV → markdown report · `godot_headless.sh` — binary resolver ·
  `demo.sh` / `build_demo.sh` — the editor demo · `bake_*.sh` — the terrain
  and atlas bakes · `projectmap.mjs` — the comment-law linter + PROJECT_MAP

## Docs

- `README.md`, `CONVENTIONS.md`
- `memory-bank/`: projectbrief · techContext · decision-log ·
  systemPatterns · projectMap · activeContext · progress
- `docs/design/` — the canon (00-09) + drill_handbook.md (the 02f design
  pass, P16 implemented) + movement_styles.md (the D27 doctrine: the six
  styles, the trials ladder, the bench) + movement_pins.md (D19)
- `docs/plans/00–05` · `docs/dev_log.md` · `docs/PROJECT_MAP.md` (generated)
- `docs/reference/js-prototype/` — archived prototype (read-only) ·
  `docs/reference/reports/`

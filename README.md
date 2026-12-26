# chess-the-rts

**Chess: the RTS** — chess armies fought as Total-War-style field battles.
Every side musters a full chess army as sixteen cohorts (pawns, rooks, knights,
bishops, king, queen — light and heavy variants), marches them over a terrain
field, and grinds the enemy's morale until it routs.

[![Documentation Status](https://readthedocs.org/projects/chess-the-rts/badge/?version=latest)](https://chess-the-rts.readthedocs.io/en/latest/)

Status: experimental · the prototype — formations, morale, and the one-way sim boundary

Built on **Godot 4.8** with a **Rust simulation core on `bevy_ecs`** (via
GDExtension), ported from a JavaScript prototype whose lessons and measured
tuning live in `docs/reference/`.

Why ECS for an RTS: a full battle is thousands of independent movers —
formations, charges, morale breaks — and a deterministic ECS keeps every
one of them honest at a fixed 30 Hz while Godot only renders what the
camera sees.

## Architecture

```
┌────────────────────────── godot/ ──────────────────────────┐
│  Godot 4.8: rendering, input, HUD, audio, scenes (GDScript) │
│                    │  reads snapshots only                   │
┌────────────┴──────── sim-gdext (GDExtension bridge) ────────┐
│         SimHost node: reset(seed) · step() · positions      │
┌────────────┴──────── sim-core (bevy_ecs, no godot) ─────────┐
│  deterministic field battle: formations, members, movement, │
│  traffic, combat, morale — f64, fixed 30 Hz, seeded PRNG    │
┌──────────────────── sim-data (the ONE table) ───────────────┤
│  tuning constants · unit stats · terrain · scenarios        │
└─────────────────────────────────────────────────────────────┘
```

**The boundary law:** `sim-core` and `sim-data` depend only on `bevy_ecs` —
never on Godot.  The bridge is one-way.  Enforced by `tools/check.sh`.

## Quick start

```sh
# the gate — fmt, clippy, tests, boundary audit, headless Godot smoke:
./tools/check.sh

# the demo — build the bridge, then open the project in the Godot editor
# (via Godots); F5 runs the battle demo:
./tools/demo.sh

# after Rust changes — refresh the editor's library (or just `cargo build`):
./tools/build_demo.sh
```

The editor loads `godot/bin/libchess_sim.so`, a symlink into
`target/release` by default — **the demo runs the fast sim** (heavy jams
like FRIEND-LINE L3 dive ~10–20× on a debug build).  `tools/demo.sh --debug`
swaps in the debug build for fast Rust iteration; `tools/build_demo.sh`
rebuilds whichever is linked.  **Whatever is linked must be fresh** — a
stale `.so` silently runs old sim code against new expectations (the
D23 lesson: the smoke's view-path witnesses even self-confirm against
stale pins).  `tools/check.sh` builds whichever flavor the symlink names
(debug by default when the link is missing).  The demo (PARADE) shows two
Dwarf-Flavored-named pawn cohorts — heavy pawns parked on the road, light
pawns marching past them — as chess-glyph sprites on the terrain, with every
cohort's always-on card along the bottom of the screen (hover a card to
light its cohort up on the field).  The formation orders are live: **R-drag
draws a front line** the cohort walks onto and faces (zoomed in), **G
merges** the selection, **Alt+L-drag split-selects men** and any R-click /
R-drag order detaches them as a new cohort.
The **Style dropdown** in the top bar switches the movement model on the
live battle, mid-run — **SMOOTH** (D28/D33, the product's default march:
world-relative places, the two-orientation march, the governor, YIELD's
laws, the corridor law, the propagating bend — the doctrine lives in
`docs/design/movement_styles.md`) first, then BASE, SWARM, GOVERNED, YIELD,
DRILL, GOVDRILL (the reference exhibits) — and the course picker's second
section (behind the separator) loads the **trial ladder**: 35 stress
courses (solo marches, defiles including the diagonal, crossings,
overtakes, balls, swaps, the passage four, the turn trio) at levels 1–4 —
the movement test battery (`tests/movement_bench.rs`) made watchable.  Pick
a trial, turn the dial, compare the styles yourself.

## The Godot editor

- **Frame the battlefield:** select `EditorOverviewCamera` in the scene tree,
  press **Ctrl+0** (the editor view adopts that camera's framing).  It is
  scene data — re-pose it freely; the rig ignores it at runtime.
- **Frame any node:** select it and press **Z**.
- **WASD crawls?** While in freelook (holding RMB), **the scroll wheel changes
  the fly speed** — scroll up a few notches for this scene's scale (2800×1800
  px).  The base speed is also in Editor Settings → Editors → 3D →
  Viewport Navigation.
- **The scene camera (`CameraRig/Camera3D`) belongs to the game** — the rig
  poses it at runtime and ignores the editor.  Navigate with the editor's own
  camera; use the overview camera for framing.
- The terrain/water meshes are **baked** into `assets/terrain_default.res`
  (visible with no runtime code).  After terrain-math changes:
  `./tools/bake_terrain.sh`.

## Documentation map

| Document | What it is |
|---|---|
| `CONVENTIONS.md` | the rules — boundary law, determinism law, comment standards, AI guardrails |
| `memory-bank/projectbrief.md` | what this game is (distilled) |
| `memory-bank/techContext.md` | the locked stack, pins, tooling, environment |
| `memory-bank/decision-log.md` | every ruling, dated, with its why |
| `docs/design/design.md` | the design canon |
| `docs/design/movement_styles.md` | the six movement models, the trials ladder, P16 — the D27 doctrine |
| `docs/plans/` | numbered milestone plans |
| `docs/dev_log.md` | the session-by-session record |
| `docs/reference/js-prototype/` | **read-only archive** — the JS prototype, its build scripts and built pages |

## Status

Repo founded 2026-12-07.  Plan 01 (the byte-parity movement port) closed
and retired with D23 — the Rust sim is canonical.  D26 (offline turn 1)
replaced the ported traffic/dress machine with the ultra-simple
contact-physics baseline; D27 (offline turns 2–3) added the movement-style
dial (six slot-target laws), the 28-course trial ladder with its bench,
and P16 the passage of lines — all watchable in the Godot demo through the
Style dropdown.  Next: the drill handbook's scheduler and training mask
(02f), then combat/morale (plan 03) — see `docs/plans/` and
`docs/dev_log.md`.

## Credits

chess-the-rts is built by Corey Dunaway (corey@dunaway.io) — the Rust
port of the archived JS prototype; asset attribution lives in
[`LICENSE.ASSETS`](LICENSE.ASSETS). The fleet conventions live in the
[standards repo](https://github.com/leftcoastgames/standards).

## License

Code: GPL-3.0-or-later (`LICENSE`). Self-made assets: CC-BY-SA-4.0
(`LICENSE.ASSETS` — the attribution table).

# chess_the_rts

**Chess: the RTS** — chess armies fought as Total-War-style field battles.
Every side musters a full chess army as sixteen cohorts (pawns, rooks, knights,
bishops, king, queen — light and heavy variants), marches them over a terrain
field, and grinds the enemy's morale until it routs.

Built on **Godot 4.7** with a **Rust simulation core on `bevy_ecs`** (via
GDExtension), ported from a JavaScript prototype whose lessons and measured
tuning live in `docs/reference/`.

## Architecture

```
┌────────────────────────── godot/ ──────────────────────────┐
│  Godot 4.7: rendering, input, HUD, audio, scenes (GDScript) │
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

The editor loads `godot/bin/libchess_sim.so`, a symlink into `target/debug` —
so the editor always runs the latest build without any copying.  The demo
(GAP-WIDE level I) shows one red cohort of 19 pawns marching left-to-right
through the gap in the wall field; the terrain paints under it.

## Documentation map

| Document | What it is |
|---|---|
| `CONVENTIONS.md` | the rules — boundary law, determinism law, comment standards, AI guardrails |
| `memory-bank/projectbrief.md` | what this game is (distilled) |
| `memory-bank/techContext.md` | the locked stack, pins, tooling, environment |
| `memory-bank/decision-log.md` | every ruling, dated, with its why |
| `docs/design/design.md` | the design canon |
| `docs/plans/` | numbered milestone plans |
| `docs/dev_log.md` | the session-by-session record |
| `docs/reference/js-prototype/` | **read-only archive** — the JS prototype, its build scripts and built pages |

## Status

Repo founded 2026-12-07.  Sim skeleton green (deterministic movement slice);
the full port of the prototype's movement/traffic engine is plan 01 — see
`docs/plans/`.

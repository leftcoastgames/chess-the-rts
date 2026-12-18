# Contributing to chess-the-rts

The fleet contributor guide lives in the standards repo and applies here
unchanged:
[standards/templates/CONTRIBUTING.md](https://github.com/leftcoastgames/standards/blob/main/templates/CONTRIBUTING.md).

Short version: chess-the-rts sits in **archive mode** — read-only plus
housekeeping; changes need the human's go. Read
`docs/instructions.md` first (the laws: boundary, determinism, the ONE
table, the gate), ride a feature branch, use conventional commits, no
secrets.

Repo specifics:

- **Stack**: Rust workspace (`crates/sim-core`, `sim-data`,
  `sim-gdext`) + Godot 4.8 view under `godot/`; Node 24 runs the map
  generator (`tools/projectmap.mjs`).
- **The gate**: `./tools/check.sh` — fmt, the comment law, clippy
  `-D warnings`, tests, the boundary audit, and the headless Godot
  smoke. CI mirrors it with the import step.
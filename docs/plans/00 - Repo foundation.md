# Plan 00 — Repo foundation

**Goal:** the repo exists, builds, tests, gates and pushes — the working copy
becomes a project.

**Done:**

- archive sweep (prototype → `docs/reference/js-prototype/`), git founding,
  remotes, identity
- Rust workspace skeleton + Godot 4.7 project + gdext bridge + battle slice
- docs + memory-bank + CONVENTIONS + gate tooling

**Gate (decision rule set at founding):**

- `./tools/check.sh` green: fmt, clippy `-D warnings`, cargo tests (JS-parity
  RNG, table parity, same-seed-same-battle, arrival), boundary audit, headless
  Godot import + smoke
- both remotes carry the founding commits

**Out of scope:** any movement beyond the arrive law; combat; courses.

# Active Context — what we're doing now

## Current task

**Repo foundation** (plan 00) — nearly complete:

- ✅ archive sweep, git founding, remotes (gitea + github mirror), identity
- ✅ Rust workspace skeleton (sim-core / sim-data / sim-gdext)
- ✅ Godot 4.7 project + bridge + battle slice scene
- ✅ docs + memory-bank + CONVENTIONS + plans
- ✅ first full build + gate run — **GATE GREEN** (fmt, clippy, 12 tests,
  boundary audit, headless Godot smoke with the extension initialized)
- ✅ founding commits (3, `scope: description`) → pushed to gitea + github
  mirror

**Plan 00 is complete.**  Next: plan 01 — the movement & traffic port, with
the course harness reborn as cargo tests (GAP-WIDE first).


## Immediate next (plan 01 — sim-core port: movement & traffic)

1. Port 03_sim.js's movement faithfully: member velocity ramp (ACCEL/DECEL ×
   walk), the body's hold/stall laws (HOLD_MAX, STALL_CREEP/FREE), dressing.
2. Rebuild the course harness as data + tests: GAP-WIDE, GAP-NARROW, CHANNEL
   first (the prototype's 0/0 courses), with the prototype's bars.
3. Port `genTerrain` + `buildClearance` (02_data.js) with a parity test
   against the JS output for scenario-I's seed.

## Open questions

- None blocking.  FIELD's staggered starts / lane assignment stays a plan-05
  design question, per the turn-4 report.

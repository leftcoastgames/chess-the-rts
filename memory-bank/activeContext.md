# Active Context — what we're doing now

## Current task

**Plan 01 — the movement & traffic port** (in progress):

- ✅ **01a** — the reference harness + oracle traces + byte-exact
  field/terrain/layout/lattice ports (`tests/ref_parity.rs` green: 18 course
  layouts + 3 FIELD musters byte-exact against the live JS engine)
- 🔨 **01b** — men move: port `moveMember`, `integrate`, `resolveContacts`
  (03b 565–756, 1056–1222); first full JSONL trace parity on GAP-WIDE /
  GAP-NARROW L1+L2 (harness `--trace` mode is ready; per-tick FNV hash +
  member snapshots every 90 ticks)
- ⬜ 01c — updateAnchor (03_sim 960–1352): wheel/walk/hold/stall laws
- ⬜ 01d — routes: astar + fees + work budget (03b 1314–1693)
- ⬜ 01e — traffic: lanes/yield/follow/goal-wait (03b 757–1055)
- ⬜ 01f — passages: close-up/glide/redeal/assignment (03_sim 406–960)
- ⬜ 01g — the course bars gate + FIELD honest report

## Open questions

- None blocking.  FIELD's staggered starts / lane assignment stays a plan-05
  design question, per the turn-4 report.


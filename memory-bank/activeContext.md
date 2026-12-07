# Active Context — what we're doing now

## Current task

**Plan 01 — the movement & traffic port** (in progress):

- ✅ **01a** — reference harness + oracle traces + byte-exact
  field/terrain/layout/lattice ports (`tests/ref_parity.rs` green)
- ✅ **01b** — men move: `moveMember`/`integrate`/`resolveContacts`/stamina/
  `updateCohesion` ported; **state-replay parity green** — 9 fixtures
  (GAP-WIDE/NARROW × L1/L2 × mid-march K points), every member & formation
  field byte-exact after one live tick (`tests/replay_parity.rs`)
- 🔨 **01c** — the body moves: `updateAnchor` (03_sim 960–1352): wheel/walk/
  hold/stall laws, route pursue; then full-tick trace parity on the GAP
  courses (`--trace` mode, FNV hashes)
- ⬜ 01d — routes: astar + fees + work budget (03b 1314–1693)
- ⬜ 01e — traffic: lanes/yield/follow/goal-wait (03b 757–1055)
- ⬜ 01f — passages: close-up/glide/redeal/assignment (03_sim 406–960)
- ⬜ 01g — the course bars gate + FIELD honest report

## Open questions

- None blocking.  FIELD's staggered starts / lane assignment stays a plan-05
  design question, per the turn-4 report.


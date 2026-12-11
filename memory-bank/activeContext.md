# activeContext.md — the working state

**Session (2026-12-10, 02d-tweaks-3)**: the bake fix (a leftover 128-px atlas
was blitted with 256-px cells — half sprites; the baker now always creates a
fresh atlas and guards every cell's alpha bbox), the **global zoom band**
(all-or-nothing individual/cohort LOD from the camera's ppu, ±0.05
hysteresis — no more half-and-half screens), the **Backspace halt**
(`order_stop` — Rust-native, determinism + come-to-rest tests), the
**route-honest move preview** (Space hold: route polyline + lattice pips +
the curved facing arrowhead per ordered cohort; the selected cohorts'
hypothetical at half opacity — `preview_route` runs the REAL planner against
a snapshot and restores every byte, proven by the preview test in
order_roundtrip.rs), and the **tick-gated view rebuild** (the per-man pass
runs on tick/band/hover/selection changes, not per render frame).  The jam
probe: PARADE's overtake costs 0.02 ms/tick in release — the demo dive was
the debug .so + the old per-frame rebuild.  **GATE GREEN.**

**Next in the plan (D17, in order)**: **02e — the remaining formation
orders** (orderPlace/merge/split sim ports + R-drag frontage / G merge /
Alt-split; merge takes the larger's color_id per D21) — then 02f (the drill
handbook + URBAN course) and 02g (the batteries), then plan 03.  The 02f
design pass is open at `docs/design/drill_handbook.md`.

## Where the project is
Plan 01 (the movement port) is CLOSED: all 18 scripted course-level pairs run
1500-tick byte-exact parity against the live JS prototype (position hash h1,
full-state hash h2, watch reports), 27 replay fixtures byte-exact, and the
bars gate passes with every threshold cited to its JS reference. FIELD runs
as a standing-muster determinism smoke under RUN_FIELD=1 (morale/charges
neutralized — plan 03 owns them).

Plan 02a is UNDER WAY: the ECS migration under the D14 constitution
(byte-parity = diagnostic, behavior = the law). **Step A landed: every man is
his own bevy Entity** — and every fixture stayed byte-green through it.
**Step B landed: the dispatch batching** — the pair fetch state built once
post-muster (`pair_q`) + per-call slow-field arrays in contacts; L3 pure tick
24.6 → **10.7 ms** (3.1× under the 33 ms budget), traces/replays byte-green.
**Step C landed: formations as entities** (D10.1 complete — the cohort is the
command-level entity the player interfaces with) — perf-neutral
(~10.7–11.2 ms), all fixtures byte-green. **D15 locked:** individual units are
the contract; cohort-graduation of chosen mechanics is the first perf lever;
no contract-breaking pre-optimization.
**02a-2 stages 1–2 + Stage B landed: CoreState extracted; every phase is a
`(CoreState, World)` function; the pipeline runs as ONE exclusive bevy system
(frame_gate — the JS order inline, deterministic by construction).**  The
schedule-order bug (frame_tick after the movement gate — insertion-order
reliance) was found by the K30 replay and fixed by the single-system design.
**02a-3 landed: the parallel movement pass** — D16 (writes-self-only +
frozen formation view ⇒ thread-order-independent, proven by the traces),
multi_threaded + bevy_tasks, L3 **6.7 ms/tick** (from 10.7; baseline 4.1).
Stage B (the Schedule shell) is scoped in techContext: exclusive systems over
remove/insert CoreState, FrameInput, the .chain()ed JS order,
SingleThreadedExecutor; update() shrinks to resource-set + run.

## Just finished
- 02a-0: D10–D14 locked (constitution + every-man-an-entity revision), the
  bench (`RUN_BENCH=1`), SimHost rehomed onto the real engine.
- 02a-1 step A: the entity cut, all gates green; D13 delta recorded honestly.
- 02a-1 step B: `CONTACT_PHASES` sub-timers, the cached pair QueryState
  (bevy 0.20 has no `World::get_many_mut`; per-pair QueryState construction
  was the dominator), the contacts slow-field batch (live x/y stays live).
- 02a-1 step C: the formation entity cut — the `form2_q` optional-component
  pair query (one query, both archetypes), the three borrow patterns
  (accessor / fetch-late two-phase / pair-per-iteration), loader + serializer
  through accessors.

## Next (in priority order)
1. **02a-2** — the phase pipeline as a bevy Schedule (SingleThreaded law).
   The measured hot/cold split only if the bench later asks — per D15 the
   first perf lever is cohort-graduation, not micro-optimizing dispatch.
2. 02a-3 — the parallel moveMember pass.
3. 02b — the 3D watch scene; 02c/02d — input + HUD.
4. Plan 03 (combat) per docs/plans/03 when 02a closes (or interleaved —
   the neutralized systems are independent).

## Standing rituals
- `./tools/check.sh` before every commit; push, then verify BOTH remotes with
  ls-remote (a failed first push URL does not fail git push).
- Any new engine code: the JS reference line cited in the comment.
- Memory-bank: state → projectMap/techContext, activity → activeContext/
  progress, decisions → decision-log at the moment of ruling.

# activeContext.md — the working state

**Session (2026-12-11, D24 — the goal owns its ground; the destination is
frozen)**: the user's five arrival/preview reports became one probe and
one rule.  **The probe** (deleted; numbers in dev log 0.14): the packed
LINE-UP ball deadlocked because *every* cohort stand-held for a neighbour
that itself had an order (`hold_d = 0`, `av = 0`, the waiver rotating).
**The D24 traffic rule**: a cohort never stand-holds for a friend WITH AN
ORDER — marching friends press through; within half a body length of the
goal no hold applies at all (the seam freeze); a PARKED friend still
holds (D23's goal-wait intact).  The LINE-UP repro now runs ALL_DONE at
tick 1680 (last wheel ~1920).  **The frozen destination** (`dest_slots` +
`dest_anchor`, recorded at order time, retired when the wheel finishes):
the intents read and the order flash draw the slots AS ISSUED in the
arrival facing — the preview never snaps mid-march nor rotates at the
spot.  **The drag facing law** (supersedes D22's half): the facing is the
clockwise perpendicular of the RAW drag (L→R faces away, R→L faces
toward, front/back faces left/right); the share order still reads
left→right on screen — the smoke's L→R witnesses are bit-identical
(H_PLACE `8db5dcc02961ee96`, H_PLACE2 `8bf91349ac2a3e29`) and the new
PLACE3 leg pins the reversal + the frozen lattice.  **Camera**: orbit +
tilt on MIDDLE-DRAG (the press does nothing; right button orders-only).
**Marks**: the facing chevrons stand IN FRONT of what they mark, per-man
marks only on the formation's OUTER EDGE (`member_slots`), the strength
label lifted 16 px.  **LINE-UP in the dropdown** — the course carries its
own share plan (`Watch::place`); view/gate/tests issue the identical
placement; smoke_courses loads it.  The course bars reproduce unchanged
(CROSS stuck even fell 3.00 → 2.67).  line_up L1 asserts the player
truth: orders cleared, on the planned anchor, wheeled, dressed (2400
ticks).  **GATE GREEN.**

**Next in the plan (D17, in order)**: **02f — the drill handbook** (the
playbook + scheduler + training mask + the first drill tranche — the D19
pins — + the URBAN test course; the design pass is open at
`docs/design/drill_handbook.md`, awaiting the research agent's play
catalog) — then 02g (the movement batteries), then plan 03.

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

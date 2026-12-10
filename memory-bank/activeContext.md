# activeContext

## Where the project is
Plan 01 (the movement port) is CLOSED: all 18 scripted course-level pairs run
1500-tick byte-exact parity against the live JS prototype (position hash h1,
full-state hash h2, watch reports), 27 replay fixtures byte-exact, and the
bars gate passes with every threshold cited to its JS reference. FIELD runs
as a standing-muster determinism smoke under RUN_FIELD=1 (morale/charges
neutralized — plan 03 owns them).

Plan 02a is UNDER WAY: the ECS migration under the D14 constitution
(byte-parity = diagnostic, behavior = the law). **Step A landed: every man is
his own bevy Entity** (Member as a fixed component spawned at muster;
`members: Vec<Entity>` + mem/mem_mut/mems_pair_mut accessors; the walk order
still the muster list per §6.6) — and every fixture stayed byte-green through
it (traces 316 s, replays, statics, astar/trig/hypot, bars).

## Just finished
- 02a-0: D10–D14 locked (constitution + every-man-an-entity revision), the
  bench (`RUN_BENCH=1`), SimHost rehomed onto the real engine.
- 02a-1 step A: the entity cut, all gates green. D13 delta recorded honestly:
  L3 pure tick 4.1 → 24.3 ms (world.get dispatch cost) — the 02a-1b fix is
  batched per-formation access, then the hot/cold split.

## Next (in priority order)
1. **02a-1b** — batch the per-formation member access (one dispatch per
   member per pass), re-bench; then the hot/cold split (PosVel/Steer/
   MemberCold) with the fixtures refereeing.
2. **02a-1c** — formations as entities (the D10.1 second half).
3. 02a-2/3 — the Schedule, then the parallel moveMember pass.
4. 02b — the 3D watch scene; 02c/02d — input + HUD.
5. Plan 03 (combat) per docs/plans/03 when 02a closes (or interleaved —
   the neutralized systems are independent).

## Standing rituals
- `./tools/check.sh` before every commit; push, then verify BOTH remotes with
  ls-remote (a failed first push URL does not fail git push).
- Any new engine code: the JS reference line cited in the comment.
- Memory-bank: state → projectMap/techContext, activity → activeContext/
  progress, decisions → decision-log at the moment of ruling.

# activeContext

## Where the project is
Plan 01 (the movement port) is CLOSED: all 18 scripted course-level pairs run
1500-tick byte-exact parity against the live JS prototype (position hash h1,
full-state hash h2, watch reports), 27 replay fixtures byte-exact, and the
bars gate passes with every threshold cited to its JS reference. FIELD runs
as a standing-muster determinism smoke under RUN_FIELD=1 (morale/charges
neutralized — plan 03 owns them).

## Just finished
- 01g-finish: the three port bugs (`|| 1` clamps, the held gate, the
  goal-wait wipe), the straggler/escape shared paths + the prebuild pass,
  the h2 per-tick hash, the widened replay schema, the bars gate.

## Next (in priority order)
1. **Plan 03 — combat, morale, charges** (docs/plans/03): retires the
   updateMorale/tryStartCharge/updateTrample neutralizations and unlocks the
   full FIELD gate. The harness instrument kit (PAIR_DEBUG/DEVLOG_TICK/
   RVDEBUG/PRDEBUG/DTDEBUG/TVTICK/LWDEBUG/LCPATCH/WKDEBUG/STALL_DEBUG) is
   ready for it.
2. **Plan 02 — the Godot viewer** (docs/plans/02): SimHost already exposes
   step/tick/positions; the battle scene exists.
3. Plan 04/05 per docs/plans/.

## Standing rituals
- `./tools/check.sh` before every commit; push, then verify BOTH remotes with
  ls-remote (a failed first push URL does not fail git push).
- Any new engine code: the JS reference line cited in the comment.
- Memory-bank: state → projectMap/techContext, activity → activeContext/
  progress, decisions → decision-log at the moment of ruling.

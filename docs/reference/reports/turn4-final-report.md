# Turn 4 — final report

*Final report of turn 4, 2026-12-07. The turn's goal — better movement through ways, crowds and
each other, measured by the course harness — was met on every course except FIELD, which is
worse than the turn-3 build and keeps the new engine out of the main page. Earlier saves:
`evidence/turn4-wip/turn4-progress-report-first-save.md` (steps A–C2d) and
`evidence/turn4-wip/turn4-progress-report-third-save.md` (through C7b and the viewer).*

## 1. The turn in one paragraph

The friend-traffic rules were reworked (who parts for whom, who waits, who follows), closing up
for a narrow passage was rebuilt (a least-walking deal of places, each place gliding to its man
while the body keeps its pace), a regression those changes caused in two traffic courses was
found by bisect and probe and fixed, the last failing non-FIELD check (a measurement artifact
of a standing start) was fixed, and the movement test courses became watchable in the page
itself. The course harness went from **20 of 132 checks failing (turn-3 build) to 6 of 132**,
with every remaining failure in FIELD. Two further FIELD attempts (a goal-wait release, a
congestion fee) were built, measured against a decision rule set beforehand, and **reverted**
when they did not meet it. The main page stays the turn-3 build by the turn's own gate
("nothing worse than turn 3"): FIELD is 6 failing checks against turn-3's 3.

## 2. Where things stand

| File | What it is | State |
| --- | --- | --- |
| `unicode-field-battle.html` | the game, turn-3 build | unchanged (331 KB), 20 of 132 course checks failing |
| `unicode-field-battle-turn4-wip.html` | the current engine (C10) **with the course viewer** | final build of the turn (378 KB); browser-checked 10/10, pixel-checked, node-tested |
| `evidence/turn4-wip/` | sources (`src/` = C10 final; snapshots `src-t4c5d/`, `src-t4c6d/`, `src-t4c7b/`, `src-t4c10/`, `src-t4c8base/`), 27 patch scripts, harness, probes, course outputs, working notes | complete through the final state |
| this file | final report | — |

## 3. Results, course by course

Failing checks per course (level I / level II), turn-3 build → **C10 final**:

| Course | turn-3 | C5d | C7b | **C10 final** |
| --- | --- | --- | --- | --- |
| GAP-WIDE, GAP-NARROW, CHANNEL | 4 / 4 | 0 / 0 | 0 / 0 | **0 / 0** |
| BOULDERS | 1 / 2 | 0 / 1 | 0 / 1 | **0 / 0** |
| OPEN-RANKS | 0 / 0 | 0 / 0 | 0 / 0 | **0 / 0** |
| OVERTAKE | 1 / 1 | 0 / 0 | 0 / 0 | **0 / 0** |
| FRIEND-LINE, CONVOY, CROSS | 8 / 4 | 0 / 0 | 0 / 0 | **0 / 0** |
| FIELD | 1 / 2 | 2 / 4 | 2 / 4 | **2 / 4** |
| **Total** | **20 / 132** | 11 / 132 | 7 / 132 | **6 / 132** |

The sixteen non-FIELD courses — 106 checks — **all pass at both levels**, the first time in the
project (`courses/courses-t4-c10.txt`, `courses/courses-t4-c10-full.txt`). Highlights of the
final numbers: GAP-NARROW level II arrives at ×1.02 of plan through a 128 px way with a
234-px-wide cohort; CHANNEL level II threads a 224 px diagonal channel at ×0.98 of plan with
cohesion 77; OPEN-RANKS level II knights ride through a standing pawn cohort with 0.0 man-s
stuck and the pawns close ranks in 4.9 s; BOULDERS level II threads sixteen rocks with the
longest stuck spell 1.5 s (bar 2 s).

**FIELD is the whole of the remaining gap.** Level I: all 16 cohorts arrive but the worst is
×1.89 of plan (bar 1.5) and one cohort's cohesion touches 0 (bar 45). Level II: 12 of 16
arrive (worst ×4.44, cohesion 0, never re-dresses). The diagnosis, probed and arithmetic'd at
length this turn: five centre cohorts converge on one corridor around (1500, 1650) — the
funnel. See section 5.

## 4. What was done this session (after the third save)

**C7, C7b — the traffic regression, found and fixed** *(from the third save, kept for the
record)*: the bisect showed every closing-up step contributed; the probe showed the knight line
folding for nothing — `_freeSide`'s walk along the map border crawled at 2 px steps and read
the open field as a 160 px corridor, and the skip guarded the look's steps but not the
rank-shifted sample points past the border. Fixes: the walk steps at least 4 px with enough
steps to reach its cap; every sampled point within `need` of an edge is skipped; the column
re-fold keeps the depth floor (no 1×75 queue). OPEN-RANKS/OVERTAKE level II went from 3 and 2
failing to 0 and 0.

**C9 — the congestion fee, built, measured, reverted.** The route search already charged tight
ground and ground under a friendly block; the funnel is ground that other cohorts' *routes*
still have to cover. `routeFees` charges ROUTE_FEE (0.45 px/px) for the tiles each friend with
an order still has ahead of it, grown by the mover's extent; a follower does not pay for its
leader's lane. Result on FIELD-alone: still 8 of 12 — but the creep **collapsed** (level I:
138.8 s → 3.7 s) while arrivals did not improve and the centre cohorts paid detours of ×2–4 of
plan. The fee converts "creep through the middle" into "detour around it". C9+C8b was
identical to C9 (the release never fires once the crowd thins). The decision rule set before
the test — keep only if FIELD-alone ≤ 6 of 12 and the 16-course run holds — was not met:
**both reverted**, tree verified back to C7b+viewer. FIELD closes for this turn with an honest
verdict: the fee is the right lever for *creep*, but arrivals need a deeper design (staggered
starts or explicit lane assignment), not route fees alone.

**C10 — a man keeping his place in a wheel is not stuck.** BOULDERS level II's last failing
check was the standing start: men standing exactly on their places (dev 0.0) were flagged
stuck while the body wheeled up from rest, because a man r px from the wheel's pivot sweeps
only r × turnRate px/s — under the checkpoints' 12 px/s for every man within 47 px of the
anchor, for the ~2–3 s the wheel takes. The body-level stall clock already granted wheels; the
man-level clock now does too (`onPlaceInWheel`: on his place, in a wheeling body, not stuck; a
man off his place counts wherever he is; no harness bar touched). This took the 16-course run
to **0 of 106** and the full suite to **6 of 132**.

**Level III — the staged fold, refuted by arithmetic.** The 26×19 → 10×47 fold's worst single
walk is ~815 px, whose forward leg (at jog-minus-body pace, 10.2 px/s) takes 76.9 s against
the 16 s glide ceiling — hence the ~20 s of body creep at the gap. Staging the fold makes it
*worse*, not better: 26×19 → 18×27 → 10×47 gives worst walks of 52.8 s then 86.5 s, because
the intermediate lattice's corners are just as far apart and the Jonker–Volgenant deal is
already minimal-total-walking. A deeper `GLIDE_MAX` is a trade of body creep against stuck
flags with no harness bar to tune against (the harness has no level III course). Recorded as
diagnosed-and-quantified, not tuned.

**The viewer regression.** After the C10 build, the browser course checks failed 9 of 10:
`?course=` never fired. The cause was a process error at the end of the *previous* session —
the turn-3 perf comparison had restored `scripts/game/` from the `src-t4c7b` snapshot, which
predates the viewer, silently wiping the viewer's `08_main.js` changes (and the branch-order
fix had been made by an inline heredoc, not a patch script, so nothing recovered it). Fixed by
folding the corrected branch order into `patch_turn4viewer.py` and re-applying; the browser
checks are 10/10 again. Lesson recorded in the notes: restore sources only from snapshots that
contain every applied patch, and keep every change in a patch script.

## 5. FIELD, honestly

Three attempts this turn (C8 timer, C8b receding-release, C9 route fee), each measured against
the C7b FIELD-alone baseline of 8 of 12, each reverted by its rule. What the probes
established: the goal-wait is not the binding constraint (C8/C8b changed nothing or made
arrivals worse); the funnel is, and the fee relieves its creep but not its arrivals. The
turn-3 build passes FIELD better (3 failing) because its blocks simply push through each other
— the traffic rules this turn added (wait, part, follow) are what make the funnel bind. The
next step for FIELD is a design change — staggered starts (cohorts depart in waves so the
corridor never fills) or explicit lane assignment (the corridor is split among the cohorts) —
and it is turn-5 work, not a late patch to this turn.

## 6. The page regression on the final build

On the C10 tree and its WIP page: `test_sim` smoke OK (0 non-finite values); `test_view`
**168/168**; `check_deploy` clean on all three levels (no slots off the field, no overlapping
bodies, terrain hashes unchanged); pixel checks 30/0 at level I and 28/2 at level II (the two
are view-side checks — glyph anchoring and hill occlusion — and the turn-3 main page also
fails 2 of the same 30 on its own run, different ones, so the set looks environment-sensitive
rather than regressed); `browser_check_courses.sh` **10/10**; `test_control` every behavioural
check passes, its one failure the level III performance budget — 111 ms/tick against the 33 ms
bar with 15,000 soldiers, **pre-existing** (turn-3's engine: 121 ms/tick; the new engine is
~8 % quicker there).

## 7. Disclosures (everything tuned, added or changed this turn)

Engine rules and constants: friend-traffic rules C2–C5d (who parts for whom: a marcher ≥
LANE_PRESS × the stander's speed; who waits: YIELD_*; who follows: FOLLOW_*); closing-up
C6–C6d (a least-walking deal of places — the Jonker–Volgenant shortest-augmenting assignment —
and per-place glides at 0.45–1.15 × the man's walk, GLIDE_MIN 0.6 s, GLIDE_MAX 16 s, PASS_INT
0.6 s, GLIDE_PACE 0.55); C7/C7b (the passage probe's walk and edge skip — a fix to how the way
is *measured*, not to what the block does); C10 (the wheel exemption in the man-level stuck
clock). Settings: `LANE_HOLD` 1.5 → 0.6; new `LANE_*`, `YIELD_*`, `FOLLOW_*`, `SLOT_JUMP`,
`GLIDE_*`, `ASSIGN_*`, `ROUTE_FEE` (in the reverted C9 only). Other: the map border a wall to
blocks; stamina spent only on a hurry; the work-based plan budget; the harness's FRIEND-LINE
measurement fix (a defect in the *measurement*, no bar changed). Tried and reverted with their
numbers in the notes: C8, C8b, C9.

Page: new module `09_courses.js` (the nine course scenes, a cut-down Watch, the panel);
`08_main.js` gained `?course=` (courses take precedence over `?level=`), `loadCourse`,
`setupCourse`, the run-stepping frame branch, `__U.course`, `__U.courseList`; `build.py`'s
`GAME_FILES` gained `09_courses.js`; `pixel_check.sh` takes `PIX_URL`/`PIX_TAG` (defaults
unchanged). New scripts: `browser_check_courses.sh`, `bisect_c6.sh`, `probe_openranks.js`;
`probe_terrain.js` learned per-man stuck-peak times. The old `browser_check.sh` speaks a
pre-revert page's API and was not run (its logs in `evidence/` stay from earlier turns).

Corrections to the turn-3 report (unchanged from the second save): its "24 / 132" row is wrong
(22 in the file); its `laneGap` harness helper is unmentioned; the FRIEND-LINE "14.0 s"
failures were the harness defect fixed this turn — no bar was touched. The turn-3 baseline of
20 of 132 stands as re-read from `evidence/courses-final2.txt`.

Process error within the turn, disclosed: one fix (the viewer branch order) was made by an
inline heredoc instead of a patch script, and was lost when sources were restored from a
pre-viewer snapshot; it was found by the browser checks, re-made inside `patch_turn4viewer.py`,
and the lesson is recorded in the notes.

## 8. For turn 5

1. FIELD: staggered starts or lane assignment (the fee work showed the lever — arrivals are
   the bar, not creep). The goal-wait rules are done.
2. Level III: if a course is wanted, add one to the harness first, then tune `GLIDE_MAX`
   against it (the staged fold is refuted; the ceiling is the only lever).
3. The main-page rebuild gate stays "nothing worse than turn 3".

# Active Context — what we're doing now

## Current task

**Plan 01 — the movement & traffic port** (01g landed, one divergence open):

- ✅ **01a–01f** — harness/oracle, movement, anchors, routes, v8 trig, passages:
  all byte-exact (18 static layouts, 24 replay fixtures, 8 course traces at
  1500 ticks, watch reports)
- 🔨 **01g** — traffic.rs (lanes/yield/follow/queues + laneRoom + yieldPoint),
  the computeSlots lane branch, dress.rs (dressNeeded/dressRanks), friendFees'
  lane branch: **24 replay fixtures byte-exact**; 10 multi-cohort trace
  fixtures captured + committed, **hash gates parked** on one divergence:
  OPEN-RANKS L1 tick 104 — our jam member's stuck clock reads 0.99 s where
  the JS reads 2.1 s, so the tick-104 dress doesn't fire (hunt notes +
  instruments: techContext 01g lessons; K104 fixture committed)
- next: close the stuck clock (K104 + DEVLOG/FACELOG), re-enable the five
  courses' trace gates, then the bars + FIELD report
- then plan 02 (Godot viewer on the faithful engine) or plan 03 (combat)

## Open questions

- None blocking.  FIELD's staggered starts / lane assignment stays a plan-05
  design question, per the turn-4 report.

## Now (plan 01c complete)
- The anchor moves: updateAnchor ported in full; GAP-WIDE L1 traces bit-exact for 1500
  ticks at full engine liveness (updateMorale/traffic/passage proven no-ops on this course).
- Next: **plan 01d** — astar + string-pull + BOULDERS/CHANNEL traces (the routing courses;
  GAP-WIDE never calls astar, probed). Then 01e traffic, 01f passages (L2's glide from
  tick 671 is waiting), 03 combat.

## Now (plan 01d complete, gate green)
- The route search is in: astar parity 127/127, BOULDERS L1 marches byte-exact through
  review-tick replans, CHANNEL L1's fresh-order plan byte-exact.
- The v8-trig port (llvm-libc shared atan2/sin/cos) opens plan 01e — it gates the three
  pinned traces.  Then passages (01f).


## Now (plan 01e complete, gate green)
- The port answers to V8 itself now: v8_trig (fdlibm transliteration, bit-exact on every
  engine trig call + a 49k battery) drives all 35 call sites.  The three 01d-pinned L2
  fixtures are unpinned and byte-exact; the trace net covers six courses with exact
  boundary pins (BOULDERS L2's passage fires at tick 470, not 551; CHANNEL L2 at 3).
- Next: **plan 01f — passages** (updatePassage + edgeDist + redeal/Jonker–Volgenant +
  compact/dressRanks): it unlocks all five pinned traces, starting with BOULDERS L2 @470.
  Traffic/lanes (old 01e) follows — no pinned trace waits on it.

## Now (plan 01f complete, gate green)
- The block closes up, squeezes, glides sideways and opens out again — byte-exact end to
  end.  All five boundary pins are unpinned; eight course/level pairs run full 1500-tick
  trace parity plus watch-report parity.  23 replay fixtures byte-exact.
- Next: **01g — traffic** (lanes/yield/follow/goal-wait, 03b 757-1055) for the
  multi-cohort courses (OPEN-RANKS, OVERTAKE, FRIEND-LINE, CONVOY, CROSS), then the
  sixteen-course bars gate; dressing (compactRanks/dressRanks) rides with it if a bar
  needs it.  Then plan 02 (the Godot viewer upgrade) or plan 03 (combat) per priority.

# Tech Context — stack, tooling, environment

## Locked stack (ruling D1, 2026-12-07 — do not relitigate)

- **Godot 4.8-stable** — the official binary; the D1 founding pinned 4.7.2
  with "4.8 when released, if feasible", and the migration landed
  2026-12-18. `tools/godot_headless.sh` resolves the binary **matching the
  version declared in `godot/project.godot`** and hard-fails on a mismatch;
  `GODOT_BIN` overrides (#32)
- **Rust stable 1.100.1** (2026-11-25; refreshed from 1.93.0 at founding —
  ruling D8), edition 2024
- **gdext 0.5.6** — the `godot` crate, feature `api-4-5` (compatibility
  within-major: `compatibility_minimum = "4.5"`, ruling D5; verified
  end-to-end on 4.8 by the #32 fix — bridge loads, smoke green)
- **bevy_ecs 0.20.1** — standalone ECS; no bevy app, no bevy render.  Its
  concrete role since D10 (2026-12-09): the SoA storage for member/formation
  data (PosVel/Steer/MemberCold components; Formation one per entity), the
  system scheduler for the phase pipeline, and the parallelism surface (a
  proven-deterministic parallel pass per D13's bench).  `Battle` remains the
  orchestrator owning clocks/rng/grid/field/astar as plain fields; the ECS
  laws live in CONVENTIONS §6.5-6.7
- **GDScript** for view glue only (scenes, HUD, camera, input)

## Layout

- `crates/sim-core` — the bevy_ecs simulation; NEVER a godot dependency
- `crates/sim-data` — the ONE table (constants, units, terrain, scenarios)
- `crates/sim-gdext` — the bridge (cdylib); depends on sim-core, one-way
- `godot/` — the Godot 4.8 project; `godot/bin/*.so` is built, not committed;
  `godot/bin/chess_sim.gdextension` is committed
- `tools/check.sh` — THE GATE; `tools/godot_headless.sh` resolves the
  declared engine's binary (hard-fails on a version mismatch; `GODOT_BIN`
  overrides)

## Environment (facts)

- Godot binary: resolved by `tools/godot_headless.sh` — the Godots-managed
  build matching the declared version, else hard-fail; `GODOT_BIN` points at
  an explicit binary (the official 4.8-stable download is the documented
  route — see `.github/workflows/ci.yml`)
- Node (`.nvmrc`) — tooling only: `projectmap.mjs`; the JS parity pins
  retired with D23
- cargo/rustc: rustup stable (D8)
- Remotes: `origin` = GitHub `git@github.com:leftcoastgames/chess-the-rts.git`
  (canonical) + a read-only gitea pull-mirror alias (`gitea`; topology +
  credentials in `shared/gitea.env` — the fleet standard, ruled 2026-12-19).
  The mirror is poked via its API after merges; its 10-minute pull catches
  up regardless.
- **Repo-local git identity `Corey Dunaway <corey@dunaway.io>`** — the only
  allowed email fleet-wide; never rely on global config
- Prototype archive: `docs/reference/js-prototype/` — read-only; the JS
  prototype was a working copy, its tests are NOT part of this repo's contract
  (ruling D3)

## Code style rulings

- Rust: rustfmt defaults; 3-line `//!` module headers (produces / consumes);
  one-line `///` per pub fn; f64 in the core; `#![forbid(unsafe_code)]`
  everywhere except the bridge's extension entry
- GDScript: the CD50 law — `##` comments only, 3 opening lines, one `##` per
  function
- Commits: conventional types per AGENTS.md §7 (`fix(sim): …`, `feat(godot): …`);
  gate green at every pushed commit

## Lesson notes (one-line laws)

- bevy_ecs standalone: set `ExecutorKind::SingleThreaded` on the Schedule —
  determinism before throughput
- archetype iteration order is deterministic for identical spawn sequences —
  spawn order is load-bearing, don't shuffle musters
- f64 → f32 happens only in `sim-gdext`'s `member_positions` (the boundary),
  documented, never elsewhere
- gdext packed arrays: build with `PackedVector2Array::new()` + `push()`

## Lesson notes — parity specifics (plan 01a, 2026-12-07)

- **serde_json's default float parse is ~1 ulp off** — the `float_roundtrip`
  feature is MANDATORY for the parity tests (the fast path cost an hour)
- **computeSlots runs against the stale pre-paint clearance** in the courses —
  the build → paint ordering of 09_courses.js is load-bearing; the Rust
  builders mirror it exactly
- **watch order ≠ formation order** in the dumps (FRIEND-LINE's mover is
  inserted first) — the parity test maps cohorts via `watch.formation`
- each course cohort's shape uses **its own key's spacing** (knights = 7
  files, pawns = 11) — never reuse one shape call's files
- `Math.hypot` appears in BOULDERS' skip comparison; sqrt substituted — at
  these magnitudes the rounding is identical (flagged, watched by the tiles
  byte-compare)
- clippy on ported code: `needless_range_loop` and `too_many_arguments` are
  allowed at module level — the JS idioms are the spec, not a style offence

## Lesson notes — parity specifics (plan 01b, 2026-12-07)

- **replay patches must hit the right prototype**: `updateAnchor`/`updateMorale`/
  `updateCohesion` are FORMATION methods; `updateTraffic`/`tryStartCharge`/
  `updateTrample`/`astar`/`buildPath` are Battle methods.  Patching
  `Battle.updateMorale` silences nothing — the JS replay quietly ran real
  morale (deathT += dt*2) and cost a fixture cycle
- **member `cd`/`acquireOff` come from unseeded Math.random** in the JS —
  they are combat-only (movement never reads them) and are excluded from the
  replay schema; the seeded-rng ruling for plan 03 still stands
- **wallT is read as `(m.wallT || 0)`** — the dump mirrors the `|| 0` (the
  engine tolerates undefined; our f64 0.0 default is equivalent)
- astar/buildPath THROW during replay capture — zero calls probed on the gate
  courses; if a future fixture would need them, the capture fails loudly
- serde_json float_roundtrip (from 01a) is what let the OPEN-RANKS
  clearance-slid slots compare exactly — a 1-ulp parse would have masked it
- clippy on ported code: `approx_constant` allowed for the JS's literal
  0.70710678 (FRAC_1_SQRT_2 is a DIFFERENT value — parity), and the JS
  `let vmax = t.speed` dead-default becomes an uninitialized `let vmax;`

## Lesson notes — bevy_ecs 0.20 / gdext 0.5.6 specifics (founding session)

- the executor: `bevy_ecs::schedule::SingleThreadedExecutor` (re-exported
  through `schedule`; the `executor` module itself is private) —
  `schedule.set_executor(SingleThreadedExecutor::new())`
- `World::query` needs `&mut World` in 0.20 — read accessors walk the
  formations' member lists in muster order instead (deterministic by law)
- body arrival needs kinematic braking (v²/2a); a fixed stop radius makes the
  body coast past at full speed and oscillate around its order point forever
- the cdylib artifact name = the lib name — `name = "chess_sim"` in
  sim-gdext's Cargo.toml so the built `.so` matches `chess_sim.gdextension`
- headless `godot --headless --import` may abort (core dump) *after* the
  import completes — judge import success by log evidence
  (`Initialize godot-rust` + no GDExtension load errors), never by exit code

### Plan 01c lessons (anchor + routes, 2026-12-09)
- **The straight line threads GAP-WIDE**: `lineCost(500,800→1900,800)` is positive and
  `lineWalkable` true, so `planRoute` runs exactly once (tick 1) and returns null —
  **astar is never called on the gate course** (probed, ticks 1/2/3/4/5 and K∈{30,150,400,900}).
  `astar`/`buildPath`/fees moved to plan 01d; `planRoute`'s Rust half panics loudly if ever reached.
- **GAP-WIDE L2 is NOT passage-dormant**: the block (18 files ≈ 414 px) is wider than the
  288 px way, so `updatePassage` starts gliding `latShift` 0→0.68 at **exactly tick 671** —
  the trace gate diverged at exactly that tick, pinning the 01c/01f boundary. The gate
  asserts L2 parity through tick 670 and pins the divergence: proof the boundary is real.
- **updateMorale is trace-safe to stub on GAP-WIDE**: live vs neutralized hashes are byte-
  identical over 1500 ticks (probed) — `compactRanks`/`inspiration` are no-ops without casualties.
- **The replay loader must restore the field** from the static oracle (`fill(0)` + painted
  wall ≠ `Battle::new`'s generated terrain) — otherwise the anchor march hits different walls.
- **Trace formats**: per-tick FNV-1a over f64-LE bytes of every member's (x,y,vx,vy) then
  anchors; snapshots every 90 ticks with `toFixed(6/4)` rounding (JS half-away-from-zero —
  mirrored by hand, Rust's format! is half-to-even); report values rounded `toFixed(2/1/2/2/1)`.
- `_routePoint` walks with strict `>`, clamps `from` to `n-2`, and falls back `segL || 1`.
- `dt` accumulation: the JS trace's `t += dt` drifts (arriveT 48.99999999999978) — report
  comparisons round to the dump's precision, never compare raw accumulations.

### Plan 01d lessons (astar + routes + the V8 transcendental discovery, 2026-12-09)
- **Node/V8 Math.hypot is the simple scaled form**: `a*sqrt(1+(b/a)^2)` with a = |max| —
  verified bit-exact on 404 engine-range cases (tests/hypot_parity.rs).  It is NOT the
  correctly-rounded llvm-libc double-double algorithm (that was my first port — 139/404
  mismatched), NOT glibc (3/5 of probe examples differ), and NOT naive sqrt (158/404 differ).
- **Node/V8 trig (atan2/sin/cos) comes from V8's vendored FDLIBM-adapted implementations**
  (src/base/ieee754.cc — corrected from the 01d "llvm-libc" guess) and they DISAGREE with
  glibc on ~13% of engine-range atan2 inputs by 1 ulp (measured on the live engine: 39/286
  unique tick-1 calls on BOULDERS L2; sin 6/120, cos 2/120).  GAP-WIDE passed 1500 ticks
  only because a due-east march keeps atan2 inputs "easy" (dy = 0).
- Decision recorded (and EXECUTED in 01e): the v8-trig port is its own slice at the head
  of plan 01e, BEFORE the pinned traces could join.
- **astar parity**: all 127 live astar calls from BOULDERS/CHANNEL runs replay byte-exact
  (Float32Array arithmetic, generation counters, hand-rolled heap sift order all faithful).
  tests/astar_parity.rs + tools/proto/run_course.mjs --astar-dump are the instrument.
- **JS `|| 1` is a ZERO-GUARD, not a slack term**: my _pursue port read
  `l2 = dx*dx+dy*dy+1` for JS's `dx*dx+dy*dy || 1` — every route projection was off by
  ~half an ulp-scale; the comparator caught it as a 1e-4 px anchor drift on BOULDERS.
- **_pursue's look-ahead reads route_s/path_idx AFTER the one-way update** — my first
  port captured them before (a borrow-checker dodge changed behaviour).  JS order is the
  law; a borrow workaround that changes read order is a parity bug.
- **The replay harness's two-pass capture must RELOAD THE ENGINE between passes**:
  NEXT_F is a closure counter — a second build hands the cohort id 2 and shifts every
  id-derived formula (review tick (id*11)%45, cohesion stagger (tick+id)%2).
- Fixture schema additions this slice: `path_idx`, `path` (the raw waypoints), plus the
  01c additions.  The comparator now compares route state field-by-field.
- BOUNDARY TABLE (corrected in 01e — first HASHED divergence = first member-visible effect;
  flags/glide-targets can mutate earlier without touching positions): GAP-WIDE L1 never;
  GAP-WIDE L2 tick 671; BOULDERS L1 tick 551, **L2 tick 470** (the 01d "551" was only the
  first latShift glide — the replay-capture guard tripped at 470, and the K469 fixture
  proves all but updatePassage byte-exact there); CHANNEL L1 column flag 22, members 23;
  CHANNEL L2 members 3.  The trace_parity COURSES table is the authority.
  GAP-WIDE never calls astar; BOULDERS ~30 calls/run; CHANNEL ~33.
- buildPath/straggler/pocket-escape: 0 calls on every course probed (guard stays).
- edgeDist is called only from updatePassage — it belongs to 01f, not the route slice.


### Plan 01e lessons (v8 trig + the trace net, 2026-12-09)
- **The v8-trig port is a verbatim transliteration of v8::base::ieee754** (fdlibm-derived;
  src/base/ieee754.cc at tag 13.6.233.17 = Node v24.23.0's V8), NOT a reimplementation:
  `v8_trig.rs` (atan/atan2/sin/cos + __kernel_sin/__kernel_cos + __ieee754_rem_pio2 +
  __kernel_rem_pio2 + a scalbn).  Oracle: every trig call the engine makes in the pinned
  fixtures' first ticks (tests/reference/trig/*-K0.json) + a 49,212-case battery — all
  bit-exact.  License notices preserved in the file header.
- **atan2's NaN check is a uint32 LOGICAL shift in the C**: `(ix | ((lx | NegateWithWraparound<int32_t>(lx)) >> 31)) > 0x7FF00000` — translating `>> 31` as an arithmetic
  shift on the negated value alone yields 0xFFFFFFFF, fires the NaN branch for EVERY
  input, and atan2 silently returns x + y.  Found because the battery showed our atan2
  results equal to x + y for all 20k cases.
- **A bash-heredoc python one-liner with doubled backslashes in a raw string is a NO-OP
  regex** — the first site-swap script matched nothing, and the confirming grep's output
  was lost to terminal truncation, so the swap silently never happened (the engine kept
  running glibc trig through the whole trig-port debug).  Law: write the script with the
  editor tool (no heredoc escaping), and make the verification itself loud (`echo
  RESIDUAL_EXIT=$?`).
- **The 01d "atan2 caused the pinned divergences" attribution was WRONG** — the divergences
  persisted after a verified-correct trig port because the CALL SITES still used glibc.
  Fixing the sites (35 of them) cleared all three pinned fixtures at once.
- Math.hypot re-verified on 25,000 small-magnitude cases (the slot-seek class) — the
  simple scaled form holds; v8_hypot needed no change.
- **Boundary probes must distinguish flag mutations from member-visible effects**: the
  passage machinery sets column/latTarget flags BEFORE any man moves.  Trace pins are
  the first HASHED divergence; the replay capture guard (now: records
  `passage_boundary: true` instead of refusing) is the precise first-mutation probe.
- The trace net (all nine courses × both levels at 1500 ticks, boundary-pinned) caught a
  divergence the K-sampled replays never could: BOULDERS L2's passage fires 81 ticks
  before its glide.  Full-tick traces are worth committing early.

### Plan 01f lessons (passages + the trace-net harvest, 2026-12-09)
- **JSON.stringify serializes a Float32Array as an OBJECT, not an array** — the replay
  fixtures' `_m_a/_m_b/_m_k` were silently loading as EMPTY Vecs until the first glide
  needed them (`Array.from(f._mA || [])` is the dump fix; `_mA` is null until the first
  redeal, hence the `|| []`).
- **Every Float32Array store is a parity store**: the redeal glide ratios (`mK[i] =
  dur / -mK[i]`) and the per-place durations (`mK[i] = -d`) both round to f32 in the JS;
  missing ONE rounding showed up as a 1-ulp member velocity at the glide's tail.
- **A wrong-but-equal mass scale cancels in the contact impulse split for same-type
  pairs** — our port read `m.speed` (34) where the JS reads `m.t.weight` (1.0) and every
  all-pawn fixture passed for months-equivalent runs; the impulse j absorbs the scale and
  only the intermediate rounding (1 ulp) betrayed it.  Mixed-type pairs would have
  diverged hugely.  The extended traces caught it via two 1-ulp vy diffs in one fixture.
- **The body vote's `bodyDrag` resets EVERY tick** (03_sim:1160) — our port set it true
  on the first far-heavy tick and never cleared it, pinning the wide cohesion tolerance
  (58.5 vs 46.8) and reading cohMin 81.2 where the JS reads 77.8.  A missing reset beats
  a wrong formula: mean_dev was byte-identical the whole time.
- **Debug-injection survival rules**: (1) a bash-heredoc python patch with doubled
  backslashes is a silent no-op — patch via the editor tool; (2) runReplay pass 2 RELOADS
  the engine — injections must live after the reload; (3) env vars are NOT on globalThis
  in Node ESM — read process.env inside injected code; (4) injected code referencing a
  later `const` is a TDZ throw; (5) console.log in the harness goes to stdout, which the
  fixture redirect consumes — log to stderr or grep stdout knowingly.
- The harness keeps opt-in probes for future slices: `PAIR_DEBUG=<member-idx>` (contact
  pair trace), `DEVLOG_TICK=<tick>` (per-man dev/target at one tick + the body vote),
  `PAIR_DEBUG=pass` (the passage probe verdict per tick), `COH_DEBUG=<threshold>`
  (cohesion inputs under a threshold), `FACELOG=<start-tick>` (facing/av/anchor on probe
  ticks).  All fire only when the env var is set.
- **BOUNDARY TABLE (final, 01f)**: all five pins unpinned — the passage port carries
  GAP-WIDE L2 (fold@3, glide, squeeze, open-out), BOULDERS L1/L2 (551/470), CHANNEL L1/L2
  (22-23/3), and GAP-NARROW L1/L2 joined the trace suite at full 1500 ticks.  The watch
  reports (arriveT/cohMin/stuckMax/devMaxSp/walked) now compare on ALL courses.

### 01g lessons (traffic + dress)
- **The dev hash gap**: trace FNV hashes cover member (x,y,vx,vy) — not dev — and
  snapshots only land on multiples of 90. A pre-dress divergence in `dev`
  (ticks 91–103 on OPEN-RANKS) was invisible until the dress at tick 104
  exposed it as an assignment difference. Lesson: a *conditional* subsystem
  (dress fires when jammed men exist) turns a small pre-divergence into a
  huge one; the replay comparator sees it directly.
- **01g open divergence (OPEN-RANKS L1 tick 104)**: at the dress moment the JS
  jam member reads `stuckT 2.1`, ours 0.99 — its stuck clock accumulates from
  ~tick 80 where ours starts later. The instruments are ready: K104 replay
  fixture committed (`OPEN-RANKS-L1-K104.json`), JS probes
  (DEVLOG_TICK + dress_needed/dress-gain hooks, FACELOG, COH_DEBUG,
  PAIR_DEBUG=pass), Rust DRESS_DEBUG/LANE_DEBUG probes (removed from the
  committed tree — re-add on demand). Suspects: our stall-checkpoint reset
  (`moved_far` branch) vs JS `if (this._stallX === undefined || dist > max(24,
  boundRadius*0.5))`, or the hT/hFlip hold state at the lane edge.
- **clippy vs the port**: module-level `#![allow(...)]` headers (traffic,
  dress) — the JS idioms are the spec; style lints do not apply to a
  transliteration (CONVENTIONS parity law).
- **Debug scripts via heredoc**: the regex-patch-in-heredoc pattern silently
  no-ops when the anchor string drifts (twice this slice). Editor tool + a
  loud grep count after, always.

### Plan-01 finish lessons (the multi-cohort traces, plan 01g-finish)
- **`|| 1` is a zero-guard, never a clamp.** Four `Math.sqrt(...) || 1` sites were ported as `.max(1.0)`; when the blended direction vector's norm rounds to just under 1.0 (any |facing| big enough that the f64 error survives squaring — OVERTAKE's −0.044 rad march), JS divides by 0.999… and the clamp divides by 1.0 → a 1-ulp steer → member divergence. The gap courses marched due-east where x²+y² rounds to exactly 1.0, hiding the bug for nine courses. Rule: every JS `|| n` numeric guard ports as `if v == 0.0 { n } else { v }`, with the JS line cited.
- **`held` gates the whole route-planning block** (03_sim 1089: `if (goal && !held)`): a block holding at a friend's edge keeps its route — no fresh key, no review, no replan while held. Ported as `goal.is_some()` only, we replanned mid-hold (OVERTAKE L2 tick 630).
- **A skipped probe must leave stored state untouched**: the goal-wait probe runs only when `!gwp || (tick+id)%5==0`; when skipped, JS keeps `_goalWaitPt` as-is. We wiped it in an unconditional else — dropping the hold we set the tick before (OVERTAKE L2 tick 631).
- **"Probed dead" branches wake up when courses widen.** The straggler shared-path (03b 599-608) and the pocket-escape BFS (03b 723-744) showed zero calls on all gap-family courses; CONVOY L2 tick 603 called both (work +16 = one lineCost, the escape buildPath's 2 astar expansions). Both now port + a prebuild pass: the JS builds them lazily inside moveMember; the gates are phase-invariant (member positions change only at integrate), so update() detects the need and builds the same path for the same work one step earlier.
- **Hash all behavior-feeding state, not just positions.** The 01g h1 (x/y/vx/vy) matched through the divergence; the h2 full-state hash pinned the true ticks. Also: single-tick replays can NEVER catch accumulated-state divergence — they load the JS's before-state; only the live-run trace catches it. Both nets are mandatory.
- **Replay fixture schema gaps surface only when a new fixture class appears**: the loader restored `_lead_gap/_lead_v` but not `_leader`/`_holdback`/`_goal_wait_pt`/`_straggler_path`/`_esc_path`; the dump lacked formation `name` (needed to resolve JS object references to indices). CONVOY K602 was the first leader-bearing fixture. The comparator's `name_index` needs the name in the dump.
- **dump_replays.sh derives its fixture list from the directory** (a stale hand-written list silently skips schemas).
- **FIELD has no scripted orders** (09_courses throws on id FIELD — the menu's levels are the course; the scenarios carry only seed/map/men). The honest FIELD gate is a standing-muster determinism smoke under RUN_FIELD=1 (morale/charges neutralized like the courses; arrival bars N/A). The escape-BFS/straggler branches plus the prebuild pass ARE its exercise.
- **The bars are evidence-derived per course** (course_bars.rs cites every reference): the JS worst cases are OPEN-RANKS L1's 2.1 s close-ranks jam (the turn-4 gate accepted 4.9 s close-ranks) and FRIEND-LINE's cohMin 16.4 / CROSS-FRIEND stuckT at the 3 s cap — crossing/yield courses ride the cap by design. Tightening is plan-05 design work.

## Performance (D13 tracking — update per session)
Pure release tick, full FIELD muster, no hashing (`RUN_BENCH=1 cargo test
--release -p sim-core --test bench`).  Budget: 33 ms/tick (the prototype's
level-III bar; the JS reference ran 111 ms/tick at 15k — turn-4 report).

| date | L1 (~600) | L2 (~2,400) | L3 (7,504) | note |
|---|---|---|---|---|
| 2026-12-09 | 5.7 | 28.4 | 193.8* | *incl. the harness's per-tick full-state hash (test-only cost) |
| 2026-12-09 | **0.2** | **0.9** | **4.1** | PURE tick (bench.rs, release, standing muster).  8× under budget.  Phase split at L3: anchors 1.8 ms (44% — updateAnchor incl. computeSlots), movement 1.03, contacts 0.94, grid 0.10.  Standing muster = low contact density; a marching battle grows pairs — the parallel pass + SoA split stay the scale insurance.  Projection: ~2× L3 (15k) ≈ 8-10 ms; 30k ≈ 16-20 ms — under budget single-threaded. |
| 2026-12-10 | 0.3 | 1.3 | 6.7 | the entity model + the parallel pass (D16): movement gone parallel, contacts still sequential |
| 2026-12-10 | — | **0.41-0.51** | **2.70-3.85** | **the FRIEND-LINE jam windows** (jam_probe, JAM_COURSE/JAM_LEVEL): L3 flat 2.7-3.85 ms/tick across 2000 ticks of contact — release handles the jams at 9-12× under budget.  The demo FPS dive was the DEBUG .so (10-20× slower) + the old per-frame view rebuild (now tick-gated).  Ruling: the demo defaults to the RELEASE .so (tools/demo.sh, --debug opt-out).  The D15 cohort-graduation lever's evidence instrument: `RUN_BENCH=1 JAM_COURSE=FRIEND-LINE JAM_LEVEL=3 BENCH_PHASES=1 CONTACT_PHASES=1 ...` |
| 2026-12-12 | 0.4 | 0.8 | **1.8** | the D26 baseline + D27 styles (traffic/dress/friend-fees gone, the moving-anchor lattice): L3 −73% vs D16's 6.7, and the FIELD smoke's own L4 (15k men) row reads 3.3 ms/tick — 10× under budget (RUN_BENCH release, pure tick, dev log 0.17) |

The levers, in expected-value order: parallel moveMember (reads a grid
snapshot, writes self — bit-identical on N cores, fixtures prove it), the SoA
hot/cold component split (the hot stride lands in L2 cache), release-build
profiling of the clearance lookups, contacts pair-count (algorithmic).  Godot
view levers (D11): MultiMesh3D for units (never per-unit nodes), sim-side
picking, GDScript orchestrates only, the worker-thread snapshot path for
plan 04.

## The JS-assumption debt list (D14.3 — retireable, not law)

Every item exists solely to keep the plan-01 byte fixtures green with the Node
engine. Under D14 each is retireable **when it impedes development**, via a
recorded decision, verified against the behavioral gates (bars, watch
reports, determinism):

| Debt | Why it exists | Retirement note |
|---|---|---|
| `v8_trig.rs` (the ieee754.cc port: atan/atan2/sin/cos + kernels + rem_pio2) | Node's vendored llvm-libc differs from glibc by 1 ulp on ~19% of atan2 inputs | #1 candidate once fixtures freeze; std libm diverges by ulps, which D14 permits |
| astar's hand-rolled binary heap (exact sift order) | the JS heap's tie-break order is part of the byte traces | a cleaner priority queue may replace it; the *route choice* must stay deterministic |
| f32 mirrors of JS Float32Array stores (redeal mK, astar gs/fs, friendFees _fc) | the JS stores f64 math into f32 arrays | idiomatic Rust would stay f64 |
| `|0` / `>>>0` coercion mirrors (terrain gen, BOULDERS LCG) | JS integer coercions | plain u32/i32 arithmetic |
| contacts' muster-order Gauss–Seidel sweep | the *sequence* is a mechanic; the specific order is the JS array order | opens deterministic parallel contacts later |
| frozen h2 JSON shape + index-keyed fixture loading | test-compat with the frozen fixtures | retires with the fixture suite |
| `MemberId` = the JS member index | the fixtures load/compar by index | a stable id is the design need; the value is test-compat |
| Mulberry32 bit-exact port | JS rng parity | **keep** — determinism pillar D7, and its vectors are cheap |

Note: plan 03 (combat) will diverge the movement traces *by design* — combat
changes movement outcomes; the neutralized-combat movement suite stays useful
as long as its neutralizations stay maintainable.

### The turn-1/3 landing lessons (D26/D27, 2026-12-12)

- **An offline drop lands with its own gravity**: the sandbox had no
  `tools/`, so the drop arrived with long doctrine headers, multi-line
  comment runs, stale Cargo pins (`authors = ["Z User"]`, a bevy_tasks
  major the repo never used, `lto = "thin"` behind its bench numbers) and
  a sandbox `.gitignore`.  Law: extract the drop's CODE paths only; keep
  the repo's own manifests, ignore-lists and gate; reconcile the comment
  law with the linter before believing "fmt + clippy clean".
- **Comment-fold mechanics**: the linter counts `//` runs (not `///`), so
  the fold is either one long line or promotion to `///` where the block
  documents an item — never inside a fn body (`unused_doc_comments`).
  Line-range header surgery goes through an editor-written python script
  with prefix asserts (the heredoc lesson, again).
- **A witness re-pin must be re-verified on the landing machine** — the
  offline pins (PARADE_T30 `169d799ae0fb1493`, H_ORDER
  `52b888987ba41194`, …) were produced on other hardware; they reproduce
  here only because the core is f64 + the v8_trig software port.  A
  mismatch would mean a stale `.so`, a build-flavor difference, or a real
  platform divergence — diagnose, never silently re-pin.
- **The `.so` symlink names its flavor** — check.sh now builds whichever
  flavor `godot/bin/libchess_sim.so` points at (the two-flavor trap
  closed at the root; dev log 0.14's lesson, generalized).
- **Env tiers are the gate's valve**: the drop ran everything in release;
  the commit gate runs debug, so the 160/320 legs tier behind `RUN_L34=1`
  (contested_gate, movement_bench) and the probe prints gate behind their
  env vars (`PROBE_PASSAGE` / `PROBE_TRACE` / `PROBE_BALL`).
- The turn-1 D26 lesson worth keeping verbatim (from the drop's own
  probes): a marker without a decay is a ratchet — `contact_t` was set
  but never decayed, so "in contact" meant "ever touched" and every
  contact metric lied.

### The D28 SMOOTH facts (2026-12-12)

- `Formation.facing` (the body) and `Formation.lat_facing` (the footprint)
  are distinct fields; every write site sets BOTH to the same value except
  SMOOTH's two laws (`style_smooth`'s travel-bearing write and the
  completion block's arrival turn).  A missed write site does not crash —
  it produces a march that looks healthy and can never complete (the
  in-flight cloud and the destination lattice disagree by the facing
  change).
- `Battle::assign_slots_world_relative` (lattice.rs) is SMOOTH-only and
  runs at ORDER time inside both order paths, AFTER both facings are set
  and BEFORE `record_dest_slots` (indices are translate-invariant).  It
  MUST score at the marcher's pose — scoring at the destination inverts
  the orders (the march distance dominates the pair distances).
- The turn-in-place gate (`order_place_inner`, `TURN_IN_PLACE_MAX_SPACING`)
  swaps ONLY `facing` — `lat_facing` must stay, because the stationary
  slot law (`compute_slots`) reads it; swapping both would walk the block
  through its centre.
- The world-relative gates measure quadrants about the ANCHOR and exempt
  men within 1 px of a centre line: the cohort centroid drifts on tick 1
  and flags the exact-boundary men (odd-frontage musters have them).
- Cost: SMOOTH ≈ GOVDRILL per tick (~+15% over BASE at L1; the passage
  courses dominate the bill everywhere).

### The D29–D33 corridor/stance/bend facts (2026-12-13)

- The span a march must fit is measured ACROSS THE ROUTE'S OWN BEARING
  (`span_dir`) — an 8-direction min walk lies twice: on the open approach
  it reads the wall face ahead (spurious full folds — fold 9 of 10 on a
  straight march), and inside a skewed channel it reads the oblique
  crossing instead of the slot's width.
- The stance-floor A* (`routes.rs` `plan_route_inner`) retries at floor 0
  before any fallback.  The old desperation fallback returned the GOAL
  ALONE as the route — the anchor ghosted through walls by construction.
- The width commitment is MONOTONE against replans (a replan may deepen
  the fold, never relax it — the arrival release owns the relaxation) and
  the fold cascade carries URGENCY: when the remaining route cannot hold
  the current shape, fold through the crush — a settle-gate paused by its
  own crush deadlocks wide in front of the gap it must thread.
- The seam-slow trigger is the SHEAR (rows disagreeing past the deadband),
  never the march engagement (`narrow_cant` is 0..1 on EVERY march).  The
  seam window is the block's half-frontage; the wheel is a local transient.
- A diagonal carve in a trial must be tile-CONNECTED: adjacent carve
  columns must share rows (the A*'s no-corner-cutting rule forbids the
  diagonal steps) — a 2.53-rows-per-column strip is not a corridor.
- The march executes against the SIMPLIFIED route (greedy farthest-
  visibility, half-a-tile chord, every leg re-tested at the hard floor) —
  SMOOTH only.  The reference batteries (courses_gate, order_roundtrip,
  formation_orders, line_up) PIN BASE explicitly: `Battle::new` defaults
  to SMOOTH and a battery that relies on the default now tests the wrong
  march (the bars were calibrated for the references).
- Bench artifacts: `RUN_BENCH=1 BENCH_OUT=/tmp cargo test --release -p
  sim-core --test movement_bench` (levels 1–2; `RUN_L34` adds 3–4), the
  CSV consumed by `tools/bench_report.py` (the header's level legend is
  generated from the rows).


### 02a-1 step-A lessons (Member → entity, 2026-12-09)

- **bevy_ecs 0.20 has NO `World::get_many_mut`** — disjoint entity fetches go
  through a `QueryState`: `let mut q = world.query::<&mut Member>();
  q.get_many_mut(world, [e1, e2])` (it exists on `QueryState`/`Query` only).
- **The whole-self borrow trap**: an accessor `fn mem_mut(&mut self)` ties its
  result to ALL of `self` — a later `&self.formations[fi]` then conflicts,
  even though the underlying fields are disjoint. Two working patterns:
  (1) accessor methods for simple scopes; (2) at mixed sites, inline
  `self.world.get_mut::<Member>(self.members[i])` so borrowck sees disjoint
  FIELDS (world vs formations/field). `mems_pair_mut` takes `(world, members,
  i, j)` — fields, not `&mut self` — for the same reason.
- **Order-free does not mean query-order**: the walk order is still the
  `members: Vec<Entity>` list (§6.6); `world.get`/`get_mut` by entity is
  O(1) and adds no ordering of its own.
- The migration was staged green: men-as-entities first (this commit), then
  the measured hot/cold split (02a-1b), then formations-as-entities (02a-1c).
- The JS-bulk-sed lesson repeats at a higher level: THREE sed passes each
  compounded the previous one's damage (orphan `]`, a swallowed `]`, a
  doubled `)`) — every one of them would have been impossible with the
  editor tool. Patch via the editor; verify with the compiler.
- **D13 bench delta (step A)**: pure release tick L1 0.8 / L2 3.9 /
  **L3 24.3 ms** — the entity-storage regression (was 4.1 at L3): every
  `mem()`/`mem_mut()` is a `world.get` dispatch (~300k calls/tick at L3) vs
  the old direct `Vec` index. Still under the 33 ms budget, but the margin
  fell from 8× to 1.4×.
- **D13 after 02a-1b (the batching)**: **L3 10.7 ms/tick** — the regression
  recovered 57%. The measured split (CONTACT_PHASES, L3 t=600, 42.8k pair
  candidates/tick): probe 2.26 ms + pair fetch 1.46 ms + rest ≈ 0 (no
  overlapping pairs at that tick). The two fixes: (1) the pair fetch state is
  built ONCE post-muster (`Battle.pair_q: QueryState<&'static mut Member>`,
  §6.5 makes it permanent) — bevy_ecs 0.20 has no `World::get_many_mut`, and
  constructing a QueryState per pair (archetype-match evaluation ×42k) was
  the dominant cost; (2) per-call slow-field arrays for contacts
  (dead/formation/army/routing/lane_t — provably unwritten during the pass)
  replacing ~8 gets per pair. **The safety line that made caching legal**:
  live (x, y) reads stay live in the probe — earlier pairs' corrections must
  shift later pairs' distance filters (the JS reads live objects). Note
  `QueryState::get_many_mut` needs `update_archetypes` — build the state
  AFTER the muster, not on the empty world.

### 02a-1c lessons (formations → entities, 2026-12-09)

- **The mixed-site tool**: `form2_q: QueryState<(Option<&mut Formation>,
  Option<&mut Member>)>` — one optional-component query matches BOTH
  archetypes; `get_many_mut([fe, me])` yields `[(Some(f), None), (None,
  Some(m))]` with bevy validating disjointness.  Also serves formation+formation
  pairs (`[fe1, fe2]`).  Built post-muster like `pair_q` (get_many_mut needs an
  up-to-date match; §6.5 makes it permanent).
- **The disjoint-field escape hatch is GONE once both storages live in
  `world`** — `world.get::<Formation>` + `world.get_mut::<Member>` conflict.
  The three legal patterns: (1) accessor methods for simple scopes; (2)
  **fetch-late / two-phase** — read members into locals first, then fetch the
  formation (no data dependency ⇒ identical semantics; used for the vote,
  the glide init, recompute_stats' morale block); (3) **pair-per-iteration**
  for true interleaving (move_member's per-member formation read).
- **The sed ate the `&` off `.members` iterations** (`&self.formations[fi].members`
  → `self.form(fi).members` lost its iterator borrow) — every members iteration
  in the codebase needed `.iter()` restored.  bulk-rule consequence, again.
- `drop(f)` on a `&mut` fires clippy's `drop_non_drop` — NLL ends the borrow at
  its last use anyway; just let it fall out of scope.
- **D13 after 02a-1c**: L3 ~10.7–11.2 ms/tick — **perf-neutral** (the movement
  pair fetches + the vote's member-list clones offset the alias-analysis wins
  from the local-copy restructures).  First reading said 7.7 — a single-sample
  fluke; re-run before believing a number.  The remaining ~6.5 ms gap to the
  4.1 plain-struct baseline stays attributed: probe 2.2 + pair fetch 1.45 +
  physics (was always there).  Per D15 the next lever when needed is
  cohort-graduation of chosen mechanics, not micro-optimizing the dispatch.

### 02a-2 lessons (CoreState + the (core, world) phases, 2026-12-09)

- **CoreState extracted**: Battle = `{ core: CoreState, world }` — all 19
  plain-state fields (field/armies/grid/rng/clocks/work/astar/fc/last_plan/
  order lists/pair queries) in one struct.  The disjoint-field borrow pattern
  (`&mut self.core` + `&mut self.world` as two FIELDS of self) is the phase
  functions' foundation: every phase now takes `(core: &mut CoreState,
  world: &mut World)` and calls cleanly through both.
- **Stages 1–2 landed green** (extraction; traffic, routes, grid, movement,
  cohesion, stats, formation-systems, update_passage, update_anchor,
  resolve_contacts converted).  Stage B (the Schedule shell) is scoped:
  CoreState → a Resource via remove/insert inside exclusive systems
  (`fn(&mut World)` popping core, running the phase fn, re-inserting);
  `FrameInput { dt }` + the `.chain()`ed JS order + SingleThreadedExecutor;
  `update()` shrinks to resource-set + run.  The setup methods (muster/spawn/
  order_move/adopt) keep `&mut self` with the same remove/insert idiom around
  their core mutations.
- **The helpers**: free fns `form/form_mut/mem/mem_mut/member_poses(core,
  world, …)` in battle.rs are the phase vocabulary; associated fns
  (`Battle::update_traffic(core, world)`, `Battle::move_member`-callers,
  `Battle::resolve_contacts(core, world)`, `Battle::update_anchor(core,
  world, …)`) replaced the `&mut self` methods.  The 1c pair machinery
  (`form2_q`) survives unchanged inside them.
- **Glob traps**: the rename sed `tests/*.rs` misses `tests/common/mod.rs`
  (subdirectory) — the 02a-1 "common missed" lesson, again; fmt splits
  `self.x` receiver chains across lines, so line-based seds leave stragglers —
  compile-driven cleanup catches them; `drop(&mut_ref)` fires drop_non_drop.
- Bench: perf-neutral (the phase fns are the same code re-homed).

### 02a-2 stage B + 02a-3 lessons (the Schedule + the parallel pass, 2026-12-09)

- **CoreState is a Resource inside the world**; `Battle = { world, schedule }`
  with `core()`/`core_mut()` accessors (0.20's `resource()` returns `&T`
  directly; `resource_mut` returns `Mut<T>` — there is no `RefMut` in
  `change_detection` anymore).  Setup methods (muster/spawn/order_move/
  adopt_members + the replay loader) use the **remove/insert idiom**: pop
  CoreState, run the body against `(core, world)` freely, re-insert.
- **The schedule-order bug**: relying on insertion order between CONFLICTING
  systems is undefined in bevy — frame_tick landed after the movement gate
  and dt arrived one tick late (found as m0's h_flip diverging in the K30
  replay; positions and h_t matched, only the flip lagged).  The fix is also
  the design: **one exclusive system (`frame_gate`) containing the whole JS
  pipeline inline** — deterministic by construction, no scheduling-order
  dependence at all.
- **bevy_ecs 0.20 tuple trivia**: a 10-system tuple fails `.chain()` without
  `multi_threaded` (E0599 "is not an iterator"); exclusive systems don't
  need tuples at all — one system per `add_systems`, insertion-ordered.
- **D16 landed**: `movement_phase` runs `QueryState::par_iter_mut(world)`
  over `&mut Member` against formation CLONES (the frozen view — the JS
  reads `f` live, but the clone is bit-identical because the pass writes no
  formation state).  Task pool: `bevy_tasks::{ComputeTaskPool,
  TaskPoolBuilder}` (bevy_ecs does NOT re-export tasks in 0.20 — bevy_tasks
  is a direct dep, `multi_threaded` feature both ends).  `Formation` needs
  `#[derive(Clone)]` for the snapshot.
- **D13 after 02a-3**: L3 **6.7 ms/tick** (was 10.7; the plain-struct
  baseline was 4.1 — the entity-model overhead is now ~2.6 ms and shrinking
  as parallelism spreads).  L1 0.3 / L2 1.3.  The par pass also made the
  trace suite slightly faster (220 s).

### 02b-fix lessons (the editor/scene slice)

- **The JS-ism debt list grows a new class: out-of-range scan arithmetic.**
  JS scan idioms produce negative/over-end candidates and reject them with
  guards (`c >= least`); the *arithmetic itself* never fails.  Rust's usize
  panics at the subtraction (`want - dd` underflow) — lattice.rs's passage
  cut scanned `&[want + dd, want - dd]` and crashed at GAP-WIDE L3 (never
  hit by the L1/L2 fixtures).  Law: every JS `arr[i]`/arithmetic inside a
  scan must be range-guarded BEFORE evaluation, mirroring
  undefined/true-negative semantics.  Caught by the course-cycle smoke on
  day one — the tier paid for itself immediately.
- **The editor-error gap is closed**: check.sh now fails on ANY `^E ` engine
  error line (the water mesh's `array_len == 0` slipped the old grep, which
  only knew SCRIPT ERROR), and a new tier cycles all 9 courses × 3 levels
  through the same SimHost path the scene uses
  (`godot/tests/smoke_courses.gd` → SMOKE_COURSES_OK) plus the camera
  fps-independence probe (30 fps vs 144 fps must land the same pose).
- **Baked meshes, not @tool**: the editor shows the battlefield through
  `assets/terrain_default.res` (headless-baked by `godot/tests/
  bake_terrain.gd` via `tools/bake_terrain.sh`); the game rebuilds meshes
  at runtime through the same `MeshBuilder` (one source of truth).  Gotcha:
  `--script` runs have NO script class-name cache — `class_name MeshBuilder`
  is invisible there; preload the script file instead.
- **Billboard shader**: the quad's basis must be the VIEW-SPACE axes scaled
  by world units (`mv[0..2] = size`), not world axes fed through `mat4`
  columns — the latter degenerates (constant screen size, top-band squash,
  vanishing near the camera).  Pawns are now real objects: 18 world units
  tall, grounded at half-height, scaling with zoom.
- **Notes parked for later**: (1) CROSS L3's part-all-the-way-then-close
  behavior is outside the verified trace net (L1/L2 only) — verify against
  the JS harness before calling it a port bug (plan-05 material if it's the
  prototype's own behavior); (2) heavy courses (L3+) need the release .so —
  the debug build is ~10× slower (`tools/demo.sh --release`).

### 02b-fix-2 lessons (the ground + editor-nav slice, 2026-12-10)

- **The black patches were a coordinate-convention trap**: 04_world is Z-UP
  (ground = xy, height = z) — its `pushTri` flips normals on `nz < 0` to face
  the sky.  Our Godot mapping puts height on Y, so the faithful port flipped
  normals on the DEPTH axis: half the quads' normals pointed sideways/down →
  the sun lit the ground from behind → large black sections.  Adaptation law:
  when porting a render convention, identify which axis carries HEIGHT and
  flip on THAT, not on the letter of the code.
- **The prototype's ground is unlit + in-shader effects**: field tiles are
  flat colour × the zoom-scaled checker (`floor(world_ground/cell)`,
  ±9%, cell = TILE·CELL_TILES[2/4/8] by the camera's ppu band, thresholds
  CONFIG LOD_INDIVIDUAL 1.0 / LOD_COHORT 0.42); the apron alone is lit by an
  IN-SHADER sun (`0.55 + 0.5·max(0, dot(N, LIGHT))`, LIGHT = (−0.48, −0.36,
  0.80) z-up → (−0.48, 0.80, −0.36) y-up).  The JS vertex ALPHA carries the
  flag (0 field / 2 apron; branch tests `< 0.5`).  terrain.gdshader is
  `unshaded, cull_disabled` and reproduces all of it — the scene
  DirectionalLight never touches the ground.
- **Godot's PackedColorArray is 8-bit**: a 2.0 alpha flag clamps to 1.0 in
  transit.  The apron flag stores as 1.0 (behavior-identical — the shader
  branches at < 0.5); the bake guard asserts alpha ∈ {0, 1} and ny ≥ 0 for
  every vertex — this exact bug class is now gate-caught at bake time.
- **Editor camera vs scene camera**: a scene Camera3D is NOT the editor's
  view (Godot never syncs them); the "camera moves when I orbit" feel is the
  transform gizmo on a selected node.  Workflow: `EditorOverviewCamera`
  (a non-current Camera3D, scene data, framed on the field) + Ctrl+0 adopts
  its framing; the rig sets `_cam.current = true` in `_ready()` (runtime
  only).  Editor freelook: the scroll wheel WHILE holding RMB changes fly
  speed (the "WASD crawls" fix); Editor Settings → Editors → 3D for the base.

### 02c lessons (selection + orders, 2026-12-10)

- **`--script` SceneTree runs fire NO `_ready` during `_initialize`** — the
  main loop does not exist yet, so a scene added to root there never boots
  (the terrain bake only ever worked because SimHost is a GDExtension node
  that initializes on construction, not on ready).  Pattern: do scene work in
  the script's `_process` hook (SceneTree scripts: `func _process(delta) ->
  bool`, return true quits) — by the first frame, pending readies have fired.
  Found by the order smoke getting a null `scene.sim`.
- **Grab scene state through script properties, not node names** — the scene
  builds SimHost in `_ready` (no stable node name); `scene.sim` /
  `scene.input` are the stable handles for test drivers.
- **ImmediateMesh `surface_end` with zero vertices errors** ("No vertices
  were added") — guard the begin/end pair behind "did anything get added",
  or the empty-selection frames spam engine errors (the check.sh `^E ` grep
  would fail the gate).
- **GDScript type inference stops at Variant**: `var f := 1.0 - dict.t` in a
  loop over an untyped Array is a PARSE error ("Cannot infer the type") —
  annotate (`var f: float = ... float(dict.t) ...`).
- The pick rule (`pick_formation`) lives SIM-SIDE (D11): nearest member via
  the grid wins outright (`d = -1`), else closest `centroid() − bound_radius`
  (centroid = mean of member positions, anchor fallback — 03_sim:163).
- **The order round-trip witness**: H_ORDER = `748bb1ee5760c5e1` — GAP-WIDE
  L1, 300 steps, cohort 0 ordered to (1500, 900), through to 1500.  Pinned in
  BOTH `order_roundtrip.rs` (pure Rust) and `smoke_orders.gd` (through the
  scene's input path); check.sh asserts the smoke + zero engine errors.

### 02d lessons (the HUD, 2026-12-10)

- **The card line diverges from the JS by design (D14)**: the JS card showed
  vet chevrons + stamina% — the REVISED design canon removed stamina
  ("readable at a glance: no hidden decay stat", pillar 7) and vet is
  plan-03 recordkeeping.  Cards show: glyph · name · ×men, the colored state
  line (`STATE_LABEL · cohLabel`), the morale bar, the cohesion bar.
- **Bridge reads came from the ONE table**: `formation_glyph` via
  `tables::unit(f.dominant).glyph` (the Formation carries `dominant`, not
  `type_key` — that's the MEMBER's field), `formation_coh_label` via
  `tables::COH_BANDS`.  sim-gdext now depends on sim-data directly (legal:
  a downward read of the ONE table for presentation labels).
- **The 0.25 s HUD throttle + the card-key trick** (07_hud): cards rebuild
  only when `fi:men` membership changes; per-tick updates touch only
  bars/labels.  Display-only — the view-reads law holds; no sim writes.
- **Cards exist only for the selection** (pillar 7: exact meters on
  select/hover, the field itself carries the at-a-glance reads — the 02b
  cohesion brightening).  Strength line (`♙ n · ♟ m`) is the standing read.
- The HUD smoke leg lives in `smoke_orders.gd` (1 card, strength 19, H
  flips Help) — `HUD_LEG_OK` in check.sh.

### 02d-tweaks lessons (the card table + the sprite atlas, 2026-12-10)

- **The atlas bake**: glyph pixels are only reachable through a real render
  pass — `--headless` has a dummy RenderingServer and there is no
  `texture_get_image` in 4.7 — so `bake_atlas.gd` runs WINDOWED and captures
  a SubViewport (transparent bg, white modulate), one render frame per glyph,
  a `_process` state machine driving it (same pattern as smoke_orders).
- **The roster is TEN types** (pawn/bishop/knight/rook light+heavy + king +
  queen — king/queen have no variants), in chess-value order: pawnL, pawnH,
  bishopL, bishopH, knightL, knightH, rookL, rookH, king, queen.  The atlas
  bake's GLYPHS string and the bridge's `member_cells`/`formation_cell`
  (TYPES position of `f.dominant`) must stay in that exact order.
- **`pawnH` (31 px/s) vs `pawnL` (34 px/s) is already canon** in the ONE
  table — the overtake scenarios lean on it; `heavy_pawn_is_slower` pins it.
  A bigger demo delta would be a decision-ruled ONE-table change.
- **makeName ported verbatim** (01_util:35 — ADJ/NOUN/OF + the 55/30/15
  shape draws), oracle = JS-generated name vectors (`names.json`, regenerate
  via `tools/gen_name_fixture.mjs`).  "The Cheeses of Hunger" is canon.
- **Course formations keep their scripted names** — the replay comparator
  maps by `watch.name`; DF names serve scenario/demo musters (PARADE).
- **The PARADE course** (Rust-only, no JS oracle): heavy cohort parked
  mid-road at (560, 800) → (1300, 800); light cohort at (240, 800) →
  (2000, 800) — the natural overtake showcase.  It is now the SCENE DEFAULT;
  `PARADE_T30 = 169d799ae0fb1493` (re-pinned at D27; pinned in
  order_roundtrip.rs, asserted by check.sh's 3D-scene witness).
  `smoke_orders.gd` loads GAP-WIDE explicitly
  so H_ORDER stays GAP-WIDE's.
- **The cards are ALWAYS-ON** (one per cohort, bottom-centred table,
  playing-card proportions: DF name top, big atlas sprite, ×men, state ·
  coh-band line, labeled PRESSURE (0 until plan 03 — bridge stub documented)
  and COHESION bars).  Hovering a card sets `input.hovered` → amber ring +
  a lighter whitening on that cohort's men.
- **MultiMesh per-instance sprite cells**: `use_custom_data = true` +
  `set_instance_custom_data(i, Color(cell, 0, 0, 0))`; the shader remaps
  `UV = vec2((INSTANCE_CUSTOM.x + UV.x) / atlas_cells, UV.y)` and cuts with
  `alpha_scissor` (opaque pipeline — no transparency sorting for thousands
  of quads).
- **A stale node path survives its own runtime error silently in one leg**:
  the renamed `V/Morale` → `V/Press` threw "null instance" in _update_card
  while the leg's own assertions still passed — the gate's SCRIPT ERROR grep
  is what catches it.  Law: a SCRIPT ERROR anywhere fails the gate, no
  matter what printed OK.
- **The headless smoke CANNOT catch shader compile errors** — `--headless`
  uses a dummy RenderingServer that never compiles shaders, so the gate is
  blind to them by construction (the editor's real renderer caught
  `alpha_scissor` not existing as a render_mode in 4.7; the spelling is
  writing `ALPHA_SCISSOR_THRESHOLD` in fragment()).  Law: shader edits are
  verified in the editor or a windowed run, never by check.sh alone.  The
  windowed run itself then caught the second bug: **shading language
  comments are `//`, not `##`** (the GDScript comment habit is a tokenizer
  error there).  The windowed check pattern: `"$BIN" --path godot
  --quit-after 120` + grep for SHADER ERROR — two commands, no gate change.

### 02e lessons (the formation orders, 2026-12-11)

- **Removal is index-stable**: a merged-away cohort keeps its entity and
  slot in `core.formations` (the `fi` index space: `m.formation`, `_leader`,
  `_holdback.for_fi`, the fixtures) and is retired with `removed = true` +
  an army-roster splice.  The JS `removeFormation` splices its arrays; the
  Rust must not — every engine reader already checks `removed` first
  (anchor 24/168, routes 251, traffic 30/54/79/298/351, frame_gate,
  formation_systems).  `formation_count()` therefore includes dead cohorts;
  the view gates on `formation_alive`.
- **Spawning a Formation entity mid-battle is safe under §6.5**: same
  single-component archetype → `pair_q`/`form2_q` stay valid (the replay
  loader does the same).  The merge/split witnesses through 240+ ticks
  prove the schedule, the parallel pass and the fetch states all tolerate
  the new entity.
- **adopt_members must re-parent**: the JS `m.f = this` line was missing
  from the port (the muster compensates by writing `m.formation` before
  calling it); merge/split go through adopt_members, so the line went in.
  A no-op for musters — byte-green everywhere.
- **The dormant destFacing wheel (anchor ~902-923) is now live**: orderPlace
  is its only caller.  First exercise surfaced no bug — the placed cohort
  wheels onto the drawn facing inside the test bar (0.02 rad) every run.
- **gdext 0.5 `PackedArray` has no `.iter()`** — read through
  `as_slice()` (or `to_vec()`); and `for x in packed` doesn't compile
  (no IntoIterator on the borrowed form).
- **Witness pairing discipline**: a smoke leg that computes order arguments
  in GDScript (place_front's facing/files/anchor math, Vector2 = f32) must
  be mirrored by the Rust test driving THE RESULTING order arguments
  (bit-exact for axis-aligned drags through f64) — not the other way
  round.  H_PLACE pairs `place_front((700,500)→(900,500))` with
  `order_place(0, 800.0, 490.25, π/2, 15)`.
- **The alt-selection speaks battle indices, packed arrays speak live
  order**: `member_indices()` bridges the two; the split takes battle
  indices (stable), the rings read `member_positions_of(indices)`.

### 02e-tweaks lessons (the placement fixes, 2026-12-11)

- **The two slot-layout formulas in the port are NOT associatively equal**:
  `assign_slots_nearest` computes `rx * (col − half) * sp`, computeSlots/
  latticeFitsAt compute `(col − half) * sp` then `rx * along` — a 1-ulp
  difference.  Shared helpers must copy one formula per call-site family;
  the shape preview uses the fits/computeSlots form and the parity test
  proves the finished placement byte-matches.
- **The slots hang off the pose**: compute_slots after an order lays the
  lattice at the CURRENT anchor/facing — the body carries it to the dest.
  A "predicted places" preview must therefore lay the shape out at the
  DESTINATION itself (that is what preview_place_shape does, and the parity
  test checks it at arrival, byte for byte).
- **The goal-wait wait-point machinery tolerates indefinite waits** (the
  D22 probe stood a cohort at the wait point for hundreds of ticks with no
  drift; the 5-tick probe re-checks, the 6 px hold decays av) — the cut was
  the only escape hatch and it is gone.
- **The drag's facing is camera-relative by design** (D22): normalize the
  drag by the camera's right vector, face away (up-screen).  The smoke legs
  pin the yaw-0 witnesses; an orbited camera rotates the convention with
  the screen, which is the point.
- **gdext 0.5**: `Dictionary` is generic (`Dictionary<K, V>`); the untyped
  one is `VarDictionary`.  Values into a Variant position need
  ToGodot-ByValue, the ByRef macro list, or an explicit `&Variant`
  (`out.set("k", &slots_variant)`); `PackedArray` passes ByRef.
- **Shell heredocs strip leading tabs** — a GDScript file written through a
  bash heredoc arrives unindented and unparseable.  GDScript files go
  through the editor tool; heredocs only for flat text.
- **INSTANCE_CUSTOM is vertex-only** in Godot 4 shaders — a fragment read
  needs a varying (the sticker outline's cell comes through `v_cell`).
- **`godot/bin/libchess_sim.so` is the DEBUG symlink** (check.sh only links
  when missing) — never leave a release/demo copy there; a stale binary
  silently re-pins every view-path witness (it even self-confirms against
  stale .gd constants).
- **The courses gate's bars are measured artifacts** (courses_gate.rs
  BARS): re-measure with GATE_REPORT=1 after any engine touch that moves
  march dynamics, then update the cited numbers in the same commit.
- **The near-level tick window is 1900** — scripted halts land 1470–1850;
  a course that stops arriving likely grew a jam, not a route.

- **A jam that survives a fix means the repro differed** (D24): the
  settle-before-place ordering flipped the freeze from goal-wait to the
  follow-chain — probe the EXACT repro (same settle, same placement
  source) before writing the fix; cousin repros answer a different
  question.
- **Watch which formation a `Holdback.for_fi` names before gating on it**
  — the lane-keep branch re-issues the hold each tick with the holder's
  OWN anchor (`hold_d = 0`); a gate on the hold's geometry alone reads it
  as "pinned in place", a gate on the HOLDER's state reads it correctly.

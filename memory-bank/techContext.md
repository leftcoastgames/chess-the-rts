# Tech Context — stack, tooling, environment

## Locked stack (ruling D1, 2026-12-07 — do not relitigate)

- **Godot 4.7.2** via the Godots version manager (flatpak
  `io.github.MakovWait.Godots`); upgrade path: 4.8 when released, if feasible
- **Rust stable 1.100.1** (2026-11-25; refreshed from 1.93.0 at founding —
  ruling D8), edition 2024
- **gdext 0.5.6** — the `godot` crate, feature `api-4-5` (its newest API; the
  4.7 runtime loads API-4.5 extensions — ruling D5)
- **bevy_ecs 0.20.1** — standalone ECS; no bevy app, no bevy render
- **GDScript** for view glue only (scenes, HUD, camera, input)

## Layout

- `crates/sim-core` — the bevy_ecs simulation; NEVER a godot dependency
- `crates/sim-data` — the ONE table (constants, units, terrain, scenarios)
- `crates/sim-gdext` — the bridge (cdylib); depends on sim-core, one-way
- `godot/` — the Godot 4.7 project; `godot/bin/*.so` is built, not committed;
  `godot/bin/chess_sim.gdextension` is committed
- `tools/check.sh` — THE GATE; `tools/godot_headless.sh` resolves the binary

## Environment (facts)

- Godot binary:
  `~/.var/app/io.github.MakovWait.Godots/data/godot/app_userdata/Godots/versions/Godot_v4_7_2-stable_linux_x86_64/Godot_v4.7.2-stable_linux.x86_64`
  (`tools/godot_headless.sh` resolves it; `GODOT_BIN` overrides)
- Node v24.23.0 — reference-vector generation only (the JS parity pins)
- cargo 1.93.0; `gitea` SSH alias → 192.168.1.150:2222, user `git`
- Remotes: `origin` = `gitea:ssjmarx/chess_the_rts.git` (fetch) + dual push
  (gitea, `git@github.com:leftcoastgames/chess_the_rts.git`) — knkn pattern.
  **VERIFY BOTH after every push** (`git ls-remote` on each URL): a failed
  first push URL does not fail the push command, and its result is not
  retried by the next one (founding-session lesson, 2026-12-07)
- **Repo-local git identity `Corey Dunaway <corey@dunaway.io>`** — the global
  config is the Gmail identity; never rely on it here
- Prototype archive: `docs/reference/js-prototype/` — read-only; the JS
  prototype was a working copy, its tests are NOT part of this repo's contract
  (ruling D3)

## Code style rulings

- Rust: rustfmt defaults; 3-line `//!` module headers (produces / consumes);
  one-line `///` per pub fn; f64 in the core; `#![forbid(unsafe_code)]`
  everywhere except the bridge's extension entry
- GDScript: the CD50 law — `##` comments only, 3 opening lines, one `##` per
  function
- Commits: `scope: description`; gate green at every pushed commit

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
- **Node/V8 trig (atan2/sin/cos) comes from llvm-libc "shared" implementations and they
  DISAGREE with glibc on ~19% of inputs by 1 ulp** (measured: 3851/20000 engine-like
  atan2 pairs).  Consequence: BOULDERS L2 / CHANNEL L2 replay fixtures diverge on tick 1
  (member vy, 1 ulp) — their atan2 inputs land on a disagreeing pair.  GAP-WIDE passed
  1500 ticks only because a due-east march keeps atan2 inputs "easy" (dy = 0).
- Decision recorded: the v8-trig port (llvm-libc shared atan2/sin/cos → Rust) is its own
  slice at the head of plan 01e, BEFORE the three pinned traces can fully join.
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
- BOUNDARY TABLE (first passage-state mutation, probed): GAP-WIDE L1 never; GAP-WIDE L2
  tick 671; BOULDERS L1/L2 tick 551 (latShift), column at 872; CHANNEL L1/L2 tick 22
  (column immediately).  GAP-WIDE never calls astar; BOULDERS ~30 calls/run; CHANNEL ~33.
- buildPath/straggler/pocket-escape: 0 calls on every course probed (guard stays).
- edgeDist is called only from updatePassage — it belongs to 01f, not the route slice.


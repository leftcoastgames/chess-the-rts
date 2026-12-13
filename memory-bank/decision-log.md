# Decision Log — Chess: the RTS

Every ruling, dated, with its why.  New rulings append; old rulings are
corrected by new rulings, never silently rewritten.

## D1 — 2026-12-07 — Stack lock: Godot 4.7.2 + gdext + bevy_ecs

The game is built on Godot (rendering, UI, input, audio, scenes) with the
simulation core in Rust on **bevy_ecs**, joined by a **GDExtension** (gdext).
Human ruling at repo founding.  Godot targets the latest 4.x (4.7.2 now; 4.8
when released, if feasible).  `bevy_ecs` chosen — not the full Bevy engine — so
the core stays headless-testable and engine-agnostic: the JS prototype's whole
discipline (sim/view split, node harness, measured courses) depends on that.

## D2 — 2026-12-07 — f64 in the sim core

The prototype tuned every constant against JS f64 arithmetic.  The Rust core
computes f64 end to end; f32 appears only in `sim-gdext`'s boundary
(`PackedVector2Array`).  This preserves the measured behavior of the ported
tuning instead of re-tuning against float drift.

## D3 — 2026-12-07 — The JS prototype is archived reference, not a test contract

Human ruling: the prototype "was always just a working copy"; its tests don't
carry.  It lives read-only under `docs/reference/js-prototype/` (the 11
sources, both build scripts, and all three built pages — including the
recovered turn-3 build `unicode-field-battle.html` and the 2D Phaser variant
`unicode-field-battle-2d.html`).  Its **tuning tables and reports are canon**;
its test harness is not.  The course harness gets reborn as `cargo test` +
courses data (plan 01+).

## D4 — 2026-12-07 — Repo topology

In-place founding of `/home/corey/chess_the_rts`.  Gitea primary + GitHub
mirror via dual push URLs on `origin` (the knkn pattern).  Repo-local git
identity `Corey Dunaway <corey@dunaway.io>`.

## D5 — 2026-12-07 — gdext compiled against API 4.5, runtime Godot 4.7.2

gdext 0.5.6's newest API feature is `api-4-5`.  GDExtension compatibility is
within-major, so the 4.7.2 runtime loads the API-4.5 extension
(`compatibility_minimum = "4.5"` in `chess_sim.gdextension`).  Revisit when
gdext ships a 4.6/4.7 API; pinning the feature explicitly keeps builds from
drifting.

## D6 — 2026-12-07 — The gate

`tools/check.sh` is the single gate: fmt → clippy `-D warnings` → tests →
boundary audit (`cargo tree` grep for godot in the sim crates) → headless
Godot import + 10-frame smoke with the freshly built bridge.  Commit style
`scope: description`.

## D7 — 2026-12-07 — Determinism implementation

`Mulberry32` ported bit-exact from 01_util.js and pinned against
Node-generated vectors (seeds 42, 77, 20261205).  Fixed 30 Hz tick
(`STEP = 1/SIM_HZ`); single-threaded schedule; members spawn in deterministic
order.  Any change here is a determinism break and needs a ruling.

## D8 — 2026-12-07 — Toolchain refresh to stable 1.100.1

The founding build failed before compiling a line: `godot` 0.5.6 (MSRV 1.94)
and `bevy_ecs` 0.20.1 (MSRV 1.95) postdate the installed rustc 1.93.0
(2026-01-19).  `rustup update stable` → **1.100.1** (2026-11-25).  No other
Rust project on the machine depends on the old pin; a per-project rollback is
available via `rustup toolchain install 1.93.0` + `rust-toolchain.toml` if one
ever appears.

## D9 — the v8-trig port precedes the three pinned traces (2026-12-09)
Ruling: modern V8's trig (atan2/sin/cos) comes from vendored llvm-libc "shared"
implementations that disagree with glibc on ~19% of inputs by 1 ulp.  Full bit-parity on
BOULDERS/CHANNEL (and later all multi-cohort courses) requires porting llvm-libc's shared
atan2/sin/cos to Rust (`v8_trig` module) with bit-parity fixtures dumped from node.
Order of play: 01e opens with the trig port, then passages (01f scope) — both gate the
three pinned traces (GAP-WIDE L2 @671, BOULDERS @551, CHANNEL @22).  Math.hypot is DONE
(scaled form, parity-proven).  Rule: any new JS transcendental call site must map to its
V8 implementation, not glibc.


## D10 — 2026-12-09 — The sim core migrates to bevy_ecs now, under the oracle
The founding stack (D1) named bevy_ecs the sim core; the plan-01 parity port
landed as plain structs (Battle: Vec<Formation>/Vec<Member>, Member = 51
fields ≈ 400 B) because the JS reference is arrays.  Measured (release, incl.
the harness hash): FIELD L1 5.7 / L2 28.4 / L3 193.8 ms/tick vs the 33 ms bar,
scaling superlinearly (density-dependent contacts) — and every hot pass
streams Member's whole 400 B stride (~3 MB at L3, past L2 cache).
**Ruling:** migrate now, under the parity oracle.  Member/formation data
becomes components (SoA hot/cold: PosVel/Steer/MemberCold; Formation one
component per entity); the phase pipeline becomes a Schedule; Battle remains
the orchestrator owning clocks/rng/grid/field/astar as plain fields.
**Rejected:** the thin-shell hybrid (bevy wraps the monolith untouched —
accrues migration interest with every plan-03 system); staying plain-struct
(contradicts the tens-of-thousands scale goal; the measured stride is the
bottleneck candidate).  The oracle — 18 byte-exact traces, 27 replay
fixtures, the bars gate, the FIELD smoke — makes the refactor mechanically
verifiable; any drift fails loudly.

## D11 — 2026-12-09 — The view is real 3D: billboarded sprites over 3D terrain
The prototype's presentation (04_world/05_render) is a WebGL 3D pipeline:
heightfield terrain, world-upright glyph billboards, an orbit camera with
pitch.  The sim is strictly 2D; the view maps (x, y) → (x, h(x, y), y).
**Ruling:** Godot renders it in real 3D — Camera3D rig (pan/zoom/orbit/pitch,
04_world's camera math ports), terrain as a static mesh built from the field,
units as MultiMesh3D billboarded quads (one draw call per army; per-unit cost
the same class as 2D).  **Rejected:** 2D-first (certain view-layer rewrite
when 3D comes); faked 3D (manual y-sort of tens of thousands of instances per
frame is a CPU cost neither option has, plus engine-fighting, plus the same
rewrite).  Never per-unit nodes: 30k nodes die, 30k instances are nothing.

## D12 — 2026-12-09 — Plan-02 input scope
Box-drag select → cohort, R-click move order, Esc clear, Space center, P
pause, wheel zoom (ZOOM_MIN..ZOOM_MAX clamped), WASD pan.  Deferred: R-drag
facing orders, G merge, Alt-split (plan 03/04), attack orders (plan 03 — no
enemies until combat), deployment drags (plan 04).

## D13 — 2026-12-09 — The performance budget is a tracked gate, not a silent one
The prototype's level-III bar (33 ms/tick at full muster) is the target.
Tracked via `RUN_BENCH=1 cargo test --release -p sim-core --test bench`
(pure tick, no hashing) + the opt-in `BENCH_PHASES=1` per-phase timers in
update().  Numbers recorded in techContext per session; never blocking
check.sh (it runs debug), never silently ignored — a regression is a
dev-log entry with the cause.

## D10.1 — 2026-12-09 — revised: every man (and formation) is an entity
D10's first sketch deferred per-entity storage. **Overruled: every pawn, rook,
bishop, knight is its own bevy Entity** carrying the full fixed archetype
(PosVel / Steer / MemberCold / MemberId) spawned at muster; **formations are
entities too** (a Formation component per formation entity). Member identity
is a stable `MemberId(u32)` — the frozen plan-01 fixtures index members by it,
but it is not permanently "the JS index". The fixed-archetype law (§6.5) and
the explicit muster-order iteration law (§6.6) are load-bearing under this
model: walk order comes from the stored entity lists, never raw query
iteration, wherever order is certified.

**Amendment (02a-1c planning):** the ruling's WHY — the cohort is the smallest
unit the *player* interfaces with (~80 men): selection, orders, AI and morale
operate at formation level; the men are simulation-internal entities.  The
formation entity is therefore a command-level entity, not just architectural
purity — and it is what makes cohort-level mechanics (D15.2) mechanically
possible later: cohort resolution needs a cohort-level entity to hang it on.

## D14 — 2026-12-09 — the parity constitution
1. **Byte-identical is dropped as a requirement.** Plan 01 achieved
   byte-exactness as its verification *method* — 18 traces, 27 replay
   fixtures, the FIELD smoke — and stands complete as the port certificate.
   That exactness is not a standing constraint on the codebase.
2. **The standard going forward is closely-matched behavior**: the course
   bars, the watch reports, and determinism (same seed → same hash, every
   run, including through the bridge).
3. **JS assumptions baked into the plan-01 build are retireable debt** —
   replaced with idiomatic bevy_ecs whenever they get in the way of future
   development, via a recorded decision, verified against the behavioral
   gates. The inventory lives in techContext ("the JS-assumption debt list").
4. **Iteration beyond the initial port will change the expectations of the
   game's behavior.** The prototype is reference, not law — FIELD arrivals,
   balance, feel: the numbers are ours now.
During the 02a migration the byte fixtures remain the preferred *diagnostic*
(a refactor should change nothing); a red fixture is information, not failure
— diagnose, then either fix the regression or record a deliberate idiomatic
divergence and re-baseline/retire the fixture.

## D15 — individualized units are the contract; cohort-graduation is the first perf lever
1. **Individual units are committed** — per-man recordkeeping (kills, vet,
   hp) and future mechanics (individual XP) stay per-man.  The
   entity-per-man model (D10.1) is not a perf decision and is not on the
   table.
2. **When more perf is needed, the FIRST lever is graduating individual
   mechanics to cohort-level resolution** — chosen per-mechanic, by
   measurement, behind a recorded decision.  The known candidate: contacts'
   pair physics (the term that scales with density × count).
3. **No pre-optimization that breaks the currently-assumed contracts.**  The
   movement engine's per-man fidelity, as certified by the plan-01 fixtures,
   stays exactly as assumed until a measured need says otherwise.
Lever hierarchy when the 30k dream needs it: cohort-graduation (2) →
contract-preserving caching (e.g. the position mirror — changes no semantics,
so legal under (3), but second) → parallelism (02a-3) → never unsafe.

## D17 — in-order execution (standing directive)
Plans execute **in order**.  No cherry-picking slices ahead, no "while we're
in this file, also…" — jumping around from the plan is how things get missed.
A slice may be deferred or split, but the next work item is always the next
item *in the plan*.  The user's words, standing rule as of 2026-12-09.

## D18 — 2026-12-10 — camera handling is fps-independent, exactly
Camera (and all presentational motion) must handle identically at any
framerate.  Hold-keys use **rates per second**, and the smoothing chase uses
the **closed-form ramp solution** for a linearly-moving target:
`pose += gap·(1−e^(−k·dt)) + v·(dt − (1−e^(−k·dt))/k)` — the exact
discretization of `x' = k·(target − x)`, which composes identically at 30,
60, 144, or uncapped fps (verified: the smoke drives the rig at 30 vs 144
fps over the same 2 s hold and requires the *same* pose).  Two traps,
recorded because both were hit: (1) the naive per-frame lerp fraction is
fps-dependent (the classic bug); (2) even the correct formula double-counts
the ramp if the gap is taken to the *post*-advance target — the gap is to
the pre-advance target; the ramp term carries the motion.  Sim logic stays
on the fixed 30 Hz accumulator (never sees frame delta).

## D20 — 2026-12-10 — the doctrine, and the 02e/02f/02g restructure

The user ruled on what "done" means for the movement system, and restructured
plan 02's tail to deliver it **in order**: (1) the command surface must feel
perfect *before* combat — "move my army by itself" precedes "move my army
under fire"; (2) the doctrine: **no slippery modern-RTS movement — chunky
formations operated by competent commanders who navigate traffic jams, tight
corners, and dense terrain with a playbook of orders based on actual
close-order drill**; (3) the bar is measured — dense urban/fortified marching
as smooth as an open field (02g's batteries), not vibes.

The structure: **02e** — the remaining formation orders (R-drag frontage via
`orderPlace`, G merge, Alt-split) with Rust-native gates (no JS oracle — the
courses never exercise them); **02f** — the drill handbook: the playbook +
the scheduler + the training mask, opened by a design pass
(`docs/design/drill_handbook.md`) that a separate research agent feeds; plus
the **URBAN test course** (dense streets/plazas — the proving ground); **02g**
— the movement optimization batteries (jams, corners, passages, dense-muster
perf, smoothness-vs-training-mask).  **02d (HUD) stays next, in order.**

Rulings folded in: (a) the **D19 movement pins re-home from plan 05 to 02f**
— they are the playbook's first tranche; plan 05 keeps FIELD's
arrival/deployment work; (b) **today's plan-01 engine is canonically the
untrained baseline** — the prototype's measured jams are what an empty
playbook looks like, and the playbook adds plays on top (nothing built is
discarded); (c) **training manifests physically** — poor training disables
plays, and the missing play IS the jam/botched corner/disordered arrival (no
stat multipliers); (d) the R-drag frontage (02e) is the *manual* counterpart
of the column→line drill (02f's automatic play).

## D19 — 2026-12-10 — the movement pins are a binding backlog

The user pinned six movement-design items (smooth OPEN-RANKS interleaving by
individual spacing; column movement by wheeling one rank at a time; column →
battle-line deployment preserving rank order end-to-end; in-place facing
movements; the marching-drill playbook umbrella; movement noise for feel).
All six live in `docs/design/movement_pins.md` with their specs and homes
(**re-homed to 02f by D20** — the playbook's first tranche; plan 05 keeps
FIELD's arrival work).  Rulings: (1) the pins
are **binding and ordered**, not suggestions — they ride D17's in-order law;
(2) they are **post-port design changes** under D14 — behavior expectations
move deliberately, each behind a recorded decision, verified by bars +
determinism, with affected plan-01 fixtures re-baselined or retired with a
note; (3) none starts before the plan that owns it.

## D21 — 2026-12-10 — the palette law: terrain darker, armies brighter

The user ruled the contrast model after the light-red army got lost against
the light-brown terrain: **terrain is darker hues, armies are brighter
hues** — the ground reads as background for the units (the demo's dark
green / deep blue look was the target).  Rulings:

1. **Eight player-army hues, LOCKED** (red #E43B3B, blue #4D78E8, yellow
   #E8C51E, green #3FBF5A, orange #EE7E2D, magenta #D14FD1, cyan #35C8D8,
   purple #9A4DE8) — lives in `godot/scripts/palette.gd` (`class_name
   Palette`), the single source for scene scripts.
2. **Per-cohort hue-range jitter**: each cohort's colour is its army hue
   jittered ±8° hue / ±0.06 sat-val by the cohort's `color_id` — adjacent
   cohorts read apart even in perfect formation.  `Formation.color_id`
   (u32) = the formation index at muster; **no rng draw** (the battle rng
   stream is hashed into the frozen trace fixtures); the h2 serializer never
   emits it.  Forward semantics for 02e: split → fresh id; merge → the
   larger unit's id, or a fresh one for similar-sized joins.
3. **The cohesion light curve**: full colour at/above 2/3 cohesion; below,
   shading towards a still-quite-visible floor (0.65) — keeps "light = low
   cohesion" without vanishing units.
4. **The darker terrain palette** (view_terrain.rs, presentation-only — no
   oracle): plains dark olive, forest deep green, hill dark umber, rock dark
   slate, lake bed deep blue, apron darker still, water deep blue.
5. **The REJECTED tier**: the dark-rim / mass-carries-colour shader passes —
   hard no; the hollow/filled glyph convention stays, contrast comes from
   the palette law.
6. **The two-band per-cohort LOD** (the prototype's 3-band ladder, fixed):
   band **individual** at ppu ≥ 1.0 (CONFIG LOD_INDIVIDUAL) — the glyph
   billboards; band **cohort** below — ONE symbol per cohort (the dominant
   unit's glyph, large, army-coloured × cohesion-darkness) with a strength
   number (Label3D).  Per-cohort ±0.05 hysteresis; sim untouched.

## D22 — 2026-12-11 — the player's target is the single source of truth

The 02e play pass surfaced it: a cohort ordered onto ground held by a parked
friend had its order **cut** — the goal-wait probe (03_sim ~1050-1075) rewrote
`dest` to the nearest tile the friend does not cover (immediately when every
holder was parked, after GOAL_WAIT_MAX = 8 s when they were merely resting),
and the player watched their marker slide.  Ruled: **the player's input is
the single source of truth for a target.  Physical blocking is a reality of
the move — the block walks to the wait point, stands, and resumes the moment
the way clears; the target never moves.**  The cut is retired (it survives
for plan 03's attack leg only, dormant); `parked_at`/`resting_at` are
diagnostic-only.

Probe (env-gated, 1500-tick runs over all 18 course pairs): the cut fired 8
times, in OVERTAKE L1 (tick 785), OVERTAKE L2 (746) and CONVOY L1 (1115,
1187) / L2 (1017, 1022, 1172, 1493) — always the followers ordered onto the
fast cohort's parked spot (e.g. OVERTAKE L1 → (1904, 784)); never elsewhere.

The certificates: rather than retire JS parity for those courses, **CONVOY
and OVERTAKE were re-scripted** so no order point is ever parked on —
OVERTAKE's pawns halt at (1500, 800), CONVOY halts in depth at
1400/1700/2000 (the fastest cohort takes the farthest spot) — in BOTH the
Rust builder (`courses.rs`) and the JS harness twin (`run_course.mjs`);
traces and replays re-dumped from the live JS engine, bars re-derived
(CONVOY's stuck bar 2.4 → 3.2: the L2 pawn threading rides the cap like
FRIEND-LINE's crossings; OVERTAKE unchanged at 1.3).  The self-check held:
trace/replay/bars green **with the cut in place** on the new scripts, then
the cut removed and green **again** — byte-neutral on the whole net.  New
behavioral gate: `a_parked_friend_never_moves_the_target` (GAP-WIDE: walk to
the wait point, stand, resume onto the untouched target once the friend
leaves; `dest` asserted unmoved on every check).

Related rulings in the same pass (the 02e-tweaks turn): multi-select orders
spread shoulder to shoulder (drag shares / R-click spots, ordered left→right
along the line); the frontage drag is always read left→right on screen with
the facing away from the camera — perfectly predictable placement; the
placement preview draws every predicted slot at the individual level.

## D23 — 2026-12-11 — JS byte parity is retired; Rust is canonical

Ruled during the sizing pass: **we are officially beyond the need for JS
byte parity.  Every change to the game from this moment on is the new
canonical shape; tests that currently care about JS parity are updated to
instead test "does the system work in Rust".**  In force immediately:

1. The JS-oracle test set retires with its fixtures: the 1500-tick trace
   comparisons (h1/h2 + snapshots), the one-tick state replays and their
   loader, the static muster dumps, the trig/hypot/name/astar JS vector
   batteries, and the JS-derived bars — deleted, ~6 MB of `tests/reference/`
   with them.
2. They are replaced by Rust-native gates (`courses_gate.rs`): every course
   at every level runs **twice → identical hashes** (same seed, same
   battle), musters match the ONE table, the field is identical across
   builds, and the Rust-computed watch report meets **behavioral bars**
   (stuckMax / cohMin / scripted arrival) whose thresholds are *measured
   from these very runs* + margin — regression bounds, not inherited
   references.  FIELD joins the gate fixture-free at all levels.
3. The archived prototype stays exactly where it is (design reference, D3);
   `tools/proto/` stays with it, marked retired — no JS re-dumps, ever.
4. `v8_trig` / `v8_hypot` stay as the deterministic implementations (a later
   cleanup may swap std libm; determinism is per-build and the port is
   tested natively).  The sizing that motivated this ruling: the cohort
   sizes are ours — **40 / 80 (the canonical cohort) / 160 / 320**.
5. Sizing consequence accepted: the course frontage law
   (`files = map-height share / spacing`) is unchanged, so bigger levels
   march deeper blocks, not wider ones.

## D24 — 2026-12-11 — the goal owns its ground; the destination is frozen

Ruled during the arrival/preview pass (the 95%-freeze and the preview-snap
reports), from a LINE-UP probe that caught the real mechanisms:

1. **A cohort never stand-holds for a friend that itself has an order.**
   The probe showed a packed deployment deadlocked with *every* cohort
   holding for a neighbour that also had an order (`hold_d = 0`, `av = 0`,
   the waiver rotating to the next friend the tick it expired).  Marching
   friends press through; the contact pass resolves it; the march resumes
   when the way opens.  Two gates remain: within half a body length of the
   goal **no hold applies at all** (the seam freeze — the last stretch
   belongs to the goal), and a **parked** friend still holds (D23's
   goal-wait; arrival parks a body, and parked bodies are what latecomers
   queue against).
2. **The ordered destination is frozen at order time** (`dest_slots` +
   `dest_anchor`: the slots as issued, in the arrival facing, absolute).
   The view draws the frozen answer from the order until the arrival wheel
   completes — recomputing it from the moving body's slots is what snapped
   the preview at arrival and made the placement look like it rotated
   *after* standing on its spot.
3. **The frontage-drag facing is the clockwise perpendicular of the raw
   drag** (supersedes D22's always-away rule): a left→right drag faces away
   from the camera, right→left faces toward it, front/back drags face
   left/right.  The share order still reads left→right on screen.  The
   smoke's left→right legs are unaffected (both laws agree there).
4. **Camera**: orbit/tilt lives on MIDDLE-DRAG (horizontal yaws, vertical
   tilts; ~Q/E and Z/X rates per px); the middle press does nothing.  The
   right button keeps its order jobs only.
5. **Facing marks stand in front of what they mark** (a gap past the man's
   sprite / past the cohort symbol, matching the preview-arrow law), and
   per-man marks draw only on the formation's **outer edge** (front rank,
   both flanks, rear rank).  The strength label gains ground clearance.
6. **LINE-UP joins the demo dropdown** (the course carries its own share
   plan — view, gate and tests issue the identical placement), and its L1
   gate asserts what a player sees: every cohort's order **cleared**, on
   its planned anchor, the drawn facing wheeled on, ranks dressed (measured
   full deployment ~1700 ticks; gate bound 2400).

## D25/D26 — 2026-12-12 (offline turn 1) — the ultra-simple movement baseline

Delivered as an offline source drop applied to the tree (the patch scripts
it shipped with live as `tools/d26_*.py`; the pre-drop snapshot is the
local branch `exp/turn1-drop`).  Ruled by the user in the offline session;
banked here at the turn-3 landing.  In force from D26:

1. **The hand-coded traffic machine retires.**  `traffic.rs` (lanes,
   follow-yield, goal-wait politics — the plan-01g JS port) and `dress.rs`
   (`dressRanks`) are deleted; routing loses the friend fees
   (`friendFees`, `LastPlan.fc`).  The whole traffic law becomes: units
   march, bodies collide, contacts resolve.
2. **The slot law is the lattice at the MOVING anchor** (`compute_slots` →
   `static_slots`): each man's target is his own close-order place at the
   anchor's current pose, clearance-slid; the place's own motion feeds
   forward as his base pace.  Cohesion becomes shape-keeping
   (translation-invariant) — a marching block in good order holds high
   cohesion across the whole march.
3. **Bodies are the type's fixed radius** (`tables::body_r`; spacing +1 px
   across the roster) — pitch is formation geometry the styles may scale in
   flight, never the body.
4. **The contact markers** (`contact_t` / `mover_t` / `push_t` /
   `pressure_t`) mark friend overlap and ordered-press; `stuck_t` reads a
   man's miss against his place (dev-based), not his cohort's order.
5. **D22 stands, generalized (option A): the player's target is the truth;
   contested ground stays contested.**  An order point parked on a friend
   is never relocated, cut, or waited-around by the engine — the mover
   grinds against the press and the order stays live until the player
   re-issues.  Pinned by `probe_d26::probe_friend_shove` and
   `contested_gate.rs`; D24's goal-wait/hold politics are retired with the
   traffic machine.
6. The formation orders (move/stop/place/merge/split) keep their contracts;
   the facing is the order's from the moment it is given (no arrival
   wheel), and the frozen destination (`dest_slots`/`dest_anchor`) survives
   as the view's read.

## D27 — 2026-12-12/13 (offline turns 2–3) — the movement-style bench, the trials ladder, and P16 the passage of lines

Delivered as the turn-2/turn-3 offline drops (`experimental/
chess_the_rts_turn3.tar.gz`), landing on D26.  Ruled by the user in the
offline sessions; banked here at the turn-3 landing.  In force from D27:

1. **The movement-style dial** (`styles.rs`, `CoreState.movement_style`):
   six slot-target laws sharing the whole engine — BASE (the D26 baseline),
   SWARM (the retired D26 stretch law, kept as the honest exhibit),
   GOVERNED (the cohesion governor: the anchor's cruise scales with the
   in-place fraction, never faster), YIELD (the per-man dress-right step
   under a genuine passer's press), DRILL (the ramped open-ranks interleave
   pass, pitch ×1.6 with the half-place pair offset), GOVERNED+DRILL
   (`GOVDRILL`).  Doctrine: `docs/design/movement_styles.md`.
2. **The trials ladder** (`trials.rs`): 28 stress courses in seven families
   × L1–L4, geometry scaling WITH the level's frontage — the movement test
   battery (02g's plates) — with the bench (`tests/movement_bench.rs`)
   measuring per-cohort arrive/land, pace, cohesion, stuck, contact and
   cost per style, and the contested-destination gate
   (`tests/contested_gate.rs`) pinning option A under every style.
3. **P16, the passage of lines** (`passage.rs`): a standing cohort opens
   lanes for a genuine crossing passer (plan drawn once from the closed
   stand, latched in `Formation.pass_frame`; places march at PASS_OPEN_V
   and walk home on the rear-clear), and the passer extends its files,
   capped by a flanking stand's ground.  Carried by YIELD, DRILL and
   GOVDRILL.  The drill handbook's first implemented play.
4. **The viewer** (the user's ask): the trial ladder joins the course
   picker behind a separator, and a **Style dropdown** in the HUD switches
   the movement model on the live battle (mid-run) — the bridge gains
   `load_trial`/`trial_ids`/`trial_family`/`style_keys`/`set_style`/
   `style_key`; `smoke_trials.gd` gates it (28 × 4 built and stepped, the
   dial round-trips AND provably changes the march, PARADE_T30 unchanged).
5. Courses-gate re-baselined at D27 semantics (2700-tick L1/L2 window, bars
   measured from these runs, NO_ARRIVE empty); witnesses re-pinned —
   PARADE_T30 `169d799ae0fb1493` (order_roundtrip.rs, mirrored by
   check.sh), H_ORDER `52b888987ba41194`, H_PLACE `9ada3c8d3d7a9b4e`,
   H_PLACE2 `ef9dd34999a0dc33`, H_MERGE `bf41ac204e427071`, H_SPLIT
   `486f2aa55d529ef5` (mirrored verbatim by smoke_orders.gd).

## D28 — 2026-12-12 — SMOOTH, the candidate movement paradigm (the two-orientation march)

Ruled by the user after free-play findings, from the D27 reference set.
SMOOTH keeps every reference style byte-identical (the witnesses hold) and
adds a seventh dial entry as the promotion candidate: if it survives
measured scrutiny it becomes the new BASE and the turn-3 experiments
retire.  In force from D28:

1. **The definition**: BASE's moving-anchor lattice + **the governor**
   (out-of-step men catch up: `creep_mul = GOV_MIN + GOV_SPAN × the
   in-place fraction`, the GOVERNED law) + **YIELD's laws** (the per-man
   dress-right step under a genuine passer's press, and P16's lanes) +
   two SMOOTH-only laws below.  P16 draws its road on the **line of
   march** (the velocity bearing while moving, else the facing) — a
   cross-body passer gets lanes its men can actually walk.
2. **The two-orientation march**: the formation's single `facing` splits
   into `facing` (the body: which way the men look) and `lat_facing`
   (the footprint: how the lattice is laid out).  The five laws, verbatim
   from the ruling: never wheel or rotate — the body moves along its path
   from tick 1; world-relative places — the NW man lands on the NW corner;
   the march's front is the leading edge in the direction of travel; a
   turn in place moves nobody (the placement on the standing anchor with
   unchanged files swaps ONLY the body facing); march facing ≠ final
   facing — on the march the body faces the travel bearing, at arrival
   the bodies take the footprint's facing in place (`facing := 
   lat_facing`), nobody moves.
3. **World-relative assignment** (`assign_slots_world_relative`,
   lattice.rs): the four world-corner men are LOCKED to the arrival
   lattice's four world corners first (the spec's own words), then the
   remaining men take places by the globally closest free (man, place)
   pairs, one greedy pass scored **at the marcher's pose** (indices are
   translate-invariant, so `record_dest_slots` maps the same places onto
   the destination).  Scoring at the destination is the classic failure —
   the march distance dominates and the orders invert; sorting men onto a
   transposed grid (the zip) rotates the block instead.  Both failures
   are measured in the gates' history, not asserted here.
4. **The order path**: both facings take the arrival facing at order time
   (`facing = lat_facing = facing_n`) — for the references they are
   always equal, so nothing moves; for SMOOTH the split happens in
   `style_smooth` (the travel-bearing write) and the completion block
   (the arrival turn).  A turn in place is detected in
   `order_place_inner` (within `TURN_IN_PLACE_MAX_SPACING` of the anchor,
   unchanged files) and returns after the body-facing swap — no order, no
   lattice change, nobody moves.
5. **The trials** grow to 32: TURN-90 (the world-relative exhibit),
   MARCH-TURN (mustered west, placed south — the travel-bearing march and
   the arrival turn), TURN-IN-PLACE, PASSAGE-SIDLE (the FLANK geometry
   with the mover placed across its course — the march-frame road's
   exhibit).  The bench matrix is 7 styles × 32 trials × 4 levels.
6. **The gates** (`tests/smooth.rs`, six): the corner law (the world-SW
   man's assigned place IS the world-SW corner), the quadrant law
   (measured about the anchor, centre-line men exempt — they have no
   quadrant), order preservation (x-inversions under 20%), the no-collapse
   bar (radius ≥ 90% through the morph; BASE's indices pull it to 76-78%),
   the arrival turn (facing := lat_facing, drift under 0.5 px), the turn
   in place (no order issued, drift under 0.5 px), the march-frame road
   (lanes open for the cross-body passer, no along-course stretch), and
   determinism.  `smoke_trials.gd` grew the SMOOTH_DIVERGE witness (BASE
   and SMOOTH hash differently on TURN-90).
7. Measured (the gates' own runs, L1–L4): the world-relative morph holds
   the block's radius at 92-99% where BASE's rotation collapses to 76-78%;
   recovery to ≥90 cohesion 5.4/8.9/16.3 s at L1/L2/L4; the cross-body
   passer arrives at pace with its shape (the facing-frame road under the
   references never opens lanes and stretches the mover).  The full bench
   matrix regenerates with the report at landing.

## D29 — 2026-12-12 — the corridor law (the JIT narrowing) and mobile-to-mobile lanes

Ruled by the user from two SMOOTH gaps seen in free play and the bench.
Both laws are SMOOTH-only — the references stay byte-identical.  In force
from D29:

1. **The corridor law (styles.rs `smooth_corridor`)**: a marching SMOOTH
   cohort narrows in flight by the MINIMUM necessary to fit the ground
   ahead, as a just-in-time transformation — no phase, no snap.  The
   corridor is probed along the line of march (the anchor plus the
   look-ahead; the span walked in whole tiles, exact against the
   tile-aligned walls — the clearance map is tile-quantised and lies by up
   to a tile either way).  Two stages, minimum first, per the ruling:
   **close ranks** — the lateral pitch compresses to fit (no man changes
   his relative place; no re-assignment); when even the closed ranks
   cannot fit, **the fold** — the minimum number of OUTER files steps back
   into the inter-rank gaps and in to the inner edge (`narrow_slots`), the
   ranks opening to hold the bodies (`min_row` = the body diameter + skin:
   the half-depth interstice overlapped the contact distance and jammed —
   measured, then fixed), the men re-assigned world-relative over the
   folded layout on each fold-count change (only then).  Restore in
   reverse as the corridor widens (hysteresis `NARROW_WIDEN`; the fold
   fires within `NARROW_LOOK_T`/`NARROW_LOOK_MIN` of the ground).  The
   destination lattice stays the drawn shape; the per-place clearance
   slide remains the sub-place fallback.
2. **Mobile-to-mobile lanes (passage.rs)**: P16's roles are per-pair, not
   per-formation — a MOVING cohort yields to a faster mover on its course
   (the slower opens for the faster; ties to the higher index) and opens
   lanes on the line of march while both keep marching.  The link's
   closing pace counts the stand's own motion (`(p.av − h.av)·road` — for
   a standing stand this is byte-identical to before); the plan's
   per-place offsets ride the moving cloud unchanged.  The mobile stand's
   ramp lives on its own field (`lane_k`) — the extension keeps `pass_k` —
   so a mover holding both roles never fights itself; the stationary
   path's `pass_k` semantics are untouched.
3. **The trials** grow to 34: DEFILE-CLOSE (the corridor fits the closed
   ranks only — the pitch compresses, no fold) and DEFILE-FILE (the
   corridor fits only the folded block — the fold fires, restores after).
   The gates (`tests/smooth.rs`, eight): the corner law, the quadrant law,
   order preservation, no-collapse, the arrival turn, the turn in place,
   the march-frame road, the pitch-without-fold gate, the fold-and-restore
   gate, the mobile-lane overtake gate, determinism.
4. Measured (the gates): CLOSE compresses the pitch 14 → 12.6 at 10%
   worst contact, cohesion floor 94.8; FILE folds 3 of 10 files (the
   minimum), frontage 91.9 px inside the 96 px gap, restores, arrives at
   50.2 s; the overtake — where BASE's overtaker never arrives and the
   contact reads 91% — SMOOTH's overtaken cohort opens lanes to full and
   BOTH cohorts complete at 64% contact.  Bench matrix 7 × 35 × 4,
   regenerated at landing.


## D30 — 2026-12-13 — the stance law (column movements) and the corridor-aware planner

Ruled by the user from free play: a 90-degree wheel on ordinary R-drags,
then the ghost march (the anchor through the wall, the men at the face).
SMOOTH-only.  In force from D30:

1. **The stance law**: the wheel is the nearest EDGE onto the line of
   march — capped at 45 degrees, engaged only by the march's obliqueness
   (the offset from the footprint axis, deadband ~8 degrees), never by
   ground proximity.  A 90-degree path turn folds the offset to zero: no
   column movement, just the D28 facing change.  Equal-and-opposite
   realignment on exit; the arrival turn restores the drawn facing.
2. **The corridor-aware planner (routes.rs)**: SMOOTH's A* plans at the
   column stance (`2*body_r + margin`) — the corridor law can honour the
   route it draws.  The straight weigher and the string-pull keep the
   drawn stance.  The references plan at the drawn want everywhere (the
   style-agnostic version regressed BOULDERS BASE to cohesion 0: the
   search's narrow stance is a SMOOTH privilege).
3. **The probes measure tile truth** in 8 directions (a diagonal
   channel's width only shows in a walk that cuts it; `passable()`'s body
   margin lied by 40 px).  The fold RELAXES when the wider stance fits.
4. **The trials** stand at 35 (DEFILE-CLOSE re-sized one tile under the
   drawn width; DEFILE-FILE threads end-to-end; DEFILE-CANT parked for
   the propagating bend).  The gates re-lawed from measurement: CLOSE —
   compression forced, folds <= 2 (the corner dips), contact <= 70%,
   floors >= 40; FILE unchanged (the fold engages, restores, arrives).
5. **The viewer ruling**: the R-drag places fronts at BOTH LOD bands;
   a transient pick miss no longer degrades a front into a move.

Next (ruled, not built): the propagating bend — the pivot is the route
VERTEX; each rank turns as it passes it; the bent-lattice generator.

## D31 — 2026-12-13 — the committed march width and the buffered A*

Ruled by the user from free play: the marching width OSCILLATED in
complicated ground (boulders), and the A* clipped obstacles it had room
to avoid.  In force from D31:

1. **Law A — the width commits once per plan.**  At `set_route` the whole
   route is walked (the tile-truth probes) and the narrowest span fixes
   the shape — the minimal folds + pitch — for the ENTIRE movement; the
   per-tick corridor solve, the sticky, the hysteresis and the relax loop
   are retired.  On replan the walk runs again.  The commit morphs at the
   order (dress for the corridor before setting out) and releases in a
   window before the landing.  This SUPERSEDES D29's just-in-time width:
   the JIT principle survives in the bend (the pivot stays per-rank).
2. **Law B — the buffered A*.**  `tile_fee` takes a floor and a
   preference: below the floor the search refuses (SMOOTH: the column
   stance); from the floor to the drawn width the quadratic surcharge
   ramps — wide detours and gap CENTRELANES win on price.  The
   references keep the pre-D30 pricing exactly (floor 0, priced by the
   drawn want): the narrow search stance is a SMOOTH privilege.
3. **The cascade.**  The fold count commits as a TARGET; the applied fold
   walks toward it one settle-gated step at a time (gated by the cohesion
   metric — "a marching block in good order"), in both directions: the
   commit forms the column by walking; the release (while the REMAINING
   route is wide — a monotone check that cannot flap) un-walks it.
4. **Measured** (the gates): CLOSE L1 compression 12.7, floor 60.2,
   contact 32.5%, arrives 50.1 s — the funnel HALVED against the per-tick
   solve; the floors re-pinned from measurement (12/18).

Next (ruled, designed, not built): the propagating bend — D30's "Next",
now the only open piece of the column-movement law.

## D32 — 2026-12-13 — the propagating bend (built; the channel tuning open)

The column movement as drilled: the pivot is a PLACE on the route (the
vertex where the leg bearing changes), and each rank turns as IT passes
it — the front first, the seam sweeping back, the straighten on the far
side.  Built from the row abstraction: `narrow_rows` (the committed
folds/pitch as rows) + `bend_slots` (each row at its own arc, abreast of
the route's smoothed local direction; the rank's cant = the nearest-edge
fold of the local offset, <= 45 degrees, deadbanded).  `narrow_cant`
became the march's ENGAGEMENT (0..1 — a standing cohort holds its drawn
facing).  The commit's width solve went canted (cos·width + sin·depth per
sample).  The law holds (max |cant| 40.2 on the channel); the channel
march still jams under the wheel+fold interaction — DEFILE-CANT parked,
the canted-solve tuning is the open piece.  The battery (9 gates) green;
the references never enter the bent path.



## D33 — 2026-12-13 — the drill route, the shear-paced wheel, the front-rank metric; SMOOTH is the default

Four rulings from the viewer, one law each.  (1) THE DRILL ROUTE: the
march is executed against the route SIMPLIFIED to the fewest straight legs
that clear the ground (greedy farthest-visibility, half-a-tile chord
tolerance, every candidate leg re-tested at the search's hard floor) — the
column movement fires once per REAL turn, never at octile jitter.  SMOOTH
only; the references keep their exact routes.  (2) THE WHEEL'S TEMPO: the
seam window is the block's HALF-FRONTAGE and the anchor eases 0.5x ONLY
while the rows disagree (the shear) — a uniformly canted stance marches at
full pace; the wheel is a local, transient event, not a march-wide crawl.
(3) THE FRONT-RANK METRIC is the gate: after the march the front rank is a
straight line perpendicular to the travel (<= 0.6 spacing), the ranks
behind hold the rank depth and straightness, and the block recovers to
cohesion >= 60 — the DEFILE-CANT gate un-parked on it.  (4) SMOOTH IS THE
PRODUCT DEFAULT: the bridge, the engine ctor, the viewer's dial and boot,
the bench smoke subset, and a smoke assert all default to it; the
references retire toward exhibits.

Engineering truths banked with the rulings: the span across a march is
measured ACROSS THE ROUTE'S OWN BEARING (an 8-direction min lies twice —
the wall face ahead on open ground, the oblique crossing in a skewed
slot); the stance-floor A* falls back to floor 0 (never to the goal ghost
— the old desperation fallback ghosted anchors through walls); the DEFILE-
CANT carve must be tile-CONNECTED (a 2.53-rows-per-column strip is not a
corridor — rebuilt at 45 degrees, ~68 px); the width commitment is
MONOTONE against replans (deepen, never relax — the release owns the
relax) and the fold cascade carries URGENCY (the ground ahead demands the
fold now: fold through the crush, never deadlock wide at the wall).

Measured: DEFILE-CANT L1 arrives 96 s / L2 117 s through the diagonal with
max |cant| at the 45-degree cap, the metric reading front dev 0.1 / 0.4 px,
rank gap err 0.0 / 0.1 px — the drill-book end state to a tenth of a
pixel.  The battery 10/10; PARADE_T30 and every reference witness
unchanged; SMOKE_TRIALS OK with the SMOOTH-default assert.


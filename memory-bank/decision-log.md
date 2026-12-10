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

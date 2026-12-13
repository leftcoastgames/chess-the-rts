# chess_the_rts — Optimization Proposal

**Scale path to tens of thousands of members on CPU, plus a measured crush/cohesion model.**
Based on the full design conversation, grounded in a line-by-line read of both archives (`chess1` = crates `sim-data` / `sim-core` / `sim-gdext`; `chess2` = docs + JS prototype reference; the `godot/` tree itself was not in either archive, so the view layer is assessed via PROJECT_MAP).

---

## Part I — Background: the original vision and how it was rescoped

### The starting brief

The original brainstorm targeted a "solo dev Rome: Total War": RTW-release visual fidelity (2004 bar ≈ 1–2k tri soldiers, 256–512px textures — genuinely indie-viable, and RTW itself used 2D sprite impostors for distant troops), simulation scaling to historically accurate battle sizes (Lugdunum, ~150k total per Gibbon/Graham; Cassius Dio's figures can be read as up to ~300k), and a crush-first combat thesis: drive battle outcome with crowd crush and stampede mechanics instead of toggled abilities/spells. The historical alignment is the design moat — ancient-battle scholarship (Goldsworthy's *Cannae*, Sabin's *Lost Battles*) holds that most casualties came from the rout: trampling, suffocation in the press, pursuit. Polybius gives ~70,000 killed at Cannae, with sources describing men dying in the press without wounds. A crush-driven simulation reproduces that death distribution automatically, with no scripting.

The numerics made 150k look feasible but pointed at GPU territory: ~40 MB hot data for 150k agents (trivial), 9M updates/s at 60 Hz (trivial on GPU, out of reach for CPU contact-rich physics), ~1M+ contact pairs in crush zones, and rendering as the real bottleneck (150k skinned meshes ≈ 200M+ tris/frame — nobody draws that; you draw 10–20k near-field meshes and impostor the rest).

### The three-ring simulation LOD (the original architecture)

- **Ring 0 — Command layer** (CPU, 5–10 Hz): units as blobs on a coarse wargrid; orders, HPA* hierarchical pathfinding, formation boundaries, optional order-latency via messengers.
- **Ring 1 — Continuum layer** (GPU, 30–60 Hz): density/velocity fields on a 0.5–1 m grid; pressure rises with density (crowd-science thresholds become literal simulation thresholds — ~4.7 persons/m² standing tolerance, ~5/m² crush risk, 6–7/m² phase transition, per Keith Still / UK Green Guide); flow solved toward formation goals via Eikonal/continuum methods; pseudo-agents are particles advected by the field.
- **Ring 2 — Agent layer** (GPU, 60–120 Hz): full capsule agents with soft-contact physics (PBD, Müller et al. 2007) within a camera/hotspot radius; shield-wall interlock, falling, trampling, suffocation.
- **Ring 3 — Statistical far field** (CPU, ~1 Hz): beyond-camera formations resolve as Lanchester-style aggregated attrition plus morale drift.

HPA* (Botea/Müller/Schaeffer 2004) is the ring-0 tool: cluster the map, find entrance gates, precompute intra-cluster paths, search the tiny abstract graph. Near-optimal at 10–100× faster searches. Gates route armies through chokepoints — exactly where crush cascades live — and HPA* decides *where* formations go while the continuum layer decides *how* the mass flows.

### The rescope, and the ruling that follows from it

The current game is much lower-scope: CPU-only, Godot-based, bevy_ecs sim core + Godot viewer, still finishing pathfinding, with a **tabletop wargame identity** and crush modeled as a modifier on a `cohesion` stat. The simulationist three-ring design is not right for it. The consequence for the scale goal (tens of thousands of members):

> **Do not go GPU for this game.** It would break the determinism story (07 §6 — fixed 30 Hz seeded tick, hash-gated) for a problem that doesn't exist yet. The path to tens of thousands is data layout + contact-pass parallelism + a deviator fast path, all CPU. The three-ring/GPU design remains documented here as the ancestor of the rescope and the fallback if the project ever changes identity again.

---

## Part II — Assessment: the architecture is already the scalable one

**Pathfinding is not the problem.** The single most important decision for scale is that **the mover is the formation, not the member**. `plan_route` (routes.rs:200) runs per cohort, on a shared per-tick work budget (40k, Deferred → replan next tick), over 32px tiles — at L4's 144×100 tile map that is a worst case of ~14k nodes, trivial. Members chase lattice slots; the A*/string-pull/traffic/dress stack runs tens to hundreds of times per tick, not 20,000 times. The traffic/lanes/yield polish is *gameplay* work (the 16-course gate), not *scale* work — do not re-architect it for size; it won't be where the milliseconds are.

Already right, keep as-is:

| What | Where | Why it matters for scale |
| --- | --- | --- |
| Fixed 30 Hz deterministic tick, seeded, hash-gated | per 07 §6 | Multiplayer/replay-ready; the gate every refactor must re-pass |
| Contact pass batches per-pair reads into flat arrays | contacts.rs:76–93 | Already halves per-pair World fetches |
| Movement thread-parallel with frozen formation snapshot (D16) | battle.rs:1501–1523 | `mq.par_iter_mut(world)`; per-member writes only, proven bit-identical |
| Cohort-LOD tier in the view | PROJECT_MAP | The visual half of the scaling story already exists |
| Per-tick work budget for route planning | routes.rs:200 | Route cost is bounded regardless of member count |

**The wall:** bench.rs:66 remembers the enemy — the JS prototype ran **111 ms/tick at 15k members**. The budget is **33 ms**. Everything below is how to beat that wall at 20k+ and then keep going.

---

## Part III — The tick budget at 20k members: four cost centers, in order of impact

### 1. Storage indirection (the big one)

Every member is a bevy Entity (D10.1), and every read/write goes `core.members[i] → world.get::<Member>()` — an archetype-table fetch per access. `resolve_contacts` probes the grid and calls `world.get::<Member>` per candidate (grid.rs:91, contacts.rs:116); cohesion sums do it per member; traffic, anchor, and dress all repeat the pattern. Meanwhile `Member` (battle.rs:50) is ~45 fields / ~370 bytes with `Option`s, waiting for the measured hot/cold split (plan 02a-1b, D13-gated). At 20k members × dozens of touches per member per tick, this dominates everything.

**Fix — go past hot/cold to a dense SoA hot table in `CoreState`**, indexed by battle index:

| Column group | Columns | Type |
| --- | --- | --- |
| Pose/velocity | `x, y, vx, vy, dvx, dvy` | `Vec<f32>` |
| Order/deviation | `dev` | `Vec<f32>` |
| Sidestep/shove state | `side_x, side_y, side_t, push_t` | `Vec<f32>` |
| Crush/pressure | `pressure_t, stuck_t` (+ proposed `crush_acc`, `spacing_dev`) | `Vec<f32>` |
| Flags/shape | `dead, r, formation` | `Vec<u32>`/`Vec<f32>` |

Cold bookkeeping (`part_with`, charge state, checkpoints, `Option`s, event history) stays in a `Vec<MemberCold>`. Keep bevy_ecs — formations stay entities, the schedule stays — but member phases become plain slice loops with zero indirection. Realistically **3–10× on the hot phases**, and the bridge simplifies: `member_positions` becomes a memcpy of a column, not a per-member fetch loop.

### 2. f64 → f32 in the hot table

D2 (f64 core) existed for JS byte-parity; D23 retired the JS oracle, and the dev log already calls v8_trig "a later cleanup candidate." The hot passes are bandwidth-bound at scale; f32 halves the traffic. Positions live in 2400–4608 px, where f32 resolution is ~0.0005 px — irrelevant (see Part V, precision). IEEE `+ - * / sqrt` are deterministic on the same code across platforms, so determinism survives; **keep v8_trig/v8_hypot** as the portable-deterministic transcendental core — that's now a feature, not parity baggage. Rule it as a D-decision, re-pin the witnesses once (H_ORDER, PARADE_T30, the courses hashes), done.

### 3. The contact pass is serial and order-load-bearing

contacts.rs:100 — two sweeps with `again`, seen-cap 48. It is both the worst case and the best moment: CHANNEL's canyon crush is exactly where candidate lists saturate and CPU time spikes. Fixes, in order:

1. The grid probe closure should read **flat snapshot columns** (`x, y, r, formation, weight, melee, charging, dvx, dvy`), never the World. Currently `tables::unit(type_key)` is re-looked-up per pair — hoist weight/spacing/melee into the per-tick snapshot.
2. Size the grid cell so a query touches ≤ 4 cells; replace `Vec<Vec<u32>>` buckets (grid.rs:13) with a **counting-sort rebuild** (cells as ranges into a sorted member list) — 20k inserts into thousands of tiny `Vec`s has real allocator cost. Reuse `dead_of`/`f_of` scratch instead of allocating per tick (contacts.rs:77).
3. Then parallelize with **disjoint spatial batches**: sort members by cell; process red/black cell sets alternately so no pair is touched twice concurrently. Outcomes shift slightly — permitted under D23/Rust-canonical; pin new witnesses and re-measure the course bars. Expect the biggest single-tick win here.

Note on order: the live x/y reads in the probe are deliberate ("earlier pairs' corrections must shift later pairs' distance filters," contacts.rs:84) — the sequential sweep's semantics are load-bearing, which is exactly why parallelism needs the red/black batching rather than naive chunking.

Also cheap: battle.rs:1506 clones *every* `Formation` (including members/slots arrays) every tick for the frozen view. Build a small per-formation snapshot struct of only what `move_member` reads, in one reused buffer.

### 4. The view loop

Per PROJECT_MAP, `_update_members` places every man per frame from GDScript. At 20k that is a GDScript iteration per man per frame — the wall — and it wastes work on cohort-LOD men whose glyphs aren't even drawn. **Fix:** assemble the entire MultiMesh buffer in Rust (positions, colors, cohesion are already owned there), expose one `PackedFloat32Array`, and do `multimesh.buffer = buf` once per frame in GDScript — Godot's native memcpy path, no per-instance calls. Only assemble instances for members above the individual-LOD threshold; below it the cohort symbol tier carries the visual, and those members' instances stop being touched altogether.

---

## Part IV — The door to 100k+: "simulate the deviators, render the conformers"

The scaling move uniquely available to the tabletop identity, already latent in the engine: a settled cohort's men *are* its slots — the lattice is ground truth for both sim and view. A member with `dev < ε`, no contacts, in a formation whose anchor hasn't moved, costs a grid insert and nothing else. Gate `move_member` with that fast path; wake on: contact, order, march, dress, rout. A standing 60k-man army simulates for nearly free; per-member cost is paid only for the engaged, marching, and dressing minority — precisely where the drama and the camera are. Cohesion of frozen formations needs no recomputation (mean_dev ≈ 0). Pin behavioral witnesses for the wake conditions; this becomes the spectacle tier for trailers.

**Sizing honesty:** with fixes 1–3, 20k members should land well inside the 33 ms budget in release on a desktop CPU; 40–50k feasible; beyond that the deviator fast path is what carries the count — not GPU anything.

**Why tens of thousands is mechanically safe to support:** the combat model is geometry-bounded lethality (01 §1) — per-unit kills-per-second doesn't rise with battle size. The shove game *is* the spectacle at that scale (front compression, canyon crush, edge-rout cascades with the white flash), and the same `crush_acc` accumulator can drive the procedural crushing-glass audio (08 §9's policy) — the wall-of-sound effect that sells 20,000 men for a few thousand lines of already-planned work.

---

## Part V — Crowd crush and cohesion: keep it a stat, but make the stat *measured*

### The gap in the current implementation

Crush as a modifier on cohesion is the right call for this game, and the docs already encode the loop (01 §4, pillar 7). But `update_cohesion` (battle.rs:1560) reads only **mean slot deviation**: men displaced from their places. It cannot see a block **compressed while holding its places** — two friendly lines pressed file-to-file, or a canyon pinch, crush men standing exactly where they should be. (Suspected partial cause of FRIEND-LINE bottoming at 17.0 and CHANNEL at 31.3 — worth probing.)

### Fix A: `crush_acc` — measured crush, one FADD per pair

`resolve_contacts` already computes the overlap correction per pair. Accumulate it: `crush_acc[f] += corr`, enemy-pressed pairs weighted higher, friend-press lower. Then:

- **Cohesion = f(mean_dev or spacing term, crush_acc)** — crush registers for in-place blocks. Still a stat modifier; the physics stays hidden under the hood — the tabletop contract kept.
- **Feed `crush_acc` into the pressure gauge when plan 03 lands.** The pressure/shove/"cracking glass" system needs a physical input, and this is the missing wire (`formation_pressure` returns 0 "until the mechanic lands" per the bridge docs). Hits feed pressure, squeeze feeds pressure, pressure break = give-ground + vulnerable rate — the whole 01 §2 loop runs off a measured accumulator instead of rolled numbers.
- **The brace cascade, named as designed behavior:** dev ↑ → brace ↓ (contacts.rs:206, BRACE scaled by `1 − dev/(2·spacing)`) → effective weight ↓ → shoved harder → dev ↑. That positive feedback *is* the crush collapse. Let `crush_acc` reduce brace too, so an in-slot block can still be buckled; tune via BRACE/BRACE_CHARGE, not new mechanics.
- "Dies where it stands only if surrounded" (01 §2) falls out free: enemy-contact count per member from the same grid pass.

### Fix B: the 2.5r spacing law (adopted design direction)

Replace "deviation from the desired position" with "deviation from the ideal *spacing*": every man at 2.5r from his neighbors scores the perfect cohesion bonus; 2.5r is the room a person needs to wield their weapon effectively and support the person beside them. Every deviation from *that* — tighter *or* looser — is a penalty. A physical law, not a game mechanic, consistent with momentum-based cavalry damage and LOS ranged attacks.

**The codebase already agrees:** `r = spacing × BODY_K = 0.42 × spacing` (config.rs:65, battle.rs:139), so **2.5r = 1.05 × lattice spacing**. The geometry has been implicitly claiming 2.5r all along; the law just makes the sim *measure* what the lattice *asserts*. And spacing-deviation sees exactly what slot-deviation misses: men at perfect slots, file-to-file, score perfect `geo` today (battle.rs:1579); measured neighbor distance ≠ 2.5r even when slot distance = 0. It is a per-man discretization of local packing density — the tabletop-safe stand-in for a continuum crowd-density field.

**Four guards so the law doesn't misfire:**

1. **Measure spacing inside the contact pass, never as a separate pass.** `resolve_contacts` already iterates every within-reach pair; accumulate `|d − 2.5r|` (or squared ratio) per member into a new column — one FADD per pair, free. Don't classify friend/enemy here; distance error is distance error — friend-vs-enemy belongs in `crush_acc`.
2. **An isolated man has zero spacing error — wrong.** A 3-man remnant in open field would score perfect cohesion. Compose **cohesion = f(spacing term, occupancy term)**: spacing = "is it packed right", occupancy = "is it complete". A hole in the line is an occupancy failure, not a spacing failure; the inputs already exist in `recompute_stats`.
3. **Don't delete the tolerance ladder silently.** Today `tol` runs 2.4×spacing (line) to 4.5× (melee/opening; battle.rs:1579–1583; column 3.6×) — the game currently *accepts* loose order in specific states. Zero-tolerance makes every wheel, lane-opening, and melee shove an instant cohesion loss. Keep the ladder as the *penalty scale* around the now-fixed ideal: "how strictly the drill is enforced per state" — physically meaningful (men in melee can't hold dressing).
4. **Ideal spacing is per weapon, not universal.** 2.5r ≈ 0.6–0.7 m files — correct for a closed melee line. Skirmishers at 4–5r are *correctly* ordered; a universal 2.5r law taxes the very thing that makes open order a tactic. `ideal_spacing(weapon_type)` — pike ~2.2r, line 2.5r, skirmish 4–5r — is still physical law (each weapon demands its wield-room) and keeps loose order alive as play, not as penalty.

**Where it plugs in with zero new code paths:** BRACE already consumes `1 − dev/(2·spacing)` (contacts.rs:206) — swap slot-dev for measured spacing-dev and bracing becomes physical: packed men lean on neighbors; scattered men have nothing to lean on; squeezed men can't plant either — the mechanism by which an in-place block finally buckles. Two tuning notes: consider weighting/freezing the spacing term during charge impact (the `shock` term already covers the hit — don't double-charge it), and keep the existing EMA (`dt × 4`) as the time constant so marching transients stay smoothed.

**The payoff — the emergent tradeoff table:** tight packing now *helps* against cavalry momentum (mass coupling, brace) but *hurts* cohesion (weapon room) and *raises* arrow efficiency (packing fraction = hits per front-meter once LOS projectiles resolve per-man). "Loosen under fire" becomes a physics-derived verb; "lock shields before charge" becomes a real choice with a real cost. No toggles. Keep `crush_acc` alongside — they are different physical quantities: **spacing is state, crush_acc is load**; cohesion reads both, the plan-03 pressure gauge reads crush_acc. Both come free from the same contact pass already being rewritten.

---

## Part VI — Follow-up questions answered

### Q1: Does the SoA hot table lose fidelity? (goal: per-individual resolution + stat tracking)

**No — it is a data layout change, not a model change.** Every member still owns a row in every column; `x[i]` is still that man's x. Per-individual resolution and per-individual stats are exactly what a columnar table preserves: at 20k members an f32 column is 80 KB, so 20+ hot columns ≈ 1.6 MB — L3-resident, nothing aggregated away. The real risks are engineering discipline, not fidelity-of-behavior:

- **Dual source of truth.** The moment both `Member` and the columns exist, some phase will write the stale one. Rule it now: columns are canonical during the tick; `Member` keeps only cold bookkeeping; one sync point per tick. That is the bug class that actually loses fidelity.
- **Bit-exact parity dies.** SoA reordering + f32 shift the course hashes. Permitted under D23; budget one re-pin pass and a full 16-course gate re-run after the slice.
- **A free upgrade:** slice iteration order is battle index — cleaner and more stable than archetype-table order, which silently changes as components are added/removed. SoA *improves* reproducibility.

Stat tracking splits naturally: per-tick dynamics (dev, push_t, pressure_t, stuck_t) → columns; event history (kills, wounds, part_with, names) → a cold `Vec<MemberCold>` row or an event log. Neither is lost; they just stop living in a 370-byte struct the hot loop drags through cache.

### Q2: Multi-core — does Bevy handle it by default?

**Half.** The scheduler runs *disjoint systems* concurrently by default. A single system's loop over 20k members is one thread unless you opt in — and the code already did, exactly once: `mq.par_iter_mut(world)` in `movement_phase` (battle.rs:1510), with the D16 frozen formation snapshot so each member writes only itself and thread order cannot affect results.

Honest consequence of SoA-in-`CoreState`: every member phase touches `ResMut<CoreState>`, so the scheduler can no longer overlap phases. That costs nothing — the phases are sequentially dependent anyway (contacts write what movement reads; cohesion sums what contacts produced). Parallelism moves *inside* the phases, under three rules:

1. **Parallel writes to disjoint indices are deterministic** — D16 proves bit-identity with fixtures today.
2. **Any reduction (mean_dev, crush_acc per formation) must combine partial sums in fixed index order** — chunk-local partials, ordered fold. One rule makes multi-core and f32 coexist with the hash gate (and, see Q3, it is also the accumulator-precision fix).
3. **Sequential cross-member semantics can't parallelize naively** — "earlier pairs' corrections must shift later pairs' distance filters" (contacts.rs:84). The `again` sweep is the one place needing the red/black cell batching, and it is where the win is biggest.

Test thread-invariance today: run the trace fixtures with 1 compute thread vs N — hashes must match. After movement (done) and contacts (red/black), the serial remainder (routes budgeted 40k work/tick, command, cohesion sums) is Amdahl-irrelevant. **Cores are not the constraint; order-dependence is.**

### Q3: How much precision does an RTS really need? What can be sacrificed?

Ground it in the project's own constants: field a few thousand px across; smallest deliberate signal `COLL_SLOP = 0.2 px` (config.rs:66). f32's 24-bit mantissa gives ulp ≈ 0.0005 px at 4096 px — **400× finer than the smallest thing the sim chooses to act on**. f64's extra 29 bits buy nothing in a 4600-px box at 30 Hz; the problems that motivate f64 in physics engines (floating origin at world scale, long joint chains) don't exist here.

Sacrifice freely, with one exception:

- **The exception: accumulators.** Sums over 20k rows (mean_dev, crush_acc) are where naive f32 genuinely bites: once the running sum is ~10⁴× a typical term, terms start rounding away. Fix structurally: chunk-local partial sums combined in index order — the *same machinery* as the multi-core reduction rule (Q2). One pattern, two problems solved. (Or f64 for per-formation scalars — hundreds of those, not millions: free.)
- **Safe sacrifices:** facing angles → quantized u16 + lookup table; per-member stat columns → f32 (or i16 fixed-point at 1/256 px *if* ever measured bandwidth-bound — don't preemptively); velocities → f32; the render buffer → f32 straight into the MultiMesh (Godot wants f32 anyway).
- **Never sacrifice:** the fixed tick, fixed iteration order, integer RNG state (never float-derived), reduction combine order. **Determinism lives in order, not in mantissa depth** — which is why f32 + v8_trig + the existing order discipline stays deterministic.

### Q4: Could the grid do ≤ 3 cells touching (hexes, Uber-H3-style nesting)?

**The property is real** — at a hex vertex exactly 3 cells meet, so a query disc (sized under the inradius) touches at most 3 cells vs a square corner's 4. **But quantify what it buys on the actual probe:** `query_ordered` scans a clamped c0..c1 × r0..r1 range (grid.rs:78–83); with cells sized to the query diameter that is 4 cells, of which 1–2 hold candidates at these densities. Hex saves one mostly-empty bucket scan — nanoseconds. Against it: hex index math (axial rounding per coordinate vs one divide per axis), broken row-major contiguity (the ordered query is row-major for JS parity), and pair enumeration goes from 5 cell-visits per cell (own + 4 forward neighbors covers each unordered pair once) to hex's 4 — one visit saved, paid for in arithmetic and layout.

**On H3 specifically:** Uber built it for hierarchical geospatial indexing at planetary scale (parent/child aggregation, uniform neighbor semantics on a sphere). The thing actually wanted from nesting — coarse occupancy for cohort-LOD and route abstraction, fine occupancy for contacts — a square mipmap gives for free: cell at level L is `(x, y) >> L`, parent is child `>> 1`. Same capability, trivial index math, zero new failure modes.

**Where hexes would genuinely pay, honestly labeled:** the *visible board/rules layer* (if the tabletop identity ever surfaces a physical board, hexes are the wargame-native display and kill square-grid diagonal-adjacency ambiguity in rules text), and *flow/distance fields* if plan-03 pressure ever becomes a real field (hex wavefronts are isotropic; squares have axis/diagonal bias). Both are future design-layer uses — neither is the contact grid.

**Verdict: keep squares.** The 4th cell is not where the milliseconds are; the red/black sweep attacks the same cost orders of magnitude harder. Caution if experimenting anyway: `query_ordered`'s order is load-bearing, so *any* grid change perturbs pair order and re-pins witnesses — that is the true cost of the experiment, not the code.

---

## Part VII — The ruled action plan, in order

1. **Record the release bench baseline first.** `RUN_BENCH=1 cargo test --release -p sim-core --test bench`, log L1–L4 + a crush-stress case in the dev log. No refactor before numbers exist — there is currently no Rust baseline printed anywhere.
2. **D-rule: dense SoA hot table, f32 hot state, v8_trig stays.** One slice; re-pin witnesses (H_ORDER, PARADE_T30, courses hashes); run the courses gate — bars should reproduce *approximately*, hashes re-pin.
3. **Contacts:** flat-grid probe + hoisted pair data + reused scratch; then the red/black parallel sweep. Also: per-formation snapshot struct instead of cloning every `Formation` per tick (battle.rs:1506).
4. **View:** Rust-assembled MultiMesh buffer; stop touching LOD-tier members per frame.
5. **Then, and only if the numbers say so:** the deviator fast path and L5/L6 scale gates.

**Bookkeeping moves (D13 style):**

- Run the bench now and record L1–L4 in the dev log (see step 1).
- Add **L5 to the ladder** — e.g. 128 cohorts × 160 = 20,480 members on a ~2× map.
- Add a **crush-stress course** — two HOST lines funneling through a CHANNEL-style gap — because the worst tick is a crush tick, and the gate should include it.

**Bookkeeping caveat (verified against the tests):** L1–L4 are *per-cohort* man-counts (line_up.rs:98: "320-man cohorts"), so 40/80/160/320 scale cohort size while cohort count stays small — total members today number in the hundreds. L5 as proposed (128 cohorts × 160 = 20,480 members) scales a different axis — cohort *count* on a ~2× map. Both rungs are worth having; name them distinctly (e.g. L5 = 320-man cohorts × more ranks per side, L6 = many-cohort total-scale rung) so the bench and the dev log never conflate the two.

---

## Appendix A — Code reference index

| Reference | What it is |
| --- | --- |
| routes.rs:200 | `plan_route` — per-cohort A*, 40k/tick shared work budget, Deferred → replan next tick, 32px tiles |
| contacts.rs:76–93 | Flat-array batching of per-pair reads (`dead_of`, `f_of`, per-formation snapshot) |
| contacts.rs:77 | Per-tick `vec!` scratch allocation to be reused |
| contacts.rs:84 | "Earlier pairs' corrections must shift later pairs' distance filters" — order-load-bearing live reads |
| contacts.rs:100 | Two sweeps with `again`, seen-cap 48 |
| contacts.rs:206 | BRACE weight: `1 + (BRACE | BRACE_CHARGE) · (1 − dev/(2·spacing)) · melee` |
| battle.rs:50 | `Member` — ~45 fields / ~370 bytes with `Option`s |
| battle.rs:139 | `r = t.spacing × cfg::BODY_K` |
| battle.rs:1501–1523 | `movement_phase` — D16 parallel pass, frozen formation snapshot, `par_iter_mut` |
| battle.rs:1506 | Per-tick clone of every `Formation` (incl. members/slots arrays) — to be replaced by a minimal snapshot struct |
| battle.rs:1560 | `update_cohesion` — mean slot deviation, tolerance ladder, EMA `dt × 4` |
| battle.rs:1579–1583 | Tolerance ladder: 2.4×spacing line / 3.6× column / 4.5× melee / 4.5+ opening & body-drag |
| grid.rs:13 | `buckets: Vec<Vec<u32>>` — to become counting-sort ranges |
| grid.rs:78–83 | `query_ordered` — clamped row-major cell-range scan |
| config.rs:65 | `BODY_K = 0.42` ⇒ 2.5r = 1.05 × lattice spacing |
| config.rs:66 | `COLL_SLOP = 0.2` px — smallest deliberate sim signal |
| bench.rs:66 | JS baseline: 111 ms/tick at 15k members; budget 33 ms |

Design-doc anchors: 01 §1 geometry-bounded lethality; 01 §2 pressure loop & "dies where it stands only if surrounded"; 01 §4 pillar 7; 07 §6 determinism/multiplayer; 08 §9 procedural audio policy; plan 02a-1b hot/cold split; plan 03 morale/pressure; D2 f64 parity; D10.1 members-as-entities; D13 gate; D16 parallel movement; D23 Rust-canonical witness re-pinning.

## Appendix B — Research resources (from the original brainstorm, still relevant)

**Crowd/crush science:** Treuille/Cooper/Popović, *Continuum Crowds* (SIGGRAPH 2006); Narain et al., *Aggregate Dynamics for Dense Crowd Simulation* (SIGGRAPH Asia 2009) — closest academic ancestor of the crush thesis; Helbing & Molnár, social force model (PRE 1995); Helbing/Johansson/Al-Abideen, *Dynamics of crowd disasters* (PRE 2007); Hughes, continuum pedestrian flow (2002); G. Keith Still, crowd science density thresholds; Fruin's Level-of-Service; Müller et al., *Position Based Dynamics* (2007).

**Engine/production:** AMD GPUOpen, *Anatomy of the Total War Engine*; Saber Interactive's World War Z Swarm Engine GDC talk; CA's Siege Battle AI GDC 2017 and optimization blogs; UEBS2 as the what-not-to-do study (millions rendered, ~25k meaningfully simulated).

**Ancient-battle modeling:** Philip Sabin, *Lost Battles* — the calibration methodology; Goldsworthy, *Cannae* and *The Complete Roman Army*; Keppie, *The Making of the Roman Army*; primary sources — Cassius Dio 75–76 and Herodian Book 3 (Lugdunum), Livy/Polybius (Cannae crush evidence); Osprey Men-at-Arms for kit; Pleiades/DARE/vici.org + modern DEMs for terrain — with the standing caveat that alluvial plains shift and the Lugdunum battlefield is unlocated: model terrain as a plausible reconstruction and say so in-game.

*Note on scope: everything in Parts III–VII is CPU-only by ruling. The three-ring/GPU architecture in Part I is retained as design ancestry and as the documented fallback, not as a work item for this game.*

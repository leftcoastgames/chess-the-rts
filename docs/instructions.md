# chess-the-rts — Editing Conventions & Rules

**mode: experimental**

class: game

gates: tests on, map on, comments on, a11y stub(#9), credits on

> **The AI editing quick-reference for this repo.**  Rules to follow when
> editing code + the standards that keep the port faithful.
> For the *what*, see `docs/project-brief.md`.  For the *stack*, see
> `docs/tech-context.md`.  For rulings, `docs/decisions.md`.
> For the record, `docs/dev_log.md`.
>
> The universal law lives in `AGENTS.md` (the shared standards file this
> repo symlinks). This file adds chess-the-rts's specifics. The repo sits
> in the experimental lane: mode `experimental` — no specific shape in
> mind; the full flow and every gate still apply.

---

## 1. What the AI may and may not edit

- **Functional code — Rust under `crates/`, GDScript under `godot/`, scenes,
  `project.godot`, `tools/*.sh` — requires explicit permission.**  Ask first;
  never edit on assumption.
- **Freely editable without permission:** documentation (`.md`),
  `memory-bank/`, and code comments inside existing files.
- Comments describe existing code only — never hide functional code inside
  comments, and never comment out dead code (delete it instead).

## 2. The laws

1. **Boundary law** — `sim-core` and `sim-data` depend only on `bevy_ecs`
   (+ serde later); never on godot.  The bridge (`sim-gdext`) depends on sim;
   sim never on the bridge.  Enforced by `tools/check.sh`'s audit.
2. **Determinism law** — seeded `Mulberry32` only (bit-exact JS port; the
   JS parity pins retired with D23 — determinism is certified Rust-natively
   by the courses gate); fixed 30 Hz tick; single-threaded schedule; every
   random/IO function wears its impurity in its signature (purity by
   injection); f64 in the core, f32 only at the view boundary.
3. **The ONE table** — every tuning constant lives in `sim-data`.  Ported
   values are LAW: never re-tune without a measured, decision-ruled change
   recorded in `docs/dev_log.md` — decision rule set *before* the experiment;
   honest reverts keep their numbers (the turn-4 way).
4. **The gate** — nothing lands that doesn't pass `./tools/check.sh` (fmt,
   clippy `-D warnings`, tests, boundary audit, headless Godot smoke).
5. **In-order execution (D17)** — plans execute in order; the next work item
   is the next item in the plan.  No cherry-picking ahead.
6. **The view reads, never writes** — Godot draws snapshots and sends orders
   through `SimHost`; it never mutates simulation state by any other path.
7. **The movement pins (D19)** — `docs/design/movement_pins.md` is the
   binding, ordered backlog for movement-design changes; items land only in
   their owning plan, under D14's deliberate-divergence rules.

## 3. Comment standards (enforced by tools/projectmap.mjs in check.sh)

- **Rust:** every module opens with a 3-line `//!` block (produces / consumes);
  every `pub fn` / `pub struct` / `pub enum` gets a one-line `///` directly
  above it (attribute lines may sit between); inline `//` comments one line
  max.  License/attribution blocks are exempt.
- **GDScript (the CD50 law):** every comment starts with `##`; each file opens
  with exactly 3 `##` lines (name / what it produces / what it consumes); each
  function gets exactly one `##` line above it describing its job; `#`
  comments one line max.
- File names snake_case everywhere; Rust struct names PascalCase.
- **docs/PROJECT_MAP.md is generated** by the linter — every public item's
  purpose and `file:line`, the agentic quick reference.  Never hand-edit;
  `node tools/projectmap.mjs` regenerates.

## 4. Commit style

- The universal law governs (AGENTS.md §7): conventional prefixes from
  the closed type list, optionally scoped — `fix(sim): …`,
  `feat(godot): …`, `docs(bridge): …`. The old bare `scope: description`
  style retires.
- The gate must be green at every pushed commit.

## 5. Memory maintenance (condensed)

- **Decision** → `docs/decisions.md` at the moment of ruling (dated,
  with the why).
- **State** (what the code IS) → `docs/PROJECT_MAP.md` (generated) /
  `docs/techContext.md`;  **activity** (what we're DOING) →
  the issue tracker (`gh issue list`; ruled 2026-12-18 — the retired
  `docs/current_plan.md` is the stub pointer).
- Don't update for uncommitted WIP or opinion/discussion.  When unsure:
  state → PROJECT_MAP, activity → the tracker.

## 6. Bugs-if-broken (verify on every edit)

1. **System order = the JS phase pipeline** — the update() phases run in the
   prototype's exact order with explicit scheduling edges; a reordered system
   is a behavior change, not a refactor (write-before-read, the ECS cousin of
   CD50's write-before-emit).
2. **Same seed, same battle** — any change to spawn order, iteration order, or
   float operation order is a determinism break; the determinism tests must
   stay green.  (D23: JS byte parity is retired — the courses gate
   certifies determinism and behavior in Rust alone; the archived prototype
   is design reference, not oracle.)
3. **Boundary audit green** — a stray godot dependency in a sim crate compiles
   fine and rots the core; `check.sh` catches it.  Never skip the gate.
4. **Fixed tick only** — no system reads wall-clock time; the view's
   accumulator is the only dt source.
5. **Fixed archetypes (D10/D10.1)** — never add/remove components on a live
   battle's entities: archetype changes reorder iteration and break the
   certified walk order (and with it determinism and every fixture).
   `dead`/`charging`/`routing` are bool *fields*, never marker components.
6. **Explicit muster-order iteration (D10)** — the `members`/`formations`
   entity lists are THE walk order wherever the JS array order matters
   (contacts pair order, dumps, the harness's index mapping); raw query
   iteration is only safe for order-insensitive pure per-entity passes.
7. **The view reads, the sim writes** — Godot touches the simulation only
   through SimHost's methods; the view's only write is `step()` and explicit
   orders.

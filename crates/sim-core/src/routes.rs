//! routes.rs
//! Produces: the route search a block's order is planned with — planRoute's work budget, the straight-line cost, and the plan weigher — 03b_battle.js bones with the friend fees removed (D26: a route predicts nothing about friends; units collide, contacts resolve, that is the whole traffic law).  The astar + string-pull half of _planRoute lands with plan 01d (on the gate courses the straight line is walkable, so astar is unreachable — it panics if that ever changes).
//! Consumes: battle.rs, field.rs, sim-data.  PARITY: the astar scratch stores f32 at every write (the JS Float32Array); the work counters (`_work`, `_planWork`) are observable state and compared.

use crate::battle::{Battle, CoreState, form};
use bevy_ecs::world::World;
use sim_data::config::cfg;
use sim_data::tables;

/// 03b_battle.js `lastPlan` — what the fresh plan would cost, for the caller
/// to weigh against the route it already has.
#[derive(Clone, Debug, Default)]
pub struct LastPlan {
    pub cost: f64,
    pub want: f64,
    pub k_eff: f64,
}

/// 03b_battle.js tileFee — what one pixel of travel through tile `i` costs a
/// block that wants `want` px of room.  -1 where impassable.
pub fn tile_fee(core: &mut CoreState, i: usize, floor: f64, prefer: f64, k_eff: f64) -> f64 {
    let t = tables::TERRAIN[core.field.tiles[i] as usize];
    if !t.passable {
        return -1.0;
    }
    // the room at the tile's centre: to the nearest rock or water, or the border
    let c =
        (core.field.clearance[i] as f64 - cfg::TILE as f64 / 2.0).min(core.field.border[i] as f64);
    // D31 law B: the hard floor — the stance cannot stand in less, so the search refuses
    if c < floor {
        return -1.0;
    }
    if prefer <= 0.0 {
        return 1.0 / t.speed;
    }
    // the preference band: the surcharge ramps from the preferred width down to the floor, so wide detours and the centres of gaps win on price
    let d = ((prefer - c) / prefer).clamp(0.0, 1.0);
    (1.0 + k_eff * d * d) / t.speed
}

/// 03b_battle.js lineCost — what a block would pay to walk the straight line:
/// length at ground speed plus fees, or -1 where it crosses impassable ground.
/// The starting point is not judged: a block standing by a wall must still leave.
#[allow(clippy::too_many_arguments)] // the JS signature, mirrored
pub fn line_cost(
    core: &mut CoreState,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    want: f64,
    k_eff: f64,
) -> f64 {
    let d = ((x1 - x0) * (x1 - x0) + (y1 - y0) * (y1 - y0)).sqrt();
    let steps = ((d / 12.0).ceil() as usize).max(1);
    let h = d / steps as f64;
    let mut c = 0.0;
    core.work += steps as f64;
    for i in 1..=steps {
        let t = i as f64 / steps as f64;
        if !core.field.passable(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t) {
            return -1.0;
        }
        let cell = core.field.cell_at(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
        c += tile_fee(core, cell, 0.0, want, k_eff) * h;
    }
    c
}
/// D33: the drill route — the fewest straight legs that clear the ground.
/// Greedy farthest-visibility over the string-pulled waypoints: from the
/// current point take the farthest waypoint that every intermediate original
/// point stays within half a tile of, and whose leg `line_cost` clears the
/// hard floor (a simplification can only straighten where the block
/// genuinely fits).  Charges its line costs to core.work like any other
/// plan-time search, so the determinism budget stays honest.
fn simplify_route(
    core: &mut CoreState,
    ax: f64,
    ay: f64,
    out: &[(f64, f64)],
    want: f64,
) -> Vec<(f64, f64)> {
    let tol = cfg::TILE as f64 * 0.5;
    let mut pts = Vec::with_capacity(out.len() + 1);
    pts.push((ax, ay));
    pts.extend_from_slice(out);
    let n = pts.len();
    let mut keep = vec![false; n];
    keep[0] = true;
    keep[n - 1] = true;
    let mut i = 0usize;
    while i + 1 < n {
        let mut j = n - 1;
        while j > i + 1 {
            if chord_ok(&pts, i, j, tol)
                && line_cost(core, pts[i].0, pts[i].1, pts[j].0, pts[j].1, want, 0.0) >= 0.0
            {
                break;
            }
            j -= 1;
        }
        keep[j] = true;
        i = j;
    }
    let mut r = Vec::new();
    for (k, p) in pts.iter().enumerate() {
        if keep[k] && k > 0 {
            r.push(*p);
        }
    }
    if std::env::var("ROUTE_DEBUG").as_deref() == Ok("1") {
        let legs: Vec<String> = r
            .iter()
            .map(|p| format!("({:.0},{:.0})", p.0, p.1))
            .collect();
        println!(
            "ROUTE {} -> {} legs: {}",
            out.len(),
            r.len(),
            legs.join(" ")
        );
    }
    r
}

/// every original point strictly between i and j stays within `tol` of the chord i→j
fn chord_ok(pts: &[(f64, f64)], i: usize, j: usize, tol: f64) -> bool {
    let (ax, ay) = (pts[i].0, pts[i].1);
    let (bx, by) = (pts[j].0, pts[j].1);
    let dx = bx - ax;
    let dy = by - ay;
    let len2 = dx * dx + dy * dy;
    if len2 < 1e-9 {
        return false;
    }
    for p in &pts[i + 1..j] {
        let t = (((p.0 - ax) * dx + (p.1 - ay) * dy) / len2).clamp(0.0, 1.0);
        let (qx, qy) = (ax + dx * t, ay + dy * t);
        if (p.0 - qx) * (p.0 - qx) + (p.1 - qy) * (p.1 - qy) > tol * tol {
            return false;
        }
    }
    true
}

/// D36: the cleanup pass — the drill route's polish, the user's own spec.
/// (1) vertices closer than `min_sep` to their predecessor merge (the leg
/// extends past them when the merged leg still clears the ground); (2) a
/// near-right turn snaps to the axis intersection — the tight S becomes
/// 90-degree stairsteps, which by the D30 stance law wheel nothing; (3) each
/// interior vertex nudges to its gap's centreline (the straightish line down
/// the middle of runs whose obstacles present different widths).  Every move
/// re-verifies both adjacent legs at the column stance; a move that breaks a
/// leg is dropped.
pub(crate) fn cleanup_route(
    core: &mut CoreState,
    route: &mut Vec<(f64, f64)>,
    min_sep: f64,
    hw: f64,
    want: f64,
) {
    if route.len() < 3 {
        return;
    }
    let leg_ok = |core: &mut CoreState, a: (f64, f64), b: (f64, f64)| -> bool {
        line_cost(core, a.0, a.1, b.0, b.1, want, 0.0) >= 0.0
    };
    let unit = |a: (f64, f64), b: (f64, f64)| -> (f64, f64) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = (dx * dx + dy * dy).sqrt();
        if l < 1e-6 {
            (1.0, 0.0)
        } else {
            (dx / l, dy / l)
        }
    };
    // (1) the minimum separation between column movements
    let mut k = 1usize;
    while k + 1 < route.len() {
        let dx = route[k].0 - route[k - 1].0;
        let dy = route[k].1 - route[k - 1].1;
        if (dx * dx + dy * dy).sqrt() < min_sep && leg_ok(core, route[k - 1], route[k + 1]) {
            route.remove(k);
        } else {
            k += 1;
        }
    }
    // (2) the axis snap at near-right turns: the vertex moves to where the two legs' snapped axes intersect (the stairstep), when both snapped legs clear the ground and the intersection sits forward on both
    for k in 1..route.len().saturating_sub(1) {
        let a1 = unit(route[k - 1], route[k]);
        let a2 = unit(route[k], route[k + 1]);
        let dot = (a1.0 * a2.0 + a1.1 * a2.1).clamp(-1.0, 1.0);
        let turn = dot.acos().to_degrees();
        if !(60.0..=120.0).contains(&turn) {
            continue;
        }
        let snap = |d: (f64, f64)| -> (f64, f64) {
            if d.0.abs() > d.1.abs() {
                (d.0.signum(), 0.0)
            } else {
                (0.0, d.1.signum())
            }
        };
        let s1 = snap(a1);
        let s2 = snap(a2);
        // P + t*s1 = N - u*s2  →  t = cross(N-P, -s2) / cross(s1, -s2)
        let (px, py) = route[k - 1];
        let (nx, ny) = route[k + 1];
        let (ex, ey) = (nx - px, ny - py);
        let den = s1.0 * (-s2.1) - s1.1 * (-s2.0);
        if den.abs() < 1e-6 {
            continue;
        }
        let t = (ex * (-s2.1) - ey * (-s2.0)) / den;
        let u = (ex * s1.1 - ey * s1.0) / den;
        if t <= 8.0 || u <= 8.0 {
            continue;
        }
        let cand = (px + s1.0 * t, py + s1.1 * t);
        if leg_ok(core, route[k - 1], cand) && leg_ok(core, cand, route[k + 1]) {
            route[k] = cand;
        }
    }
    // (3) the centreline nudge: each interior vertex centres in its gap's measured span (both sides walled, half a frontage of authority), when the nudge is worth more than a spacing and both legs still clear
    let cap = hw * 2.0 + 96.0;
    for k in 1..route.len().saturating_sub(1) {
        let dir = unit(route[k], route[k + 1]);
        let (rp, rm) = Battle::span_sides(core, route[k].0, route[k].1, dir.0, dir.1, cap);
        if rp >= cap || rm >= cap {
            continue; // open ground: the route line is the safest there
        }
        let off = ((rp - rm) * 0.5).clamp(-hw, hw);
        if off.abs() < 4.0 {
            continue;
        }
        let perp = (-dir.1, dir.0);
        let cand = (route[k].0 + perp.0 * off, route[k].1 + perp.1 * off);
        if leg_ok(core, route[k - 1], cand) && leg_ok(core, cand, route[k + 1]) {
            route[k] = cand;
        }
    }
}

/// The three ways _planRoute can answer (the JS returns an array, null, or
/// undefined — three distinct meanings).
pub enum PlanOutcome {
    /// JS null — the straight line is as good as anything
    Straight,
    /// JS undefined — the tick's search budget ran out; replan next tick
    Deferred,
    /// waypoints, the last one being the order point itself
    Route(Vec<(f64, f64)>),
}
// __PLAN__
impl Battle {
    /// 03b_battle.js planRoute — a tick's worth of searching is shared out by
    /// work done, not by the clock, so the same orders give the same routes on
    /// every machine.  A block that misses out (Deferred) plans next tick.
    pub fn plan_route(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        gx: f64,
        gy: f64,
    ) -> PlanOutcome {
        if core.plan_tick != core.tick as i64 {
            core.plan_tick = core.tick as i64;
            core.plan_work = 0.0;
        }
        if core.plan_work > cfg::PLAN_BUDGET_WORK as f64 {
            return PlanOutcome::Deferred;
        }
        let w0 = core.work;
        let outcome = Battle::plan_route_inner(core, world, fi, gx, gy);
        core.plan_work += core.work - w0;
        outcome
    }

    /// 03b_battle.js _planRoute — the straight-line weigher; the astar +
    /// string-pull half is plan 01d and panics if ever reached (unreachable on
    /// the gate courses, where the straight line threads the gap walkable).
    fn plan_route_inner(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        gx: f64,
        gy: f64,
    ) -> PlanOutcome {
        let (r, f_files, f_spacing, f_ranks, ax, ay) = {
            let f = form(core, world, fi);
            (
                tables::unit(f.dominant).body_r,
                f.files,
                f.spacing,
                f.lattice_ranks,
                f.anchor_x,
                f.anchor_y,
            )
        };
        let hw = (f_files - 1) as f64 * f_spacing / 2.0 + r;
        let want = hw + cfg::ROOM_MARGIN;
        // D31: the planner knows the corridor law — SMOOTH's search may thread gaps no drawn stance can fit (the corridor law folds the block to a single column; the tight-cost steers it wide whenever open ground exists), while the straight weigher and the string-pull keep the drawn stance.  The references keep the drawn want everywhere: they have no fold to hold a threaded line with
        let want_narrow = if core.movement_style == crate::styles::Style::Smooth {
            r * 2.0 + cfg::ROOM_MARGIN // the column stance: the deepest fold
        } else {
            want
        };
        // deep blocks have slack: their ranks flow around a bump that a thin line must round
        let k_eff = cfg::TIGHT_COST * (5.0 / f_ranks as f64).clamp(0.3, 1.0);
        let d_straight = ((gx - ax) * (gx - ax) + (gy - ay) * (gy - ay)).sqrt();
        let straight = line_cost(core, ax, ay, gx, gy, want, k_eff);
        // what this plan would cost, for the caller to weigh against the route it has
        core.last_plan = Some(LastPlan {
            cost: if straight >= 0.0 {
                straight
            } else {
                f64::INFINITY
            },
            want,
            k_eff,
        });
        if straight >= 0.0 && straight <= d_straight + 8.0 {
            return PlanOutcome::Straight; // JS null: the straight line is as good
        }
        // D31 law B: the fee band returns to the drawn width (wide detours and gap centres win on price) while the hard floor is the column stance, and only for SMOOTH — the references keep the pre-D30 pricing exactly: floor 0, priced by the drawn want
        let floor = if core.movement_style == crate::styles::Style::Smooth {
            want_narrow
        } else {
            0.0
        };
        let mut cells = Battle::astar(core, ax, ay, gx, gy, want, floor, k_eff);
        if cells.is_none() && floor > 0.0 {
            // the stance floor starves the search (a channel thinner than the column stance, a sliver thread): fall back to the walkable-anywhere search — the corridor law folds the block to what the ground holds.  The old goal-point fallback here is what made the anchor GHOST through walls.
            cells = Battle::astar(core, ax, ay, gx, gy, want, 0.0, k_eff);
        }
        let Some(cells) = cells else {
            // no way for the block: a lone man can still walk it, and then the straight line is fine; otherwise the goal point alone is the route, priced above any real detour so the caller prefers what it had
            if std::env::var("PLAN_DEBUG").as_deref() == Ok("1") {
                println!(
                    "  PLAN astar=NONE floor={:.0} want={:.0} walkable0={} style={:?}",
                    floor,
                    want,
                    crate::movement::line_walkable(&core.field, ax, ay, gx, gy, 0.0),
                    core.movement_style
                );
            }
            if crate::movement::line_walkable(&core.field, ax, ay, gx, gy, 0.0) {
                return PlanOutcome::Straight;
            }
            if let Some(lp) = &mut core.last_plan {
                lp.cost = d_straight * 1.5;
            }
            return PlanOutcome::Route(vec![(gx, gy)]);
        };
        let cols = core.field.cols;
        let ts = cfg::TILE as f64;
        let mut pts: Vec<(f64, f64)> = cells
            .iter()
            .map(|&i| {
                (
                    (((i as usize) % cols) as f64 + 0.5) * ts,
                    (((i as usize) / cols) as f64 + 0.5) * ts,
                )
            })
            .collect();
        let plen = pts.len();
        pts[plen - 1] = (gx, gy);
        // cost of the tile route, cumulative (a Float64Array in the JS — no f32)
        let mut cost = vec![0f64; plen];
        for k in 1..plen {
            let a = cells[k - 1] as usize;
            let b = cells[k] as usize;
            let dc = (a % cols).abs_diff(b % cols) as f64;
            let dr = (a / cols).abs_diff(b / cols) as f64;
            let step = if dc > dr {
                dc + 0.41421356 * dr
            } else {
                dr + 0.41421356 * dc
            };
            let fee = tile_fee(core, b, floor, want, k_eff);
            cost[k] = cost[k - 1] + step * ts * fee;
        }
        // string-pull: jump to the farthest point a straight line reaches for no more than the tile route it replaces costs (the farthest point is found by halving: the test is not quite monotone, but near enough)
        let mut out: Vec<(f64, f64)> = Vec::new();
        let mut fx = ax;
        let mut fy = ay;
        let mut base = 0.0f64;
        let mut i = 0usize;
        let ok = |core: &mut CoreState, cx: f64, cy: f64, j: usize, base: f64| -> bool {
            let c = line_cost(core, cx, cy, pts[j].0, pts[j].1, want, k_eff);
            c >= 0.0 && c <= cost[j] - base + 8.0
        };
        while i < plen - 1 {
            let mut lo = i + 1;
            let mut hi = plen - 1;

            let j = if ok(core, fx, fy, hi, base) {
                hi
            } else {
                while hi - lo > 1 {
                    let mid = (lo + hi) >> 1;
                    if ok(core, fx, fy, mid, base) {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                lo
            };
            out.push(pts[j]);
            fx = pts[j].0;
            fy = pts[j].1;
            base = cost[j];
            i = j;
        }
        // D33 SMOOTH: the drill route — collapse the tile zigzag into the fewest straight legs that still clear the ground (half-a-tile chord tolerance, every candidate leg re-tested at the search's hard floor), so the column movement fires once per real turn instead of jittering at octile vertices.  The references keep their exact routes (law B's ruling).
        if core.movement_style == crate::styles::Style::Smooth && out.len() > 2 {
            out = simplify_route(core, ax, ay, &out, want);
            // D36: the cleanup pass — the user's spec: merge the close vertices (column movements separated by a minimum), snap the tight-turn clusters to 90-degree stairsteps, and centre each leg in its gap's measured span
            let f_depth = form(core, world, fi).depth;
            let min_sep = (f_files as f64 * f_spacing * 0.5).max(f_depth * 2.0);
            crate::routes::cleanup_route(core, &mut out, min_sep, hw, want_narrow);
        }
        let mut total = 0.0f64;
        fx = ax;
        fy = ay;
        for wp in &out {
            let c = line_cost(core, fx, fy, wp.0, wp.1, want, k_eff);
            total += if c >= 0.0 { c } else { cost[plen - 1] };
            fx = wp.0;
            fy = wp.1;
        }
        if let Some(lp) = &mut core.last_plan {
            lp.cost = total;
        }
        if out.is_empty() {
            PlanOutcome::Straight
        } else {
            PlanOutcome::Route(out)
        }
    }
}

/// 03b_battle.js routeCost — what it would cost `f` to keep on along the
/// route it has, from where it stands (-1 when there is no route/plan).
pub fn route_cost(core: &mut CoreState, world: &mut World, fi: usize) -> f64 {
    let (route, path_idx) = {
        let f = form(core, world, fi);
        (f._route.clone(), f.path_idx)
    };
    let Some(r) = route else { return -1.0 };
    if r.len() < 2 {
        return -1.0;
    }
    let Some(p) = &core.last_plan else {
        return -1.0;
    };
    let (want, k_eff) = (p.want, p.k_eff);
    let (ax, ay) = {
        let f = form(core, world, fi);
        (f.anchor_x, f.anchor_y)
    };
    let mut c = line_cost(
        core,
        ax,
        ay,
        r[path_idx + 1].0,
        r[path_idx + 1].1,
        want,
        k_eff,
    );
    for k in path_idx + 1..r.len() - 1 {
        if c < 0.0 {
            break;
        }
        c += line_cost(core, r[k].0, r[k].1, r[k + 1].0, r[k + 1].1, want, k_eff);
    }
    c
}

/// 03b_battle.js:8-9 — the A* neighbour tables (orthogonal, then diagonal);
/// STEP's Math.SQRT2 is std::f64::consts::SQRT_2 (the same f64).
const ASTAR_DX: [i64; 8] = [1, -1, 0, 0, 1, 1, -1, -1];
const ASTAR_DY: [i64; 8] = [0, 0, 1, -1, 1, -1, 1, -1];
const ASTAR_STEP: [f64; 8] = [
    1.0,
    1.0,
    1.0,
    1.0,
    std::f64::consts::SQRT_2,
    std::f64::consts::SQRT_2,
    std::f64::consts::SQRT_2,
    std::f64::consts::SQRT_2,
];

/// 03b_battle.js `_astar` — the reused search scratch.  `gs`/`fs` are f32
/// (Float32Array): the search computes in f64 and stores f32 at every write,
/// and every comparison reads the f32 back — that mixed precision is part of
/// the observable behaviour and is mirrored exactly.
#[derive(Clone, Default)]
pub struct AstarScratch {
    pub gs: Vec<f32>,
    pub fs: Vec<f32>,
    pub par: Vec<i32>,
    pub seen: Vec<u32>,
    pub shut: Vec<u32>,
    pub generation: u32,
    pub heap: Vec<u32>,
}

impl Battle {
    /// 03b_battle.js astar — 8-connected weighted A*.  `want` > 0 searches for
    /// a block (fees apply), 0 for a lone man.  Returns the tile path, or None
    /// when there is no way.
    #[allow(clippy::too_many_arguments)] // the JS signature, mirrored
    pub fn astar(
        core: &mut CoreState,
        sx: f64,
        sy: f64,
        gx: f64,
        gy: f64,
        want: f64,
        floor: f64,
        k_eff: f64,
    ) -> Option<Vec<u32>> {
        let cols = core.field.cols;
        let rows = core.field.rows;
        let n = cols * rows;
        let ts = cfg::TILE as f64;
        let s = core.field.nearest_passable_tile(core.field.cell_at(sx, sy));
        let g = core.field.nearest_passable_tile(core.field.cell_at(gx, gy));
        if s < 0 || g < 0 {
            return None;
        }
        let (s, g) = (s as u32, g as u32);
        // take the scratch out so the field can be read immutably in the loop
        let mut a = std::mem::take(&mut core.astar_scratch);
        if a.gs.len() != n {
            a.gs = vec![0f32; n];
            a.fs = vec![0f32; n];
            a.par = vec![0i32; n];
            a.seen = vec![0u32; n];
            a.shut = vec![0u32; n];
        }
        a.generation += 1;
        let generation = a.generation;
        a.heap.clear();
        let gc = (g as usize) % cols;
        let gr = (g as usize) / cols;
        // octile distance to the goal, in tiles, scaled to pixels
        let hfun = |i: usize| -> f64 {
            let dc = (i % cols).abs_diff(gc) as f64;
            let dr = (i / cols).abs_diff(gr) as f64;
            (if dc > dr {
                dc + 0.41421356 * dr
            } else {
                dr + 0.41421356 * dc
            }) * ts
        };
        // push with the JS's sift-up (a `<=` comparison stops; ties keep the deeper node)
        fn push(a: &mut AstarScratch, i: u32) {
            a.heap.push(i);
            let mut k = a.heap.len() - 1;
            while k > 0 {
                let p = (k - 1) >> 1;
                if a.fs[a.heap[p] as usize] <= a.fs[a.heap[k] as usize] {
                    break;
                }
                a.heap.swap(p, k);
                k = p;
            }
        }
        let si = s as usize;
        a.gs[si] = 0.0;
        a.par[si] = -1;
        a.seen[si] = generation;
        a.shut[si] = 0;
        a.fs[si] = hfun(si) as f32;
        push(&mut a, s);
        let mut found = false;
        while !a.heap.is_empty() {
            let cur = a.heap[0];
            let last = a.heap.pop().unwrap();
            if !a.heap.is_empty() {
                a.heap[0] = last;
                // sift-down (strict `<`; ties resolve to the left child first)
                let mut k = 0usize;
                loop {
                    let l = 2 * k + 1;
                    let r = l + 1;
                    let mut m = k;
                    let len = a.heap.len();
                    if l < len && a.fs[a.heap[l] as usize] < a.fs[a.heap[m] as usize] {
                        m = l;
                    }
                    if r < len && a.fs[a.heap[r] as usize] < a.fs[a.heap[m] as usize] {
                        m = r;
                    }
                    if m == k {
                        break;
                    }
                    a.heap.swap(m, k);
                    k = m;
                }
            }
            if a.shut[cur as usize] == generation {
                continue;
            }
            a.shut[cur as usize] = generation;
            core.work += 8.0;
            if cur == g {
                found = true;
                break;
            }
            let cc = (cur as usize) % cols;
            let cr = (cur as usize) / cols;
            let gcur = a.gs[cur as usize] as f64;
            for k in 0..8 {
                let nc = cc as i64 + ASTAR_DX[k];
                let nr = cr as i64 + ASTAR_DY[k];
                if nc < 0 || nc >= cols as i64 || nr < 0 || nr >= rows as i64 {
                    continue;
                }
                let (nc, nr) = (nc as usize, nr as usize);
                let ni = nr * cols + nc;
                let w = tile_fee(core, ni, floor, want, k_eff);
                if w < 0.0 {
                    continue;
                }
                // no cutting corners: a diagonal step needs both orthogonal tiles open
                if k >= 4
                    && (!tables::TERRAIN[core.field.tiles[cr * cols + nc] as usize].passable
                        || !tables::TERRAIN[core.field.tiles[nr * cols + cc] as usize].passable)
                {
                    continue;
                }
                let ng = gcur + ASTAR_STEP[k] * ts * w;
                if a.seen[ni] != generation || ng < a.gs[ni] as f64 {
                    a.seen[ni] = generation;
                    a.shut[ni] = 0;
                    a.gs[ni] = ng as f32;
                    a.par[ni] = cur as i32;
                    a.fs[ni] = (ng + hfun(ni)) as f32;
                    push(&mut a, ni as u32);
                }
            }
        }
        let cells = if found {
            let mut cells = Vec::new();
            let mut i = g as i32;
            while i >= 0 {
                cells.push(i as u32);
                i = a.par[i as usize];
            }
            cells.reverse();
            Some(cells)
        } else {
            None
        };
        core.astar_scratch = a;
        cells
    }
}

impl Battle {
    /// 03b_battle.js buildPath — a walking man's route (a straggler rejoining
    /// his block): any passable way.  (Callers are the straggler-detour and
    /// pocket-escape branches — probed dead on every course so far; the guard
    /// in movement.rs stays until a course wakes them.)
    #[allow(dead_code)]
    pub fn build_path(
        core: &mut CoreState,
        _world: &mut World,
        sx: f64,
        sy: f64,
        gx: f64,
        gy: f64,
        radius: f64,
    ) -> Option<Vec<(f64, f64)>> {
        let cells = Battle::astar(core, sx, sy, gx, gy, 0.0, 0.0, 0.0)?;
        let cols = core.field.cols;
        let ts = cfg::TILE as f64;
        let mut pts: Vec<(f64, f64)> = cells
            .iter()
            .map(|&i| {
                (
                    (((i as usize) % cols) as f64 + 0.5) * ts,
                    (((i as usize) / cols) as f64 + 0.5) * ts,
                )
            })
            .collect();
        let last = pts.len() - 1;
        pts[last] = (gx, gy);
        let mut out = Vec::new();
        let mut from = (sx, sy);
        let mut i = 0usize;
        while i < pts.len() - 1 {
            let mut j = pts.len() - 1;
            while j > i + 1
                && !crate::movement::line_walkable(
                    &core.field,
                    from.0,
                    from.1,
                    pts[j].0,
                    pts[j].1,
                    radius,
                )
            {
                j -= 1;
            }
            out.push(pts[j]);
            from = pts[j];
            i = j;
        }
        Some(out)
    }
}

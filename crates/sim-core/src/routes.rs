//! routes.rs
//! Produces: the route search a block's order is planned with — planRoute's
//! work budget, the straight-line cost, friend fees, and the plan weigher —
//! 03b_battle.js ports, line for line.  The astar + string-pull half of
//! _planRoute lands with plan 01d (on the gate courses the straight line is
//! walkable, so astar is unreachable — it panics if that ever changes).
//! Consumes: battle.rs, field.rs, sim-data.
//! PARITY: `fc` is a Float32Array in the JS — f32 storage mirrored; the work
//! counters (`_work`, `_planWork`) are observable state and compared.

use crate::battle::{Battle, CoreState, MoraleState, form};
use crate::v8_trig;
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
    /// the friend-fee overlay used for this plan (f32, like the JS cache)
    pub fc: Option<Vec<f32>>,
}

/// 03b_battle.js tileFee — what one pixel of travel through tile `i` costs a
/// block that wants `want` px of room.  -1 where impassable.
pub fn tile_fee(
    core: &mut CoreState,
    _world: &mut World,
    i: usize,
    want: f64,
    k_eff: f64,
    fc: Option<&[f32]>,
) -> f64 {
    let t = tables::TERRAIN[core.field.tiles[i] as usize];
    if !t.passable {
        return -1.0;
    }
    if want <= 0.0 {
        return 1.0 / t.speed;
    }
    // the room at the tile's centre: to the nearest rock or water, or the border
    let d = ((want
        - (core.field.clearance[i] as f64 - cfg::TILE as f64 / 2.0)
            .min(core.field.border[i] as f64))
        / want)
        .clamp(0.0, 1.0);
    (1.0 + k_eff * d * d) / t.speed + fc.map_or(0.0, |fc| fc[i] as f64)
}

/// 03b_battle.js lineCost — what a block would pay to walk the straight line:
/// length at ground speed plus fees, or -1 where it crosses impassable ground.
/// The starting point is not judged: a block standing by a wall must still leave.
#[allow(clippy::too_many_arguments)] // the JS signature, mirrored
pub fn line_cost(
    core: &mut CoreState,
    world: &mut World,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    want: f64,
    k_eff: f64,
    fc: Option<&[f32]>,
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
        c += tile_fee(core, world, cell, want, k_eff, fc) * h;
    }
    c
}
// __FEES__
/// 03b_battle.js friendFees — soft fees for the tiles where `mover` would
/// overlap the friendly blocks it could mean going through or round.
/// Returns None when there are no friends (the JS null).
pub fn friend_fees(
    core: &mut CoreState,
    world: &mut World,
    fi: usize,
    friends: &[usize],
) -> Option<Vec<f32>> {
    if friends.is_empty() {
        return None;
    }
    let ts = cfg::TILE as f64;
    let n = core.field.cols * core.field.rows;
    if core.fc.len() != n {
        core.fc = vec![0f32; n];
    }
    let mut fc = std::mem::take(&mut core.fc);
    let (m_hx, m_hy, mover_speed, mover_bound, press) = {
        let f = form(core, world, fi);
        (
            (f.files - 1) as f64 * f.spacing / 2.0,
            (f.lattice_ranks - 1) as f64 * f.depth / 2.0,
            f.speed,
            f.bound_radius,
            cfg::LANE_PRESS,
        )
    };
    let (mv_ax, mv_ay) = (
        form(core, world, fi).anchor_x,
        form(core, world, fi).anchor_y,
    );
    for &o in friends {
        let (
            o_speed,
            o_ax,
            o_ay,
            o_facing,
            o_files,
            o_ranks,
            o_spacing,
            o_depth,
            o_avx,
            o_avy,
            no_order,
        ) = {
            let g = form(core, world, o);
            (
                g.speed,
                g.anchor_x,
                g.anchor_y,
                g.facing,
                g.files,
                g.lattice_ranks,
                g.spacing,
                g.depth,
                g.avx,
                g.avy,
                g.dest.is_none() && g.attack_target.is_none(),
            )
        };
        // a friend this mover is meaningfully faster than will open ranks (the
        // traffic pass guarantees it) — it is not in the way
        if mover_speed >= o_speed * press {
            continue;
        }
        // nor a stander with no order in hand, where its ranks have ground to
        // part into for a lane along the mover's line of approach
        if no_order && crate::math::v8_hypot(o_avx, o_avy) < 5.0 {
            // a stander with ground to part into a lane along the mover's line
            // of approach: not in the way (the traffic pass guarantees the part)
            let th = v8_trig::atan2(o_ay - mv_ay, o_ax - mv_ax);
            if Battle::lane_room(core, world, o, th, mover_bound + cfg::LANE_MARGIN, 0.0).is_some()
            {
                continue;
            }
        }
        let th = v8_trig::atan2(o_ay - mv_ay, o_ax - mv_ax);
        let dd = th - o_facing;
        // the mover's extent across the friend's frontage, and along its depth
        let eu = m_hx * v8_trig::cos(dd).abs() + m_hy * v8_trig::sin(dd).abs();
        let ev = m_hx * v8_trig::sin(dd).abs() + m_hy * v8_trig::cos(dd).abs();
        let hx = (o_files - 1) as f64 * o_spacing / 2.0 + eu + cfg::MEMBER_R + ts / 2.0;
        let hy = (o_ranks - 1) as f64 * o_depth / 2.0 + ev + cfg::MEMBER_R + ts / 2.0;
        let fx = v8_trig::cos(o_facing);
        let fy = v8_trig::sin(o_facing);
        let r_cap = crate::math::v8_hypot(hx, hy);
        let c0 = (((o_ax - r_cap) / ts) as i64).clamp(0, core.field.cols as i64 - 1);
        let c1 = (((o_ax + r_cap) / ts) as i64).clamp(0, core.field.cols as i64 - 1);
        let r0 = (((o_ay - r_cap) / ts) as i64).clamp(0, core.field.rows as i64 - 1);
        let r1 = (((o_ay + r_cap) / ts) as i64).clamp(0, core.field.rows as i64 - 1);
        let cols = core.field.cols;
        for r in r0..=r1 {
            for c in c0..=c1 {
                let px = (c as f64 + 0.5) * ts - o_ax;
                let py = (r as f64 + 0.5) * ts - o_ay;
                let u = -px * fy + py * fx;
                let v = px * fx + py * fy;
                if u.abs() <= hx && v.abs() <= hy {
                    fc[(r as usize) * cols + c as usize] = cfg::FRIEND_COST as f32;
                }
            }
        }
    }
    core.fc = fc;
    Some(std::mem::take(&mut core.fc))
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
                f.spacing * cfg::BODY_K,
                f.files,
                f.spacing,
                f.lattice_ranks,
                f.anchor_x,
                f.anchor_y,
            )
        };
        let hw = (f_files - 1) as f64 * f_spacing / 2.0 + r;
        let want = hw + cfg::ROOM_MARGIN;
        // deep blocks have slack: their ranks flow around a bump that a thin
        // line must round
        let k_eff = cfg::TIGHT_COST * (5.0 / f_ranks as f64).clamp(0.3, 1.0);
        // any friend within reach of the line from here to the goal
        let mut friends = Vec::new();
        for (oi, _o) in core.formations.iter().enumerate() {
            let o = form(core, world, oi);
            if oi == fi
                || o.army != form(core, world, fi).army
                || o.removed
                || o.state == MoraleState::Routing
                || o.members.is_empty()
            {
                continue;
            }
            let reach = form(core, world, fi).bound_radius + o.bound_radius + 320.0;
            let dx = gx - ax;
            let dy = gy - ay;
            // JS `len2 = dx*dx + dy*dy || 1` — a zero-guard, not a slack term
            let l2_raw = (gx - ax) * (gx - ax) + (gy - ay) * (gy - ay);
            let len2 = if l2_raw == 0.0 { 1.0 } else { l2_raw };
            let t = (((o.anchor_x - ax) * dx + (o.anchor_y - ay) * dy) / len2).clamp(0.0, 1.0);
            let px = ax + dx * t;
            let py = ay + dy * t;
            let ddx = px - o.anchor_x;
            let ddy = py - o.anchor_y;
            if ddx * ddx + ddy * ddy < reach * reach {
                friends.push(oi);
            }
        }
        let fc = crate::routes::friend_fees(core, world, fi, &friends);
        let fc_ref = fc.as_deref();
        let d_straight = ((gx - ax) * (gx - ax) + (gy - ay) * (gy - ay)).sqrt();
        let straight = line_cost(core, world, ax, ay, gx, gy, want, k_eff, fc_ref);
        // what this plan would cost, for the caller to weigh against the route it has
        core.last_plan = Some(LastPlan {
            cost: if straight >= 0.0 {
                straight
            } else {
                f64::INFINITY
            },
            want,
            k_eff,
            fc: fc.clone(),
        });
        if straight >= 0.0 && straight <= d_straight + 8.0 {
            return PlanOutcome::Straight; // JS null: the straight line is as good
        }
        // the search, then the string-pull smoothing
        let Some(cells) = Battle::astar(core, world, ax, ay, gx, gy, want, k_eff, fc_ref) else {
            // no way for the block: a lone man can still walk it, and then the
            // straight line is fine; otherwise the goal point alone is the route,
            // priced above any real detour so the caller prefers what it had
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
            let fee = tile_fee(core, world, b, want, k_eff, fc_ref);
            cost[k] = cost[k - 1] + step * ts * fee;
        }
        // string-pull: jump to the farthest point a straight line reaches for no
        // more than the tile route it replaces costs (the farthest point is found
        // by halving: the test is not quite monotone, but near enough)
        let mut out: Vec<(f64, f64)> = Vec::new();
        let mut fx = ax;
        let mut fy = ay;
        let mut base = 0.0f64;
        let mut i = 0usize;
        let ok = |core: &mut CoreState,
                  world: &mut World,
                  cx: f64,
                  cy: f64,
                  j: usize,
                  base: f64|
         -> bool {
            let c = line_cost(core, world, cx, cy, pts[j].0, pts[j].1, want, k_eff, fc_ref);
            c >= 0.0 && c <= cost[j] - base + 8.0
        };
        while i < plen - 1 {
            let mut lo = i + 1;
            let mut hi = plen - 1;

            let j = if ok(core, world, fx, fy, hi, base) {
                hi
            } else {
                while hi - lo > 1 {
                    let mid = (lo + hi) >> 1;
                    if ok(core, world, fx, fy, mid, base) {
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
        let mut total = 0.0f64;
        fx = ax;
        fy = ay;
        for wp in &out {
            let c = line_cost(core, world, fx, fy, wp.0, wp.1, want, k_eff, fc_ref);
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
    let (want, k_eff, fc) = match &core.last_plan {
        Some(p) => (p.want, p.k_eff, p.fc.clone()),
        None => return -1.0,
    };
    let fc_ref = fc.as_deref();
    let (ax, ay) = {
        let f = form(core, world, fi);
        (f.anchor_x, f.anchor_y)
    };
    let mut c = line_cost(
        core,
        world,
        ax,
        ay,
        r[path_idx + 1].0,
        r[path_idx + 1].1,
        want,
        k_eff,
        fc_ref,
    );
    for k in path_idx + 1..r.len() - 1 {
        if c < 0.0 {
            break;
        }
        c += line_cost(
            core,
            world,
            r[k].0,
            r[k].1,
            r[k + 1].0,
            r[k + 1].1,
            want,
            k_eff,
            fc_ref,
        );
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
        world: &mut World,
        sx: f64,
        sy: f64,
        gx: f64,
        gy: f64,
        want: f64,
        k_eff: f64,
        fc: Option<&[f32]>,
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
                let w = tile_fee(core, world, ni, want, k_eff, fc);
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
        world: &mut World,
        sx: f64,
        sy: f64,
        gx: f64,
        gy: f64,
        radius: f64,
    ) -> Option<Vec<(f64, f64)>> {
        let cells = Battle::astar(core, world, sx, sy, gx, gy, 0.0, 0.0, None)?;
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

//! routes.rs
//! Produces: the route search a block's order is planned with — planRoute's
//! work budget, the straight-line cost, friend fees, and the plan weigher —
//! 03b_battle.js ports, line for line.  The astar + string-pull half of
//! _planRoute lands with plan 01d (on the gate courses the straight line is
//! walkable, so astar is unreachable — it panics if that ever changes).
//! Consumes: battle.rs, field.rs, sim-data.
//! PARITY: `fc` is a Float32Array in the JS — f32 storage mirrored; the work
//! counters (`_work`, `_planWork`) are observable state and compared.

use crate::battle::{Battle, MoraleState};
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
pub fn tile_fee(b: &Battle, i: usize, want: f64, k_eff: f64, fc: Option<&[f32]>) -> f64 {
    let t = tables::TERRAIN[b.field.tiles[i] as usize];
    if !t.passable {
        return -1.0;
    }
    if want <= 0.0 {
        return 1.0 / t.speed;
    }
    // the room at the tile's centre: to the nearest rock or water, or the border
    let d = ((want
        - (b.field.clearance[i] as f64 - cfg::TILE as f64 / 2.0).min(b.field.border[i] as f64))
        / want)
        .clamp(0.0, 1.0);
    (1.0 + k_eff * d * d) / t.speed + fc.map_or(0.0, |fc| fc[i] as f64)
}

/// 03b_battle.js lineCost — what a block would pay to walk the straight line:
/// length at ground speed plus fees, or -1 where it crosses impassable ground.
/// The starting point is not judged: a block standing by a wall must still leave.
#[allow(clippy::too_many_arguments)] // the JS signature, mirrored
pub fn line_cost(
    b: &mut Battle,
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
    b.work += steps as f64;
    for i in 1..=steps {
        let t = i as f64 / steps as f64;
        if !b.field.passable(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t) {
            return -1.0;
        }
        let cell = b.field.cell_at(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
        c += tile_fee(b, cell, want, k_eff, fc) * h;
    }
    c
}
// __FEES__
/// 03b_battle.js friendFees — soft fees for the tiles where `mover` would
/// overlap the friendly blocks it could mean going through or round.
/// Returns None when there are no friends (the JS null).
pub fn friend_fees(b: &mut Battle, fi: usize, friends: &[usize]) -> Option<Vec<f32>> {
    if friends.is_empty() {
        return None;
    }
    let ts = cfg::TILE as f64;
    let n = b.field.cols * b.field.rows;
    if b.fc.len() != n {
        b.fc = vec![0f32; n];
    }
    let mut fc = std::mem::take(&mut b.fc);
    let (m_hx, m_hy, mover_speed, mover_bound, press, margin) = {
        let f = &b.formations[fi];
        (
            (f.files - 1) as f64 * f.spacing / 2.0,
            (f.lattice_ranks - 1) as f64 * f.depth / 2.0,
            f.speed,
            f.bound_radius,
            cfg::LANE_PRESS,
            cfg::LANE_MARGIN,
        )
    };
    let (mv_ax, mv_ay) = (b.formations[fi].anchor_x, b.formations[fi].anchor_y);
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
            let g = &b.formations[o];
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
        if no_order && (o_avx * o_avx + o_avy * o_avy).sqrt() < 5.0 {
            let th = (o_ay - mv_ay).atan2(o_ax - mv_ax);
            // laneRoom — plan 01e (multi-cohort courses only)
            let _ = (th, mover_bound + margin);
            unimplemented!("laneRoom ports with plan 01e");
        }
        let th = (o_ay - mv_ay).atan2(o_ax - mv_ax);
        let dd = th - o_facing;
        // the mover's extent across the friend's frontage, and along its depth
        let eu = m_hx * dd.cos().abs() + m_hy * dd.sin().abs();
        let ev = m_hx * dd.sin().abs() + m_hy * dd.cos().abs();
        let hx = (o_files - 1) as f64 * o_spacing / 2.0 + eu + cfg::MEMBER_R + ts / 2.0;
        let hy = (o_ranks - 1) as f64 * o_depth / 2.0 + ev + cfg::MEMBER_R + ts / 2.0;
        let fx = o_facing.cos();
        let fy = o_facing.sin();
        let r_cap = hx.hypot(hy);
        let c0 = (((o_ax - r_cap) / ts) as i64).clamp(0, b.field.cols as i64 - 1);
        let c1 = (((o_ax + r_cap) / ts) as i64).clamp(0, b.field.cols as i64 - 1);
        let r0 = (((o_ay - r_cap) / ts) as i64).clamp(0, b.field.rows as i64 - 1);
        let r1 = (((o_ay + r_cap) / ts) as i64).clamp(0, b.field.rows as i64 - 1);
        let cols = b.field.cols;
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
    b.fc = fc;
    Some(std::mem::take(&mut b.fc))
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
    pub fn plan_route(&mut self, fi: usize, gx: f64, gy: f64) -> PlanOutcome {
        if self.plan_tick != self.tick as i64 {
            self.plan_tick = self.tick as i64;
            self.plan_work = 0.0;
        }
        if self.plan_work > cfg::PLAN_BUDGET_WORK as f64 {
            return PlanOutcome::Deferred;
        }
        let w0 = self.work;
        let outcome = self.plan_route_inner(fi, gx, gy);
        self.plan_work += self.work - w0;
        outcome
    }

    /// 03b_battle.js _planRoute — the straight-line weigher; the astar +
    /// string-pull half is plan 01d and panics if ever reached (unreachable on
    /// the gate courses, where the straight line threads the gap walkable).
    fn plan_route_inner(&mut self, fi: usize, gx: f64, gy: f64) -> PlanOutcome {
        let (r, f_files, f_spacing, f_ranks, ax, ay) = {
            let f = &self.formations[fi];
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
        for (oi, o) in self.formations.iter().enumerate() {
            if oi == fi
                || o.army != self.formations[fi].army
                || o.removed
                || o.state == MoraleState::Routing
                || o.members.is_empty()
            {
                continue;
            }
            let reach = self.formations[fi].bound_radius + o.bound_radius + 320.0;
            let dx = gx - ax;
            let dy = gy - ay;
            let len2 = (dx * dx + dy * dy) + 1.0;
            let t = (((o.anchor_x - ax) * dx + (o.anchor_y - ay) * dy) / len2).clamp(0.0, 1.0);
            let px = ax + dx * t;
            let py = ay + dy * t;
            let ddx = px - o.anchor_x;
            let ddy = py - o.anchor_y;
            if ddx * ddx + ddy * ddy < reach * reach {
                friends.push(oi);
            }
        }
        let fc = crate::routes::friend_fees(self, fi, &friends);
        let fc_ref = fc.as_deref();
        let d_straight = ((gx - ax) * (gx - ax) + (gy - ay) * (gy - ay)).sqrt();
        let straight = line_cost(self, ax, ay, gx, gy, want, k_eff, fc_ref);
        // what this plan would cost, for the caller to weigh against the route it has
        self.last_plan = Some(LastPlan {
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
        // plan 01d: astar + the string-pull smoothing — unreachable on the gate
        // courses (their straight line threads the gap walkable); panics loudly
        // if that ever changes
        unimplemented!("astar ports with plan 01d");
    }
}

/// 03b_battle.js routeCost — what it would cost `f` to keep on along the
/// route it has, from where it stands (-1 when there is no route/plan).
pub fn route_cost(b: &mut Battle, fi: usize) -> f64 {
    let (route, path_idx) = {
        let f = &b.formations[fi];
        (f._route.clone(), f.path_idx)
    };
    let Some(r) = route else { return -1.0 };
    if r.len() < 2 {
        return -1.0;
    }
    let (want, k_eff, fc) = match &b.last_plan {
        Some(p) => (p.want, p.k_eff, p.fc.clone()),
        None => return -1.0,
    };
    let fc_ref = fc.as_deref();
    let (ax, ay) = {
        let f = &b.formations[fi];
        (f.anchor_x, f.anchor_y)
    };
    let mut c = line_cost(
        b,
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
            b,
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

//! anchor.rs
//! Produces: the body's motion — updateAnchor (goal selection, the holdback
//! and goal-wait politics, route planning and pursuit, the body vote, the march with its wheel rate and braking, exact arrival, the stall clock) plus the blockers and nearestEnemyFormation — 03_sim.js ports, line for line. Consumes: battle.rs, routes.rs, movement.rs, field.rs. PARITY: atan2/sin/cos in the wheel law — byte-exact target, the documented tolerance fallback if V8 and glibc disagree in the last ulp.

use crate::battle::{Battle, CoreState, Member, MoraleState, form, form_mut};
use crate::routes::PlanOutcome;
use crate::v8_trig;
use bevy_ecs::world::World;
use sim_data::config::cfg;

/// 03b_battle.js nearestEnemyFormation — nearest opposing formation by anchor
/// distance (None in the courses: one army, no enemies).
impl Battle {
    /// The nearest enemy formation within the engage cap — the attack-order target lookup (plan 03 consumes it).
    /// The nearest enemy formation within the engage cap — the attack-order target lookup (plan 03 consumes it).
    /// The nearest enemy formation within the engage cap — the attack-order target lookup (plan 03 consumes it).
    /// The nearest enemy formation within the engage cap — the attack-order target lookup (plan 03 consumes it).
    pub fn nearest_enemy_formation(&self, fi: usize) -> Option<usize> {
        let f = self.form(fi);
        let mut best: Option<usize> = None;
        let mut bd = 1e12f64;
        for (oi, _o) in self.core().formations.iter().enumerate() {
            let o = self.form(oi);
            if o.army == f.army || o.removed || o.members.is_empty() {
                continue;
            }
            let dx = f.anchor_x - o.anchor_x;
            let dy = f.anchor_y - o.anchor_y;
            let d = dx * dx + dy * dy;
            if d < bd {
                bd = d;
                best = Some(oi);
            }
        }
        best
    }
}
// __BLOCKER__
/// A friendly-block obstacle snapshot (unitBlocker's `rects` entries).  `x`/`y`
/// are taken at creation, like the JS; the formation itself is read live by
/// blocksOverlap, exactly as the JS does.
pub struct UnitRect {
    pub formation: usize,
    pub x: f64,
    pub y: f64,
    pub parked: bool,
}

/// 03b_battle.js unitBlocker — friendly blocks as obstacles for another
/// block's order point.  Routing friends and enemies are not obstacles.
pub struct UnitBlocker {
    pub rects: Vec<UnitRect>,
}

impl UnitBlocker {
    fn holders(
        &self,
        core: &CoreState,
        world: &World,
        fi: usize,
        x: f64,
        y: f64,
        pad: f64,
    ) -> Vec<usize> {
        let mut out = Vec::new();
        for (k, r) in self.rects.iter().enumerate() {
            if Battle::blocks_overlap(core, world, fi, x, y, r.formation, r.x, r.y, pad, true) {
                out.push(k);
            }
        }
        out
    }

    /// the point sits on a PARKED holder's ground, grown by a body radius
    /// (D23: the wait-point stability check — the held spot is kept while it
    /// stays off the friend's ground)
    pub fn point_parked(
        &self,
        core: &CoreState,
        world: &World,
        _fi: usize,
        x: f64,
        y: f64,
    ) -> bool {
        for r in &self.rects {
            if !r.parked {
                continue;
            }
            let g = form(core, world, r.formation);
            let (cb, sb) = (v8_trig::cos(g.facing), v8_trig::sin(g.facing));
            let dx = x - r.x;
            let dy = y - r.y;
            let along = dx * cb + dy * sb;
            let across = -dx * sb + dy * cb;
            let (hw, hd) = (
                g.files as f64 * g.spacing * 0.5,
                g.lattice_ranks as f64 * g.depth * 0.5,
            );
            if along.abs() <= hd + cfg::MEMBER_R && across.abs() <= hw + cfg::MEMBER_R {
                return true;
            }
        }
        false
    }

    /// a PARKED friend's ground covers the point (D23 rule: this — and only
    /// this — makes a cohort stand at its wait point; a moving friend is
    /// walked through and the contacts resolve the press)
    pub fn parked_at(&self, core: &CoreState, world: &World, fi: usize, x: f64, y: f64) -> bool {
        let h = self.holders(core, world, fi, x, y, 0.0);
        !h.is_empty() && h.iter().all(|&k| self.rects[k].parked)
    }
}
// __OVERLAP__
impl Battle {
    /// 03b_battle.js blocksOverlap — separating-axis test for the two blocks'
    /// rectangles at the given poses (`pad` px of free ground around a;
    /// `as_line` takes a as it stands opened-out of a passage, not as the
    /// column it is in just now).
    #[allow(clippy::too_many_arguments)] // the JS signature, mirrored
    pub fn blocks_overlap(
        core: &CoreState,
        world: &World,
        fi_a: usize,
        ax: f64,
        ay: f64,
        fi_b: usize,
        bx: f64,
        by: f64,
        pad: f64,
        as_line: bool,
    ) -> bool {
        let fa = form(core, world, fi_a);
        Self::blocks_overlap_shape(core, world, fa, ax, ay, fi_b, bx, by, pad, as_line)
    }

    /// the separating-axis test against a (possibly synthetic) shape — the
    /// traffic pass builds a ghost presser shape (facing + lattice metrics).
    #[allow(clippy::too_many_arguments)] // the JS signature, mirrored
    pub fn blocks_overlap_shape(
        core: &CoreState,
        world: &World,
        a: &crate::battle::Formation,
        ax: f64,
        ay: f64,
        fi_b: usize,
        bx: f64,
        by: f64,
        pad: f64,
        as_line: bool,
    ) -> bool {
        let b = form(core, world, fi_b);
        let (ca, sa) = (v8_trig::cos(a.facing), v8_trig::sin(a.facing));
        let (cb, sb) = (v8_trig::cos(b.facing), v8_trig::sin(b.facing));
        let mut da = a.lattice_ranks as f64 * a.depth / 2.0 + pad;
        let mut fa = a.files as f64 * a.spacing / 2.0 + pad; // a: half-depth, half-frontage
        if as_line && a.column && a.files_line > 0 {
            fa = a.files_line as f64 * a.spacing / 2.0 + pad;
            da = ((a.slot_count.max(1) as f64) / a.files_line as f64).ceil() * a.depth / 2.0 + pad;
        }
        let db = b.lattice_ranks as f64 * b.depth / 2.0;
        let fb = b.files as f64 * b.spacing / 2.0;
        let dx = bx - ax;
        let dy = by - ay;
        // b's facing on a's two axes (along and across); a's on b's is the same pair
        let c1 = cb * ca + sb * sa;
        let s1 = -cb * sa + sb * ca;
        if (dx * ca + dy * sa).abs() > da + db * c1.abs() + fb * s1.abs() {
            return false;
        }
        if ((-dx) * sa + dy * ca).abs() > fa + db * s1.abs() + fb * c1.abs() {
            return false;
        }
        if (dx * cb + dy * sb).abs() > db + da * c1.abs() + fa * s1.abs() {
            return false;
        }
        if ((-dx) * sb + dy * cb).abs() > fb + da * s1.abs() + fa * c1.abs() {
            return false;
        }
        true
    }

    /// 03b_battle.js unitBlocker — friendly blocks as obstacles for another
    /// block's order point.  Routing friends and enemies are not obstacles.
    pub fn unit_blocker(core: &CoreState, world: &World, fi: usize) -> Option<UnitBlocker> {
        let f = form(core, world, fi);
        let mut rects = Vec::new();
        for (gi, _g) in core.formations.iter().enumerate() {
            let g = form(core, world, gi);
            if gi == fi
                || g.army != f.army
                || g.removed
                || g.state == MoraleState::Routing
                || g.members.is_empty()
            {
                continue;
            }
            let d = ((f.anchor_x - g.anchor_x).powi(2) + (f.anchor_y - g.anchor_y).powi(2)).sqrt();
            if d > f.bound_radius + g.bound_radius + 320.0 {
                continue;
            }
            rects.push(UnitRect {
                formation: gi,
                x: g.anchor_x,
                y: g.anchor_y,
                parked: g.dest.is_none() && g.attack_target.is_none(),
            });
        }
        if rects.is_empty() {
            None
        } else {
            Some(UnitBlocker { rects })
        }
    }
}
// __PURSUE__
impl Battle {
    /// 03_sim.js _setRoute — install the waypoints and their arc lengths.
    pub fn set_route(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        route: Option<Vec<(f64, f64)>>,
        x: f64,
        y: f64,
    ) {
        let f = form_mut(core, world, fi);
        f.path = route.clone();
        f.path_idx = 0;
        let Some(route) = route else {
            f._route = None;
            return;
        };
        let mut r = f._route.take().unwrap_or_default();
        r.clear();
        r.push((x, y));
        for wp in &route {
            r.push(*wp);
        }
        let mut l = f._route_len.take().unwrap_or_default();
        l.clear();
        l.resize(r.len(), 0.0);
        l[0] = 0.0;
        for i in 1..r.len() {
            let (ax, ay) = r[i - 1];
            let (bx, by) = r[i];
            l[i] = l[i - 1] + ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt();
        }
        f._route = Some(r);
        f._route_len = Some(l);
        f._route_s = 0.0;
        f._route_off = 0.0;
    }

    /// 03_sim.js _pursue — nearest leg, one-way progress, the look-ahead point;
    /// returns the distance still to travel along the route.
    pub fn pursue(core: &mut CoreState, world: &mut World, fi: usize) -> f64 {
        let (n, ax, ay) = {
            let f = form(core, world, fi);
            (
                f._route.as_ref().map(|r| r.len()).unwrap_or(0),
                f.anchor_x,
                f.anchor_y,
            )
        };
        let route = form(core, world, fi)._route.clone().unwrap_or_default();
        let lens = form(core, world, fi)._route_len.clone().unwrap_or_default();
        let mut best = form(core, world, fi).path_idx;
        let mut best_off = f64::INFINITY;
        let mut best_s = form(core, world, fi)._route_s;
        let last = (n - 2).min(form(core, world, fi).path_idx + 2);
        for k in form(core, world, fi).path_idx..=last {
            let (a, bpt) = (route[k], route[k + 1]);
            let dx = bpt.0 - a.0;
            let dy = bpt.1 - a.1;
            let l2_raw = dx * dx + dy * dy;
            // JS `l2 = dx*dx + dy*dy || 1` — a zero-guard, not a slack term
            let l2 = if l2_raw == 0.0 { 1.0 } else { l2_raw };
            let t = (((ax - a.0) * dx + (ay - a.1) * dy) / l2).clamp(0.0, 1.0);
            let px = a.0 + dx * t;
            let py = a.1 + dy * t;
            let off = ((ax - px).powi(2) + (ay - py).powi(2)).sqrt();
            if off < best_off {
                best = k;
                best_off = off;
                best_s = lens[k] + l2.sqrt() * t;
            }
        }
        // progress along the route is one-way
        {
            let f = form_mut(core, world, fi);
            if best_s >= f._route_s {
                f.path_idx = best;
                f._route_s = best_s;
            }
            f._route_off = best_off;
        }
        // the look reads the UPDATED progress and leg — the JS reads this._routeS / this.pathIdx after the one-way update above
        let (route_s_now, look_from, bound_radius) = {
            let f = form(core, world, fi);
            (f._route_s, f.path_idx, f.bound_radius)
        };
        let s_end = lens[n - 1];
        let room = core.field.clearance_at(ax, ay) - cfg::TILE as f64 / 2.0;
        let look = (room * cfg::LOOK_ROOM).clamp(
            cfg::LOOK_MIN,
            (bound_radius * cfg::LOOK_MAX_K).max(cfg::LOOK_MIN),
        );
        let s_cap = s_end.min(route_s_now + look);
        let q = Battle::route_point(core, world, fi, s_cap, look_from);
        let f = form_mut(core, world, fi);
        f._look = (q.0, q.1);
        (s_end - f._route_s).max(0.0)
    }

    /// 03_sim.js _routePoint — the point `s` px along the route from leg `from`
    /// (clamped), with the zero-segment fallback.
    pub fn route_point(
        core: &CoreState,
        world: &World,
        fi: usize,
        s: f64,
        from: usize,
    ) -> (f64, f64, f64, f64) {
        let f = form(core, world, fi);
        let r = f._route.as_ref().expect("route_point without a route");
        let l = f._route_len.as_ref().expect("route_point without lengths");
        let n = r.len();
        let mut j = (from as i64).clamp(0, n as i64 - 2) as usize;
        while j < n - 2 && s > l[j + 1] {
            j += 1;
        }
        let a = r[j];
        let b = r[j + 1];
        let seg_raw = l[j + 1] - l[j];
        let seg_l = if seg_raw == 0.0 { 1.0 } else { seg_raw };
        let t = ((s - l[j]) / seg_l).clamp(0.0, 1.0);
        (
            a.0 + (b.0 - a.0) * t,
            a.1 + (b.1 - a.1) * t,
            (b.0 - a.0) / seg_l,
            (b.1 - a.1) / seg_l,
        )
    }
}
// __ANCHOR__
impl Battle {
    /// 03_sim.js updateAnchor — the body walks where it looks, at a pace a man
    /// can hold.  Movement slice: updatePassage (01f) is a no-op on the gate
    /// course (probed: 0 changes on GAP-WIDE L1) and is stubbed; updateMorale
    /// (03) is stubbed — no combat, so no morale flow; deathT is excluded from
    /// the compared schema.  The attack branch (plan 03) is ported as dormant:
    /// attack_target is None on every course.
    pub fn update_anchor(core: &mut CoreState, world: &mut World, fi: usize, dt: f64) {
        // ---- attackTarget hygiene — plan 03 (no enemies in the courses) ---- attackTarget hygiene — plan 03 (no enemies in the courses: the drop + reacquire branch, nearest enemy within 600 px, never fires here)
        let _ = form(core, world, fi).attack_target;

        // ---- where the body is going ----
        let mut goal: Option<(f64, f64)> = None;
        let attacking = false;
        {
            let f = form_mut(core, world, fi);
            f._at_foe = false;
            if let Some(d) = f.dest {
                let dist = ((f.anchor_x - d.0).powi(2) + (f.anchor_y - d.1).powi(2)).sqrt();
                if dist <= 0.5 {
                    f.dest = None;
                    f.avx = 0.0;
                    f.avy = 0.0;
                } else {
                    goal = Some(d);
                }
            }
        }

        // ---- a friend has right of way: walk to the holding point and stand (set and cleared by Battle.updateTraffic — plan 01e; None here).  D24, from the LINE-UP probe: a packed deployment deadlocked with every cohort holding for a neighbour that itself had an order (hold_d = 0, av = 0, the waiver rotating to the next friend the tick it expired) — a cohort never stand-holds for a friend WITH AN ORDER: marching friends press through, the contacts resolve it, and the march resumes the moment the way opens.  Two gates remain: near home the goal owns the ground outright (within half a body length no hold applies at all — the 95%-short seam freeze), and a friend PARKED on the way still holds (D23; arrival parks a body, and parked bodies are what latecomers queue against). ----
        let mut held = false;
        let mut waiting = false;
        let mut yielding = false;
        {
            let f = form(core, world, fi);
            if let (Some(hb), Some(g)) = (f._holdback, goal) {
                let holder = form(core, world, hb.for_fi);
                let holder_parked = holder.dest.is_none() && holder.attack_target.is_none();
                let gd = ((f.anchor_x - g.0).powi(2) + (f.anchor_y - g.1).powi(2)).sqrt();
                if gd > f.bound_radius * 0.5 && holder_parked {
                    yielding = true;
                    let d = ((f.anchor_x - hb.x).powi(2) + (f.anchor_y - hb.y).powi(2)).sqrt();
                    if d > 6.0 {
                        goal = Some((hb.x, hb.y));
                        held = true;
                    } else {
                        goal = None;
                        let f = form_mut(core, world, fi);
                        f.avx *= 0.5;
                        f.avy *= 0.5; // stand
                        waiting = true;
                    }
                }
            }
        }

        // ---- ground for the order point (D23): a friend PARKED on it holds it — the cohort walks to the wait point and stands until the friend leaves; a friend with an order covering it is walked through, the contacts resolving the press (the player's target never moves) ----
        let wait_pt: Option<(f64, f64)>;
        {
            let f_id = form(core, world, fi).id;
            let has_goal = goal.is_some();
            let due = (core.tick + f_id as u64).is_multiple_of(5);
            let gwp_exists = form(core, world, fi)._goal_wait_pt.is_some();
            if has_goal && !held {
                // the probe runs only when due (JS `!this._goalWaitPt || (battle.core.tick + this.id) % 5 === 0`); when it is skipped the stored point is left untouched.  Found at OVERTAKE L2 tick 631: we wiped the wait point set the tick before, dropped the hold, and marched on while the JS stood.
                let probe_ran = !gwp_exists || due;
                let avoid = if probe_ran {
                    Battle::unit_blocker(core, world, fi)
                } else {
                    None
                };
                let p: Option<(f64, f64)> = None;
                let cut = attacking;
                let mut p = p;
                if let Some(ub) = &avoid
                    && let Some(g) = goal
                    && ub.parked_at(core, world, fi, g.0, g.1)
                {
                    // keep the wait point already held while it stays off the parked friend's ground — recomputing lets two equidistant tiles flip the body back and forth
                    let held_wp = form(core, world, fi)
                        ._goal_wait_pt
                        .filter(|wp| !ub.point_parked(core, world, fi, wp.0, wp.1));
                    p = held_wp.or_else(|| {
                        // the nearest tile the parked friend does not cover, measured from the anchor (03_sim 1062)
                        let ub_owned = ub;
                        let fi_us = fi;
                        core.field.nearest_open_tile(
                            g.0,
                            g.1,
                            Some(form(core, world, fi).anchor_x),
                            Some(form(core, world, fi).anchor_y),
                            Some(&|x: f64, y: f64| ub_owned.point_parked(core, world, fi_us, x, y)),
                        )
                    });
                }
                if probe_ran {
                    if let Some(pp) = p {
                        if cut {
                            form_mut(core, world, fi)._goal_wait_pt = None;
                            goal = Some(pp);
                        } else {
                            form_mut(core, world, fi)._goal_wait_pt = Some(pp);
                        }
                    } else {
                        form_mut(core, world, fi)._goal_wait_pt = None;
                    }
                }
            } else {
                form_mut(core, world, fi)._goal_wait_pt = None;
            }
            wait_pt = form(core, world, fi)._goal_wait_pt;
            let _ = f_id;
        }
        {
            let f = form_mut(core, world, fi);
            f._goal_wait_t = if wait_pt.is_some() {
                f._goal_wait_t + dt
            } else {
                0.0
            };
        }
        if let Some(wp) = wait_pt {
            let (ax2, ay2, avx2, avy2) = {
                let f = form(core, world, fi);
                (f.anchor_x, f.anchor_y, f.avx, f.avy)
            };
            if ((ax2 - wp.0).powi(2) + (ay2 - wp.1).powi(2)).sqrt() > 6.0 {
                goal = Some(wp);
                held = true;
            } else {
                goal = None;
                let f = form_mut(core, world, fi);
                f.avx *= 0.5;
                f.avy *= 0.5; // stand
                waiting = true;
                let _ = (ax2, ay2, avx2, avy2);
            }
        }
        {
            let f = form_mut(core, world, fi);
            f._yield_wait = if yielding { f._yield_wait + dt } else { 0.0 };
        }
        // __ANCHOR_PLAN__ ---- route planning: a fresh order plans at once; the route is reviewed every REPLAN_TICKS, each block in its own tick, and whenever the body has been shoved off it ----
        {
            let has_goal = goal.is_some();
            let (no_dest, no_target) = {
                let f = form(core, world, fi);
                (f.dest.is_none(), f.attack_target.is_none())
            };
            // JS gates the key/review/planRoute block on `goal && !held` (03_sim.js:1089): a block holding at a friend's edge keeps the route of its order — no fresh key, no review, no replan while held.  Found at OVERTAKE L2 tick 630: we replanned mid-hold.
            if has_goal && !held {
                let goal_now = goal.unwrap();
                let key = format!(
                    "m{},{}",
                    (goal_now.0 / 8.0) as i64,
                    (goal_now.1 / 8.0) as i64
                );
                let fresh = {
                    let f = form(core, world, fi);
                    f._path_key.as_deref() != Some(key.as_str())
                };
                if fresh {
                    {
                        let now = core.time;
                        let f = form_mut(core, world, fi);
                        f._path_key = Some(key.clone());
                        f._path_time = now;
                        if f.path.is_none() {
                            f._plan_pending = true; // no route in hand for this order yet
                        }
                    }
                    // a short hop slides sideways/backwards keeping its facing; only a real march turns
                    let jump = {
                        let f = form(core, world, fi);
                        f._prev_goal.is_none()
                            || f._prev_goal
                                .map(|pg| {
                                    ((goal_now.0 - pg.0).powi(2) + (goal_now.1 - pg.1).powi(2))
                                        .sqrt()
                                        > (30.0f64).max(f.bound_radius * 0.5)
                                })
                                .unwrap_or(true)
                    };
                    if jump || !form(core, world, fi).moving {
                        let (ax, ay) = {
                            let f = form(core, world, fi);
                            (f.anchor_x, f.anchor_y)
                        };
                        let d_goal = ((ax - goal_now.0).powi(2) + (ay - goal_now.1).powi(2)).sqrt();
                        let range =
                            cfg::SIDE_MIN.max(form(core, world, fi).bound_radius * cfg::SIDE_RANGE);
                        let f = form_mut(core, world, fi);
                        f.keep_facing = d_goal <= range;
                    }
                }
                let f = form_mut(core, world, fi);
                f._prev_goal = Some(goal_now);
                let _ = f;
                // reviewed every 1.5 s, each block in its own tick; sooner when shoved off the route
                let review = core.tick % cfg::REPLAN_TICKS as u64
                    == (f_id_of(core, world, fi) * 11) % cfg::REPLAN_TICKS as u64;
                let stray = {
                    let f = form(core, world, fi);
                    f.path.is_some()
                        && f._route.is_some()
                        && f._route_off > (40.0f64).max(f.bound_radius * 0.8)
                };
                let fresh_now = fresh;
                if fresh_now || form(core, world, fi)._replan || review || stray {
                    let outcome = Battle::plan_route(core, world, fi, goal_now.0, goal_now.1);
                    match outcome {
                        PlanOutcome::Deferred => {
                            form_mut(core, world, fi)._replan = true; // out of search time; plan next tick
                        }
                        outcome => {
                            {
                                let f = form_mut(core, world, fi);
                                f._replan = false;
                                f._plan_pending = false;
                            }
                            // an existing route is kept unless the fresh one is clearly better (REPLAN_GAIN) — GAP-WIDE's path is None on first plan, so take is true there
                            let mut take = true;
                            if !fresh_now && !stray && !attacking {
                                let (has_route, has_r) = {
                                    let f = form(core, world, fi);
                                    (f.path.is_some(), f._route.is_some())
                                };
                                if has_route && has_r {
                                    let old = crate::routes::route_cost(core, world, fi);
                                    let fresh_cost = core
                                        .last_plan
                                        .as_ref()
                                        .map(|p| p.cost)
                                        .unwrap_or(f64::INFINITY);
                                    take = old < 0.0 || fresh_cost < old * (1.0 - cfg::REPLAN_GAIN);
                                }
                            }
                            if take {
                                let (ax, ay) = {
                                    let f = form(core, world, fi);
                                    (f.anchor_x, f.anchor_y)
                                };
                                let route = match outcome {
                                    PlanOutcome::Route(r) => Some(r),
                                    PlanOutcome::Straight => None,
                                    PlanOutcome::Deferred => unreachable!(),
                                };
                                Battle::set_route(core, world, fi, route, ax, ay);
                            }
                        }
                    }
                }
            } else if no_dest && no_target {
                // no order in hand at all
                let f = form_mut(core, world, fi);
                f._path_key = None;
                f._prev_goal = None;
                f.path = None;
                f._replan = false;
            }
        }
        // __ANCHOR_TRAVEL__ ---- travel target: a point a little ahead on the route, or the goal itself when the way is straight ----
        let mut tx = goal.map(|g| g.0).unwrap_or_else(|| {
            let f = form(core, world, fi);
            f.anchor_x
        });
        let mut ty = goal.map(|g| g.1).unwrap_or_else(|| {
            let f = form(core, world, fi);
            f.anchor_y
        });
        let mut d_rem = match goal {
            Some(g) => {
                let f = form(core, world, fi);
                ((f.anchor_x - g.0).powi(2) + (f.anchor_y - g.1).powi(2)).sqrt()
            }
            None => 0.0,
        };
        if goal.is_some() && !held {
            let has_route = {
                let f = form(core, world, fi);
                f.path.is_some() && f._route.is_some()
            };
            if has_route {
                d_rem = Battle::pursue(core, world, fi);
                let look = form(core, world, fi)._look;
                tx = look.0;
                ty = look.1;
            }
        }
        // __ANCHOR_MOVE__ ---- the body votes: men lagging behind, or blocked by a wall of bodies, slow the anchor ----
        let mut body_mul = 1.0f64;
        {
            // phase 1: the vote's reads — spacing/lane tolerance, the men's lag/block/pressure, and the formation state the writes below need
            let f0 = form(core, world, fi);
            let sp = f0.spacing;
            let lane_tol = f0.lane_half;
            let member_list = f0.members.clone();
            let is_column = f0.column;
            let at_foe = f0._at_foe;
            let stall_t = f0.stall_t;
            let mut far = 0usize;
            let mut blocked = 0usize;
            let mut foe = 0usize;
            for &mi in &member_list {
                let mm = world
                    .get::<Member>(core.members[mi])
                    .expect("member entity alive");
                let miss = if lane_tol > 0.0 { mm.dev_fore } else { mm.dev };
                if miss > sp * 3.0 {
                    far += 1;
                }
                if mm.push_t > 0.0 {
                    blocked += 1;
                }
                if mm.pressure_t > 0.0 {
                    foe += 1; // in contact with an enemy: a fight, not a jam
                }
            }
            let n_m = member_list.len();
            let far_frac = if n_m > 0 {
                far as f64 / n_m as f64
            } else {
                0.0
            };
            let block_frac = if n_m > 0 {
                blocked as f64 / n_m as f64
            } else {
                0.0
            };
            // phase 2: the writes (the vote is re-made every tick — 03_sim:1160)
            let f = form_mut(core, world, fi);
            f.body_drag = false;
            f.far_frac = far_frac;
            f.block_frac = block_frac;
            if far_frac > 0.08 {
                body_mul = (1.0 - (far_frac - 0.08) / 0.17).clamp(0.0, 1.0);
                f.body_drag = true;
            }
            // a block closed into a column is pressing the walls by design: pressing is not jamming, and the body walks on
            if is_column && block_frac > 0.6 {
                let b2 = (1.0 - (block_frac - 0.6) / 0.3).clamp(0.0, 1.0);
                if b2 < body_mul {
                    body_mul = b2;
                }
                body_mul = body_mul.max(0.3);
            }
            // never wait forever on stragglers that cannot come: creep on after a while
            if far_frac > 0.25 && block_frac <= 0.3 {
                f.hold_t += dt;
                if f.hold_t > cfg::HOLD_MAX {
                    body_mul = body_mul.max(0.5);
                }
            } else {
                f.hold_t = 0.0;
            }
            // never freeze for good: a body standing on one spot a while with somewhere to go walks on — not while it is fighting
            let foe_free = foe == 0;
            f.creeping = false;
            f.creep_mul = 0.0;
            if goal.is_some() && foe_free && (!attacking || !at_foe) && stall_t > cfg::STALL_CREEP {
                let k = ((stall_t - cfg::STALL_CREEP) / (cfg::STALL_FREE - cfg::STALL_CREEP))
                    .clamp(0.0, 1.0);
                body_mul = body_mul.max(0.4 + 0.6 * k);
                f.creep_mul = 0.4 + 0.6 * k;
                f.creeping = true;
            }
        }
        // __ANCHOR_MOVE2__ ---- move the body ----
        let terr = {
            let f = form(core, world, fi);
            core.field.terrain_speed_at(f.anchor_x, f.anchor_y)
        };
        let v_walk = {
            let f = form(core, world, fi);
            f.speed * cfg::WALK_ANCHOR * terr
        };
        let mut tvx = 0.0;
        let mut tvy = 0.0;
        {
            let f = form_mut(core, world, fi);
            f.wheeling = false;
        }
        if goal.is_some() {
            let keep = form(core, world, fi).keep_facing;
            if keep {
                // translate toward the target without turning; ease into the stop
                let (ax, ay) = {
                    let f = form(core, world, fi);
                    (f.anchor_x, f.anchor_y)
                };
                let dx = tx - ax;
                let dy = ty - ay;
                // JS `Math.sqrt(...) || 1` — a zero-guard, not a clamp: a norm in (0, 1) is used as-is (03_sim.js:1196)
                let d_raw = (dx * dx + dy * dy).sqrt();
                let d = if d_raw == 0.0 { 1.0 } else { d_raw };
                let (side_anchor, anchor_decel) = (cfg::SIDE_ANCHOR, cfg::ANCHOR_DECEL);
                let (f_speed, pending) = {
                    let f = form(core, world, fi);
                    (f.speed, f._plan_pending)
                };
                let v_full = f_speed * side_anchor * terr * body_mul;
                let v_stop =
                    (2.0 * (f_speed * side_anchor / anchor_decel) * (d_rem - 0.3).max(0.0)).sqrt();
                let v = if pending {
                    0.0
                } else {
                    v_full.min(v_stop).min(d / dt)
                };
                tvx = (dx / d) * v;
                tvy = (dy / d) * v;
            } else {
                // __MARCH__ march: face the way of travel at the block's wheel rate, step off once aligned; in a fight the facing is frozen
                let (ax, ay) = {
                    let f = form(core, world, fi);
                    (f.anchor_x, f.anchor_y)
                };
                // JS `dist(ax, ay, tx, ty) || 1` — zero-guard (03_sim.js:1205; dist is plain sqrt: `Math.sqrt(dx*dx + dy*dy)`)
                let d_t_raw = ((tx - ax).powi(2) + (ty - ay).powi(2)).sqrt();
                let d_t = if d_t_raw == 0.0 { 1.0 } else { d_t_raw };
                let ux = (tx - ax) / d_t;
                let uy = (ty - ay) / d_t;
                let want_face = v8_trig::atan2(uy, ux);
                {
                    let f = form_mut(core, world, fi);
                    let diff = crate::battle::norm_a(want_face - f.facing);
                    let turn_max = f.turn_rate * terr * dt;
                    let wrestling = (f.in_contact_t > 0.0 || f._at_foe) && diff.abs() < 0.9;
                    if !wrestling {
                        f.facing =
                            crate::battle::norm_a(f.facing + diff.clamp(-turn_max, turn_max));
                    }
                }
                let (
                    align,
                    turn_rate,
                    bound_radius,
                    lane_half,
                    lane_w,
                    has_leader,
                    lead_v,
                    lead_gap,
                    creeping,
                    creep_mul,
                    has_path,
                    plan_pending,
                ) = {
                    let f = form(core, world, fi);
                    (
                        crate::battle::norm_a(want_face - f.facing).abs(),
                        f.turn_rate,
                        f.bound_radius,
                        f.lane_half,
                        f._lane_w,
                        f._leader.is_some(),
                        f._lead_v,
                        f._lead_gap,
                        f.creeping,
                        f.creep_mul,
                        f.path.is_some(),
                        f._plan_pending,
                    )
                };
                {
                    let f = form_mut(core, world, fi);
                    f.wheeling = align > 0.3;
                }
                let v_full = v_walk * body_mul;
                let v_stop = (2.0 * (v_walk / cfg::ANCHOR_DECEL) * (d_rem - 0.3).max(0.0)).sqrt();
                let mut v = if align > cfg::TURN_INPLACE {
                    0.0
                } else {
                    v_full * v8_trig::cos(align).clamp(0.35, 1.0)
                };
                v = v.min(v_stop);
                // a new order whose route is not searched yet: stand, never step off blind — it is planned next tick
                if plan_pending {
                    v = 0.0;
                }
                // ranks parting for a friend, or closing after one: the body takes a slow pace while the lane widens (plan 01e: 0 until then)
                if lane_half > 0.0 && lane_w > 0.5 && lane_w < lane_half - 0.5 {
                    v = v.min(v_walk * cfg::LANE_PACE);
                }
                // a friend ahead in the same stream sets the pace (plan 01e)
                if has_leader {
                    let follow = (lead_v + cfg::FOLLOW_GAIN * lead_gap).max(0.0);
                    v = v.min(if creeping {
                        follow.max(v_full * creep_mul)
                    } else {
                        follow
                    });
                }
                // a corner is taken on the circle the look-ahead lays through the body, never faster than the body can wheel round it
                if has_path && d_rem > bound_radius {
                    let curve = 2.0 * v8_trig::sin(align) / d_t.max(8.0);
                    if curve > 1e-4 {
                        v = v.min(turn_rate * terr / curve);
                    }
                }
                // the body walks where it looks — on the last stretch it settles onto the exact order point even a few degrees off facing
                let (mut dirx, mut diry) = {
                    let f = form(core, world, fi);
                    (v8_trig::cos(f.facing), v8_trig::sin(f.facing))
                };
                if align < 1.2 && d_rem < 2.0 * bound_radius + 1.0 {
                    let k = (1.0 - d_rem / (2.0 * bound_radius + 1.0)).clamp(0.0, 1.0);
                    dirx += (ux - dirx) * k;
                    diry += (uy - diry) * k;
                    // JS `|| 1` — zero-guard: after the blend the norm can sit just under 1.0 and must divide as-is (03_sim.js:1247; found at OVERTAKE tick 1012 — the march-steering ulp)
                    let dl_raw = (dirx * dirx + diry * diry).sqrt();
                    let dl = if dl_raw == 0.0 { 1.0 } else { dl_raw };
                    dirx /= dl;
                    diry /= dl;
                }
                tvx = dirx * v;
                tvy = diry * v;
            }
        }
        // __ACCEL__ acceleration-limited anchor: no teleport starts, no glide stops
        {
            let f = form_mut(core, world, fi);
            let dvx = tvx - f.avx;
            let dvy = tvy - f.avy;
            let dv_t = (dvx * dvx + dvy * dvy).sqrt();
            // JS: `vWalk` declared at the top of updateAnchor carries `terr` (03_sim.js:1195) — the accel cap must too, or the anchor creeps an ulp off on slowed terrain (found at OVERTAKE tick 1012).
            let v_walk = f.speed * cfg::WALK_ANCHOR * terr;
            let cap = (if tvx * tvx + tvy * tvy > f.avx * f.avx + f.avy * f.avy {
                v_walk / cfg::ANCHOR_ACCEL
            } else {
                v_walk / cfg::ANCHOR_DECEL
            }) * dt;
            if dv_t <= cap || dv_t == 0.0 {
                f.avx = tvx;
                f.avy = tvy;
            } else {
                let k = cap / dv_t;
                f.avx += dvx * k;
                f.avy += dvy * k;
            }
            f.anchor_x += f.avx * dt;
            f.anchor_y += f.avy * dt;
        }
        // arrival: land exactly on the order point (never a holding point: that is a wait, not an order)
        if let Some(g) = goal
            && !attacking
            && !held
        {
            let (ax, ay, avx, avy) = {
                let f = form(core, world, fi);
                (f.anchor_x, f.anchor_y, f.avx, f.avy)
            };
            let d_now = ((ax - g.0).powi(2) + (ay - g.1).powi(2)).sqrt();
            let step = (avx * avx + avy * avy).sqrt() * dt;
            if d_now <= 0.6f64.max(step + 0.05) {
                // the ranks must have ground: if the lattice as it stands overhangs water or rock, sidle to the nearest spot where all of it fits
                let fa = form(core, world, fi)
                    .dest_facing
                    .unwrap_or(form(core, world, fi).facing);
                let fit = if Battle::lattice_fits_at(core, world, fi, g.0, g.1, fa) {
                    None
                } else {
                    Battle::fit_lattice(core, world, fi, g.0, g.1, fa)
                };
                let overhang = match fit {
                    Some((fx, fy)) => ((fx - g.0).powi(2) + (fy - g.1).powi(2)).sqrt() > 0.6,
                    None => false,
                };
                if overhang {
                    let (fx, fy) = fit.unwrap();
                    {
                        let f = form_mut(core, world, fi);
                        f.dest = Some((fx, fy));
                        f.path = None;
                        f._path_key = None;
                        f._prev_goal = None;
                    }
                    // the ground slide moved the order's answer: re-record for the standable spot
                    Battle::record_dest_slots(core, world, fi, (fx, fy), fa);
                } else {
                    let f = form_mut(core, world, fi);
                    f.anchor_x = g.0;
                    f.anchor_y = g.1;
                    f.avx = 0.0;
                    f.avy = 0.0;
                    f.dest = None;
                }
            }
        }
        // ---- dressing onto the drawn facing (orderPlace flow; the gate courses use no destFacing orders, so this stays dormant here) ---- ---- moving flag ---- ---- stall clock: how long the body has stayed within half its radius of one spot while it had somewhere to go (a wheel into position is not a stall; a queue behind a block traffic holds up is not a stall) ----
        {
            let f = form_mut(core, world, fi);
            let av_mag = (f.avx * f.avx + f.avy * f.avy).sqrt();
            if goal.is_none() && !waiting && f.dest_facing.is_some() {
                let settled = f.members.is_empty() || f.mean_dev < f.spacing * 0.5;
                f._settle_t += dt;
                if settled || f._settle_t > 3.0 {
                    let diff = crate::battle::norm_a(f.dest_facing.unwrap() - f.facing);
                    let turn_max = f.turn_rate * dt;
                    f.facing = crate::battle::norm_a(f.facing + diff.clamp(-turn_max, turn_max));
                    f.wheeling = diff.abs() > 0.02;
                    if diff.abs() < 0.01 {
                        f.facing = crate::battle::norm_a(f.dest_facing.unwrap());
                        f.dest_facing = None;
                        f.dest_facing_hold = false;
                        f.wheeling = false;
                        // the wheel is done: the frozen lattice retires with its order (D24)
                        f.dest_slots = None;
                        f.dest_anchor = None;
                    }
                }
            } else {
                f._settle_t = 0.0;
            }
            f.moving = goal.is_some() || av_mag > 0.5 || f.wheeling;
            if goal.is_some() && !f.wheeling && !f._queue_wait {
                let moved_far = match (f._stall_x, f._stall_y) {
                    (Some(sx), Some(sy)) => {
                        ((f.anchor_x - sx).powi(2) + (f.anchor_y - sy).powi(2)).sqrt()
                            > (24.0f64).max(f.bound_radius * 0.5)
                    }
                    _ => true,
                };
                if moved_far {
                    f._stall_x = Some(f.anchor_x);
                    f._stall_y = Some(f.anchor_y);
                    f.stall_t = 0.0;
                } else {
                    f.stall_t += dt;
                }
            } else {
                f._stall_x = None;
                // JS clears ONLY _stallX in the reset (03_sim 1313: `} else { this._stallX = undefined; this.stallT = 0; }`) — _stallY keeps its stale value until the next checkpoint overwrites it.  Mirrored exactly (the h2 net caught this).
                f.stall_t = 0.0;
            }
        }
        // ---- compacting gaps after casualties: gated on deathT > 1.2 s — deathT advances in updateMorale (plan 03), so this never fires in the movement slice; compactRanks ports with the casualty slice ---- ---- dressing ranks after a march: men a wheel or a squeeze left on the wrong side of comrades in place cannot push through them (bodies are hard); once the body has stood still a moment they take the nearest free places (03_sim 1323-1335) ----
        {
            let f = form(core, world, fi);
            let av_mag_here = (f.avx * f.avx + f.avy * f.avy).sqrt();
            let n_m = f.members.len();
            let halted = goal.is_none()
                && av_mag_here < 0.5
                && f.dest_facing.is_none()
                && n_m > 0
                && !f.wheeling
                && f.state != MoraleState::Routing
                && f.in_contact_t <= 0.0;
            if halted {
                let (now, tick) = (core.time, core.tick);
                let needs = Battle::dress_needed(core, world, fi);
                let fire = {
                    let f = form_mut(core, world, fi);
                    f._dress_t += dt;
                    let gate15 = tick
                        .checked_add(f.id as u64)
                        .is_some_and(|t| t.is_multiple_of(15));
                    let fire = !f._dress_done
                        && f._dress_t > cfg::DRESS_WAIT
                        && now - f.dress_t2 > cfg::DRESS_INT
                        && gate15
                        && needs;
                    if fire {
                        f.dress_t2 = now;
                    }
                    fire
                };
                if fire && Battle::dress_ranks(core, world, fi) == 0 {
                    form_mut(core, world, fi)._dress_done = true;
                }
            } else {
                let f = form_mut(core, world, fi);
                f._dress_t = 0.0;
                f._dress_done = false;
            }
        }
        // ---- enemyGap — plan 03 (nearestEnemyFormation is None in courses) ---- ---- updatePassage — the way ahead narrows: close up, squeeze, glide sideways ----
        Battle::update_passage(core, world, fi, dt);
        // ---- glide advance + the per-tick slot recomputation ----
        {
            let f = form_mut(core, world, fi);
            if f._m_t < 1.0 {
                f._m_t = (f._m_t + dt / f._m_dur).min(1.0);
            }
        }
        Battle::compute_slots(core, world, fi);
    }
}

fn f_id_of(core: &CoreState, world: &World, fi: usize) -> u64 {
    form(core, world, fi).id as u64
}

// ---- passages (03_sim.js 705-871) ------------------------------------------ A block wider than the way ahead closes up to thread it: the files stand closer, or the lattice lays out anew with fewer files and more ranks — the same men, nobody crossing the block.  It opens out once its last rank is through, and steps sideways (latShift) to stand squarely in the room there is.
impl Battle {
    /// 03_sim.js _freeSide (836-851) — how far the ground stays walkable from
    /// (px, py) in the direction (dx, dy), with `need` px of free ground
    /// beyond every point, up to `cap`.  At least 4 px a step, so a walk along
    /// a wall keeps the wall at the same distance every step (the JS comment
    /// records the level-II OPEN-RANKS corridor misread this fixes).
    #[allow(clippy::too_many_arguments)] // the JS signature, mirrored
    fn free_side(
        core: &CoreState,
        _world: &World,
        px: f64,
        py: f64,
        dx: f64,
        dy: f64,
        need: f64,
        cap: f64,
    ) -> f64 {
        let mut d = 0.0f64;
        for _k in 0..120 {
            let q =
                crate::field::edge_dist(&core.field, px + dx * d, py + dy * d, cap + need) - need;
            if q < 0.0 {
                break;
            }
            d += 4.0f64.max(q * 0.8);
            if d >= cap {
                return cap;
            }
        }
        d.min(cap)
    }

    /// 03_sim.js glideLead (861-871) — how much further ahead a block looks for
    /// the narrow way: the ground it covers while its places glide into the
    /// lattice it may change into.
    fn glide_lead(core: &CoreState, world: &World, fi: usize) -> f64 {
        let f = form(core, world, fi);
        let n = (f.slot_count as f64).max(1.0);
        let line = if f.column {
            f.files_line.max(1)
        } else {
            f.files.max(1)
        } as f64;
        let ranks = (f.lattice_ranks as f64).max(1.0);
        let mut files_wanted = line;
        if !f.column {
            let deepest = ((n / line).ceil() * cfg::PASS_DEPTH_K).floor();
            if deepest >= 1.0 {
                files_wanted = ((n / deepest).ceil() as u32).clamp(1, line as u32) as f64;
            }
        }
        let t = 1.5 / (cfg::GLIDE_JOG - cfg::WALK_ANCHOR).max(0.05)
            * ((n / files_wanted).ceil() - ranks).abs()
            * f.depth
            * 0.7
            / f.speed.max(1.0);
        f.speed * cfg::WALK_ANCHOR * t.min(cfg::GLIDE_MAX)
    }

    /// 03_sim.js updatePassage (716-832) — called from update_anchor's tail,
    /// before the glide advance.  The attack branch reads a centroid (plan 03:
    /// attack_target is None on every course, so the look falls to `dest`).
    pub fn update_passage(core: &mut CoreState, world: &mut World, fi: usize, dt: f64) {
        let n = form(core, world, fi).slot_count;
        if n == 0 || !(cfg::PASS_DEPTH_K > 0.0 || cfg::LAT_RATE > 0.0) {
            return;
        }
        let tick = core.tick;
        let time = core.time;
        let id = form(core, world, fi).id;
        let marching =
            form(core, world, fi).dest.is_some() || form(core, world, fi).attack_target.is_some();
        let (avx, avy) = (form(core, world, fi).avx, form(core, world, fi).avy);
        let av_mag = (avx * avx + avy * avy).sqrt();
        // ---- the probe: the way ahead, now and along the look ----
        if form(core, world, fi)._pass.is_none() || (tick + id as u64).is_multiple_of(3) {
            let f = form(core, world, fi);
            let sp = f.spacing;
            let files = f.files;
            let ranks = f.lattice_ranks;
            let fx = v8_trig::cos(f.facing);
            let fy = v8_trig::sin(f.facing);
            let (rx, ry) = (-fy, fx);
            // the ground an outer file needs beyond its centre, and what the line needs in all
            let need = sp * cfg::BODY_K + cfg::PASS_MARGIN;
            let line = if f.column {
                f.files_line.max(1)
            } else {
                files.max(1)
            } as f64;
            // (beyond what the line needs in all with room to spare, the width no longer matters)
            let cap = (line - 1.0) * sp + 2.0 * need + 32.0;
            let half = (files as f64 - 1.0) * sp / 2.0;
            // where the body will be further along its way, and which way it will face
            let lead = cfg::PASS_LEAD * f.speed + Battle::glide_lead(core, world, fi);
            let n_adv =
                ((lead / (ranks as f64 * f.depth + 2.0 * need) - 1e-6).ceil() as usize).max(1);
            let (ax, ay) = (f.anchor_x, f.anchor_y);
            let mut adv: Vec<(f64, f64, f64, f64)> = Vec::new();
            for a in 1..=n_adv {
                let off = lead * a as f64 / n_adv as f64;
                let (mut qx, mut qy, mut qdx, mut qdy) = (ax, ay, fx, fy);
                if f.path.is_some() && f._route.is_some() {
                    let (qx2, qy2, qdx2, qdy2) =
                        Battle::route_point(core, world, fi, f._route_s + off, f.path_idx);
                    qx = qx2;
                    qy = qy2;
                    qdx = qdx2;
                    qdy = qdy2;
                } else {
                    // (the attack centroid is plan 03; no enemies in the courses)
                    if let Some(g) = f.dest {
                        let d = ((g.0 - ax) * (g.0 - ax) + (g.1 - ay) * (g.1 - ay)).sqrt();
                        let dd = if d == 0.0 { 1.0 } else { d };
                        qdx = (g.0 - ax) / dd;
                        qdy = (g.1 - ay) / dd;
                        qx += qdx * off;
                        qy += qdy * off;
                    }
                }
                // a step of the look that lies to or past a wall is no way at all
                if crate::field::edge_dist(&core.field, qx, qy, need) < need {
                    continue;
                }
                adv.push((qx, qy, qdx, qdy));
            }
            let mut w_cur = cap;
            let mut w_adv = cap;
            let mut lo = -cap / 2.0;
            let mut hi = cap / 2.0;
            for i in 0..ranks {
                let back = (i as f64 - (ranks as f64 - 1.0) / 2.0) * f.depth;
                // as the block stands — but a rank standing to or past a wall tells nothing about the way: the way there is over, not shut
                let sx = ax - fx * back;
                let sy = ay - fy * back;
                if crate::field::edge_dist(&core.field, sx, sy, need) >= need {
                    let wl = Battle::free_side(core, world, sx, sy, -rx, -ry, need, cap);
                    let wr = Battle::free_side(core, world, sx, sy, rx, ry, need, cap);
                    if wl + wr < w_cur {
                        w_cur = wl + wr;
                    }
                    lo = lo.max(need + half - wl);
                    hi = hi.min(wr - need - half);
                }
                // as it will stand at each step of the look further along its way
                for &(qx, qy, qdx, qdy) in &adv {
                    let sx = qx - qdx * back;
                    let sy = qy - qdy * back;
                    if crate::field::edge_dist(&core.field, sx, sy, need) < need {
                        continue;
                    }
                    let wl = Battle::free_side(core, world, sx, sy, -qdy, qdx, need, cap);
                    let wr = Battle::free_side(core, world, sx, sy, qdy, -qdx, need, cap);
                    if wl + wr < w_adv {
                        w_adv = wl + wr;
                    }
                }
            }
            form_mut(core, world, fi)._pass = Some(crate::battle::PassState {
                w_cur,
                w_adv,
                lo,
                hi,
                need,
            });
        }
        // ---- fold, unfold, and stand squarely ----
        let sp = form(core, world, fi).spacing;
        let line = if form(core, world, fi).column {
            form(core, world, fi).files_line.max(1)
        } else {
            form(core, world, fi).files.max(1)
        } as f64;
        let moving = marching && av_mag > 3.0;
        let p = match form(core, world, fi)._pass {
            Some(p) => p,
            None => return, // unreachable: the probe above always sets it
        };
        // f files stand in a way `w` wide when their outer men keep their margin
        let files_in =
            |w: f64| -> f64 { (((w - 2.0 * p.need) / sp).floor() + 1.0).clamp(1.0, n as f64) };
        // the line fits `w` (half a file of give, so it does not flap at the edge)
        let line_fits = |w: f64| -> bool { w >= (line - 1.0) * sp + 2.0 * p.need - 0.5 * sp };
        // the fewest files the block may close up into: ceil(n / f) ranks against ceil(n / line) now
        let deepest = ((n as f64 / line).ceil() * cfg::PASS_DEPTH_K).floor();
        let fewest = if deepest >= 1.0 {
            ((n as f64 / deepest).ceil() as u32).clamp(1, line as u32)
        } else {
            line as u32
        };
        let since = time - form(core, world, fi)._col_t;
        let folding = form(core, world, fi)._m_t < 1.0;
        if !form(core, world, fi).column {
            // as few files as the way calls for — but no fewer than the depth allows
            let files_wanted = files_in(p.w_adv).max(fewest as f64) as u32;
            if moving && !line_fits(p.w_adv) && (files_wanted as f64) < line {
                let f = form_mut(core, world, fi);
                f.column = true;
                f._files_auto = !f.files_ordered;
                f.files_ordered = true;
                Battle::redeal(core, world, fi, files_wanted);
                form_mut(core, world, fi)._col_t = time;
            }
        } else if line_fits(p.w_cur)
            && line_fits(p.w_adv)
            && form(core, world, fi)._m_t >= 1.0
            && since > cfg::PASS_INT
        {
            let files_ordered = !form(core, world, fi)._files_auto;
            let f = form_mut(core, world, fi);
            f.column = false;
            f.files_ordered = files_ordered;
            Battle::redeal(core, world, fi, line as u32);
            form_mut(core, world, fi)._col_t = time;
        } else {
            // the same depth rule as the first fold: a column narrows for a way, but never into a queue — one fold at a time: no re-deal while a glide runs, and afterwards only for a strictly narrower way
            let files_wanted = files_in(p.w_adv).max(fewest as f64) as u32;
            if moving
                && since > cfg::PASS_INT
                && !line_fits(p.w_adv)
                && !folding
                && files_wanted < form(core, world, fi).files
            {
                Battle::redeal(core, world, fi, files_wanted);
                form_mut(core, world, fi)._col_t = time;
            }
        }
        // stand squarely in what room there is
        let limit = (form(core, world, fi).files as f64 - 1.0) * sp / 2.0 + 24.0;
        let raw = if p.lo <= p.hi {
            0.0f64.clamp(p.lo, p.hi)
        } else {
            (p.lo + p.hi) / 2.0
        };
        let c_t = raw.clamp(-limit, limit);
        let rate = form(core, world, fi).speed * cfg::LAT_RATE * dt;
        let cur = form(core, world, fi).lat_shift;
        form_mut(core, world, fi).lat_shift = cur + (c_t - cur).clamp(-rate, rate);
    }
}

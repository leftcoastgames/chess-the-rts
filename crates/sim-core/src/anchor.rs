//! anchor.rs
//! Produces: the body's motion — updateAnchor (goal selection, the holdback
//! and goal-wait politics, route planning and pursuit, the body vote, the march with its wheel rate and braking, exact arrival, the stall clock) plus the blockers and nearestEnemyFormation — 03_sim.js ports, line for line. Consumes: battle.rs, routes.rs, movement.rs, field.rs. PARITY: atan2/sin/cos in the wheel law — byte-exact target, the documented tolerance fallback if V8 and glibc disagree in the last ulp.

use crate::battle::{Battle, ChargePhase, CoreState, form, form_mut, mem};
use crate::routes::PlanOutcome;
use bevy_ecs::world::World;
use sim_data::config::cfg;
use sim_data::tables;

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
        // D36 the march-through: the approach edge waypoint goes before the goal — the final leg marches through the destination footprint in the arrival orientation (the ground validated at the order by the reversed leading-edge solver)
        if let Some(ap) = f._approach {
            let n = r.len();
            if n >= 2 {
                let goal = r[n - 1];
                let d = ((goal.0 - ap.0).powi(2) + (goal.1 - ap.1).powi(2)).sqrt();
                let prev = r[n - 2];
                let dp = ((ap.0 - prev.0).powi(2) + (ap.1 - prev.1).powi(2)).sqrt();
                if d > 8.0
                    && dp > 8.0
                    && crate::movement::line_walkable(&core.field, ap.0, ap.1, goal.0, goal.1, 0.0)
                {
                    let idx = n - 1;
                    r.insert(idx, ap);
                    l.resize(r.len(), 0.0);
                    for k in idx..r.len() {
                        let a = r[k - 1];
                        let b = r[k];
                        l[k] = l[k - 1] + ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
                    }
                }
            }
        }
        f._route = Some(r);
        f._route_len = Some(l);
        f._route_s = 0.0;
        f._route_off = 0.0;
        f._lat_off = None; // D38: the centering retired with the commit — stays None
        f._react_wait.clear(); // D38r: a new route re-latches the wait points fresh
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
    /// The D26 dead-simple baseline.  The anchor translates along its terrain
    /// route at a march (never turns — the facing is the order's), brakes onto
    /// the order point, and the men's slot targets stretch under contact
    /// pressure (update_slot_targets).  An order completes when the anchor has
    /// landed AND every man stands within SLOT_EPS of his true slot — no
    /// timeouts, no forced settles: a cohort that cannot finish is a real jam
    /// the gates will catch.
    pub fn update_anchor(core: &mut CoreState, world: &mut World, fi: usize, dt: f64) {
        // ---- attackTarget: hygiene + the pursuit (plan 04 slice 2) ---- a live attack order tracks its target's anchor until contact; on contact the melee resolver owns the ground and the body parks.
        {
            let target_gone = {
                let f = form(core, world, fi);
                match f.attack_target {
                    Some(tfi) => {
                        let t = form(core, world, tfi);
                        // a removed cohort, a cohort with no living men (all killed or fled — plan 04 §4d), or a brother
                        t.removed
                            || t.members.iter().all(|&mi| mem(core, world, mi).dead)
                            || t.army == f.army
                    }
                    None => false,
                }
            };
            if target_gone {
                form_mut(core, world, fi).attack_target = None;
            } else {
                let (engaged, chasing, tax, tay) = {
                    let f = form(core, world, fi);
                    match f.attack_target {
                        Some(tfi) => {
                            let t = form(core, world, tfi);
                            (f.contact, !f.contact, t.anchor_x, t.anchor_y)
                        }
                        None => (false, false, 0.0, 0.0),
                    }
                };
                // the doctrine: cav charges through (slice 6) — every other kind keeps the melee law
                let is_cav = {
                    let f = form(core, world, fi);
                    f.members
                        .first()
                        .map(|&mi| tables::unit(mem(core, world, mi).type_key).cavalry)
                        .unwrap_or(false)
                };
                if is_cav {
                    if !engaged && chasing {
                        Battle::charge_doctrine(core, world, fi);
                    }
                } else {
                    // a ranged attacker stops at 0.8× its volley range and FIRES — charging in would silence the battery (slice 5)
                    let ranged_stop = {
                        let f = form(core, world, fi);
                        let first = f.members.first().map(|&mi| mem(core, world, mi).type_key);
                        first
                            .and_then(|k| {
                                let t = tables::unit(k);
                                t.ranged.then_some(t.range * 0.8)
                            })
                            .unwrap_or(40.0)
                    };
                    let f = form_mut(core, world, fi);
                    if !engaged && chasing && core.tick.is_multiple_of(15) {
                        let dist = ((f.anchor_x - tax).powi(2) + (f.anchor_y - tay).powi(2)).sqrt();
                        if ranged_stop > 40.0 {
                            // the ranged stand-off (slice 5): hold at 0.8× the volley range — charging in would silence the battery
                            if dist > ranged_stop {
                                let k = if dist > 0.0 { ranged_stop / dist } else { 0.0 };
                                let stop_x = f.anchor_x + (tax - f.anchor_x) * k;
                                let stop_y = f.anchor_y + (tay - f.anchor_y) * k;
                                f.dest = Some((stop_x, stop_y));
                            } else {
                                f.dest = None; // in range: hold and volley
                            }
                        } else if dist > 40.0 {
                            f.dest = Some((tax, tay)); // the melee law unchanged
                        }
                    }
                }
                // engaged: dest belongs to the melee resolver (plan 04 slice 2) — it aims the body's route at the battle line when walks are blocked
            }
        }

        // ---- where the body is going ----
        let mut goal: Option<(f64, f64)> = None;
        {
            let f = form_mut(core, world, fi);
            if let Some(d) = f.dest {
                let dist = ((f.anchor_x - d.0).powi(2) + (f.anchor_y - d.1).powi(2)).sqrt();
                if dist > 0.5 {
                    goal = Some(d);
                }
                // else: landed — the anchor stays put; dest clears when the men are in
            }
        }
        let landed = goal.is_none() && form(core, world, fi).dest.is_some();

        // __ANCHOR_PLAN__ ---- route planning: a fresh order plans at once; the route is reviewed on the clock and replanned when shoved off it (terrain only — D26 removed the friend fees: a route predicts nothing about friends) ----
        if let Some(goal_now) = goal {
            let key = format!(
                "m{},{}",
                (goal_now.0 / 8.0) as i64,
                (goal_now.1 / 8.0) as i64
            );
            let direct_pass = form(core, world, fi).charge_phase == ChargePhase::Pass;
            // a direct pass idles the planner whole: the fresh bookkeeping would flag pending (no route in hand) and the march's hold-for-route gate would park the charge
            let fresh = !direct_pass && {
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
            }
            {
                let f = form_mut(core, world, fi);
                f._prev_goal = Some(goal_now);
            }
            // D36: reviewed every REPLAN_TICKS, each block in its own tick — but NOT for SMOOTH (D37): the cleanup-passed drill route is the march's contract, and a mid-march re-draw shifted the vertices, re-latched the centering, and bounced the block.  SMOOTH replans on a fresh order, a real stray, or a deferred plan.
            let review = core.movement_style != crate::styles::Style::Smooth && {
                let f_id = form(core, world, fi).id;
                core.tick % cfg::REPLAN_TICKS as u64
                    == ((f_id as u64 * 11) % cfg::REPLAN_TICKS as u64)
            };
            let stray = {
                let f = form(core, world, fi);
                f.path.is_some()
                    && f._route.is_some()
                    && f._route_off > (40.0f64).max(f.bound_radius * 0.8)
            };
            if !direct_pass && (fresh || form(core, world, fi)._replan || review || stray) {
                let outcome = Battle::plan_route(core, world, fi, goal_now.0, goal_now.1);
                match outcome {
                    PlanOutcome::Deferred => {
                        form_mut(core, world, fi)._replan = true; // out of search time; replan next tick
                    }
                    outcome => Self::take_plan(core, world, fi, outcome, fresh, stray),
                }
            }
        } else if form(core, world, fi).dest.is_none()
            && form(core, world, fi).attack_target.is_none()
        {
            // no order in hand at all
            let f = form_mut(core, world, fi);
            f._path_key = None;
            f._prev_goal = None;
            f.path = None;
            f._replan = false;
        }
        Self::march_anchor(core, world, fi, goal, landed, dt);
    }

    /// weigh a fresh plan against the route in hand and take it when better
    fn take_plan(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        outcome: PlanOutcome,
        fresh: bool,
        stray: bool,
    ) {
        {
            let f = form_mut(core, world, fi);
            f._replan = false;
            f._plan_pending = false;
        }
        // an existing route is kept unless the fresh one is clearly better
        let mut take = true;
        if !fresh && !stray {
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

    /// the march, the arrival snap, the slot targets, and the completion check
    fn march_anchor(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        goal: Option<(f64, f64)>,
        landed: bool,
        dt: f64,
    ) {
        // __ANCHOR_TRAVEL__ ---- travel target: a point ahead on the route ----
        let mut tx = goal
            .map(|g| g.0)
            .unwrap_or_else(|| form(core, world, fi).anchor_x);
        let mut ty = goal
            .map(|g| g.1)
            .unwrap_or_else(|| form(core, world, fi).anchor_y);
        let mut d_rem = match goal {
            Some(g) => {
                let f = form(core, world, fi);
                ((f.anchor_x - g.0).powi(2) + (f.anchor_y - g.1).powi(2)).sqrt()
            }
            None => 0.0,
        };
        if goal.is_some() {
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
        // __ANCHOR_MOVE__ ---- the body translates where it looks — at a march, braking onto the order point, never turning (the facing is the order's from the moment it is given) ----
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
        if goal.is_some() {
            let (ax, ay) = {
                let f = form(core, world, fi);
                (f.anchor_x, f.anchor_y)
            };
            let dx = tx - ax;
            let dy = ty - ay;
            // JS `Math.sqrt(...) || 1` — a zero-guard, not a clamp
            let d_raw = (dx * dx + dy * dy).sqrt();
            let d = if d_raw == 0.0 { 1.0 } else { d_raw };
            let (f_speed, pending, creep) = {
                let f = form(core, world, fi);
                (f.speed, f._plan_pending, f.creep_mul)
            };
            // D38 THE TEMPO LAW: the column ALWAYS cruises at full speed under the catch-up governor — the reactive march's waiting men stand ON target (cohesion holds), the follow/queue men hand their dip to the governor through cohesion, and the re-form sprints full speed.  The ONE half-speed case is the passage of lines: the slower of the pair yields at half pace (the drill's own rule).  The fold/seam machinery is retired (D38).
            let drill_slow = {
                let f = form(core, world, fi);
                f.pass_k > 0.05 || f.lane_k > 0.05
            };
            let pace_mul = if drill_slow { cfg::SEAM_SLOW } else { 1.0 };
            let creep_eff = if drill_slow {
                1.0
            } else if creep > 0.0 {
                creep // D27 GOVERNED: the in-place fraction scales the cruise; 0 is the not-set default
            } else {
                1.0
            };
            let v_full = f_speed * cfg::WALK_ANCHOR * terr * pace_mul * creep_eff;
            let v_stop = (2.0 * (v_walk / cfg::ANCHOR_DECEL) * (d_rem - 0.3).max(0.0)).sqrt()
                * pace_mul.sqrt()
                * creep_eff.sqrt();
            let v = if pending {
                0.0
            } else {
                v_full.min(v_stop).min(d / dt)
            };
            tvx = (dx / d) * v;
            tvy = (dy / d) * v;
        }
        // __ACCEL__ acceleration-limited anchor: no teleport starts, no glide stops
        {
            let f = form_mut(core, world, fi);
            let dvx = tvx - f.avx;
            let dvy = tvy - f.avy;
            let dv_t = (dvx * dvx + dvy * dvy).sqrt();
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
        // arrival: land exactly on the order point (the destination was made legal when the order was given — no re-sliding here: the player's target is the truth, D22)
        if let Some(g) = goal {
            let (ax, ay, avx, avy) = {
                let f = form(core, world, fi);
                (f.anchor_x, f.anchor_y, f.avx, f.avy)
            };
            let d_now = ((ax - g.0).powi(2) + (ay - g.1).powi(2)).sqrt();
            let step = (avx * avx + avy * avy).sqrt() * dt;
            if d_now <= 0.6f64.max(step + 0.05) {
                let f = form_mut(core, world, fi);
                f.anchor_x = g.0;
                f.anchor_y = g.1;
                f.avx = 0.0;
                f.avy = 0.0;
                // D31 law A: the committed march width RELEASES at arrival — the men's targets return to the drawn lattice so the order can complete
                f.narrow_fold = 0;
                f.narrow_fold_target = 0;
                f.narrow_pitch = f.spacing;
            } else if Self::in_turn_in_window(core, world, fi) {
                // D31 law A → D34: the release window is the TURN-IN window — the remaining route can no longer hold the block's own depth (the final stretch), not a flat 150 px.  The commit's TARGET drops and the settle-gated cascade walks the restoration while the rank-by-rank turn-in runs (the snap above is the backstop)
                let f = form_mut(core, world, fi);
                f.narrow_fold_target = 0;
            }
        }
        // ---- the men's slot targets: the style dial (D27) ----
        let style = core.movement_style;
        Self::apply_style_slot_targets(core, world, fi, dt, style);
        // ---- order completion: every man on his true slot ----
        if landed && Self::order_complete(core, world, fi) {
            let f = form_mut(core, world, fi);
            f.dest = None;
            f.dest_slots = None;
            f.dest_anchor = None;
            f.attack_target = None;
            f.space_k = 1.0;
            f.path = None;
            f.path_idx = 0;
            f._path_key = None;
            f._path_time = -99.0;
            f._prev_goal = None;
            f._order_t = None;
            f._route = None;
            f._route_len = None;
            f._route_s = 0.0;
            f._route_off = 0.0;
            f._replan = false;
            f._plan_pending = false;
            // D28 SMOOTH: the arrival turn — the bodies take the footprint's facing in place (nobody moves; lat_facing has been the lattice's orientation the whole march)
            if style.smooth_laws() {
                f.facing = f.lat_facing;
            }
            // D29: the corridor state resets with the order — the arrived shape is the drawn one (D32: narrow_cant is the bend's engagement, not an angle — nothing to subtract; the bodies take the ORDERED footprint facing)
            f.narrow_pitch = f.spacing;
            f.narrow_fold = 0;
            f.narrow_fold_target = 0;
            f._approach = None;
            f._lat_off = None;
            f._react_wait.clear();
            f.facing = f.lat_facing;
            f.narrow_cant = 0.0;
            f.dirty = true;
        }
    }
}

// __SLOT_TARGETS__
impl Battle {
    /// The D27 slot law.  IN FLIGHT the cohort keeps its shape: each man's
    /// target is his own lattice place at the MOVING anchor, so the ranks
    /// march with the body and a man's miss is only ever his local shape
    /// error, not the march's remaining distance.  Places the ground refuses
    /// slide back along their ray from the anchor (static_slots' slide) — the
    /// funnel into a defile happens where the ground narrows, to exactly the
    /// slots the ground narrows under, only while it narrows.  The
    /// destination itself, `dest_slots`, stays close order for the arrival
    /// dress and order completion.
    ///
    /// A STATIONARY cohort stands on its close-order lattice around the
    /// planted anchor (the moving-anchor law with a still anchor); the
    /// landed dress phase likewise.  When the march ends the slots ARE the
    /// destination lattice, so the dress completes with the same machinery.
    #[allow(dead_code)] // the 03_sim.js updateSlotTargets mirror; the live
    // law is style_moving_anchor + compute_slots — kept for the parity docs
    fn update_slot_targets(core: &mut CoreState, world: &mut World, fi: usize, dt: f64) {
        let _ = dt; // no time-based state: the targets follow the anchor's pose alone
        let (dest_now, ax_f, ay_f) = {
            let f = form(core, world, fi);
            (f.dest, f.anchor_x, f.anchor_y)
        };
        let in_flight = match dest_now {
            Some(d) => ((ax_f - d.0).powi(2) + (ay_f - d.1).powi(2)).sqrt() > 0.5,
            None => false,
        };
        if !in_flight {
            // landed or unordered: the close-order answer at the anchor's pose
            Battle::compute_slots(core, world, fi);
            return;
        }
        // in flight: the close-order lattice AT THE MOVING ANCHOR, with the per-place clearance slide (each slot the ground cannot host slides back along its ray — the funnel happens only to the slots in the narrow, only while they are in it)
        Battle::compute_slots(core, world, fi);
        // the slot targets ride the anchor's motion: a man's base pace is his place's own motion, so the approach term only corrects local error
        let (avx, avy, n_slots) = {
            let f = form(core, world, fi);
            (f.avx, f.avy, f.slots.len())
        };
        let member_list = form(core, world, fi).members.clone();
        let f = form_mut(core, world, fi);
        for s in f.slots.iter_mut().take(n_slots) {
            s.vx = avx;
            s.vy = avy;
        }
        let _ = member_list; // mover_t markers are consumed by the YIELD style
        // (styles.rs); the baseline ignores them beyond the contact pass
    }

    /// an order is complete when every man stands within SLOT_EPS of his TRUE
    /// (close-order) slot at the landed anchor — the in-flight targets ARE
    /// the same lattice law, so a cohort that kept its shape completes the
    /// moment it lands; a cohort that lost its shape must dress first
    fn order_complete(core: &CoreState, world: &World, fi: usize) -> bool {
        let f = form(core, world, fi);
        let Some(ds) = &f.dest_slots else {
            return true;
        };
        if f.members.is_empty() {
            return true;
        }
        for &mi in &f.members {
            let m = mem(core, world, mi);
            let si = m.slot;
            if si < 0 || (si as usize) >= ds.len() {
                continue;
            }
            let (tx, ty) = ds[si as usize];
            let d = ((tx - m.x).powi(2) + (ty - m.y).powi(2)).sqrt();
            if d > cfg::SLOT_EPS {
                return false;
            }
        }
        true
    }
}

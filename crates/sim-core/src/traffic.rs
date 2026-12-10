//! traffic.rs
//! Produces: updateTraffic — lanes held open for a faster presser, right of way
//! between crossing blocks, following, and the queue flag (03b_battle.js
//! 757-966), with laneRoom (975-996) and yieldPoint (997-1055).  The
//! multi-cohort half of the movement engine: the last thing standing between
//! the port and the sixteen-course gate.
//! Consumes: battle.rs, field.rs, sim-data.
//! PARITY: every trig call goes through v8_trig (decision D9); Math.hypot
//! sites use v8_hypot; the sweeps are time-stepped with plain arithmetic;
//! formation identity compares are index compares (JS object identity).

#![allow(clippy::needless_range_loop)]
#![allow(clippy::collapsible_if)]
#![allow(clippy::type_complexity)]

use crate::battle::{Battle, CoreState, Holdback, MoraleState, form, form_mut};
use crate::math::v8_hypot;
use crate::v8_trig;
use bevy_ecs::world::World;
use sim_data::config::cfg;

impl Battle {
    /// 03b_battle.js updateTraffic (757-966) — runs every 5th tick from the
    /// pipeline (the caller gates on tick % 5).  Three passes: bookkeeping,
    /// lanes, then follow/yield; the queue flag is read off afterwards.
    pub fn update_traffic(core: &mut CoreState, world: &mut World) {
        let elapsed = (core.time - core._traffic_t.unwrap_or(core.time)).max(0.0);
        core._traffic_t = Some(core.time);
        let now = core.time;
        let forms = core.formations.len();
        // (takes the formation by reference — no self capture, so the mutable
        // passes can coexist with the checks)
        let ordered = |f: &crate::battle::Formation| -> bool {
            f.dest.is_some() || f.attack_target.is_some()
        };
        // ---- bookkeeping: lane clocks run down; holds and leaders clear ----
        for fi in 0..forms {
            let gone = form(core, world, fi).removed || form(core, world, fi).members.is_empty();
            if gone {
                let f = form_mut(core, world, fi);
                f.lane_t = 0.0;
                f._holdback = None;
                f._leader = None;
                continue;
            }
            form_mut(core, world, fi)._leader = None;
            if form(core, world, fi).lane_t > 0.0 {
                form_mut(core, world, fi).lane_t =
                    (form(core, world, fi).lane_t - elapsed).max(0.0);
                if form(core, world, fi).lane_t <= 0.0 {
                    // let go: the wings walk home from now
                    form_mut(core, world, fi).lane_t0 = Some(now);
                    form_mut(core, world, fi)._lane_ready = false;
                }
            }
            if !ordered(form(core, world, fi)) {
                form_mut(core, world, fi)._holdback = None;
            }
        }
        // ---- lanes: the slower block parts for a meaningfully faster presser ----
        for pi in 0..forms {
            if form(core, world, pi).removed
                || form(core, world, pi).members.is_empty()
                || !ordered(form(core, world, pi))
            {
                continue;
            }
            let (p_ax, p_ay) = (
                form(core, world, pi).anchor_x,
                form(core, world, pi).anchor_y,
            );
            let v_p = v8_hypot(form(core, world, pi).avx, form(core, world, pi).avy);
            let pd = form(core, world, pi).dest; // (the attack centroid is plan 03)
            let near_goal = match pd {
                Some(g) => {
                    let dx = g.0 - p_ax;
                    let dy = g.1 - p_ay;
                    (dx * dx + dy * dy).sqrt() < form(core, world, pi).bound_radius + 120.0
                }
                None => true,
            };
            if near_goal {
                continue;
            }
            for si in 0..forms {
                if si == pi
                    || form(core, world, si).removed
                    || form(core, world, si).members.is_empty()
                {
                    continue;
                }
                if form(core, world, si).army != form(core, world, pi).army
                    || form(core, world, si).state == MoraleState::Routing
                {
                    continue;
                }
                // a stander: no order in hand, and not going anywhere — it parts
                // for any marcher.  A block held at a yielding point parts for
                // the marcher it is held for.  Otherwise only a block
                // meaningfully slower than the presser parts — cavalry through
                // foot; foot that walks a little quicker follows instead
                let stander = !ordered(form(core, world, si))
                    && v8_hypot(form(core, world, si).avx, form(core, world, si).avy) < 5.0;
                let held = form(core, world, si)
                    ._holdback
                    .is_some_and(|h| h.for_fi == pi);
                let parts = stander || held;
                let s_speed = form(core, world, si).speed;
                let p_speed = form(core, world, pi).speed;
                if !(s_speed * cfg::LANE_PRESS <= p_speed || parts) {
                    continue;
                }
                // a host on the march parts only for a presser that is itself on
                // the move — the ground is wanted either way
                if v_p < 8.0 && !parts {
                    continue;
                }
                let gate =
                    form(core, world, si).bound_radius + form(core, world, pi).bound_radius * 0.6;
                let reach = if parts {
                    gate + cfg::TRAFFIC_LOOK
                } else {
                    gate + v_p * cfg::LANE_LEAD
                };
                // past the block, the lane is let go once the presser's last rank clears it
                let cphi =
                    v8_trig::cos(form(core, world, si).facing - form(core, world, pi).facing).abs();
                let sphi =
                    v8_trig::sin(form(core, world, si).facing - form(core, world, pi).facing).abs();
                let passed = (form(core, world, pi).lattice_ranks as f64
                    * form(core, world, pi).depth
                    + form(core, world, si).lattice_ranks as f64
                        * form(core, world, si).depth
                        * cphi
                    + form(core, world, si).files as f64 * form(core, world, si).spacing * sphi)
                    / 2.0
                    + 12.0;
                Battle::lane_seek(core, world, pi, si, reach, passed, now, held);
            }
        }
        if std::env::var("LANE_DEBUG").is_ok() {
            for fi in 0..forms {
                let f = form(core, world, fi);
                if f.lane_t > 0.0 || f.lane_half > 0.0 {
                    eprintln!(
                        "lane t={:.3} laneT={} half={} axis={} off={} side={} for={} W={} ready={} meanDev={}",
                        now,
                        f.lane_t,
                        f.lane_half,
                        f.lane_axis,
                        f.lane_off,
                        f.lane_side,
                        f.lane_for,
                        f._lane_w,
                        f._lane_ready,
                        f.mean_dev
                    );
                }
            }
        }
        Battle::follow_and_yield(core, world, now);
        Battle::mark_queues(core, world, forms);
    }
}

impl Battle {
    /// the middle of the lanes pass (03b 812-872): where the presser's way
    /// comes nearest the block, whether its body touches, and the lane setup.
    #[allow(clippy::too_many_arguments)] // the JS signature, mirrored
    fn lane_seek(
        core: &mut CoreState,
        world: &mut World,
        pi: usize,
        si: usize,
        reach: f64,
        passed: f64,
        now: f64,
        held: bool,
    ) {
        let (s_ax, s_ay) = (
            form(core, world, si).anchor_x,
            form(core, world, si).anchor_y,
        );
        let mut near_d = f64::INFINITY;
        let mut near_x = 0.0;
        let mut near_y = 0.0;
        let mut dir_x = v8_trig::cos(form(core, world, pi).facing);
        let mut dir_y = v8_trig::sin(form(core, world, pi).facing);
        let p_route = form(core, world, pi)._route.clone();
        let p_route_len = form(core, world, pi)._route_len.clone();
        if let (Some(route), Some(rlen)) = (p_route, p_route_len) {
            // only the part of the route still ahead of the presser: a block it
            // has already passed does not need parting
            let p_path_idx = form(core, world, pi).path_idx;
            let p_route_s = form(core, world, pi)._route_s;
            for k in p_path_idx..route.len().saturating_sub(1) {
                let a = route[k];
                let bq = route[k + 1];
                let ex = bq.0 - a.0;
                let ey = bq.1 - a.1;
                let l2 = ex * ex + ey * ey;
                let l2 = if l2 == 0.0 { 1.0 } else { l2 }; // JS `|| 1`
                let mut t = ((s_ax - a.0) * ex + (s_ay - a.1) * ey) / l2;
                let q_s = rlen[k] + l2.sqrt() * t.clamp(0.0, 1.0);
                if q_s < p_route_s - passed {
                    continue; // behind the presser
                }
                if q_s - p_route_s > reach {
                    continue; // not near enough to matter yet
                }
                t = t.clamp(0.0, 1.0);
                let qx = a.0 + ex * t;
                let qy = a.1 + ey * t;
                let d = ((s_ax - qx) * (s_ax - qx) + (s_ay - qy) * (s_ay - qy)).sqrt();
                if d < near_d {
                    near_d = d;
                    near_x = qx;
                    near_y = qy;
                    dir_x = ex / l2.sqrt();
                    dir_y = ey / l2.sqrt();
                }
            }
        } else {
            let (p_ax, p_ay) = (
                form(core, world, pi).anchor_x,
                form(core, world, pi).anchor_y,
            );
            let dx = s_ax - p_ax;
            let dy = s_ay - p_ay;
            if dx * dir_x + dy * dir_y >= -passed && v8_hypot(dx, dy) <= reach {
                let along = dx * dir_x + dy * dir_y;
                near_d = (dx * -dir_y + dy * dir_x).abs();
                near_x = p_ax + dir_x * along;
                near_y = p_ay + dir_y * along;
            }
        }
        if near_d > form(core, world, si).bound_radius + form(core, world, pi).bound_radius * 0.6 {
            return;
        }
        // the presser's own body, on that line, must run into the block: a line
        // that brushes past a corner, or passes beside it, wants no parting
        let lane_axis = v8_trig::atan2(dir_y, dir_x);
        let ghost = crate::battle::Formation {
            facing: lane_axis,
            files: form(core, world, pi).files,
            spacing: form(core, world, pi).spacing,
            lattice_ranks: form(core, world, pi).lattice_ranks,
            depth: form(core, world, pi).depth,
            ..crate::battle::Formation::ghost()
        };
        if !Battle::blocks_overlap_shape(
            core,
            world,
            &ghost,
            near_x,
            near_y,
            si,
            s_ax,
            s_ay,
            cfg::LANE_TOUCH,
            false,
        ) {
            return;
        }
        let lane_half = form(core, world, pi).bound_radius + cfg::LANE_MARGIN;
        let lfx = v8_trig::cos(lane_axis);
        let lfy = v8_trig::sin(lane_axis);
        let lane_off = (near_x - s_ax) * -lfy + (near_y - s_ay) * lfx;
        let room = match Battle::lane_room(core, world, si, lane_axis, lane_half, lane_off) {
            Some(r) => r,
            None => return,
        };
        // the parting opens from closed; while a presser keeps coming the lane
        // simply stays open, and the places are home again a moment after the
        // last presser is through
        if form(core, world, si).lane_t <= 0.0 {
            form_mut(core, world, si).lane_t0 = Some(now);
            form_mut(core, world, si)._lane_done = None;
        }
        form_mut(core, world, si).lane_t = cfg::LANE_HOLD;
        form_mut(core, world, si).lane_for = form(core, world, pi).id;
        form_mut(core, world, si).lane_half = lane_half;
        form_mut(core, world, si).lane_axis = lane_axis;
        form_mut(core, world, si).lane_off = lane_off;
        form_mut(core, world, si).lane_side = room;
        // a block on the march that parts is not held for anybody; one held at
        // a yielding point keeps its hold
        if !held {
            form_mut(core, world, si)._holdback = None;
        }
        // the wings are home outboard of the lane — or they have had all the
        // time they can be given: a presser may ride through now
        let s_lane_w = form(core, world, si)._lane_w;
        let s_mean_dev = form(core, world, si).mean_dev;
        let s_spacing = form(core, world, si).spacing;
        let s_lane_t0 = form(core, world, si).lane_t0;
        if !form(core, world, si)._lane_ready
            && (s_lane_w >= lane_half - 1.0 && s_mean_dev <= s_spacing * 1.25
                || now - s_lane_t0.unwrap_or(now)
                    >= 1.2 + (lane_half * 2.0) / (form(core, world, si).speed * 0.5).max(12.0))
        {
            form_mut(core, world, si)._lane_ready = true;
        }
    }
}

impl Battle {
    /// the follow/yield pass (03b 875-957): the stream a block is in, who
    /// gives way, and who follows whom.
    fn follow_and_yield(core: &mut CoreState, world: &mut World, now: f64) {
        let forms = core.formations.len();
        // (takes the formation by reference — no self capture, so the mutable
        // passes can coexist with the checks)
        let ordered = |f: &crate::battle::Formation| -> bool {
            f.dest.is_some() || f.attack_target.is_some()
        };
        for fi in 0..forms {
            if form(core, world, fi).removed
                || form(core, world, fi).members.is_empty()
                || !ordered(form(core, world, fi))
            {
                continue;
            }
            if form(core, world, fi).lane_t > 0.0 {
                // letting somebody by.  A block held at a yielding point that
                // parts for the very block it is held for stays held — standing
                // right where it is, ranks open — until that block is through
                let hb = form(core, world, fi)._holdback;
                let lane_for = form(core, world, fi).lane_for;
                match hb {
                    Some(h) if lane_for == form(core, world, h.for_fi).id => {
                        let (ax, ay) = (
                            form(core, world, fi).anchor_x,
                            form(core, world, fi).anchor_y,
                        );
                        form_mut(core, world, fi)._holdback = Some(Holdback {
                            x: ax,
                            y: ay,
                            d: 0.0,
                            for_fi: h.for_fi,
                        });
                    }
                    _ => form_mut(core, world, fi)._holdback = None,
                }
                continue;
            }
            let fx = v8_trig::cos(form(core, world, fi).facing);
            let fy = v8_trig::sin(form(core, world, fi).facing);
            let (f_ax, f_ay) = (
                form(core, world, fi).anchor_x,
                form(core, world, fi).anchor_y,
            );
            let (f_avx, f_avy) = (form(core, world, fi).avx, form(core, world, fi).avy);
            let av_f = v8_hypot(f_avx, f_avy);
            // how f goes on if it goes on: as it does when it marches; straight
            // ahead at half a walk while it stands at a holding point of its own
            let walk = form(core, world, fi).speed * cfg::WALK_ANCHOR * 0.5;
            let (vfx, vfy) = if av_f > 4.0 {
                (f_avx, f_avy)
            } else {
                (fx * walk, fy * walk)
            };
            let ft = form(core, world, fi)._order_t.unwrap_or(-9.0);
            let waived = match form(core, world, fi)._yield_off {
                Some((id, until)) if now < until => id,
                _ => u32::MAX, // JS -1
            };
            let mut lead: Option<usize> = None;
            let mut lead_gap = f64::INFINITY;
            let mut lead_v = 0.0;
            let mut hold: Option<Holdback> = None;
            for oi in 0..forms {
                if oi == fi
                    || form(core, world, oi).removed
                    || form(core, world, oi).members.is_empty()
                    || form(core, world, oi).army != form(core, world, fi).army
                    || !ordered(form(core, world, oi))
                {
                    continue;
                }
                if form(core, world, oi).state == MoraleState::Routing {
                    continue; // fleeing: not in the way
                }
                let (o_ax, o_ay) = (
                    form(core, world, oi).anchor_x,
                    form(core, world, oi).anchor_y,
                );
                let dx = o_ax - f_ax;
                let dy = o_ay - f_ay;
                let reach = cfg::TRAFFIC_LOOK
                    + form(core, world, oi).bound_radius
                    + form(core, world, fi).bound_radius;
                if dx * dx + dy * dy > reach * reach {
                    continue;
                }
                // signed: alike, or meeting head-on
                let cphi =
                    v8_trig::cos(form(core, world, oi).facing - form(core, world, fi).facing);
                let ot = form(core, world, oi)._order_t.unwrap_or(-9.0);
                // who has the way: the earlier order, equal times the lower id
                let gives_way = ft > ot
                    || ((ot - ft).abs() < 1e-6
                        && form(core, world, fi).id > form(core, world, oi).id);
                let o_av = v8_hypot(form(core, world, oi).avx, form(core, world, oi).avy);
                let presses = form(core, world, oi).speed * cfg::LANE_PRESS
                    <= form(core, world, fi).speed
                    || (!ordered(form(core, world, oi)) && o_av < 5.0)
                    || (form(core, world, oi).lane_t > 0.0
                        && form(core, world, oi)
                            ._holdback
                            .is_some_and(|h| h.for_fi == fi));
                // a parting block: a presser of its own rides through once the
                // wings are home; everybody else finds it simply not in the way
                let lane_in = form(core, world, oi).lane_t > 0.0
                    && presses
                    && v8_trig::cos(form(core, world, fi).facing - form(core, world, oi).lane_axis)
                        >= cfg::FOLLOW_ALIGN;
                if form(core, world, oi).lane_t > 0.0 && !lane_in {
                    continue;
                }
                // an alike-headed friend whose anchor is behind f's is no leader
                if cphi >= cfg::FOLLOW_ALIGN && dx * fx + dy * fy < 0.0 {
                    continue;
                }
                // f walks along its facing unless it sidles: then the pair is
                // left to the rule for crossing courses
                let sidling = av_f > 4.0 && (f_avx * fx + f_avy * fy) / av_f < cfg::FOLLOW_ALIGN;
                if (cphi >= cfg::FOLLOW_ALIGN || lane_in) && !sidling {
                    // headed the same way: is o on f's path ahead, and how much
                    // ground has f in hand before its ranks close on o's?
                    let mut free_hit: f64 = -1.0;
                    let mut s_probe = 0.0f64;
                    while s_probe <= cfg::TRAFFIC_LOOK {
                        if Battle::blocks_overlap(
                            core,
                            world,
                            fi,
                            f_ax + fx * s_probe,
                            f_ay + fy * s_probe,
                            oi,
                            o_ax,
                            o_ay,
                            cfg::FOLLOW_GAP,
                            false,
                        ) {
                            free_hit = s_probe;
                            break;
                        }
                        s_probe += 8.0;
                    }
                    if free_hit >= 0.0 {
                        if lane_in && form(core, world, oi)._lane_ready {
                            continue; // parted for this very block: ride through
                        }
                        // the block behind keeps that ground and takes its pace
                        // from the block ahead: into its ranks it does not go
                        if free_hit < lead_gap {
                            lead_gap = free_hit;
                            lead = Some(oi);
                            lead_v =
                                form(core, world, oi).avx * fx + form(core, world, oi).avy * fy;
                        }
                        continue;
                    }
                    if lane_in {
                        continue; // on its line, but not in f's way
                    }
                }
                if form(core, world, oi).lane_t > 0.0 {
                    continue;
                }
                // crossing courses
                if !gives_way {
                    continue; // f has the way
                }
                if form(core, world, oi)._leader == Some(fi) {
                    continue; // o follows f: behind it, goes when f goes
                }
                if form(core, world, oi).id == waived {
                    continue; // stood long enough for this one: not again just yet
                }
                let h = Battle::yield_point(core, world, fi, oi, vfx, vfy);
                if let Some(h) = h {
                    if hold.is_none() || h.d < hold.as_ref().unwrap().d {
                        hold = Some(h);
                    }
                }
            }
            form_mut(core, world, fi)._leader = lead;
            form_mut(core, world, fi)._lead_gap = lead_gap;
            form_mut(core, world, fi)._lead_v = lead_v;
            let yw = form(core, world, fi)._yield_wait;
            if hold.is_some() && yw > cfg::YIELD_MAX {
                // stood long enough: go on anyhow, and do not stop for that
                // friend again at once
                let for_id = form(core, world, hold.unwrap().for_fi).id;
                form_mut(core, world, fi)._yield_off = Some((for_id, now + cfg::YIELD_RENEW));
                form_mut(core, world, fi)._yield_wait = 0.0;
                hold = None;
            }
            form_mut(core, world, fi)._holdback = hold;
        }
    }

    /// the queue flag (03b 958-965) — held up by traffic, or following one that
    /// is, up the stream; a ring of followers each waiting for the next is not
    /// a queue (the walk is bounded by forms.length).
    fn mark_queues(core: &mut CoreState, world: &mut World, forms: usize) {
        for fi in 0..forms {
            let mut q = Some(fi);
            let mut k = 0usize;
            while let Some(qi) = q {
                let f = form(core, world, qi);
                if f._holdback.is_some() || f._goal_wait_pt.is_some() || f._leader.is_none() {
                    break;
                }
                k += 1;
                if k > forms {
                    break;
                }
                q = f._leader;
            }
            let queued = q.is_some_and(|qi| {
                let f = form(core, world, qi);
                f._holdback.is_some() || f._goal_wait_pt.is_some()
            });
            form_mut(core, world, fi)._queue_wait = queued;
        }
    }
}

impl Battle {
    /// 03b_battle.js laneRoom (975-996) — room for block `s` to part along a
    /// lane: half-width laneHalf, direction axis, centre line off px from the
    /// block's anchor along the lane's right-hand normal.  -> Some(0): both
    /// wings have ground; Some(±1): only that wing; None: neither.
    pub fn lane_room(
        core: &CoreState,
        world: &World,
        si: usize,
        axis: f64,
        lane_half: f64,
        off: f64,
    ) -> Option<f64> {
        let s = form(core, world, si);
        let fx = v8_trig::cos(s.facing);
        let fy = v8_trig::sin(s.facing);
        let lfx = v8_trig::cos(axis);
        let lfy = v8_trig::sin(axis);
        let par = (fx * lfx + fy * lfy).abs(); // 1: files run across the lane
        let step = if par >= 0.5 { s.spacing } else { s.depth };
        let n_sl = if par >= 0.5 { s.files } else { s.lattice_ranks } as usize;
        let k1 = fy * lfy + fx * lfx;
        let k2 = fx * -lfy + fy * lfx; // across = along*k1 - back*k2
        let mut n0 = 0usize;
        let mut n1 = 0usize;
        for g in 0..n_sl {
            let a_sl = if par >= 0.5 {
                (g as f64 - (s.files as f64 - 1.0) / 2.0) * s.spacing
            } else {
                0.0
            };
            let b_sl = if par >= 0.5 {
                0.0
            } else {
                (g as f64 - (s.lattice_ranks as f64 - 1.0) / 2.0) * s.depth
            };
            if a_sl * k1 - b_sl * k2 < off {
                n0 += 1;
            } else {
                n1 += 1;
            }
        }
        let hx = (if par >= 0.5 {
            (s.lattice_ranks as f64 - 1.0) * s.depth
        } else {
            (s.files as f64 - 1.0) * s.spacing
        }) / 2.0
            + s.spacing;
        let pad = s.spacing * cfg::BODY_K;
        let mr = cfg::MEMBER_R;
        // the packed rectangle of a wing on `side`: `width` wide from the lane's edge
        let has_ground = |side: f64, width: f64| -> bool {
            let edge = off + if side != 0.0 { lane_half } else { -lane_half };
            let outer = edge + if side != 0.0 { 1.0 } else { -1.0 } * (width + pad);
            for v in [edge, (edge + outer) / 2.0, outer] {
                for u in [-hx, 0.0, hx] {
                    let px = s.anchor_x + -lfy * v + lfx * u;
                    let py = s.anchor_y + lfx * v + lfy * u;
                    if px < mr || py < mr || px > core.field.w - mr || py > core.field.h - mr {
                        return false;
                    }
                    if core.field.clearance_at(px, py) < mr {
                        return false;
                    }
                }
            }
            true
        };
        let w0 = step * n0 as f64;
        let w1 = step * n1 as f64;
        if has_ground(0.0, w0) && has_ground(1.0, w1) {
            return Some(0.0);
        }
        if has_ground(1.0, w1 + w0) {
            return Some(1.0);
        }
        if has_ground(0.0, w0 + w1) {
            return Some(-1.0);
        }
        None
    }

    /// 03b_battle.js yieldPoint (997-1055) — where a block that must give way
    /// to `o` can still go: the last point along its own facing, up to a
    /// look-ahead, on ground o does not cover within YIELD_SWEEP seconds.
    pub fn yield_point(
        core: &CoreState,
        world: &World,
        fi: usize,
        oi: usize,
        vfx: f64,
        vfy: f64,
    ) -> Option<Holdback> {
        let f = form(core, world, fi);
        let o = form(core, world, oi);
        // o as it is: standing still while it stands (held, waiting, jammed)
        let vo = if v8_hypot(o.avx, o.avy) > 4.0 {
            1.0
        } else {
            0.0
        };
        let (vox, voy) = (o.avx * vo, o.avy * vo);
        let (ox, oy) = (o.anchor_x, o.anchor_y);
        let (ax, ay) = (f.anchor_x, f.anchor_y);
        let mut cross = false;
        let mut t = 0.0f64;
        while t <= cfg::YIELD_LOOK && !cross {
            cross = Battle::blocks_overlap_shape(
                core,
                world,
                f,
                ax + vfx * t,
                ay + vfy * t,
                oi,
                ox + vox * t,
                oy + voy * t,
                cfg::YIELD_STANDOFF,
                false,
            );
            t += 0.4;
        }
        if !cross {
            return None;
        }
        // already touching: too late to wait — walk on and clear
        if Battle::blocks_overlap_shape(core, world, f, ax, ay, oi, ox, oy, 4.0, false) {
            return None;
        }
        let fx = v8_trig::cos(f.facing);
        let fy = v8_trig::sin(f.facing);
        let in_sweep = |s: f64| -> bool {
            let px = ax + fx * s;
            let py = ay + fy * s;
            let mut t = 0.0f64;
            while t <= cfg::YIELD_SWEEP + 1e-6 {
                if Battle::blocks_overlap_shape(
                    core,
                    world,
                    f,
                    px,
                    py,
                    oi,
                    ox + vox * t,
                    oy + voy * t,
                    cfg::YIELD_STANDOFF,
                    false,
                ) {
                    return true;
                }
                t += 0.5;
            }
            false
        };
        if in_sweep(0.0) {
            // unless walking on clears: then standing here is the worse move
            let wv = f.speed * cfg::WALK_ANCHOR;
            let mut meets = false;
            let mut t = 0.2f64;
            while t <= cfg::YIELD_LOOK + cfg::YIELD_SWEEP && !meets {
                meets = Battle::blocks_overlap_shape(
                    core,
                    world,
                    f,
                    ax + fx * wv * t,
                    ay + fy * wv * t,
                    oi,
                    ox + vox * t,
                    oy + voy * t,
                    cfg::YIELD_STANDOFF * 0.5,
                    false,
                );
                t += 0.2;
            }
            if !meets {
                return None;
            }
            return Some(Holdback {
                x: ax,
                y: ay,
                d: 0.0,
                for_fi: oi,
            });
        }
        let mut s = 8.0f64;
        while s < cfg::TRAFFIC_LOOK {
            if in_sweep(s) {
                break;
            }
            s += 8.0;
        }
        if s >= cfg::TRAFFIC_LOOK {
            return None; // a look-ahead of clear ground: nothing to wait for
        }
        Some(Holdback {
            x: ax + fx * (s - 8.0),
            y: ay + fy * (s - 8.0),
            d: s - 8.0,
            for_fi: oi,
        })
    }
}

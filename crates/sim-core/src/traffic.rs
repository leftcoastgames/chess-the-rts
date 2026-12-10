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

use crate::battle::{Battle, Holdback, MoraleState};
use crate::math::v8_hypot;
use crate::v8_trig;
use sim_data::config::cfg;

impl Battle {
    /// 03b_battle.js updateTraffic (757-966) — runs every 5th tick from the
    /// pipeline (the caller gates on tick % 5).  Three passes: bookkeeping,
    /// lanes, then follow/yield; the queue flag is read off afterwards.
    pub fn update_traffic(&mut self) {
        let elapsed = (self.time - self._traffic_t.unwrap_or(self.time)).max(0.0);
        self._traffic_t = Some(self.time);
        let now = self.time;
        let forms = self.formations.len();
        // (takes the formation by reference — no self capture, so the mutable
        // passes can coexist with the checks)
        let ordered = |f: &crate::battle::Formation| -> bool {
            f.dest.is_some() || f.attack_target.is_some()
        };
        // ---- bookkeeping: lane clocks run down; holds and leaders clear ----
        for fi in 0..forms {
            let gone = self.formations[fi].removed || self.formations[fi].members.is_empty();
            if gone {
                let f = &mut self.formations[fi];
                f.lane_t = 0.0;
                f._holdback = None;
                f._leader = None;
                continue;
            }
            self.formations[fi]._leader = None;
            if self.formations[fi].lane_t > 0.0 {
                self.formations[fi].lane_t = (self.formations[fi].lane_t - elapsed).max(0.0);
                if self.formations[fi].lane_t <= 0.0 {
                    // let go: the wings walk home from now
                    self.formations[fi].lane_t0 = Some(now);
                    self.formations[fi]._lane_ready = false;
                }
            }
            if !ordered(&self.formations[fi]) {
                self.formations[fi]._holdback = None;
            }
        }
        // ---- lanes: the slower block parts for a meaningfully faster presser ----
        for pi in 0..forms {
            if self.formations[pi].removed
                || self.formations[pi].members.is_empty()
                || !ordered(&self.formations[pi])
            {
                continue;
            }
            let (p_ax, p_ay) = (self.formations[pi].anchor_x, self.formations[pi].anchor_y);
            let v_p = v8_hypot(self.formations[pi].avx, self.formations[pi].avy);
            let pd = self.formations[pi].dest; // (the attack centroid is plan 03)
            let near_goal = match pd {
                Some(g) => {
                    let dx = g.0 - p_ax;
                    let dy = g.1 - p_ay;
                    (dx * dx + dy * dy).sqrt() < self.formations[pi].bound_radius + 120.0
                }
                None => true,
            };
            if near_goal {
                continue;
            }
            for si in 0..forms {
                if si == pi || self.formations[si].removed || self.formations[si].members.is_empty()
                {
                    continue;
                }
                if self.formations[si].army != self.formations[pi].army
                    || self.formations[si].state == MoraleState::Routing
                {
                    continue;
                }
                // a stander: no order in hand, and not going anywhere — it parts
                // for any marcher.  A block held at a yielding point parts for
                // the marcher it is held for.  Otherwise only a block
                // meaningfully slower than the presser parts — cavalry through
                // foot; foot that walks a little quicker follows instead
                let stander = !ordered(&self.formations[si])
                    && v8_hypot(self.formations[si].avx, self.formations[si].avy) < 5.0;
                let held = self.formations[si]
                    ._holdback
                    .is_some_and(|h| h.for_fi == pi);
                let parts = stander || held;
                let s_speed = self.formations[si].speed;
                let p_speed = self.formations[pi].speed;
                if !(s_speed * cfg::LANE_PRESS <= p_speed || parts) {
                    continue;
                }
                // a host on the march parts only for a presser that is itself on
                // the move — the ground is wanted either way
                if v_p < 8.0 && !parts {
                    continue;
                }
                let gate =
                    self.formations[si].bound_radius + self.formations[pi].bound_radius * 0.6;
                let reach = if parts {
                    gate + cfg::TRAFFIC_LOOK
                } else {
                    gate + v_p * cfg::LANE_LEAD
                };
                // past the block, the lane is let go once the presser's last rank clears it
                let cphi =
                    v8_trig::cos(self.formations[si].facing - self.formations[pi].facing).abs();
                let sphi =
                    v8_trig::sin(self.formations[si].facing - self.formations[pi].facing).abs();
                let passed = (self.formations[pi].lattice_ranks as f64 * self.formations[pi].depth
                    + self.formations[si].lattice_ranks as f64 * self.formations[si].depth * cphi
                    + self.formations[si].files as f64 * self.formations[si].spacing * sphi)
                    / 2.0
                    + 12.0;
                self.lane_seek(pi, si, reach, passed, now, held);
            }
        }
        if std::env::var("LANE_DEBUG").is_ok() {
            for fi in 0..forms {
                let f = &self.formations[fi];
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
        self.follow_and_yield(now);
        self.mark_queues(forms);
    }
}

impl Battle {
    /// the middle of the lanes pass (03b 812-872): where the presser's way
    /// comes nearest the block, whether its body touches, and the lane setup.
    fn lane_seek(&mut self, pi: usize, si: usize, reach: f64, passed: f64, now: f64, held: bool) {
        let (s_ax, s_ay) = (self.formations[si].anchor_x, self.formations[si].anchor_y);
        let mut near_d = f64::INFINITY;
        let mut near_x = 0.0;
        let mut near_y = 0.0;
        let mut dir_x = v8_trig::cos(self.formations[pi].facing);
        let mut dir_y = v8_trig::sin(self.formations[pi].facing);
        let p_route = self.formations[pi]._route.clone();
        let p_route_len = self.formations[pi]._route_len.clone();
        if let (Some(route), Some(rlen)) = (p_route, p_route_len) {
            // only the part of the route still ahead of the presser: a block it
            // has already passed does not need parting
            let p_path_idx = self.formations[pi].path_idx;
            let p_route_s = self.formations[pi]._route_s;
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
            let (p_ax, p_ay) = (self.formations[pi].anchor_x, self.formations[pi].anchor_y);
            let dx = s_ax - p_ax;
            let dy = s_ay - p_ay;
            if dx * dir_x + dy * dir_y >= -passed && v8_hypot(dx, dy) <= reach {
                let along = dx * dir_x + dy * dir_y;
                near_d = (dx * -dir_y + dy * dir_x).abs();
                near_x = p_ax + dir_x * along;
                near_y = p_ay + dir_y * along;
            }
        }
        if near_d > self.formations[si].bound_radius + self.formations[pi].bound_radius * 0.6 {
            return;
        }
        // the presser's own body, on that line, must run into the block: a line
        // that brushes past a corner, or passes beside it, wants no parting
        let lane_axis = v8_trig::atan2(dir_y, dir_x);
        let ghost = crate::battle::Formation {
            facing: lane_axis,
            files: self.formations[pi].files,
            spacing: self.formations[pi].spacing,
            lattice_ranks: self.formations[pi].lattice_ranks,
            depth: self.formations[pi].depth,
            ..crate::battle::Formation::ghost()
        };
        if !self.blocks_overlap_shape(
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
        let lane_half = self.formations[pi].bound_radius + cfg::LANE_MARGIN;
        let lfx = v8_trig::cos(lane_axis);
        let lfy = v8_trig::sin(lane_axis);
        let lane_off = (near_x - s_ax) * -lfy + (near_y - s_ay) * lfx;
        let room = match self.lane_room(si, lane_axis, lane_half, lane_off) {
            Some(r) => r,
            None => return,
        };
        // the parting opens from closed; while a presser keeps coming the lane
        // simply stays open, and the places are home again a moment after the
        // last presser is through
        if self.formations[si].lane_t <= 0.0 {
            self.formations[si].lane_t0 = Some(now);
            self.formations[si]._lane_done = None;
        }
        self.formations[si].lane_t = cfg::LANE_HOLD;
        self.formations[si].lane_for = self.formations[pi].id;
        self.formations[si].lane_half = lane_half;
        self.formations[si].lane_axis = lane_axis;
        self.formations[si].lane_off = lane_off;
        self.formations[si].lane_side = room;
        // a block on the march that parts is not held for anybody; one held at
        // a yielding point keeps its hold
        if !held {
            self.formations[si]._holdback = None;
        }
        // the wings are home outboard of the lane — or they have had all the
        // time they can be given: a presser may ride through now
        let s_lane_w = self.formations[si]._lane_w;
        let s_mean_dev = self.formations[si].mean_dev;
        let s_spacing = self.formations[si].spacing;
        let s_lane_t0 = self.formations[si].lane_t0;
        if !self.formations[si]._lane_ready
            && (s_lane_w >= lane_half - 1.0 && s_mean_dev <= s_spacing * 1.25
                || now - s_lane_t0.unwrap_or(now)
                    >= 1.2 + (lane_half * 2.0) / (self.formations[si].speed * 0.5).max(12.0))
        {
            self.formations[si]._lane_ready = true;
        }
    }
}

impl Battle {
    /// the follow/yield pass (03b 875-957): the stream a block is in, who
    /// gives way, and who follows whom.
    fn follow_and_yield(&mut self, now: f64) {
        let forms = self.formations.len();
        // (takes the formation by reference — no self capture, so the mutable
        // passes can coexist with the checks)
        let ordered = |f: &crate::battle::Formation| -> bool {
            f.dest.is_some() || f.attack_target.is_some()
        };
        for fi in 0..forms {
            if self.formations[fi].removed
                || self.formations[fi].members.is_empty()
                || !ordered(&self.formations[fi])
            {
                continue;
            }
            if self.formations[fi].lane_t > 0.0 {
                // letting somebody by.  A block held at a yielding point that
                // parts for the very block it is held for stays held — standing
                // right where it is, ranks open — until that block is through
                let hb = self.formations[fi]._holdback;
                let lane_for = self.formations[fi].lane_for;
                match hb {
                    Some(h) if lane_for == self.formations[h.for_fi].id => {
                        let (ax, ay) = (self.formations[fi].anchor_x, self.formations[fi].anchor_y);
                        self.formations[fi]._holdback = Some(Holdback {
                            x: ax,
                            y: ay,
                            d: 0.0,
                            for_fi: h.for_fi,
                        });
                    }
                    _ => self.formations[fi]._holdback = None,
                }
                continue;
            }
            let fx = v8_trig::cos(self.formations[fi].facing);
            let fy = v8_trig::sin(self.formations[fi].facing);
            let (f_ax, f_ay) = (self.formations[fi].anchor_x, self.formations[fi].anchor_y);
            let (f_avx, f_avy) = (self.formations[fi].avx, self.formations[fi].avy);
            let av_f = v8_hypot(f_avx, f_avy);
            // how f goes on if it goes on: as it does when it marches; straight
            // ahead at half a walk while it stands at a holding point of its own
            let walk = self.formations[fi].speed * cfg::WALK_ANCHOR * 0.5;
            let (vfx, vfy) = if av_f > 4.0 {
                (f_avx, f_avy)
            } else {
                (fx * walk, fy * walk)
            };
            let ft = self.formations[fi]._order_t.unwrap_or(-9.0);
            let waived = match self.formations[fi]._yield_off {
                Some((id, until)) if now < until => id,
                _ => u32::MAX, // JS -1
            };
            let mut lead: Option<usize> = None;
            let mut lead_gap = f64::INFINITY;
            let mut lead_v = 0.0;
            let mut hold: Option<Holdback> = None;
            for oi in 0..forms {
                if oi == fi
                    || self.formations[oi].removed
                    || self.formations[oi].members.is_empty()
                    || self.formations[oi].army != self.formations[fi].army
                    || !ordered(&self.formations[oi])
                {
                    continue;
                }
                if self.formations[oi].state == MoraleState::Routing {
                    continue; // fleeing: not in the way
                }
                let (o_ax, o_ay) = (self.formations[oi].anchor_x, self.formations[oi].anchor_y);
                let dx = o_ax - f_ax;
                let dy = o_ay - f_ay;
                let reach = cfg::TRAFFIC_LOOK
                    + self.formations[oi].bound_radius
                    + self.formations[fi].bound_radius;
                if dx * dx + dy * dy > reach * reach {
                    continue;
                }
                // signed: alike, or meeting head-on
                let cphi = v8_trig::cos(self.formations[oi].facing - self.formations[fi].facing);
                let ot = self.formations[oi]._order_t.unwrap_or(-9.0);
                // who has the way: the earlier order, equal times the lower id
                let gives_way = ft > ot
                    || ((ot - ft).abs() < 1e-6 && self.formations[fi].id > self.formations[oi].id);
                let o_av = v8_hypot(self.formations[oi].avx, self.formations[oi].avy);
                let presses = self.formations[oi].speed * cfg::LANE_PRESS
                    <= self.formations[fi].speed
                    || (!ordered(&self.formations[oi]) && o_av < 5.0)
                    || (self.formations[oi].lane_t > 0.0
                        && self.formations[oi]
                            ._holdback
                            .is_some_and(|h| h.for_fi == fi));
                // a parting block: a presser of its own rides through once the
                // wings are home; everybody else finds it simply not in the way
                let lane_in = self.formations[oi].lane_t > 0.0
                    && presses
                    && v8_trig::cos(self.formations[fi].facing - self.formations[oi].lane_axis)
                        >= cfg::FOLLOW_ALIGN;
                if self.formations[oi].lane_t > 0.0 && !lane_in {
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
                        if self.blocks_overlap(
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
                        if lane_in && self.formations[oi]._lane_ready {
                            continue; // parted for this very block: ride through
                        }
                        // the block behind keeps that ground and takes its pace
                        // from the block ahead: into its ranks it does not go
                        if free_hit < lead_gap {
                            lead_gap = free_hit;
                            lead = Some(oi);
                            lead_v = self.formations[oi].avx * fx + self.formations[oi].avy * fy;
                        }
                        continue;
                    }
                    if lane_in {
                        continue; // on its line, but not in f's way
                    }
                }
                if self.formations[oi].lane_t > 0.0 {
                    continue;
                }
                // crossing courses
                if !gives_way {
                    continue; // f has the way
                }
                if self.formations[oi]._leader == Some(fi) {
                    continue; // o follows f: behind it, goes when f goes
                }
                if self.formations[oi].id == waived {
                    continue; // stood long enough for this one: not again just yet
                }
                let h = self.yield_point(fi, oi, vfx, vfy);
                if let Some(h) = h {
                    if hold.is_none() || h.d < hold.as_ref().unwrap().d {
                        hold = Some(h);
                    }
                }
            }
            self.formations[fi]._leader = lead;
            self.formations[fi]._lead_gap = lead_gap;
            self.formations[fi]._lead_v = lead_v;
            let yw = self.formations[fi]._yield_wait;
            if hold.is_some() && yw > cfg::YIELD_MAX {
                // stood long enough: go on anyhow, and do not stop for that
                // friend again at once
                let for_id = self.formations[hold.unwrap().for_fi].id;
                self.formations[fi]._yield_off = Some((for_id, now + cfg::YIELD_RENEW));
                self.formations[fi]._yield_wait = 0.0;
                hold = None;
            }
            self.formations[fi]._holdback = hold;
        }
    }

    /// the queue flag (03b 958-965) — held up by traffic, or following one that
    /// is, up the stream; a ring of followers each waiting for the next is not
    /// a queue (the walk is bounded by forms.length).
    fn mark_queues(&mut self, forms: usize) {
        for fi in 0..forms {
            let mut q = Some(fi);
            let mut k = 0usize;
            while let Some(qi) = q {
                let f = &self.formations[qi];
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
                let f = &self.formations[qi];
                f._holdback.is_some() || f._goal_wait_pt.is_some()
            });
            self.formations[fi]._queue_wait = queued;
        }
    }
}

impl Battle {
    /// 03b_battle.js laneRoom (975-996) — room for block `s` to part along a
    /// lane: half-width laneHalf, direction axis, centre line off px from the
    /// block's anchor along the lane's right-hand normal.  -> Some(0): both
    /// wings have ground; Some(±1): only that wing; None: neither.
    pub fn lane_room(&self, si: usize, axis: f64, lane_half: f64, off: f64) -> Option<f64> {
        let s = &self.formations[si];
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
                    if px < mr || py < mr || px > self.field.w - mr || py > self.field.h - mr {
                        return false;
                    }
                    if self.field.clearance_at(px, py) < mr {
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
    pub fn yield_point(&self, fi: usize, oi: usize, vfx: f64, vfy: f64) -> Option<Holdback> {
        let f = &self.formations[fi];
        let o = &self.formations[oi];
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
            cross = self.blocks_overlap_shape(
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
        if self.blocks_overlap_shape(f, ax, ay, oi, ox, oy, 4.0, false) {
            return None;
        }
        let fx = v8_trig::cos(f.facing);
        let fy = v8_trig::sin(f.facing);
        let in_sweep = |s: f64| -> bool {
            let px = ax + fx * s;
            let py = ay + fy * s;
            let mut t = 0.0f64;
            while t <= cfg::YIELD_SWEEP + 1e-6 {
                if self.blocks_overlap_shape(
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
                meets = self.blocks_overlap_shape(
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

//! lattice.rs
//! Produces: the lattice methods on the faithful core — recomputeStats,
//! computeSlots (static path: the lane and glide branches arrive with plans
//! 01e/01f), assignSlotsNearest, adoptMembers and the order entry (orderMove
//! with its ground checks) — 03_sim.js ports, f32 storage mirrored.
//! Consumes: battle.rs, field.rs, sim-data.

#![allow(clippy::needless_range_loop)]

use crate::battle::{Battle, Slot};
use crate::v8_trig;
use sim_data::config::cfg;
use sim_data::tables;

/// autoFiles — the default frontage for a strength (01_util.js port).
fn auto_files(n: u32) -> u32 {
    let n = n.max(1);
    ((f64::from(n) * 2.2).sqrt().round() as i32).clamp(1, n as i32) as u32
}

impl Battle {
    /// 03_sim.js adoptMembers.
    pub fn adopt_members(&mut self, fi: usize, list: &[usize]) {
        {
            let f = &mut self.formations[fi];
            f.members = list.to_vec();
            f.slot_count = list.len();
            f.slots.clear();
            if !f.files_ordered {
                f.files = 0;
            }
        }
        self.recompute_stats(fi);
        self.assign_slots_nearest(fi);
        {
            let f = &mut self.formations[fi];
            f.initial_count = f.initial_count.max(list.len() as u32);
            let msum: f64 = list
                .iter()
                .map(|&mi| tables::unit(self.members[mi].type_key).morale_base)
                .sum();
            f.morale_base = msum / list.len() as f64;
            f.morale = f.morale.clamp(1.0, f.morale_base);
        }
        self.compute_slots(fi);
    }

    /// 03_sim.js recomputeStats — dominant type, block stats, frontage rules.
    pub fn recompute_stats(&mut self, fi: usize) {
        let n = self.formations[fi].members.len();
        if n == 0 {
            return;
        }
        // dominant type by count (first-encounter wins ties, like the JS scan)
        let mut counts: Vec<(&'static str, u32)> = Vec::new();
        for &mi in &self.formations[fi].members {
            let k = self.members[mi].type_key;
            match counts.iter_mut().find(|(kk, _)| *kk == k) {
                Some((_, c)) => *c += 1,
                None => counts.push((k, 1)),
            }
        }
        let mut best = counts[0].0;
        let mut bc: i64 = -1;
        for (k, c) in &counts {
            if (*c as i64) > bc {
                bc = *c as i64;
                best = k;
            }
        }
        let dt = tables::unit(best);
        let mut speed = 999.0f64;
        let mut mb = 0.0f64;
        for &mi in &self.formations[fi].members {
            let t = tables::unit(self.members[mi].type_key);
            speed = speed.min(t.speed);
            mb += t.morale_base;
        }
        if speed == 999.0 {
            speed = 29.0;
        }
        let f = &mut self.formations[fi];
        f.dominant = best;
        f.spacing = dt.spacing;
        f.depth = dt.spacing * 1.5;
        f.speed = speed;
        f.morale_base = mb / n as f64;
        // Frontage is persistent: set once from the muster strength (auto) or
        // by an explicit placement — casualties and move orders never touch it
        let held = if f.slot_count != 0 { f.slot_count } else { n };
        if !f.files_ordered {
            f.files = auto_files(held as u32);
        }
        f.files = f.files.clamp(1, held.max(1) as u32);
        let sc = held.max(1);
        f.lattice_ranks = (((sc as f64) / f.files as f64).ceil() as u32).max(1);
        f.bound_radius = (f.files as f64 * f.spacing).max(f.lattice_ranks as f64 * f.depth) / 2.0;
        f.half_depth = (f.lattice_ranks as f64 * f.depth) / 2.0;
        // the man on the outer file must walk, not sprint, to keep up
        f.turn_rate =
            (cfg::TURN_K * f.speed / f.bound_radius.max(40.0)).clamp(cfg::TURN_MIN, cfg::TURN_MAX);
        let br = f.spacing * cfg::BODY_K;
        for &mi in &f.members {
            self.members[mi].r = br;
        }
        if !f.column {
            f.files_line = f.files;
        }
        f.initial_count = f.initial_count.max(n as u32);
    }
}
// __SLOTS__
impl Battle {
    /// 03_sim.js computeSlots — the static path: lane machinery (01e) and the
    /// glide (01f) are skipped by their invariants (lane_half = 0, _m_t = 1).
    /// The clearance-slide path is live — the course builders call this against
    /// the stale pre-paint clearance, exactly like the prototype.
    pub fn compute_slots(&mut self, fi: usize) {
        let n = self.formations[fi].slot_count;
        if n == 0 {
            self.formations[fi].slots.clear();
            return;
        }
        let (files, ranks) = (self.formations[fi].files, self.formations[fi].lattice_ranks);
        let (sp, dep) = (self.formations[fi].spacing, self.formations[fi].depth);
        let (fx, fy) = {
            let f = &self.formations[fi];
            (v8_trig::cos(f.facing), v8_trig::sin(f.facing))
        };
        let (rx, ry) = (-fy, fx);
        let (ax, ay) = {
            let f = &self.formations[fi];
            (f.anchor_x + rx * f.lat_shift, f.anchor_y + ry * f.lat_shift)
        };
        let comp = if self.formations[fi].compress_t > 0.0 {
            0.88
        } else {
            1.0
        };
        let mr = cfg::MEMBER_R;
        let now_t = self.time;
        let fu = files as usize;
        {
            let f = &mut self.formations[fi];
            if f.slots.len() < n {
                f.slots.resize(
                    n,
                    Slot {
                        x: 0.0,
                        y: 0.0,
                        px: 0.0,
                        py: 0.0,
                        pt: -1.0,
                        vx: 0.0,
                        vy: 0.0,
                    },
                );
            }
            f.slots.truncate(n);
        }
        for i in 0..n {
            let col = (i % fu) as f64;
            let row = (i / fu) as f64;
            let mut along = (col - (files as f64 - 1.0) / 2.0) * sp;
            let mut back = (row - (ranks as f64 - 1.0) / 2.0) * dep;
            // a lattice being glided into (plan 01f): the _m_t < 1 branch
            along *= comp;
            back *= comp;
            let mut sx = ax + rx * along - fx * back;
            let mut sy = ay + ry * along - fy * back;
            if self.field.clearance_at(sx, sy) < mr {
                if self.field.clearance_at(ax, ay) < mr {
                    // the anchor itself is wedged in: fall back to nearest clear ground
                    let p = self.field.nearest_clear_point(sx, sy, mr);
                    sx = p.0;
                    sy = p.1;
                } else {
                    // slide the slot back along its ray from the anchor until the
                    // ground has room — continuous, so slots glide along a wall
                    let l_raw = ((sx - ax) * (sx - ax) + (sy - ay) * (sy - ay)).sqrt();
                    let l = if l_raw == 0.0 { 1.0 } else { l_raw };
                    let steps = ((l / 4.0).ceil() as usize).clamp(4, 64);
                    let mut gx = ax;
                    let mut gy = ay;
                    for s in 1..=steps {
                        let t = s as f64 / steps as f64;
                        let px = ax + (sx - ax) * t;
                        let py = ay + (sy - ay) * t;
                        if self.field.clearance_at(px, py) < mr {
                            break;
                        }
                        gx = px;
                        gy = py;
                    }
                    sx = gx;
                    sy = gy;
                }
            }
            let f = &mut self.formations[fi];
            let s = &mut f.slots[i];
            // the place's own motion since the last tick (fed forward to its man)
            if s.pt >= 0.0 && now_t > s.pt {
                let ddt = now_t - s.pt;
                let mx = sx - s.px;
                let my = sy - s.py;
                if mx * mx + my * my <= cfg::SLOT_JUMP * cfg::SLOT_JUMP {
                    s.vx = mx / ddt;
                    s.vy = my / ddt;
                } else {
                    // a place that jumped has no motion of its own this tick
                    s.vx = 0.0;
                    s.vy = 0.0;
                }
            }
            s.px = sx;
            s.py = sy;
            s.pt = now_t;
            s.x = sx;
            s.y = sy;
        }
    }
}
// __ASSIGN__
impl Battle {
    /// 03_sim.js assignSlotsNearest — each man takes the free lattice position
    /// nearest where he stands.  The slot coords are Float32Array in the JS —
    /// mirrored here, the rounding matters.
    pub fn assign_slots_nearest(&mut self, fi: usize) {
        let n = self.formations[fi].slot_count;
        self.formations[fi].free_slots.clear();
        if n == 0 || self.formations[fi].members.is_empty() {
            return;
        }
        let (files, ranks, sp, dep) = {
            let f = &self.formations[fi];
            (f.files, f.lattice_ranks, f.spacing, f.depth)
        };
        let (fx, fy) = {
            let f = &self.formations[fi];
            (v8_trig::cos(f.facing), v8_trig::sin(f.facing))
        };
        let (rx, ry) = (-fy, fx);
        let (ax, ay) = {
            let f = &self.formations[fi];
            (f.anchor_x, f.anchor_y)
        };
        let mut xs = vec![0f32; n];
        let mut ys = vec![0f32; n];
        for i in 0..n {
            let col = (i % files as usize) as f64;
            let row = (i / files as usize) as f64;
            xs[i] = (ax + rx * (col - (files as f64 - 1.0) / 2.0) * sp
                - fx * (row - (ranks as f64 - 1.0) / 2.0) * dep) as f32;
            ys[i] = (ay + ry * (col - (files as f64 - 1.0) / 2.0) * sp
                - fy * (row - (ranks as f64 - 1.0) / 2.0) * dep) as f32;
        }
        let mut taken = vec![false; n];
        // members.slice().sort((a, b) => (a.slot - b.slot) || (a.id - b.id))
        let order: Vec<usize> = {
            let mut o = self.formations[fi].members.clone();
            o.sort_by(|&a, &b| {
                let (sa, sb) = (self.members[a].slot, self.members[b].slot);
                sa.cmp(&sb)
                    .then_with(|| self.members[a].id.cmp(&self.members[b].id))
            });
            o
        };
        let half = files as usize + 6;
        let small = n <= 240;
        for (k, &m_idx) in order.iter().enumerate() {
            let (mx, my) = (self.members[m_idx].x, self.members[m_idx].y);
            let mut best: i32 = -1;
            let mut bd = f64::INFINITY;
            let scan = |lo: usize,
                        hi: usize,
                        taken: &[bool],
                        xs: &[f32],
                        ys: &[f32],
                        mx: f64,
                        my: f64,
                        best: &mut i32,
                        bd: &mut f64| {
                for i in lo..=hi {
                    if taken[i] {
                        continue;
                    }
                    let dx = mx - xs[i] as f64;
                    let dy = my - ys[i] as f64;
                    let d = dx * dx + dy * dy;
                    if d < *bd {
                        *bd = d;
                        *best = i as i32;
                    }
                }
            };
            if small {
                scan(0, n - 1, &taken, &xs, &ys, mx, my, &mut best, &mut bd);
            } else {
                // big blocks: search a window around the man's proportional place first
                let c = ((k as f64 * n as f64 / order.len() as f64).round() as i64)
                    .clamp(0, n as i64 - 1) as usize;
                let lo = c.saturating_sub(half);
                let hi = (c + half).min(n - 1);
                scan(lo, hi, &taken, &xs, &ys, mx, my, &mut best, &mut bd);
                if best < 0 {
                    scan(0, n - 1, &taken, &xs, &ys, mx, my, &mut best, &mut bd);
                }
            }
            if best >= 0 {
                self.members[m_idx].slot = best;
                taken[best as usize] = true;
            } else {
                self.members[m_idx].slot = 0;
            }
        }
        for (i, t) in taken.iter().enumerate() {
            if !t {
                self.formations[fi].free_slots.push(i as i32);
            }
        }
    }
}
// __FITS__
impl Battle {
    /// 03_sim.js latticeFitsAt — every slot needs free ground and border room.
    pub fn lattice_fits_at(&self, fi: usize, x: f64, y: f64, facing: f64) -> bool {
        let (files, ranks, sp, dep, slot_count) = {
            let f = &self.formations[fi];
            (f.files, f.lattice_ranks, f.spacing, f.depth, f.slot_count)
        };
        let (fx, fy) = (v8_trig::cos(facing), v8_trig::sin(facing));
        let (rx, ry) = (-fy, fx);
        let (w, h, margin) = (self.field.w, self.field.h, cfg::MEMBER_R);
        for i in 0..slot_count {
            let along = ((i % files as usize) as f64 - (files as f64 - 1.0) / 2.0) * sp;
            let back = ((i / files as usize) as f64 - (ranks as f64 - 1.0) / 2.0) * dep;
            let sx = x + rx * along - fx * back;
            let sy = y + ry * along - fy * back;
            if sx < margin || sy < margin || sx > w - margin || sy > h - margin {
                return false; // over the border
            }
            if !self.field.passable(sx, sy) {
                return false;
            }
        }
        true
    }

    /// 03_sim.js fitLattice — nearest spot (16 px steps, up to 256 px away)
    /// where the whole lattice fits.
    pub fn fit_lattice(&self, fi: usize, x: f64, y: f64, facing: f64) -> Option<(f64, f64)> {
        const STEP: f64 = 16.0;
        const RINGS: i64 = 16;
        let (w, h) = (self.field.w, self.field.h);
        for k in 0..=RINGS {
            for i in -k..=k {
                for j in -k..=k {
                    if i.abs().max(j.abs()) != k {
                        continue;
                    }
                    let px = x + i as f64 * STEP;
                    let py = y + j as f64 * STEP;
                    if px < 8.0 || py < 8.0 || px > w - 8.0 || py > h - 8.0 {
                        continue;
                    }
                    if self.lattice_fits_at(fi, px, py, facing) {
                        return Some((px, py));
                    }
                }
            }
        }
        None
    }

    /// 03_sim.js orderMove — the only way input steers a block.  The whole
    /// block stays on the field; ground for the ranks is taken at the nearest
    /// spot where the block can stand as it will face on arrival.
    pub fn order_move(&mut self, fi: usize, x: f64, y: f64) {
        let (ax, ay, bound_radius, files, spacing, lattice_ranks, depth, facing) = {
            let f = &self.formations[fi];
            (
                f.anchor_x,
                f.anchor_y,
                f.bound_radius,
                f.files,
                f.spacing,
                f.lattice_ranks,
                f.depth,
                f.facing,
            )
        };
        let mut dx = x;
        let mut dy = y;
        {
            let march = ((ax - x) * (ax - x) + (ay - y) * (ay - y)).sqrt()
                > cfg::SIDE_MIN.max(bound_radius * cfg::SIDE_RANGE);
            let fa = if march {
                v8_trig::atan2(y - ay, x - ax)
            } else {
                facing
            };
            let hw = files as f64 * spacing / 2.0;
            let hd = lattice_ranks as f64 * depth / 2.0;
            let c = v8_trig::cos(fa).abs();
            let s = v8_trig::sin(fa).abs();
            let mx = (c * hd + s * hw + 8.0).min(self.field.w / 2.0);
            let my = (s * hd + c * hw + 8.0).min(self.field.h / 2.0);
            dx = dx.clamp(mx, self.field.w - mx);
            dy = dy.clamp(my, self.field.h - my);
            // ground for the ranks: an order onto water, rock or a shore is
            // taken at the nearest spot where the whole block can stand
            if !self.field.passable(dx, dy)
                && let Some(p) = self.field.nearest_open_tile(dx, dy, None, None)
            {
                dx = p.0;
                dy = p.1;
            }
            if !self.lattice_fits_at(fi, dx, dy, fa)
                && let Some(p) = self.fit_lattice(fi, dx, dy, fa)
            {
                dx = p.0;
                dy = p.1;
            }
        }
        let f = &mut self.formations[fi];
        f.dest = Some((dx, dy));
        f.attack_target = None;
        f.dest_facing = None;
        f.dest_facing_hold = false;
        f.path = None;
        f._path_key = None;
        f._prev_goal = None;
        f._order_t = Some(self.time);
        f._goal_wait_pt = None;
        f._goal_wait_t = 0.0;
    }
}

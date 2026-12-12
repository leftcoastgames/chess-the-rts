//! lattice.rs
//! Produces: the lattice methods on the faithful core — recomputeStats,
//! computeSlots (static path: the lane and glide branches arrive with plans 01e/01f), assignSlotsNearest, adoptMembers and the order entry (orderMove with its ground checks) — 03_sim.js ports, f32 storage mirrored. Consumes: battle.rs, field.rs, sim-data.

#![allow(clippy::needless_range_loop)]

use crate::battle::{Battle, CoreState, Slot, form, form_mut, mem, mem_mut, norm_a};
use crate::v8_trig;
use bevy_ecs::world::World;
use sim_data::config::cfg;
use sim_data::tables;
use std::cmp::Ordering;

/// autoFiles — the default frontage for a strength (01_util.js port).
fn auto_files(n: u32) -> u32 {
    let n = n.max(1);
    ((f64::from(n) * 2.2).sqrt().round() as i32).clamp(1, n as i32) as u32
}

impl Battle {
    /// 03_sim.js adoptMembers.
    pub fn adopt_members(core: &mut CoreState, world: &mut World, fi: usize, list: &[usize]) {
        // JS `for (const m of list) m.f = this;` — a no-op at the muster (the caller set these), the re-parenting line for the 02e merge/split
        for &mi in list {
            mem_mut(core, world, mi).formation = fi;
        }
        {
            let f = form_mut(core, world, fi);
            f.members = list.to_vec();
            f.slot_count = list.len();
            f.slots.clear();
            if !f.files_ordered {
                f.files = 0;
            }
        }
        Battle::recompute_stats(core, world, fi);
        Battle::assign_slots_nearest(core, world, fi);
        {
            // phase 1: the member reads (no formation borrow held — both live in `world` now)
            let msum: f64 = list
                .iter()
                .map(|&mi| tables::unit(mem(core, world, mi).type_key).morale_base)
                .sum();
            // phase 2: the formation writes
            let f = form_mut(core, world, fi);
            f.initial_count = f.initial_count.max(list.len() as u32);
            f.morale_base = msum / list.len() as f64;
            f.morale = f.morale.clamp(1.0, f.morale_base);
        }
        Battle::compute_slots(core, world, fi);
    }

    /// 03_sim.js recomputeStats — dominant type, block stats, frontage rules.
    pub fn recompute_stats(core: &mut CoreState, world: &mut World, fi: usize) {
        let n = form(core, world, fi).members.len();
        if n == 0 {
            return;
        }
        // dominant type by count (first-encounter wins ties, like the JS scan)
        let mut counts: Vec<(&'static str, u32)> = Vec::new();
        for &mi in form(core, world, fi).members.iter() {
            let k = mem(core, world, mi).type_key;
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
        for &mi in form(core, world, fi).members.iter() {
            let t = tables::unit(mem(core, world, mi).type_key);
            speed = speed.min(t.speed);
            mb += t.morale_base;
        }
        if speed == 999.0 {
            speed = 29.0;
        }
        let f = form_mut(core, world, fi);
        f.dominant = best;
        f.spacing = dt.spacing;
        f.depth = dt.spacing * 1.5;
        f.speed = speed;
        f.morale_base = mb / n as f64;
        // Frontage is persistent: set once from the muster strength (auto) or by an explicit placement — casualties and move orders never touch it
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
        let member_list = f.members.clone();
        let not_column = !f.column;
        // the formation borrow ends at its last use above; the men's body radii are written after (both storages live in `world` now)
        for &mi in &member_list {
            mem_mut(core, world, mi).r = br;
        }
        let f = form_mut(core, world, fi);
        if not_column {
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
    pub fn compute_slots(core: &mut CoreState, world: &mut World, fi: usize) {
        let n = form(core, world, fi).slot_count;
        if n == 0 {
            form_mut(core, world, fi).slots.clear();
            return;
        }
        let (files, ranks) = (
            form(core, world, fi).files,
            form(core, world, fi).lattice_ranks,
        );
        let glide_t = form(core, world, fi)._m_t;
        let glide_a = form(core, world, fi)._m_a.clone();
        let glide_b = form(core, world, fi)._m_b.clone();
        let glide_k = form(core, world, fi)._m_k.clone();
        let (sp, dep) = (form(core, world, fi).spacing, form(core, world, fi).depth);
        let (fx, fy) = {
            let f = form(core, world, fi);
            (v8_trig::cos(f.facing), v8_trig::sin(f.facing))
        };
        let (rx, ry) = (-fy, fx);
        let (ax, ay) = {
            let f = form(core, world, fi);
            (f.anchor_x + rx * f.lat_shift, f.anchor_y + ry * f.lat_shift)
        };
        let comp = if form(core, world, fi).compress_t > 0.0 {
            0.88
        } else {
            1.0
        };
        let mr = cfg::MEMBER_R;
        // ---- the lane: ranks held open for a faster friend (03_sim 229-295) ---- (the parting opens from closed at a pace the wings can walk, and closes again at one they can walk home: a place never outruns its man)
        let mut lane = 0.0f64;
        // hoisted reads: the lane block mutates the formation, so time and the ground's pace are taken before the mutable fetch (both live in world)
        let t_now = core.time;
        let terrain = core.field.terrain_speed_at(
            form(core, world, fi).anchor_x,
            form(core, world, fi).anchor_y,
        );
        {
            let f = form_mut(core, world, fi);
            if f.lane_half > 0.0 {
                if !f._lane_w.is_normal() {
                    f._lane_w = 0.0;
                }
                let ddt = match f._lane_wt {
                    Some(wt) if t_now > wt => (t_now - wt).min(0.25),
                    _ => 0.0,
                };
                f._lane_wt = Some(t_now);
                if ddt > 0.0 {
                    // a man shares his walk between the body's pace along the lane and his walk across it: the lane widens at what is left, short of the limit
                    let along = (f.avx * v8_trig::cos(f.lane_axis)
                        + f.avy * v8_trig::sin(f.lane_axis))
                    .abs();
                    let walk = f.speed * terrain;
                    let share = walk * cfg::LANE_WALK;
                    let pace = (share * share - along * along).max(0.0).sqrt();
                    let target = if f.lane_t > 0.0 { f.lane_half } else { 0.0 };
                    f._lane_w += (target - f._lane_w).clamp(-pace * ddt, pace * ddt);
                }
                lane = f._lane_w;
                // keep laneHalf as the record of how wide the parting was
                if lane <= 0.5 && f.lane_t <= 0.0 && f._lane_done.is_none() {
                    f._lane_done = Some(t_now);
                }
                if let Some(done) = f._lane_done
                    && t_now - done > 5.0
                {
                    f.lane_half = 0.0;
                    f._lane_done = None;
                    f._lane_w = 0.0;
                }
            }
        }
        let lane_target: Option<Vec<f64>> = if lane != 0.0 {
            let f = form(core, world, fi);
            let lfx = v8_trig::cos(f.lane_axis);
            let lfy = v8_trig::sin(f.lane_axis);
            let par = (fx * lfx + fy * lfy).abs(); // 1: files run across the lane
            let n_sl = if par >= 0.5 { files } else { ranks } as usize;
            let k1 = rx * -lfy + ry * lfx;
            let k2 = fx * -lfy + fy * lfx; // across = along*k1 - back*k2
            let mut t_vec = vec![0.0f64; n_sl];
            let mut pos: Vec<(usize, f64)> = Vec::new();
            for g in 0..n_sl {
                let a_sl = if par >= 0.5 {
                    (g as f64 - (files as f64 - 1.0) / 2.0) * sp
                } else {
                    0.0
                };
                let b_sl = if par >= 0.5 {
                    0.0
                } else {
                    (g as f64 - (ranks as f64 - 1.0) / 2.0) * dep
                };
                pos.push((g, a_sl * k1 - b_sl * k2));
            }
            let step = if par >= 0.5 { sp } else { dep };
            for (g, across) in &pos {
                t_vec[*g] = *across; // where it stands: it keeps it unless it lies in the lane
            }
            let off = f.lane_off;
            let lo = off - lane;
            let hi = off + lane;
            let in_lane = |q: f64| q >= lo && q < hi;
            let only = f.lane_side;
            let mut wings: [Vec<(usize, f64)>; 2] = [
                pos.iter().copied().filter(|(_, a)| *a < off).collect(),
                pos.iter().copied().filter(|(_, a)| *a >= off).collect(),
            ];
            if only != 0.0 {
                let from = if only > 0.0 { 0usize } else { 1usize };
                let moving: Vec<(usize, f64)> = wings[from]
                    .iter()
                    .copied()
                    .filter(|(_, a)| in_lane(*a))
                    .collect();
                wings[1 - from].extend(moving);
                wings[from].retain(|(_, a)| !in_lane(*a));
            }
            wings[0].sort_by(|a2, b2| b2.1.partial_cmp(&a2.1).unwrap_or(Ordering::Equal));
            wings[1].sort_by(|a2, b2| a2.1.partial_cmp(&b2.1).unwrap_or(Ordering::Equal));
            for side in 0..2usize {
                for (j, (g, _)) in wings[side].iter().enumerate() {
                    t_vec[*g] = if side != 0 {
                        hi + step * 0.5 + step * j as f64
                    } else {
                        lo - step * 0.5 - step * j as f64
                    };
                }
            }
            Some(t_vec)
        } else {
            None
        };
        let (lane_lfx, lane_lfy) = if lane != 0.0 {
            let f = form(core, world, fi);
            (v8_trig::cos(f.lane_axis), v8_trig::sin(f.lane_axis))
        } else {
            (0.0, 0.0)
        };
        let now_t = core.time;
        let fu = files as usize;
        {
            let f = form_mut(core, world, fi);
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
            // a lattice being glided into: this slot is still on its way from the old place — each on a glide as long as its own walk needed (03_sim.js:300-309; the arrays are f32 stores, already rounded)
            if glide_t < 1.0 && i < glide_a.len() {
                let mut t = glide_t * glide_k[i];
                if t > 1.0 {
                    t = 1.0;
                }
                let k = t * t * (3.0 - 2.0 * t);
                along += (glide_a[i] - along) * (1.0 - k);
                back += (glide_b[i] - back) * (1.0 - k);
            }
            along *= comp;
            back *= comp;
            let mut sx = ax + rx * along - fx * back;
            let mut sy = ay + ry * along - fy * back;
            if let Some(t_vec) = &lane_target {
                // this slot's slice steps to its wing's packed place (order kept)
                let across = along * (rx * -lane_lfy + ry * lane_lfx)
                    - back * (fx * -lane_lfy + fy * lane_lfx);
                let sel = if (fx * lane_lfx + fy * lane_lfy).abs() >= 0.5 {
                    col
                } else {
                    row
                };
                let push = t_vec[sel as usize] - across;
                sx += -lane_lfy * push;
                sy += lane_lfx * push;
            }
            if core.field.clearance_at(sx, sy) < mr {
                if core.field.clearance_at(ax, ay) < mr {
                    // the anchor itself is wedged in: fall back to nearest clear ground
                    let p = core.field.nearest_clear_point(sx, sy, mr);
                    sx = p.0;
                    sy = p.1;
                } else {
                    // slide the slot back along its ray from the anchor until the ground has room — continuous, so slots glide along a wall
                    let l_raw = ((sx - ax) * (sx - ax) + (sy - ay) * (sy - ay)).sqrt();
                    let l = if l_raw == 0.0 { 1.0 } else { l_raw };
                    let steps = ((l / 4.0).ceil() as usize).clamp(4, 64);
                    let mut gx = ax;
                    let mut gy = ay;
                    for s in 1..=steps {
                        let t = s as f64 / steps as f64;
                        let px = ax + (sx - ax) * t;
                        let py = ay + (sy - ay) * t;
                        if core.field.clearance_at(px, py) < mr {
                            break;
                        }
                        gx = px;
                        gy = py;
                    }
                    sx = gx;
                    sy = gy;
                }
            }
            let f = form_mut(core, world, fi);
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
    pub fn assign_slots_nearest(core: &mut CoreState, world: &mut World, fi: usize) {
        let n = form(core, world, fi).slot_count;
        form_mut(core, world, fi).free_slots.clear();
        if n == 0 || form(core, world, fi).members.is_empty() {
            return;
        }
        let (files, ranks, sp, dep) = {
            let f = form(core, world, fi);
            (f.files, f.lattice_ranks, f.spacing, f.depth)
        };
        let (fx, fy) = {
            let f = form(core, world, fi);
            (v8_trig::cos(f.facing), v8_trig::sin(f.facing))
        };
        let (rx, ry) = (-fy, fx);
        let (ax, ay) = {
            let f = form(core, world, fi);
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
            let mut o = form(core, world, fi).members.clone();
            o.sort_by(|&a, &b| {
                let (sa, sb) = (mem(core, world, a).slot, mem(core, world, b).slot);
                sa.cmp(&sb)
                    .then_with(|| mem(core, world, a).id.cmp(&mem(core, world, b).id))
            });
            o
        };
        let half = files as usize + 6;
        let small = n <= 240;
        for (k, &m_idx) in order.iter().enumerate() {
            let (mx, my) = (mem(core, world, m_idx).x, mem(core, world, m_idx).y);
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
                mem_mut(core, world, m_idx).slot = best;
                taken[best as usize] = true;
            } else {
                mem_mut(core, world, m_idx).slot = 0;
            }
        }
        for (i, t) in taken.iter().enumerate() {
            if !t {
                form_mut(core, world, fi).free_slots.push(i as i32);
            }
        }
    }
}
// __FITS__
impl Battle {
    /// 03_sim.js latticeFitsAt — every slot needs free ground and border room.
    pub fn lattice_fits_at(
        core: &CoreState,
        world: &World,
        fi: usize,
        x: f64,
        y: f64,
        facing: f64,
    ) -> bool {
        let (files, ranks, sp, dep, slot_count) = {
            let f = form(core, world, fi);
            (f.files, f.lattice_ranks, f.spacing, f.depth, f.slot_count)
        };
        let shape = LatticeShape {
            files,
            ranks,
            spacing: sp,
            depth: dep,
            n: slot_count,
        };
        Self::lattice_shape_fits(core, &shape, x, y, facing)
    }

    /// 03_sim.js fitLattice — nearest spot (16 px steps, up to 256 px away)
    /// where the whole lattice fits.
    pub fn fit_lattice(
        core: &CoreState,
        world: &World,
        fi: usize,
        x: f64,
        y: f64,
        facing: f64,
    ) -> Option<(f64, f64)> {
        let (files, ranks, sp, dep, slot_count) = {
            let f = form(core, world, fi);
            (f.files, f.lattice_ranks, f.spacing, f.depth, f.slot_count)
        };
        let shape = LatticeShape {
            files,
            ranks,
            spacing: sp,
            depth: dep,
            n: slot_count,
        };
        Self::lattice_shape_fit(core, &shape, x, y, facing)
    }

    /// latticeFitsAt's test against an EXPLICIT shape (02e-tweaks): every slot
    /// of a files × ranks lattice of n places (spacing sp) needs free ground
    /// and border room.  `lattice_fits_at` delegates with its own formation's
    /// numbers — the arithmetic is this function's, unchanged.
    pub fn lattice_shape_fits(
        core: &CoreState,
        shape: &LatticeShape,
        x: f64,
        y: f64,
        facing: f64,
    ) -> bool {
        let (fx, fy) = (v8_trig::cos(facing), v8_trig::sin(facing));
        let (rx, ry) = (-fy, fx);
        let (w, h, margin) = (core.field.w, core.field.h, cfg::MEMBER_R);
        let (files, ranks, sp, dep, n) = (
            shape.files,
            shape.ranks,
            shape.spacing,
            shape.depth,
            shape.n,
        );
        for i in 0..n {
            let along = ((i % files as usize) as f64 - (files as f64 - 1.0) / 2.0) * sp;
            let back = ((i / files as usize) as f64 - (ranks as f64 - 1.0) / 2.0) * dep;
            let sx = x + rx * along - fx * back;
            let sy = y + ry * along - fy * back;
            if sx < margin || sy < margin || sx > w - margin || sy > h - margin {
                return false; // over the border
            }
            if !core.field.passable(sx, sy) {
                return false;
            }
        }
        true
    }

    /// fitLattice's ring search against an EXPLICIT shape (02e-tweaks): the
    /// nearest spot (16 px steps, up to 256 px away) where the shape fits.
    pub fn lattice_shape_fit(
        core: &CoreState,
        shape: &LatticeShape,
        x: f64,
        y: f64,
        facing: f64,
    ) -> Option<(f64, f64)> {
        const STEP: f64 = 16.0;
        const RINGS: i64 = 16;
        let (w, h) = (core.field.w, core.field.h);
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
                    if Self::lattice_shape_fits(core, shape, px, py, facing) {
                        return Some((px, py));
                    }
                }
            }
        }
        None
    }

    /// A hypothetical placement's ground truth (02e-tweaks drag preview): a
    /// shape of `n` men at rank spacing `sp`, laid out `files` wide at
    /// (x, y, facing) — `files` clamped, the fit slide applied (orderPlace's
    /// ground check), the slots laid out by computeSlots' static path with the
    /// clearance slide.  Pure — reads the field, writes nothing; the drag
    /// preview draws exactly this.
    pub fn preview_place_shape(
        core: &CoreState,
        n: usize,
        sp: f64,
        x: f64,
        y: f64,
        facing: f64,
        files: u32,
    ) -> Option<PlacePreview> {
        if n == 0 {
            return None;
        }
        let files = files.clamp(1, n as u32);
        let ranks = (((n as f64) / files as f64).ceil() as u32).max(1);
        let dep = sp * 1.5;
        let shape = LatticeShape {
            files,
            ranks,
            spacing: sp,
            depth: dep,
            n,
        };
        let dest = if Self::lattice_shape_fits(core, &shape, x, y, facing) {
            (x, y)
        } else {
            Self::lattice_shape_fit(core, &shape, x, y, facing)?
        };
        // the slots: computeSlots' static path (no lane, no glide, latShift 0) with the clearance slide
        let (fx, fy) = (v8_trig::cos(facing), v8_trig::sin(facing));
        let (rx, ry) = (-fy, fx);
        let mr = cfg::MEMBER_R;
        let mut slots = Vec::with_capacity(n);
        for i in 0..n {
            let col = (i % files as usize) as f64;
            let row = (i / files as usize) as f64;
            let along = (col - (files as f64 - 1.0) / 2.0) * sp;
            let back = (row - (ranks as f64 - 1.0) / 2.0) * dep;
            let mut sx = dest.0 + rx * along - fx * back;
            let mut sy = dest.1 + ry * along - fy * back;
            if core.field.clearance_at(sx, sy) < mr {
                if core.field.clearance_at(dest.0, dest.1) < mr {
                    // the anchor itself is wedged in: fall back to nearest clear ground
                    let p = core.field.nearest_clear_point(sx, sy, mr);
                    sx = p.0;
                    sy = p.1;
                } else {
                    // slide the slot back along its ray from the anchor until the ground has room — continuous, so slots glide along a wall
                    let l_raw =
                        ((sx - dest.0) * (sx - dest.0) + (sy - dest.1) * (sy - dest.1)).sqrt();
                    let l = if l_raw == 0.0 { 1.0 } else { l_raw };
                    let steps = ((l / 4.0).ceil() as usize).clamp(4, 64);
                    let mut gx = dest.0;
                    let mut gy = dest.1;
                    for s in 1..=steps {
                        let t = s as f64 / steps as f64;
                        let px = dest.0 + (sx - dest.0) * t;
                        let py = dest.1 + (sy - dest.1) * t;
                        if core.field.clearance_at(px, py) < mr {
                            break;
                        }
                        gx = px;
                        gy = py;
                    }
                    sx = gx;
                    sy = gy;
                }
            }
            slots.push((sx, sy));
        }
        Some(PlacePreview {
            dest,
            files,
            ranks,
            half_depth: ranks as f64 * dep / 2.0,
            slots,
        })
    }
}

/// What `preview_place_shape` returns — where the shape stands and every
/// slot's place (02e-tweaks).
pub struct PlacePreview {
    /// the placement's destination (after the fit slide)
    pub dest: (f64, f64),
    /// the clamped frontage
    pub files: u32,
    /// the ranks the shape stands in
    pub ranks: u32,
    /// ranks × depth / 2 — the front arrow's offset
    pub half_depth: f64,
    /// every slot's (x, y), in lattice order
    pub slots: Vec<(f64, f64)>,
}

/// A lattice shape (02e-tweaks): the frontage/rank/spacing numbers the ground
/// checks and the placement preview test against — a cohort's lattice numbers
/// without needing a live cohort.
pub struct LatticeShape {
    /// the frontage in files
    pub files: u32,
    /// the ranks in the lattice
    pub ranks: u32,
    /// the rank spacing in px
    pub spacing: f64,
    /// the rank depth in px (spacing × 1.5)
    pub depth: f64,
    /// the place count
    pub n: usize,
}

impl Battle {
    /// 03_sim.js orderMove — the only way input steers a block.  The whole
    /// block stays on the field; ground for the ranks is taken at the nearest
    /// spot where the block can stand as it will face on arrival.
    pub fn order_move(&mut self, fi: usize, x: f64, y: f64) {
        let mut core = self
            .world
            .remove_resource::<CoreState>()
            .expect("core resource");
        Self::order_move_inner(&mut core, &mut self.world, fi, x, y);
        self.world.insert_resource(core);
    }

    /// 02d-tweaks-3: the halt order — Rust-native (no JS oracle): reset the
    /// order state to the fresh-muster values; the goal-less anchor lets the
    /// arrive law bring the body to rest where it stands, keeping its
    /// current lattice and facing.
    pub fn order_stop(&mut self, fi: usize) {
        let mut core = self
            .world
            .remove_resource::<CoreState>()
            .expect("core resource");
        Self::order_stop_inner(&mut core, &mut self.world, fi);
        self.world.insert_resource(core);
    }

    fn order_stop_inner(core: &mut CoreState, world: &mut World, fi: usize) {
        let f = form_mut(core, world, fi);
        f.dest = None;
        f.dest_facing = None;
        f.dest_facing_hold = false;
        f.dest_slots = None;
        f.dest_anchor = None;
        f.keep_facing = false;
        f.attack_target = None;
        f._stall_y = None;
        f.path = None;
        f.path_idx = 0;
        f._path_key = None;
        f._path_time = -99.0;
        f._prev_goal = None;
        f._order_t = None;
        f._goal_wait_pt = None;
        f._goal_wait_t = 0.0;
        f._route = None;
        f._route_len = None;
        f._route_s = 0.0;
        f._look = (0.0, 0.0);
        f._replan = false;
        f._settle_t = 0.0;
    }

    /// 03_sim.js orderPlace — drag-placement: walk to `dest`, then dress ranks
    /// on the drawn front line (02e; the first live destFacing order — the
    /// anchor's settle-then-wheel path exercises it on arrival).
    pub fn order_place(&mut self, fi: usize, x: f64, y: f64, facing: f64, files: u32) {
        let mut core = self
            .world
            .remove_resource::<CoreState>()
            .expect("core resource");
        Self::order_place_inner(&mut core, &mut self.world, fi, x, y, facing, files);
        self.world.insert_resource(core);
    }

    /// D24: freeze the ordered destination lattice — the slots as issued,
    /// translated/rotated onto (dest, arrival facing) in absolute coords.
    /// The view draws THIS until the arrival wheel completes; recomputing
    /// from the moving body's slots is what snapped the preview at arrival.
    pub(crate) fn record_dest_slots(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        dest: (f64, f64),
        arr_facing: f64,
    ) {
        let f = form(core, world, fi);
        let turn = norm_a(arr_facing - f.facing);
        let (c, s) = (v8_trig::cos(turn), v8_trig::sin(turn));
        let (ax, ay) = (f.anchor_x, f.anchor_y);
        let slots: Vec<(f64, f64)> = f
            .slots
            .iter()
            .map(|sl| {
                let dx = sl.x - ax;
                let dy = sl.y - ay;
                (dest.0 + dx * c - dy * s, dest.1 + dx * s + dy * c)
            })
            .collect();
        let f = form_mut(core, world, fi);
        f.dest_anchor = Some(dest);
        f.dest_slots = Some(slots);
    }

    fn order_place_inner(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        x: f64,
        y: f64,
        facing: f64,
        files: u32,
    ) {
        let n = form(core, world, fi).members.len() as u32;
        {
            let f = form_mut(core, world, fi);
            f.files_ordered = true;
            f.files = files.clamp(1, n.max(1));
            f.slot_count = f.members.len();
        }
        Battle::recompute_stats(core, world, fi);
        Battle::assign_slots_nearest(core, world, fi);
        // the drawn front needs ground under all its ranks
        let mut dx = x;
        let mut dy = y;
        if !Battle::lattice_fits_at(core, world, fi, dx, dy, facing)
            && let Some(p) = Battle::fit_lattice(core, world, fi, dx, dy, facing)
        {
            dx = p.0;
            dy = p.1;
        }
        let now = core.time;
        let f = form_mut(core, world, fi);
        f.dest = Some((dx, dy));
        f.dest_facing = Some(norm_a(facing));
        f.dest_facing_hold = true;
        f.attack_target = None;
        f.path = None;
        f._path_key = None;
        f._prev_goal = None;
        f._order_t = Some(now);
        f._goal_wait_pt = None;
        f._goal_wait_t = 0.0;
        f._settle_t = 0.0;
        Battle::compute_slots(core, world, fi);
        Battle::record_dest_slots(core, world, fi, (dx, dy), norm_a(facing));
    }

    fn order_move_inner(core: &mut CoreState, world: &mut World, fi: usize, x: f64, y: f64) {
        let (ax, ay, bound_radius, files, spacing, lattice_ranks, depth, facing) = {
            let f = form(core, world, fi);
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
        let arr_f;
        {
            let march = ((ax - x) * (ax - x) + (ay - y) * (ay - y)).sqrt()
                > cfg::SIDE_MIN.max(bound_radius * cfg::SIDE_RANGE);
            arr_f = if march {
                v8_trig::atan2(y - ay, x - ax)
            } else {
                facing
            };
            let hw = files as f64 * spacing / 2.0;
            let hd = lattice_ranks as f64 * depth / 2.0;
            let c = v8_trig::cos(arr_f).abs();
            let s = v8_trig::sin(arr_f).abs();
            let mx = (c * hd + s * hw + 8.0).min(core.field.w / 2.0);
            let my = (s * hd + c * hw + 8.0).min(core.field.h / 2.0);
            dx = dx.clamp(mx, core.field.w - mx);
            dy = dy.clamp(my, core.field.h - my);
            // ground for the ranks: an order onto water, rock or a shore is taken at the nearest spot where the whole block can stand
            if !core.field.passable(dx, dy)
                && let Some(p) = core.field.nearest_open_tile(dx, dy, None, None, None)
            {
                dx = p.0;
                dy = p.1;
            }
            if !Battle::lattice_fits_at(core, world, fi, dx, dy, arr_f)
                && let Some(p) = Battle::fit_lattice(core, world, fi, dx, dy, arr_f)
            {
                dx = p.0;
                dy = p.1;
            }
        }
        let now = core.time;
        let f = form_mut(core, world, fi);
        f.dest = Some((dx, dy));
        f.attack_target = None;
        f.dest_facing = None;
        f.dest_facing_hold = false;
        f.path = None;
        f._path_key = None;
        f._prev_goal = None;
        f._order_t = Some(now);
        f._goal_wait_pt = None;
        f._goal_wait_t = 0.0;
        Battle::record_dest_slots(core, world, fi, (dx, dy), arr_f);
    }
}

// ---- the glide (03_sim.js 527-927) ----------------------------------------- How a block narrower than the way ahead closes up and opens out again: the places themselves glide there, each on a glide as long as its own walk needed, while the body keeps its pace.

/// 03_sim.js glideWeight — the geometric-mean norm weighing a step fore or aft
/// against one across (527-530).  Pure.
pub fn glide_weight() -> f64 {
    ((cfg::GLIDE_JOG + cfg::WALK_ANCHOR) / (cfg::WALK_ANCHOR - cfg::GLIDE_SLOW).max(0.05)).sqrt()
}

/// 03_sim.js glideTime (541-565) — how long a place takes to travel (fore,
/// across) px from where its man stands while the body marches on.  `speed`
/// is the block's pace.  Pure.  PARITY: sqrt + clamps only.
pub fn glide_time(speed: f64, du: f64, dw: f64) -> f64 {
    let v = speed.max(1.0);
    let vb = v * cfg::WALK_ANCHOR;
    let jog = v * cfg::GLIDE_JOG;
    let slow = v * cfg::GLIDE_SLOW;
    let d2 = du * du + dw * dw;
    if d2 < 1.0 {
        return 0.0;
    }
    // how fast the place travels, in times its walk per second: at `quick` the man is at his light jog in the middle of the glide
    let back = -vb * du;
    let quick = (back
        + (vb * vb * du * du + d2 * (jog * jog - vb * vb))
            .max(0.0)
            .sqrt())
        / d2;
    let mut x = quick;
    if du < 0.0 {
        let disc = vb * vb * du * du - d2 * (vb * vb - slow * slow);
        if disc >= 0.0 {
            // between `crawling` and `backing` he would all but stand still
            let r = disc.sqrt();
            let crawling = (back - r) / d2;
            let backing = (back + r) / d2;
            if quick > crawling {
                x = crawling;
            }
            if 1.5 / x > cfg::GLIDE_MAX {
                x = backing.max(quick.min(1.5 / cfg::GLIDE_MAX));
            }
        } else {
            // his step across keeps him moving: he does not walk backwards
            x = quick.min((vb / -du).max(1.5 / cfg::GLIDE_MAX));
        }
    }
    (1.5 / x).clamp(cfg::GLIDE_MIN, cfg::GLIDE_MAX)
}

/// V8 Math.round for the non-negative, non-pathological arguments the deal
/// uses (a ratio of small positive integers can hit .5 exactly, but never the
/// 0.49999999999999994 corner that needs 54-bit precision to reach).
fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// one deal's shared input (03_sim `_dealPlaces`'s D): the men's and the
/// places' footing across and ahead of the anchor, and the glide weight.
struct DealData<'a> {
    m_a: &'a [f64],
    m_f: &'a [f64],
    s_a: &'a [f64],
    s_f: &'a [f64],
    w: f64,
}

impl Battle {
    /// 03_sim.js assignSlotsLeastWalking (406-441) — every man and every place
    /// dealt so the walking in all is least: a norm, so no two men's paths
    /// cross.  Slots' world positions are Float32Array in the JS.
    pub fn assign_slots_least_walking(core: &mut CoreState, world: &mut World, fi: usize) {
        let n = form(core, world, fi).slot_count;
        let member_ids: Vec<usize> = form(core, world, fi).members.clone();
        let nm = member_ids.len();
        form_mut(core, world, fi).free_slots.clear();
        if n == 0 || nm == 0 {
            return;
        }
        let (files, ranks) = (
            form(core, world, fi).files,
            form(core, world, fi).lattice_ranks,
        );
        let (sp, dep) = (form(core, world, fi).spacing, form(core, world, fi).depth);
        let facing = form(core, world, fi).facing;
        let fx = v8_trig::cos(facing);
        let fy = v8_trig::sin(facing);
        let (rx, ry) = (-fy, fx);
        let (ax, ay) = (
            form(core, world, fi).anchor_x,
            form(core, world, fi).anchor_y,
        );
        // the places, in the world (Float32Array in the JS — f32 stores)
        let mut xs = vec![0.0f64; n];
        let mut ys = vec![0.0f64; n];
        let shift = form(core, world, fi).lat_shift;
        for i in 0..n {
            let along = shift + ((i % files as usize) as f64 - (files as f64 - 1.0) / 2.0) * sp;
            let back = ((i / files as usize) as f64 - (ranks as f64 - 1.0) / 2.0) * dep;
            xs[i] = (ax + rx * along - fx * back) as f32 as f64;
            ys[i] = (ay + ry * along - fy * back) as f32 as f64;
        }
        let im: Vec<usize> = (0..nm.min(n)).collect();
        let is: Vec<usize> = (0..n).collect();
        // every man, and every place, as footing across and ahead of the anchor
        let mut m_a = vec![0.0f64; nm];
        let mut m_f = vec![0.0f64; nm];
        for (k, &mi) in member_ids.iter().enumerate() {
            let dx = mem(core, world, mi).x - ax;
            let dy = mem(core, world, mi).y - ay;
            m_a[k] = dx * rx + dy * ry;
            m_f[k] = dx * fx + dy * fy;
        }
        let mut s_a = vec![0.0f64; n];
        let mut s_f = vec![0.0f64; n];
        for i in 0..n {
            let dx = xs[i] - ax;
            let dy = ys[i] - ay;
            s_a[i] = dx * rx + dy * ry;
            s_f[i] = dx * fx + dy * fy;
        }
        let d = DealData {
            m_a: &m_a,
            m_f: &m_f,
            s_a: &s_a,
            s_f: &s_f,
            w: glide_weight(),
        };
        Battle::deal_places(core, world, fi, &d, &mut im.clone(), &mut is.clone());
        // a place nobody holds is where the lattice puts it from the start
        let mut held = vec![0u8; n];
        for &mi in &member_ids {
            let j = mem(core, world, mi).slot;
            if j >= 0 && (j as usize) < n {
                held[j as usize] = 1;
            }
        }
        for (i, &h) in held.iter().enumerate() {
            if h == 0 {
                form_mut(core, world, fi).free_slots.push(i as i32);
            }
        }
    }

    /// 03_sim.js _dealPlaces (453-520) — the deal: a piece small enough is dealt
    /// exactly (Jonker–Volgenant on the walking), a bigger one is cut through
    /// the middle along its longer side, in a gap of the ranks or files, and
    /// each half dealt on its own.
    fn deal_places(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        d: &DealData,
        im: &mut [usize],
        is: &mut [usize],
    ) {
        let k = im.len();
        let m0 = is.len();
        if k as u32 > cfg::ASSIGN_EXACT && m0 as u32 > cfg::ASSIGN_EXACT {
            let span = |list: &[usize], key_a: &[f64], key_f: &[f64]| -> (f64, f64) {
                let mut lo_a = f64::INFINITY;
                let mut hi_a = f64::NEG_INFINITY;
                let mut lo_f = f64::INFINITY;
                let mut hi_f = f64::NEG_INFINITY;
                for &q in list {
                    lo_a = lo_a.min(key_a[q]);
                    hi_a = hi_a.max(key_a[q]);
                    lo_f = lo_f.min(key_f[q]);
                    hi_f = hi_f.max(key_f[q]);
                }
                (hi_a - lo_a, (hi_f - lo_f) * d.w)
            };
            let (em_a, em_f) = span(im, d.m_a, d.m_f);
            let (es_a, es_f) = span(is, d.s_a, d.s_f);
            let across = em_a.max(es_a) >= em_f.max(es_f);
            let (km, ks): (&[f64], &[f64]) = if across {
                (d.m_a, d.s_a)
            } else {
                (d.m_f, d.s_f)
            };
            im.sort_by(|&p, &q| {
                let c = km[p] - km[q];
                if c < 0.0 {
                    std::cmp::Ordering::Less
                } else if c > 0.0 {
                    std::cmp::Ordering::Greater
                } else {
                    p.cmp(&q)
                }
            });
            is.sort_by(|&p, &q| {
                let c = ks[p] - ks[q];
                if c < 0.0 {
                    std::cmp::Ordering::Less
                } else if c > 0.0 {
                    std::cmp::Ordering::Greater
                } else {
                    p.cmp(&q)
                }
            });
            // the cut nearest the middle that falls between two different standings
            let cut =
                |list: &[usize], key: &[f64], want: usize, least: usize, most: usize| -> usize {
                    let want = want.clamp(least, most);
                    for dd in 0..list.len() {
                        // JS scans c = want+dd then want-dd (dd==0 → just want); negative want-dd falls out of the c >= least guard — so only try the minus candidate when it's in range
                        if dd == 0 {
                            if want >= least
                                && want <= most
                                && want < list.len()
                                && key[list[want - 1]] < key[list[want]]
                            {
                                return want;
                            }
                        } else {
                            if want + dd >= least
                                && want + dd <= most
                                && want + dd < list.len()
                                && key[list[want + dd - 1]] < key[list[want + dd]]
                            {
                                return want + dd;
                            }
                            if dd <= want
                                && want - dd >= least
                                && want - dd <= most
                                && want - dd < list.len()
                                && key[list[want - dd - 1]] < key[list[want - dd]]
                            {
                                return want - dd;
                            }
                        }
                    }
                    want
                };
            let h = cut(im, km, k >> 1, 1, k - 1);
            let c = cut(
                is,
                ks,
                js_round(m0 as f64 * h as f64 / k as f64) as usize,
                h,
                m0 - (k - h),
            );
            let (im_lo, is_lo) = (im[..h].to_vec(), is[..c].to_vec());
            let (im_hi, is_hi) = (im[h..].to_vec(), is[c..].to_vec());
            let mut lo_im = im_lo;
            let mut lo_is = is_lo;
            Battle::deal_places(core, world, fi, d, &mut lo_im, &mut lo_is);
            let mut hi_im = im_hi;
            let mut hi_is = is_hi;
            Battle::deal_places(core, world, fi, d, &mut hi_im, &mut hi_is);
            return;
        }
        // the exact deal: the shortest-augmenting-path assignment (Jonker–Volgenant) on the walking from a man's feet to a place, fore and aft weighed against across
        let inf = 1e18;
        let w2 = d.w * d.w;
        let mut cost = vec![0.0f64; k * m0];
        for a in 0..k {
            let pm = im[a];
            let (ma, mf) = (d.m_a[pm], d.m_f[pm]);
            for j in 0..m0 {
                let q = is[j];
                let df = d.s_f[q] - mf;
                let da = d.s_a[q] - ma;
                cost[a * m0 + j] = (df * df * w2 + da * da).sqrt();
            }
        }
        let mut u = vec![0.0f64; k + 1];
        let mut v = vec![0.0f64; m0 + 1];
        let mut p = vec![0i32; m0 + 1];
        let mut way = vec![0i32; m0 + 1];
        for a in 1..=k {
            p[0] = a as i32;
            let mut j0 = 0usize;
            let mut minv = vec![inf; m0 + 1];
            let mut used = vec![0u8; m0 + 1];
            loop {
                used[j0] = 1;
                let i0 = p[j0] as usize;
                let r0 = (i0 - 1) * m0;
                let mut delta = inf;
                let mut j1 = 0usize;
                for j in 1..=m0 {
                    if used[j] == 0 {
                        let cur = cost[r0 + j - 1] - u[i0] - v[j];
                        if cur < minv[j] {
                            minv[j] = cur;
                            way[j] = j0 as i32;
                        }
                        if minv[j] < delta {
                            delta = minv[j];
                            j1 = j;
                        }
                    }
                }
                for j in 0..=m0 {
                    if used[j] != 0 {
                        u[p[j] as usize] += delta;
                        v[j] -= delta;
                    } else {
                        minv[j] -= delta;
                    }
                }
                j0 = j1;
                if p[j0] == 0 {
                    break;
                }
            }
            loop {
                let j1 = way[j0] as usize;
                p[j0] = p[j1];
                j0 = j1;
                if j0 == 0 {
                    break;
                }
            }
        }
        for j in 1..=m0 {
            if p[j] != 0 {
                let mi = form(core, world, fi).members[im[p[j] as usize - 1]];
                mem_mut(core, world, mi).slot = (is[j - 1]) as i32;
            }
        }
    }

    /// 03_sim.js redeal (881-927) — lay the lattice out anew with `files` files:
    /// the men are dealt the places for the least walking in all, and the
    /// places themselves glide there (each as long as its own walk needed).
    pub fn redeal(core: &mut CoreState, world: &mut World, fi: usize, files: u32) {
        let n = form(core, world, fi).slot_count;
        let (sp, dep) = (form(core, world, fi).spacing, form(core, world, fi).depth);
        let files0 = form(core, world, fi).files;
        let ranks0 = form(core, world, fi).lattice_ranks;
        let member_ids = form(core, world, fi).members.clone();
        let nm = member_ids.len();
        // where every man stands in lattice terms right now (half-way through an earlier glide included) — Float32Array in the JS
        let mut a0 = vec![0.0f64; nm];
        let mut b0 = vec![0.0f64; nm];
        let m_t = form(core, world, fi)._m_t;
        for (kk, &mi) in member_ids.iter().enumerate() {
            let j = mem(core, world, mi).slot;
            if j < 0 {
                continue;
            }
            let ju = j as usize;
            let mut a = ((ju % files0 as usize) as f64 - (files0 as f64 - 1.0) / 2.0) * sp;
            let mut b = ((ju / files0 as usize) as f64 - (ranks0 as f64 - 1.0) / 2.0) * dep;
            if m_t < 1.0 && ju < n {
                let mut t = m_t * form(core, world, fi)._m_k[ju];
                if t > 1.0 {
                    t = 1.0;
                }
                let tt = t * t * (3.0 - 2.0 * t);
                a += (form(core, world, fi)._m_a[ju] - a) * (1.0 - tt);
                b += (form(core, world, fi)._m_b[ju] - b) * (1.0 - tt);
            }
            a0[kk] = a as f32 as f64;
            b0[kk] = b as f32 as f64;
        }
        form_mut(core, world, fi).files = files.clamp(1, (n as u32).max(1));
        Battle::recompute_stats(core, world, fi);
        Battle::assign_slots_least_walking(core, world, fi);
        // a place nobody holds is where the lattice puts it from the start (f32 stores in the JS)
        let files_new = form(core, world, fi).files;
        let ranks_new = form(core, world, fi).lattice_ranks;
        {
            let f = form_mut(core, world, fi);
            f._m_a.resize(n, 0.0);
            f._m_b.resize(n, 0.0);
            f._m_k.resize(n, 0.0);
            for i in 0..n {
                f._m_a[i] = (((i % files_new as usize) as f64 - (files_new as f64 - 1.0) / 2.0)
                    * sp) as f32 as f64;
                f._m_b[i] = (((i / files_new as usize) as f64 - (ranks_new as f64 - 1.0) / 2.0)
                    * dep) as f32 as f64;
                f._m_k[i] = 1e9; // exact in f32
            }
        }
        // each held place starts where the man who now owns it stood a moment ago, and takes as long to travel as that walk needs beside the body (phase 1: the slot reads; phase 2: the glide writes — no interleaving)
        let slots: Vec<i32> = member_ids
            .iter()
            .map(|&mi| mem(core, world, mi).slot)
            .collect();
        let mut dur = cfg::GLIDE_MIN;
        {
            let f = form_mut(core, world, fi);
            let speed = f.speed;
            for (kk, &i) in slots.iter().enumerate() {
                if i < 0 || (i as usize) >= n {
                    continue;
                }
                let iu = i as usize;
                if f._m_k[iu] != 1e9 {
                    continue;
                }
                let col = (iu % files_new as usize) as f64 - (files_new as f64 - 1.0) / 2.0;
                let row = (iu / files_new as usize) as f64 - (ranks_new as f64 - 1.0) / 2.0;
                f._m_a[iu] = a0[kk];
                f._m_b[iu] = b0[kk];
                let dglide = glide_time(speed, b0[kk] - row * dep, col * sp - a0[kk]);
                f._m_k[iu] = (-dglide) as f32 as f64; // f32 store in the JS
                if dglide > dur {
                    dur = dglide;
                }
            }
        }
        // against the longest: how far into its own glide each place is when that one is done
        {
            let f = form_mut(core, world, fi);
            for i in 0..n {
                if f._m_k[i] < 0.0 {
                    // the ratio stores back into the Float32Array (f32 rounding)
                    f._m_k[i] = (dur / -f._m_k[i]) as f32 as f64;
                }
            }
        }
        form_mut(core, world, fi)._m_t = 0.0;
        form_mut(core, world, fi)._m_dur = dur;
        Battle::compute_slots(core, world, fi);
        form_mut(core, world, fi).dirty = true;
    }
}

//! lattice.rs
//! Produces: the lattice methods on the faithful core — recomputeStats,
//! computeSlots (static path: the lane and glide branches arrive with plans 01e/01f), assignSlotsNearest, adoptMembers and the order entry (orderMove with its ground checks) — 03_sim.js ports, f32 storage mirrored. Consumes: battle.rs, field.rs, sim-data.

#![allow(clippy::needless_range_loop)]

use crate::battle::{Battle, CoreState, Slot, form, form_mut, mem, mem_mut, norm_a};
use crate::v8_trig;
use bevy_ecs::world::World;
use sim_data::config::cfg;
use sim_data::tables;

/// D38: the reactive frame — the wheeled home slots, the march and right
/// axes, the block's half-depth, the file count
type ReactiveFrame = (Vec<(f64, f64)>, (f64, f64), (f64, f64), f64, usize);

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
        // bodies are the type's fixed radius — the pitch above is formation geometry the D26 stretch may scale in flight, never the body
        let br = dt.body_r;
        let member_list = f.members.clone();
        // the formation borrow ends at its last use above; the men's body radii are written after (both storages live in `world` now)
        for &mi in &member_list {
            mem_mut(core, world, mi).r = br;
        }
        let f = form_mut(core, world, fi);
        f.initial_count = f.initial_count.max(n as u32);
    }
}
// __SLOTS__
/// D32: the abstract committed shape — the rows of lateral offsets at their rank depths (the fold's
/// gap-rows interleaved), plus the shape's centroid.  The placement is separate: one frame (the
/// straight march) or a frame per row (the propagating bend).
pub(crate) fn narrow_rows(
    files: u32,
    ranks: u32,
    pitch: f64,
    dep: f64,
    min_row: f64,
    fold: u32,
    n: usize,
) -> (Vec<Vec<f64>>, Vec<f64>, f64, f64) {
    // the abstract shape: rows of lateral offsets (along the RIGHT axis), each row at its rank depth
    let fold = fold.min(files.max(1) - 1);
    let row_dep = if fold > 0 {
        (dep * 0.5).max(min_row) // the ranks open: the interstices must hold two bodies
    } else {
        dep
    };
    let rows_total = (ranks as usize) * 2;
    let mut rows: Vec<Vec<f64>> = (0..rows_total)
        .map(|_| {
            (0..files as usize)
                .map(|c| (c as f64 - (files as f64 - 1.0) / 2.0) * pitch)
                .collect::<Vec<f64>>()
        })
        .collect();
    let row_depth: Vec<f64> = (0..rows_total).map(|r| r as f64 * row_dep).collect();
    if fold > 0 {
        let keep = (files as usize).saturating_sub(fold as usize);
        let mut next: Vec<Vec<f64>> = Vec::with_capacity(rows.len());
        for row in rows.iter() {
            next.push(row[..keep].to_vec());
            // the folders: the outer files' men, re-laid from the inner edge, in the gap row behind their rank
            let gap: Vec<f64> = (0..fold as usize)
                .map(|j| (j as f64 - (files as f64 - 1.0) / 2.0) * pitch)
                .collect();
            next.push(gap);
        }
        rows = next;
    }
    // centre the shape (the anchor is the block's centre; the march steers it)
    let mut m_lat = 0.0;
    let mut m_dep = 0.0;
    let mut count = 0usize;
    for (r, row) in rows.iter().enumerate() {
        for &off in row {
            m_lat += off;
            m_dep += row_depth[r];
            count += 1;
            if count >= n {
                break;
            }
        }
        if count >= n {
            break;
        }
    }
    if count > 0 {
        m_lat /= count as f64;
        m_dep /= count as f64;
    }
    (rows, row_depth, m_lat, m_dep)
}
impl Battle {
    /// D29 SMOOTH: the in-flight narrowed layout — `pitch` compresses the
    /// lateral spacing, and folding the outer `fold` files steps those men
    /// back into the inter-rank gaps and in to the inner edge, narrowing the
    /// frontage by `fold`.  The ranks open to make room: the rows stand
    /// `min_row` apart (the bodies cannot share a rank spacing tighter than
    /// their diameter), evenly down the re-spaced column.  The shape is
    /// re-centred on the anchor; n places in row order, clearance-unslid
    /// (the corridor is clear — that is why we narrowed).
    #[allow(clippy::too_many_arguments)]
    pub fn narrow_slots(
        core: &CoreState,
        files: u32,
        ranks: u32,
        pitch: f64,
        dep: f64,
        min_row: f64,
        fold: u32,
        n: usize,
        x: f64,
        y: f64,
        facing: f64,
    ) -> Vec<(f64, f64)> {
        let _ = core;
        let (fx, fy) = (v8_trig::cos(facing), v8_trig::sin(facing));
        let (rx, ry) = (-fy, fx);
        let (rows, depths, m_lat, m_dep) = narrow_rows(files, ranks, pitch, dep, min_row, fold, n);
        let mut slots = Vec::with_capacity(n);
        'rows: for (r, row) in rows.iter().enumerate() {
            for &off in row {
                let off = off - m_lat;
                let back = depths[r] - m_dep;
                slots.push((x + rx * off - fx * back, y + ry * off - fy * back));
                if slots.len() == n {
                    break 'rows;
                }
            }
        }
        slots
    }

    /// D34: the march bearing at an arc, PIECEWISE-LINEAR over the route's
    /// vertices — each leg's own bearing holds across its body and the bearing
    /// swings linearly across a ±w window about each vertex (the nearest
    /// vertex wins an overlap, so the field stays continuous and monotone).
    /// Returns (ux, uy, bearing).  The old read averaged the directions at
    /// (s−w) and (s+w): two vertices inside one window — the channel-mouth
    /// dog-leg the ground genuinely forces — mushed three legs into an
    /// oscillating cant target and the men chased it to cohesion 0.
    pub fn march_bearing_at(
        core: &CoreState,
        world: &World,
        fi: usize,
        s: f64,
        w: f64,
    ) -> (f64, f64, f64) {
        let f = form(core, world, fi);
        let Some(route) = &f._route else {
            return (1.0, 0.0, 0.0);
        };
        let lens = f._route_len.clone().unwrap_or_default();
        if route.len() < 2 || lens.len() < 2 {
            return (1.0, 0.0, 0.0);
        }
        let total = lens[lens.len() - 1];
        let sc = s.clamp(0.0, total);
        let lat = f.lat_facing;
        // each leg's own FOLDED cant (the D30 nearest-edge fold, deadbanded): blending the CANTS — never the raw bearings — keeps the wheel inside one fold's side; a bearing-domain blend crossing the ±45 fold boundary flips the cant 90 degrees in a tick and the flank men's places teleport (the mouth crush this probe caught).  A leg sitting ON the fold boundary (an exact-45 channel off the drawn facing) breaks the tie toward the PREVIOUS leg's cant — the minimal wheel: the column tips 4 degrees over the top instead of flipping 86.
        let mut prev_nonzero = 0.0f64;
        let nlegs = route.len() - 1;
        let mut leg_cants: Vec<f64> = Vec::with_capacity(nlegs);
        for i in 0..nlegs {
            let (ax, ay) = route[i];
            let (bx, by) = route[i + 1];
            let b = crate::battle::norm_a(crate::v8_trig::atan2(by - ay, bx - ax));
            let off = crate::battle::norm_a(b - lat);
            let m1 = (off / std::f64::consts::FRAC_PI_2).round() * std::f64::consts::FRAC_PI_2;
            let m2 = m1 - std::f64::consts::FRAC_PI_2 * (if m1 >= 0.0 { 1.0 } else { -1.0 });
            let c1 = off - m1;
            let c2 = off - m2;
            let mut c = if (c2 - prev_nonzero).abs() < (c1 - prev_nonzero).abs() {
                c2
            } else {
                c1
            };
            if c.abs() <= cfg::NARROW_STANCE_DEADBAND {
                c = 0.0;
            } else {
                prev_nonzero = c;
            }
            leg_cants.push(c);
        }
        let leg_cant = |i: usize| -> f64 { leg_cants[i.min(nlegs - 1)] };
        // the leg containing sc
        let mut k = 0usize;
        for i in 0..lens.len() - 1 {
            if sc >= lens[i] {
                k = i;
            }
        }
        // the nearest interior vertex
        let mut nearest: Option<(usize, f64)> = None;
        for j in 1..lens.len() - 1 {
            let take = match nearest {
                Some((_, va)) => (sc - lens[j]).abs() < (sc - va).abs(),
                None => true,
            };
            if take {
                nearest = Some((j, lens[j]));
            }
        }
        // inside that vertex's window: blend the two legs' cants by the proximity — the overlap of two windows (vertices closer than 2w) resolves to the nearer vertex, so the field stays continuous and the cant sweep monotone
        let cant = if let Some((j, va)) = nearest
            && (sc - va).abs() < w
        {
            let t = ((sc - (va - w)) / (2.0 * w)).clamp(0.0, 1.0);
            leg_cant(j - 1) + (leg_cant(j) - leg_cant(j - 1)) * t
        } else {
            leg_cant(k)
        };
        let bearing = crate::battle::norm_a(lat + cant);
        (
            crate::v8_trig::cos(bearing),
            crate::v8_trig::sin(bearing),
            bearing,
        )
    }

    /// D32 the propagating bend: the committed rows, each placed at its OWN arc along the route —
    /// the row's centre rides the polyline at (anchor arc − its depth offset), its rank abreast of
    /// the local march direction.  The local direction is the route's smoothed direction (the
    /// directions at ± the blend window, averaged): exact on straight legs, swinging through the
    /// intermediate at a vertex — the seam sweeps front to back as the block advances.  Each rank's
    /// cant from the footprint is the nearest-edge fold of the local march offset (<= 45 degrees,
    /// deadbanded), scaled by the march's engagement.  Returns the slots, the
    /// deepest row cant applied this tick (radians), and whether the formation is
    /// SHEARING (rows disagreeing — a seam is inside the block; that, not the
    /// uniform stance, is the wheel-in-progress that eases the pace).
    #[allow(clippy::too_many_arguments)] // the mirrored signature family (narrow_slots)
    pub fn bend_slots(
        core: &CoreState,
        world: &World,
        fi: usize,
        files: u32,
        ranks: u32,
        pitch: f64,
        dep: f64,
        min_row: f64,
        fold: u32,
        n: usize,
        lat_facing: f64,
        engagement: f64,
        anchor_arc: f64,
    ) -> (Vec<(f64, f64)>, f64, bool) {
        let (rows, depths, m_lat, m_dep) = narrow_rows(files, ranks, pitch, dep, min_row, fold, n);
        let lens = form(core, world, fi)._route_len.clone().unwrap_or_default();
        let total = lens.last().copied().unwrap_or(0.0);
        // D33: the seam window is the block's HALF-FRONTAGE (floored at the rank blend) — the classic wheel: the swing spreads over the outer man's own natural sweep distance, so the ranks never chase a target moving faster than a walk
        let cols = files.saturating_sub(fold);
        let front = if cols <= 1 {
            min_row
        } else {
            (cols as f64 - 1.0) * pitch + min_row
        };
        let w = (front * cfg::BEND_BLEND_FRONT)
            .max(dep * cfg::BEND_BLEND_RANKS)
            .max(8.0);
        let mut slots = Vec::with_capacity(n);
        let mut max_cant: Option<f64> = None;
        let mut min_cant: Option<f64> = None;
        'rows: for (r, row) in rows.iter().enumerate() {
            let back = depths[r] - m_dep;
            let s = anchor_arc - back;
            // the row's centre: on the route, or trailing the first/last leg's line when the row hangs off an end.  D34 the ENTRY PIVOT: a rear row's arc is negative until the block advances past its depth, and such a row walks on its own DRAWN line (back-extended along the footprint facing) — the old back-extension along the first leg re-laid the whole standing block onto the march bearing the moment the order landed (the user's "the entire formation rotates around all at once").  The ranks behind walk forward un-turned and swing where the first rank swung: the pivot.
            let sc = s.clamp(0.0, total);
            let qc = Battle::route_point(core, world, fi, sc, 0);
            let (mut cx, mut cy) = (qc.0, qc.1);
            if s < 0.0 {
                let (fx0, fy0) = (v8_trig::cos(lat_facing), v8_trig::sin(lat_facing));
                cx += fx0 * s;
                cy += fy0 * s;
            } else if s > total {
                cx += qc.2 * (s - total);
                cy += qc.3 * (s - total);
            }
            // D34: the latched centering — the row shifts along the route's own perpendicular by the offset sampled at its arc (the block centres itself in the gap it must thread)
            let off = Battle::lat_off_at(core, world, fi, s);
            if off != 0.0 {
                cx += -qc.3 * off;
                cy += qc.2 * off;
            }
            // the march bearing at this row's arc: the piecewise-linear field (D34 — the old two-endpoint average mushed vertices closer than one window into an oscillating cant target)
            let (_, _, bearing) = Battle::march_bearing_at(core, world, fi, s, w);
            // the rank's cant: the nearest-edge fold of the local march offset, deadbanded, engaged
            let off = crate::battle::norm_a(bearing - lat_facing);
            let quad = (off / std::f64::consts::FRAC_PI_2).round() * std::f64::consts::FRAC_PI_2;
            let mut cant = off - quad;
            if cant.abs() <= cfg::NARROW_STANCE_DEADBAND {
                cant = 0.0;
            }
            // D34r: the entry pivot — a rank holds the DRAWN facing while it walks the drawn line (s < 0) and engages its cant as it crosses the route's start, the swing spread over its first window ON the road (the D33 tempo): the front rank steps off into the column immediately, the ranks behind rotate where the first rank rotated — the old ramp swung the ranks while they still stood on the drawn line, fanning the block into a diagonal smear
            let entry = (s / w).clamp(0.0, 1.0);
            cant *= engagement * entry;
            max_cant = Some(match max_cant {
                Some(m) => m.max(cant),
                None => cant,
            });
            min_cant = Some(match min_cant {
                Some(m) => m.min(cant),
                None => cant,
            });
            let bb = crate::battle::norm_a(lat_facing + cant);
            let (fx, fy) = (v8_trig::cos(bb), v8_trig::sin(bb));
            let (rx, ry) = (-fy, fx);
            for &off in row {
                let o = off - m_lat;
                slots.push((cx + rx * o, cy + ry * o));
                if slots.len() == n {
                    break 'rows;
                }
            }
        }
        // the deepest |cant| (the law's number) and the SHEAR: rows disagreeing by more than the deadband means a seam is inside the block — the wheel in progress
        let deepest = max_cant
            .map_or(0.0, |m| m.abs())
            .max(min_cant.map_or(0.0, |m| m.abs()));
        let shearing = match (max_cant, min_cant) {
            (Some(a), Some(b)) => a - b > cfg::NARROW_STANCE_DEADBAND,
            _ => false,
        };
        (slots, deepest, shearing)
    }

    /// D34: the latched centering offset at an arc (linear between the
    /// commit's samples; clamped past the ends; 0.0 when unlatched)
    pub fn lat_off_at(core: &CoreState, world: &World, fi: usize, s: f64) -> f64 {
        let Some((step, offs)) = &form(core, world, fi)._lat_off else {
            return 0.0;
        };
        if offs.is_empty() || *step <= 0.0 {
            return 0.0;
        }
        let x = (s / step).max(0.0);
        let i = (x as usize).min(offs.len() - 1);
        let j = (i + 1).min(offs.len() - 1);
        let t = x - i as f64;
        offs[i] + (offs[j] - offs[i]) * t
    }

    /// D38 THE REACTIVE MARCH (part 1 of the slot law): the wheeled home
    /// lattice — the drawn formation at the anchor, canted <= 45 degrees onto
    /// the march by the uniform wheel (the D30 stance law), no fold, no
    /// pitch, no clearance slide.  The reactive rules own the ground.
    fn reactive_home(
        core: &CoreState,
        world: &World,
        fi: usize,
        n: usize,
        arc: f64,
    ) -> ReactiveFrame {
        let f = form(core, world, fi);
        let files = f.files.max(1) as usize;
        let ranks = f.lattice_ranks as usize;
        let (sp, dep) = (f.spacing, f.depth);
        let facing = f.lat_facing;
        let (ax, ay) = (f.anchor_x, f.anchor_y);
        let (_, _, wbearing) = Battle::march_bearing_at(core, world, fi, arc, 24.0);
        let mut woff = crate::battle::norm_a(wbearing - facing);
        let wquad = (woff / std::f64::consts::FRAC_PI_2).round() * std::f64::consts::FRAC_PI_2;
        woff -= wquad;
        if woff.abs() <= cfg::NARROW_STANCE_DEADBAND {
            woff = 0.0;
        }
        let wheel = facing + woff * f.narrow_cant; // the engagement ramp: the block takes the wheel at a walk
        let (wx, wy) = (v8_trig::cos(wheel), v8_trig::sin(wheel));
        let (rx, ry) = (-wy, wx);
        let mut homes: Vec<(f64, f64)> = Vec::with_capacity(n);
        for i in 0..n {
            let col = (i % files) as f64;
            let row = (i / files) as f64;
            let along = (col - (files as f64 - 1.0) / 2.0) * sp;
            let back = (row - (ranks as f64 - 1.0) / 2.0) * dep;
            homes.push((ax + rx * along - wx * back, ay + ry * along - wy * back));
        }
        let half_depth = ranks as f64 * dep * 0.5;
        (homes, (wx, wy), (rx, ry), half_depth, files)
    }

    /// D38: the law's hard floor — a target the ground cannot host glides to
    /// the nearest clear ground (the walls gate's own promise: no slot target
    /// ever stands in impassable terrain)
    fn clear_target(core: &CoreState, x: f64, y: f64) -> (f64, f64) {
        if core.field.passable(x, y) {
            (x, y)
        } else {
            core.field.nearest_clear_point(x, y, cfg::MEMBER_R)
        }
    }

    /// D38r THE REACTIVE MARCH (part 2): the four per-slot rules — re-form
    /// when the home cell is passable and the line to it is clear; WAIT at a
    /// LATCHED wall-face point (computed once the tick he first blocks,
    /// stationary while he waits, so he stands instead of pressing) when
    /// blocked and not yet passed; ride the TAIL — a column behind the block
    /// at the corridor's own width, ranks front to back — once the block's
    /// rear edge has passed him (the flanks close in and follow directly
    /// behind the middle); re-form when his line out of the corridor finally
    /// clears.  Sets `_reacting` while anyone waits or rides — the catch-up
    /// governor's own signal.
    fn reactive_slots(core: &mut CoreState, world: &mut World, fi: usize) -> Vec<(f64, f64)> {
        let n = form(core, world, fi).slot_count;
        let (homes, march, _right, half_depth, files) =
            Self::reactive_home(core, world, fi, n, form(core, world, fi)._route_s);
        let files = files.max(1);
        let members = form(core, world, fi).members.clone();
        let (ax, ay) = (
            form(core, world, fi).anchor_x,
            form(core, world, fi).anchor_y,
        );
        let mut man_of: Vec<usize> = vec![usize::MAX; n];
        for &mi in &members {
            let s = mem(core, world, mi).slot;
            if s >= 0 && (s as usize) < n {
                man_of[s as usize] = mi;
            }
        }
        // the tail's width: the corridor's capacity at the block's rear arc
        let rear_arc = form(core, world, fi)._route_s - half_depth;
        let rq = Battle::route_point(core, world, fi, rear_arc.max(0.0), 0);
        let (trp, trm) = Battle::span_sides(core, rq.0, rq.1, rq.2, rq.3, 400.0);
        let spacing = form(core, world, fi).spacing;
        let dep = form(core, world, fi).depth;
        let tail_files = ((((trp + trm) - 2.0 * cfg::MEMBER_R) / spacing).floor() as usize)
            .max(1)
            .min(files);
        // the wait latches, sized to the slots (NaN = none)
        {
            let f0 = form_mut(core, world, fi);
            if f0._react_wait.len() != n {
                f0._react_wait.resize(n, (f64::NAN, f64::NAN));
            }
        }
        let mut out: Vec<(f64, f64)> = Vec::with_capacity(n);
        let mut reacting = false;
        let mut tail_k = 0usize; // the tail's fill order: ranks front to back, files left to right
        let rank_count = n.div_ceil(files);
        for rank in 0..rank_count {
            let base = rank * files;
            let count = n.saturating_sub(base).min(files);
            for k in 0..count {
                let i = base + k;
                let home = homes[i];
                // D38 second-gap: the re-form needs a passable cell AND a clear line to it — the rear stays in line through the next gap
                let man = man_of[i];
                let (mx, my) = if man == usize::MAX {
                    (home.0, home.1)
                } else {
                    let m = mem(core, world, man);
                    (m.x, m.y)
                };
                let line_ok = man == usize::MAX
                    || crate::movement::line_walkable(&core.field, mx, my, home.0, home.1, 0.0);
                let blocked = !core.field.passable(home.0, home.1) || !line_ok;
                if !blocked {
                    out.push(home);
                    continue;
                }
                let man_along = (mx - ax) * march.0 + (my - ay) * march.1;
                let passed = man_along < -half_depth;
                if !passed {
                    // WAIT at the latched wall-face point — computed ONCE the tick he first blocks, stationary while he waits (he marches up and stands; contacts' shoves spring back because the target never moves)
                    let latch = form(core, world, fi)._react_wait[i];
                    let target = if latch.0.is_nan() {
                        let mut wx2 = mx;
                        let mut wy2 = my;
                        let dx = home.0 - mx;
                        let dy = home.1 - my;
                        let l = (dx * dx + dy * dy).sqrt().max(1.0);
                        let steps = ((l / 4.0).ceil() as usize).min(60);
                        for st in 1..=steps {
                            let t = st as f64 / steps as f64;
                            let px = mx + dx * t;
                            let py = my + dy * t;
                            if !core.field.passable(px, py) {
                                break;
                            }
                            wx2 = px;
                            wy2 = py;
                        }
                        let p = Self::clear_target(core, wx2, wy2);
                        form_mut(core, world, fi)._react_wait[i] = p;
                        p
                    } else {
                        latch
                    };
                    out.push(target);
                    reacting = true;
                    continue;
                }
                // TAIL: the k-th passed man falls in behind the block at the corridor's own width — the flanks close in and follow directly behind the middle
                let depth_i = tail_k / tail_files;
                let file_i = tail_k % tail_files;
                let s = rear_arc - 8.0 - (depth_i as f64 * dep);
                let qp = Battle::route_point(core, world, fi, s, 0);
                let lat = (file_i as f64 - (tail_files as f64 - 1.0) / 2.0) * spacing;
                let (tx, ty) = Self::clear_target(core, qp.0 - qp.3 * lat, qp.1 + qp.2 * lat);
                out.push((tx, ty));
                tail_k += 1;
                reacting = true;
            }
        }
        let f = form_mut(core, world, fi);
        f._reacting = reacting;
        // the latch bookkeeping: a man who re-formed or rides the tail holds no wait point (his pushed target no longer equals his latch) — a later block latches fresh
        for (i, w) in f._react_wait.iter_mut().enumerate() {
            if i >= out.len() || *w != out[i] {
                *w = (f64::NAN, f64::NAN);
            }
        }
        out
    }

    /// anchor's pose, the clearance slide, and the per-place motion
    /// feed-forward.  In flight the slot targets are overwritten by
    /// update_slot_targets' stretch law; this is the standing answer.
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
        let (sp, dep) = (form(core, world, fi).spacing, form(core, world, fi).depth);
        let (facing, ax, ay) = {
            let f = form(core, world, fi);
            (f.lat_facing, f.anchor_x, f.anchor_y)
        };
        // D29 SMOOTH: the narrowed in-flight shape overrides the plain lattice (the pitch compression and the folds; the corridor is clear, so the clearance slide is skipped)
        let (dest_set, has_route, arc, _g_now) = {
            let f = form(core, world, fi);
            (f.dest, f._route.is_some(), f._route_s, f.narrow_cant)
        };
        // D36 the landing v3 (the march-through): the final leg runs from the approach edge THROUGH the footprint in the arrival orientation; the anchor parks ON the goal and the landed handover gives every man his frozen cell at once — the all-at-once dress (DRESS RIGHT, DRESS)
        let d_goal = dest_set.map_or(f64::INFINITY, |g| {
            let f = form(core, world, fi);
            ((f.anchor_x - g.0).powi(2) + (f.anchor_y - g.1).powi(2)).sqrt()
        });
        let landed = dest_set.is_some() && d_goal < 0.5;
        let slots = if core.movement_style == crate::styles::Style::Smooth
            && dest_set.is_some()
            && has_route
            && !landed
        {
            // D38 THE REACTIVE MARCH: prediction retired — the four rules react to the ground
            let _ = arc;
            Self::reactive_slots(core, world, fi)
        } else {
            static_slots(core, files, ranks, sp, dep, n, ax, ay, facing)
        };
        let now_t = core.time;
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
        for (i, (sx, sy)) in slots.into_iter().enumerate() {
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

/// computeSlots' static layout, pure: a files x ranks close-order lattice of
/// n places at (x, y, facing), each slot clearance-slid back along its ray
/// from the anchor when the ground has no room.  The one layout law — the
/// placement preview, the order recording and the standing lattice all share
/// it, so the preview is byte-for-byte where the men will stand.  (The nine
/// inputs ARE the layout's complete definition — a struct would hide, not
/// remove, them.)
#[allow(clippy::too_many_arguments)]
pub fn static_slots(
    core: &CoreState,
    files: u32,
    ranks: u32,
    sp: f64,
    dep: f64,
    n: usize,
    x: f64,
    y: f64,
    facing: f64,
) -> Vec<(f64, f64)> {
    let (fx, fy) = (v8_trig::cos(facing), v8_trig::sin(facing));
    let (rx, ry) = (-fy, fx);
    let mr = cfg::MEMBER_R;
    let mut slots = Vec::with_capacity(n);
    for i in 0..n {
        let col = (i % files as usize) as f64;
        let row = (i / files as usize) as f64;
        let along = (col - (files as f64 - 1.0) / 2.0) * sp;
        let back = (row - (ranks as f64 - 1.0) / 2.0) * dep;
        let mut sx = x + rx * along - fx * back;
        let mut sy = y + ry * along - fy * back;
        if core.field.clearance_at(sx, sy) < mr {
            if core.field.clearance_at(x, y) < mr {
                // the anchor itself is wedged in: fall back to nearest clear ground
                let p = core.field.nearest_clear_point(sx, sy, mr);
                sx = p.0;
                sy = p.1;
            } else {
                // slide the slot back along its ray from the anchor until the ground has room — continuous, so slots glide along a wall
                let l_raw = ((sx - x) * (sx - x) + (sy - y) * (sy - y)).sqrt();
                let l = if l_raw == 0.0 { 1.0 } else { l_raw };
                let steps = ((l / 4.0).ceil() as usize).clamp(4, 64);
                let mut gx = x;
                let mut gy = y;
                for s in 1..=steps {
                    let t = s as f64 / steps as f64;
                    let px = x + (sx - x) * t;
                    let py = y + (sy - y) * t;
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
    slots
}

/// record + install the frozen close-order answer for an order: dest_slots is
/// computed ONCE at the destination pose (static_slots) and never changes —
/// the view draws it from the order through arrival, and order completion is
/// judged against it.  f.slots start there too (the anchor follows next tick).
impl Battle {
    pub(crate) fn record_dest_slots(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        dest: (f64, f64),
        facing: f64,
    ) {
        let (files, ranks, sp, dep, n, cur) = {
            let f = form(core, world, fi);
            (
                f.files,
                f.lattice_ranks,
                f.spacing,
                f.depth,
                f.slot_count,
                f.slots.clone(),
            )
        };
        let slots = static_slots(core, files, ranks, sp, dep, n, dest.0, dest.1, facing);
        let f = form_mut(core, world, fi);
        f.dest_anchor = Some(dest);
        f.dest_slots = Some(slots.clone());
        f.slots = cur;
        for (i, (sx, sy)) in slots.into_iter().enumerate() {
            if i >= f.slots.len() {
                break;
            }
            let s = &mut f.slots[i];
            s.x = sx;
            s.y = sy;
            s.vx = 0.0;
            s.vy = 0.0;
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
            (v8_trig::cos(f.lat_facing), v8_trig::sin(f.lat_facing))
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

    /// D28 SMOOTH: world-relative slot assignment — the four world-corner men
    /// are locked to the arrival lattice's four world corners first (the law:
    /// the SW man keeps the SW corner), then the remaining men take places by
    /// the globally closest free (man, place) pairs, one greedy pass scored at
    /// the MARCHER'S pose (indices are translate-invariant, so
    /// `record_dest_slots` maps the same places onto the destination).
    /// Scoring at the marcher (never the destination) is the law — scored at
    /// the destination the march distance dominates and the orders invert.
    fn assign_slots_world_relative(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        _dest: (f64, f64),
        facing: f64,
    ) {
        let (n, members) = {
            let f = form(core, world, fi);
            (f.slot_count, f.members.clone())
        };
        if n == 0 || members.is_empty() {
            return;
        }
        let (files, ranks, sp, dep) = {
            let f = form(core, world, fi);
            (f.files, f.lattice_ranks, f.spacing, f.depth)
        };
        let (ax, ay) = {
            let f = form(core, world, fi);
            (f.anchor_x, f.anchor_y)
        };
        let slots = static_slots(core, files, ranks, sp, dep, n, ax, ay, facing);
        Self::assign_slots_to(core, world, fi, &slots, facing);
    }

    /// the shared body of the world-relative assignment: lock the world-corner
    /// men to the slot list's world corners, then the remaining men take the
    /// globally closest free (man, place) pairs.  `slots` is any layout at the
    /// marcher's pose (the plain lattice, or D29's narrowed fold).
    pub(crate) fn assign_slots_to(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        slots: &[(f64, f64)],
        facing: f64,
    ) {
        let (n, members) = {
            let f = form(core, world, fi);
            (f.slot_count, f.members.clone())
        };
        if n == 0 || members.is_empty() || slots.len() < n {
            return;
        }
        let (ax, ay) = {
            let f = form(core, world, fi);
            (f.anchor_x, f.anchor_y)
        };
        let (fx, fy) = (v8_trig::cos(facing), v8_trig::sin(facing));
        let (ux, uy) = (-fy, fx);
        // each man's offset on the arrival lattice's own axes (lat = its right, back = against its facing) — quantised to half pixels for stable ordering
        let mut lat: Vec<f64> = Vec::with_capacity(n);
        let mut back: Vec<f64> = Vec::with_capacity(n);
        for &mp in members.iter() {
            let (mx, my) = (mem(core, world, mp).x, mem(core, world, mp).y);
            let (rx, ry) = (mx - ax, my - ay);
            lat.push(rx * ux + ry * uy);
            back.push(-(rx * fx + ry * fy));
        }
        // the layout's own corners are found per corner below: the corner law is directional — the man extreme along each outward diagonal takes the place extreme along it (the world-SW man to the world-SW corner), which is shape-independent (plain lattice or fold alike)
        let mut man_slot: Vec<Option<usize>> = vec![None; n];
        let mut slot_taken = vec![false; n];
        for (sl, sb) in [(-1.0f64, -1.0f64), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            // the corner's outward diagonal: (sl, sb) on the (lat, back) axes — NW, NE, SW, SE
            let mut best_slot: Option<(f64, usize)> = None;
            for (si, &(sx, sy)) in slots.iter().enumerate() {
                if slot_taken[si] {
                    continue;
                }
                let (rx, ry) = (sx - ax, sy - ay);
                let d = sl * (rx * ux + ry * uy) + sb * (-(rx * fx + ry * fy));
                if best_slot.is_none_or(|(bd, _)| d > bd) {
                    best_slot = Some((d, si));
                }
            }
            let Some((_, slot)) = best_slot else {
                continue;
            };
            let mut best: Option<(f64, usize)> = None;
            for (mi, _) in members.iter().enumerate() {
                if man_slot[mi].is_some() {
                    continue;
                }
                let d = sl * lat[mi] + sb * back[mi];
                if best.is_none_or(|(bd, _)| d > bd) {
                    best = Some((d, mi));
                }
            }
            if let Some((_, mi)) = best {
                man_slot[mi] = Some(slot);
                slot_taken[slot] = true;
            }
        }
        // the rest: globally closest free (man, place) pairs lock first
        let mut pairs: Vec<(f64, usize, usize)> = Vec::with_capacity(n * n);
        for (mi, &mp) in members.iter().enumerate() {
            if man_slot[mi].is_some() {
                continue;
            }
            let (mx, my) = (mem(core, world, mp).x, mem(core, world, mp).y);
            for (si, &(sx, sy)) in slots.iter().enumerate() {
                if !slot_taken[si] {
                    pairs.push(((mx - sx).hypot(my - sy), mi, si));
                }
            }
        }
        pairs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        for &(_, mi, si) in &pairs {
            if man_slot[mi].is_none() && !slot_taken[si] {
                man_slot[mi] = Some(si);
                slot_taken[si] = true;
            }
        }
        form_mut(core, world, fi).free_slots.clear();
        for (mi, &mp) in members.iter().enumerate() {
            // full coverage is guaranteed (n places, n men, every pair scanned); the fallback keeps the index in bounds should a member list race
            mem_mut(core, world, mp).slot = man_slot[mi].unwrap_or(mi.min(n - 1)) as i32;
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

    /// D36 the reversed leading-edge solver: the nearest spot (fit_lattice's
    /// own ring search) where the lattice fits AND its approach edge — the
    /// ground the formation marches in from, `approach_len` against the
    /// facing — fits too.  The leading-edge solver at a march's start,
    /// mirrored: the formation cannot march in from impassable ground.
    /// None = keep the placed destination (the centre landing fallback).
    pub fn fit_lattice_with_approach(
        core: &CoreState,
        world: &World,
        fi: usize,
        x: f64,
        y: f64,
        facing: f64,
        approach_len: f64,
    ) -> Option<(f64, f64)> {
        let (fx, fy) = (v8_trig::cos(facing), v8_trig::sin(facing));
        let fits_both = |core: &CoreState, world: &World, px: f64, py: f64| -> bool {
            Battle::lattice_fits_at(core, world, fi, px, py, facing)
                && Battle::lattice_fits_at(
                    core,
                    world,
                    fi,
                    px - fx * approach_len,
                    py - fy * approach_len,
                    facing,
                )
        };
        if fits_both(core, world, x, y) {
            return Some((x, y));
        }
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
                    if fits_both(core, world, px, py) {
                        return Some((px, py));
                    }
                }
            }
        }
        None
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
        let slots = static_slots(core, files, ranks, sp, dep, n, dest.0, dest.1, facing);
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
        self.ai_off(fi);
        let mut core = self
            .world
            .remove_resource::<CoreState>()
            .expect("core resource");
        Self::order_move_inner(&mut core, &mut self.world, fi, x, y);
        self.world.insert_resource(core);
    }

    /// D52 the attack order: the cohort's order target becomes the living enemy
    /// formation — the anchor pursues its anchor (re-issued per tick in the
    /// anchor phase), the acquisition prefers its men (combat.rs's want), and
    /// the contact law's grind applies at the line.  The player path — trips
    /// the interruption law (D46).
    pub fn order_attack(&mut self, fi: usize, tfi: usize) {
        self.ai_off(fi);
        let mut core = self
            .world
            .remove_resource::<CoreState>()
            .expect("core resource");
        Self::order_attack_inner(&mut core, &mut self.world, fi, tfi);
        self.world.insert_resource(core);
    }

    /// the AI's internal attack path — never trips the interruption law.
    pub(crate) fn order_attack_inner(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        tfi: usize,
    ) {
        let (f_ok, t_ok) = {
            let f = form(core, world, fi);
            let t = form(core, world, tfi);
            (
                !f.removed && !f.members.is_empty(),
                !t.removed && !t.members.is_empty() && t.army != f.army,
            )
        };
        if !f_ok || !t_ok {
            return;
        }
        let (tx, ty) = {
            let t = form(core, world, tfi);
            (t.anchor_x, t.anchor_y)
        };
        Self::order_move_inner(core, world, fi, tx, ty);
        form_mut(core, world, fi).attack_target = Some(tfi);
    }

    /// 02d-tweaks-3: the halt order — Rust-native (no JS oracle): reset the
    /// order state to the fresh-muster values; the goal-less anchor lets the
    /// arrive law bring the body to rest where it stands, keeping its
    /// current lattice and facing.
    pub fn order_stop(&mut self, fi: usize) {
        self.ai_off(fi);
        let mut core = self
            .world
            .remove_resource::<CoreState>()
            .expect("core resource");
        Self::order_stop_inner(&mut core, &mut self.world, fi);
        self.world.insert_resource(core);
    }

    pub(crate) fn order_stop_inner(core: &mut CoreState, world: &mut World, fi: usize) {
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
        f._look = (0.0, 0.0);
        f._replan = false;
        f._plan_pending = false;
        f._approach = None;
        f._lat_off = None;
        f._react_wait.clear();
        f.dirty = true;
    }

    /// 03_sim.js orderPlace — drag-placement: walk to `dest`, then dress ranks
    /// on the drawn front line (02e; the first live destFacing order — the
    /// anchor's settle-then-wheel path exercises it on arrival).
    pub fn order_place(&mut self, fi: usize, x: f64, y: f64, facing: f64, files: u32) {
        self.ai_off(fi);
        let mut core = self
            .world
            .remove_resource::<CoreState>()
            .expect("core resource");
        Self::order_place_inner(&mut core, &mut self.world, fi, x, y, facing, files);
        self.world.insert_resource(core);
    }

    pub(crate) fn order_place_inner(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        x: f64,
        y: f64,
        facing: f64,
        files: u32,
    ) {
        let n = form(core, world, fi).members.len() as u32;
        // D28 SMOOTH: a turn in place — the placement lands on the standing anchor with the same files: only the BODY facing turns, the places keep their standing layout (compute_slots reads lat_facing, which stays), so nobody moves — the footprint re-lays on the next move order
        if core.movement_style.smooth_laws() {
            let (ax, ay, spacing, cur_files) = {
                let f = form(core, world, fi);
                (f.anchor_x, f.anchor_y, f.spacing, f.files)
            };
            if ((ax - x).powi(2) + (ay - y).powi(2)).sqrt()
                < cfg::TURN_IN_PLACE_MAX_SPACING * spacing
                && files.clamp(1, n.max(1)) == cur_files
            {
                form_mut(core, world, fi).facing = norm_a(facing);
                return;
            }
        }
        {
            let f = form_mut(core, world, fi);
            f.files_ordered = true;
            f.files = files.clamp(1, n.max(1));
            f.slot_count = f.members.len();
        }
        Battle::recompute_stats(core, world, fi);
        // the drawn front needs ground under all its ranks
        let mut dx = x;
        let mut dy = y;
        if !Battle::lattice_fits_at(core, world, fi, dx, dy, facing)
            && let Some(p) = Battle::fit_lattice(core, world, fi, dx, dy, facing)
        {
            dx = p.0;
            dy = p.1;
        }
        let facing_n = norm_a(facing);
        let now = core.time;
        {
            // D26: the facing is the order's from the moment it is given — and D28 SMOOTH: the footprint (lat_facing) takes the arrival facing too, so the in-flight cloud IS the destination lattice in transit (the world-relative assignment's places)
            let f = form_mut(core, world, fi);
            f.facing = facing_n;
            f.lat_facing = facing_n;
            f.narrow_pitch = f.spacing;
            f.narrow_fold = 0;
            f.narrow_fold_target = 0;
            f.narrow_cant = 0.0;
            f._lat_off = None;
            f._react_wait.clear();
            f.dest = Some((dx, dy));
            f.attack_target = None;
            f.path = None;
            f._path_key = None;
            f._prev_goal = None;
            f._order_t = Some(now);
            f._replan = false;
            f._plan_pending = false;
        }
        // D28 SMOOTH: world-relative slots — the globally closest (man, place) pairs lock first, so the world-SW man walks to the world-SW corner and the block translates into the drawn shape instead of rotating through it (the reference styles keep their indices)
        if core.movement_style.world_relative_slots() {
            Self::assign_slots_world_relative(core, world, fi, (dx, dy), facing_n);
        }
        Self::record_dest_slots(core, world, fi, (dx, dy), facing_n);
        // D36 the march-through: the approach edge — the ground the formation marches in from must fit the block (the leading-edge solver at the march's start, reversed).  When it fits, the route gains the approach waypoint and the final leg marches THROUGH the footprint; when it doesn't, the centre landing is the fallback.
        {
            let (lr, dep) = {
                let f = form(core, world, fi);
                (f.lattice_ranks, f.depth)
            };
            let len = lr as f64 * dep * 0.5 + 8.0;
            match Battle::fit_lattice_with_approach(core, world, fi, dx, dy, facing_n, len) {
                Some(p) => {
                    let f = form_mut(core, world, fi);
                    f._approach = Some((
                        p.0 - v8_trig::cos(facing_n) * len,
                        p.1 - v8_trig::sin(facing_n) * len,
                    ));
                }
                None => {
                    form_mut(core, world, fi)._approach = None;
                }
            }
        }
    }

    pub(crate) fn order_move_inner(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        x: f64,
        y: f64,
    ) {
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
        let facing_n = norm_a(arr_f);
        let now = core.time;
        {
            // D26: the facing is the order's from the moment it is given — and D28 SMOOTH: the footprint (lat_facing) takes the arrival facing too, so the in-flight cloud IS the destination lattice in transit
            let f = form_mut(core, world, fi);
            f.facing = facing_n;
            f.lat_facing = facing_n;
            f.narrow_pitch = f.spacing;
            f.narrow_fold = 0;
            f.narrow_fold_target = 0;
            f.narrow_cant = 0.0;
            f._lat_off = None;
            f._react_wait.clear();
            f.dest = Some((dx, dy));
            f.attack_target = None;
            f.path = None;
            f._path_key = None;
            f._prev_goal = None;
            f._order_t = Some(now);
            f._replan = false;
            f._plan_pending = false;
        }
        // D28 SMOOTH: world-relative slots — the globally closest (man, place) pairs lock first, so the world-SW man walks to the world-SW corner and the block translates into the drawn shape instead of rotating through it (the reference styles keep their indices)
        if core.movement_style.world_relative_slots() {
            Self::assign_slots_world_relative(core, world, fi, (dx, dy), facing_n);
        }
        Self::record_dest_slots(core, world, fi, (dx, dy), facing_n);
        // D36 the march-through (order_move's own copy — see order_place's)
        {
            let (lr, dep) = {
                let f = form(core, world, fi);
                (f.lattice_ranks, f.depth)
            };
            let len = lr as f64 * dep * 0.5 + 8.0;
            match Battle::fit_lattice_with_approach(core, world, fi, dx, dy, facing_n, len) {
                Some(p) => {
                    let f = form_mut(core, world, fi);
                    f._approach = Some((
                        p.0 - v8_trig::cos(facing_n) * len,
                        p.1 - v8_trig::sin(facing_n) * len,
                    ));
                }
                None => {
                    form_mut(core, world, fi)._approach = None;
                }
            }
        }
    }
}

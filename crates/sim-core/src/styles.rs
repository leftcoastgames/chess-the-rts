//! styles.rs
//! Produces: the movement-style dial (D27/D28) — seven slot-target laws pitting RTS movement doctrines against one another on the SAME engine (anchor march, routes, arrive laws, hard contacts shared; only where a man's target says he should be differs): BASE, SWARM (the retired law, kept as the exhibit), GOVERNED, YIELD, DRILL, GOVERNED+DRILL, and SMOOTH (D28 — the candidate paradigm: YIELD's laws under the governor, with world-relative slot assignment and the march-frame road; see lattice.rs and passage.rs).  Deterministic and state-light, so a benchmark difference is attributable to the slot law alone.  The full doctrine lives in docs/design/movement_styles.md.
//! Consumes: battle.rs (slots, anchors, members, the per-formation creeps and ramps), passage.rs (P16 — carried by YIELD/DRILL/GOVDRILL/SMOOTH), sim-data (the ONE table).  The dial rides update_anchor's slot-target hook; the view switches it through the bridge's set_style.

use crate::battle::{Battle, CoreState, Slot, form, form_mut, mem};
use crate::lattice::narrow_rows;
use bevy_ecs::world::World;
use sim_data::config::cfg;
use sim_data::tables;

/// The style dial.  Ordinal-stable (bench rows and witnesses key on it).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Base,
    Swarm,
    Governed,
    Yield,
    Drill,
    GovernedDrill,
    /// D28 — the candidate paradigm: YIELD's laws under the governor, world-relative slots, the march-frame road
    Smooth,
}

impl Style {
    pub const ALL: &'static [Style] = &[
        Style::Base,
        Style::Swarm,
        Style::Governed,
        Style::Yield,
        Style::Drill,
        Style::GovernedDrill,
        Style::Smooth,
    ];
    /// the dial's stable key ("BASE" … "SMOOTH") — the bridge and the benches speak keys
    pub fn key(self) -> &'static str {
        match self {
            Style::Base => "BASE",
            Style::Swarm => "SWARM",
            Style::Governed => "GOVERNED",
            Style::Yield => "YIELD",
            Style::Drill => "DRILL",
            Style::GovernedDrill => "GOVDRILL",
            Style::Smooth => "SMOOTH",
        }
    }
    /// the key back (the bridge and the benches speak keys)
    pub fn from_key(key: &str) -> Option<Style> {
        Self::ALL.iter().copied().find(|s| s.key() == key)
    }
    /// SMOOTH only: orders re-assign slots world-relative (the world-SW man to the world-SW corner) — lattice.rs order_place_inner
    pub fn world_relative_slots(self) -> bool {
        matches!(self, Style::Smooth)
    }
    /// SMOOTH only: P16 draws its road on the line of march (the velocity bearing while moving), not on the facing
    pub fn uses_march_frame(self) -> bool {
        matches!(self, Style::Smooth)
    }
    /// SMOOTH only: the march laws — the body faces its travel bearing on the march, places are world-relative, and the arrival turn takes the footprint's facing in place
    pub fn smooth_laws(self) -> bool {
        matches!(self, Style::Smooth)
    }
}

impl Battle {
    /// install the style dial (the view and the benches call this)
    pub fn set_style(&mut self, style: Style) {
        self.core_mut().movement_style = style;
    }
    /// the battle's current movement style
    pub fn style(&self) -> Style {
        self.core().movement_style
    }
}

impl Battle {
    /// D27: the per-tick style hook — called from update_anchor after the
    /// anchor's march, before the men steer (move_member reads f.slots).
    pub(crate) fn apply_style_slot_targets(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        dt: f64,
        style: Style,
    ) {
        // the governor's dial is fresh every tick for every style
        form_mut(core, world, fi).creep_mul = 1.0;
        // D33: the seam-slow flag too (styles re-set it inside their slot phase)
        form_mut(core, world, fi)._seam_slow = 0.0;
        match style {
            Style::Base => Self::style_moving_anchor(core, world, fi),
            Style::Swarm => Self::style_swarm_breathing(core, world, fi, dt),
            Style::Governed => Self::style_governed(core, world, fi),
            // the four P16 carriers: the stand opens for a crossing passer
            Style::Yield => {
                Self::style_local_yield(core, world, fi);
                Self::passage_of_lines(core, world, fi, dt);
            }
            Style::Drill => Self::style_drill_pass(core, world, fi, dt),
            Style::GovernedDrill => Self::style_governed_drill(core, world, fi, dt),
            Style::Smooth => Self::style_smooth(core, world, fi, dt),
        }
    }

    /// BASE: the close-order lattice at the moving anchor (the per-place
    /// clearance slide lives inside compute_slots → static_slots).
    fn style_moving_anchor(core: &mut CoreState, world: &mut World, fi: usize) {
        Battle::compute_slots(core, world, fi);
        let (avx, avy) = {
            let f = form(core, world, fi);
            (f.avx, f.avy)
        };
        let f = form_mut(core, world, fi);
        for s in f.slots.iter_mut() {
            s.vx = avx;
            s.vy = avy;
        }
    }

    /// SWARM: the retired D26 law, kept verbatim for the bench (the
    /// formation-wide space_k breathing around the destination anchor).
    fn style_swarm_breathing(core: &mut CoreState, world: &mut World, fi: usize, dt: f64) {
        let member_list = form(core, world, fi).members.clone();
        let n = member_list.len().max(1);
        let in_contact = member_list
            .iter()
            .filter(|&&mi| mem(core, world, mi).contact_t > 0.0)
            .count();
        let press = in_contact as f64 / n as f64;
        {
            let f = form_mut(core, world, fi);
            f.space_k = if press > cfg::SPACE_PRESS {
                (f.space_k + cfg::SPACE_RATE_UP * dt).min(cfg::SPACE_MAX)
            } else {
                (f.space_k - cfg::SPACE_RATE_DOWN * dt).max(1.0)
            };
        }
        let f = form(core, world, fi);
        let space_k = f.space_k;
        let Some((dax, day)) = f.dest_anchor else {
            return;
        };
        let Some(ds) = f.dest_slots.clone() else {
            return;
        };
        let (avx, avy) = (f.avx, f.avy);
        let f = form_mut(core, world, fi);
        if f.slots.len() < ds.len() {
            f.slots.resize(
                ds.len(),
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
        for si in 0..ds.len().min(f.slots.len()) {
            let (tx, ty) = ds[si];
            let s = &mut f.slots[si];
            s.x = dax + (tx - dax) * space_k;
            s.y = day + (ty - day) * space_k;
            s.vx = avx;
            s.vy = avy;
        }
    }

    /// GOVERNED: BASE's lattice, plus the anchor pace governor.  The in-slot
    /// fraction (men within a dressing error of their places) sets the
    /// anchor's cruise factor `creep_mul` ∈ [GOV_MIN, 1.0]; march_anchor
    /// multiplies its speeds by it.  A dressed cohort marches at full pace;
    /// a scattered one slows until the ranks catch up.
    fn style_governed(core: &mut CoreState, world: &mut World, fi: usize) {
        Self::style_moving_anchor(core, world, fi);
        let member_list = form(core, world, fi).members.clone();
        let n = member_list.len().max(1);
        let spacing = form(core, world, fi).spacing;
        let in_slot = member_list
            .iter()
            .filter(|&&mi| mem(core, world, mi).dev < spacing * cfg::GOV_IN_SLOT)
            .count();
        let frac = in_slot as f64 / n as f64;
        form_mut(core, world, fi).creep_mul =
            (cfg::GOV_MIN + cfg::GOV_SPAN * frac).clamp(cfg::GOV_MIN, 1.0);
    }

    /// YIELD: BASE plus per-man local relief.  For each man carrying a live
    /// inter-cohort press (mover_t), find the nearest other-formation man
    /// overlapping his own place; if one is found, shift THAT man's slot
    /// target one spacing along his OWN formation's right vector — the
    /// drill "dress right" step.  The direction depends only on the man's
    /// own cohort (stable: no dithering as the nearest presser swaps), two
    /// crossing cohorts step opposite world directions automatically (their
    /// bearings differ), and the displacement exists only while the press
    /// does.  Nothing else moves.  While a passage of lines is live
    /// (`pass_k > 0`) the step stands down: the lanes already own the
    /// displacement, and a dress-right step would walk a man one spacing
    /// INTO the neighbouring lane.
    fn style_local_yield(core: &mut CoreState, world: &mut World, fi: usize) {
        Self::style_moving_anchor(core, world, fi);
        Self::yield_step(core, world, fi);
    }

    /// the dress-right step alone (YIELD's law without its own lattice pass)
    /// — SMOOTH lays the governed lattice then applies this
    fn yield_step(core: &mut CoreState, world: &mut World, fi: usize) {
        if form(core, world, fi).pass_k > 0.0 {
            return;
        }
        let (facing, avx, avy) = {
            let f = form(core, world, fi);
            (f.facing, f.avx, f.avy)
        };
        let members = form(core, world, fi).members.clone();
        let spacing = form(core, world, fi).spacing;
        let body_r = tables::unit(form(core, world, fi).dominant).body_r;
        // the march bearing (standing cohorts steer by their facing)
        let bearing = if avx * avx + avy * avy > 1.0 {
            crate::v8_trig::atan2(avy, avx)
        } else {
            facing
        };
        // own-right: (-sin, cos) of the bearing — the dress-right axis
        let rx = -crate::v8_trig::sin(bearing);
        let ry = crate::v8_trig::cos(bearing);
        let mut out: Vec<u32> = Vec::new();
        let mut shifts: Vec<(usize, f64, f64)> = Vec::new();
        for &mi in &members {
            let (mover_t, slot_i, mx, my) = {
                let m = mem(core, world, mi);
                (m.mover_t, m.slot, m.x, m.y)
            };
            if mover_t <= 0.0 {
                continue;
            }
            let si = slot_i;
            if si < 0 {
                continue;
            }
            let s_n = form(core, world, fi).slots.len();
            if (si as usize) >= s_n {
                continue;
            }
            let (px, py) = {
                let s = &form(core, world, fi).slots[si as usize];
                (s.x, s.y)
            };
            // who is sitting on this man's place?  (other formations only — and only a GENUINE PASSER: a presser still far from its own destination.  Co-settling neighbors near their shares press too, but stepping aside for them would trade a permanent displacement for a transient squeeze — contacts resolve that better.  The passer gate is the "at the moment they become needed" moment: the pass IS the need.)
            core.grid
                .query_circle(px, py, body_r * 2.0 + spacing, &mut out);
            let mut pressed = false;
            for &oid in &out {
                let oi = oid as usize;
                if oi >= core.members.len() {
                    continue;
                }
                let (om_x, om_f) = {
                    let om = mem(core, world, oi);
                    if om.dead || om.formation == fi {
                        continue;
                    }
                    (om.x, om.formation)
                };
                let (pf_dest, pf_ax, pf_ay) = {
                    let pf = form(core, world, om_f);
                    (pf.dest, pf.anchor_x, pf.anchor_y)
                };
                let passer = pf_dest.is_some_and(|(dx, dy)| {
                    ((pf_ax - dx).powi(2) + (pf_ay - dy).powi(2)).sqrt() > spacing * 4.0
                });
                if passer {
                    pressed = true;
                    break;
                }
                let _ = om_x;
            }
            if !pressed {
                continue;
            }
            // one spacing to the own-right — the dress-right step
            shifts.push((si as usize, px + rx * spacing, py + ry * spacing));
            let _ = (mx, my);
        }
        if shifts.is_empty() {
            return;
        }
        let f = form_mut(core, world, fi);
        for (si, sx, sy) in shifts {
            if si >= f.slots.len() {
                continue;
            }
            let s = &mut f.slots[si];
            s.x = sx;
            s.y = sy;
        }
    }

    /// DRILL: the open-ranks interleave pass, plus the passage of lines.
    fn style_drill_pass(core: &mut CoreState, world: &mut World, fi: usize, dt: f64) {
        Self::style_moving_anchor(core, world, fi);
        Self::drill_overlay(core, world, fi, dt);
        Self::passage_of_lines(core, world, fi, dt);
    }

    /// GOVERNED+DRILL: the governor's pace on DRILL's open ranks and P16's
    /// lanes — a cohort that loses its shape slows down AND opens ranks.
    fn style_governed_drill(core: &mut CoreState, world: &mut World, fi: usize, dt: f64) {
        Self::style_governed(core, world, fi);
        Self::drill_overlay(core, world, fi, dt);
        Self::passage_of_lines(core, world, fi, dt);
    }

    /// SMOOTH (D28): the candidate paradigm — YIELD's laws under the
    /// governor's pace, plus the two-orientation march: the body facing
    /// follows the travel bearing while the footprint (`lat_facing`) keeps
    /// the arrival facing, so the block never wheels — it translates into
    /// the drawn shape (world-relative places, set at order time in
    /// lattice.rs) and turns in place on arrival (anchor.rs).
    fn style_smooth(core: &mut CoreState, world: &mut World, fi: usize, dt: f64) {
        // the march facing is the travel bearing: the men look where the block moves
        let (avx, avy) = {
            let f = form(core, world, fi);
            (f.avx, f.avy)
        };
        if avx * avx + avy * avy > cfg::SMOOTH_MARCH_SPEED2 {
            let f = form_mut(core, world, fi);
            f.facing = crate::battle::norm_a(crate::v8_trig::atan2(avy, avx));
        }
        Self::smooth_corridor(core, world, fi, dt);
        Self::style_governed(core, world, fi);
        Self::yield_step(core, world, fi);
        Self::passage_of_lines(core, world, fi, dt);
    }

    /// D29 SMOOTH: the corridor law — narrow in flight by the minimum
    /// necessary.  The ground ahead is probed along the line of march; the
    /// narrowest corridor wins.  First the lateral pitch compresses (no man
    /// changes his relative place — no re-assignment); when even the closed
    /// ranks cannot fit, the outer files fold — a half step back into the
    /// inter-rank gaps, a step in to the inner edge — one fold at a time,
    /// the men re-assigned world-relative over the folded layout.  As the
    /// corridor widens the whole thing runs in reverse (with hysteresis, so
    /// the block never flaps at the boundary).
    fn smooth_corridor(core: &mut CoreState, world: &mut World, fi: usize, dt: f64) {
        let (dest_set, avx, avy, cur_cant, files, spacing, dep) = {
            let f = form(core, world, fi);
            (
                f.dest,
                f.avx,
                f.avy,
                f.narrow_cant,
                f.files,
                f.spacing,
                f.depth,
            )
        };
        if dest_set.is_none() {
            return; // standing: the ordered shape
        }
        // ---- the stance law (D32, the propagating bend): the bend lives in the slots (bend_slots — each row rides its own arc); this ramps the march's ENGAGEMENT (narrow_cant is 0..1, not an angle: 0 = the drawn facing, 1 = the full bent stance), in as the block moves and out when it stands ----
        let speed = (avx * avx + avy * avy).sqrt();
        if speed > 1.0 {
            // the travel-bearing body facing (D28): the men look where the block moves
            let f = form_mut(core, world, fi);
            f.facing = crate::battle::norm_a(crate::v8_trig::atan2(avy, avx));
        }
        let g_target = if speed > 1.0 { 1.0 } else { 0.0 };
        {
            let f = form_mut(core, world, fi);
            f.narrow_cant += (g_target - cur_cant)
                .clamp(-cfg::NARROW_CANT_RATE * dt, cfg::NARROW_CANT_RATE * dt);
        }
        // ---- the fold cascade (D31 law A): `narrow_fold` walks toward its committed TARGET one settle-gated step at a time, in either direction — folding in honours the plan outright; folding out fires only while the REMAINING route is wide enough for the shape one fold shallower (the remaining arc's narrowest span only rises as the block advances, so the wide condition never flaps); with the fold spent the pitch opens at the drill rate ----
        let (applied, target, pitch_now, spacing_now) = {
            let f = form(core, world, fi);
            (
                f.narrow_fold,
                f.narrow_fold_target,
                f.narrow_pitch,
                f.spacing,
            )
        };
        if applied != target {
            let folding_in = target > applied;
            let go = folding_in || Self::remaining_wide(core, world, fi, files, spacing, dep);
            // the gate is the metric's own ruling — "a marching block in good order": the next fold steps while the block holds together.  D33: with URGENCY — when the ground ahead cannot hold the CURRENT shape, folding through the crush beats jamming at the wall (a cascade paused at coh < 55 by its own crush would deadlock wide in front of a gap it must thread)
            let urgent = folding_in
                && form(core, world, fi).cohesion < 55.0
                && Self::remaining_span_min(core, world, fi, files, spacing)
                    < Self::width_of(
                        files - applied,
                        spacing_now,
                        tables::unit(form(core, world, fi).dominant).body_r,
                    ) + 2.0 * cfg::NARROW_MARGIN;
            if go && (urgent || form(core, world, fi).cohesion >= 55.0) {
                let nf = if folding_in { applied + 1 } else { applied - 1 };
                {
                    let f = form_mut(core, world, fi);
                    f.narrow_fold = nf;
                    if nf == 0 {
                        f.narrow_pitch = spacing_now;
                    }
                }
                // every step re-assigns the men world-relative over the new layout — the final step hands the indices back to the drawn lattice (no crossing chases)
                let (ax, ay, lf, n, rr, min_row) = {
                    let f = form(core, world, fi);
                    (
                        f.anchor_x,
                        f.anchor_y,
                        f.lat_facing,
                        f.slot_count,
                        f.lattice_ranks,
                        tables::unit(f.dominant).body_r * 2.0 + 1.5,
                    )
                };
                if n > 0 {
                    let p = if nf == 0 { spacing_now } else { pitch_now };
                    let slots =
                        Battle::narrow_slots(core, files, rr, p, dep, min_row, nf, n, ax, ay, lf);
                    Battle::assign_slots_to(core, world, fi, &slots, lf);
                }
            }
        } else if target == 0
            && pitch_now < spacing_now - 0.5
            && Self::remaining_wide(core, world, fi, files, spacing, dep)
        {
            let f = form_mut(core, world, fi);
            f.narrow_pitch = (pitch_now + cfg::NARROW_PITCH_RATE * dt).min(spacing_now);
        }
    }

    /// D32 the propagating bend: the per-row applied cant relative to the footprint, in degrees —
    /// the debug/gate accessor (the same computation bend_slots does for the placement).
    pub fn row_cants(&self, fi: usize) -> Vec<f64> {
        let (core, world) = (self.core(), &self.world);
        let f = form(core, world, fi);
        let (files, ranks, pitch, dep, lat_facing, g, arc) = (
            f.files,
            f.lattice_ranks,
            f.narrow_pitch,
            f.depth,
            f.lat_facing,
            f.narrow_cant,
            f._route_s,
        );
        let min_row = tables::unit(f.dominant).body_r * 2.0 + 1.5;
        let (rows, depths, _m_lat, m_dep) = narrow_rows(
            files,
            ranks,
            pitch,
            dep,
            min_row,
            f.narrow_fold,
            f.slot_count,
        );
        let lens = f._route_len.clone().unwrap_or_default();
        if f._route.is_none() || lens.is_empty() {
            return vec![0.0; rows.len()]; // landed (or unplanned): nothing is bending
        }
        let total = lens.last().copied().unwrap_or(0.0);
        // D33: the mirrored seam window (bend_slots' half-frontage blend)
        let cols = files.saturating_sub(f.narrow_fold);
        let front = if cols <= 1 {
            min_row
        } else {
            (cols as f64 - 1.0) * pitch + min_row
        };
        let w = (front * cfg::BEND_BLEND_FRONT)
            .max(dep * cfg::BEND_BLEND_RANKS)
            .max(8.0);
        let mut out = Vec::new();
        let mut count = 0usize;
        for (r, row) in rows.iter().enumerate() {
            if count >= f.slot_count {
                break; // the placement's traversal: the men fill before the doubled fold rows
            }
            count += row.len();
            let back = depths.get(r).copied().unwrap_or(0.0) - m_dep;
            let s = arc - back;
            let qa = Battle::route_point(core, world, fi, (s - w).max(0.0), 0);
            let qb = Battle::route_point(core, world, fi, (s + w).min(total), 0);
            let (ddx, ddy) = (qa.2 + qb.2, qa.3 + qb.3);
            let dl = (ddx * ddx + ddy * ddy).sqrt();
            let bearing = if dl > 1e-6 {
                crate::battle::norm_a(crate::v8_trig::atan2(ddy / dl, ddx / dl))
            } else {
                lat_facing
            };
            let off = crate::battle::norm_a(bearing - lat_facing);
            let quad = (off / std::f64::consts::FRAC_PI_2).round() * std::f64::consts::FRAC_PI_2;
            let mut cant = off - quad;
            if cant.abs() <= cfg::NARROW_STANCE_DEADBAND {
                cant = 0.0;
            }
            cant *= g;
            out.push(cant.to_degrees());
        }
        out
    }

    /// D33: the narrowest across-march span on the REMAINING route (the fold
    /// cascade's urgency signal — the ground ahead vs the shape the block wears)
    fn remaining_span_min(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        files: u32,
        spacing: f64,
    ) -> f64 {
        let (arc, total) = {
            let f = form(core, world, fi);
            (
                f._route_s,
                f._route_len
                    .as_ref()
                    .and_then(|l| l.last().copied())
                    .unwrap_or(0.0),
            )
        };
        let cap = spacing * files as f64 + 96.0;
        let step = 16.0;
        let mut span_min = f64::INFINITY;
        let mut s = arc;
        while s <= total {
            let q = Battle::route_point(core, world, fi, s, 0);
            span_min = span_min.min(Self::span_dir(core, q.0, q.1, q.2, q.3, cap));
            s += step;
        }
        span_min
    }

    /// D31 law A: true when the REMAINING route (from the anchor's arc to the goal) is wide enough for the drawn stance
    fn remaining_wide(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        files: u32,
        spacing: f64,
        dep: f64,
    ) -> bool {
        let (route, lens, s_now, leg) = {
            let f = form(core, world, fi);
            (
                f._route.clone().unwrap_or_default(),
                f._route_len.clone().unwrap_or_default(),
                f._route_s,
                f.path_idx,
            )
        };
        if route.len() < 2 || lens.is_empty() {
            return true;
        }
        let body_r = tables::unit(form(core, world, fi).dominant).body_r;
        let cap = spacing * files as f64 + 96.0;
        let drawn = Self::width_of(files, spacing, body_r);
        let total = lens[lens.len() - 1];
        let step = (dep * 0.5).max(12.0);
        let mut span_min = f64::INFINITY;
        let mut s = s_now;
        while s <= total {
            let q = Battle::route_point(core, world, fi, s, leg);
            span_min = span_min.min(Self::span_at(core, q.0, q.1, cap));
            s += step;
        }
        span_min - 2.0 * cfg::NARROW_MARGIN >= drawn
    }

    /// D31 law A: the drawn stance's cross-section — the width the block presents when fully dressed
    fn width_of(files: u32, spacing: f64, body_r: f64) -> f64 {
        if files <= 1 {
            body_r * 2.0
        } else {
            (files as f64 - 1.0) * spacing + body_r * 2.0
        }
    }

    /// D33: the span ACROSS THE MARCH at a route point — walk the local across-route
    /// axis (+perp and −perp) until the tiles refuse.  An 8-direction MIN lies twice:
    /// on the open approach to a wall it reads the tiny distance to the wall face
    /// ahead (spurious full folds), and inside a skewed channel it reads the oblique
    /// crossing, not the slot's true width.  The route's own bearing is the truth —
    /// the block must fit across the line it will actually march.
    fn span_dir(core: &CoreState, px: f64, py: f64, ux: f64, uy: f64, cap: f64) -> f64 {
        let tt = |x: f64, y: f64| -> bool {
            let ti = core.field.cell_at(x, y);
            tables::TERRAIN[core.field.tiles[ti] as usize].passable
        };
        if !tt(px, py) {
            return 0.0;
        }
        let (pxax, pyax) = (-uy, ux);
        let st = 8.0;
        let mut run_p = 0.0f64;
        while run_p < cap {
            run_p += st;
            if !tt(px + pxax * run_p, py + pyax * run_p) {
                break;
            }
        }
        let mut run_m = 0.0f64;
        while run_m < cap {
            run_m += st;
            if !tt(px - pxax * run_m, py - pyax * run_m) {
                break;
            }
        }
        run_p + run_m
    }

    /// D31 law A: the tile-truth span at a point — the narrowest of the 8-direction walks (a diagonal channel's width only shows in a walk that cuts it, not one that runs down it)
    fn span_at(core: &CoreState, px: f64, py: f64, cap: f64) -> f64 {
        let tt = |x: f64, y: f64| -> bool {
            let ti = core.field.cell_at(x, y);
            tables::TERRAIN[core.field.tiles[ti] as usize].passable
        };
        if !tt(px, py) {
            return 0.0;
        }
        let st = 8.0;
        let mut best = f64::INFINITY;
        for k in 0..8usize {
            let ang = k as f64 * std::f64::consts::FRAC_PI_4;
            let (dx, dy) = (crate::v8_trig::cos(ang), crate::v8_trig::sin(ang));
            let mut run = 0.0f64;
            while run < cap {
                run += st;
                if !tt(px + dx * run, py + dy * run) {
                    break;
                }
            }
            let mut run2 = 0.0f64;
            while run2 < cap {
                run2 += st;
                if !tt(px - dx * run2, py - dy * run2) {
                    break;
                }
            }
            best = best.min(run + run2);
        }
        best
    }

    /// D31 law A: the march width COMMITS once per plan — walk the whole route, take the narrowest span, solve the minimal shape (the folds + the pitch), and hold it to arrival.  No per-tick solve, no oscillation; on replan the walk runs again.  The men dress for the corridor at the order (world-relative over the folded layout).
    pub fn commit_march_width(core: &mut CoreState, world: &mut World, fi: usize) {
        let (files, spacing, dep, _ranks, _lat_facing) = {
            let f = form(core, world, fi);
            (f.files, f.spacing, f.depth, f.lattice_ranks, f.lat_facing)
        };
        let (route, lens) = {
            let f = form(core, world, fi);
            (
                f._route.clone().unwrap_or_default(),
                f._route_len.clone().unwrap_or_default(),
            )
        };
        if route.len() < 2 || lens.is_empty() {
            return;
        }
        let body_r = tables::unit(form(core, world, fi).dominant).body_r;
        let min_pitch = body_r * 2.0 + 1.5;
        let cap = spacing * files as f64 + 96.0;
        let width = |cols: u32, p: f64| -> f64 {
            if cols <= 1 {
                body_r * 2.0
            } else {
                (cols as f64 - 1.0) * p + body_r * 2.0
            }
        };
        let total = lens[lens.len() - 1];
        let step = (dep * 0.5).max(12.0);
        // D33: the bend WHEELS the footprint onto the path (the nearest edge faces the travel), so across-path the block reads its FRONTAGE — the straight solve.  The mid-seam transient bulge is left to the clearance slide and the walk-pace wheel (SEAM_SLOW), not to a width tax that would fold the column past what the channel can hold.
        let mut need = f64::INFINITY;
        let mut s = 0.0f64;
        let dbg = std::env::var("NEED_DEBUG").as_deref() == Ok("1");
        while s <= total {
            let q = Battle::route_point(core, world, fi, s, 0);
            let span = Self::span_dir(core, q.0, q.1, q.2, q.3, cap);
            if dbg && span < 200.0 {
                println!(
                    "  NEED s={:.0} q=({:.0},{:.0}) dir=({:.2},{:.2}) span={:.0}",
                    s, q.0, q.1, q.2, q.3, span
                );
            }
            let allowed = (span - 2.0 * cfg::NARROW_MARGIN).max(0.0);
            need = need.min(allowed);
            s += step;
        }
        if dbg {
            let mut nf = 0u32;
            while files - nf > 1 && width(files - nf, min_pitch) > need {
                nf += 1;
            }
            let legs: Vec<String> = route
                .iter()
                .map(|p| format!("({:.0},{:.0})", p.0, p.1))
                .collect();
            println!(
                "  NEED -> need={:.0} files={} fold_target={} route={} legs[{}]",
                need,
                files,
                nf,
                route.len(),
                legs.join(" ")
            );
        }
        // the release window has fired (the march is landing) — never re-commit over the landing: a replan here would re-fold the block mid-dress
        {
            let f = form(core, world, fi);
            let landing = f.dest.is_some_and(|g| {
                ((f.anchor_x - g.0).powi(2) + (f.anchor_y - g.1).powi(2)).sqrt() < 150.0
            });
            if landing {
                return;
            }
        }
        let mut new_fold = 0u32;
        while files - new_fold > 1 && width(files - new_fold, min_pitch) > need {
            new_fold += 1;
        }
        let cols = files - new_fold;
        let pitch = if cols <= 1 {
            spacing
        } else {
            ((need - body_r * 2.0) / (cols as f64 - 1.0)).clamp(min_pitch, spacing)
        };
        // D31 law A: the fold count commits as a TARGET — the applied fold cascades toward it one settle-gated step at a time (smooth_corridor), so even a deep column forms by walking, not by re-shuffling at the order.  D33: the commitment is MONOTONE against replan churn — a replan may deepen the fold (a narrower threading seen), never relax it mid-march (the width relaxes only in the arrival release); each new fold count lands with its own pitch
        {
            let f = form_mut(core, world, fi);
            if new_fold >= f.narrow_fold_target {
                f.narrow_fold_target = new_fold;
                f.narrow_pitch = pitch;
            }
        }
    }

    fn drill_overlay(core: &mut CoreState, world: &mut World, fi: usize, dt: f64) {
        // in-flight gate: landed/unordered cohorts close and dress
        let (dest, ax_f, ay_f) = {
            let f = form(core, world, fi);
            (f.dest, f.anchor_x, f.anchor_y)
        };
        let in_flight = match dest {
            Some(d) => ((ax_f - d.0).powi(2) + (ay_f - d.1).powi(2)).sqrt() > 0.5,
            None => false,
        };
        let members = form(core, world, fi).members.clone();
        let spacing = form(core, world, fi).spacing;
        let body_r = tables::unit(form(core, world, fi).dominant).body_r;
        // a genuine passer: an other-formation man near one of our pressed men, whose formation is still far from its own destination
        let mut contested = false;
        if in_flight {
            let mut out: Vec<u32> = Vec::new();
            'men: for &mi in &members {
                let (mover_t, mx, my) = {
                    let m = mem(core, world, mi);
                    (m.mover_t, m.x, m.y)
                };
                if mover_t <= 0.0 {
                    continue;
                }
                core.grid
                    .query_circle(mx, my, body_r * 2.0 + spacing, &mut out);
                for &oid in &out {
                    let oi = oid as usize;
                    if oi >= core.members.len() {
                        continue;
                    }
                    let om_f = {
                        let om = mem(core, world, oi);
                        if om.dead || om.formation == fi {
                            continue;
                        }
                        om.formation
                    };
                    let (pf_dest, pf_ax, pf_ay) = {
                        let pf = form(core, world, om_f);
                        (pf.dest, pf.anchor_x, pf.anchor_y)
                    };
                    if pf_dest.is_some_and(|(dx, dy)| {
                        ((pf_ax - dx).powi(2) + (pf_ay - dy).powi(2)).sqrt() > spacing * 4.0
                    }) {
                        contested = true;
                        break 'men;
                    }
                }
            }
        }
        // the ramp: up under contest, down in the clear (a march, not a snap)
        {
            let f = form_mut(core, world, fi);
            f.drill_k = if contested {
                (f.drill_k + dt / 0.8).min(1.0)
            } else {
                (f.drill_k - dt / 1.2).max(0.0)
            };
        }
        let k = form(core, world, fi).drill_k;
        if k <= 0.0 {
            return;
        }
        // our side of the pair: the phase offset is keyed by the pair order — derive it from the nearest other-formation man again (cheap, and only used when k > 0, i.e. under or just after a contest)
        let mut side = 1.0;
        {
            let mut out: Vec<u32> = Vec::new();
            'side: for &mi in &members {
                let (mover_t, mx, my) = {
                    let m = mem(core, world, mi);
                    (m.mover_t, m.x, m.y)
                };
                if mover_t <= 0.0 {
                    continue;
                }
                core.grid
                    .query_circle(mx, my, body_r * 2.0 + spacing, &mut out);
                for &oid in &out {
                    let oi = oid as usize;
                    if oi >= core.members.len() {
                        continue;
                    }
                    let om_f = {
                        let om = mem(core, world, oi);
                        if om.dead || om.formation == fi {
                            continue;
                        }
                        om.formation
                    };
                    side = if fi < om_f { 1.0 } else { -1.0 };
                    break 'side;
                }
            }
        }
        let (ax, ay, facing, avx, avy, n) = {
            let f = form(core, world, fi);
            (
                f.anchor_x,
                f.anchor_y,
                f.facing,
                f.avx,
                f.avy,
                f.slots.len(),
            )
        };
        let fx = crate::v8_trig::cos(facing);
        let fy = crate::v8_trig::sin(facing);
        let px = -fy; // lateral axis (right of the facing)
        let py = fx;
        let scale = 1.0 + 0.6 * k; // pitch ×1.6 at full open
        let off = side * spacing * 0.8 * k; // half a place at open pitch
        let f = form_mut(core, world, fi);
        for s in f.slots.iter_mut().take(n) {
            let rx = s.x - ax;
            let ry = s.y - ay;
            let lat = rx * px + ry * py;
            let along = rx * fx + ry * fy;
            s.x = ax + px * (lat * scale + off) + fx * along;
            s.y = ay + py * (lat * scale + off) + fy * along;
            s.vx = avx;
            s.vy = avy;
        }
    }
}

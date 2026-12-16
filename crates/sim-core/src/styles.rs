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
        let (dest_set, avx, avy, cur_cant) = {
            let f = form(core, world, fi);
            (f.dest, f.avx, f.avy, f.narrow_cant)
        };
        if dest_set.is_none() {
            return; // standing: the ordered shape
        }
        // ---- D38 THE REACTIVE MARCH: the corridor machinery (the width commit, the fold cascade, the seam) is RETIRED — the reactive slot rules own the ground.  What remains is the stance law's engine side: the travel-bearing body facing (D28) and the march's engagement ramp (narrow_cant 0..1), which wheels the block's home lattice onto the line of march at a walk ----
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
        // D38: the seam latch retires with the bend — no per-row seam means nothing to hold
        {
            let f = form_mut(core, world, fi);
            f._seam_hold = 0.0;
            f._seam_live = false;
        }
    }

    /// D34: the turn-in window's span — the remaining route distance inside
    /// which the rank-by-rank turn-in may begin.  The block's own depth along
    /// the route (the folded interleave holds the same depth) plus a body
    /// length of runway.  Replaces D31's flat 150 px release check, which for
    /// a deep column opened while the block was still outside the goal
    /// stretch and for a shallow one opened inside it.
    pub fn bend_release_span(core: &CoreState, world: &World, fi: usize) -> f64 {
        let f = form(core, world, fi);
        let body_r = tables::unit(f.dominant).body_r;
        let cols = f.files.saturating_sub(f.narrow_fold).max(1);
        let ranks_now = f.slot_count.div_ceil(cols as usize) as f64;
        let min_row = body_r * 2.0 + 1.5;
        let row_dep = if f.narrow_fold > 0 {
            (f.depth * 0.5).max(min_row)
        } else {
            f.depth
        };
        ranks_now * row_dep + body_r * 4.0
    }

    /// D34r: true once the ANCHOR is within the turn-in span of the goal —
    /// the final stretch, where the bend holds its shape, the fold release
    /// completes, and the rank-by-rank turn-in runs.  Anchor-distance, never
    /// route arcs: a replan calls set_route, which resets the arcs to zero —
    /// the arc-based window flipped false on every replan and the sweep
    /// reset with it (the landing loop the user caught).
    pub fn in_turn_in_window(core: &CoreState, world: &World, fi: usize) -> bool {
        let f = form(core, world, fi);
        let Some(g) = f.dest else {
            return false;
        };
        ((f.anchor_x - g.0).powi(2) + (f.anchor_y - g.1).powi(2)).sqrt()
            < Self::bend_release_span(core, world, fi)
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
        let _total = lens.last().copied().unwrap_or(0.0);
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
            // the march bearing at this row's arc: the piecewise-linear field (D34 — mirrored from bend_slots)
            let (_, _, bearing) = Battle::march_bearing_at(core, world, fi, s, w);
            let off = crate::battle::norm_a(bearing - lat_facing);
            let quad = (off / std::f64::consts::FRAC_PI_2).round() * std::f64::consts::FRAC_PI_2;
            let mut cant = off - quad;
            if cant.abs() <= cfg::NARROW_STANCE_DEADBAND {
                cant = 0.0;
            }
            // D34r: the mirrored entry pivot (bend_slots') — a rank holds the drawn facing on the drawn line (s < 0) and swings across its first window on the road; the gate and the orders read see the same per-row law the placement applies
            let entry = (s / w).clamp(0.0, 1.0);
            cant *= g * entry;
            out.push(cant.to_degrees());
        }
        out
    }

    /// D33/D34: the span ACROSS THE MARCH at a route point, SIDES SEPARATE —
    /// the walk runs +perp and −perp from the route point until the tiles
    /// refuse.  An 8-direction MIN lies twice: on the open approach to a wall
    /// it reads the tiny distance to the wall face ahead (spurious full
    /// folds), and inside a skewed channel it reads the oblique crossing, not
    /// the slot's true width; and the old SUMMED span let a rock hard against
    /// one side pass the width check whenever the other side was open — the
    /// user's scraped-off edge files.  The route's own bearing is the truth —
    /// the block must fit across the line it will actually march, on BOTH
    /// sides.  D34 honesty: the step that landed inside the wall is not room —
    /// a wall-stopped run gives back the walk's quantisation.
    pub(crate) fn span_sides(
        core: &CoreState,
        px: f64,
        py: f64,
        ux: f64,
        uy: f64,
        cap: f64,
    ) -> (f64, f64) {
        // D36: OFF-MAP IS A WALL — cell_at clamps to the map, so the old walk read the edge tile forever and the border read as open ground: the commit never folded for the field's edge and the block bunched on it
        let tt = |x: f64, y: f64| -> bool {
            if x < 0.0 || y < 0.0 || x >= core.field.w || y >= core.field.h {
                return false;
            }
            let ti = core.field.cell_at(x, y);
            tables::TERRAIN[core.field.tiles[ti] as usize].passable
        };
        if !tt(px, py) {
            return (0.0, 0.0);
        }
        let (pxax, pyax) = (-uy, ux);
        let st = 8.0;
        let mut run_p = 0.0f64;
        while run_p < cap {
            run_p += st;
            if !tt(px + pxax * run_p, py + pyax * run_p) {
                run_p -= st;
                break;
            }
        }
        let mut run_m = 0.0f64;
        while run_m < cap {
            run_m += st;
            if !tt(px - pxax * run_m, py - pyax * run_m) {
                run_m -= st;
                break;
            }
        }
        (run_p, run_m)
    }

    /// D38 RETIRED (kept for reference, never called — the reactive march replaced prediction): the march width COMMITS once per plan — walk the whole route, take the narrowest span, solve the minimal shape (the folds + the pitch), and hold it to arrival.  No per-tick solve, no oscillation; on replan the walk runs again.  The men dress for the corridor at the order (world-relative over the folded layout).
    #[allow(dead_code)]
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
        // D37: the centering offsets — one per sample, +toward the route's own right: the shift that equalises the two sides (the drill answer to an off-centre gap: the column centres itself in it, and the shallow side's files stop scraping the wall); with the block centred, the gap's honest capacity is the SUM of the sides.  The vertex skip is REPLACED by the two-leg max probe below (D37): across a vertex the block never presents the mushed local bearing — both adjacent legs get their own probe and the wider read wins, so the corner's wall-face read (the 17 px that once folded a column to one file) never prices the commit, and the gap's own samples always measure
        let win = (files as f64 * spacing * cfg::BEND_BLEND_FRONT).min(dep * 2.0);
        let verts: Vec<f64> = lens[1..lens.len().saturating_sub(1)].to_vec();
        let step_c = step;
        // D34r: the centering FENCE — the shift applies only in a genuine channel (BOTH sides wall-stopped under the probe cap) and never past half a frontage; the old fence-less shift equalised the sides wherever one ran open — a wall left and field right lunged the block ~100 px sideways, off the route line the A* had cleared, placing slot targets in rock and water and weaving the whole march (the boulders and channel reports)
        let hw = files as f64 * spacing * 0.5;
        let mut offs: Vec<f64> = Vec::new();
        while s <= total {
            let q = Battle::route_point(core, world, fi, s, 0);
            let (mut rp, mut rm) = Self::span_sides(core, q.0, q.1, q.2, q.3, cap);
            let mut span = rp + rm;
            let mut walled = rp < cap && rm < cap;
            let mut off = if walled {
                ((rp - rm) * 0.5).clamp(-hw, hw)
            } else {
                0.0
            };
            offs.push(off);
            let near_vertex = verts.iter().any(|v| (s - v).abs() < win);
            // D37: the TWO-LEG MAX PROBE replaces the vertex skip.  Skipping let a gap's entrance and exit vertices swallow the whole passage — GAP-NARROW's narrowest samples never measured and the commit folded a quarter instead of most of the block.  Near a vertex the block never presents the mushed local bearing: both adjacent legs get their own probe and the WIDER read wins (never the corner's wall-face read, never a skipped sample).
            if near_vertex && !route.is_empty() {
                let mut best_arc = verts[0];
                let mut bi = 0usize;
                for (vi, &va) in verts.iter().enumerate() {
                    if (s - va).abs() < (s - best_arc).abs() {
                        best_arc = va;
                        bi = vi;
                    }
                }
                let kv = bi + 1; // the vertex's route index
                if kv + 1 < route.len() {
                    for dir in [
                        (route[kv].0 - route[kv - 1].0, route[kv].1 - route[kv - 1].1),
                        (route[kv + 1].0 - route[kv].0, route[kv + 1].1 - route[kv].1),
                    ] {
                        let l = (dir.0 * dir.0 + dir.1 * dir.1).sqrt();
                        if l < 1e-6 {
                            continue;
                        }
                        let (dx, dy) = (dir.0 / l, dir.1 / l);
                        let (p2, m2) = Self::span_sides(core, q.0, q.1, dx, dy, cap);
                        if p2 + m2 > span {
                            span = p2 + m2;
                            rp = p2;
                            rm = m2;
                        }
                    }
                    walled = rp < cap && rm < cap;
                    off = if walled {
                        ((rp - rm) * 0.5).clamp(-hw, hw)
                    } else {
                        0.0
                    };
                }
            }
            if dbg && span < 200.0 {
                println!(
                    "  NEED s={:.0} q=({:.0},{:.0}) dir=({:.2},{:.2}) span={:.0} (+{:.0}/-{:.0} off {:.0}){}",
                    s,
                    q.0,
                    q.1,
                    q.2,
                    q.3,
                    span,
                    rp,
                    rm,
                    off,
                    if near_vertex { " (vertex)" } else { "" }
                );
            }
            let allowed = (span - 2.0 * cfg::NARROW_MARGIN).max(0.0);
            need = need.min(allowed);
            s += step_c;
        }
        {
            let f = form_mut(core, world, fi);
            f._lat_off = Some((step_c, offs));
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
        // the turn-in window has fired (the march is landing) — never re-commit over the landing: a replan here would re-fold the block mid-dress
        if Self::in_turn_in_window(core, world, fi) {
            return;
        }
        // D36: the solve iterates to a TRUE fit — fold, solve the pitch, and check the shape the block will actually wear.  The old loop folded until the MIN-PITCH width fit, then solved the pitch — but the solved pitch clamps at min_pitch from below only, and the real width at the solved pitch could still exceed the need: at L3/L4's file counts the block committed a shape wider than the gap (the right shoulder in the mountain).
        let mut solve: Option<(u32, f64)> = None; // (fold, pitch)
        for nf in 0..files.saturating_sub(1) {
            let c = files - nf;
            let p = ((need - body_r * 2.0) / (c as f64 - 1.0)).clamp(min_pitch, spacing);
            if width(c, p) <= need {
                solve = Some((nf, p));
                break;
            }
        }
        let (new_fold, pitch) = solve.unwrap_or((files.saturating_sub(1), spacing));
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

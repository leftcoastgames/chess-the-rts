//! styles.rs
//! Produces: the movement-style dial (D27/D28) — seven slot-target laws pitting RTS movement doctrines against one another on the SAME engine (anchor march, routes, arrive laws, hard contacts shared; only where a man's target says he should be differs): BASE, SWARM (the retired law, kept as the exhibit), GOVERNED, YIELD, DRILL, GOVERNED+DRILL, and SMOOTH (D28 — the candidate paradigm: YIELD's laws under the governor, with world-relative slot assignment and the march-frame road; see lattice.rs and passage.rs).  Deterministic and state-light, so a benchmark difference is attributable to the slot law alone.  The full doctrine lives in docs/design/movement_styles.md.
//! Consumes: battle.rs (slots, anchors, members, the per-formation creeps and ramps), passage.rs (P16 — carried by YIELD/DRILL/GOVDRILL/SMOOTH), sim-data (the ONE table).  The dial rides update_anchor's slot-target hook; the view switches it through the bridge's set_style.

use crate::battle::{Battle, CoreState, Slot, form, form_mut, mem};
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
        Self::style_governed(core, world, fi);
        Self::yield_step(core, world, fi);
        Self::passage_of_lines(core, world, fi, dt);
    }

    /// DRILL's interleave pass, RAMPED.  While IN FLIGHT a GENUINE PASSER
    /// (an other-formation press still far from its own destination)
    /// contests us, `drill_k` rises toward 1 at 1/0.8 s⁻¹; when the contest
    /// clears it decays at 1/1.2 s⁻¹ — the ranks open and close as a march,
    /// never a snap, so the men glide with their places instead of chasing
    /// jumping targets.  At full open the lattice is pitch ×1.6 laterally
    /// about the anchor with a half-place phase offset (the pair's two
    /// cohorts take OPPOSITE sides — the pair-order key, stable and
    /// deterministic).  Internal squeeze (same formation) and co-settling
    /// neighbors never open ranks; a landed cohort always closes.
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

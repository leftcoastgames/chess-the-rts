//! charge.rs
//! Produces: the cavalry charge doctrine (plan 04 slice 6, plan 03 §9, D53) — the attack order IS the charge: the RunUp standoff walk (the arrival zeroes the momentum purse and the effective run-up), the Pass (the gallop through the target block — the movement pass reads the phase for the gallop and accrues `charge_dist`, the effective px the contacts pass scales the rider's mass by), the auto-cycle to the next standoff on a clear bearing, and the Pursue (the broken target's men run down at the vulnerable rate).  No new rng: every bearing comes from a deterministic ray-walk over the field — courses never arm cav attack orders, so courses no-op through the doctrine untouched (the neutrality contract, plan 04 §5).
//! Consumes: battle.rs (Battle, CoreState, ChargePhase, MoraleState, Formation, form, form_mut, mem, mem_mut), combat.rs (living_centroid), field.rs, sim-data (cfg).

use crate::battle::{
    Battle, ChargePhase, CoreState, Formation, MoraleState, form, form_mut, mem, mem_mut,
};
use crate::combat::living_centroid;
use crate::field::Field;
use bevy_ecs::world::World;
use sim_data::config::cfg;

/// The anchor is close enough to its dest that the phase advances (the standoff's and the overshoot's landing eps).
fn landed(f: &Formation) -> bool {
    f.dest
        .map(|d| ((f.anchor_x - d.0).powi(2) + (f.anchor_y - d.1).powi(2)).sqrt() < 24.0)
        .unwrap_or(true)
}

/// The longest clear ray from `from` across the 8 bearings around `base_a`, walked in 16 px steps over passable, rider-clear ground up to `cap` — the flee chooser's walk, re-aimed.  A short ray is a confined charge (the weak pass, plan 03 §9); under the trapped floor there is no charge.
fn clearest_ray(field: &Field, from: (f64, f64), base_a: f64, cap: f64) -> ((f64, f64), f64) {
    let (mut best_x, mut best_y, mut best_len) = (base_a.cos(), base_a.sin(), -1.0f64);
    for k in 0..8 {
        let a = base_a + k as f64 * (std::f64::consts::PI / 4.0);
        let (dx, dy) = (a.cos(), a.sin());
        let mut len = 0.0f64;
        while len < cap {
            let step = (len + 16.0).min(cap);
            let (px, py) = (from.0 + dx * step, from.1 + dy * step);
            if !field.passable(px, py) || field.clearance_at(px, py) < cfg::MEMBER_R * 0.8 {
                break;
            }
            len = step;
        }
        if len > best_len {
            best_len = len;
            best_x = dx;
            best_y = dy;
        }
    }
    ((best_x, best_y), best_len)
}

impl Battle {
    /// The cav formation's charge doctrine — the anchor's attack-order block hands cav here instead of the melee law (slice 6).  Writes the phase and the dest; the gallop and the run-up accrual are the movement pass's reads.
    pub fn charge_doctrine(core: &mut CoreState, world: &mut World, fi: usize) {
        let (phase, target, state, ax, ay) = {
            let f = form(core, world, fi);
            (
                f.charge_phase,
                f.attack_target,
                f.state,
                f.anchor_x,
                f.anchor_y,
            )
        };
        // a broken battery flees like anything else; no order, no charge
        if state != MoraleState::Steady {
            form_mut(core, world, fi).charge_phase = ChargePhase::Hold;
            return;
        }
        let Some(tfi) = target else {
            form_mut(core, world, fi).charge_phase = ChargePhase::Hold;
            return;
        };
        let (t_living, t_routing, t_anchor, t_rout) = {
            let t = form(core, world, tfi);
            let living = !t.removed && t.members.iter().any(|&mi| !mem(core, world, mi).dead);
            (
                living,
                t.state == MoraleState::Routing,
                (t.anchor_x, t.anchor_y),
                (t.rout_x, t.rout_y),
            )
        };
        // the pursuit ended — the anchor block's own hygiene clears the order
        if !t_living {
            form_mut(core, world, fi).charge_phase = ChargePhase::Hold;
            return;
        }
        // the broken target: the men run — dest tracks the flee projection, no fresh charges on a rout
        if t_routing {
            let f = form_mut(core, world, fi);
            f.charge_phase = ChargePhase::Pursue;
            f.dest = Some((t_anchor.0 + t_rout.0 * 320.0, t_anchor.1 + t_rout.1 * 320.0));
            return;
        }
        let Some((cx, cy)) = living_centroid(core, world, tfi) else {
            form_mut(core, world, fi).charge_phase = ChargePhase::Hold;
            return;
        };
        match phase {
            ChargePhase::Hold => {
                // raise the charge: the standoff walk on the clearest bearing through our side
                let base_a = (ay - cy).atan2(ax - cx);
                let ((dx, dy), len) =
                    clearest_ray(&core.field, (cx, cy), base_a, cfg::CHARGE_RUNUP);
                if len < cfg::FLEE_MIN_CLEAR {
                    return; // boxed in — no room to cycle, no charge
                }
                let f = form_mut(core, world, fi);
                f.charge_phase = ChargePhase::RunUp;
                f.dest = Some((cx + dx * len, cy + dy * len));
            }
            ChargePhase::RunUp => {
                if !landed(form(core, world, fi)) {
                    return; // walking the standoff
                }
                // the fresh run-up: the purse restores, the accrual zeroes — then gallop
                let members = form(core, world, fi).members.clone();
                for &mi in &members {
                    if !mem(core, world, mi).dead {
                        let m = mem_mut(core, world, mi);
                        m.blows = 0;
                        m.charge_dist = 0.0;
                    }
                }
                // the pass bearing: from the standoff through the target's heart, out the far side
                let (sx, sy) = {
                    let f = form(core, world, fi);
                    (f.anchor_x, f.anchor_y)
                };
                let pass_a = (cy - sy).atan2(cx - sx);
                let depth = form(core, world, tfi).bound_radius + 120.0;
                let f = form_mut(core, world, fi);
                f.charge_phase = ChargePhase::Pass;
                f.dest = Some((cx + pass_a.cos() * depth, cy + pass_a.sin() * depth));
                // the pass flies the DIRECT line: drop the route the walk arrived on — the planner would cost-shop the detour around rough ground, and a charge goes through (slice 6).  The pending flag dies with the route: the march's hold-for-route gate reads it, and nothing replans a direct pass
                f.path = None;
                f._route = None;
                f._path_key = None;
                f._replan = false;
                f._plan_pending = false;
            }
            ChargePhase::Pass => {
                if !landed(form(core, world, fi)) {
                    return; // mid-pass — the dest is the overshoot, the movement pass drives
                }
                // out the far side: cycle to the next standoff (the wheel is the walk)
                form_mut(core, world, fi).charge_phase = ChargePhase::RunUp;
                let base_a = (ay - cy).atan2(ax - cx);
                let ((dx, dy), len) =
                    clearest_ray(&core.field, (cx, cy), base_a, cfg::CHARGE_RUNUP);
                if len >= cfg::FLEE_MIN_CLEAR {
                    form_mut(core, world, fi).dest = Some((cx + dx * len, cy + dy * len));
                } else {
                    form_mut(core, world, fi).dest = None; // boxed in past the block — hold here
                }
            }
            // the target un-broke is impossible (no in-field recovery) — the safe read is a fresh charge
            ChargePhase::Pursue => {
                form_mut(core, world, fi).charge_phase = ChargePhase::Hold;
            }
        }
    }
}

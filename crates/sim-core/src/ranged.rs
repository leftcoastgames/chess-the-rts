//! ranged.rs
//! Produces: bishop volley fire (plan 04 slice 5, plan 03 §8) — the battery's rank-rotation volleys: the front rank's loaded men cast K-25 rays (CONE_NOISE spread, own ranks never block, friendly screens eat the ray unless the barrel stands on a hill), each touch presses the struck cohort as one event capped VOLLEY_PRESS (the D53-shock shape), and a maxed meter breaks the target by the melee door.  Every roll draws core.rng — courses never put bishops on live attack targets in range, so courses draw nothing (the neutrality contract, plan 04 §5).
//! Consumes: battle.rs (Battle, CoreState, MoraleState, form, form_mut, mem, mem_mut), grid.rs, field.rs, combat.rs (living_centroid, break_cohort, press_cap, fatigue_mult), sim-data (cfg, tables).

use crate::battle::{Battle, CoreState, MoraleState, form, form_mut, mem, mem_mut};
use crate::combat::{break_cohort, living_centroid, press_cap, refresh_press};
use bevy_ecs::world::World;
use sim_data::config::cfg;
use sim_data::tables;
use std::collections::HashMap;

impl Battle {
    /// pipeline phase 4's ranged slot (plan 04 §3, slice 5) — the batteries
    /// volley.  An engaged battery swings at melee grade instead (the melee
    /// loop's own roll); a battery without a live attack target, with the
    /// target out of range, or Routing holds.
    pub fn volley_phase(core: &mut CoreState, world: &mut World) {
        let n = core.formations.len();
        for fi in 0..n {
            let (removed, contact, state, members, tkey, target) = {
                let f = form(core, world, fi);
                let tkey = f
                    .members
                    .first()
                    .map(|&mi| mem(core, world, mi).type_key)
                    .unwrap_or("");
                (
                    f.removed,
                    f.contact,
                    f.state,
                    f.members.clone(),
                    tkey,
                    f.attack_target,
                )
            };
            if removed || contact || state != MoraleState::Steady || members.is_empty() {
                continue;
            }
            let t = tables::unit(tkey);
            if !t.ranged {
                continue;
            }
            let Some(tfi) = target else {
                continue;
            };
            let tt = form(core, world, tfi);
            if tt.removed {
                continue;
            }
            let Some((tx, ty)) = living_centroid(core, world, tfi) else {
                continue;
            };
            let f0 = form(core, world, fi);
            if ((f0.anchor_x - tx).powi(2) + (f0.anchor_y - ty).powi(2)).sqrt() > t.range {
                continue; // out of range: the pursuit holds the battery at 0.8×
            }
            let Some((bcx, bcy)) = living_centroid(core, world, fi) else {
                continue;
            };
            // the aiming axis (the battery's centroid → the target centroid)
            let axis = (tx - bcx, ty - bcy);
            let axis_len = (axis.0 * axis.0 + axis.1 * axis.1).sqrt();
            let (ux, uy) = (axis.0 / axis_len, axis.1 / axis_len);
            // the loaded men, projected on the axis: the front rank is the target-facing cluster (within 2×MEMBER_R of the deepest projection); own ranks never block — the rotation keeps fresh men forward for protection
            let mut loaded: Vec<(usize, f64)> = Vec::new();
            for &mi in &members {
                let m = mem(core, world, mi);
                if m.dead || core.time < m.reload_t {
                    continue;
                }
                let d = (m.x - bcx) * ux + (m.y - bcy) * uy;
                loaded.push((mi, d));
            }
            if loaded.is_empty() {
                continue;
            }
            loaded.sort_by(|a, b| b.1.total_cmp(&a.1)); // the deepest projection first = the front
            let front_d = loaded[0].1;
            let front: Vec<usize> = loaded
                .iter()
                .take_while(|(_, d)| front_d - *d <= cfg::MEMBER_R * 2.0)
                .map(|(mi, _)| *mi)
                .collect();
            // the volley: one ray per barrel
            let mut ledger: HashMap<usize, usize> = HashMap::new();
            for &mi in &front {
                let touched = Self::cast_ray(core, world, fi, mi, (tx, ty));
                *ledger.entry(touched).or_insert(0) += 1;
            }
            // the ledger: the touches press the struck cohorts as one event, capped VOLLEY_PRESS (plan 03 §8); a maxed meter breaks by the melee door (plan 04 §4d)
            for (ofi, touches) in ledger {
                let press = (touches as f64).min(cfg::VOLLEY_PRESS);
                let alive = form(core, world, ofi)
                    .members
                    .iter()
                    .filter(|&&mi| !mem(core, world, mi).dead)
                    .count();
                {
                    let f = form_mut(core, world, ofi);
                    refresh_press(f, core.time);
                    f.pressure = (f.pressure + press).min(press_cap(f.nominal, alive, 0));
                }
                let crossed = {
                    let f = form(core, world, ofi);
                    f.state == MoraleState::Steady && f.pressure >= press_cap(f.nominal, alive, 0)
                };
                if crossed {
                    break_cohort(core, world, ofi, Some(fi));
                }
            }
            // the rotation: the fired front-rank men trade slots with the deepest-rank loaded men (plan 03 §8 — the front discharges, cycles to the back)
            let back: Vec<usize> = loaded
                .iter()
                .rev()
                .filter(|(mi, _)| !front.contains(mi))
                .map(|(mi, _)| *mi)
                .collect();
            for (k, &fired) in front.iter().enumerate() {
                if let Some(&bi) = back.get(k) {
                    let ws = mem(core, world, fired).slot;
                    let bs = mem(core, world, bi).slot;
                    mem_mut(core, world, fired).slot = bs;
                    mem_mut(core, world, bi).slot = ws;
                }
            }
        }
    }

    /// One barrel's ray: the aim = the target centroid plus CONE_NOISE of
    /// angular noise, walked in RAY_STEP to the type's range.  The first
    /// body the ray touches takes the K roll — the battery's own ranks
    /// never block; a friendly screen eats the ray unless the barrel stands
    /// on a hill (the 8f ruling).  Returns the touched man's cohort index
    /// (the battery's own index when the ray found only ground/sky).
    fn cast_ray(
        core: &mut CoreState,
        world: &mut World,
        bfi: usize,
        mi: usize,
        target: (f64, f64),
    ) -> usize {
        let (m0, hill) = {
            let m = mem(core, world, mi);
            (m.clone(), core.field.on_hill(m.x, m.y))
        };
        let t = tables::unit(m0.type_key);
        let base = (target.1 - m0.y).atan2(target.0 - m0.x);
        let noise = (core.rng.f64() - 0.5) * 2.0 * cfg::CONE_NOISE_DEG.to_radians();
        let a = base + noise;
        let (dx, dy) = (a.cos(), a.sin());
        let mut touched = bfi; // the own-cohort sentinel: the ray found no body
        let mut ids: Vec<u32> = Vec::new();
        let mut step = cfg::RAY_STEP;
        while step <= t.range && touched == bfi {
            let (px, py) = (m0.x + dx * step, m0.y + dy * step);
            ids.clear();
            core.grid.query_circle(px, py, 9.0, &mut ids);
            for &id in &ids {
                let j = id as usize;
                if j == mi {
                    continue;
                }
                let o = mem(core, world, j);
                if o.dead {
                    continue;
                }
                let ddx = o.x - px;
                let ddy = o.y - py;
                let br = tables::unit(o.type_key).body_r;
                if ddx * ddx + ddy * ddy > br * br {
                    continue;
                }
                let ofi = o.formation;
                if ofi == bfi {
                    continue; // the battery's own ranks never block
                }
                if form(core, world, ofi).army == form(core, world, bfi).army && hill {
                    continue; // the high ground clears friendly screens (8f)
                }
                touched = ofi;
                // the K roll: bullets don't care who they hit
                let killed = core.rng.f64() < cfg::BULLET_K;
                if killed {
                    let m = mem_mut(core, world, j);
                    m.dead = true;
                    m.in_contact = false;
                    let a = mem_mut(core, world, mi);
                    a.kills += 1;
                    a.vet = (a.kills >> 1).min(3);
                    a.fatigue_cap = cfg::FATIGUE_BASE + cfg::FATIGUE_PER_VET * a.vet as f64;
                }
                break;
            }
            step += cfg::RAY_STEP;
        }
        // the shot's price: the fatigue and the reload clock (on the speed curve)
        let m = mem_mut(core, world, mi);
        m.fatigue = (m.fatigue - cfg::SHOT_FATIGUE).max(0.0);
        m.reload_t = core.time + cfg::BISHOP_RELOAD / fatigue_mult(m);
        m.flash_t = 0.3;
        touched
    }
}

/// The fatigue speed multiplier for a bare member reference (the ranged
/// crate's read of the curve — combat.rs owns the definition).
fn fatigue_mult(m: &crate::battle::Member) -> f64 {
    crate::combat::fatigue_mult(m)
}

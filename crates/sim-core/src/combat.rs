//! combat.rs
//! Produces: the pressure combat model's engine — phase 4 (target acquisition and the blows: the to-hit composition, the per-cohort pressure gauge, the small kill roll) and phase 6 (the deaths cleanup) — design 01 (revision 3) under the D39–D45 rulings; momentum and charges are 03c, the break 03d, morale 03e, projectiles 03f.
//! Consumes: battle.rs (the accessors), grid.rs, sim-data (the ONE table).

#![allow(clippy::needless_range_loop)] // the O(F²) pair pass indexes the gap table by both ends (the lattice.rs precedent)

use crate::battle::{Battle, CoreState, MoraleState, form, form_mut, mem, mem_mut};
use bevy_ecs::world::World;
use sim_data::config::cfg;
use sim_data::tables;

impl Battle {
    /// phase 4 — the formation reads (enemy_gap, the contact hold, the gauge's recovery), then the blows in battle order (§6.6).
    pub fn attacks_phase(core: &mut CoreState, world: &mut World, dt: f64) {
        let nf = core.formations.len();
        // D41: the pressure capacity is the cohort's — Σ per-man capacity of the live members, fresh each tick (the capacity shrinks as men fall)
        for fi in 0..nf {
            let mut pc = 0.0f64;
            {
                let f = form(core, world, fi);
                for &mi in &f.members {
                    pc += f64::from(tables::unit(mem(core, world, mi).type_key).hp);
                }
            }
            form_mut(core, world, fi).pressure_capacity = pc;
        }
        // enemy_gap — the edge-to-edge distance to the nearest enemy formation (03b's acquisition gate), O(F²) over the anchors
        let mut gaps = vec![9999.0f64; nf];
        for fi in 0..nf {
            let (ax, ay, ar, army_a, rem_a) = {
                let f = form(core, world, fi);
                (f.anchor_x, f.anchor_y, f.bound_radius, f.army, f.removed)
            };
            if rem_a {
                continue;
            }
            for oj in (fi + 1)..nf {
                let (bx, by, br, army_b, rem_b) = {
                    let f = form(core, world, oj);
                    (f.anchor_x, f.anchor_y, f.bound_radius, f.army, f.removed)
                };
                if rem_b || army_a == army_b {
                    continue;
                }
                let d = (((ax - bx) * (ax - bx) + (ay - by) * (ay - by)).sqrt() - ar - br).max(0.0);
                gaps[fi] = gaps[fi].min(d);
                gaps[oj] = gaps[oj].min(d);
            }
        }
        let mut any_enemy = false;
        for fi in 0..nf {
            let f = form_mut(core, world, fi);
            if f.removed {
                f.enemy_gap = 9999.0;
                continue;
            }
            if gaps[fi] < 9999.0 {
                any_enemy = true;
            }
            f.enemy_gap = gaps[fi];
            f.pressure = f.pressure.min(f.pressure_capacity);
            // the contact hold decays; a blow refreshes it (PRESS_HOLD_T)
            f.in_contact_t = (f.in_contact_t - dt).max(0.0);
            // canon 01 §2: a unit pulled off the fight recovers its gauge
            if f.in_contact_t == 0.0 && f.pressure > 0.0 {
                f.pressure = (f.pressure - cfg::PRESS_RECOVER * f.pressure_capacity * dt).max(0.0);
            }
        }
        if !any_enemy {
            return; // one-army battles (the courses): no targets exist, nothing to roll
        }
        // the blows — members in battle order; the slow-field snapshots follow the contacts pattern
        let n = core.members.len();
        let mut dead_of = vec![false; n];
        let mut f_of = vec![0usize; n];
        for i in 0..n {
            let m = mem(core, world, i);
            dead_of[i] = m.dead;
            f_of[i] = m.formation;
        }
        let mut army_of = vec![0usize; nf];
        let mut removed_of = vec![false; nf];
        for fi in 0..nf {
            let f = form(core, world, fi);
            army_of[fi] = f.army;
            removed_of[fi] = f.removed;
        }
        let mut out: Vec<usize> = Vec::new();
        for mi in 0..n {
            if dead_of[mi] {
                continue;
            }
            let (charging, acquire_off) = {
                let m = mem(core, world, mi);
                (m.charging, m.acquire_off)
            };
            if charging {
                continue; // the trample owns a charging man's blows (03c)
            }
            // cd always ticks first (03b 324)
            mem_mut(core, world, mi).cd -= dt;
            let fi = f_of[mi];
            if form(core, world, fi).state == MoraleState::Routing {
                continue; // a fleeing man rolls no blows (03e owns his exit)
            }
            // target hygiene (03b 329-339): drop the far, refresh the better on the 30-window
            let mut target = mem(core, world, mi).target;
            if let Some(ti) = target {
                let (mx, my) = {
                    let m = mem(core, world, mi);
                    (m.x, m.y)
                };
                let (tx, ty) = {
                    let t = mem(core, world, ti);
                    (t.x, t.y)
                };
                let dd2 = (mx - tx) * (mx - tx) + (my - ty) * (my - ty);
                let t_melee = tables::unit(mem(core, world, mi).type_key).melee;
                // the JS drop ranges: melee 260, ranged range × 1.3 (the hill read rides 03f)
                let drop_r = if t_melee {
                    260.0
                } else {
                    tables::unit(mem(core, world, mi).type_key).range * 1.3
                };
                if dd2 > drop_r * drop_r {
                    mem_mut(core, world, mi).target = None;
                    target = None;
                }
                if target.is_some()
                    && (core.tick + u64::from(acquire_off)).is_multiple_of(30)
                    && let Some(b) =
                        Battle::acquire(core, world, mi, &dead_of, &f_of, &army_of, &mut out)
                    && b != ti
                {
                    mem_mut(core, world, mi).target = Some(b);
                    target = Some(b);
                }
            }
            if target.is_none() && (core.tick + u64::from(acquire_off)).is_multiple_of(8) {
                let got = Battle::acquire(core, world, mi, &dead_of, &f_of, &army_of, &mut out);
                mem_mut(core, world, mi).target = got;
                target = got;
            }
            let Some(ti) = target else { continue };
            if dead_of[ti] || removed_of[f_of[ti]] {
                mem_mut(core, world, mi).target = None;
                continue;
            }
            if mem(core, world, mi).cd > 0.0 {
                continue;
            }
            let (mx, my) = {
                let m = mem(core, world, mi);
                (m.x, m.y)
            };
            let (tx, ty) = {
                let t = mem(core, world, ti);
                (t.x, t.y)
            };
            let d = ((mx - tx) * (mx - tx) + (my - ty) * (my - ty)).sqrt();
            let at = tables::unit(mem(core, world, mi).type_key);
            if at.melee && d <= at.range {
                Battle::melee_blow(core, world, mi, ti);
            }
            // ranged fire — plan 03f (the bishop's arquebus idles until the ranged slice)
        }
    }

    /// 03b acquire — the nearest enemy member within reach, grid order; the attack-order preference reads `attack_target` (set by the attack-order leg, 03c — nothing sets it yet).
    fn acquire(
        core: &CoreState,
        world: &World,
        mi: usize,
        dead_of: &[bool],
        f_of: &[usize],
        army_of: &[usize],
        out: &mut Vec<usize>,
    ) -> Option<usize> {
        let (mx, my) = {
            let m = mem(core, world, mi);
            (m.x, m.y)
        };
        let mfi = f_of[mi];
        let t = tables::unit(mem(core, world, mi).type_key);
        let r = if t.melee { cfg::ACQUIRE_R } else { t.range };
        if form(core, world, mfi).enemy_gap > r + 80.0 {
            return None; // nobody close enough to bother (03b acquire's gate)
        }
        // the attack-order preference first (03c sets it; None everywhere in 03a)
        let want = form(core, world, mfi).attack_target;
        if let Some(w) = want
            && !form(core, world, w).removed
            && !form(core, world, w).members.is_empty()
        {
            core.grid.query_ordered(
                mx,
                my,
                r,
                &mut |id| {
                    if dead_of[id as usize] || f_of[id as usize] != w {
                        return None;
                    }
                    let m = world.get::<crate::battle::Member>(core.members[id as usize])?;
                    Some((m.x, m.y))
                },
                out,
            );
            if let Some(b) = nearest(core, world, mx, my, out) {
                return Some(b);
            }
        }
        core.grid.query_ordered(
            mx,
            my,
            r,
            &mut |id| {
                if dead_of[id as usize] || army_of[f_of[id as usize]] == army_of[mfi] {
                    return None;
                }
                let m = world.get::<crate::battle::Member>(core.members[id as usize])?;
                Some((m.x, m.y))
            },
            out,
        );
        nearest(core, world, mx, my, out)
    }

    /// The blow (03b meleeAttack under D40/D41/D44): the to-hit composition, the pressure landing on the target cohort, the small kill roll.  The JS's flank/shock/morale block and the wavering/inspiration terms retire (canon 01 §4, D43); the stamina term on cadence is gone with stamina (01 §1).
    fn melee_blow(core: &mut CoreState, world: &mut World, mi: usize, ti: usize) {
        if mem(core, world, ti).dead {
            return; // the JS damage() guard — a second attacker in the same tick
        }
        let (a_fi, d_fi) = {
            let ma = mem(core, world, mi);
            let md = mem(core, world, ti);
            (ma.formation, md.formation)
        };
        // the in-contact refresh on both cohorts (03b meleeAttack's first line)
        form_mut(core, world, a_fi).in_contact_t = cfg::PRESS_HOLD_T;
        form_mut(core, world, d_fi).in_contact_t = cfg::PRESS_HOLD_T;
        let (a_key, d_key, vet_a, vet_d) = {
            let ma = mem(core, world, mi);
            let md = mem(core, world, ti);
            (ma.type_key, md.type_key, ma.vet, md.vet)
        };
        let at = tables::unit(a_key);
        let dtp = tables::unit(d_key);
        // the to-hit composition (canon 01 §1): acc + the vet edge, scaled by the cohesion bands — the club only (cavalry excluded, 01 §4)
        let (coh_a, coh_d) = {
            let fa = form(core, world, a_fi);
            let fd = form(core, world, d_fi);
            (
                if at.cavalry {
                    1.0
                } else {
                    tables::coh_mul(fa.cohesion)
                },
                if dtp.cavalry {
                    1.0
                } else {
                    1.0 / tables::coh_mul(fd.cohesion)
                },
            )
        };
        let acc = ((at.acc + cfg::VET_HIT * (vet_a as f64 - vet_d as f64)) * coh_a * coh_d)
            .clamp(cfg::MIN_ACC, cfg::MAX_ACC);
        // the cadence: steady, weight/weapon derived (D44) — no stamina term
        mem_mut(core, world, mi).cd = tables::cadence(at);
        // the roll — every combat roll draws the one seeded Mulberry32 in battle-member order (D45)
        if core.rng.f64() < acc {
            // pressure lands on the target COHORT (D41); dmg is the pressure the hit applies (D40)
            let p = f64::from(at.dmg);
            {
                let f = form_mut(core, world, d_fi);
                f.pressure = (f.pressure + p).min(f.pressure_capacity);
            }
            mem_mut(core, world, ti).flash_t = 0.12;
            // the small kill chance scales with the pressure the hit applied (D40)
            let kill_p = cfg::KILL_K * p / f64::from(dtp.hp);
            if core.rng.f64() < kill_p {
                mem_mut(core, world, ti).dead = true;
                let kills = mem(core, world, mi).kills + 1;
                let m = mem_mut(core, world, mi);
                m.kills = kills;
                m.vet = (kills >> 1).min(3);
            }
        }
    }

    /// phase 6 — the deaths cleanup (03b 383-404): the dead leave their formations — the vacated slot reopens, the cohort goes dirty for the stats recompute; the corpse display pools are the view's (03h).  The dead stay in `core.members` (index-stable, §6.6) — `dead` is the filter everywhere else.
    pub fn deaths_cleanup(core: &mut CoreState, world: &mut World) {
        for mi in 0..core.members.len() {
            let (dead, slot) = {
                let m = mem(core, world, mi);
                (m.dead, m.slot)
            };
            if !dead || slot < 0 {
                continue; // alive, or already processed (slot −1)
            }
            let fi = mem(core, world, mi).formation;
            if form(core, world, fi).removed {
                continue;
            }
            {
                let f = form_mut(core, world, fi);
                f.members.retain(|&x| x != mi);
                if (slot as usize) < f.slot_count {
                    f.free_slots.push(slot);
                    if f.free_slots.len() > 64 {
                        f.free_slots.sort_unstable();
                    }
                }
                f.dirty = true;
            }
            mem_mut(core, world, mi).slot = -1;
        }
    }
}

/// The nearest candidate to (mx, my) in the grid's order — ties keep the first.
fn nearest(core: &CoreState, world: &World, mx: f64, my: f64, out: &[usize]) -> Option<usize> {
    let mut best: Option<usize> = None;
    let mut bd = f64::INFINITY;
    for &oi in out {
        let o = mem(core, world, oi);
        let dd = (mx - o.x) * (mx - o.x) + (my - o.y) * (my - o.y);
        if dd < bd {
            bd = dd;
            best = Some(oi);
        }
    }
    best
}

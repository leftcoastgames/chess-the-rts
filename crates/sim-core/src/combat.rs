//! combat.rs
//! Produces: combat system v2's resolution core (plan 04 slice 1) — the pairwise blow (hit curve, flat kill), the eff stat reads (cohesion, doubled anti-cav, momentum, vulnerable), per-man fatigue (attacks-only drain, the 100→50% speed curve, out-of-contact-only rest), the per-formation pressure meter (±1 per landed attack, the D47 gain cap, the D53 momentum exemption, the D49 linear collapse against nominal), and the break (pressure ≥ cap → Routing).  Every roll draws core.rng — courses never fight, so courses draw nothing (the neutrality contract, plan 04 §5).
//! Consumes: battle.rs (Member, Formation, the muster order), grid.rs, sim-data (cfg, tables).

use crate::battle::{Battle, CoreState, MoraleState, form, form_mut, mem, mem_mut};
use bevy_ecs::world::World;
use sim_data::config::cfg;
use sim_data::tables::{self, UnitKind, UnitType};

/// P(hit) from the stat margin — the v2 curve, clamped (plan 03 §2).
pub fn p_hit(margin: f64) -> f64 {
    (0.5 + margin / cfg::HIT_SPAN).clamp(cfg::HIT_FLOOR, cfg::HIT_CEIL)
}

/// P(kill | hit) — flat, no margin term (D48): every landed blow can kill.
pub fn p_kill() -> f64 {
    cfg::KILL_FLAT
}

/// The man's momentum bonus (plan 03 §3): −25% of max per blow since the last
/// full run-up.  Charges raise it (slice 6); a man who never charged has none.
pub fn momentum_bonus(blows: u32) -> f64 {
    cfg::MOMENTUM_MAX * (1.0 - cfg::MOMENTUM_DECAY * blows as f64).max(0.0)
}

/// The cohesion club's contribution — foot and bishops only, scaled by the
/// man's own D43 spacing quality, DOUBLED against kind==cav for anti-cav.
pub fn coh_bonus(t: &UnitType, m_coh: f64, other_kind: UnitKind) -> f64 {
    let mut b = cfg::COHESION_MAX * (m_coh / 100.0);
    if t.anti_cav && other_kind == UnitKind::Cav {
        b *= 2.0;
    }
    b
}

/// The attacker's effective attack for this blow (plan 03 §3).  Momentum
/// reads only while the man is charging — a standing cavalryman is base stats.
pub fn eff_attack(at: &UnitType, m: &crate::battle::Member, dfd_kind: UnitKind) -> f64 {
    let mut a = at.attack as f64;
    if at.cavalry {
        if m.charging {
            a += momentum_bonus(m.blows);
        }
    } else {
        a += coh_bonus(at, m.coh, dfd_kind);
    }
    a
}

/// The defender's effective defense for this blow — vulnerable collapses it.
pub fn eff_defense(
    dt: &UnitType,
    m: &crate::battle::Member,
    att_kind: UnitKind,
    routing: bool,
) -> f64 {
    let mut d = dt.defense as f64;
    if dt.cavalry {
        if m.charging {
            d += momentum_bonus(m.blows);
        }
    } else {
        d += coh_bonus(dt, m.coh, att_kind);
    }
    if routing {
        d -= cfg::VULNERABLE_DEF;
    }
    d.max(1.0)
}

/// The fatigue speed multiplier — 100%→50% linear in fatigue/capacity (§5).
pub fn fatigue_mult(m: &crate::battle::Member) -> f64 {
    cfg::SPEED_MIN + (1.0 - cfg::SPEED_MIN) * (m.fatigue / m.fatigue_cap).clamp(0.0, 1.0)
}

/// The cohort's pressure cap: base by veterancy, collapsed 1 per casualty
/// against nominal strength, floored (D49).  Over-strength reads no collapse.
pub fn press_cap(nominal: u32, alive: usize, vet: u32) -> f64 {
    let dead = nominal.saturating_sub(alive as u32) as f64;
    let base = cfg::PRESS_BASE + cfg::PRESS_PER_VET * vet as f64;
    (base - cfg::CAP_COLLAPSE * dead).max(cfg::CAP_FLOOR)
}

/// Lazy pressure clocks: the token bucket refills always, the meter boils
/// only while the cohort was out of contact (plan 03 §4).
fn refresh_press(f: &mut crate::battle::Formation, now: f64) {
    let dtc = now - f.press_clock;
    if dtc > 0.0 {
        f.press_budget = (f.press_budget + cfg::PRESS_GAIN_MAX * dtc).min(cfg::PRESS_GAIN_MAX);
        if !f.contact {
            f.pressure = (f.pressure - cfg::PRESS_BOIL * dtc).max(0.0);
        }
        f.press_clock = now;
    }
}

/// Flip a broken cohort (D49/D53 reach the collapsed cap → Routing).  The
/// flee/return loop lands in slice 4; until then the port's routing exit
/// carries the interim behavior (plan 04 §4 slice 1).
fn break_cohort(core: &mut CoreState, world: &mut World, fi: usize) {
    let f = form_mut(core, world, fi);
    if f.state == MoraleState::Routing {
        return;
    }
    f.state = MoraleState::Routing;
    f.dest = None;
    f.dest_anchor = None;
    f.dest_slots = None;
    f.attack_target = None;
}

impl Battle {
    /// pipeline phase 4 — engagement refresh, the pairwise blow, fatigue
    /// rest, pressure flow, the break (plan 04 §3).  Serial by construction:
    /// formations and members run in muster order, the grid query's ids
    /// tie-break by battle index, and every draw is core.rng's.
    pub fn combat_phase(core: &mut CoreState, world: &mut World, dt: f64) {
        let n = core.formations.len();
        let mut any_contact = vec![false; n];
        for fi in 0..n {
            let (removed, state, members, army) = {
                let f = form(core, world, fi);
                (f.removed, f.state, f.members.clone(), f.army)
            };
            if removed || members.is_empty() {
                continue;
            }
            for &mi in &members {
                {
                    let m = mem(core, world, mi);
                    if m.dead {
                        continue;
                    }
                }
                let t = tables::unit(mem(core, world, mi).type_key);
                if !t.melee {
                    continue; // bishops swing at 1/s in melee from slice 5; here they hold
                }
                // engagement: the nearest living enemy within melee reach
                let (mx, my) = {
                    let m = mem(core, world, mi);
                    (m.x, m.y)
                };
                let mut ids: Vec<u32> = Vec::new();
                core.grid.query_circle(mx, my, t.range, &mut ids);
                let mut best: Option<(usize, f64)> = None;
                for &id in &ids {
                    let j = id as usize;
                    let o = mem(core, world, j);
                    if o.dead {
                        continue;
                    }
                    let of = form(core, world, o.formation);
                    if of.removed || of.army == army {
                        continue;
                    }
                    let dx = o.x - mx;
                    let dy = o.y - my;
                    let d2 = dx * dx + dy * dy;
                    if d2 > t.range * t.range {
                        continue;
                    }
                    let better = match best {
                        None => true,
                        Some((_, bd)) => d2 < bd,
                    };
                    if better {
                        best = Some((j, d2));
                    }
                }
                let Some((tmi, _)) = best else {
                    continue;
                };
                let tfi = mem(core, world, tmi).formation;
                mem_mut(core, world, mi).in_contact = true;
                mem_mut(core, world, tmi).in_contact = true;
                any_contact[fi] = true;
                any_contact[tfi] = true;
                // the blow — steady men only, on cadence
                if state != MoraleState::Steady {
                    continue;
                }
                if core.time < mem(core, world, mi).cd {
                    continue;
                }
                Self::melee_blow(core, world, fi, mi, tfi, tmi);
            }
        }
        // rest + pressure flow + the maniple swap, per formation
        for (fi, &contacted) in any_contact.iter().enumerate() {
            let (removed, state, members, swap_ready) = {
                let f = form(core, world, fi);
                (
                    f.removed,
                    f.state,
                    f.members.clone(),
                    core.time >= f.swap_cd,
                )
            };
            if removed || members.is_empty() {
                continue;
            }
            {
                let f = form_mut(core, world, fi);
                f.contact = contacted;
                refresh_press(f, core.time);
            }
            // the maniple swap (plan 03 §6, D51 thresholds): the ONE deliberate unpin — a spent front man below SWAP_LOW trades slots with a fresh bench man above SWAP_HIGH; the cooldown holds the gate while the traded pair walks (they re-qualify every tick until they arrive)
            if contacted && state == MoraleState::Steady && swap_ready {
                let mut spent: Option<usize> = None;
                let mut spent_frac = cfg::SWAP_LOW;
                let mut fresh: Option<usize> = None;
                let mut fresh_frac = cfg::SWAP_HIGH;
                for &mi in &members {
                    let m = mem(core, world, mi);
                    if m.dead {
                        continue;
                    }
                    let frac = m.fatigue / m.fatigue_cap;
                    if m.in_contact && frac < spent_frac {
                        spent_frac = frac;
                        spent = Some(mi);
                    }
                    if !m.in_contact && frac > fresh_frac {
                        fresh_frac = frac;
                        fresh = Some(mi);
                    }
                }
                if let (Some(wi), Some(bi)) = (spent, fresh) {
                    let ws = mem(core, world, wi).slot;
                    let bs = mem(core, world, bi).slot;
                    mem_mut(core, world, wi).slot = bs;
                    mem_mut(core, world, bi).slot = ws;
                    form_mut(core, world, fi).swap_cd = core.time + cfg::SWAP_COOLDOWN;
                }
            }
            if !contacted {
                // the restoration ban: the WHOLE cohort out of contact rests (D51)
                for &mi in &members {
                    let m = mem_mut(core, world, mi);
                    if !m.dead {
                        m.fatigue = (m.fatigue + cfg::REST_RATE * dt).min(m.fatigue_cap);
                    }
                }
            }
        }
    }

    /// One pairwise blow (plan 03 §2): roll hit on the margin, press ±1, roll
    /// the flat kill, pay the fatigue, set the cadence.  Draw order is fixed:
    /// the hit roll, then (only on a hit) the kill roll.
    fn melee_blow(
        core: &mut CoreState,
        world: &mut World,
        afi: usize,
        ami: usize,
        dfi: usize,
        dmi: usize,
    ) {
        let (at, a_man) = {
            let m = mem(core, world, ami);
            (tables::unit(m.type_key), m.clone())
        };
        let (dt_, d_man, d_routing) = {
            let m = mem(core, world, dmi);
            let f = form(core, world, dfi);
            (
                tables::unit(m.type_key),
                m.clone(),
                f.state == MoraleState::Routing,
            )
        };
        let a_kind = tables::kind_of(at);
        let d_kind = tables::kind_of(dt_);
        let margin = eff_attack(at, &a_man, d_kind) - eff_defense(dt_, &d_man, a_kind, d_routing);
        // the hit roll
        if core.rng.f64() >= p_hit(margin) {
            Self::swing_spend(core, world, ami);
            return;
        }
        // a landed blow presses both meters — gain through the D47 bucket, vent uncapped, momentum blows bypass the bucket (D53)
        let shock = at.cavalry && cfg::MOM_UNCAPPED && momentum_bonus(a_man.blows) > 0.0;
        refresh_press(form_mut(core, world, dfi), core.time);
        refresh_press(form_mut(core, world, afi), core.time);
        {
            let dfd = form_mut(core, world, dfi);
            let mut gain = cfg::PRESS_GAIN;
            if !shock {
                gain = gain.min(dfd.press_budget);
                dfd.press_budget = (dfd.press_budget - gain).max(0.0);
            }
            dfd.pressure = (dfd.pressure + gain).min(press_cap(dfd.nominal, dfd.members.len(), 0));
        }
        {
            let att = form_mut(core, world, afi);
            att.pressure = (att.pressure - cfg::PRESS_VENT).max(0.0);
        }
        // the flat kill roll (D48)
        let killed = core.rng.f64() < p_kill();
        if killed {
            let m = mem_mut(core, world, dmi);
            m.dead = true;
            m.in_contact = false;
            let a = mem_mut(core, world, ami);
            a.kills += 1;
            a.vet = (a.kills >> 1).min(3);
            a.fatigue_cap = cfg::FATIGUE_BASE + cfg::FATIGUE_PER_VET * a.vet as f64;
            // the kill that crosses the collapsed cap breaks the victim (the corpse still sits in the member list — the prune is phase 8)
            let alive = form(core, world, dfi).members.len().saturating_sub(1);
            let crossed = {
                let dfd = form(core, world, dfi);
                dfd.state == MoraleState::Steady && dfd.pressure >= press_cap(dfd.nominal, alive, 0)
            };
            if crossed {
                break_cohort(core, world, dfi);
            }
        } else {
            // the strike flash rides the attacker (the view's swing mark)
            mem_mut(core, world, ami).flash_t = 0.3;
        }
        Self::swing_spend(core, world, ami);
    }

    /// the swing's cost: fatigue pays, the cadence resets on the speed curve
    fn swing_spend(core: &mut CoreState, world: &mut World, mi: usize) {
        let m = mem_mut(core, world, mi);
        m.fatigue = (m.fatigue - cfg::MELEE_FATIGUE).max(0.0);
        m.last_swing = core.time;
        m.cd = core.time + cfg::ATTACK_INTERVAL / fatigue_mult(m);
    }
}

//! combat.rs
//! Produces: combat system v2's resolution core (plan 04 slice 1) — the pairwise blow (hit curve, flat kill), the eff stat reads (cohesion, doubled anti-cav, momentum, vulnerable), per-man fatigue (attacks-only drain, the 100→50% speed curve, out-of-contact-only rest), the per-formation pressure meter (±1 per landed attack, the D47 gain cap, the D53 momentum exemption, the D49 linear collapse against nominal), and the break (pressure ≥ cap → Routing).  Every roll draws core.rng — courses never fight, so courses draw nothing (the neutrality contract, plan 04 §5).
//! Consumes: battle.rs (Member, Formation, the muster order), grid.rs, sim-data (cfg, tables).

use crate::battle::{Battle, CoreState, MoraleState, form, form_mut, mem, mem_mut};
use crate::field::Field;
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

/// The man's momentum fraction — the effective run-up over the full charge's
/// span (plan 03 §9).  A proper 260 px run reads 1; a confined pass or forest
/// ground reads less (the accrual discounts by terrain).
pub fn momentum_k(m: &crate::battle::Member) -> f64 {
    (m.charge_dist / cfg::CHARGE_RUNUP).min(1.0)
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
            a += momentum_bonus(m.blows) * momentum_k(m);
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
            d += momentum_bonus(m.blows) * momentum_k(m);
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
/// only while the cohort was out of contact (plan 03 §4).  pub(crate): the
/// ranged crate's ledger refreshes by the same door.
pub(crate) fn refresh_press(f: &mut crate::battle::Formation, now: f64) {
    let dtc = now - f.press_clock;
    if dtc > 0.0 {
        f.press_budget = (f.press_budget + cfg::PRESS_GAIN_MAX * dtc).min(cfg::PRESS_GAIN_MAX);
        if !f.contact {
            f.pressure = (f.pressure - cfg::PRESS_BOIL * dtc).max(0.0);
        }
        f.press_clock = now;
    }
}

/// The flee bearing away from a point over a field — the pure half of the
/// chooser: 8 bearings around the away vector, each ray walked in 16 px
/// steps over passable, MEMBER_R-clear ground to 96 px; the longest clear
/// ray wins.  None when the best ray is under FLEE_MIN_CLEAR (trapped —
/// plan 04 §4d; the in-crate unit test pins the trapped ring).
fn flee_direction_at(field: &Field, ax: f64, ay: f64, enemy: (f64, f64)) -> Option<(f64, f64)> {
    let base_a = (ay - enemy.1).atan2(ax - enemy.0);
    let (mut best_a, mut best_len) = (base_a, -1.0f64);
    for k in 0..8 {
        let a = base_a + k as f64 * (std::f64::consts::PI / 4.0);
        let (dx, dy) = (a.cos(), a.sin());
        let mut len = 0.0f64;
        while len < 96.0 {
            let step = (len + 16.0).min(96.0);
            let (px, py) = (ax + dx * step, ay + dy * step);
            if !field.passable(px, py) || field.clearance_at(px, py) < cfg::MEMBER_R * 0.8 {
                break;
            }
            len = step;
        }
        if len > best_len {
            best_len = len;
            best_a = a;
        }
    }
    if best_len < cfg::FLEE_MIN_CLEAR {
        None
    } else {
        Some((best_a.cos(), best_a.sin()))
    }
}

/// The living men's centroid of a cohort — None when nobody lives.
pub(crate) fn living_centroid(core: &CoreState, world: &World, fi: usize) -> Option<(f64, f64)> {
    let f = form(core, world, fi);
    let (mut sx, mut sy, mut n) = (0.0f64, 0.0f64, 0usize);
    for &mi in &f.members {
        let m = mem(core, world, mi);
        if !m.dead {
            sx += m.x;
            sy += m.y;
            n += 1;
        }
    }
    (n > 0).then_some((sx / n as f64, sy / n as f64))
}

/// The battle-level chooser: the away point is the driving enemy's living
/// centroid when named, else the nearest living enemy cohort's.  Anchored on
/// the breaking cohort's own centroid.
fn flee_direction(
    core: &CoreState,
    world: &World,
    fi: usize,
    away_from: Option<usize>,
) -> Option<(f64, f64)> {
    let f = form(core, world, fi);
    let enemy = match away_from {
        Some(efi) => living_centroid(core, world, efi),
        None => {
            let (mut best, mut bd) = (None, f64::INFINITY);
            for &efi in &core.armies[f.army ^ 1].formations {
                if let Some(c) = living_centroid(core, world, efi) {
                    let e = form(core, world, efi);
                    let d = ((f.anchor_x - e.anchor_x).powi(2) + (f.anchor_y - e.anchor_y).powi(2))
                        .sqrt();
                    if d < bd {
                        bd = d;
                        best = Some(c);
                    }
                }
            }
            best
        }
    }?;
    let (cx, cy) = living_centroid(core, world, fi).unwrap_or((f.anchor_x, f.anchor_y));
    flee_direction_at(&core.field, cx, cy, enemy)
}

/// The army's king cohort alive and in contact with any enemy — the
/// steadying presence (plan 04 §4d; the spec's "same enemy" read as
/// any-contact, noted).
fn king_in_contact(core: &CoreState, world: &World, fi: usize) -> bool {
    let f = form(core, world, fi);
    for &kfi in &core.armies[f.army].formations {
        let k = form(core, world, kfi);
        if k.removed || kfi == fi {
            continue;
        }
        let first = k.members.first().map(|&mi| mem(core, world, mi).type_key);
        if matches!(first, Some("kingL") | Some("kingH")) {
            let alive = k.members.iter().any(|&mi| !mem(core, world, mi).dead);
            return alive && k.contact;
        }
    }
    false
}

/// Flip a broken cohort (plan 04 §4d): compute the flee bearing away from
/// the driving enemy — trapped or king-held cohorts route to
/// fight-in-place — stamp the break, clear the orders.  The gain- or
/// kill-crossing caller names the enemy that drove the break; the general
/// collapse passes None.  pub(crate): the lifecycle's collapse breaks by
/// the same door.
pub(crate) fn break_cohort(
    core: &mut CoreState,
    world: &mut World,
    fi: usize,
    away_from: Option<usize>,
) {
    if form(core, world, fi).state == MoraleState::Routing {
        return;
    }
    let dir = flee_direction(core, world, fi, away_from);
    let king_hold = dir.is_some() && king_in_contact(core, world, fi);
    let f = form_mut(core, world, fi);
    f.state = MoraleState::Routing;
    match dir {
        Some((x, y)) if !king_hold => {
            f.rout_x = x;
            f.rout_y = y;
        }
        _ => f.rout_hold = true,
    }
    f.rout_t = core.time;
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
            let (removed, state, members, army, rout_hold) = {
                let f = form(core, world, fi);
                (f.removed, f.state, f.members.clone(), f.army, f.rout_hold)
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
                // engagement by reach: ranged units' `range` is the VOLLEY distance — their body-contact distance is MELEE_REACH (slice 5: a bishop never "engages" at artillery range)
                let reach = if t.ranged { cfg::MELEE_REACH } else { t.range };
                let (mx, my) = {
                    let m = mem(core, world, mi);
                    (m.x, m.y)
                };
                let mut ids: Vec<u32> = Vec::new();
                core.grid.query_circle(mx, my, reach, &mut ids);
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
                // the blow — steady men on cadence; a held rout fights in place (plan 04 §4d)
                if state != MoraleState::Steady && !(state == MoraleState::Routing && rout_hold) {
                    continue;
                }
                if core.time < mem(core, world, mi).cd {
                    continue;
                }
                Self::melee_blow(core, world, fi, mi, tfi, tmi);
            }
        }
        // 4b. the ranged slot (plan 04 slice 5): the batteries volley — engaged batteries swing at melee grade in the loop above instead
        Battle::volley_phase(core, world);

        // rest + pressure flow + the maniple swap, per formation
        for (fi, &contacted) in any_contact.iter().enumerate() {
            let (removed, state, members, swap_ready, rout_hold, in_contact_t) = {
                let f = form(core, world, fi);
                (
                    f.removed,
                    f.state,
                    f.members.clone(),
                    core.time >= f.swap_cd,
                    f.rout_hold,
                    f.in_contact_t,
                )
            };
            if removed || members.is_empty() {
                continue;
            }
            {
                let f = form_mut(core, world, fi);
                f.contact = contacted;
                if contacted {
                    f.in_contact_t = core.time;
                }
                refresh_press(f, core.time);
            }
            // the hold release: two seconds clear of every enemy's reach and the rout resumes (the direction recomputed — plan 04 §4d)
            if state == MoraleState::Routing
                && rout_hold
                && core.time - in_contact_t > 2.0
                && let Some((x, y)) = flee_direction(core, world, fi, None)
            {
                let f = form_mut(core, world, fi);
                f.rout_x = x;
                f.rout_y = y;
                f.rout_hold = false;
            }
            // cav never manipulate (slice 6) — the run-through doctrine owns their ground
            let is_cav = {
                let f = form(core, world, fi);
                tables::unit(f.dominant).cavalry
            };
            // the maniple swap (plan 03 §6, D51 thresholds): the ONE deliberate unpin — a spent front man below SWAP_LOW trades slots with a fresh bench man above SWAP_HIGH; the cooldown holds the gate while the traded pair walks (they re-qualify every tick until they arrive)
            if contacted && state == MoraleState::Steady && swap_ready && !is_cav {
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
        // a landed blow presses both meters — gain through the D47 bucket, vent uncapped, momentum blows bypass the bucket (D53).  The shock gate reads `charging`: a standing cavalryman is base stats, his blows press like anyone's
        let shock =
            at.cavalry && cfg::MOM_UNCAPPED && a_man.charging && momentum_bonus(a_man.blows) > 0.0;
        refresh_press(form_mut(core, world, dfi), core.time);
        refresh_press(form_mut(core, world, afi), core.time);
        let dfd_alive = form(core, world, dfi)
            .members
            .iter()
            .filter(|&&mi| !mem(core, world, mi).dead)
            .count();
        {
            let dfd = form_mut(core, world, dfi);
            let mut gain = cfg::PRESS_GAIN;
            if !shock {
                gain = gain.min(dfd.press_budget);
                dfd.press_budget = (dfd.press_budget - gain).max(0.0);
            }
            dfd.pressure = (dfd.pressure + gain).min(press_cap(dfd.nominal, dfd_alive, 0));
        }
        {
            let att = form_mut(core, world, afi);
            att.pressure = (att.pressure - cfg::PRESS_VENT).max(0.0);
        }
        // the landed charging blow spends the purse (plan 03 §3: −25% of max per blow the man lands)
        if a_man.charging && at.cavalry {
            let a = mem_mut(core, world, ami);
            a.blows = a.blows.saturating_add(1);
        }
        // the gain-crossing break (the module's own law): pressure at the collapsed cap breaks the cohort — the kill-crossing check below is the collapse feed, not the only door (plan 04 §4d)
        let cap_crossed = {
            let dfd = form(core, world, dfi);
            dfd.state == MoraleState::Steady && dfd.pressure >= press_cap(dfd.nominal, dfd_alive, 0)
        };
        if cap_crossed {
            break_cohort(core, world, dfi, Some(afi));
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
                break_cohort(core, world, dfi, Some(afi));
            }
        } else {
            // the strike flash rides the attacker (the view's swing mark)
            mem_mut(core, world, ami).flash_t = 0.3;
        }
        Self::swing_spend(core, world, ami);
    }

    /// the swing's cost: fatigue pays, the cadence resets on the speed curve — a charging man's swing costs CHARGE_FATIGUE (ten passes per battery, D51), a standing swing MELEE_FATIGUE
    fn swing_spend(core: &mut CoreState, world: &mut World, mi: usize) {
        let m = mem_mut(core, world, mi);
        let cost = if m.charging {
            cfg::CHARGE_FATIGUE
        } else {
            cfg::MELEE_FATIGUE
        };
        m.fatigue = (m.fatigue - cost).max(0.0);
        m.last_swing = core.time;
        m.cd = core.time + cfg::ATTACK_INTERVAL / fatigue_mult(m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The chooser's trapped law over a synthetic field (leg 4d, plan 04
    /// §4d): a rock ring around the anchor starves every ray under
    /// FLEE_MIN_CLEAR → None; the same field from an open anchor → a
    /// direction pointing away from the enemy.
    #[test]
    fn the_chooser_holds_in_a_pocket_and_flees_in_the_open() {
        let cols = 40usize;
        let rows = 30usize;
        let mut tiles = vec![0u8; cols * rows]; // plains
        // a solid 7×7-tile rock block with a 2×2-tile carved pocket at its heart — every ray from the pocket's centre dies inside ~48 px
        for r in 11..15 {
            for c in 17..21 {
                tiles[r * cols + c] = 3; // rock
            }
        }
        let mut field = Field {
            cols,
            rows,
            w: cols as f64 * cfg::TILE as f64,
            h: rows as f64 * cfg::TILE as f64,
            tiles,
            clearance: Vec::new(),
            border: Vec::new(),
            band: 0.0,
        };
        field.clearance = crate::terrain::build_clearance(
            &field.tiles,
            cols,
            rows,
            cfg::TILE as f64,
            cfg::CLEAR_MAX,
        );
        // the pocket's centre: trapped — no ray clears FLEE_MIN_CLEAR
        let px = 19.0 * cfg::TILE as f64 + cfg::TILE as f64 * 0.5;
        let py = 13.0 * cfg::TILE as f64 + cfg::TILE as f64 * 0.5;
        assert!(
            flee_direction_at(&field, px, py, (px - 40.0, py)).is_none(),
            "a rock pocket starves the flee — the cohort fights in place"
        );
        // the open ground west of the block: a direction exists, and it points away from the enemy sitting in the rock
        let ax = 8.0 * cfg::TILE as f64;
        let ay = 13.0 * cfg::TILE as f64 + cfg::TILE as f64 * 0.5;
        let dir = flee_direction_at(&field, ax, ay, (px, py))
            .expect("open ground yields a flee direction");
        let away = (ax - px, ay - py);
        assert!(
            dir.0 * away.0 + dir.1 * away.1 > 0.0,
            "the flee points away from the enemy"
        );
    }
}

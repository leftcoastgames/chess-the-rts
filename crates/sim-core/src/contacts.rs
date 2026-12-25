//! contacts.rs
//! Produces: resolveContacts — the two-sweep hard-collision pass: overlap
//! correction by weight (brace, right of way, charge momentum), the inelastic bump + tangential friction, and the sidestep politics (who parts for whom) — 03b_battle.js ports, line for line.  Iteration order is load-bearing: members in battle order, candidates in the grid's own order (row-major cells, insertion order), seen-capped at 48, two sweeps. Consumes: battle.rs, field.rs, grid.rs, sim-data.

use crate::battle::{Battle, CoreState, Member, MoraleState, form, mem};
use bevy_ecs::world::World;
use sim_data::config::cfg;
use sim_data::tables;

/// MAX_BODY_R — the biggest body radius any unit type can have (03b line 10).
fn max_body_r() -> f64 {
    tables::TYPES
        .iter()
        .map(|t| t.body_r)
        .fold(f64::NEG_INFINITY, f64::max)
}

/// the sidestep politics (the JS `sidestep` closure): the blocked man steps
/// around, a man of another friendly block shuffles aside the same way; the
/// side comes from the geometry, dead-on pairs keep a fixed side.
fn sidestep(pusher: &mut Member, holder: &mut Member, move_holder: bool) {
    pusher.push_t = 0.2;
    let px = pusher.dvx;
    let py = pusher.dvy;
    let pl = (px * px + py * py).sqrt();
    if pl <= 1.0 {
        return;
    }
    let mut lat = (px * (holder.y - pusher.y) - py * (holder.x - pusher.x)) / pl;
    if lat.abs() < 2.5 {
        // dead-on: keep a fixed side so the pair does not dither
        if holder.part_with != Some(pusher.id) {
            holder.part_with = Some(pusher.id);
            holder.part_s = Some(if (holder.id + pusher.id) & 1 == 1 {
                1.0
            } else {
                -1.0
            });
        }
        lat = holder.part_s.unwrap();
    } else {
        lat = if lat > 0.0 { 1.0 } else { -1.0 };
    }
    let lx = (-py / pl) * lat; // toward the holder's side
    let ly = (px / pl) * lat;
    if !pusher.charging {
        pusher.side_x = -lx * pusher.speed * cfg::SIDE_PUSH;
        pusher.side_y = -ly * pusher.speed * cfg::SIDE_PUSH;
        pusher.side_t = 0.3;
    }
    if move_holder && !holder.charging {
        holder.side_x = lx * holder.speed * cfg::SIDE_HOLD;
        holder.side_y = ly * holder.speed * cfg::SIDE_HOLD;
        holder.side_t = 0.45;
    }
}
// __RESOLVE__
impl Battle {
    /// 03b_battle.js resolveContacts — two sweeps over every member's grid
    /// neighbourhood: overlap correction by weight (brace, right of way,
    /// charge momentum), the inelastic bump + tangential friction, and the
    /// sidestep politics.  Iteration order is load-bearing.
    // approx_constant: the JS stacked-pair split literally uses 0.70710678 — "fixing" it to FRAC_1_SQRT_2 would change the value and break parity
    #[allow(clippy::approx_constant)]
    /// The contact resolution sweep (03b resolveContacts): probe, weights, impulses, sidestep politics.
    pub fn resolve_contacts(core: &mut CoreState, world: &mut World) {
        let slop = cfg::COLL_SLOP;
        let mr = cfg::MEMBER_R;
        let reach = max_body_r() + 6.0;
        let (w, h) = (core.field.w, core.field.h);
        let mut out: Vec<usize> = Vec::new();
        let mut again = true;
        let mut sweep = 0usize;
        // per-call slow-field cache: these CANNOT change during resolveContacts (this pass writes only poses, velocities, part_*, push_t, pressure_t), so the per-pair reads batch into flat arrays — one pass here instead of ~8 world gets per pair.  x/y/dead-adjacent LIVE reads stay live: earlier pairs' corrections must shift later pairs' distance filters (the JS reads live objects too).
        let n = core.members.len();
        let mut dead_of = vec![false; n];
        let mut f_of = vec![0usize; n];
        for i in 0..n {
            let m = mem(core, world, i);
            dead_of[i] = m.dead;
            f_of[i] = m.formation;
        }
        let nf = core.formations.len();
        let mut army_of = vec![0usize; nf];
        let mut routing_of = vec![false; nf];
        let mut ordered_of = vec![false; nf];
        for fi in 0..nf {
            let f = form(core, world, fi);
            army_of[fi] = f.army;
            routing_of[fi] = f.state == MoraleState::Routing;
            ordered_of[fi] = f.dest.is_some();
        }
        // D40/D41: the pressure fractions, frozen for the pass (pressure cannot change mid-contacts) — the shove bias's input
        let mut press_of = vec![0.0f64; nf];
        let mut pcap_of = vec![1.0f64; nf];
        for fi in 0..nf {
            let f = form(core, world, fi);
            press_of[fi] = f.pressure;
            pcap_of[fi] = f.pressure_capacity.max(1.0);
        }
        // CONTACT_PHASES sub-timers (D13; zero cost when unset)
        let timed = std::env::var("CONTACT_PHASES").is_ok();
        let mut t_probe = std::time::Duration::ZERO;
        let mut t_fetch = std::time::Duration::ZERO;
        let mut t_rest = std::time::Duration::ZERO;
        let mut pairs = 0usize;
        while sweep < 2 && again {
            again = false;
            for i in 0..core.members.len() {
                let (mx, my, m_r) = {
                    let m = mem(core, world, i);
                    (m.x, m.y, m.r)
                };
                let tg = timed.then(std::time::Instant::now);
                core.grid.query_ordered(
                    mx,
                    my,
                    m_r + reach,
                    &mut |id| {
                        if dead_of[id as usize] {
                            return None;
                        }
                        let m = world.get::<Member>(core.members[id as usize])?;
                        Some((m.x, m.y))
                    },
                    &mut out,
                );
                if let Some(tg) = tg {
                    t_probe += tg.elapsed();
                }
                let mut seen = 0usize;
                for &oi in &out {
                    if oi == i || dead_of[oi] {
                        continue;
                    }
                    seen += 1;
                    if seen > 48 {
                        break; // the JS callback returns true past 48 candidates
                    }
                    let tf = timed.then(std::time::Instant::now);
                    let mfi = f_of[i];
                    let ofi = f_of[oi];
                    let m_army = army_of[mfi];
                    let o_army = army_of[ofi];
                    let m_routing = routing_of[mfi];
                    let o_routing = routing_of[ofi];
                    let same_f = mfi == ofi;
                    let friend = m_army == o_army;
                    // disjoint mutable borrows of the pair (two live entities)
                    let (m, o) =
                        Battle::mems_pair_mut(&mut core.pair_q, world, &core.members, i, oi);
                    if let Some(tf) = tf {
                        t_fetch += tf.elapsed();
                    }
                    pairs += 1;
                    let tr = timed.then(std::time::Instant::now);
                    let dx = o.x - m.x;
                    let dy = o.y - m.y;
                    let rr = m.r + o.r;
                    let d2 = dx * dx + dy * dy;
                    let lim = if sweep > 0 { rr - slop } else { rr };
                    if d2 >= lim * lim {
                        continue;
                    }
                    // D26: a friend overlap marks both men — the cohort's stretch pressure's input (contact_t decays 0.2 s); mover_t marks a press involving a formation with a live order — only that widens a stationary cohort
                    if friend {
                        m.contact_t = 0.2;
                        o.contact_t = 0.2;
                        if ordered_of[mfi] || ordered_of[ofi] {
                            m.mover_t = 0.2;
                            o.mover_t = 0.2;
                        }
                    }
                    let d = d2.sqrt();
                    let (nx, ny) = if d < 0.01 {
                        // exactly stacked: deterministic split
                        let flip = (m.id * 7 + o.id * 13) & 1 == 1;
                        if flip {
                            (0.70710678, 0.70710678)
                        } else {
                            (1.0, 0.0)
                        }
                    } else {
                        (dx / d, dy / d)
                    };
                    let corr = rr - d - slop;
                    if sweep > 0 && corr <= 0.0 {
                        continue;
                    }
                    // intent: how hard each is trying to move through the other
                    let a = m.dvx * nx + m.dvy * ny; // m presses toward o
                    let b = -(o.dvx * nx + o.dvy * ny); // o presses toward m
                    // JS: `wm = m.t.weight` — the TYPE's weight constant (not the member's pace; a wrong-but-equal scale cancels in the split for same-type pairs and only shows up as rounding ulps)
                    let mut wm = tables::unit(m.type_key).weight;
                    let mut wo = tables::unit(o.type_key).weight;
                    let mm = if m.charging {
                        1.0 + cfg::CHARGE_MASS * (m.charge_dist / 260.0).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let om = if o.charging {
                        1.0 + cfg::CHARGE_MASS * (o.charge_dist / 260.0).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    if m.charging {
                        wm *= mm;
                    } else if !friend && !m_routing {
                        // standing in his place in the ranks is braced: far harder to shove than one knocked out of it (plan 03 adds charge)
                        let spacing = tables::unit(m.type_key).spacing;
                        let melee = if tables::unit(m.type_key).melee {
                            1.0
                        } else {
                            0.35
                        };
                        wm *= 1.0
                            + (if om != 0.0 {
                                cfg::BRACE_CHARGE
                            } else {
                                cfg::BRACE
                            }) * (1.0 - m.dev / (2.0 * spacing)).clamp(0.0, 1.0)
                                * melee;
                    }
                    if o.charging {
                        wo *= om;
                    } else if !friend && !o_routing {
                        let spacing = tables::unit(o.type_key).spacing;
                        let melee = if tables::unit(o.type_key).melee {
                            1.0
                        } else {
                            0.35
                        };
                        wo *= 1.0
                            + (if mm != 0.0 {
                                cfg::BRACE_CHARGE
                            } else {
                                cfg::BRACE
                            }) * (1.0 - o.dev / (2.0 * spacing)).clamp(0.0, 1.0)
                                * melee;
                    }
                    let mut im = 1.0 / wm;
                    let mut io = 1.0 / wo;
                    let mut m_go = false;
                    let mut o_go = false;
                    if friend {
                        let vm = (m.dvx * m.dvx + m.dvy * m.dvy).sqrt();
                        let vo = (o.dvx * o.dvx + o.dvy * o.dvy).sqrt();
                        m_go = a > 4.0 && a > 0.5 * vm; // pressing INTO, not brushing past
                        o_go = b > 4.0 && b > 0.5 * vo;
                        // right of way: whoever has somewhere to go is the harder to stop
                        if m_go && !o_go {
                            im *= cfg::RIGHT_OF_WAY;
                        } else if o_go && !m_go {
                            io *= cfg::RIGHT_OF_WAY;
                        } else if m_go && o_go && !m.charging && !o.charging {
                            if m.dev > o.dev * 1.5 + 8.0 {
                                io *= cfg::RIGHT_OF_WAY;
                            } else if o.dev > m.dev * 1.5 + 8.0 {
                                im *= cfg::RIGHT_OF_WAY;
                            }
                        }
                    }
                    // D39/D40 — the shove composition: relative pressure biases the ENEMY split (canon 01 §2: the formation with more pressure gets pushed by the one with less).  Weight, brace and right of way stay the substrate; this only tilts the yield — the same tilt flows into the bump, so a pressed man absorbs the shove in velocity too.  THE movement-branch touch (D39's merge reconciliation point): one-army battles never enter this branch.
                    if !friend {
                        let pm = press_of[mfi] / pcap_of[mfi];
                        let po = press_of[ofi] / pcap_of[ofi];
                        if pm > po {
                            im *= 1.0 + cfg::PRESS_SHOVE * (pm - po);
                        } else if po > pm {
                            io *= 1.0 + cfg::PRESS_SHOVE * (po - pm);
                        }
                    }
                    // __PAIR2__
                    if corr > 0.0 {
                        again = true;
                        let inv = im + io;
                        let mut s_m = corr * im / inv;
                        let mut s_o = corr * io / inv;
                        // never shove a man into a wall: the other side takes that share — but only onto free ground (the merged share is probed again; two wedged men keep their overlap this tick)
                        if s_m > 0.0
                            && core.field.clearance_at(m.x - nx * s_m, m.y - ny * s_m) < mr * 0.8
                        {
                            s_o += s_m;
                            s_m = 0.0;
                        }
                        if s_o > 0.0
                            && core.field.clearance_at(o.x + nx * s_o, o.y + ny * s_o) < mr * 0.8
                        {
                            s_m += s_o;
                            s_o = 0.0;
                            if s_m > 0.0
                                && core.field.clearance_at(m.x - nx * s_m, m.y - ny * s_m)
                                    < mr * 0.8
                            {
                                s_m = 0.0;
                            }
                        }
                        m.x = (m.x - nx * s_m).clamp(4.0, w - 4.0);
                        m.y = (m.y - ny * s_m).clamp(4.0, h - 4.0);
                        o.x = (o.x + nx * s_o).clamp(4.0, w - 4.0);
                        o.y = (o.y + ny * s_o).clamp(4.0, h - 4.0);
                        if !friend {
                            m.pressure_t = 0.4;
                            o.pressure_t = 0.4;
                            m.push_t = 0.2;
                            o.push_t = 0.2;
                        }
                    }
                    if sweep > 0 {
                        continue;
                    }
                    // bump: cancel the approaching normal velocity (inelastic — men do not bounce off men)
                    let rvx = o.vx - m.vx;
                    let rvy = o.vy - m.vy;
                    let vn = rvx * nx + rvy * ny;
                    let inv = im + io;
                    if vn < 0.0 {
                        let j = -vn / inv;
                        m.vx -= nx * j * im;
                        m.vy -= ny * j * im;
                        o.vx += nx * j * io;
                        o.vy += ny * j * io;
                    }
                    // tangential rubbing
                    let vt = -rvx * ny + rvy * nx;
                    if vt != 0.0 {
                        let jt =
                            -vt * (if friend {
                                cfg::FRICTION_FRIEND
                            } else {
                                cfg::FRICTION_ENEMY
                            }) / inv;
                        m.vx += ny * jt * im;
                        m.vy -= nx * jt * im;
                        o.vx -= ny * jt * io;
                        o.vy += nx * jt * io;
                    }
                    // the charge-bleed / knock-back block is enemy-only (plan 03); every course cohort is army 0, so `friend` is always true here
                    if friend && (m_go || o_go) {
                        if m_go && o_go {
                            // both pressing: both give way
                            sidestep(m, o, false);
                            sidestep(o, m, false);
                        } else {
                            let (pusher, holder) = if m_go { (m, o) } else { (o, m) };
                            // a man of the same block stands his place — unless the one behind has much farther to go: he shuffles aside
                            sidestep(
                                pusher,
                                holder,
                                !same_f || pusher.dev > holder.dev * 1.5 + 8.0,
                            );
                        }
                    }
                    if let Some(tr) = tr {
                        t_rest += tr.elapsed();
                    }
                }
            }
            sweep += 1;
        }
        if timed {
            eprintln!(
                "contact phases: probe={t_probe:?} fetch={t_fetch:?} rest={t_rest:?} pairs={pairs}"
            );
        }
    }
}

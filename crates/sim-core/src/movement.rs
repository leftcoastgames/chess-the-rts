//! movement.rs
//! Produces: the per-member movement systems — moveMember (slot seek, arrive
//! law, look-ahead avoidance, velocity ramp, pocket escape), integrate (axis-gated wall check, obstacle slide, stuck checkpoints) and the stamina step — 03b_battle.js ports, line for line. Consumes: battle.rs (Member, Formation), field.rs, sim-data. PARITY: atan2/sin/cos/hypot appear throughout — byte-exact target, the documented tolerance fallback if V8 and glibc disagree in the last ulp.

use crate::battle::{ChargePhase, Formation, Member, MoraleState};
use crate::field::Field;
use crate::v8_trig;
use sim_data::config::cfg;
use sim_data::tables;

/// 03b_battle.js lineWalkable — passable + (optional) clearance sampled every
/// 12 px along the segment.  The `ub` filter arrives with the traffic slice.
pub fn line_walkable(field: &Field, x0: f64, y0: f64, x1: f64, y1: f64, radius: f64) -> bool {
    let r = radius.min(cfg::CLEAR_MAX - 1.0);
    let d = ((x1 - x0) * (x1 - x0) + (y1 - y0) * (y1 - y0)).sqrt();
    let steps = ((d / 12.0) as i64).max(1);
    for i in 1..=steps {
        let t = i as f64 / steps as f64;
        let x = x0 + (x1 - x0) * t;
        let y = y0 + (y1 - y0) * t;
        if !field.passable(x, y) {
            return false;
        }
        if r > 0.0 && field.clearance_at(x, y) < r * 0.9 {
            return false;
        }
    }
    true
}

// __MOVE__
/// the pocket-escape clearance-gradient probe plus the strictly-clearer step
/// trial (03b 694-712).  Returns the step to take: `move_member` commits it,
/// update()'s prebuild pass trials it read-only.
pub(crate) fn pocket_escape_trial(m: &Member, field: &Field, dt: f64) -> Option<(f64, f64)> {
    let e = cfg::TILE as f64;
    let mut exg = 0.0;
    let mut eyg = 0.0;
    for scale in [1.0, 2.0, 4.0] {
        let gx =
            field.clearance_at(m.x + e * scale, m.y) - field.clearance_at(m.x - e * scale, m.y);
        let gy =
            field.clearance_at(m.x, m.y + e * scale) - field.clearance_at(m.x, m.y - e * scale);
        let gl = crate::math::v8_hypot(gx, gy); // JS Math.hypot — llvm-libc algorithm
        if gl > 0.5 {
            exg = gx / gl;
            eyg = gy / gl;
            break;
        }
    }
    if exg == 0.0 && eyg == 0.0 {
        return None; // JS `if (ex || ey)` — no gradient, no trial
    }
    let here = field.clearance_at(m.x, m.y);
    for spd in [70.0, 110.0, 160.0] {
        let nx2 = m.x + exg * spd * dt;
        let ny2 = m.y + eyg * spd * dt;
        let nc = field.clearance_at(nx2, ny2);
        // only a step onto STRICTLY clearer ground counts as moved
        if nc > here
            || (nc >= cfg::MEMBER_R
                && nc >= here - 1.0
                && field.clearance_at((m.x + nx2) / 2.0, (m.y + ny2) / 2.0) > here)
        {
            return Some((nx2, ny2));
        }
    }
    None
}

/// 03b_battle.js moveMember — one man's steering for one tick: where he wants
/// to be (his place, the anchor, or a straggler waypoint), how fast he may go
/// (hurry cap, ground, stamina), the approach (proportional, no overshoot),
/// the look-ahead bend around tight ground, the step-aside bias, and the
/// bounded velocity change.  `f` is the man's formation, read-only here; the
/// straggler-path cache is probed dead on the gate courses (plan 01d).
pub fn move_member(m: &mut Member, f: &Formation, field: &Field, time: f64, dt: f64) {
    let t = tables::unit(m.type_key);
    m.push_t = (m.push_t - dt).max(0.0);
    m.pressure_t = (m.pressure_t - dt).max(0.0);
    m.mover_t = (m.mover_t - dt).max(0.0);
    // D27: contact_t decays like its sibling markers (the D26 wiring never decayed it, so "in contact" meant "ever touched" — the SWARM press fraction ratcheted to max on first contact and the bench's contact metric read the same inflation)
    m.contact_t = (m.contact_t - dt).max(0.0);
    let mut tx;
    let mut ty;
    let vmax; // assigned in both branches (the JS `let vmax = t.speed` default is dead)
    let stand = 0.0f64; // stop this far short of the target
    let mut keep_slot: Option<usize> = None; // the place he keeps, when it is the target
    if f.state == MoraleState::Routing {
        if f.rout_hold {
            // fight in place: the trapped or king-held cohort stands (plan 04 §4d)
            tx = m.x;
            ty = m.y;
        } else {
            tx = m.x + (if f.rout_x != 0.0 { f.rout_x } else { 1.0 }) * 320.0;
            ty = m.y + (if f.rout_y != 0.0 { f.rout_y } else { 0.0 }) * 320.0;
        }
        vmax = t.speed * crate::combat::fatigue_mult(m);
        m.dev = 0.0;
    } else {
        let slot = if m.slot >= 0 && (m.slot as usize) < f.slots.len() {
            Some(m.slot as usize)
        } else {
            None
        };
        tx = match slot {
            Some(si) => f.slots[si].x,
            None => f.anchor_x,
        };
        ty = match slot {
            Some(si) => f.slots[si].y,
            None => f.anchor_y,
        };
        let sdx = tx - m.x;
        let sdy = ty - m.y;
        let dev = (sdx * sdx + sdy * sdy).sqrt();
        m.dev = dev;
        // the part of the miss along the body's facing
        m.dev_fore = (sdx * v8_trig::cos(f.facing) + sdy * v8_trig::sin(f.facing)).abs();
        if m.detouring > 0.0 {
            m.detouring -= dt;
        }
        // STRAGGLER DETOUR: a man cut off from his place rejoins by a walkable route — straight to the body if that is open, else along the body's own path.  (The shared-path fallback needs buildPath — plan 01d; probed unreachable on the gate courses, asserted by the capture.)
        if slot.is_some() && dev > t.spacing * 3.0 && !line_walkable(field, m.x, m.y, tx, ty, 0.0) {
            if line_walkable(field, m.x, m.y, f.anchor_x, f.anchor_y, 0.0) {
                tx = f.anchor_x;
                ty = f.anchor_y;
            } else {
                // else along the body's own route waypoint (03b 594-598), else the formation's shared straggler path (03b 599-607) — built by update()'s prebuild pass: the JS builds it lazily here, but the gate is phase-invariant so the path and the work spend land identically.  (Found live on CONVOY L2 at 603.)
                let mut wp_used = false;
                if let Some(path) = &f.path
                    && f.path_idx < path.len()
                {
                    let wp = path[f.path_idx];
                    if line_walkable(field, m.x, m.y, wp.0, wp.1, 0.0) {
                        tx = wp.0;
                        ty = wp.1;
                        wp_used = true;
                    }
                }
                if !wp_used
                    && let Some(p) = &f.straggler_path
                    && !p.is_empty()
                {
                    let mut k = 0;
                    while k < p.len() - 1
                        && crate::math::v8_hypot(p[k].0 - m.x, p[k].1 - m.y) < 24.0
                    {
                        k += 1;
                    }
                    tx = p[k].0;
                    ty = p[k].1;
                }
            }
            m.detouring = 0.5;
        }
        // a man behind his place may jog — never sprint — to catch up; the charge pass overrides: the gallop is the pace law, flat out, the hurry ramp gone (slice 6)
        vmax = if f.charge_phase == ChargePhase::Pass {
            m.charging = true;
            t.speed * cfg::CHARGE_GALLOP * crate::combat::fatigue_mult(m)
        } else {
            m.charging = false;
            t.speed
                * crate::combat::fatigue_mult(m)
                * (1.0 + (cfg::HURRY_MAX - 1.0) * ((dev / t.spacing - 1.0) / 3.0).clamp(0.0, 1.0))
        };
        // melee men step at a target within reach of their place — plan 03 (m.target is None until combat lands; that branch ports there)
        keep_slot = match slot {
            Some(si) if tx == f.slots[si].x && ty == f.slots[si].y => Some(si),
            _ => None,
        };
    }
    let dx = tx - m.x;
    let dy = ty - m.y;
    let d = (dx * dx + dy * dy).sqrt();
    // his place moves with the body: its own motion is his base pace; the approach below corrects what is left of his miss
    let terr = field.terrain_speed_at(m.x, m.y);
    let lim = vmax * terr;
    let mut dvx = match keep_slot {
        Some(si) if f.slots[si].vx != 0.0 => f.slots[si].vx,
        _ => 0.0,
    };
    let mut dvy = match keep_slot {
        Some(si) if f.slots[si].vy != 0.0 => f.slots[si].vy,
        _ => 0.0,
    };
    if d - stand > cfg::ARRIVE_DEAD {
        // approach speed proportional to what is left to cover: no overshoot, no fidget
        let mut sp = ((d - stand) * cfg::ARRIVE_GAIN).min(lim);
        let mut ang = v8_trig::atan2(dy, dx);
        let a0 = ang;
        // look ahead: where the ground has no room for the body, bend around it
        let look = 10.0 + sp * 0.3;
        if field.clearance_at(m.x + v8_trig::cos(a0) * look, m.y + v8_trig::sin(a0) * look)
            < cfg::MEMBER_R
        {
            if m.avoid_t > 0.0 {
                m.avoid_t -= dt;
            } else {
                m.avoid_side = 0.0;
            }
            let sides = if m.avoid_side != 0.0 {
                [m.avoid_side, -m.avoid_side]
            } else {
                [1.0, -1.0]
            };
            let mut found = false;
            for ring in 1..=5 {
                if found {
                    break;
                }
                for s in sides {
                    let a = a0 + 0.35 * ring as f64 * s;
                    if field.clearance_at(
                        m.x + v8_trig::cos(a) * look * 0.5,
                        m.y + v8_trig::sin(a) * look * 0.5,
                    ) >= cfg::MEMBER_R
                        && field.clearance_at(
                            m.x + v8_trig::cos(a) * look,
                            m.y + v8_trig::sin(a) * look,
                        ) >= cfg::MEMBER_R
                    {
                        ang = a;
                        m.avoid_side = s;
                        m.avoid_t = 0.7;
                        found = true;
                        break;
                    }
                }
            }
            sp *= v8_trig::cos(ang - a0).max(0.5);
        } else if m.avoid_t > 0.0 {
            m.avoid_t -= dt;
        } else {
            m.avoid_side = 0.0;
        }
        dvx += v8_trig::cos(ang) * sp;
        dvy += v8_trig::sin(ang) * sp;
    }
    // __MOVE2__ never faster than he can go: a place that outruns its man is caught up by the approach
    if keep_slot.is_some() {
        let vl = (dvx * dvx + dvy * dvy).sqrt();
        if vl > lim {
            dvx *= lim / vl;
            dvy *= lim / vl;
        }
    }
    // step-aside from friendly traffic (set by the contact pass)
    if m.side_t > 0.0 {
        let k = (m.side_t / 0.25).min(1.0);
        dvx += m.side_x * k;
        dvy += m.side_y * k;
        m.side_t -= dt;
        // a side-step bends a man's path; it never makes him faster than he can walk
        let lim2 = vmax * field.terrain_speed_at(m.x, m.y);
        let vl = (dvx * dvx + dvy * dvy).sqrt();
        if vl > lim2 {
            dvx *= lim2 / vl;
            dvy *= lim2 / vl;
        }
    }
    m.dvx = dvx;
    m.dvy = dvy;
    // velocity changes at a bounded rate: brisk start, immediate stop, never a glide
    let ex = dvx - m.vx;
    let ey = dvy - m.vy;
    let e_t = (ex * ex + ey * ey).sqrt();
    let speeding = (dvx * dvx + dvy * dvy) > (m.vx * m.vx + m.vy * m.vy);
    let cap = t.speed * (if speeding { cfg::ACCEL } else { cfg::DECEL }) * dt;
    if e_t <= cap {
        m.vx = dvx;
        m.vy = dvy;
    } else {
        let k = cap / e_t;
        m.vx += ex * k;
        m.vy += ey * k;
    }

    // the pass's accrual: the run-up's EFFECTIVE px — the real step discounted by the ground (plan 03 §9: momentum = gap × terrain / 260)
    if m.charging {
        let terr = field.terrain_speed_at(m.x, m.y);
        m.charge_dist = (m.charge_dist + crate::math::v8_hypot(m.vx, m.vy) * dt * terr)
            .min(cfg::CHARGE_RUNUP * 2.0);
    }

    // ---- pocket escape: stragglers wedged against walls climb the clearance gradient (last-ditch guard; never resets stuckT — net movement is the sole judge of "escaped").  Only when the GROUND is the thing holding him up.  When the gradient cannot move him — a plateau, or a pocket boxed in — he follows the formation's shared escape path (03b 723-744), built by update()'s prebuild pass: the JS builds it lazily here, but the gate is phase-invariant so the path and the work spend land identically.  (Found live on CONVOY L2 at tick 603.)
    m.wall_t = (m.wall_t - dt).max(0.0);
    if m.stuck_t > 0.4 && (m.wall_t > 0.0 || !line_walkable(field, m.x, m.y, tx, ty, 0.0)) {
        let mut moved2 = false;
        if let Some((nx2, ny2)) = pocket_escape_trial(m, field, dt) {
            m.x = nx2;
            m.y = ny2;
            moved2 = true;
        }
        if !moved2
            && let Some(esc) = &f.esc_path
            && !esc.is_empty()
        {
            // first waypoint ahead of us (skip ones we've already passed)
            let mut k = 0;
            while k < esc.len() - 1 && crate::math::v8_hypot(esc[k].0 - m.x, esc[k].1 - m.y) < 20.0
            {
                k += 1;
            }
            let tgt = esc[k];
            // JS `|| 1` — a zero-guard, not a clamp (03b:737)
            let dl2_raw = crate::math::v8_hypot(tgt.0 - m.x, tgt.1 - m.y);
            let dl2 = if dl2_raw > 0.0 { dl2_raw } else { 1.0 };
            let step = dl2.min(120.0 * dt);
            let nx2 = m.x + (tgt.0 - m.x) / dl2 * step;
            let ny2 = m.y + (tgt.1 - m.y) / dl2 * step;
            if field.clearance_at(nx2, ny2) >= cfg::MEMBER_R {
                m.x = nx2;
                m.y = ny2;
            }
        }
    }

    integrate(
        m,
        field,
        time,
        dt,
        f.dest.is_some(),
        f.state == MoraleState::Routing && !f.rout_hold,
    );
}
// __INTEG__
/// 03b_battle.js integrate — position integration with the axis-wise clearance
/// gate, the six-bearing obstacle slide, the moved flag, the stuck checkpoints
/// (two alternating pairs, net progress over ~0.5 s) and the routing exit.
pub fn integrate(m: &mut Member, field: &Field, time: f64, dt: f64, has_dest: bool, routing: bool) {
    let mut nx = m.x + m.vx * dt;
    let mut ny = m.y + m.vy * dt;
    // each axis is judged on ITS OWN step: a man whose diagonal step is cut off by a wall still walks along it
    let free =
        |x: f64, y: f64| field.clearance_at(x, y) >= cfg::MEMBER_R * 0.8 && field.passable(x, y);
    let bx = !free(nx, m.y) || !free(nx, ny); // no step in x
    let by = !free(m.x, ny) || !free(nx, ny); // no step in y
    let spd = crate::math::v8_hypot(m.vx, m.vy); // JS Math.hypot
    // the slide looks for free ground nearest the direction he WANTS to go
    let dl = crate::math::v8_hypot(m.dvx, m.dvy); // JS Math.hypot(m.dvx || 0, m.dvy || 0)
    let want = if dl > 1.0 {
        v8_trig::atan2(m.dvy, m.dvx)
    } else {
        v8_trig::atan2(m.vy, m.vx)
    };
    if bx && by {
        // pinned or embedded: snap out to the nearest clear point
        m.vx = 0.0;
        m.vy = 0.0;
        m.wall_t = 0.3; // the ground itself refused this step
        if field.clearance_at(m.x, m.y) < cfg::MEMBER_R * 0.8 {
            let p = field.nearest_clear_point(m.x, m.y, cfg::MEMBER_R);
            m.x = p.0;
            m.y = p.1;
            m.moved = true;
        } else if spd > 1.0 || dl > 1.0 {
            // slide along the obstacle, feeling his way at half his pace
            let step = spd.max(dl.min(m.speed) * 0.5);
            for off in [0.5, -0.5, 1.0, -1.0, 1.6, -1.6] {
                let a = want + off;
                let ex = m.x + v8_trig::cos(a) * step * dt;
                let ey = m.y + v8_trig::sin(a) * step * dt;
                if free(ex, ey) {
                    m.x = ex.clamp(4.0, field.w - 4.0);
                    m.y = ey.clamp(4.0, field.h - 4.0);
                    m.moved = true;
                    // keep the velocity that actually happened
                    m.vx = v8_trig::cos(a) * step;
                    m.vy = v8_trig::sin(a) * step;
                    break;
                }
            }
        }
    } else {
        if bx {
            nx = m.x;
            m.vx = 0.0;
            m.wall_t = 0.15;
        }
        if by {
            ny = m.y;
            m.vy = 0.0;
            m.wall_t = 0.15;
        }
        m.x = nx.clamp(4.0, field.w - 4.0);
        m.y = ny.clamp(4.0, field.h - 4.0);
    }
    m.moved = m.vx.abs() + m.vy.abs() > 8.0;
    // stuck detection by net progress: two alternating checkpoints ~0.5 s apart
    let hl_debug = std::env::var("HL_DEBUG").ok() == Some(m.id.to_string());
    if hl_debug {
        eprintln!(
            "HL enter t={:.4} id={} h_t={:?} h_flip={:?} moved={}",
            time, m.id, m.h_t, m.h_flip, m.moved
        );
    }
    if m.h_t.is_none() || time >= m.h_t.unwrap() {
        m.h_t = Some(time + 0.5);
        m.h_flip = Some(!m.h_flip.unwrap_or(false));
        if m.h_flip.unwrap_or(false) {
            m.hx = Some(m.x);
            m.hy = Some(m.y);
        } else {
            m.hx2 = Some(m.x);
            m.hy2 = Some(m.y);
        }
    }
    let spacing = tables::unit(m.type_key).spacing;
    // D27: a man is only "wanting" when he actually misses his place by more than a dressing error — never merely because his cohort has an order (the old `|| has_dest` clause read every man waiting at his slot while the anchor caught up as a stuck man, capping the stuck clock on clean courses)
    let _ = has_dest;
    let wants = m.dev > spacing * 2.5;
    if wants {
        let dxa = match (m.hx, m.hy) {
            (Some(hx), Some(hy)) => (m.x - hx).abs() + (m.y - hy).abs(),
            _ => 99.0,
        };
        let dxb = match (m.hx2, m.hy2) {
            (Some(hx), Some(hy)) => (m.x - hx).abs() + (m.y - hy).abs(),
            _ => 99.0,
        };
        let dx1 = dxa.min(dxb);
        if dx1 < 6.0 {
            m.stuck_t = (m.stuck_t + dt).min(3.0);
        } else {
            m.stuck_t = (m.stuck_t - dt * 2.0).max(0.0);
        }
    } else {
        m.stuck_t = (m.stuck_t - dt * 2.0).max(0.0); // nothing to want: not stuck
    }
    // routing members exit the field at the boundary
    if routing && (m.x <= 8.0 || m.x >= field.w - 8.0 || m.y <= 8.0 || m.y >= field.h - 8.0) {
        m.dead = true;
        m.fled = Some(true);
    }
}

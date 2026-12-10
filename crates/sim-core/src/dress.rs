//! dress.rs
//! Produces: dressNeeded + dressRanks — the post-march rank dressing (03_sim.js
//! 1397-1531): men a wheel or a squeeze left on the wrong side of comrades in
//! place cannot push through them (bodies are hard); once the body has stood
//! still a moment they take the nearest free places, by the chain-and-fill rule.
//! Consumes: battle.rs, sim-data.
//! PARITY: Float32Array uOf/vOf mirrored at store; stable sorts match V8;
//! the after-sum uses v8_hypot (JS Math.hypot).

#![allow(clippy::needless_range_loop)]
#![allow(clippy::collapsible_if)]
#![allow(clippy::type_complexity)]
#![allow(clippy::neg_cmp_op_on_partial_ord)]
#![allow(unused_assignments)]

use crate::battle::{Battle, CoreState, form, form_mut, mem, mem_mut};
use crate::math::v8_hypot;
use crate::v8_trig;
use bevy_ecs::world::World;
use sim_data::config::cfg;
use std::cmp::Ordering as StdOrdering;

impl Battle {
    /// 03_sim.js dressNeeded (1397-1402).
    pub fn dress_needed(core: &CoreState, world: &World, fi: usize) -> bool {
        let f = form(core, world, fi);
        let lim = f.spacing * cfg::DRESS_DEV;
        let long = f._dress_t > cfg::DRESS_LONG;
        let mut max_jam_dev: Option<f64> = None;
        let mut max_jam_stuck: Option<f64> = None;
        for &mi in &f.members {
            let m = mem(core, world, mi);
            if m.dev > lim {
                max_jam_dev = Some(max_jam_dev.map_or(m.dev, |v: f64| v.max(m.dev)));
                max_jam_stuck = Some(max_jam_stuck.map_or(m.stuck_t, |v: f64| v.max(m.stuck_t)));
            }
            if m.dev > lim && (long || m.stuck_t > cfg::DRESS_STUCK) {
                return true;
            }
        }
        false
    }

    /// 03_sim.js dressRanks (1404-1531) — re-seat the jammed men into the free
    /// places of the rank they stand in; returns the men re-seated (0 when
    /// nothing would be gained).
    pub fn dress_ranks(core: &mut CoreState, world: &mut World, fi: usize) -> usize {
        let members = form(core, world, fi).members.clone();
        let n = members.len();
        let files = form(core, world, fi).files;
        let ranks = form(core, world, fi).lattice_ranks;
        let sp = form(core, world, fi).spacing;
        let dep = form(core, world, fi).depth;
        let n_s = form(core, world, fi).slot_count;
        if n == 0 || files == 0 || n_s == 0 || ranks == 0 {
            return 0;
        }
        let comp = if form(core, world, fi).compress_t > 0.0 {
            0.88
        } else {
            1.0
        };
        let facing = form(core, world, fi).facing;
        let fx = v8_trig::cos(facing);
        let fy = v8_trig::sin(facing);
        let rx = -fy;
        let ry = fx;
        let ax = form(core, world, fi).anchor_x;
        let ay = form(core, world, fi).anchor_y;
        let lim = sp * cfg::DRESS_DEV;
        let long = form(core, world, fi)._dress_t > cfg::DRESS_LONG;
        let n_in_row =
            |r: usize| -> usize { (files as usize).min(n_s.saturating_sub(r * files as usize)) };
        let v_row = |r: usize| -> f64 { -(r as f64 - (ranks as f64 - 1.0) / 2.0) * dep * comp };
        let mut u_of = vec![0.0f64; n];
        let mut v_of = vec![0.0f64; n];
        let mut mover = vec![0u8; n];
        let mut pinned = vec![0u8; n];
        let mut row_men: Vec<Vec<usize>> = vec![Vec::new(); ranks as usize];
        let mut row_free: Vec<Vec<usize>> = vec![Vec::new(); ranks as usize];
        let mut taken = vec![0u8; n_s];
        let mut any = false;
        for i in 0..n {
            let m = mem(core, world, members[i]);
            let dx = m.x - ax;
            let dy = m.y - ay;
            // Float32Array stores in the JS
            u_of[i] = (dx * rx + dy * ry) as f32 as f64;
            v_of[i] = (dx * fx + dy * fy) as f32 as f64;
            let has_place = m.slot >= 0 && (m.slot as usize) < n_s;
            // JS Math.round (03_sim 1426) — floor(x + 0.5), not Rust's
            // half-away-from-zero round
            let row = ((-v_of[i] / (dep * comp) + (ranks as f64 - 1.0) / 2.0 + 0.5)
                .floor()
                .clamp(0.0, ranks as f64 - 1.0)) as usize;
            let jammed = m.dev > lim && (long || m.stuck_t > cfg::DRESS_STUCK);
            if !has_place || jammed {
                mover[i] = 1;
                any = true;
                row_men[row].push(i);
            } else if m.dev > lim {
                pinned[i] = 1;
            } else {
                let r = ((m.slot as usize) / files as usize).min(ranks as usize - 1);
                row_men[r].push(i);
            }
        }
        if !any {
            return 0;
        }
        // the places each rank may hand out: all of its own, less the late walkers'
        for i in 0..n {
            if pinned[i] != 0 {
                let s = mem(core, world, members[i]).slot as usize;
                taken[s] = 1;
            }
        }
        for r in 0..ranks as usize {
            for k in 0..n_in_row(r) {
                let s = r * files as usize + k;
                if taken[s] == 0 {
                    row_free[r].push(s);
                }
            }
        }
        // the chain-and-fill: men between a re-seated man and an empty place in
        // another rank step up into it, one rank each
        let mut holder = vec![-1i32; n_s];
        for i in 0..n {
            if mover[i] == 0 {
                let s = mem(core, world, members[i]).slot;
                if s >= 0 && (s as usize) < n_s {
                    holder[s as usize] = i as i32;
                }
            }
        }
        let slot_u = |s: usize| -> f64 {
            ((s % files as usize) as f64 - (files as f64 - 1.0) / 2.0) * sp * comp
        };
        let mut chain_touched = vec![0u8; ranks as usize];
        let mut no_chain = vec![0u8; n];
        for r in 0..ranks as usize {
            let mut guard = 0usize;
            while row_men[r].len() > row_free[r].len() && guard < n + 8 {
                guard += 1;
                let mi = row_men[r]
                    .iter()
                    .copied()
                    .find(|&i| mover[i] != 0 && no_chain[i] == 0);
                let mi = match mi {
                    Some(i) => i,
                    None => break,
                };
                let mut holes: Vec<usize> = Vec::new();
                for s in 0..n_s {
                    if holder[s] < 0 && (s / files as usize) != r {
                        holes.push(s);
                    }
                }
                holes.sort_by(|&a, &b| {
                    let da = ((a / files as usize) as f64 - r as f64).abs();
                    let db = ((b / files as usize) as f64 - r as f64).abs();
                    let ord = da.partial_cmp(&db).unwrap_or(StdOrdering::Equal);
                    ord.then_with(|| {
                        let ua = (slot_u(a) - u_of[mi]).abs();
                        let ub = (slot_u(b) - u_of[mi]).abs();
                        ua.partial_cmp(&ub).unwrap_or(StdOrdering::Equal)
                    })
                });
                let mut chained = false;
                let mut used_path: Option<(usize, Vec<(usize, usize, usize)>)> = None;
                'holes: for hole in &holes {
                    let d = (r as i64 - ((hole / files as usize) as i64)).signum();
                    let mut path: Vec<(usize, usize, usize)> = Vec::new();
                    let mut cur = *hole as i32;
                    let mut rr = (hole / files as usize) as i64 + d;
                    while rr >= 0 && (rr as usize) < ranks as usize {
                        let rru = rr as usize;
                        let mut s_best: i64 = -1;
                        let mut bd = f64::INFINITY;
                        for &i in &row_men[rru] {
                            if mover[i] != 0 {
                                continue;
                            }
                            let dd = (u_of[i] - slot_u(cur as usize)).abs();
                            if dd < bd {
                                bd = dd;
                                s_best = i as i64;
                            }
                        }
                        if s_best < 0 {
                            break;
                        }
                        path.push((rru, s_best as usize, (cur as usize) / files as usize));
                        cur = mem(core, world, members[s_best as usize]).slot;
                        if rru == r {
                            chained = true;
                            break;
                        }
                        rr += d;
                    }
                    if chained {
                        used_path = Some((mi, path));
                        break 'holes;
                    }
                }
                if let Some((mi, path)) = used_path {
                    for (from, s, to) in &path {
                        if let Some(posn) = row_men[*from].iter().position(|&x| x == *s) {
                            row_men[*from].remove(posn);
                        }
                        row_men[*to].push(*s);
                        chain_touched[*from] = 1;
                        chain_touched[*to] = 1;
                    }
                    no_chain[mi] = 0; // (the JS leaves no_chain untouched here)
                    continue;
                }
                no_chain[mi] = 1;
                let mut best: i64 = -1;
                let mut best_d = f64::INFINITY;
                let mut best_r = 0usize;
                for &i in &row_men[r] {
                    if mover[i] == 0 {
                        continue;
                    }
                    for dir in [-1i64, 1i64] {
                        let mut r2 = r as i64 + dir;
                        while r2 >= 0 && (r2 as usize) < ranks as usize {
                            let r2u = r2 as usize;
                            if row_men[r2u].len() < row_free[r2u].len() {
                                let dd = (v_of[i] - v_row(r2u)).abs();
                                if dd < best_d {
                                    best_d = dd;
                                    best = i as i64;
                                    best_r = r2u;
                                }
                                break;
                            }
                            r2 += dir;
                        }
                    }
                }
                if best < 0 {
                    break;
                }
                let bi = best as usize;
                if let Some(posn) = row_men[r].iter().position(|&x| x == bi) {
                    row_men[r].remove(posn);
                }
                row_men[best_r].push(bi);
            }
        }
        // along each rank, in order: the men standing there take its places left to right
        let mut new_slot = vec![-1i32; n];
        for r in 0..ranks as usize {
            let list = &row_men[r];
            let untouched = chain_touched[r] == 0 && !list.iter().any(|&i| mover[i] != 0);
            if untouched {
                continue;
            }
            let mut sorted = list.clone();
            sorted.sort_by(|&a, &b| u_of[a].partial_cmp(&u_of[b]).unwrap_or(StdOrdering::Equal));
            for k in 0..sorted.len().min(row_free[r].len()) {
                new_slot[sorted[k]] = row_free[r][k] as i32;
            }
        }
        for i in 0..n {
            if new_slot[i] < 0 {
                new_slot[i] = mem(core, world, members[i]).slot;
            }
        }
        // worth it only if the jammed men end up markedly nearer than they stand now
        let place = |s: i32, sx: f64, sy: f64| -> (f64, f64) {
            let su = s as usize;
            let col = (su % files as usize) as f64;
            let row = (su / files as usize) as f64;
            (
                sx + rx * (col - (files as f64 - 1.0) / 2.0) * sp * comp - fx * v_row(row as usize),
                sy + ry * (col - (files as f64 - 1.0) / 2.0) * sp * comp - fy * v_row(row as usize),
            )
        };
        let mut before = 0.0;
        let mut after = 0.0;
        for i in 0..n {
            if mover[i] == 0 {
                continue;
            }
            let m = mem(core, world, members[i]);
            let p = place(new_slot[i], ax, ay);
            before += m.dev;
            after += v8_hypot(p.0 - m.x, p.1 - m.y);
        }
        if std::env::var("DRESS_DEBUG").is_ok() {
            eprintln!(
                "dress t={:.3} before={:.15} after={:.15}",
                core.time, before, after
            );
        }
        if std::env::var("DRESS_DEBUG").is_ok() {
            eprintln!("dress new_slot={:?}", new_slot);
        }
        if !(after <= before * cfg::DRESS_GAIN) {
            return 0;
        }
        let mut changed = 0usize;
        for i in 0..n {
            let mi = members[i];
            if new_slot[i] != mem(core, world, mi).slot {
                mem_mut(core, world, mi).slot = new_slot[i];
                changed += 1;
            }
        }
        form_mut(core, world, fi).free_slots.clear();
        let mut occupied = vec![0u8; n_s];
        for m in form(core, world, fi).members.iter() {
            let s = mem(core, world, *m).slot;
            if s >= 0 && (s as usize) < n_s {
                occupied[s as usize] = 1;
            }
        }
        for (i, o) in occupied.iter().enumerate() {
            if *o == 0 {
                form_mut(core, world, fi).free_slots.push(i as i32);
            }
        }
        form_mut(core, world, fi).dirty = true;
        changed
    }
}

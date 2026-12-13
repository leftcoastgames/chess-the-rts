//! probe_trace.rs — SCRATCH (turn 3): a per-second time series of one passage cell, to see WHEN the holder opens and whether it closes.  Run:
//!   PASSAGE_COURSE=PASSAGE-FRONT PASSAGE_LEVEL=1 PASSAGE_STYLE=DRILL cargo test -p sim-core --release --test probe_trace -- --nocapture
//! Consumes: sim_core::trials, sim_core::styles; reads public fields alongside the engine's own P16_DEBUG lines.
use sim_core::battle::Formation;
use sim_core::styles::Style;
use sim_core::trials;
use std::collections::HashSet;

/// a holder's place is its CLOSED lattice slot — where the man would stand
/// if no lane had opened (P16 moves places before anyone is touched)
fn closed_place(f: &Formation, si: usize) -> (f64, f64) {
    let s = &f.slots[si];
    match &f.pass_frame {
        Some(fr) if fr.off.len() == f.slots.len() => {
            (s.x - f.pass_k * fr.off[si].0, s.y - f.pass_k * fr.off[si].1)
        }
        _ => (s.x, s.y),
    }
}

#[test]
fn probe_trace() {
    // a scratch probe: off in the plain suite, on for the verification run
    if std::env::var("PROBE_TRACE").is_err() {
        eprintln!("probe_trace: skipped (set PROBE_TRACE=1 to run it)");
        return;
    }
    let course = std::env::var("PASSAGE_COURSE").unwrap_or_else(|_| "PASSAGE-FRONT".into());
    let level: usize = std::env::var("PASSAGE_LEVEL")
        .unwrap_or_else(|_| "1".into())
        .parse()
        .unwrap();
    let key = std::env::var("PASSAGE_STYLE").unwrap_or_else(|_| "DRILL".into());
    let style = Style::from_key(&key).expect("style key");
    let every: usize = std::env::var("PASSAGE_EVERY")
        .unwrap_or_else(|_| "30".into())
        .parse()
        .unwrap();
    let t_lo: f64 = std::env::var("PASSAGE_T0")
        .unwrap_or_else(|_| "1000".into())
        .parse()
        .unwrap();
    let t_hi: f64 = std::env::var("PASSAGE_T1")
        .unwrap_or_else(|_| "-1".into())
        .parse()
        .unwrap();
    let ticks = trials::window_ticks(&course, level);
    let (mut b, watches) = trials::setup_trial(&course, level);
    b.set_style(style);
    let nw = watches.len();
    let is_mover: Vec<bool> = watches
        .iter()
        .map(|w| w.order.is_some() || w.place.is_some())
        .collect();
    let mover0 = (0..nw).find(|&k| is_mover[k]);
    let mut worst_ever = vec![0.0f64; nw];
    let mut worst_t = vec![0.0f64; nw];
    let mut coh_min = vec![100.0f64; nw];
    let mut plan_seen: HashSet<(usize, usize)> = Default::default();
    println!("== {course} L{level} {} ({ticks} ticks)", style.key());
    for tick in 0..ticks {
        b.update(1.0 / 30.0);
        let t = (tick + 1) as f64 / 30.0;
        // the reference frame for "where does the stand sit": the first mover
        let (mx, my, mfx, mfy) = match mover0 {
            Some(k) => {
                let m = b.form(watches[k].formation);
                (
                    m.anchor_x,
                    m.anchor_y,
                    sim_core::v8_trig::cos(m.facing),
                    sim_core::v8_trig::sin(m.facing),
                )
            }
            None => (0.0, 0.0, 1.0, 0.0),
        };
        let (mlx, mly) = (-mfy, mfx);
        for (k, w) in watches.iter().enumerate() {
            if is_mover[k] {
                continue;
            }
            let f = b.form(w.formation);
            coh_min[k] = coh_min[k].min(f.cohesion);
            // LINK: the geometry the engine's window sees, recomputed from public fields — g, v_d, the window threshold, fresh
            if t > t_lo && t < t_hi {
                for (kp, wp) in watches.iter().enumerate() {
                    if !is_mover[kp] || wp.formation == w.formation {
                        continue;
                    }
                    let p = b.form(wp.formation);
                    let Some(d) = p.dest else { continue };
                    let dist = ((p.anchor_x - d.0).powi(2) + (p.anchor_y - d.1).powi(2)).sqrt();
                    let fx = sim_core::v8_trig::cos(p.facing);
                    let fy = sim_core::v8_trig::sin(p.facing);
                    let lx = -fy;
                    let ly = fx;
                    let (mut h_along, mut lo, mut hi_l) = (0.0f64, f64::MAX, f64::MIN);
                    for s in &f.slots {
                        let rx = s.x - f.anchor_x;
                        let ry = s.y - f.anchor_y;
                        h_along = h_along.max((rx * fx + ry * fy).abs());
                        let l = rx * lx + ry * ly;
                        lo = lo.min(l);
                        hi_l = hi_l.max(l);
                    }
                    let mut p_along = 0.0f64;
                    for s in &p.slots {
                        let rx = s.x - p.anchor_x;
                        let ry = s.y - p.anchor_y;
                        p_along = p_along.max((rx * fx + ry * fy).abs());
                    }
                    let hx = f.anchor_x - p.anchor_x;
                    let hy = f.anchor_y - p.anchor_y;
                    let ahead = hx * fx + hy * fy;
                    let lat = hx * lx + hy * ly;
                    let g = ahead - p_along - h_along;
                    let v_d = p.avx * fx + p.avy * fy;
                    let body_r = 5.46;
                    let need = body_r * 2.0 + 1.6;
                    let a_closed = 0.5 * p.files as f64 * p.spacing;
                    let b_lat = 0.5 * (hi_l - lo);
                    let reach = a_closed + b_lat + lat.abs() + need;
                    let thr = v_d * (1.25 * reach / 24.0 + 0.6);
                    let genuine = dist > p.spacing * 4.0;
                    let fresh = genuine
                        && v_d > 0.0
                        && lat + a_closed > lo - need
                        && lat - a_closed < hi_l + need
                        && g <= thr;
                    let thr_open = v_d * (31.6 / 24.0 + 0.6);
                    println!(
                        "LINK t={:5.1} g={:7.1} v_d={:5.2} v_thr={:7.1} lat={:6.1} reach={:6.1} thr={:7.1} fresh={} | open_thr(v_d*walk/24+0.6s)={:7.1} k={:.2}",
                        t, g, v_d, thr, lat, reach, thr, fresh, thr_open, f.pass_k
                    );
                }
            }
            if let Some(fr) = &f.pass_frame
                && plan_seen.insert((k, fr.passer))
            {
                let (mut total, mut nm) = (0.0f64, 0usize);
                for o in &fr.off {
                    let d = (o.0 * o.0 + o.1 * o.1).sqrt();
                    total += d;
                    if d > 0.5 {
                        nm += 1;
                    }
                }
                println!(
                    "PLAN holder#{k} t={:5.1} passer={} facing={:.4} origin=({:.1},{:.1}) pitch={:.1} bands={:?} walk={:.1} mean={:.1} movers={} k={:.2}",
                    t,
                    fr.passer,
                    fr.facing,
                    fr.ox,
                    fr.oy,
                    fr.pitch,
                    fr.bands,
                    fr.walk,
                    total / fr.off.len().max(1) as f64,
                    nm,
                    f.pass_k
                );
                for (si, o) in fr.off.iter().enumerate() {
                    if (o.0 * o.0 + o.1 * o.1).sqrt() > 0.5 {
                        println!(
                            "   slot {si:3} at ({:7.1},{:7.1}) off=({:6.1},{:6.1})",
                            f.slots[si].x, f.slots[si].y, o.0, o.1
                        );
                    }
                }
                // the plan's own spacing: do two OPEN places sit closer than two bodies can?  (closed lat/aln → open lat/aln)
                let fx = sim_core::v8_trig::cos(fr.facing);
                let fy = sim_core::v8_trig::sin(fr.facing);
                let (lx, ly) = (-fy, fx);
                let to_frame = |x: f64, y: f64| {
                    let rx = x - fr.ox;
                    let ry = y - fr.oy;
                    (rx * lx + ry * ly, rx * fx + ry * fy)
                };
                let mut worst_pairs: Vec<(f64, usize, usize)> = Vec::new();
                for a in 0..f.slots.len() {
                    for bi in a + 1..f.slots.len() {
                        let oa = fr.off.get(a).copied().unwrap_or_default();
                        let ob = fr.off.get(bi).copied().unwrap_or_default();
                        let ax = f.slots[a].x + oa.0;
                        let ay = f.slots[a].y + oa.1;
                        let bx = f.slots[bi].x + ob.0;
                        let by = f.slots[bi].y + ob.1;
                        worst_pairs.push(((ax - bx).hypot(ay - by), a, bi));
                    }
                }
                worst_pairs.sort_by(|p, q| p.0.total_cmp(&q.0));
                for (d, a, bi) in worst_pairs.iter().take(14) {
                    if *d >= 10.92 {
                        break;
                    }
                    let (cal, caa) = to_frame(f.slots[*a].x, f.slots[*a].y);
                    let (cbl, cab) = to_frame(f.slots[*bi].x, f.slots[*bi].y);
                    let oa = fr.off.get(*a).copied().unwrap_or_default();
                    let ob = fr.off.get(*bi).copied().unwrap_or_default();
                    println!(
                        "   CLOSE d={:.2} slot {a:3} closed=({:7.2},{:7.2}) open=({:7.2},{:7.2}) walk={:.1} | slot {bi:3} closed=({:7.2},{:7.2}) open=({:7.2},{:7.2}) walk={:.1}",
                        d,
                        cal,
                        caa,
                        cal + -(oa.0 * fy) + oa.1 * fx,
                        caa + oa.0 * fx + oa.1 * fy,
                        (oa.0 * oa.0 + oa.1 * oa.1).sqrt(),
                        cbl,
                        cab,
                        cbl + -(ob.0 * fy) + ob.1 * fx,
                        cab + ob.0 * fx + ob.1 * fy,
                        (ob.0 * ob.0 + ob.1 * ob.1).sqrt()
                    );
                }
            }
            let members = f.members.clone();
            let mut worst = 0.0f64;
            for &mi in &members {
                let m = b.mem(mi);
                if m.slot < 0 {
                    continue;
                }
                let cp = closed_place(f, m.slot as usize);
                let d = (m.x - cp.0).hypot(m.y - cp.1);
                if d > worst {
                    worst = d;
                }
            }
            if worst > worst_ever[k] {
                worst_ever[k] = worst;
                worst_t[k] = t;
            }
        }
        if (tick + 1) % every != 0 && !(t > t_lo && t < t_hi && tick % 30 == 0) {
            continue;
        }
        // who is touching: the stand's men in friend-contact, placed on the road (lat in the mover's frame) — their lane, their walk, their lag
        if t > t_lo && t < t_hi {
            for (k, w) in watches.iter().enumerate() {
                if is_mover[k] {
                    continue;
                }
                let f = b.form(w.formation);
                let Some(fr) = &f.pass_frame else {
                    continue;
                };
                for &mi in &f.members {
                    let m = b.mem(mi);
                    if m.contact_t <= 0.0 || m.slot < 0 {
                        continue;
                    }
                    let si = m.slot as usize;
                    let s = &f.slots[si];
                    let (cx, cy) = closed_place(f, si);
                    let lat = -(m.x - mx) * mfy + (m.y - my) * mfx;
                    let dband = fr
                        .bands
                        .iter()
                        .map(|b| (lat - b).abs())
                        .fold(f64::MAX, f64::min);
                    let slot_lat = -(s.x - mx) * mfy + (s.y - my) * mfx;
                    // the nearest other body, and whom it belongs to
                    let mut near = (f64::MAX, 0usize, 0.0f64);
                    for (ko, wo) in watches.iter().enumerate() {
                        for &mj in &b.form(wo.formation).members {
                            if mj == mi {
                                continue;
                            }
                            let o = b.mem(mj);
                            let d = (o.x - m.x).hypot(o.y - m.y);
                            if d < near.0 {
                                let ol = -(o.x - mx) * mfy + (o.y - my) * mfx;
                                near = (d, ko, ol);
                            }
                        }
                    }
                    println!(
                        "   TOUCH holder#{k} t={:5.1} man=({:6.1},{:6.1}) lat={:7.2} dband={:5.2} slot_lat={:7.2} off=({:5.1},{:5.1}) dev={:5.1} sk={:.1} | near={} d={:.2} olat={:7.2}",
                        t,
                        m.x,
                        m.y,
                        lat,
                        dband,
                        slot_lat,
                        s.x - cx,
                        s.y - cy,
                        m.dev,
                        m.stuck_t,
                        if is_mover[near.1] { "mover" } else { "stand" },
                        near.0,
                        near.2
                    );
                }
            }
        }
        for (k, w) in watches.iter().enumerate() {
            let f = b.form(w.formation);
            let members = f.members.clone();
            let role = if is_mover[k] { "mover" } else { "holder" };
            let mut ct = 0usize;
            let mut st = 0usize;
            for &mi in &members {
                let m = b.mem(mi);
                if m.contact_t > 0.0 {
                    ct += 1;
                }
                if m.stuck_t > 0.5 {
                    st += 1;
                }
            }
            if is_mover[k] {
                // the completion gate: every man within SLOT_EPS of the FROZEN destination lattice — print the worst offender and the body nearest him
                let (mut dmax, mut wx, mut wy, mut wn) = (0.0f64, 0.0, 0.0, 0usize);
                if let Some(ds) = &f.dest_slots {
                    for &mi in &f.members {
                        let m = b.mem(mi);
                        if m.slot < 0 || m.slot as usize >= ds.len() {
                            continue;
                        }
                        let (tx, ty) = ds[m.slot as usize];
                        let d = (m.x - tx).hypot(m.y - ty);
                        if d > dmax {
                            dmax = d;
                            wx = m.x;
                            wy = m.y;
                            wn = mi;
                        }
                    }
                }
                let mut near = (f64::MAX, 0.0f64, 0.0f64);
                for wo in watches.iter() {
                    if wo.formation == w.formation {
                        continue;
                    }
                    for &mj in &b.form(wo.formation).members {
                        if mj == wn {
                            continue;
                        }
                        let o = b.mem(mj);
                        let d = (o.x - wx).hypot(o.y - wy);
                        if d < near.0 {
                            near = (d, o.x, o.y);
                        }
                    }
                }
                println!(
                    "t={:5.1} {role:<6} anchor=({:7.1},{:6.1}) v={:5.1} dest={:?} mean_dev={:6.1} coh={:5.1} contact={:2} stuck={:2} k={:.2} | dest worst d={:5.2} at ({:6.1},{:6.1}) near d={:5.2} at ({:6.1},{:6.1})",
                    t,
                    f.anchor_x,
                    f.anchor_y,
                    f.avx.hypot(f.avy),
                    f.dest.is_some(),
                    f.mean_dev,
                    f.cohesion,
                    ct,
                    st,
                    f.pass_k,
                    dmax,
                    wx,
                    wy,
                    near.0,
                    near.1,
                    near.2
                );
                continue;
            }
            // where the stand's closed places sit across the mover's course
            let (mut lmin, mut lmax) = (f64::MAX, f64::MIN);
            let (mut amin, mut amax) = (f64::MAX, f64::MIN);
            for (si, _s) in f.slots.iter().enumerate() {
                let (cx, cy) = closed_place(f, si);
                let rx = cx - mx;
                let ry = cy - my;
                let l = rx * mlx + ry * mly;
                let a = rx * mfx + ry * mfy;
                lmin = lmin.min(l);
                lmax = lmax.max(l);
                amin = amin.min(a);
                amax = amax.max(a);
            }
            let mut worst = 0.0f64;
            let mut wj = 0usize;
            for (j, &mi) in members.iter().enumerate() {
                let m = b.mem(mi);
                if m.slot < 0 {
                    continue;
                }
                let cp = closed_place(f, m.slot as usize);
                let d = (m.x - cp.0).hypot(m.y - cp.1);
                if d > worst {
                    worst = d;
                    wj = j;
                }
            }
            let mi = members[wj];
            let m = b.mem(mi);
            let cp = closed_place(f, m.slot.max(0) as usize);
            let s = &f.slots[m.slot.max(0) as usize];
            println!(
                "t={:5.1} {role:<6} anchor=({:7.1},{:6.1}) mean_dev={:6.1} coh={:5.1} contact={:2} stuck={:2} worst={:6.1} (ever {:6.1} @ {:.1}) k={:.2} closed lat=({:6.1},{:6.1}) aln=({:6.1},{:6.1}) | man closed=({:6.1},{:6.1}) now=({:6.1},{:6.1}) slot=({:6.1},{:6.1}) dev={:5.1} sk={:.2} dv=({:5.1},{:5.1}) side={:.2} [coh_min={:.1}]",
                t,
                f.anchor_x,
                f.anchor_y,
                f.mean_dev,
                f.cohesion,
                ct,
                st,
                worst,
                worst_ever[k],
                worst_t[k],
                f.pass_k,
                lmin,
                lmax,
                amin,
                amax,
                cp.0,
                cp.1,
                m.x,
                m.y,
                s.x,
                s.y,
                m.dev,
                m.stuck_t,
                m.dvx,
                m.dvy,
                m.side_t,
                coh_min[k]
            );
        }
    }
}

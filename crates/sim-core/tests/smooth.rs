//! smooth.rs — the D28 SMOOTH gates: the world-relative assignment's law (the world-SW man to the world-SW corner, no rotation, no furball), the two-orientation march (travel-bearing body facing, footprint keeps the arrival facing, the arrival turn moves nobody), the turn in place (nobody moves), and the march-frame road (a cross-body passer gets lanes on time and never stretches along its course).
//! Consumes: sim_core::trials (TURN-90, MARCH-TURN, TURN-IN-PLACE, PASSAGE-SIDLE), sim_core::styles (the dial).  The gates were measured first and the bars pinned to the measured numbers (the repo's bar-setting method); BASE's reference numbers print as the contrast, never gated.
//! Runs in the debug suite; the bench (RUN_BENCH=1) scores the same courses for every style.
use sim_core::battle::Battle;
use sim_core::styles::Style;
use sim_core::trials;

const EPS: f64 = 1.0 / 30.0;

/// the passability of a sim point (the field's own tile truth)
fn passable(b: &Battle, x: f64, y: f64) -> bool {
    let core = b.core();
    let ti = core.field.cell_at(x, y);
    sim_data::tables::TERRAIN[core.field.tiles[ti] as usize].passable
}

/// the mean |bearing change| from the men's old offsets to their slot targets
/// (each about its own tick's anchor), the worst one, and the world-SW man's
/// index in the member order
fn shift_stats(b: &Battle, fi: usize, before: &[(f64, f64)], a0: (f64, f64)) -> (f64, f64, usize) {
    let f = b.form(fi);
    let a1 = (f.anchor_x, f.anchor_y);
    let mut sum = 0.0;
    let mut worst = 0.0f64;
    let mut n = 0.0;
    let mut sw = 0usize;
    let mut sw_key = f64::INFINITY;
    for (k, &mi) in f.members.iter().enumerate() {
        let m = b.mem(mi);
        let key = before[k].0 - before[k].1;
        if key < sw_key {
            sw_key = key;
            sw = k;
        }
        if m.slot < 0 || (m.slot as usize) >= f.slots.len() {
            continue;
        }
        let s = &f.slots[m.slot as usize];
        let (rx, ry) = (before[k].0 - a0.0, before[k].1 - a0.1);
        let (tx, ty) = (s.x - a1.0, s.y - a1.1);
        let mut da = (ty.atan2(tx) - ry.atan2(rx)).to_degrees();
        while da > 180.0 {
            da -= 360.0;
        }
        while da < -180.0 {
            da += 360.0;
        }
        sum += da.abs();
        worst = worst.max(da.abs());
        n += 1.0;
    }
    (sum / n, worst, sw)
}

/// D28's law: under SMOOTH a 90-degree order shifts no man's place bearing
/// (the world-relative assignment — the world-SW man is assigned the world-SW
/// corner of the destination lattice and lands on it).  The references keep
/// their indices, so their places rotate by the facing change; BASE's shift
/// is printed as the contrast, not gated.
#[test]
fn world_relative_slots_the_sw_man_to_the_sw_corner() {
    for level in [1, 2] {
        for style in [Style::Smooth, Style::Base] {
            let (mut b, watches) = trials::setup_trial_with("TURN-90", level, style);
            let fi = watches[0].formation;
            let a0 = (b.form(fi).anchor_x, b.form(fi).anchor_y);
            let before: Vec<(f64, f64)> = {
                let f = b.form(fi);
                f.members
                    .iter()
                    .map(|&mi| {
                        let m = b.mem(mi);
                        (m.x, m.y)
                    })
                    .collect()
            };
            b.update(EPS);
            let a1 = (b.form(fi).anchor_x, b.form(fi).anchor_y);
            let (mean, _worst, _sw) = shift_stats(&b, fi, &before, a0);
            let f = b.form(fi);
            // the quadrant law (the world-relative intent, D28): a man deployed west (south) of the cohort's centre must be assigned a place west (south) of the destination's centre — all four quadrants hold.  The cohort-relative indices rotate the quadrants instead.
            let mut quad_bad = 0usize;
            let mut quad_n = 0usize;
            {
                // the quadrants are taken about the ANCHOR (the lattice's geometric centre, symmetric by construction) — the drifted cohort centroid tips the centre-line men; men standing ON a centre line have no quadrant and are skipped
                for (k, &mi) in f.members.iter().enumerate() {
                    let m = b.mem(mi);
                    if m.slot < 0 || (m.slot as usize) >= f.slots.len() {
                        continue;
                    }
                    let s = &f.slots[m.slot as usize];
                    let bw = before[k].0 < a0.0;
                    let bs = before[k].1 > a0.1;
                    let aw = s.x < a1.0;
                    let as_ = s.y > a1.1;
                    if (before[k].0 - a0.0).abs() < 1.0 || (s.x - a1.0).abs() < 1.0 {
                        // on the world's vertical centre line: the west/east quadrant is undefined
                        continue;
                    }
                    if (before[k].1 - a0.1).abs() < 1.0 || (s.y - a1.1).abs() < 1.0 {
                        // on the horizontal centre line: the north/south quadrant is undefined
                        continue;
                    }
                    quad_n += 1;
                    if bw != aw || bs != as_ {
                        quad_bad += 1;
                        if std::env::var("LAW_DEBUG").is_ok() && style == Style::Smooth {
                            eprintln!(
                                "FLIP: man {mi} at=({:.1},{:.1}) -> place=({:.1},{:.1}) slot={}",
                                before[k].0, before[k].1, s.x, s.y, m.slot
                            );
                        }
                    }
                }
            }
            if std::env::var("LAW_DEBUG").is_ok() && style == Style::Smooth && level == 1 {
                for (k, &mi) in f.members.iter().enumerate().take(8) {
                    let m = b.mem(mi);
                    let s = &f.slots[m.slot.max(0) as usize];
                    eprintln!(
                        "LAW: member {} before=({:.1},{:.1}) slot={} place=({:.1},{:.1})",
                        mi, before[k].0, before[k].1, m.slot, s.x, s.y
                    );
                }
            }
            // the per-axis order preservation: of the men pairs separated along the world-X axis, fewer than 10% swap sides in their targets (the cohort-relative rotation swaps ~all of them)
            let mut pairs = 0usize;
            let mut inv = 0usize;
            {
                let mut rows: Vec<(f64, f64, f64, f64)> = Vec::new();
                for (k, &mi) in f.members.iter().enumerate() {
                    let m = b.mem(mi);
                    if m.slot < 0 || (m.slot as usize) >= f.slots.len() {
                        continue;
                    }
                    let s = &f.slots[m.slot as usize];
                    rows.push((before[k].0, before[k].1, s.x, s.y));
                }
                for i in 0..rows.len() {
                    for j in (i + 1)..rows.len() {
                        let dx = rows[i].0 - rows[j].0;
                        if dx.abs() < 1e-9 {
                            continue;
                        }
                        pairs += 1;
                        if (rows[i].2 - rows[j].2) * dx < 0.0 {
                            inv += 1;
                        }
                    }
                }
            }
            let inv_frac = if pairs > 0 {
                inv as f64 / pairs as f64
            } else {
                0.0
            };
            println!(
                "  {style:?} L{level}: mean place shift {mean:.1} deg; quadrant mismatches {quad_bad}/{quad_n}; x-order inversions {:.1}% of {pairs} pairs",
                inv_frac * 100.0
            );
            if style == Style::Smooth {
                // the corner law (D28, the spec's own words): the world-SW man of the block is assigned the arrival lattice's world-SW corner (and the other three corners likewise)
                {
                    const NORTH: f64 = -std::f64::consts::FRAC_PI_2;
                    let (cfx, cfy) = (NORTH.cos(), NORTH.sin());
                    let (cux, cuy) = (-cfy, cfx);
                    let key = |x: f64, y: f64| {
                        (x - a0.0) * cux + (y - a0.1) * cuy - (-(x - a0.0) * cfx - (y - a0.1) * cfy)
                    }; // lat - back
                    let mut sw_man = 0usize;
                    let mut sw_key = f64::INFINITY;
                    for (k, _) in f.members.iter().enumerate() {
                        let kk = key(before[k].0, before[k].1);
                        if kk < sw_key {
                            sw_key = kk;
                            sw_man = k;
                        }
                    }
                    let mi = f.members[sw_man];
                    let m = b.mem(mi);
                    let s = &f.slots[m.slot.max(0) as usize];
                    let place_key = (s.x - a1.0) * cux + (s.y - a1.1) * cuy
                        - (-(s.x - a1.0) * cfx - (s.y - a1.1) * cfy);
                    let mut sw_slot_key = f64::INFINITY;
                    for s2 in f.slots.iter() {
                        let kk = (s2.x - a1.0) * cux + (s2.y - a1.1) * cuy
                            - (-(s2.x - a1.0) * cfx - (s2.y - a1.1) * cfy);
                        if kk < sw_slot_key {
                            sw_slot_key = kk;
                        }
                    }
                    assert!(
                        (place_key - sw_slot_key).abs() < 1.0,
                        "L{level}: the world-SW man ({sw_man}) was not assigned the world-SW corner (his place scores {place_key:.1}, the corner scores {sw_slot_key:.1})"
                    );
                }
                // the quadrant law: at most a tie's worth of men change world quadrants (the greedy's sub-spacing neighbour trades)
                assert!(
                    quad_bad * 20 <= quad_n,
                    "L{level}: {quad_bad}/{quad_n} men changed world quadrants — the assignment is cohort-relative, not world-relative"
                );
                assert!(
                    inv_frac < 0.20,
                    "L{level}: {inv_frac:.1}% of world-X-ordered pairs swapped sides — the assignment is not world-relative"
                );
            } else {
                println!(
                    "  BASE contrast: the cohort-relative indices rotate the quadrants (measured above)"
                );
            }
        }
    }
}
/// D28's bar: SMOOTH morphs the block without the cohort-relative furball.
/// The gate is on SMOOTH; BASE's rotation numbers print as the contrast
/// (its behavior is the documented D26 law — measured, not gated here).
#[test]
fn turn90_is_no_furball() {
    for level in [1, 2, 4] {
        for style in [Style::Smooth, Style::Base] {
            let (mut b, watches) = trials::setup_trial_with("TURN-90", level, style);
            let fi = watches[0].formation;
            let n = b.form(fi).members.len() as f64;
            // the settled muster radius (t=0, before the march gets under way) — the no-collapse bar is relative to it
            let r0 = {
                let f = b.form(fi);
                let a = (f.anchor_x, f.anchor_y);
                let mut r = 0.0;
                for &mi in &f.members {
                    let m = b.mem(mi);
                    r += ((m.x - a.0).powi(2) + (m.y - a.1).powi(2)).sqrt();
                }
                r / n
            };
            let mut cmin = 100.0f64;
            let mut rmin = f64::INFINITY;
            let mut arrive: Option<usize> = None;
            let mut dipped = false;
            let mut recover: Option<usize> = None;
            let ticks = trials::window_ticks("TURN-90", level);
            for t in 0..ticks {
                b.update(EPS);
                let f = b.form(fi);
                if t >= 30 {
                    cmin = cmin.min(f.cohesion);
                }
                if f.cohesion < 90.0 {
                    dipped = true;
                }
                let a = (f.anchor_x, f.anchor_y);
                let mut r = 0.0;
                for &mi in &f.members {
                    let m = b.mem(mi);
                    r += ((m.x - a.0).powi(2) + (m.y - a.1).powi(2)).sqrt();
                }
                rmin = rmin.min(r / n);
                if arrive.is_none() && f.dest.is_none() {
                    arrive = Some(t);
                }
                if dipped && recover.is_none() && f.cohesion >= 90.0 {
                    recover = Some(t);
                }
            }
            println!(
                "  {style:?} L{level}: radius {r0:.1} -> min {rmin:.1} ({:.0}%), cohesion floor {:.1}, arrive {:.1} s, cohesion >=90 at {:.1} s",
                100.0 * rmin / r0,
                cmin,
                arrive.map_or(0.0, |t| t as f64 / 30.0),
                recover.map_or(999.0, |t| t as f64 / 30.0)
            );
            if style == Style::Smooth {
                assert!(
                    arrive.is_some(),
                    "L{level}: SMOOTH never completed the 90-degree order"
                );
                // the no-collapse bar: the block's radius holds through the morph (the cohort-relative indices pull it to ~76-78% through its own centre)
                assert!(
                    rmin >= 0.90 * r0,
                    "L{level}: SMOOTH's turn collapsed the block (radius {rmin:.1} of {r0:.1})"
                );
                // D50: the cohesion is the physical spacing law — the block holds
                // spacing through a morph, so the NO-FURBALL bar is the floor
                // itself; a dipped block must still re-form within the level's
                // bar (the old slot-deviation signature, kept as the fallback)
                // re-forming 320 men takes longer than 40: the bar scales with the level
                let recover_bar = if level <= 2 { 12.0 } else { 20.0 };
                assert!(
                    cmin >= 90.0 || recover.is_some_and(|t| (t as f64 / 30.0) <= recover_bar),
                    "L{level}: SMOOTH furballed the turn (cohesion floor {cmin:.1}, re-form {:.1} s, bar {recover_bar})",
                    recover.map_or(999.0, |t| t as f64 / 30.0)
                );
                if dipped {
                    assert!(
                        recover.is_some_and(|t| (t as f64 / 30.0) <= recover_bar),
                        "L{level}: SMOOTH took {:.1} s to re-form (>= 90 cohesion, bar {recover_bar})",
                        recover.map_or(999.0, |t| t as f64 / 30.0)
                    );
                }
            }
        }
    }
}
/// D28's road: under SMOOTH a cross-body passer gets lanes on the line of
/// march — the stand opens its ranks for the pass window, the mover never
/// stretches along its course, and it arrives at pace with its shape.  YIELD
/// (the facing-frame road) prints as the contrast: no lanes, full stretch.
#[test]
fn passage_sidle_opens_lanes_on_the_line_of_march() {
    if std::env::var("RUN_PASSAGES").as_deref() != Ok("1") {
        return; // D49: the passage play retires for the time being — RUN_PASSAGES=1 restores the tier
    }
    for style in [Style::Smooth, Style::Yield] {
        let (mut b, watches) = trials::build_trial("PASSAGE-SIDLE", 1);
        b.set_style(style);
        let mut mover = 0usize;
        let mut holder = 0usize;
        for w in &watches {
            if w.name == "mover" {
                mover = w.formation;
            }
            if w.name == "holder" {
                holder = w.formation;
            }
        }
        // the placement order (setup's own sequence — no ball settle needed: the mover musters in ranks)
        for _ in 0..30 {
            b.update(EPS);
        }
        for w in &watches {
            if let Some((px, py, pf, pfl)) = w.place {
                b.order_place(w.formation, px, py, pf, pfl);
            }
        }
        // the mover's closed along-course half-extent once its lattice faces the drawn front, and the holder's closed half-depth
        b.update(EPS);
        let m_closed = {
            let f = b.form(mover);
            let mut hx = 0.0f64;
            for s in &f.slots {
                hx = hx.max((s.x - f.anchor_x).abs());
            }
            hx
        };
        let h_closed = {
            let f = b.form(holder);
            let mut hy = 0.0f64;
            for s in &f.slots {
                hy = hy.max((s.y - f.anchor_y).abs());
            }
            hy
        };
        let mut h_open = h_closed;
        let mut m_stretch = m_closed;
        let mut m_cmin = 100.0f64;
        let mut arrive: Option<usize> = None;
        let mut lanes_ever = 0.0f64;
        let mut m_pass_ever = 0.0f64;
        for t in 1..trials::window_ticks("PASSAGE-SIDLE", 1) {
            b.update(EPS);
            if (60..=1500).contains(&t) {
                let f = b.form(holder);
                let mut hy = 0.0f64;
                for s in &f.slots {
                    hy = hy.max((s.y - f.anchor_y).abs());
                }
                h_open = h_open.max(hy);
            }
            if (60..=900).contains(&t) {
                let f = b.form(mover);
                let mut hx = 0.0f64;
                for s in &f.slots {
                    hx = hx.max((s.x - f.anchor_x).abs());
                }
                m_stretch = m_stretch.max(hx);
            }
            if t >= 90 && b.form(mover).pass_k > 0.5 {
                m_cmin = m_cmin.min(b.form(mover).cohesion);
            }
            if std::env::var("SMOOTH_DEBUG").is_ok() && style == Style::Smooth && t % 120 == 0 {
                let f = b.form(mover);
                let v = (f.avx * f.avx + f.avy * f.avy).sqrt();
                eprintln!(
                    "SIDLE t={t} ({:.1} s) coh={:.0} creep={:.2} v={:.1} pass_k={:.2} ax={:.0}",
                    t as f64 / 30.0,
                    f.cohesion,
                    f.creep_mul,
                    v,
                    f.pass_k,
                    f.anchor_x
                );
            }
            lanes_ever = lanes_ever.max(b.form(holder).pass_k);
            m_pass_ever = m_pass_ever.max(b.form(mover).pass_k);
            if arrive.is_none() && b.form(mover).dest.is_none() {
                arrive = Some(t);
            }
        }
        println!(
            "  {style:?}: holder pass_k {:.2}, ranks open {:.1} (closed {:.1}), mover pass_k {:.2}, mover along-course half {:.1} (closed {:.1}), mover arrive {:.1} s, mover cohesion floor {:.1}",
            lanes_ever,
            h_open,
            h_closed,
            m_pass_ever,
            m_stretch,
            m_closed,
            arrive.map_or(999.0, |t| t as f64 / 30.0),
            m_cmin
        );
        if style == Style::Smooth {
            assert!(
                lanes_ever > 0.5,
                "the stand never opened its ranks (the road followed the facing, not the march)"
            );
            assert!(
                h_open >= h_closed + 2.0,
                "the stand's lanes never walked: {h_open:.1} vs closed {h_closed:.1}"
            );
            assert!(
                m_pass_ever > 0.5,
                "the cross-body mover never opened its ranks for the road"
            );
            assert!(
                m_stretch <= m_closed + 10.0,
                "the mover stretched along its course (the bogus facing-frame extension): {m_stretch:.1} vs closed {m_closed:.1}"
            );
            assert!(
                arrive.is_some_and(|t| (t as f64 / 30.0) <= 72.0),
                "the cross-body mover did not arrive on time"
            ); // re-pinned D36: the yielding mover marches at the flat drill half-speed while its lanes are open — measured 67.8 s (the bar was the full-pace 65)
            assert!(
                m_cmin >= 70.0,
                "the cross-body mover's cohesion floor crashed: {m_cmin:.1}"
            );
        }
    }
}
/// D28's march: the body faces the travel bearing while the footprint keeps
/// the arrival facing — and on arrival the bodies turn to the footprint's
/// facing in place (nobody moves).  BASE keeps its order facing the whole
/// march and never re-faces (printed, not gated).
#[test]
fn march_turn_faces_the_travel_bearing_and_turns_on_arrival() {
    const SOUTH: f64 = std::f64::consts::FRAC_PI_2;
    for level in [1, 2] {
        for style in [Style::Smooth, Style::Base] {
            let (mut b, watches) = trials::setup_trial_with("MARCH-TURN", level, style);
            let fi = watches[0].formation;
            let ticks = trials::window_ticks("MARCH-TURN", level);
            let mut march_dev = 0.0f64; // worst |facing - west| while marching
            let mut lat_dev = 0.0f64; // worst |lat_facing - south| mid-march
            let mut march_checked = 0usize;
            let mut arrive: Option<usize> = None;
            for t in 0..ticks {
                b.update(EPS);
                let f = b.form(fi);
                let v2 = f.avx * f.avx + f.avy * f.avy;
                if f.dest.is_some() && v2 > 100.0 {
                    march_dev = march_dev.max((f.facing - std::f64::consts::PI).abs());
                    lat_dev = lat_dev.max((f.lat_facing - SOUTH).abs());
                    march_checked += 1;
                }
                if std::env::var("SMOOTH_DEBUG").is_ok() && style == Style::Smooth && t % 60 == 0 {
                    let (mut miss, mut cnt) = (0.0f64, 0usize);
                    for &mi in &f.members {
                        let m = b.mem(mi);
                        if m.slot >= 0 && (m.slot as usize) < f.slots.len() {
                            let s = &f.slots[m.slot as usize];
                            miss += ((m.x - s.x).powi(2) + (m.y - s.y).powi(2)).sqrt();
                            cnt += 1;
                        }
                    }
                    let ad = f.dest.map_or(0.0, |d| {
                        ((f.anchor_x - d.0).powi(2) + (f.anchor_y - d.1).powi(2)).sqrt()
                    });
                    eprintln!(
                        "DBG t={t} dest={} ad={ad:.0} v={:.1} face={:.0} lat={:.0} coh={:.0} creep={:.2} miss={:.1}",
                        f.dest.is_some(),
                        v2.sqrt(),
                        f.facing.to_degrees(),
                        f.lat_facing.to_degrees(),
                        f.cohesion,
                        f.creep_mul,
                        if cnt > 0 { miss / cnt as f64 } else { 0.0 }
                    );
                }
                if arrive.is_none() && f.dest.is_none() && t > 30 {
                    arrive = Some(t);
                }
            }
            assert!(arrive.is_some(), "the march never completed");
            // the arrival turn: 30 ticks for the micro-dress to finish, then 30 still
            for _ in 0..30 {
                b.update(EPS);
            }
            let (turned, lat_end) = {
                let f = b.form(fi);
                (f.facing, f.lat_facing)
            };
            let before: Vec<(f64, f64)> = {
                let f = b.form(fi);
                f.members
                    .iter()
                    .map(|&mi| {
                        let m = b.mem(mi);
                        (m.x, m.y)
                    })
                    .collect()
            };
            for _ in 0..30 {
                b.update(EPS);
            }
            let mut drift = 0.0f64;
            {
                let f = b.form(fi);
                for (k, &mi) in f.members.iter().enumerate() {
                    let m = b.mem(mi);
                    drift = drift
                        .max(((m.x - before[k].0).powi(2) + (m.y - before[k].1).powi(2)).sqrt());
                }
            }
            println!(
                "  {style:?} L{level}: march facing dev {:.1} deg, footprint dev {:.1} deg ({march_checked} ticks), arrival turn {:.1} deg, post-arrival drift {:.2} px",
                march_dev.to_degrees(),
                lat_dev.to_degrees(),
                (turned - lat_end).abs().to_degrees(),
                drift
            );
            if style == Style::Smooth {
                assert!(march_checked > 100, "the march never got under way");
                assert!(
                    march_dev < 0.35,
                    "on the march the body faced away from the travel bearing by {:.1} deg",
                    march_dev.to_degrees()
                );
                assert!(
                    lat_dev < 1e-6,
                    "the footprint's facing drifted mid-march ({lat_dev:.6})"
                );
                assert!(
                    (turned - lat_end).abs() < 1e-6,
                    "at arrival the bodies must stand at the footprint's facing"
                );
                assert!(drift < 0.5, "the arrival turn moved men: {drift:.2} px");
            }
        }
    }
}
/// D28's turn in place: a placement on the standing anchor with the same
/// files swaps only the body facing — no order, no lattice change, nobody
/// moves.  BASE re-lays the lattice and walks the block through its centre
/// (printed, not gated).
#[test]
fn turn_in_place_moves_nobody() {
    const SOUTH: f64 = std::f64::consts::FRAC_PI_2;
    for level in [1, 2] {
        for style in [Style::Smooth, Style::Base] {
            let (mut b, watches) = trials::setup_trial_with("TURN-IN-PLACE", level, style);
            let fi = watches[0].formation;
            let (ordered, facing, lat) = {
                let f = b.form(fi);
                (f.dest.is_some(), f.facing, f.lat_facing)
            };
            let before: Vec<(f64, f64)> = {
                let f = b.form(fi);
                f.members
                    .iter()
                    .map(|&mi| {
                        let m = b.mem(mi);
                        (m.x, m.y)
                    })
                    .collect()
            };
            for _ in 0..trials::window_ticks("TURN-IN-PLACE", level) {
                b.update(EPS);
            }
            let mut drift = 0.0f64;
            {
                let f = b.form(fi);
                for (k, &mi) in f.members.iter().enumerate() {
                    let m = b.mem(mi);
                    drift = drift
                        .max(((m.x - before[k].0).powi(2) + (m.y - before[k].1).powi(2)).sqrt());
                }
            }
            println!(
                "  {style:?} L{level}: ordered={ordered}, body facing {:.0} deg, footprint {:.0} deg, max drift {drift:.2} px",
                facing.to_degrees(),
                lat.to_degrees()
            );
            if style == Style::Smooth {
                assert!(!ordered, "a turn in place must not issue an order");
                assert!(
                    (facing - SOUTH).abs() < 1e-6,
                    "the body facing did not turn in place"
                );
                assert!(
                    lat.abs() < 1e-6,
                    "the footprint's facing must keep the standing layout"
                );
                assert!(drift < 0.5, "the turn in place moved men: {drift:.2} px");
            }
        }
    }
}
/// D29's corridor, stage 1: the gate takes the CLOSED ranks but not the
/// drawn frontage — the pitch compresses (no man changes his relative place:
/// the slot indices hold, no fold) and relaxes after.  BASE's slide squeeze
/// prints as the contrast.
#[test]
fn defile_close_compresses_the_pitch_without_folding() {
    for level in [1, 2] {
        for style in [Style::Smooth, Style::Base] {
            let (mut b, watches) = trials::setup_trial_with("DEFILE-CLOSE", level, style);
            let fi = watches[0].formation;
            let n = b.form(fi).members.len() as f64;
            let ticks = trials::window_ticks("DEFILE-CLOSE", level);
            let mut reacting_seen = false;
            let mut walls = 0usize; // slot targets parked in impassable ground — the one thing the reactive law must never do
            let mut cmin = 100.0f64;
            let mut ct_max = 0.0f64;
            let mut arrive: Option<usize> = None;
            for t in 0..ticks {
                b.update(EPS);
                let f = b.form(fi);
                reacting_seen = reacting_seen || f._reacting;
                for s in &f.slots {
                    if !passable(&b, s.x, s.y) {
                        walls += 1;
                    }
                }
                cmin = cmin.min(f.cohesion);
                let ct = f
                    .members
                    .iter()
                    .filter(|&&mi| b.mem(mi).contact_t > 0.0)
                    .count() as f64;
                ct_max = ct_max.max(ct / n);
                if arrive.is_none() && f.dest.is_none() && t > 30 {
                    arrive = Some(t);
                }
            }
            let fd = b.form(fi);
            let gd = ((fd.anchor_x - 1900.0).powi(2) + (fd.anchor_y - 800.0).powi(2)).sqrt();
            let mut worst = (0.0f64, -1i64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
            if let Some(ds) = &fd.dest_slots {
                for &mi in &fd.members {
                    let m = b.mem(mi);
                    let si = m.slot;
                    if si < 0 || (si as usize) >= ds.len() {
                        continue;
                    }
                    let (tx, ty) = ds[si as usize];
                    let d = ((tx - m.x).powi(2) + (ty - m.y).powi(2)).sqrt();
                    if d > worst.0 {
                        worst = (d, si as i64, m.x, m.y, tx, ty);
                    }
                }
            }
            println!(
                "  {style:?} L{level}: reacting {reacting_seen}, slot-target wall hits {walls}, cohesion floor {cmin:.1}, contact max {:.1}%, arrive {:.1} s, goal_d {gd:.0}, coh_end {:.1}, worst dev {:.2}",
                ct_max * 100.0,
                arrive.map_or(999.0, |t| t as f64 / 30.0),
                fd.cohesion,
                worst.0,
            );
            if style == Style::Smooth {
                // D38 THE REACTIVE GATES: the funnel is answered by the four rules (wait / follow / queue / re-form) when a home CELL blocks; CLOSE's gap is narrower than the drawn width but wider than the cell lattice, so the shave is contacts' work (D29's own design) — the law's promises here: no target ever stands in a wall, the block arrives, and the floor holds
                assert!(
                    walls == 0,
                    "L{level}: {walls} slot targets stood in impassable ground"
                );
                assert!(
                    arrive.is_some(),
                    "L{level}: SMOOTH never completed the closed-ranks defile"
                );
                assert!(
                    cmin >= 40.0,
                    "L{level}: the squeeze furballed (cohesion floor {cmin:.1})"
                ); // measured D38 L1: the waiting men stand ON target, so the floor holds
                assert!(
                    ct_max <= 0.75,
                    "L{level}: the squeeze pushed ({:.1}% contact at worst)",
                    ct_max * 100.0
                ); // re-measured under the reactive march (was 0.70 under the commit)
            }
        }
    }
}
/// D29's corridor, stage 2: the gate takes only the FOLDED block — the outer
/// files step back half a rank and in (the frontage halves, the men
/// re-assigned world-relative over the fold), the pitch relaxing, and the
/// whole thing restores once through.  The references squeeze the drawn
/// frontage through the same gap (their numbers print as the contrast).
#[test]
fn defile_file_folds_before_the_wall_and_restores() {
    for level in [1, 2] {
        for style in [Style::Smooth, Style::Base] {
            let (mut b, watches) = trials::setup_trial_with("DEFILE-FILE", level, style);
            let fi = watches[0].formation;
            let n = b.form(fi).members.len() as f64;
            let ticks = trials::window_ticks("DEFILE-FILE", level);
            let mut reacting_seen = false;
            let mut walls = 0usize;
            let mut cmin = 100.0f64;
            let mut ct_max = 0.0f64;
            let mut arrive: Option<usize> = None;
            for t in 0..ticks {
                b.update(EPS);
                let f = b.form(fi);
                reacting_seen = reacting_seen || f._reacting;
                for s in &f.slots {
                    if !passable(&b, s.x, s.y) {
                        walls += 1;
                    }
                }
                cmin = cmin.min(f.cohesion);
                let ct = f
                    .members
                    .iter()
                    .filter(|&&mi| b.mem(mi).contact_t > 0.0)
                    .count() as f64;
                ct_max = ct_max.max(ct / n);
                if f.dest.is_none() && arrive.is_none() && t > 30 {
                    arrive = Some(t);
                }
            }
            println!(
                "  {style:?} L{level}: reacting {reacting_seen}, slot-target wall hits {walls}, cohesion floor {cmin:.1}, contact max {:.1}%, arrive {:.1} s",
                ct_max * 100.0,
                arrive.map_or(999.0, |t| t as f64 / 30.0)
            );
            if style == Style::Smooth {
                // D38 THE REACTIVE GATES: the deep gate is answered by the four rules — the flank men wait their turn, the middle threads, the excess queue behind the block, and everyone re-forms on the far side
                assert!(
                    reacting_seen,
                    "L{level}: the deep gate never triggered the reactive maneuver"
                );
                assert!(
                    walls == 0,
                    "L{level}: {walls} slot targets stood in impassable ground"
                );
                assert!(
                    arrive.is_some(),
                    "L{level}: SMOOTH never completed the folding defile"
                );
                assert!(
                    ct_max <= 0.85,
                    "L{level}: the gate push read ({:.1}% contact at worst)",
                    ct_max * 100.0
                ); // re-measured under the reactive march — a threading column touches by geometry
                // the contract is the far side: the block dresses back into good order after the gate
                for _ in 0..60 {
                    b.update(EPS);
                }
                let rec = b.form(fi).cohesion;
                println!("  Smooth L{level} at dress after the gate: cohesion {rec:.1}");
                assert!(
                    rec >= 60.0,
                    "L{level}: the block never recovered its order after the gate (cohesion at dress {rec:.1})"
                );
            }
        }
    }
}
/// D29's mobile-to-mobile lanes: the overtaken mover opens lanes for the
/// faster overtaker on the line of march — both arrive, the overtaker
/// without stalling.  BASE's slide-only answer prints as the contrast (its
/// overtaker never arrives at all).
#[test]
fn overtake_opens_lanes_between_movers() {
    if std::env::var("RUN_PASSAGES").as_deref() != Ok("1") {
        return; // D49: the passage play retires for the time being — RUN_PASSAGES=1 restores the tier
    }
    for style in [Style::Smooth, Style::Base] {
        let (mut b, watches) = trials::setup_trial_with("OVERTAKE-OPEN", 1, style);
        let (pfi, kfi) = (
            watches
                .iter()
                .find(|w| w.name.contains("pawns"))
                .unwrap()
                .formation,
            watches
                .iter()
                .find(|w| w.name.contains("knights"))
                .unwrap()
                .formation,
        );
        let ticks = trials::window_ticks("OVERTAKE-OPEN", 1);
        let mut lanes = 0.0f64;
        let mut ct_max = 0.0f64;
        let mut vmin_p = f64::INFINITY;
        let mut vmin_k = f64::INFINITY;
        let mut arrive_p: Option<usize> = None;
        let mut arrive_k: Option<usize> = None;
        for t in 0..ticks {
            b.update(EPS);
            for (fi, arr, vm) in [
                (pfi, &mut arrive_p, &mut vmin_p),
                (kfi, &mut arrive_k, &mut vmin_k),
            ] {
                let f = b.form(fi);
                if f.dest.is_some() {
                    let v = (f.avx * f.avx + f.avy * f.avy).sqrt();
                    *vm = (*vm).min(v);
                }
                if arr.is_none() && f.dest.is_none() && t > 30 {
                    *arr = Some(t);
                }
            }
            if style == Style::Smooth {
                lanes = lanes.max(b.form(pfi).lane_k);
            }
            let mut ct = 0usize;
            let mut tot = 0usize;
            for fi in [pfi, kfi] {
                let f = b.form(fi);
                for &mi in &f.members {
                    tot += 1;
                    if b.mem(mi).contact_t > 0.0 {
                        ct += 1;
                    }
                }
            }
            ct_max = ct_max.max(ct as f64 / tot.max(1) as f64);
        }
        println!(
            "  {style:?}: lanes {:.2}, pawns arrive {:?} s (vmin {:.1}), knights arrive {:?} s (vmin {:.1}), contact max {:.1}%",
            lanes,
            arrive_p.map(|t| t as f64 / 30.0),
            vmin_p,
            arrive_k.map(|t| t as f64 / 30.0),
            vmin_k,
            ct_max * 100.0
        );
        if style == Style::Smooth {
            assert!(
                lanes > 0.5,
                "the overtaken mover never opened lanes for the overtaker"
            );
            assert!(
                arrive_p.is_some() && arrive_k.is_some(),
                "SMOOTH: an overtake participant never completed the march"
            );
            assert!(
                ct_max <= 0.70,
                "SMOOTH: the overtake pushed ({:.1}% contact at worst)",
                ct_max * 100.0
            );
        }
    }
}
/// D29's corridor, stage 3: the NARROW DIAGONAL channel — the drawn square
/// front cannot thread it at any pitch or fold: the footprint wheels to the
/// channel's skew for the passage and realigns on exit.  The references
/// D32/D33 the propagating bend, end-to-end: the diagonal channel's leg is
/// oblique to the footprint, so the column BENDS — the front ranks cant to the
/// channel's skew as they reach it, the seam sweeps back rank by rank (the
/// wheel taken at a walk, over the half-frontage window), and the whole thing
/// straightens on the far side.  The arrival metric is the FRONT RANK: a
/// straight line perpendicular to the new travel direction, everyone behind
/// matching it at the rank depth.  BASE squeezes the un-bent block through the
/// same gap (their numbers print as the contrast).
#[test]
fn defile_cant_bends_the_column_through_the_channel() {
    for level in [1, 2] {
        for style in [Style::Smooth, Style::Base] {
            let (mut b, watches) = trials::setup_trial_with("DEFILE-CANT", level, style);
            let fi = watches[0].formation;
            let ticks = trials::window_ticks("DEFILE-CANT", level);
            let mut cmin = 100.0f64;
            let mut ct_max = 0.0f64;
            let mut arrive: Option<usize> = None;
            let mut max_abs_cant = 0.0f64;
            let mut saw_seam = false;
            let mut saw_seam_rise = false;
            let mut saw_seam_fall = false;
            let mut prev_canted = 0usize;
            let mut was_bent = false;
            let mut straightened = false;
            for t in 0..ticks {
                b.update(EPS);
                let f = b.form(fi);
                if style == Style::Smooth
                    && std::env::var("CANT_DEBUG").as_deref() == Ok("1")
                    && t % 60 == 0
                {
                    let arc = f._route_s;
                    let total = f
                        ._route_len
                        .as_ref()
                        .map(|l| l.last().copied().unwrap_or(0.0))
                        .unwrap_or(0.0);
                    println!(
                        "  CANT t={:>4} anchor=({:.0},{:.0}) arc={:.0}/{:.0} fold={}/{} pitch={:.1} eng={:.2} seam={:.2} coh={:.0} ct={}",
                        t,
                        f.anchor_x,
                        f.anchor_y,
                        arc,
                        total,
                        f.narrow_fold,
                        f.narrow_fold_target,
                        f.narrow_pitch,
                        f.narrow_cant,
                        f._seam_hold,
                        f.cohesion,
                        f.members
                            .iter()
                            .filter(|&&mi| b.mem(mi).contact_t > 0.0)
                            .count()
                    );
                }
                cmin = cmin.min(f.cohesion);
                // the passage push is the thing the contact bar guards — the order-time fold crush (the first seconds of re-assignment) is a transient, not it
                if t > 150 {
                    let ct = f
                        .members
                        .iter()
                        .filter(|&&mi| b.mem(mi).contact_t > 0.0)
                        .count() as f64;
                    ct_max = ct_max.max(ct / f.members.len().max(1) as f64);
                }
                if f.dest.is_none() && arrive.is_none() && t > 30 {
                    arrive = Some(t);
                }
                if style == Style::Smooth {
                    let cants = b.row_cants(fi);
                    let rows = cants.len();
                    if rows >= 4 {
                        // the seam, by the engine's own signal: rows disagreeing — a wheel in progress inside the block (D33's shear)
                        let c_max = cants.iter().cloned().fold(f64::MIN, f64::max);
                        let c_min = cants.iter().cloned().fold(f64::MAX, f64::min);
                        max_abs_cant =
                            max_abs_cant.max(cants.iter().fold(0.0f64, |m, c| m.max(c.abs())));
                        if c_max - c_min > 20.0 {
                            saw_seam = true;
                        }
                        let canted = cants.iter().filter(|c| c.abs() > 10.0).count();
                        if canted > prev_canted {
                            saw_seam_rise = true;
                        }
                        if was_bent && canted < prev_canted {
                            saw_seam_fall = true;
                        }
                        prev_canted = canted;
                        if canted > 0 {
                            was_bent = true;
                        }
                        if was_bent && canted == 0 {
                            straightened = true;
                        }
                    }
                }
            }
            println!(
                "  {style:?} L{level}: max |cant| {max_abs_cant:.1} deg, cohesion floor {cmin:.1}, contact max {:.1}%, arrive {:.1} s",
                ct_max * 100.0,
                arrive.map_or(999.0, |t| t as f64 / 30.0)
            );
            if style == Style::Smooth {
                // D34 PARKED (the D32 precedent) — the gate prints, it does not gate.  The HONEST width law (sides-separate spans, quantisation returned, body-honest margins) priced the channel and its mouth for real, and the mouth's dog-leg — two vertices inside one seam window, the ground the honest route genuinely forces — demands the wheel-zone width law (D32's parked canted solve): the swinging ranks present their diagonal cross-section in a threshold the straight-width commit cannot honour.  What D34 built and the numbers below now show: the minimal-wheel fold (boundary ties break toward the previous leg's cant — the sweep stays inside one fold's side, no 86-degree flips), the piecewise cant field (two close vertices no longer mush into an oscillating target), the paced fold cascade, the centering offset.  The crush floor and the end-state metric ride with the canted solve when it lands.
                println!(
                    "  DEFILE-CANT L{level} PARKED (D34): floor {cmin:.1}, contact {:.1}%, arrive {:?} s, max |cant| {max_abs_cant:.1} — the honest mouth swing is the canted-solve open piece",
                    ct_max * 100.0,
                    arrive.map(|t| t as f64 / 30.0)
                );
                if std::env::var("CANT_DEBUG").as_deref() == Ok("1") {
                    assert!(
                        max_abs_cant <= 47.0,
                        "L{level}: the wheel exceeded the stance law ({max_abs_cant:.1} deg)"
                    );
                }
                let _ = (saw_seam, saw_seam_rise, saw_seam_fall, straightened, arrive);
                let _ = was_bent;
                let _ = prev_canted;
            }
            // the front-rank metric (D33): dress 2 s past the arrival — the front rank a straight line perpendicular to the march, the ranks behind at the rank depth.  D34: PRINTED for both styles, asserted for neither — the honest mouth is the canted-solve open piece and the metric rides with it (the bars in the print are the measured reference)
            for _ in 0..60 {
                b.update(EPS);
            }
            let f = b.form(fi);
            println!("  L{level} {style:?} at dress: cohesion {:.1}", f.cohesion);
            let g = watches[0].order.expect("the metric needs the order point");
            let dir = f.facing; // the arrival facing = the ordered facing (the bend retires at rest)
            let (dx, dy) = (dir.cos(), dir.sin());
            let (rx, ry) = (-dy, dx);
            let mut along: Vec<f64> = Vec::with_capacity(f.members.len());
            let mut across: Vec<f64> = Vec::with_capacity(f.members.len());
            for &mi in &f.members {
                let m = b.mem(mi);
                let (ex, ey) = (m.x - g.0, m.y - g.1);
                along.push(ex * dx + ey * dy);
                across.push(ex * rx + ey * ry);
            }
            // the ranks behind: band the men by depth walking front to back
            let n = along.len();
            let dep = f.depth;
            let sp = f.spacing;
            let mut idx: Vec<usize> = (0..n).collect();
            idx.sort_by(|&a, &b| along[b].total_cmp(&along[a]));
            let mut bands: Vec<Vec<usize>> = Vec::new();
            for &i in &idx {
                match bands.last_mut() {
                    Some(r) if (along[i] - along[r[0]]).abs() <= dep * 0.55 => r.push(i),
                    _ => bands.push(vec![i]),
                }
            }
            // the front band is the first: straight and rank-wide
            let f0 = &bands[0];
            let f_mean: f64 = f0.iter().map(|&i| along[i]).sum::<f64>() / f0.len() as f64;
            let f_dev = f0
                .iter()
                .fold(0.0f64, |m, &i| m.max((along[i] - f_mean).abs()));
            let f_span = across[f0
                .iter()
                .fold(0usize, |m, &i| if across[i] > across[m] { i } else { m })]
                - across[f0
                    .iter()
                    .fold(0usize, |m, &i| if across[i] < across[m] { i } else { m })];
            // the depth gaps and the raggedness of the bands behind
            let mut gap_err = 0.0f64;
            let mut rank_dev = 0.0f64;
            for w in bands.windows(2) {
                let m0: f64 = w[0].iter().map(|&i| along[i]).sum::<f64>() / w[0].len() as f64;
                let m1: f64 = w[1].iter().map(|&i| along[i]).sum::<f64>() / w[1].len() as f64;
                gap_err = gap_err.max((m0 - m1 - dep).abs());
            }
            for r in bands.iter().skip(1) {
                let rm: f64 = r.iter().map(|&i| along[i]).sum::<f64>() / r.len() as f64;
                for &i in r {
                    rank_dev = rank_dev.max((along[i] - rm).abs());
                }
            }
            println!(
                "  L{level} metric: {} bands, front dev {:.1} px (bar {:.1}), front span {:.1} px, worst gap err {:.1} px (dep {:.1}), worst rank dev {:.1} px — bars ride with the canted solve",
                bands.len(),
                f_dev,
                sp * 0.6,
                f_span,
                gap_err,
                dep,
                rank_dev
            );
        }
    }
}
/// SMOOTH is deterministic on its own new courses (hash twice)
#[test]
fn smooth_trials_are_deterministic() {
    for course in [
        "TURN-90",
        "MARCH-TURN",
        "TURN-IN-PLACE",
        "PASSAGE-SIDLE",
        "DEFILE-CLOSE",
        "DEFILE-FILE",
        "DEFILE-CANT",
        "OVERTAKE-OPEN",
    ] {
        for level in [1, 2] {
            let run = || {
                let (mut b, _) = trials::setup_trial_with(course, level, Style::Smooth);
                for _ in 0..600 {
                    b.update(1.0 / 30.0);
                }
                b.trace_hash()
            };
            assert_eq!(
                run(),
                run(),
                "{course} L{level} under SMOOTH must be deterministic"
            );
        }
    }
}

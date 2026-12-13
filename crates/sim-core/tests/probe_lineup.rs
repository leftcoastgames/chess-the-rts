//! probe_lineup.rs — the LINE-UP completion ticks per level (measures the strict bounds; deleted once the numbers are pinned).
//! SCRATCH (turn 1): probe_l4 rides RUN_L4=1; probe_levels runs in the default suite.
//! Consumes: sim_core::courses (LINE-UP at L1–L4).
use sim_core::courses;

fn run(level: usize, ticks: usize) {
    let (mut b, watches) = courses::build_course("LINE-UP", level);
    for _ in 0..30 {
        b.update(1.0 / 30.0);
    }
    let mut pending: Vec<usize> = watches
        .iter()
        .filter_map(|w| {
            w.place.map(|(px, py, pf, pfl)| {
                b.order_place(w.formation, px, py, pf, pfl);
                w.formation
            })
        })
        .collect();
    let mut done_at = vec![0usize; watches.len()];
    for t in 30..ticks {
        b.update(1.0 / 30.0);
        pending.retain(|fi| {
            if b.form(*fi).dest.is_none() {
                done_at[*fi] = t;
                false
            } else {
                true
            }
        });
        if pending.is_empty() {
            break;
        }
    }
    let mut worst = 0.0f64;
    for wch in &watches {
        let f = b.form(wch.formation);
        for &mi in &f.members {
            let m = b.mem(mi);
            let si = m.slot;
            if si < 0 || (si as usize) >= f.slots.len() {
                continue;
            }
            let s = &f.slots[si as usize];
            worst = worst.max(((s.x - m.x).powi(2) + (s.y - m.y).powi(2)).sqrt());
        }
    }
    eprintln!(
        "L{level}: pending {} done_at {:?} worst-man-off-slot {:.2} px",
        pending.len(),
        done_at,
        worst
    );
}

#[test]
fn probe_levels() {
    run(1, 3000);
    run(2, 3000);
}

#[test]
fn probe_l4() {
    if std::env::var("RUN_L4").as_deref() != Ok("1") {
        return;
    }
    run(4, 4000);
}

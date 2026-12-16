//! probe_cant.rs
//! Produces: SCRATCH (D34r) — a per-second probe of one trial: the worst-dev men, their slot targets, the wall clearance, the per-row cants, the anchor, the turn-in state.  Run: CANT_PROBE=1 CANT_COURSE=DEFILE-CANT CANT_TICKS=1200 cargo test -p sim-core --release --test probe_cant -- --nocapture.
//! Consumes: sim_core::trials, sim_core::styles.  Reads public fields only.
use sim_core::styles::Style;
use sim_core::trials;

#[test]
fn probe_cant() {
    if std::env::var("CANT_PROBE").is_err() {
        eprintln!("probe_cant: skipped (set CANT_PROBE=1 to run it)");
        return;
    }
    let course = std::env::var("CANT_COURSE").unwrap_or_else(|_| "DEFILE-CANT".into());
    let level: usize = std::env::var("CANT_LEVEL")
        .unwrap_or_else(|_| "1".into())
        .parse()
        .unwrap();
    let ticks: usize = std::env::var("CANT_TICKS")
        .unwrap_or_else(|_| "1200".into())
        .parse()
        .unwrap();
    let from: usize = std::env::var("CANT_FROM")
        .unwrap_or_else(|_| "600".into())
        .parse()
        .unwrap();
    let (mut b, watches) = trials::setup_trial_with(&course, level, Style::Smooth);
    let fi = watches[0].formation;
    let mut completed = false;
    {
        let f = b.form(fi);
        let legs: Vec<String> = f
            ._route
            .clone()
            .unwrap_or_default()
            .iter()
            .map(|p| format!("({:.0},{:.0})", p.0, p.1))
            .collect();
        println!("route: {} legs {}", legs.len(), legs.join(" "));
    }
    for t in 0..ticks {
        b.update(1.0 / 30.0);
        let f = b.form(fi);
        if f.dest.is_none() && !completed {
            completed = true;
            println!(
                "COMPLETED at t={t} ({:.1} s) anchor=({:.0},{:.0}) coh={:.0} approach={:?}",
                t as f64 / 30.0,
                f.anchor_x,
                f.anchor_y,
                f.cohesion,
                f._approach.is_some()
            );
        }
        if t % 30 != 0 || t < from {
            continue;
        }
        let f = b.form(fi);
        let cants = b.row_cants(fi);
        let mut worsts: Vec<(f64, i32, f64, f64, f64, f64)> = Vec::new();
        for &mi in &f.members {
            let m = b.mem(mi);
            if m.slot < 0 || (m.slot as usize) >= f.slots.len() {
                continue;
            }
            let s = &f.slots[m.slot as usize];
            let d = ((m.x - s.x).powi(2) + (m.y - s.y).powi(2)).sqrt();
            worsts.push((d, m.slot, m.x, m.y, s.x, s.y));
        }
        worsts.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        let n = worsts.len().max(1) as f64;
        let mean: f64 = worsts.iter().map(|w| w.0).sum::<f64>() / n;
        println!(
            "t={} ({:.1}s) arc={:.0} coh={:.0} mean_dev={:.1} cants0-3={:.0}/{:.0}/{:.0}/{:.0} worst3:",
            t,
            t as f64 / 30.0,
            f._route_s,
            f.cohesion,
            mean,
            cants.first().copied().unwrap_or(0.0),
            cants.get(1).copied().unwrap_or(0.0),
            cants.get(2).copied().unwrap_or(0.0),
            cants.get(3).copied().unwrap_or(0.0),
        );
        for w in worsts.iter().take(3) {
            let clr = b.core().field.clearance_at(w.4, w.5);
            println!(
                "   dev={:.0} slot={} man=({:.0},{:.0}) place=({:.0},{:.0}) clr_at_place={:.0}",
                w.0, w.1, w.2, w.3, w.4, w.5, clr
            );
        }
        // the fixed-slot chase trace: are the stragglers moving at all?
        let mut line = String::from("   chase:");
        for want in [4usize, 8, 16] {
            let mi = f.members[want.min(f.members.len() - 1)];
            let m = b.mem(mi);
            line.push_str(&format!(
                " s{}=({:.0},{:.0})v({:.1},{:.1})",
                want, m.x, m.y, m.vx, m.vy
            ));
        }
        println!("{line}");
    }
}

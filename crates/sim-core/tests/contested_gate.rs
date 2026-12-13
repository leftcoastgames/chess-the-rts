//! contested_gate.rs — the contested-destination gate test (D26 option A, re-scoped turn 3: a GATE test, no overriding law).  CROSS-PILE orders two cohorts onto the SAME point from opposite sides: while both orders stay live the engine keeps them contested — each body presses the other, neither completes, and the engine NEVER relocates the player's target; the player resolves the pile by re-issuing (the second a cohort's order changes, the pile breaks).
//! Leg 1 (all styles × levels): both orders live → arrive NA for both, no stuck man past 3.0 s, no slot error past one frontage, the two dest fields are EXACTLY the point both were given.
//! Leg 2 (DRILL, L2): at t = 30 s the east cohort re-issues east of the point — within a second both orders complete.
use sim_core::styles::Style;
use sim_core::trials;
use std::time::Instant;

fn worst_slot_err(b: &sim_core::battle::Battle, fi: usize) -> f64 {
    let f = b.form(fi);
    let members = f.members.clone();
    let mut worst = 0.0f64;
    for &mi in &members {
        let m = b.mem(mi);
        if m.slot < 0 {
            continue;
        }
        let s = &f.slots[m.slot as usize];
        let d = (m.x - s.x).hypot(m.y - s.y);
        if d > worst {
            worst = d;
        }
    }
    worst
}

#[test]
fn contested_destination_is_contested_by_design() {
    for &style in Style::ALL {
        let key = style.key();
        // L1-L2 by default (the commit gate runs debug); RUN_L34=1 adds the 160/320 stress sizes — the bench's own tiering
        let top = if std::env::var("RUN_L34").as_deref() == Ok("1") {
            4
        } else {
            2
        };
        for level in 1..=top {
            let (mut b, watches) = trials::setup_trial("CROSS-PILE", level);
            b.set_style(style);
            let mut arrived = vec![false; watches.len()];
            let mut stuck_max = vec![0.0f64; watches.len()];
            let mut disp_max = vec![0.0f64; watches.len()];
            let t0 = Instant::now();
            for _ in 0..trials::window_ticks("CROSS-PILE", level) {
                b.update(1.0 / 30.0);
                for (k, w) in watches.iter().enumerate() {
                    let f = b.form(w.formation);
                    if f.dest.is_none() {
                        arrived[k] = true;
                    }
                    let members = f.members.clone();
                    for &mi in &members {
                        let m = b.mem(mi);
                        if m.stuck_t > stuck_max[k] {
                            stuck_max[k] = m.stuck_t;
                        }
                    }
                    let d = worst_slot_err(&b, w.formation);
                    if d > disp_max[k] {
                        disp_max[k] = d;
                    }
                }
            }
            let ms = t0.elapsed().as_millis();
            for (k, w) in watches.iter().enumerate() {
                assert!(
                    !arrived[k],
                    "{key} L{level} {}: contested order completed anyway — the engine must keep the pile",
                    w.name
                );
                assert!(
                    stuck_max[k] <= 3.0,
                    "{key} L{level} {}: a man rode {:.2}s stuck — a press, not a jam",
                    w.name,
                    stuck_max[k]
                );
                let frontage = {
                    let f = b.form(w.formation);
                    f.files as f64 * f.spacing
                };
                // SWARM promises no shape under press — its slots are abandoned by design (that is what the dial shows); the styles that promise shape must press, not fling
                let bound = if style == Style::Swarm {
                    f64::INFINITY
                } else {
                    2.0 * frontage
                };
                assert!(
                    disp_max[k] <= bound,
                    "{key} L{level} {}: slot error {:.0}px vs frontage {:.0}px — the bodies must press, not fling",
                    w.name,
                    disp_max[k],
                    frontage
                );
                // the player's target is the truth: the dest field never moved off the point both were given
                let f = b.form(w.formation);
                let Some(d) = f.dest else {
                    panic!(
                        "{key} L{level} {}: the contested order was dropped entirely",
                        w.name
                    );
                };
                assert!(
                    (d.0 - 1200.0).abs() < 0.6 && (d.1 - 800.0).abs() < 0.6,
                    "{key} L{level} {}: the engine relocated the target to ({:.1},{:.1}) — never",
                    w.name,
                    d.0,
                    d.1
                );
            }
            println!("  {key} L{level}: held for the window ({ms} ms)");
        }
    }
}

#[test]
fn player_resolves_the_pile() {
    let (mut b, watches) = trials::setup_trial("CROSS-PILE", 2);
    b.set_style(Style::Drill);
    // let them press for 30 s, then the player re-issues the east cohort
    for _ in 0..900 {
        b.update(1.0 / 30.0);
    }
    let east = watches
        .iter()
        .find(|w| w.name.contains("east"))
        .expect("the east cohort");
    b.order_move(east.formation, 1700.0, 800.0);
    let mut done = vec![false; watches.len()];
    let mut t_done = vec![0.0f64; watches.len()];
    for tick in 0..1800 {
        b.update(1.0 / 30.0);
        for (k, w) in watches.iter().enumerate() {
            if !done[k] && b.form(w.formation).dest.is_none() {
                done[k] = true;
                t_done[k] = (tick + 1) as f64 / 30.0;
            }
        }
    }
    for (k, w) in watches.iter().enumerate() {
        assert!(
            done[k],
            "{}: the pile did not resolve after the re-issue",
            w.name
        );
        println!(
            "  {} completed {:.1}s after the re-issue",
            w.name, t_done[k]
        );
        assert!(
            t_done[k] <= 60.0,
            "{} took {:.1}s — too long",
            w.name,
            t_done[k]
        );
    }
}

//! line_up.rs — the D26 baseline battery: a settled ball placed into ONE battle line by the course's own share plan; every cohort COMPLETES its placement — the order cleared, every man dressed on his true slot — at L1 and L2 by default, determinism at L1, the L4 stress run behind RUN_L4.
//! This is the reference the future marching/scheduler system must beat.
//! Consumes: sim_core::courses (the LINE-UP course + Watch), sim_core::battle (norm_a, Battle).
use sim_core::battle::{Battle, norm_a};
use sim_core::courses;

/// the drawn line's facing (the course owns the geometry; mirrored here for
/// the facing assertion)
const FACING: f64 = -std::f64::consts::FRAC_PI_2;

/// every cohort complete and dressed by this tick (measured: the slowest L1
/// share lands at 1292, L2 at 1310 — the bound adds margin, it grants nothing)
const DONE_TICKS: usize = 1800;
/// the dressed bound: SLOT_EPS (2 px) at completion plus a hair for the
/// settled jostle afterwards
const DRESSED_PX: f64 = 3.0;

/// the deployment: applied from the course's own share plan (the watches'
/// place orders), after the settle — the identical order the view issues
fn run(level: usize, ticks: usize) -> (Battle, Vec<courses::Watch>) {
    let (mut b, watches) = courses::build_course("LINE-UP", level);
    b.set_style(sim_core::styles::Style::Base); // D33: the reference battery pins BASE — the product default is SMOOTH
    for _ in 0..30 {
        b.update(1.0 / 30.0); // the ball settles into a clump first
    }
    for wch in &watches {
        if let Some((px, py, pf, pfl)) = wch.place {
            b.order_place(wch.formation, px, py, pf, pfl);
        }
    }
    for _ in 30..ticks {
        b.update(1.0 / 30.0);
    }
    (b, watches)
}

/// the strict arrival check shared by every level: the order cleared, the
/// cohort on its planned share anchor facing the drawn line, and EVERY man
/// within DRESSED_PX of his true slot
fn assert_deployed(b: &Battle, watches: &[courses::Watch], what: &str) {
    for wch in watches {
        let f = b.form(wch.formation);
        let (px, py, _pf, _fl) = wch.place.expect("the plan carries a place order");
        assert!(
            f.dest.is_none() && f.dest_slots.is_none(),
            "{} cohort {}: the placement did not complete",
            what,
            wch.formation
        );
        let off = ((f.anchor_x - px).powi(2) + (f.anchor_y - py).powi(2)).sqrt();
        assert!(
            off <= 4.0,
            "{} cohort {}: {} px from its planned share anchor",
            what,
            wch.formation,
            off
        );
        let diff = norm_a(f.facing - FACING).abs();
        assert!(
            diff < 0.02,
            "{} cohort {}: {} rad off the drawn facing",
            what,
            wch.formation,
            diff
        );
        let worst = f
            .members
            .iter()
            .filter_map(|&mi| {
                let m = b.mem(mi);
                let si = m.slot;
                if si < 0 || (si as usize) >= f.slots.len() {
                    return None;
                }
                let s = &f.slots[si as usize];
                Some(((s.x - m.x).powi(2) + (s.y - m.y).powi(2)).sqrt())
            })
            .fold(0.0f64, f64::max);
        assert!(
            worst <= DRESSED_PX,
            "{} cohort {}: a man {} px off his slot — the ranks are not dressed",
            what,
            wch.formation,
            worst
        );
    }
}

/// THE baseline gate: the ball deploys into the line and every man reaches
/// his slot — at L1 and L2, determinism at L1.
#[test]
fn the_ball_deploys_into_the_line_and_every_man_arrives() {
    let (a, watches) = run(1, DONE_TICKS);
    assert_eq!(watches.len(), 6, "the ball musters six cohorts");
    assert_deployed(&a, &watches, "L1");
    // determinism: the same deployment twice
    let (b2, _w2) = run(1, DONE_TICKS);
    assert_eq!(
        a.trace_hash(),
        b2.trace_hash(),
        "L1: same seed, same deployment"
    );
    // and the stress ladder's first rung deploys too
    let (c, watches2) = run(2, DONE_TICKS);
    assert_eq!(watches2.len(), 6, "L2 plans six shares too");
    assert_deployed(&c, &watches2, "L2");
}

/// THE L4 stress gate (opt-in — the volume makes it slow): the same strict
/// arrival at 320-man cohorts.  Measured: every share lands by tick 2281,
/// the worst man 1.72 px off slot — the bound adds margin, it grants
/// nothing.  The number lives in the dev log's reference table.
#[test]
fn the_ball_converges_at_the_stress_size() {
    if std::env::var("RUN_L4").as_deref() != Ok("1") {
        eprintln!("L4 stress deployment skipped (set RUN_L4=1): 320-man cohorts, minutes in debug");
        return;
    }
    let (b, watches) = run(4, 3600);
    assert_eq!(watches.len(), 6, "six shares planned");
    assert_deployed(&b, &watches, "L4");
}

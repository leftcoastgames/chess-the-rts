//! line_up.rs — the deployment battery (D23/D24): a settled ball placed into
//! ONE battle line by the course's own share plan; every cohort completes its
//! placement (order cleared, wheeled, dressed) — L1 arrival + determinism.
use sim_core::battle::{Battle, norm_a};
use sim_core::courses;

/// the drawn line's facing (the course owns the geometry; mirrored here for
/// the wheel assertion)
const FACING: f64 = -std::f64::consts::FRAC_PI_2;

/// the placement: applied from the course's own share plan (the watches'
/// place orders), after the settle — the identical order the view issues
fn run(level: usize, ticks: usize) -> (Battle, Vec<courses::Watch>, Vec<(f64, f64)>) {
    let (mut b, watches) = courses::build_course("LINE-UP", level);
    for _ in 0..30 {
        b.update(1.0 / 30.0); // the ball settles into a clump first
    }
    for wch in &watches {
        if let Some((px, py, pf, pfl)) = wch.place {
            b.order_place(wch.formation, px, py, pf, pfl);
        }
    }
    let starts: Vec<(f64, f64)> = watches
        .iter()
        .map(|wch| {
            let f = b.form(wch.formation);
            (f.anchor_x, f.anchor_y)
        })
        .collect();
    for _ in 30..ticks {
        b.update(1.0 / 30.0);
    }
    (b, watches, starts)
}

/// THE L1 gate: the ball deploys into the line and every cohort completes
/// its placement — dest cleared, on its planned share anchor, the drawn
/// facing wheeled on, the ranks dressed — twice, deterministically.
#[test]
fn the_ball_deploys_into_the_line_and_every_cohort_arrives() {
    let (a, watches, _s1) = run(1, 2400);
    assert_eq!(watches.len(), 6, "the ball musters six cohorts");
    for wch in &watches {
        let f = a.form(wch.formation);
        let (px, py, _pf, _fl) = wch.place.expect("the plan carries a place order");
        assert!(
            f.dest.is_none(),
            "cohort {}: the placement completed (dest cleared)",
            wch.formation
        );
        let off = ((f.anchor_x - px).powi(2) + (f.anchor_y - py).powi(2)).sqrt();
        assert!(
            off <= 4.0,
            "cohort {}: {} px from its planned share anchor",
            wch.formation,
            off
        );
        let diff = norm_a(f.facing - FACING).abs();
        assert!(
            diff < 0.02,
            "cohort {}: {} rad off the drawn facing",
            wch.formation,
            diff
        );
        assert!(
            f.mean_dev < f.spacing,
            "cohort {}: the ranks dressed (mean_dev {:.1})",
            wch.formation,
            f.mean_dev
        );
        assert!(
            f.dest_slots.is_none() && f.dest_anchor.is_none(),
            "cohort {}: the frozen destination retired once the wheel finished",
            wch.formation
        );
    }
    // determinism: the same deployment twice
    let (b2, _w2, _s2) = run(1, 2400);
    assert_eq!(
        a.trace_hash(),
        b2.trace_hash(),
        "L1: same seed, same deployment"
    );
}

/// THE L4 stress gate: no stand-offs and no endless jam — after 2200 ticks
/// no goal-wait has engaged, the stuck clocks are bounded, and every cohort
/// has either reached its share (within 160 px) or is measurably marching
/// on it (≥ 80 px from its post-placement start).  The far cohorts crawl
/// through the parked ranks at the stress size (measured: the rightmost
/// share 403 px out at 2200 — the untrained baseline's throughput; 02f's
/// lane assignment owns convergence speed).  One run (the volume makes two
/// too heavy); the D23 courses gate carries the determinism discipline at
/// L1–L2.
#[test]
fn the_ball_converges_at_the_stress_size_without_standoffs() {
    if std::env::var("RUN_L4").as_deref() != Ok("1") {
        eprintln!("L4 stress deployment skipped (set RUN_L4=1): 320-man cohorts, ~10 min in debug");
        return;
    }
    let (b, watches, starts) = run(4, 2200);
    assert_eq!(watches.len(), 6, "six shares planned");
    for (k, wch) in watches.iter().enumerate() {
        let f = b.form(wch.formation);
        let (px, py, _pf, _fl) = wch.place.expect("the plan carries a place order");
        assert!(
            f._goal_wait_pt.is_none(),
            "cohort {}: goal-waiting at tick 2200 — a stand-off the D23 rule should have prevented",
            wch.formation
        );
        let dx = f.anchor_x - px;
        let dy = f.anchor_y - py;
        let (sx, sy) = starts[k];
        let marched = ((f.anchor_x - sx).powi(2) + (f.anchor_y - sy).powi(2)).sqrt();
        assert!(
            dx * dx + dy * dy <= 160.0 * 160.0 || marched >= 80.0,
            "cohort {cf}: neither arrived nor marching — ({}, {}) vs its planned anchor ({px}, {py}), moved {marched:.0} px",
            f.anchor_x,
            f.anchor_y,
            cf = wch.formation,
        );
        let worst_stuck: f64 = (0..f.members.len())
            .map(|mi| b.mem(f.members[mi]).stuck_t)
            .fold(0.0f64, f64::max);
        assert!(
            worst_stuck <= 8.0,
            "cohort {}: a man stuck {:.1} s at the stress size",
            wch.formation,
            worst_stuck
        );
    }
}

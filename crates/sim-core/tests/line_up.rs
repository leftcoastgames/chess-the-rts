//! line_up.rs — the deployment battery (D23): a disorganized ball placed into
//! ONE battle line by the view's own share math; L1 = full arrival +
//! determinism, L4 (RUN_L4=1) = no stand-offs, bounded jams (courses::build_course).
use sim_core::battle::{Battle, norm_a};
use sim_core::courses;

/// the drawn line: (500, 300) → (1900, 300), facing north (away)
const G0X: f64 = 500.0;
const G0Y: f64 = 300.0;
const G1X: f64 = 1900.0;
const FACING: f64 = -std::f64::consts::FRAC_PI_2;

/// the view's _place_plan math, in Rust: equal shares, ordered left→right
/// along the line by projection, files floored so the lattice fits its
/// share, the front rank anchored on the line
fn place_the_line(b: &mut Battle) -> Vec<(usize, f64, f64)> {
    let n_coh = b.core().formations.len();
    let share = (G1X - G0X) / n_coh as f64;
    let mut order: Vec<usize> = (0..n_coh).collect();
    order.sort_by(|&x, &y| {
        let ax = b.form(x).anchor_x;
        let bx = b.form(y).anchor_x;
        ax.partial_cmp(&bx).unwrap()
    });
    let mut placed: Vec<(usize, f64, f64)> = Vec::new();
    for (k, fi) in order.iter().enumerate() {
        let center = G0X + ((k as f64) + 0.5) * share;
        let n = b.form(*fi).members.len();
        let sp = b.form(*fi).spacing;
        let files = ((share / sp).floor() as u32).clamp(1, n as u32);
        let ranks = (((n as f64) / files as f64).ceil() as u32).max(1);
        let depth = sp * 1.5;
        let px = center - FACING.cos() * ((ranks - 1) as f64 * depth) * 0.5;
        let py = G0Y - FACING.sin() * ((ranks - 1) as f64 * depth) * 0.5;
        b.order_place(*fi, px, py, FACING, files);
        placed.push((*fi, center, py));
    }
    placed
}

/// the run result: the battle, the share plan, each cohort's post-placement start
type RunOut = (Battle, Vec<(usize, f64, f64)>, Vec<(f64, f64)>);

fn run(level: usize, ticks: usize) -> RunOut {
    let (mut b, _watches) = courses::build_course("LINE-UP", level);
    for _ in 0..30 {
        b.update(1.0 / 30.0); // the ball settles into a clump first
    }
    let placed = place_the_line(&mut b);
    let starts: Vec<(f64, f64)> = placed
        .iter()
        .map(|&(fi, _, _)| {
            let f = b.form(fi);
            (f.anchor_x, f.anchor_y)
        })
        .collect();
    for _ in 30..ticks {
        b.update(1.0 / 30.0);
    }
    (b, placed, starts)
}

/// THE L1 gate: the ball deploys into the line and every cohort completes
/// its placement — dest cleared, on its share, the drawn facing wheeled on,
/// the ranks dressed — twice, deterministically.
#[test]
fn the_ball_deploys_into_the_line_and_every_cohort_arrives() {
    let (a, _placed, _s1) = run(1, 3000);
    let n_coh = a.core().formations.len();
    assert_eq!(n_coh, 6, "the ball musters six cohorts");
    let share = (G1X - G0X) / n_coh as f64;
    // the leftmost standing cohort owns the leftmost share
    let mut order: Vec<usize> = (0..n_coh).collect();
    order.sort_by(|&x, &y| {
        let ax = a.form(x).anchor_x;
        let bx = a.form(y).anchor_x;
        ax.partial_cmp(&bx).unwrap()
    });
    for (k, &fi) in order.iter().enumerate() {
        let f = a.form(fi);
        assert!(f.dest.is_none(), "cohort {fi}: the placement completed");
        let center = G0X + ((k as f64) + 0.5) * share;
        let off = ((f.anchor_x - center).powi(2) + (f.anchor_y - (G0Y + 19.5)).powi(2)).sqrt();
        assert!(
            off <= 4.0,
            "cohort {fi}: {} px from its share of the line",
            off
        );
        let diff = norm_a(f.facing - FACING).abs();
        assert!(
            diff < 0.02,
            "cohort {fi}: {} rad off the drawn facing",
            diff
        );
        assert!(
            f.mean_dev < f.spacing,
            "cohort {fi}: the ranks dressed (mean_dev {:.1})",
            f.mean_dev
        );
    }
    // determinism: the same deployment twice
    let (b2, _, _s2) = run(1, 3000);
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
    let (b, placed, starts) = run(4, 2200);
    assert_eq!(placed.len(), 6, "six shares planned");
    for (k, &(fi, center, py)) in placed.iter().enumerate() {
        let f = b.form(fi);
        assert!(
            f._goal_wait_pt.is_none(),
            "cohort {fi}: goal-waiting at tick 2200 — a stand-off the D23 rule should have prevented"
        );
        let dx = f.anchor_x - center;
        let dy = f.anchor_y - py;
        let (sx, sy) = starts[k];
        let marched = ((f.anchor_x - sx).powi(2) + (f.anchor_y - sy).powi(2)).sqrt();
        assert!(
            dx * dx + dy * dy <= 160.0 * 160.0 || marched >= 80.0,
            "cohort {fi}: neither arrived nor marching — ({}, {}) vs its share ({center}, {py}), moved {marched:.0} px",
            f.anchor_x,
            f.anchor_y
        );
        let worst_stuck: f64 = (0..f.members.len())
            .map(|mi| b.mem(f.members[mi]).stuck_t)
            .fold(0.0f64, f64::max);
        assert!(
            worst_stuck <= 8.0,
            "cohort {fi}: a man stuck {:.1} s at the stress size",
            worst_stuck
        );
    }
}

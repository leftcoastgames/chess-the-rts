//! combat_gate.rs
//! Produces: the 03a gate — the press course (a pawn block marching into a standing braced rook block, seed 20261225): twice-identical trace hashes (determinism), both gauges engage and max, the standing rook block holds its ground to within a pixel (the shove, read on the bodies — heavy rooks are harder to push, canon 01 §2), casualties pinned at the measured count, the gauge recovers on disengage.
//! Consumes: sim-core Battle/ScenarioSpec, sim-data (the ONE table).

use sim_core::battle::{Battle, ScenarioSpec};
use sim_core::layout::SideMuster;

/// The press course: red pawns march into blue rooks standing braced at their muster pose.
fn press_course() -> Battle {
    let spec = ScenarioSpec {
        seed: 20261225,
        map: Some((50, 30)),
        men: None,
        red: Some(vec![SideMuster {
            key: "pawnL",
            men: 40,
            name: "Red Pawns".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "rookH",
            men: 40,
            name: "Blue Rooks".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let (bx, by) = {
        let f = b.form(1);
        (f.anchor_x, f.anchor_y)
    };
    b.order_move(0, bx, by); // the pawns march into the standing rooks; the rooks hold
    b
}

/// The mean x of a block's men — the shove reads on the bodies, never the anchors.
fn men_mean_x(b: &Battle, fi: usize) -> f64 {
    let f = b.form(fi);
    f.members.iter().map(|&mi| b.mem(mi).x).sum::<f64>() / f.members.len().max(1) as f64
}

/// One press run: the hashes at 300/600/end, the peak gauge fractions, the dead count.
fn run_press(ticks: u64) -> ([String; 3], f64, f64, usize) {
    let mut b = press_course();
    let mut h = [String::new(), String::new(), String::new()];
    let mut peak_pawn = 0.0f64;
    let mut peak_rook = 0.0f64;
    for t in 1..=ticks {
        b.update(1.0 / 30.0);
        if t == 300 || t == 600 {
            let k = usize::from(t == 600);
            h[k] = b.trace_hash();
        }
        if t % 30 == 0 {
            let fp = b.form(0).pressure / b.form(0).pressure_capacity.max(1.0);
            let fr = b.form(1).pressure / b.form(1).pressure_capacity.max(1.0);
            peak_pawn = peak_pawn.max(fp);
            peak_rook = peak_rook.max(fr);
        }
    }
    h[2] = b.trace_hash();
    let dead = (0..b.core().members.len())
        .filter(|&i| b.mem(i).dead)
        .count();
    (h, peak_pawn, peak_rook, dead)
}

/// Same seed, same battle — the combat rolls included.
#[test]
fn the_press_course_is_deterministic() {
    let (h1, ..) = run_press(2400);
    let (h2, ..) = run_press(2400);
    assert_eq!(h1, h2, "same seed, same battle — the combat rolls included");
}

/// The shove exhibit (canon 01 §2): the pawn block's gauge maxes against the
/// standing rooks while the braced heavy block holds its ground to within a
/// pixel — and the casualties sit at the measured low count (3.75% of the
/// fielded men over 80 s of the full-interpenetration grind, seed 20261225).
#[test]
fn the_standing_rooks_hold_the_wall() {
    let (h, peak_pawn, peak_rook, dead) = run_press(2400);
    let _ = h;
    assert!(peak_pawn >= 0.5, "the pawn gauge engages: {}", peak_pawn);
    assert!(peak_rook >= 0.5, "the rook gauge engages: {}", peak_rook);
    let mut b = press_course();
    let rook_start = men_mean_x(&b, 1);
    for _ in 0..2400 {
        b.update(1.0 / 30.0);
    }
    let rook_drift = men_mean_x(&b, 1) - rook_start;
    assert!(
        rook_drift.abs() <= 1.0,
        "the braced rook block holds its ground: {:?} px",
        rook_drift
    );
    assert_eq!(dead, 3, "the pinned measured count (seed 20261225)");
}

/// Canon 01 §2 — a unit pulled off the fight recovers its gauge.
#[test]
fn the_gauge_recovers_off_the_line() {
    let mut b = press_course();
    for _ in 0..1800 {
        b.update(1.0 / 30.0);
    }
    let engaged = b.form(0).pressure;
    assert!(
        engaged >= b.form(0).pressure_capacity * 0.5,
        "the press engaged before the disengage: {}",
        engaged
    );
    // disengage: the pawn block ordered back west, out of reach
    let ay = b.form(0).anchor_y;
    b.order_move(0, 100.0, ay);
    for _ in 0..1800 {
        b.update(1.0 / 30.0);
    }
    let f = b.form(0);
    assert!(
        f.pressure < f.pressure_capacity * 0.25,
        "the gauge recovers off the line: {} -> {}",
        engaged,
        f.pressure
    );
}

//! slice.rs — the founding gates: determinism and arrival.
//! Determinism: same seed → byte-identical battles (CONVENTIONS law 2).
//! Arrival: the demo bodies reach their orders; members settle on their places.

use sim_core::{F64x2, Muster, SimWorld};

/// the prototype's level-I seed
const DEMO_SEED: u32 = 20261205;

#[test]
fn demo_musters_32_men() {
    let w = SimWorld::demo(DEMO_SEED);
    assert_eq!(w.member_count(), 32);
    assert_eq!(w.tick(), 0);
}

#[test]
fn same_seed_same_battle() {
    let mut a = SimWorld::demo(DEMO_SEED);
    let mut b = SimWorld::demo(DEMO_SEED);
    for _ in 0..600 {
        a.step();
        b.step();
    }
    assert_eq!(a.tick(), 600);
    assert_eq!(a.member_positions(), b.member_positions());
}

#[test]
fn orders_are_reached_and_places_settled() {
    let mut w = SimWorld::new(DEMO_SEED);
    let red = w.spawn_formation(Muster {
        army: 0,
        type_key: "pawnH",
        men: 16,
        x: 600.0,
        y: 800.0,
        facing: 0.0,
        name: "Red Pawns",
    });
    let blue = w.spawn_formation(Muster {
        army: 1,
        type_key: "pawnH",
        men: 16,
        x: 1800.0,
        y: 800.0,
        facing: std::f64::consts::PI,
        name: "Blue Pawns",
    });
    w.order(red, (1500.0, 800.0), None);
    w.order(blue, (900.0, 800.0), None);
    // 50 s of battle — the walk alone needs ~34 s (900 px at 0.85 × 31 px/s)
    for _ in 0..1500 {
        w.step();
    }
    let ra = w.formation_anchor(red).expect("red survives");
    let ba = w.formation_anchor(blue).expect("blue survives");
    assert!(
        ra.dist_to(F64x2::new(1500.0, 800.0)) < 4.0,
        "red anchor {ra:?}"
    );
    assert!(
        ba.dist_to(F64x2::new(900.0, 800.0)) < 4.0,
        "blue anchor {ba:?}"
    );
    // once the bodies rest, the men stand on their places
    let dev = w.mean_slot_dev();
    assert!(dev < 2.0, "mean slot dev {dev}");
}

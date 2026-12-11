//! order_roundtrip.rs
//! Produces: the plan-02 gate #3 witness — an order issued mid-march through
//! the view's exact path (load_course + step + order_move) must be
//! deterministic: the same order at the same tick lands the same position
//! hash, and it differs from marching without the order.  H_ORDER below is
//! THE constant; godot/tests/smoke_orders.gd asserts the same number through
//! the 3D scene's input path.
//! Consumes: sim-core courses::build_course, Battle::order_move.
use sim_core::battle::Battle;
use sim_core::courses;

/// GAP-WIDE L1: 300 steps, order cohort 0 to (1500, 900), step to 1500.
fn run_ordered() -> Battle {
    let (mut b, watches) = courses::build_course("GAP-WIDE", 1);
    for wch in &watches {
        if let Some((ox, oy)) = wch.order {
            b.order_move(wch.formation, ox, oy);
        }
    }
    for _ in 0..300 {
        b.update(1.0 / 30.0);
    }
    b.order_move(0, 1500.0, 900.0);
    for _ in 300..1500 {
        b.update(1.0 / 30.0);
    }
    b
}

/// PARADE: the Rust-only showcase course must be deterministic too — the
/// scene smoke pins its tick-30 hash against this constant.
#[test]
fn parade_is_deterministic() {
    let (mut a, w) = courses::build_course("PARADE", 1);
    for wch in &w {
        if let Some((ox, oy)) = wch.order {
            a.order_move(wch.formation, ox, oy);
        }
    }
    for _ in 0..30 {
        a.update(1.0 / 30.0);
    }
    let (mut b, w2) = courses::build_course("PARADE", 1);
    for wch in &w2 {
        if let Some((ox, oy)) = wch.order {
            b.order_move(wch.formation, ox, oy);
        }
    }
    for _ in 0..30 {
        b.update(1.0 / 30.0);
    }
    assert_eq!(
        a.trace_hash(),
        b.trace_hash(),
        "PARADE must be deterministic"
    );
    // PARADE_T30 — mirrored in tools/check.sh's 3D-scene witness
    assert_eq!(a.trace_hash(), "8893bb964ac08944");
}

/// The heavy pawn is slower than the light pawn — the ONE table's canon that
/// the overtake scenarios lean on (02d-tweaks: the PARADE showcase).
#[test]
fn heavy_pawn_is_slower() {
    use sim_data::tables;
    assert!(
        tables::unit("pawnH").speed < tables::unit("pawnL").speed,
        "pawnH {} must be slower than pawnL {}",
        tables::unit("pawnH").speed,
        tables::unit("pawnL").speed
    );
}

#[test]
fn the_order_witness_is_deterministic_and_real() {
    let a = run_ordered();
    let b = run_ordered();
    let ha = a.trace_hash();
    let hb = b.trace_hash();
    assert_eq!(ha, hb, "same seed + same order must land the same hash");
    // the no-order control: the same 1500 ticks without the mid-march order
    let (mut c, watches) = courses::build_course("GAP-WIDE", 1);
    for wch in &watches {
        if let Some((ox, oy)) = wch.order {
            c.order_move(wch.formation, ox, oy);
        }
    }
    for _ in 0..1500 {
        c.update(1.0 / 30.0);
    }
    assert_ne!(ha, c.trace_hash(), "the order must actually change the run");
    // H_ORDER — mirrored verbatim in godot/tests/smoke_orders.gd
    assert_eq!(ha, "748bb1ee5760c5e1", "committed witness constant");
}

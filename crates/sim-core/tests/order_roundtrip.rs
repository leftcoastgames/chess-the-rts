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

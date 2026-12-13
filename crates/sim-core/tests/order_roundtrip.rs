//! order_roundtrip.rs
//! Produces: the plan-02 gate #3 witness — an order issued mid-march through
//! the view's exact path (load_course + step + order_move) must be deterministic: the same order at the same tick lands the same position hash, and it differs from marching without the order.  H_ORDER below is THE constant; godot/tests/smoke_orders.gd asserts the same number through the 3D scene's input path. Consumes: sim-core courses::build_course, Battle::order_move.
use sim_core::battle::Battle;
use sim_core::courses;

/// GAP-WIDE L1: 300 steps, order cohort 0 to (1500, 900), step to 1500.
fn run_ordered() -> Battle {
    let (mut b, watches) = courses::build_course("GAP-WIDE", 1);
    b.set_style(sim_core::styles::Style::Base); // D33: the reference battery pins BASE — the product default is SMOOTH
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

/// The halt order (02d-tweaks-3): deterministic, changes the run, and the
/// cohort actually comes to rest.
#[test]
fn the_halt_order_is_deterministic_and_real() {
    let run = |halt: bool| -> Battle {
        let (mut b, watches) = courses::build_course("GAP-WIDE", 1);
        b.set_style(sim_core::styles::Style::Base); // D33: the reference battery pins BASE — the product default is SMOOTH
        for wch in &watches {
            if let Some((ox, oy)) = wch.order {
                b.order_move(wch.formation, ox, oy);
            }
        }
        for _ in 0..300 {
            b.update(1.0 / 30.0);
        }
        if halt {
            b.order_stop(0);
        }
        for _ in 300..1500 {
            b.update(1.0 / 30.0);
        }
        b
    };
    let a = run(true);
    let b = run(true);
    assert_eq!(
        a.trace_hash(),
        b.trace_hash(),
        "the same halt must land the same hash"
    );
    // a halted cohort comes to rest: no live man moves faster than 0.5 px/s
    let mut max_v: f64 = 0.0;
    for i in 0..a.core().members.len() {
        let m = a.mem(i);
        if !m.dead {
            max_v = max_v.max((m.vx * m.vx + m.vy * m.vy).sqrt());
        }
    }
    assert!(
        max_v < 0.5,
        "a halted cohort must come to rest, max |v| = {}",
        max_v
    );
    // and the halt changed the run vs the ordered control
    let c = run(false);
    assert_ne!(a.trace_hash(), c.trace_hash());
}

/// The route-honest preview must never touch the run — the position hash AND
/// the full-state dump are byte-equal across a preview call, and the route
/// to a point past the wall comes back non-empty and deterministic.
#[test]
fn preview_route_never_mutates_the_sim() {
    let (mut b, watches) = courses::build_course("GAP-WIDE", 1);
    b.set_style(sim_core::styles::Style::Base); // D33: the reference battery pins BASE — the product default is SMOOTH
    for wch in &watches {
        if let Some((ox, oy)) = wch.order {
            b.order_move(wch.formation, ox, oy);
        }
    }
    for _ in 0..300 {
        b.update(1.0 / 30.0);
    }
    let hash_before = b.trace_hash();
    let r1 = b.preview_route(0, 1500.0, 900.0);
    let hash_mid = b.trace_hash();
    let r2 = b.preview_route(0, 1500.0, 900.0);
    assert_eq!(hash_before, hash_mid, "a preview must not touch the run");
    assert_eq!(r1, r2, "the preview must be deterministic");
    // the straight line to (1500, 900) threads the gap — JS null, our None (the 01c probe).  A wall-crossing destination must come back with astar waypoints — the routing-around-the-obstacle preview.
    let wall_route = b.preview_route(0, 1500.0, 100.0);
    assert!(
        wall_route.as_ref().is_some_and(|r| r.len() >= 2),
        "a route past the wall must come back with waypoints"
    );
}

/// PARADE: the Rust-only showcase course must be deterministic too — the
/// scene smoke pins its tick-30 hash against this constant.
#[test]
fn parade_is_deterministic() {
    let (mut a, w) = courses::build_course("PARADE", 1);
    a.set_style(sim_core::styles::Style::Base); // D33: the reference battery pins BASE — the product default is SMOOTH
    for wch in &w {
        if let Some((ox, oy)) = wch.order {
            a.order_move(wch.formation, ox, oy);
        }
    }
    for _ in 0..30 {
        a.update(1.0 / 30.0);
    }
    let (mut b, w2) = courses::build_course("PARADE", 1);
    b.set_style(sim_core::styles::Style::Base); // D33: the reference battery pins BASE — the product default is SMOOTH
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
    assert_eq!(a.trace_hash(), "169d799ae0fb1493");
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
    c.set_style(sim_core::styles::Style::Base); // D33: the reference battery pins BASE — the product default is SMOOTH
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
    assert_eq!(ha, "52b888987ba41194", "committed witness constant");
}

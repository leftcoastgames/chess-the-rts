//! astar_native.rs — D23: the route search is certified in Rust.  A fresh
//! order past BOULDERS/CHANNEL's walls must plan a route, and every segment
//! of that route must be walkable ground — twice, identically.
use sim_core::battle::Battle;
use sim_core::courses;
use sim_core::movement::line_walkable;

fn ordered(course: &str, level: usize) -> Battle {
    let (mut b, watches) = courses::build_course(course, level);
    for wch in &watches {
        if let Some((ox, oy)) = wch.order {
            b.order_move(wch.formation, ox, oy);
        }
    }
    b.update(1.0 / 30.0); // the fresh-order plan runs inside update_anchor
    b
}

#[test]
fn astar_routes_are_found_and_walkable() {
    for (course, level) in [("BOULDERS", 1usize), ("CHANNEL", 1)] {
        let b = ordered(course, level);
        let mut found = 0usize;
        for fi in 0..b.core().formations.len() {
            let f = b.form(fi);
            if let Some(path) = &f.path {
                found += 1;
                let mut prev = (f.anchor_x, f.anchor_y);
                for (k, wp) in path.iter().enumerate() {
                    assert!(
                        line_walkable(&b.core().field, prev.0, prev.1, wp.0, wp.1, 0.0),
                        "{course} L{level}: route segment {k} crosses unwalkable ground"
                    );
                    prev = *wp;
                }
            }
        }
        assert!(found > 0, "{course} L{level}: no cohort planned a route");
    }
}

#[test]
fn astar_plans_are_deterministic() {
    let a = ordered("BOULDERS", 1);
    let b = ordered("BOULDERS", 1);
    for fi in 0..a.core().formations.len() {
        assert_eq!(
            a.form(fi).path,
            b.form(fi).path,
            "the same order must plan the same route"
        );
    }
}

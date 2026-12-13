//! probe_d26.rs — the preview cases' completion ticks + the parked-friend shove witness.
//! SCRATCH (turn 1) turned witness: probe_friend_shove pins the contested-destination behavior (D26 option A — the honest grind).
//! Consumes: sim_core::courses (GAP-WIDE), sim_core::battle.
use sim_core::battle::Battle;
use sim_core::courses;

fn gap_wide(steps: u32) -> Battle {
    let (mut b, watches) = courses::build_course("GAP-WIDE", 1);
    for wch in &watches {
        if let Some((ox, oy)) = wch.order {
            b.order_move(wch.formation, ox, oy);
        }
    }
    for _ in 0..steps {
        b.update(1.0 / 30.0);
    }
    b
}

#[test]
fn probe_preview_completion() {
    let cases = [
        ("GAP-WIDE", 1500.0, 800.0, -std::f64::consts::FRAC_PI_2, 7),
        ("GAP-WIDE", 1200.0, 300.0, 0.0, 8),
        ("GAP-WIDE", 1450.0, 950.0, 0.6, 19),
    ];
    for (course, x, y, facing, files) in cases {
        let mut b = gap_wide(60);
        b.order_place(0, x, y, facing, files);
        let mut done = 0usize;
        for t in 60..2500 {
            b.update(1.0 / 30.0);
            if b.form(0).dest.is_none() {
                done = t;
                break;
            }
        }
        eprintln!("{course} ({x},{y}) files {files}: done tick {done}");
    }
}

#[test]
fn probe_friend_shove() {
    let b = gap_wide(60);
    for wch in b.core().armies[0].formations.clone() {
        let _ = wch;
    }
    // reproduce the parked-friend run: the course's own orders, then the wall
    let (mut b2, watches) = courses::build_course("GAP-WIDE", 1);
    for wch in &watches {
        if let Some((ox, oy)) = wch.order {
            b2.order_move(wch.formation, ox, oy);
        }
    }
    let blocker = b2.muster_at(0, "pawnL", 19, 1900.0, 800.0, 0.0, "The Wall".into(), 10);
    let wall0 = (b2.form(blocker).anchor_x, b2.form(blocker).anchor_y);
    let mut done = 0usize;
    for t in 0..3000 {
        b2.update(1.0 / 30.0);
        if t % 250 == 0 {
            let f = b2.form(0);
            let ds = f.dest_slots.clone().unwrap_or_default();
            let mut worst = 0.0f64;
            for &mi in &f.members {
                let m = b2.mem(mi);
                let si = m.slot;
                if si >= 0 && (si as usize) < ds.len() {
                    let (tx, ty) = ds[si as usize];
                    worst = worst.max(((tx - m.x).powi(2) + (ty - m.y).powi(2)).sqrt());
                }
            }
            eprintln!("  t{t} dest={} worst={worst:.2}", f.dest.is_some());
        }
        if t > 200 && b2.form(0).dest.is_none() {
            done = t;
            break;
        }
    }
    let wall1 = (b2.form(blocker).anchor_x, b2.form(blocker).anchor_y);
    let disp = ((wall1.0 - wall0.0).powi(2) + (wall1.1 - wall0.1).powi(2)).sqrt();
    eprintln!(
        "friend shove: block done tick {done}, wall displaced {disp:.1} px to ({:.0},{:.0})",
        wall1.0, wall1.1
    );
    // The honest D27 witness: an order point parked ON a friend (a D22 violation by construction) stays contested — the engine has no friend-awareness in orders (the pre-D26 goal-wait politics are gone), so the mover grinds and the order never completes.  The resolution law (goal-wait reborn, or physical annexation) is turn-3 work; this test pins the current behavior so the change is measured when it lands.
    assert_eq!(done, 0, "the parked-order-point case must stay visible");
    assert_eq!(disp, 0.0, "a standing cohort's anchor never moves");
    assert!(
        b2.form(0).dest.is_some(),
        "the contested order stays live (the honest grind)"
    );
}

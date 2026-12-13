//! courses_gate.rs — the D23 courses gate: every scripted course at every level
//! (L1–L4) runs twice, hash-equal, and meets the bars measured from these runs
//! (stuckMax / cohMin / arrival; FIELD determinism-only; replaces the JS oracle).
use sim_core::battle::{Battle, ScenarioSpec};
use sim_core::courses;
use sim_data::tables;

/// The courses — every entry runs at levels 1–4, twice.  LINE-UP is
/// excluded: it carries placement orders and has its own gate
/// (tests/line_up.rs).
const COURSES: &[&str] = &[
    "GAP-WIDE",
    "GAP-NARROW",
    "BOULDERS",
    "CHANNEL",
    "OPEN-RANKS",
    "OVERTAKE",
    "FRIEND-LINE",
    "CONVOY",
    "CROSS",
];

/// The ticks per run: the near levels march the full course — the channel
/// route is ~2100 px at ~24.6 px/s (≈85 s + the squeeze), so the L1/L2
/// window must reach it; the deep levels (L3/L4) run shorter — the volume
/// is the test.
fn ticks_for(level: usize) -> usize {
    if level <= 2 { 2700 } else { 600 }
}

/// The behavioral bars per course: (course, coh_min bar, stuck_max bar) —
/// RE-BASELINED at D27 (the finished ultra-simple baseline: moving-anchor
/// slots, shape-keeping cohesion, dev-based stuck clock).  Measured from
/// these very runs (release, 2700/600 ticks, worst watch across L1–L4) plus
/// a regression margin.  The solo marches hold 96+; every crossing course
/// honestly crashes cohesion at the pinch — a 0.0 bar is NO floor: that
/// cost is exactly what the style bench (tests/movement_bench.rs) measures
/// the other styles against, and what 02f's drills will tighten.
const BARS: &[(&str, f64, f64)] = &[
    //             coh    stuck   measured
    ("GAP-WIDE", 92.0, 1.0),   // 98.7 / 0.00
    ("GAP-NARROW", 8.0, 1.5),  // 12.7 / 0.93 — the L2 funnel's honest squeeze
    ("BOULDERS", 56.0, 1.2),   // 62.7 / 0.70
    ("CHANNEL", 0.0, 3.0),     // 0.0 / 2.20 — the canyon crush is the point
    ("OPEN-RANKS", 0.0, 3.6),  // 0.0 / 3.00 — the knight file threads the line
    ("OVERTAKE", 0.0, 3.0),    // 0.0 / 2.30
    ("FRIEND-LINE", 0.0, 3.6), // 0.0 / 3.00 — face-to-face costs all cohesion
    ("CONVOY", 0.0, 3.6),      // 0.0 / 3.00
    ("CROSS", 0.0, 3.6),       // 0.0 / 3.00
];

/// (course, watch name) pairs EXEMPT from the scripted-arrival bar — EMPTY
/// at D27: CONVOY's L2 pawns now arrive (56.7 s) and CHANNEL's L2 squeeze
/// fits the widened 2700-tick window.
const NO_ARRIVE: &[(&str, &str)] = &[];

const FNV_OFFSET: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;

fn eat(mut h: u64, v: f64) -> u64 {
    for byte in v.to_le_bytes() {
        h = (h ^ byte as u64).wrapping_mul(FNV_PRIME);
    }
    h
}

/// The position witness: every member's (x, y, vx, vy), then every anchor.
fn position_hash(b: &Battle) -> String {
    let mut h = FNV_OFFSET;
    for (i, _) in b.core().members.iter().enumerate() {
        let m = b.mem(i);
        h = eat(h, m.x);
        h = eat(h, m.y);
        h = eat(h, m.vx);
        h = eat(h, m.vy);
    }
    for (fi, _) in b.core().formations.iter().enumerate() {
        let f = b.form(fi);
        h = eat(h, f.anchor_x);
        h = eat(h, f.anchor_y);
    }
    format!("{h:016x}")
}

/// The field witness: tiles + clearance — the painted ground is
/// deterministic across builds.
fn field_hash(b: &Battle) -> String {
    let mut h = FNV_OFFSET;
    for &t in &b.core().field.tiles {
        h = eat(h, f64::from(t));
    }
    for &c in &b.core().field.clearance {
        h = eat(h, f64::from(c));
    }
    format!("{h:016x}")
}

/// 09_courses.js tickWatch, verbatim (the measurement is part of the gate).
fn tick_watch(w: &Battle, watches: &mut [courses::Watch], t: f64) {
    for wch in watches.iter_mut() {
        let f = w.form(wch.formation);
        if wch.px0.is_none() {
            wch.px0 = Some(f.anchor_x);
            wch.lx = f.anchor_x;
            wch.ly = f.anchor_y;
        }
        if wch.order.is_some()
            && wch.arrive_t.is_none()
            && f.dest.is_none()
            && f.avx.hypot(f.avy) < 0.6
        {
            wch.arrive_t = Some(t);
        }
        if f.cohesion < wch.coh_min {
            wch.coh_min = f.cohesion;
        }
        let sp = if f.spacing == 0.0 { 1.0 } else { f.spacing };
        for &mi in &f.members {
            let m = w.mem(mi);
            if m.stuck_t > wch.stuck_max {
                wch.stuck_max = m.stuck_t;
            }
            let d = m.dev / sp;
            if d > wch.dev_max_sp {
                wch.dev_max_sp = d;
            }
        }
        wch.walked += ((f.anchor_x - wch.lx).powi(2) + (f.anchor_y - wch.ly).powi(2)).sqrt();
        wch.lx = f.anchor_x;
        wch.ly = f.anchor_y;
    }
}

fn build_and_run(
    course: &str,
    level: usize,
    ticks: usize,
) -> (Battle, Vec<courses::Watch>, String, String) {
    let (mut b, mut watches) = courses::build_course(course, level);
    // D33: the courses battery keeps testing the REFERENCE march — the bars are D27-rebaselined for BASE and the product's default is now SMOOTH, so the style is pinned before the order-time laws see the orders
    b.set_style(sim_core::styles::Style::Base);
    for wch in &watches {
        if let Some((ox, oy)) = wch.order {
            b.order_move(wch.formation, ox, oy);
        }
        if let Some((px, py, pf, pfl)) = wch.place {
            b.order_place(wch.formation, px, py, pf, pfl);
        }
    }
    let mut t = 0.0f64;
    for _ in 0..ticks {
        b.update(1.0 / 30.0);
        t += 1.0 / 30.0;
        tick_watch(&b, &mut watches, t);
    }
    let pos = position_hash(&b);
    let field = field_hash(&b);
    (b, watches, pos, field)
}

#[test]
fn the_courses_run_deterministically_and_meet_the_bars() {
    let report = std::env::var("GATE_REPORT").as_deref() == Ok("1");
    for &course in COURSES {
        for level in 1..=4 {
            let ticks = ticks_for(level);
            let (b, watches, pos_a, field_a) = build_and_run(course, level, ticks);
            let (_, _, pos_b, field_b) = build_and_run(course, level, ticks);
            assert_eq!(
                pos_a, pos_b,
                "{course} L{level}: same seed must land the same battle"
            );
            assert_eq!(
                field_a, field_b,
                "{course} L{level}: the painted field must be identical across builds"
            );
            // the muster matches the ONE table (every cohort is shape-sized)
            let want = tables::SCENARIOS[level - 1].men as usize;
            assert_eq!(
                b.form(0).members.len(),
                want,
                "{course} L{level}: cohort 0 musters the scenario's men"
            );
            for wch in &watches {
                eprintln!(
                    "REPORT {course} L{level} {}: arrive={:?} stuck={:.2} coh={:.1} walked={:.0}",
                    wch.name, wch.arrive_t, wch.stuck_max, wch.coh_min, wch.walked
                );
                if report {
                    continue;
                }
                let (coh_bar, stuck_bar) = match BARS.iter().find(|(c, _, _)| *c == course) {
                    Some((_, coh, stuck)) => (*coh, *stuck),
                    None => panic!("{course}: no bars — measure with GATE_REPORT=1"),
                };
                assert!(
                    wch.coh_min >= coh_bar,
                    "{course} L{level} {}: cohMin {:.1} < the {coh_bar} bar",
                    wch.name,
                    wch.coh_min
                );
                assert!(
                    wch.stuck_max <= stuck_bar,
                    "{course} L{level} {}: stuckMax {:.2} > the {stuck_bar} s bar",
                    wch.name,
                    wch.stuck_max
                );
                // near-level arrival bar; NO_ARRIVE exempts known stragglers
                if wch.order.is_some()
                    && level <= 2
                    && !NO_ARRIVE.contains(&(course, wch.name.as_str()))
                {
                    assert!(
                        wch.arrive_t.is_some(),
                        "{course} L{level} {}: the scripted watch never arrived",
                        wch.name
                    );
                }
            }
        }
    }
}

/// FIELD — the game itself (the chess muster, standing).  Determinism only:
/// no scripted orders exist to meet arrival bars.  L1 rides the default
/// gate; L2–L4 (the volume levels) under RUN_FIELD=1.
#[test]
fn field_standing_muster_is_deterministic() {
    let levels: Vec<usize> = if std::env::var("RUN_FIELD").as_deref() == Ok("1") {
        vec![1, 2, 3, 4]
    } else {
        vec![1]
    };
    for level in levels {
        let ticks = ticks_for(level);
        let scen = &tables::SCENARIOS[level - 1];
        let build = || {
            Battle::new(&ScenarioSpec {
                seed: scen.seed,
                map: Some((scen.map_cols, scen.map_rows)),
                men: Some(scen.men),
                red: None,
                blue: None,
            })
        };
        let (mut a, mut b) = (build(), build());
        let (red_side, blue_side) = tables::chess_sides(scen.men);
        let want: u32 = red_side.iter().chain(blue_side.iter()).map(|e| e.men).sum();
        assert_eq!(
            a.core().members.len(),
            want as usize,
            "FIELD L{level}: the chess muster"
        );
        for _ in 0..ticks {
            a.update(1.0 / 30.0);
            b.update(1.0 / 30.0);
        }
        assert_eq!(
            position_hash(&a),
            position_hash(&b),
            "FIELD L{level}: same seed must land the same battle"
        );
        assert_eq!(field_hash(&a), field_hash(&b), "FIELD L{level}: the field");
    }
}

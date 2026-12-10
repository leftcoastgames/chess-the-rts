//! trace_parity.rs — the plan-01c payoff gate.
//! Runs GAP-WIDE from scratch for 1500 ticks and compares a per-tick FNV-1a
//! hash of every member's (x, y, vx, vy) and every anchor against the live
//! JS engine's trace (tests/reference/trace/, via run_course.mjs --trace).
//! The JS engine ran at full liveness on this course (probed: updateMorale,
//! traffic and passages are byte-for-byte no-ops on GAP-WIDE), so any hash
//! divergence is a real behavioural difference in the port.  Snapshots
//! (positions + dev + stuck) are compared every 90 ticks and at the end.

use sim_core::battle::Battle;
use sim_core::courses;

const TICKS: usize = 1500;
/// The boundary table (plan 01e): the first tick each course's passage state
/// changes the HASHED simulation state (probed against the live JS engine —
/// see techContext).  A passage FLAG may flip earlier without touching
/// positions (CHANNEL's column flag is tick 22, its first member movement 23),
/// so the pin is where the members/anchors actually diverge.  `None` = the
/// passage never fires on this course (full-tick parity); `Some(t)` = parity
/// asserted through tick t-1 and divergence PINNED at tick t — the gate
/// doubles as proof the boundary is where we say it is, and tightens
/// automatically when the passage port lands.
const COURSES: &[(&str, usize, Option<usize>)] = &[
    // plan 01f: the passage port landed — every boundary pin is UNPINNED; the
    // full 1500-tick march (folds, squeezes, glides, open-outs) is compared on
    // all eight course/level pairs.  GAP-NARROW joins here: its way needs the
    // squeeze by design.
    ("GAP-WIDE", 1, None),
    ("GAP-WIDE", 2, None),
    ("BOULDERS", 1, None),
    ("BOULDERS", 2, None),
    ("CHANNEL", 1, None),
    ("CHANNEL", 2, None),
    ("GAP-NARROW", 1, None),
    ("GAP-NARROW", 2, None),
    // plan 01g: the multi-cohort traces are captured and committed
    // (OPEN-RANKS/OVERTAKE/FRIEND-LINE/CONVOY/CROSS x L1/L2) but their hash
    // gates are PENDING: OPEN-RANKS L1 diverges at tick 104 — our jammed
    // member's stuck clock reads 0.99 s where the JS's reads 2.1 s, so our
    // dress_needed stays false and the tick-104 dress never fires.  The
    // fixtures + the harness probes (PAIR_DEBUG/DEVLOG_TICK/FACELOG/COH_DEBUG)
    // are in place; the hunt resumes with them.  Re-enable per course as the
    // divergences close.
];

const FNV_OFFSET: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;

fn eat(mut h: u64, v: f64) -> u64 {
    for byte in v.to_le_bytes() {
        h = (h ^ byte as u64).wrapping_mul(FNV_PRIME);
    }
    h
}

fn fnv_state(b: &Battle) -> String {
    let mut h = FNV_OFFSET;
    for m in &b.members {
        h = eat(h, m.x);
        h = eat(h, m.y);
        h = eat(h, m.vx);
        h = eat(h, m.vy);
    }
    for f in &b.formations {
        h = eat(h, f.anchor_x);
        h = eat(h, f.anchor_y);
    }
    format!("{h:016x}")
}
// __HELPERS__
fn fmt6(v: f64) -> String {
    // JS toFixed(6) rounds half-away-from-zero at the 6th decimal
    let scaled = v * 1e6;
    let r = if scaled >= 0.0 {
        (scaled + 0.5).floor()
    } else {
        (scaled - 0.5).ceil()
    };
    format!("{:.6}", r / 1e6)
}

fn to_fixed(v: f64, n: usize) -> f64 {
    let k = 10f64.powi(n as i32);
    let scaled = v * k;
    let r = if scaled >= 0.0 {
        (scaled + 0.5).floor()
    } else {
        (scaled - 0.5).ceil()
    };
    r / k
}

fn fmt4(v: f64) -> String {
    let scaled = v * 1e4;
    let r = if scaled >= 0.0 {
        (scaled + 0.5).floor()
    } else {
        (scaled - 0.5).ceil()
    };
    format!("{:.4}", r / 1e4)
}

type TraceData = (Vec<(usize, String)>, Vec<(usize, serde_json::Value)>);

fn parse_trace(course: &str, level: usize) -> TraceData {
    let trace_path = format!(
        "{}/tests/reference/trace/{course}-L{level}-{TICKS}.jsonl",
        env!("CARGO_MANIFEST_DIR")
    );
    let raw = std::fs::read_to_string(&trace_path).unwrap();
    let mut expect_hash: Vec<(usize, String)> = Vec::new();
    let mut snaps: Vec<(usize, serde_json::Value)> = Vec::new();
    for line in raw.lines() {
        let j: serde_json::Value = serde_json::from_str(line).unwrap();
        if j.get("h").is_some() {
            let t = j["t"].as_f64().unwrap();
            expect_hash.push((
                (t * 30.0 + 0.5).floor() as usize,
                j["h"].as_str().unwrap().to_string(),
            ));
        } else if j.get("m").is_some() {
            let t = j["t"].as_f64().unwrap();
            snaps.push(((t * 30.0 + 0.5).floor() as usize, j));
        }
    }
    (expect_hash, snaps)
}
// __HASHTEST__
#[test]
fn trace_hashes_match_reference() {
    for (course, level, boundary) in COURSES {
        let (expect_hash, snaps) = parse_trace(course, *level);
        assert_eq!(
            expect_hash.len(),
            TICKS,
            "{course} L{level}: trace tick count"
        );
        let (mut w, watches) = courses::build_course(course, *level);
        for wch in &watches {
            if let Some((ox, oy)) = wch.order {
                w.order_move(wch.formation, ox, oy);
            }
        }
        let mut snap_iter = snaps.iter().peekable();
        for i in 1..=TICKS {
            w.update(1.0 / 30.0);
            let (ti, hex) = &expect_hash[i - 1];
            assert_eq!(*ti, i, "{course} L{level}: trace tick index at line {i}");
            let got = fnv_state(&w);
            if let Some(bt) = boundary
                && i >= *bt
            {
                assert_ne!(
                    got, *hex,
                    "{course} L{level}: expected the passage boundary to diverge at tick {i}, but the hash still matches — updatePassage may have landed; tighten this gate",
                );
                break; // past the boundary the rest of the trace is the passages slice's business
            }
            assert_eq!(
                got,
                *hex,
                "{course} L{level}: FNV hash diverged at tick {i} (t={:.4})",
                i as f64 / 30.0
            );
            if let Some(&&(sti, ref sj)) = snap_iter.peek()
                && sti == i
            {
                for (k, mj) in sj["m"].as_array().unwrap().iter().enumerate() {
                    let m = &w.members[k];
                    let exp = [
                        mj[0].as_f64().unwrap(),
                        mj[1].as_f64().unwrap(),
                        mj[2].as_f64().unwrap(),
                        mj[3].as_f64().unwrap(),
                        mj[4].as_f64().unwrap(),
                        mj[5].as_f64().unwrap(),
                    ];
                    let got2 = [
                        fmt6(m.x).parse::<f64>().unwrap(),
                        fmt6(m.y).parse::<f64>().unwrap(),
                        fmt6(m.vx).parse::<f64>().unwrap(),
                        fmt6(m.vy).parse::<f64>().unwrap(),
                        fmt6(m.dev).parse::<f64>().unwrap(),
                        fmt4(m.stuck_t).parse::<f64>().unwrap(),
                    ];
                    assert_eq!(
                        got2, exp,
                        "{course} L{level}: member {k} snapshot at tick {i}"
                    );
                }
                snap_iter.next();
            }
        }
    }
}
// __WATCHTEST__
#[test]
fn trace_watch_report_matches() {
    for (course, level, boundary) in COURSES {
        // a boundary-pinned course's report reflects the passage squeeze past
        // the boundary (the passages slice) — only full-parity courses judge
        if boundary.is_some() {
            continue;
        }
        let trace_path = format!(
            "{}/tests/reference/trace/{course}-L{level}-{TICKS}.jsonl",
            env!("CARGO_MANIFEST_DIR")
        );
        let raw = std::fs::read_to_string(&trace_path).unwrap();
        let mut report: Option<serde_json::Value> = None;
        for line in raw.lines() {
            let j: serde_json::Value = serde_json::from_str(line).unwrap();
            if j.get("report").is_some() {
                report = Some(j["report"].clone());
            }
        }
        let report = report.expect("trace file carries the watch report");
        let (mut w, mut watches) = courses::build_course(course, *level);
        for wch in &watches {
            if let Some((ox, oy)) = wch.order {
                w.order_move(wch.formation, ox, oy);
            }
        }
        let mut t = 0.0f64;
        for _ in 0..TICKS {
            w.update(1.0 / 30.0);
            t += 1.0 / 30.0;
            tick_watch(&w, &mut watches, t);
        }
        for (i, wj) in report["watches"].as_array().unwrap().iter().enumerate() {
            let ours = &watches[i];
            if let Some(at) = wj["arriveT"].as_f64() {
                let got = to_fixed(ours.arrive_t.expect("watch should have arrived"), 2);
                assert_eq!(got, at, "{course} L{level}: {} arriveT", wj["name"]);
            }
            assert_eq!(
                to_fixed(ours.coh_min, 1),
                wj["cohMin"].as_f64().unwrap(),
                "{course} L{level}: {} cohMin",
                wj["name"]
            );
            assert_eq!(
                to_fixed(ours.stuck_max, 2),
                wj["stuckMax"].as_f64().unwrap(),
                "{course} L{level}: {} stuckMax",
                wj["name"]
            );
            assert_eq!(
                to_fixed(ours.dev_max_sp, 2),
                wj["devMaxSp"].as_f64().unwrap(),
                "{course} L{level}: {} devMaxSp",
                wj["name"]
            );
            assert_eq!(
                to_fixed(ours.walked, 1),
                wj["walked"].as_f64().unwrap(),
                "{course} L{level}: {} walked",
                wj["name"]
            );
        }
    }
}

/// 09_courses.js tickWatch, verbatim (harness-side measurement, like the JS).
fn tick_watch(w: &Battle, watches: &mut [courses::Watch], t: f64) {
    for wch in watches.iter_mut() {
        let f = &w.formations[wch.formation];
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
            let m = &w.members[mi];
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

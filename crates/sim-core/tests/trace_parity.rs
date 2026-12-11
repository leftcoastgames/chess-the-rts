// the big json! mirror in common/ needs the headroom
#![recursion_limit = "2048"]

//! trace_parity.rs — the plan-01c payoff gate.
//! Runs GAP-WIDE from scratch for 1500 ticks and compares a per-tick FNV-1a
//! hash of every member's (x, y, vx, vy) and every anchor against the live
//! JS engine's trace (tests/reference/trace/, via run_course.mjs --trace).
//! The JS engine ran at full liveness on this course (probed: updateMorale,
//! traffic and passages are byte-for-byte no-ops on GAP-WIDE), so any hash
//! divergence is a real behavioural difference in the port.  Snapshots
//! (positions + dev + stuck) are compared every 90 ticks and at the end.

mod common;

use common::state_hash;
use sim_core::battle::{Battle, ScenarioSpec};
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
    // plan 01g: the multi-cohort courses — traffic (lanes, yield, follow,
    // queues) live from tick 1 on these.  The movement-era contract: the JS
    // trace neutralizes updateMorale exactly as our plan-03 stub does (the
    // standing blocks go "wavering" under live morale — probed; morale flow
    // is plan 03).  The h2 full-state hash gates every tick of these too.
    ("OPEN-RANKS", 1, None),
    ("OPEN-RANKS", 2, None),
    ("OVERTAKE", 1, None),
    ("OVERTAKE", 2, None),
    ("FRIEND-LINE", 1, None),
    ("FRIEND-LINE", 2, None),
    ("CONVOY", 1, None),
    ("CONVOY", 2, None),
    ("CROSS", 1, None),
    ("CROSS", 2, None),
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

type TraceData = (
    Vec<(usize, String)>,
    Vec<(usize, String)>,
    Vec<(usize, serde_json::Value)>,
);

fn parse_trace(course: &str, level: usize) -> TraceData {
    let trace_path = format!(
        "{}/tests/reference/trace/{course}-L{level}-{TICKS}.jsonl",
        env!("CARGO_MANIFEST_DIR")
    );
    let raw = std::fs::read_to_string(&trace_path).unwrap();
    let mut expect_hash: Vec<(usize, String)> = Vec::new();
    let mut expect_h2: Vec<(usize, String)> = Vec::new();
    let mut snaps: Vec<(usize, serde_json::Value)> = Vec::new();
    for line in raw.lines() {
        let j: serde_json::Value = serde_json::from_str(line).unwrap();
        if j.get("h").is_some() {
            let t = j["t"].as_f64().unwrap();
            expect_hash.push((
                (t * 30.0 + 0.5).floor() as usize,
                j["h"].as_str().unwrap().to_string(),
            ));
            expect_h2.push((
                (t * 30.0 + 0.5).floor() as usize,
                j["h2"].as_str().unwrap().to_string(),
            ));
        } else if j.get("m").is_some() {
            let t = j["t"].as_f64().unwrap();
            snaps.push(((t * 30.0 + 0.5).floor() as usize, j));
        }
    }
    (expect_hash, expect_h2, snaps)
}
// __HASHTEST__
#[test]
fn trace_hashes_match_reference() {
    for (course, level, boundary) in COURSES {
        let (expect_hash, expect_h2, snaps) = parse_trace(course, *level);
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
            let got_h2 = state_hash(&w);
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
            let (_, h2hex) = &expect_h2[i - 1];
            if got_h2 != *h2hex {
                panic!(
                    "{course} L{level}: FULL-STATE hash (h2) diverged at tick {i} (t={:.4}) — got {got_h2}, want {h2hex}; grab a K{} replay to name the field",
                    i as f64 / 30.0,
                    i - 1
                );
            }
            if let Some(&&(sti, ref sj)) = snap_iter.peek()
                && sti == i
            {
                for (k, mj) in sj["m"].as_array().unwrap().iter().enumerate() {
                    let m = w.mem(k);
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

// __FIELD__
/// FIELD — the game itself (scenario battles, standing muster).  No scripted
/// orders exist (the original 132-check harness died with the remote), so the
/// honest FIELD gate is byte-determinism of the standing battle — every tick's
/// position and full-state hash must match the JS scenario run — plus the
/// cohesion/stuck watches.  Opt-in: the L3 dump walks 7.5k men × 600 ticks of
/// full-state hashing.  Arrival bars do not apply: nobody has ordered the
/// blocks anywhere.
#[test]
fn field_trace_matches_reference() {
    if std::env::var("RUN_FIELD").as_deref() != Ok("1") {
        eprintln!(
            "FIELD smoke skipped (set RUN_FIELD=1): standing-muster determinism + watches; no scripted orders exist to meet arrival bars"
        );
        return;
    }
    for (level, ticks) in [(1usize, 1500usize), (2, 1500), (3, 600)] {
        let path = format!(
            "{}/tests/reference/trace/FIELD-L{level}-{ticks}.jsonl",
            env!("CARGO_MANIFEST_DIR")
        );
        let file = std::fs::read_to_string(&path).unwrap();
        let scen = &sim_data::tables::SCENARIOS[level - 1];
        let mut b = Battle::new(&ScenarioSpec {
            seed: scen.seed,
            map: Some((scen.map_cols, scen.map_rows)),
            men: Some(scen.men),
            red: None,
            blue: None,
        });
        let mut coh_min = vec![100.0f64; b.core().formations.len()];
        let mut stuck_max = vec![0.0f64; b.core().formations.len()];
        let mut expect: Vec<(usize, String, String)> = Vec::new();
        let mut report: Option<serde_json::Value> = None;
        for line in file.lines() {
            let j: serde_json::Value = serde_json::from_str(line).unwrap();
            if j.get("h").is_none() {
                if j.get("report").is_some() {
                    report = Some(j["report"].clone());
                }
                continue; // the kind header or the report line
            }
            let tick = (j["t"].as_f64().unwrap() * 30.0).round() as usize;
            expect.push((
                tick,
                j["h"].as_str().unwrap().to_string(),
                j["h2"].as_str().unwrap().to_string(),
            ));
        }
        assert_eq!(expect.len(), ticks, "FIELD L{level}: trace tick count");
        let dt = 1.0 / 30.0;
        let start = std::time::Instant::now();
        for (i, (tick, want_h, want_h2)) in expect.iter().enumerate() {
            b.update(dt);
            assert_eq!(b.core().tick as usize, *tick, "FIELD L{level}: tick index");
            assert_eq!(
                fnv_state(&b),
                *want_h,
                "FIELD L{level}: position hash at tick {}",
                i + 1
            );
            assert_eq!(
                state_hash(&b),
                *want_h2,
                "FIELD L{level}: full-state hash at tick {}",
                i + 1
            );
            for (fi, _) in b.core().formations.iter().enumerate() {
                let f = b.form(fi);
                if f.cohesion < coh_min[fi] {
                    coh_min[fi] = f.cohesion;
                }
                for mi in &f.members {
                    let m = b.mem(*mi);
                    if m.stuck_t > stuck_max[fi] {
                        stuck_max[fi] = m.stuck_t;
                    }
                }
            }
        }
        let ms = start.elapsed().as_millis() as f64 / ticks as f64;
        eprintln!(
            "FIELD L{level}: {ticks} ticks byte-exact, {:.1} ms/tick",
            ms
        );
        if let Some(rep) = report {
            for wj in rep["watches"].as_array().unwrap() {
                let name = wj["name"].as_str().unwrap();
                let fi = (0..b.core().formations.len())
                    .find(|&k| b.form(k).name == name)
                    .unwrap_or_else(|| panic!("FIELD L{level}: watch {name} has no formation"));
                assert_eq!(
                    to_fixed(coh_min[fi], 1),
                    wj["cohMin"].as_f64().unwrap(),
                    "FIELD L{level} {name}: cohMin"
                );
                assert_eq!(
                    to_fixed(stuck_max[fi], 2),
                    wj["stuckMax"].as_f64().unwrap(),
                    "FIELD L{level} {name}: stuckMax"
                );
            }
        }
    }
}

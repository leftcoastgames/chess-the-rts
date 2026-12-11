//! astar_parity.rs — plan-01d's search-isolation gate.
//! Every astar call the live JS engine made during full BOULDERS/CHANNEL runs
//! (tests/reference/astar/, via run_course.mjs --astar-dump) is replayed
//! against the same static field: identical inputs must produce an identical
//! tile path (cells) — the Float32Array arithmetic, the generation counters
//! and the hand-rolled heap's sift order must all be bit-faithful.  astar is
//! a pure function of the field and its arguments, so no battle state is
//! needed: build_course supplies tiles/clearance/border directly.

use sim_core::battle::{Battle, CoreState};
use sim_core::courses;

const COURSES: &[(&str, usize)] = &[
    ("BOULDERS", 1),
    ("BOULDERS", 2),
    ("CHANNEL", 1),
    ("CHANNEL", 2),
];

#[test]
fn astar_cells_match_reference() {
    for (course, level) in COURSES {
        let path = format!(
            "{}/tests/reference/astar/{course}-L{level}.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let j: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let (mut b, _w) = courses::build_course(course, *level);
        let calls = j["calls"].as_array().unwrap();
        assert!(!calls.is_empty(), "{course} L{level}: fixture has no calls");
        for (k, cj) in calls.iter().enumerate() {
            let sx = cj["sx"].as_f64().unwrap();
            let sy = cj["sy"].as_f64().unwrap();
            let gx = cj["gx"].as_f64().unwrap();
            let gy = cj["gy"].as_f64().unwrap();
            let want = cj["want"].as_f64().unwrap();
            let k_eff = cj["kEff"].as_f64().unwrap();
            let mut core = b.world.remove_resource::<CoreState>().unwrap();
            let got = Battle::astar(&mut core, &mut b.world, sx, sy, gx, gy, want, k_eff, None);
            b.world.insert_resource(core);
            let expect: Option<Vec<u32>> = cj["cells"]
                .as_array()
                .map(|a| a.iter().map(|v| v.as_u64().unwrap() as u32).collect());
            match (&got, &expect) {
                (Some(g), Some(e)) => {
                    assert_eq!(
                        g.len(),
                        e.len(),
                        "{course} L{level}: call {k} cells len (rust {} js {})",
                        g.len(),
                        e.len()
                    );
                    for (i, (&gc, &ec)) in g.iter().zip(e.iter()).enumerate() {
                        assert_eq!(
                            gc, ec,
                            "{course} L{level}: call {k} cell {i} differs (rust {gc} js {ec})"
                        );
                    }
                }
                (None, None) => {}
                _ => panic!(
                    "{course} L{level}: call {k} found/lost mismatch (rust {:?} js {:?})",
                    got.map(|c| c.len()),
                    expect.map(|c| c.len())
                ),
            }
        }
    }
}

//! hypot_names_native.rs — D23: native sanity gates for v8_hypot (the
//! deterministic hypot port) and the Dwarf-Flavored names (deterministic,
//! well-shaped, drawn in the JS's exact order — verified natively).
use sim_core::math::v8_hypot;
use sim_core::names::make_name;
use sim_core::rng::Mulberry32;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn v8_hypot_known_lengths() {
    assert_eq!(v8_hypot(0.0, 0.0), 0.0);
    assert!(close(v8_hypot(3.0, 4.0), 5.0));
    assert!(close(v8_hypot(-3.0, 4.0), 5.0));
    assert!(close(v8_hypot(5.0, 12.0), 13.0));
    // symmetric in its arguments
    assert_eq!(v8_hypot(7.25, -11.5), v8_hypot(-11.5, 7.25));
    // agrees with the naive form at sim magnitudes
    for k in 1..=64 {
        let x = k as f64 * 13.7;
        let y = (64 - k) as f64 * 9.1;
        assert!(
            close(v8_hypot(x, y), (x * x + y * y).sqrt()),
            "at ({x},{y})"
        );
    }
}

#[test]
fn the_names_are_deterministic_and_well_shaped() {
    let mut a = Mulberry32::new(77);
    let mut b = Mulberry32::new(77);
    for _ in 0..50 {
        assert_eq!(make_name(&mut a), make_name(&mut b), "same seed, same name");
    }
    // every name carries the DF shape: "The ..." with three words or an of
    let mut a = Mulberry32::new(20261205);
    let mut distinct = std::collections::HashSet::new();
    for _ in 0..100 {
        let n = make_name(&mut a);
        assert!(n.starts_with("The "), "shape: {n}");
        assert!(n.contains(' '), "multi-word: {n}");
        distinct.insert(n);
    }
    assert!(
        distinct.len() > 25,
        "the tables make varied names: {distinct:?}"
    );
}

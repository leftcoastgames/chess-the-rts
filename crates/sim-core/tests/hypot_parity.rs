//! hypot_parity.rs — plan-01d: the V8/llvm-libc hypot port must reproduce
//! Node's Math.hypot bit-for-bit on engine-range inputs (the JS engine uses
//! its vendored llvm-libc algorithm, not naive sqrt).

use sim_core::math::v8_hypot;

#[test]
fn v8_hypot_matches_node() {
    let raw = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/reference/hypot_cases.json"
    ))
    .unwrap();
    let cases: Vec<Vec<f64>> = serde_json::from_str(&raw).unwrap();
    assert!(cases.len() >= 400);
    let mut mismatches = 0;
    for (k, c) in cases.iter().enumerate() {
        let (x, y, expect) = (c[0], c[1], c[2]);
        let got = v8_hypot(x, y);
        if got.to_bits() != expect.to_bits() {
            mismatches += 1;
            if mismatches <= 5 {
                println!(
                    "case {k}: hypot({x}, {y}) rust {got} (bits {:x}) vs node {expect} (bits {:x})",
                    got.to_bits(),
                    expect.to_bits()
                );
            }
        }
    }
    assert_eq!(
        mismatches,
        0,
        "v8_hypot mismatched {mismatches} of {} inputs",
        cases.len()
    );
}

//! trig_native.rs — D23: v8_trig keeps native sanity gates (the JS vector
//! batteries retired): exact at the cardinals, odd/even symmetry, and
//! monotonicity where the function is monotone.
use sim_core::v8_trig;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn sin_cos_at_the_cardinals_and_symmetry() {
    assert_eq!(v8_trig::sin(0.0), 0.0);
    assert_eq!(v8_trig::cos(0.0), 1.0);
    assert!(close(v8_trig::sin(std::f64::consts::FRAC_PI_2), 1.0));
    assert!(close(v8_trig::sin(std::f64::consts::PI), 0.0));
    assert!(close(v8_trig::sin(-std::f64::consts::FRAC_PI_2), -1.0));
    assert!(close(v8_trig::cos(std::f64::consts::PI), -1.0));
    assert!(close(v8_trig::cos(std::f64::consts::TAU), 1.0));
    // sin is odd, cos is even — exactly
    for k in 1..=64 {
        let x = k as f64 * 0.173;
        assert_eq!(v8_trig::sin(-x), -v8_trig::sin(x), "sin oddness at {x}");
        assert_eq!(v8_trig::cos(-x), v8_trig::cos(x), "cos evenness at {x}");
    }
    // the identity holds tightly away from the cardinals
    for k in 1..=64 {
        let x = k as f64 * 0.091;
        assert!(
            close(
                v8_trig::sin(x) * v8_trig::sin(x) + v8_trig::cos(x) * v8_trig::cos(x),
                1.0
            ),
            "sin²+cos² at {x}"
        );
    }
}

#[test]
fn atan2_at_the_cardinals_and_monotone() {
    assert!(close(v8_trig::atan2(0.0, 1.0), 0.0));
    assert!(close(v8_trig::atan2(1.0, 0.0), std::f64::consts::FRAC_PI_2));
    assert!(close(v8_trig::atan2(0.0, -1.0), std::f64::consts::PI));
    assert!(close(
        v8_trig::atan2(-1.0, 0.0),
        -std::f64::consts::FRAC_PI_2
    ));
    assert!(close(v8_trig::atan2(1.0, 1.0), std::f64::consts::FRAC_PI_4));
    // atan2(y, 1) is monotone increasing in y on the right half-plane
    let mut prev = v8_trig::atan2(-4.0, 1.0);
    for k in 1..=200 {
        let y = -4.0 + 8.0 * k as f64 / 200.0;
        let v = v8_trig::atan2(y, 1.0);
        assert!(v >= prev, "atan2 not monotone at y={y}");
        prev = v;
    }
}

"""D26: move formation_orders.rs's asserts onto the baseline semantics."""
p = 'crates/sim-core/tests/formation_orders.rs'
s = open(p).read()

def rep(old, new, why):
    global s
    assert old in s, 'missing: ' + why
    s = s.replace(old, new, 1)

# 1. the wheel assert is gone — the facing is the order's
rep('''    assert!(
        f.dest_facing.is_none(),
        "the drawn facing was wheeled onto and released"
    );
    let diff = norm_a(f.facing - facing).abs();''',
    '''    // D26: the facing IS the drawn facing from the moment of the order
    let diff = norm_a(f.facing - facing).abs();''',
    'wheel assert')

# 2. the parked-friend test: no wait-point politics — the order simply has
# not completed; the worst man is still short of his true slot
rep('''        assert!(
            f._goal_wait_pt.is_some(),
            "the block waits at the wait point beside the parked friend"
        );
        let off = ((f.anchor_x - 1900.0).powi(2) + (f.anchor_y - 800.0).powi(2)).sqrt();
        assert!(
            off > 30.0,
            "the friend physically holds the goal: {} px",
            off
        );
        assert!(
            !f.moving,
            "the block stands at the wait point (moving flag clear)"
        );
        let wp = f._goal_wait_pt.expect("the wait point");
        let woff = ((f.anchor_x - wp.0).powi(2) + (f.anchor_y - wp.1).powi(2)).sqrt();
        assert!(
            woff <= 80.0,
            "the block stands at its wait point: {} px",
            woff
        );''',
    '''        // D26: no wait-point politics — the order simply has not completed:
        // at least one man is still short of his true slot
        let ds = f.dest_slots.as_ref().expect("the frozen slots");
        let worst = f
            .members
            .iter()
            .filter_map(|&mi| {
                let m = waiting.mem(mi);
                let si = m.slot;
                if si < 0 || (si as usize) >= ds.len() {
                    return None;
                }
                let (tx, ty) = ds[si as usize];
                Some(((tx - m.x).powi(2) + (ty - m.y).powi(2)).sqrt())
            })
            .fold(0.0f64, f64::max);
        assert!(
            worst > 8.0,
            "the parked friend physically holds the ground: worst man {} px short",
            worst
        );''',
    'parked friend')

# 3. the preview parity test's wheel assert
rep('''        assert!(
            f.dest_facing.is_none(),
            "{course}: the drawn facing wheeled onto"
        );
        assert_eq!(pv.files, f.files, "{course}: the frontage");''',
    '''        assert_eq!(pv.files, f.files, "{course}: the frontage");''',
    'preview wheel assert')

# 4. the place witness test's dest-facing assert
rep('''    assert!(
        f.dest.is_none() && f.dest_facing.is_none(),
        "the placed cohort arrived and wheeled"
    );''',
    '''    assert!(f.dest.is_none(), "the placed cohort arrived");''',
    'place wheel assert')

# 5. the spacing-14 numbers: files 15 -> 14, the anchor's half-depth 19.5 -> 21
rep('// D22\'s rule: the drag reads left→right on screen (the camera looks from +y, so left→right is +x) and the facing points AWAY from the camera — the perpendicular pointing up-screen is −π/2.  files = round(200 px / 13 spacing) = 15, ranks = ceil(19/15) = 2, and the front-rank anchor shift (ranks 3) leaves the dest at (800, 519.5).\n        b.order_place(0, 800.0, 519.5, -std::f64::consts::FRAC_PI_2, 15);',
    '// D22\'s rule: the drag reads left→right on screen (the camera looks from +y, so left→right is +x) and the facing points AWAY from the camera — the perpendicular pointing up-screen is −π/2.  D26 spacing: files = round(200 px / 14) = 14, ranks = ceil(19/14) = 2, and the front-rank anchor shift (half-depth 21) leaves the dest at (800, 521).\n        b.order_place(0, 800.0, 521.0, -std::f64::consts::FRAC_PI_2, 14);',
    'place witness numbers')
rep('    let off = ((f.anchor_x - 800.0).powi(2) + (f.anchor_y - 519.5).powi(2)).sqrt();',
    '        let off = ((f.anchor_x - 800.0).powi(2) + (f.anchor_y - 521.0).powi(2)).sqrt();',
    'place witness off')
rep('    let diff = norm_a(f.facing - -std::f64::consts::FRAC_PI_2).abs();\n    assert!(\n        diff < 0.02,\n        "the body faces the drawn line: {} rad off",\n        diff\n    );\n    assert_eq!(f.files, 15, "the drawn frontage holds");',
    '    let diff = norm_a(f.facing - -std::f64::consts::FRAC_PI_2).abs();\n    assert!(\n        diff < 0.02,\n        "the body faces the drawn line: {} rad off",\n        diff\n    );\n    assert_eq!(f.files, 14, "the drawn frontage holds");',
    'place witness files')

# 6. the two-cohort spread: same numbers
rep('''        // the drag (600,500)->(1000,500): shares of 200 px, files 15 each; the light cohort (west) takes the left share, the heavy the right
        b.order_place(1, 700.0, 519.5, -std::f64::consts::FRAC_PI_2, 15);
        b.order_place(0, 900.0, 519.5, -std::f64::consts::FRAC_PI_2, 15);''',
    '''        // the drag (600,500)->(1000,500): shares of 200 px, files 14 each; the light cohort (west) takes the left share, the heavy the right
        b.order_place(1, 700.0, 521.0, -std::f64::consts::FRAC_PI_2, 14);
        b.order_place(0, 900.0, 521.0, -std::f64::consts::FRAC_PI_2, 14);''',
    'spread numbers')
rep('        let off = ((f.anchor_x - want_x).powi(2) + (f.anchor_y - 519.5).powi(2)).sqrt();',
    '        let off = ((f.anchor_x - want_x).powi(2) + (f.anchor_y - 521.0).powi(2)).sqrt();',
    'spread off')

open(p, 'w').write(s)
print('formation_orders asserts moved')

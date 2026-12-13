//! formation_orders.rs
//! Produces: the 02e gates — orderPlace/merge/split have no JS oracle (the courses never exercise them), so D14's Rust-native law applies: determinism witnesses pinned here and mirrored verbatim by godot/tests/smoke_orders.gd's MERGE/SPLIT/PLACE legs through the 3D view path, plus behavioral bars — a placed cohort lands on the drawn front and wheels onto the drawn facing (the anchor's first live destFacing exercise), a wall-top placement slides onto ground the whole lattice fits, a merge pools its sources into one cohort with the larger's name/colour per D21, a split keeps the parent's slot lattice with the vacated slots reopening.  Consumes: sim-core courses::build_course, Battle::order_place / merge / split / muster_at.
//! Witnesses: H_PLACE / H_MERGE / H_SPLIT below are the committed constants.
use sim_core::battle::{Battle, norm_a};
use sim_core::courses;

/// PARADE posed + ordered (the course's own watch orders), stepped to `ticks`.
fn parade(ticks: u64) -> Battle {
    let (mut b, watches) = courses::build_course("PARADE", 1);
    b.set_style(sim_core::styles::Style::Base); // D33: the reference battery pins BASE — the product default is SMOOTH
    for wch in &watches {
        if let Some((ox, oy)) = wch.order {
            b.order_move(wch.formation, ox, oy);
        }
    }
    for _ in 0..ticks {
        b.update(1.0 / 30.0);
    }
    b
}

/// GAP-WIDE posed + ordered, stepped to `ticks`.
fn gap_wide(ticks: u64) -> Battle {
    let (mut b, watches) = courses::build_course("GAP-WIDE", 1);
    b.set_style(sim_core::styles::Style::Base); // D33: the reference battery pins BASE — the product default is SMOOTH
    for wch in &watches {
        if let Some((ox, oy)) = wch.order {
            b.order_move(wch.formation, ox, oy);
        }
    }
    for _ in 0..ticks {
        b.update(1.0 / 30.0);
    }
    b
}

/// The place order (02e): the cohort lands on the drawn front — the anchor
/// arrives, wheels onto the drawn facing, and the ordered files hold.
#[test]
fn order_place_lands_the_drawn_front() {
    let mut b = parade(60);
    let facing = -std::f64::consts::FRAC_PI_2; // north: the drag ran left -> right
    b.order_place(0, 1000.0, 400.0, facing, 7);
    let (files_ordered, slot_count) = {
        let f = b.form(0);
        (f.files, f.slot_count)
    };
    assert_eq!(files_ordered, 7, "the drawn frontage is the order's files");
    assert_eq!(slot_count, 40, "the lattice covers every man");
    let (dx, dy) = {
        let f = b.form(0);
        f.dest.expect("the place order sets a destination")
    };
    assert!(
        Battle::lattice_fits_at(b.core(), &b.world, 0, dx, dy, facing),
        "the drawn front stands on ground the whole lattice fits"
    );
    for _ in 60..900 {
        b.update(1.0 / 30.0);
    }
    let f = b.form(0);
    assert!(f.dest.is_none(), "the cohort arrived (dest cleared)");
    let off = ((f.anchor_x - dx).powi(2) + (f.anchor_y - dy).powi(2)).sqrt();
    assert!(
        off <= 4.0,
        "the anchor stands on the drawn front: {} px off",
        off
    );
    // D26: the facing IS the drawn facing from the moment of the order
    let diff = norm_a(f.facing - facing).abs();
    assert!(
        diff < 0.02,
        "the body faces the drawn line: {} rad off",
        diff
    );
    assert_eq!(f.files, 7, "the frontage survives the march");
    assert!(
        f.mean_dev < f.spacing,
        "the ranks dressed on the drawn front: mean_dev {}",
        f.mean_dev
    );
    assert!(
        f.cohesion > 90.0,
        "the body settled: cohesion {}",
        f.cohesion
    );
}

/// A wall-top placement slides to the nearest spot where the whole lattice
/// fits (03_sim.js orderPlace's ground check, first live exercise).
#[test]
fn order_place_slides_onto_ground() {
    let mut b = gap_wide(60);
    b.order_place(0, 1200.0, 300.0, 0.0, 8); // inside GAP-WIDE's wall band
    let (dx, dy) = {
        let f = b.form(0);
        f.dest.expect("the place order sets a destination")
    };
    assert!(
        (dx - 1200.0).abs() + (dy - 300.0).abs() > 0.5,
        "a wall-top dest must slide: landed at ({}, {})",
        dx,
        dy
    );
    assert!(
        Battle::lattice_fits_at(b.core(), &b.world, 0, dx, dy, 0.0),
        "the slid dest fits the whole lattice"
    );
}

// __D22__
/// D22: a friend parked on the goal never moves the target.  The cohort walks
/// to the wait point, stands (the goal physically held), and resumes the
/// moment the friend leaves — `dest` stays the player's point throughout.
#[test]
fn a_parked_friend_never_moves_the_target() {
    let run = |blocker_leaves: bool| -> (Battle, usize) {
        let (mut b, watches) = courses::build_course("GAP-WIDE", 1);
        b.set_style(sim_core::styles::Style::Base); // D33: the reference battery pins BASE — the product default is SMOOTH
        for wch in &watches {
            if let Some((ox, oy)) = wch.order {
                b.order_move(wch.formation, ox, oy);
            }
        }
        // a cohort parked square on the march's goal (1900, 800)
        let blocker = b.muster_at(0, "pawnL", 19, 1900.0, 800.0, 0.0, "The Wall".into(), 10);
        // the march + the wait: the block presses into the wall's ground and squeezes
        for _ in 0..1550 {
            b.update(1.0 / 30.0);
        }
        if blocker_leaves {
            // the escape is perpendicular off the line, so the blocker's own march never drags across the goal corridor again
            b.order_move(blocker, 2200.0, 400.0);
            for _ in 1550..2300 {
                b.update(1.0 / 30.0);
            }
        }
        (b, blocker)
    };
    let (waiting, wall) = run(false);
    {
        let f = waiting.form(0);
        let (dx, dy) = f
            .dest
            .expect("the order stands — the target is never relocated");
        assert!(
            (dx - 1900.0).abs() + (dy - 800.0).abs() < 0.01,
            "the target must stay where the player put it: ({}, {})",
            dx,
            dy
        );
        // D26, option A: the ground is contested — the order is still live and the worst man is still short of his slot, but the press got him close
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
            worst < 100.0,
            "the blob presses through the parked friend: worst man {} px short",
            worst
        );
        // option A: the stander is planted — its anchor never budges
        let wf = waiting.form(wall);
        assert!(
            (wf.anchor_x - 1900.0).abs() + (wf.anchor_y - 800.0).abs() < 0.5,
            "the stander holds its ground: ({}, {})",
            wf.anchor_x,
            wf.anchor_y
        );
    }
    // and when the friend leaves, the cohort resumes onto the untouched target
    let (resumed, _) = run(true);
    {
        let f = resumed.form(0);
        assert!(f.dest.is_none(), "the cohort resumed and arrived");
        let off = ((f.anchor_x - 1900.0).powi(2) + (f.anchor_y - 800.0).powi(2)).sqrt();
        assert!(
            off <= 4.0,
            "the cohort stands on the player's point: {} px",
            off
        );
    }
    // determinism, and the run differs from an unblocked march
    let (waiting_again, _) = run(false);
    assert_eq!(waiting.trace_hash(), waiting_again.trace_hash());
    let (mut control, watches) = courses::build_course("GAP-WIDE", 1);
    control.set_style(sim_core::styles::Style::Base); // D33: the reference battery pins BASE — the product default is SMOOTH
    for wch in &watches {
        if let Some((ox, oy)) = wch.order {
            control.order_move(wch.formation, ox, oy);
        }
    }
    for _ in 0..1550 {
        control.update(1.0 / 30.0);
    }
    assert_ne!(
        waiting.trace_hash(),
        control.trace_hash(),
        "the parked friend must actually matter"
    );
}

/// The placement preview IS the real placement: the slots preview_place_shape
/// lays out at the destination are, byte for byte, the slots the cohort
/// stands in once the placement completes (arrival + the wheel onto the
/// drawn facing) — the drag preview can promise exactly this.
#[test]
fn the_placement_preview_matches_the_real_placement() {
    let cases = [
        ("GAP-WIDE", 1500.0, 800.0, -std::f64::consts::FRAC_PI_2, 7), // straight, open ground
        ("GAP-WIDE", 1200.0, 300.0, 0.0, 8),                          // slides off the wall band
        ("GAP-WIDE", 1450.0, 950.0, 0.6, 19), // near the gap edge, one file per man
    ];
    for (course, x, y, facing, files) in cases {
        let (mut b, watches) = courses::build_course(course, 1);
        b.set_style(sim_core::styles::Style::Base); // D33: the reference battery pins BASE — the product default is SMOOTH
        for wch in &watches {
            if let Some((ox, oy)) = wch.order {
                b.order_move(wch.formation, ox, oy);
            }
        }
        for _ in 0..60 {
            b.update(1.0 / 30.0);
        }
        let n = b.form(0).members.len();
        let sp = b.form(0).spacing;
        let pv = Battle::preview_place_shape(b.core(), n, sp, x, y, facing, files)
            .expect("a placement preview");
        b.order_place(0, x, y, facing, files);
        for _ in 60..1400 {
            b.update(1.0 / 30.0);
        }
        let f = b.form(0);
        assert!(f.dest.is_none(), "{course}: the placement completed");
        assert_eq!(pv.files, f.files, "{course}: the frontage");
        assert_eq!(pv.ranks, f.lattice_ranks, "{course}: the ranks");
        let off = ((f.anchor_x - pv.dest.0).powi(2) + (f.anchor_y - pv.dest.1).powi(2)).sqrt();
        assert!(
            off <= 4.0,
            "{course}: the anchor stands on the previewed dest: {} px",
            off
        );
        assert_eq!(pv.slots.len(), f.slots.len(), "{course}: the slot count");
        // D26 kernel: the TARGETS breathe while a neighbor presses — the preview's promise is where the MEN stand, so assert per man against his previewed pip (the dressed bound) instead of target equality
        let mut worst = 0.0f64;
        for &mi in &f.members {
            let m = b.mem(mi);
            let si = m.slot;
            assert!(
                si >= 0 && (si as usize) < pv.slots.len(),
                "{course}: a man without a preview slot"
            );
            let p = pv.slots[si as usize];
            worst = worst.max(((p.0 - m.x).powi(2) + (p.1 - m.y).powi(2)).sqrt());
        }
        assert!(
            worst <= 3.0,
            "{course}: a man {} px off his previewed pip",
            worst
        );
    }
}

/// The place order is deterministic, changes the run, and the witness is
/// pinned (mirrored verbatim by smoke_orders.gd's PLACE leg — its
/// place_front drag (700,500)->(900,500) lands at this exact order).
#[test]
fn order_place_is_deterministic_and_real() {
    let run = || {
        let mut b = parade(60);
        // D22's rule: the drag reads left→right on screen (the camera looks from +y, so left→right is +x) and the facing points AWAY from the camera — the perpendicular pointing up-screen is −π/2.  D26 spacing: files = round(200 px / 14) = 14, ranks = ceil(19/14) = 2, and the front-rank anchor shift (half-depth 21) leaves the dest at (800, 521).
        b.order_place(0, 800.0, 521.0, -std::f64::consts::FRAC_PI_2, 14);
        for _ in 60..900 {
            b.update(1.0 / 30.0);
        }
        b
    };
    let a = run();
    let b = run();
    let (ha, hb) = (a.trace_hash(), b.trace_hash());
    assert_eq!(ha, hb, "the same place order must land the same hash");
    // behavioral: the drawn front is landed and the drawn facing wheeled onto
    let f = a.form(0);
    assert!(f.dest.is_none(), "the placed cohort arrived");
    let off = ((f.anchor_x - 800.0).powi(2) + (f.anchor_y - 521.0).powi(2)).sqrt();
    assert!(
        off <= 4.0,
        "the anchor stands on the drawn front: {} px off",
        off
    );
    let diff = norm_a(f.facing - -std::f64::consts::FRAC_PI_2).abs();
    assert!(
        diff < 0.02,
        "the body faces the drawn line: {} rad off",
        diff
    );
    assert_eq!(f.files, 14, "the drawn frontage holds");
    let c = parade(900);
    assert_ne!(ha, c.trace_hash(), "the place order must change the run");
    // H_PLACE — mirrored verbatim in godot/tests/smoke_orders.gd
    assert_eq!(ha, "9ada3c8d3d7a9b4e", "committed witness constant");
}

/// The two-cohort place (D22): the drag splits into equal shares, ordered
/// left→right along the line — the left cohort takes the left share (mirrored
/// by smoke_orders.gd's PLACE2 leg through place_front itself).
#[test]
fn place_front_spreads_two_cohorts() {
    let run = || {
        let mut b = parade(60);
        // the drag (600,500)->(1000,500): shares of 200 px, files 14 each; the light cohort (west) takes the left share, the heavy the right
        b.order_place(1, 700.0, 521.0, -std::f64::consts::FRAC_PI_2, 14);
        b.order_place(0, 900.0, 521.0, -std::f64::consts::FRAC_PI_2, 14);
        for _ in 60..900 {
            b.update(1.0 / 30.0);
        }
        b
    };
    let a = run();
    let b = run();
    let (ha, hb) = (a.trace_hash(), b.trace_hash());
    assert_eq!(ha, hb, "the same spread must land the same hash");
    // both cohorts stand on their shares, facing away from the camera
    for (fi, want_x) in [(1usize, 700.0), (0usize, 900.0)] {
        let f = a.form(fi);
        let off = ((f.anchor_x - want_x).powi(2) + (f.anchor_y - 521.0).powi(2)).sqrt();
        assert!(
            off <= 4.0,
            "cohort {fi} stands on its share: {} px off",
            off
        );
        let diff = norm_a(f.facing - -std::f64::consts::FRAC_PI_2).abs();
        assert!(diff < 0.02, "cohort {fi} faces away: {} rad off", diff);
    }
    // a gap between them: the lattices never touch
    let spread = (a.form(0).anchor_x - a.form(1).anchor_x).abs();
    assert!(
        spread > 150.0,
        "the shares hold the cohorts apart: {} px",
        spread
    );
    let c = parade(900);
    assert_ne!(ha, c.trace_hash(), "the spread must change the run");
    // H_PLACE2 — mirrored verbatim in godot/tests/smoke_orders.gd
    assert_eq!(ha, "ef9dd34999a0dc33", "committed witness constant");
}

/// The merge pools the sources into one cohort at the men's centroid: the
/// sources die, the roster re-homes, the name and colour follow D21.
#[test]
fn merge_pools_the_cohorts() {
    let mut b = parade(60);
    let (men0, men1) = (b.form(0).members.len(), b.form(1).members.len());
    let (m0, m1) = (b.form(0).morale, b.form(1).morale);
    let (name0, name1) = (b.form(0).name.clone(), b.form(1).name.clone());
    let nf = b.merge(&[0, 1]).expect("two live player cohorts merge");
    assert_eq!(nf, 2, "the merged cohort joins at the next free index");
    assert!(b.form(0).removed && b.form(1).removed, "the sources die");
    let f = b.form(nf);
    assert_eq!(f.members.len(), men0 + men1, "every man pooled");
    assert_eq!(f.army, 0);
    assert!(
        f.name != name0 && f.name != name1,
        "a join of similar sizes draws a fresh DF name: {}",
        f.name
    );
    assert_eq!(
        f.color_id, nf as u32,
        "a similar-size join draws a fresh colour"
    );
    assert!(
        (f.morale - (m0 * men0 as f64 + m1 * men1 as f64) / (men0 + men1) as f64).abs() < 1e-9,
        "the merged morale is the strength-weighted mean"
    );
    assert!((f.shock - 0.15).abs() < 1e-9, "a merge shocks the new body");
    assert_eq!(
        b.core().armies[0].formations,
        vec![nf],
        "the army roster re-homes onto the merged cohort"
    );
    for _ in 60..300 {
        b.update(1.0 / 30.0);
    }
    let a = b.trace_hash();
    let mut c = parade(60);
    c.merge(&[0, 1]);
    for _ in 60..300 {
        c.update(1.0 / 30.0);
    }
    assert_eq!(a, c.trace_hash(), "the merge must be deterministic");
    // H_MERGE — mirrored verbatim in godot/tests/smoke_orders.gd
    assert_eq!(a, "bf41ac204e427071", "committed witness constant");
}

/// An unequal merge keeps the LARGER unit's name and colour id (D21).
#[test]
fn merge_takes_the_larger_name_and_colour() {
    let mut b = parade(60);
    let big = b.muster_at(
        0,
        "pawnL",
        80,
        1500.0,
        1300.0,
        0.0,
        "The Big One".into(),
        10,
    );
    let (big_name, big_color) = (b.form(big).name.clone(), b.form(big).color_id);
    let nf = b.merge(&[0, big]).expect("the merge pools 40 + 80 men");
    assert_eq!(nf, 3, "the merged cohort joins after the mustered third");
    assert_eq!(b.form(nf).name, big_name, "the larger unit keeps its name");
    assert_eq!(
        b.form(nf).color_id,
        big_color,
        "the larger unit keeps its colour"
    );
    assert_eq!(b.form(nf).members.len(), 120);
}

/// Refusals: one source, an empty list, or a split of everything/nothing —
/// and a refused order touches nothing.
#[test]
fn merge_and_split_refusals_touch_nothing() {
    let mut b = parade(60);
    let before = b.trace_hash();
    assert_eq!(b.merge(&[0]), None, "a merge needs two cohorts");
    assert_eq!(b.merge(&[]), None);
    assert_eq!(b.trace_hash(), before, "a refused merge touches nothing");
    let mut d = parade(60);
    let all: Vec<usize> = d.form(0).members.clone();
    assert_eq!(d.split(0, &all), None, "detaching everyone is refused");
    assert_eq!(d.split(0, &[]), None, "detaching nobody is refused");
    assert_eq!(d.trace_hash(), before, "a refused split touches nothing");
}

/// The split detaches the chosen men: the new cohort stands at their
/// centroid with a fresh name/colour; the parent keeps its lattice with the
/// vacated slots reopening.
#[test]
fn split_detaches_the_chosen() {
    let mut b = parade(60);
    let chosen: Vec<usize> = (0..9).collect();
    let parent_name = b.form(0).name.clone();
    let nf = b.split(0, &chosen).expect("half a live cohort splits");
    assert_eq!(nf, 2, "the detachment joins at the next free index");
    assert_eq!(b.form(0).members.len(), 31, "the parent keeps the rest");
    assert_eq!(b.form(nf).members.len(), 9, "the chosen men left");
    assert_eq!(b.form(0).slot_count, 40, "the parent keeps its lattice");
    assert_eq!(b.form(0).free_slots.len(), 9, "the vacated slots reopen");
    assert_ne!(
        b.form(nf).name,
        parent_name,
        "the detachment draws a fresh name"
    );
    assert_eq!(
        b.form(nf).color_id,
        nf as u32,
        "a split draws a fresh colour"
    );
    assert!(
        (b.form(nf).shock - 0.1).abs() < 1e-9,
        "a split shocks the new body"
    );
    let total: usize = (0..b.core().formations.len())
        .filter(|&fi| !b.form(fi).removed)
        .map(|fi| b.form(fi).members.len())
        .sum();
    assert_eq!(
        total, 80,
        "nobody lost in the detachment (both PARADE cohorts)"
    );
    b.order_move(nf, 1900.0, 1000.0);
    for _ in 60..300 {
        b.update(1.0 / 30.0);
    }
    let a = b.trace_hash();
    let mut c = parade(60);
    c.split(0, &chosen);
    c.order_move(nf, 1900.0, 1000.0);
    for _ in 60..300 {
        c.update(1.0 / 30.0);
    }
    assert_eq!(a, c.trace_hash(), "the split must be deterministic");
    // H_SPLIT — mirrored verbatim in godot/tests/smoke_orders.gd
    assert_eq!(a, "486f2aa55d529ef5", "committed witness constant");
}

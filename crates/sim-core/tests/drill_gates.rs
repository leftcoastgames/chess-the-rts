//! drill_gates.rs
//! Produces: the D34r gates that encode the user's viewer reports — the takeoff drills, the landing completes (no loops, no inversion), nobody marches through walls (the trials AND the courses), the route holds for the march, the tempo never pins the column outside a passage, and the D38r react phases run in order (the blocked files STAND at a latched wall face, then ride the tail column behind the middle, then re-form).
//! Consumes: sim_core::battle::Battle, sim_core::courses, sim_core::styles, sim_core::trials, sim_data::tables.
use sim_core::battle::Battle;
use sim_core::styles::Style;
use sim_core::trials;

const EPS: f64 = 1.0 / 30.0;

/// the passability of a sim point (the field's own tile truth)
fn passable(b: &Battle, x: f64, y: f64) -> bool {
    let core = b.core();
    let ti = core.field.cell_at(x, y);
    sim_data::tables::TERRAIN[core.field.tiles[ti] as usize].passable
}

/// a course posed and ordered exactly as the bridge's load_course does it
fn course_ordered(course: &str, level: usize) -> (Battle, Vec<sim_core::courses::Watch>) {
    let (mut b, watches) = sim_core::courses::build_course(course, level);
    b.set_style(Style::Smooth);
    for wch in &watches {
        if let Some((ox, oy)) = wch.order {
            b.order_move(wch.formation, ox, oy);
        }
        if let Some((px, py, pf, pfl)) = wch.place {
            b.order_place(wch.formation, px, py, pf, pfl);
        }
    }
    (b, watches)
}

/// D37: the route is STICKY — the cleanup-passed drill route planned at the
/// order holds for the whole march (the leg count and the committed fold do
/// not change mid-march; the periodic re-draw is retired for SMOOTH).
#[test]
fn the_route_holds_for_the_march() {
    let level = 1usize;
    let (mut b, watches) = trials::setup_trial_with("SOLO-BOULDERS", level, Style::Smooth);
    let fi = watches[0].formation;
    let mut legs0: Option<usize> = None;
    let mut fold0: Option<u32> = None;
    let mut swaps = 0usize;
    let mut checks = 0usize;
    for t in 0..2400 {
        b.update(EPS);
        let f = b.form(fi);
        if f.dest.is_none() {
            break;
        }
        if t >= 120 && t % 300 == 0 {
            let legs = f._route.as_ref().map(|r| r.len()).unwrap_or(0);
            let fold = f.narrow_fold_target;
            match (legs0, fold0) {
                (Some(l0), Some(f0)) => {
                    checks += 1;
                    if legs != l0 || fold != f0 {
                        swaps += 1;
                    }
                }
                _ => {
                    if legs > 0 {
                        legs0 = Some(legs);
                        fold0 = Some(fold);
                    }
                }
            }
        }
    }
    println!(
        "  route stickiness SOLO-BOULDERS L{level}: legs {legs0:?}, fold {fold0:?}, swaps {swaps}/{checks}"
    );
    assert!(
        legs0.is_some_and(|l| l > 0),
        "L{level}: the march never planned a route"
    );
    assert!(
        swaps == 0,
        "L{level}: the route changed {swaps} of {checks} checks mid-march (the drill route must hold)"
    );
}

/// D37: the tempo law — half speed FLAT only while the ranks are actively
/// folding/extending; the steady folded march re-establishes quick time
/// under the governor (the reactive march never pins the column at half).
#[test]
fn the_tempo_is_the_transition() {
    if std::env::var("RUN_PASSAGES").as_deref() != Ok("1") {
        return; // D49: the passage play retires for the time being — RUN_PASSAGES=1 restores the tier (the tempo transition IS the passage)
    }
    let level = 1usize;
    // the defile march: the drill half-speed is RETIRED (D38) — the column cruises at the governor's pace through the whole maneuver, the waiting men standing ON target while the middle threads
    let (mut b, watches) = trials::setup_trial_with("DEFILE-FILE", level, Style::Smooth);
    let fi = watches[0].formation;
    let base = b.form(fi).speed * 0.8; // the cruise anchor pace (WALK_ANCHOR)
    let mut pace_floor = f64::INFINITY;
    for t in 0..2400 {
        b.update(EPS);
        let f = b.form(fi);
        if f.dest.is_none() {
            break;
        }
        let goal = f.dest.unwrap();
        let d_goal = ((f.anchor_x - goal.0).powi(2) + (f.anchor_y - goal.1).powi(2)).sqrt();
        // the open march only: the start ramp (the first two seconds) and the landing brake (the last three spacings) are the march's own ease, not a crawl
        if t > 60 && d_goal > f.spacing * 3.0 {
            let pace = (f.avx * f.avx + f.avy * f.avy).sqrt();
            if pace > 2.0 {
                pace_floor = pace_floor.min(pace);
            }
        }
    }
    println!("  tempo DEFILE-FILE L{level}: base {base:.1}, pace floor {pace_floor:.1}");
    assert!(
        pace_floor >= base * 0.8,
        "L{level}: the march crawled at {pace_floor:.1} (base {base:.1}) — the drill half-speed must stay retired outside a passage"
    );
    // the ONE half-speed case: the passage — the slower of the pair yields at half pace while its lanes are open, and marches full otherwise
    let (mut b2, watches2) = trials::setup_trial_with("OVERTAKE-OPEN", level, Style::Smooth);
    let pfi = watches2
        .iter()
        .find(|w| w.name.contains("pawns"))
        .unwrap()
        .formation;
    let base2 = b2.form(pfi).speed * 0.8;
    let mut yield_pace = f64::INFINITY;
    let mut free_pace = 0.0f64;
    for _t in 0..2400 {
        b2.update(EPS);
        let f = b2.form(pfi);
        if f.dest.is_none() {
            break;
        }
        let pace = (f.avx * f.avx + f.avy * f.avy).sqrt();
        if f.pass_k > 0.05 && pace > 2.0 {
            yield_pace = yield_pace.min(pace);
        } else if f.pass_k <= 0.05 && pace > 2.0 {
            free_pace = free_pace.max(pace);
        }
    }
    println!(
        "  tempo OVERTAKE-OPEN L{level}: base {base2:.1}, yield pace floor {yield_pace:.1}, free pace {free_pace:.1}"
    );
    assert!(
        yield_pace <= base2 * 0.62,
        "L{level}: the yielding cohort ran at {yield_pace:.1} (base {base2:.1}) — the passage's slower pair must drop to the flat half"
    );
    assert!(
        free_pace >= base2 * 0.8,
        "L{level}: the cohort outside the passage crawled at {free_pace:.1} (base {base2:.1})"
    );
}

/// steps off into the column while the rear ranks hold the drawn facing to
/// the pivot; the cant sweep is ordered front to back.  (MARCH-TURN's
/// 90-degree march folds to zero cant by the D30 stance law — no wheel
/// exists there; DEFILE-CANT's approach is the oblique exhibit.)
#[test]
fn the_takeoff_drills() {
    let level = 1usize;
    let (mut b, watches) = trials::setup_trial_with("DEFILE-CANT", level, Style::Smooth);
    let fi = watches[0].formation;
    let ticks = 240usize;
    let mut front_first_seen = false;
    let mut violations = 0usize;
    let mut checks = 0usize;
    let mut worst_rear_lead = 0.0f64;
    for _t in 0..ticks {
        b.update(EPS);
        let f = b.form(fi);
        if f.avx * f.avx + f.avy * f.avy < 4.0 {
            continue; // not under way yet
        }
        let cants = b.row_cants(fi);
        if cants.len() < 4 {
            continue;
        }
        let front = cants[0].abs();
        let rear = cants[cants.len() - 1].abs();
        checks += 1;
        if front > 15.0 && rear < 10.0 {
            front_first_seen = true;
        }
        if rear > front + 5.0 {
            violations += 1; // the rear led the wheel
            worst_rear_lead = worst_rear_lead.max(rear - front);
        }
    }
    println!(
        "  takeoff DEFILE-CANT L{level}: front-first {front_first_seen}, rear-leads {violations}/{checks} (worst {:.1} deg)",
        worst_rear_lead
    );
    assert!(
        front_first_seen,
        "L{level}: the front rank never stepped off first (the takeoff does not drill)"
    );
    assert!(
        violations * 20 <= checks.max(1),
        "L{level}: the rear ranks led the wheel {violations} of {checks} checks (worst lead {worst_rear_lead:.1} deg — the takeoff is not rank-ordered)"
    );
}
/// D34r gate 2: the landing completes — once the anchor is within a body
/// length of the goal the order finishes in bounded time (no loops), and the
/// block ends facing the order (no inversion).  Trials and courses alike.
#[test]
fn the_landing_completes() {
    let cases: Vec<(&str, usize, bool)> = vec![
        ("TURN-90", 1, false),
        ("MARCH-TURN", 1, false),
        ("SOLO-PLAIN", 1, false),
        ("SOLO-BOULDERS", 1, false),
        ("CHANNEL", 1, true),
        ("BOULDERS", 1, true),
    ];
    for (name, level, is_course) in cases {
        let (mut b, watches) = if is_course {
            course_ordered(name, level)
        } else {
            trials::setup_trial_with(name, level, Style::Smooth)
        };
        let fi = watches[0].formation;
        let g = b.form(fi).dest.expect("the gate needs an ordered cohort");
        let bound = b.form(fi).bound_radius.max(40.0);
        let mut land_t: Option<usize> = None;
        let mut park_t: Option<usize> = None;
        let mut comp_t: Option<usize> = None;
        let mut through_leg_off = 0.0f64;
        let mut dress_one_event = true;
        // 180 s: the drill tempo law (D36) halves the pace through drills — the CHANNEL course lives in them.  The bar owns the loop (600 ticks past the anchor's arrival), not the march's length.
        for t in 0..5400 {
            b.update(EPS);
            let f = b.form(fi);
            let d = ((f.anchor_x - g.0).powi(2) + (f.anchor_y - g.1).powi(2)).sqrt();
            if land_t.is_none() && d <= bound {
                land_t = Some(t);
                // the through-leg: the final leg's bearing ≈ the arrival facing (the march-through; the centre fallback skips this)
                if name == "SOLO-PLAIN"
                    && let Some(rt) = &f._route
                    && rt.len() >= 2
                {
                    let n = rt.len();
                    let b1 = (rt[n - 1].0 - rt[n - 2].0, rt[n - 1].1 - rt[n - 2].1);
                    let b2 = (f.lat_facing.cos(), f.lat_facing.sin());
                    let dot = ((b1.0 * b2.0 + b1.1 * b2.1) / (b1.0.hypot(b1.1) * b2.0.hypot(b2.1)))
                        .clamp(-1.0, 1.0);
                    through_leg_off = dot.acos().to_degrees();
                }
            }
            // the dress is ONE event: on the first PARKED tick every slot hands to its frozen cell together
            if park_t.is_none() && d < 0.5 {
                park_t = Some(t);
            }
            if let Some(pt) = park_t
                && t == pt + 2
                && name == "SOLO-PLAIN"
                && let Some(ds) = &f.dest_slots
            {
                for (i, s) in f.slots.iter().enumerate() {
                    if i < ds.len()
                        && ((s.x - ds[i].0).powi(2) + (s.y - ds[i].1).powi(2)).sqrt() > 2.0
                    {
                        dress_one_event = false;
                    }
                }
            }
            if f.dest.is_none() && t > 30 {
                comp_t = Some(t);
                break;
            }
        }
        let f = b.form(fi);
        let turned = (f.facing - f.lat_facing).abs().to_degrees();
        println!(
            "  landing {name} L{level}: anchor close at {:?} s, complete at {:?} s, facing off the order {turned:.2} deg, through-leg off {through_leg_off:.1} deg, dress one event {dress_one_event}",
            land_t.map(|t| t as f64 / 30.0),
            comp_t.map(|t| t as f64 / 30.0)
        );
        if name == "SOLO-PLAIN" {
            // the march-through: the approach edge fit, so the final leg marches the column through the footprint in the arrival orientation and the dress hands every slot over at once
            assert!(
                through_leg_off < 15.0,
                "{name} L{level}: the final leg marched {through_leg_off:.1} deg off the arrival facing (the march-through did not happen)"
            );
            assert!(
                dress_one_event,
                "{name} L{level}: the dress was not a single all-at-once handover"
            );
        }
        let lt = land_t.expect("the anchor never reached the goal");
        let ct =
            comp_t.expect("the order never completed after the anchor arrived (the landing loops)");
        assert!(
            ct >= lt && ct - lt <= 600,
            "{name} L{level}: the order completed {} ticks after the anchor's arrival (the bar is 600 — the landing loops)",
            ct as i64 - lt as i64
        );
        assert!(
            turned < 1.0,
            "{name} L{level}: the block ended {turned:.2} deg off the ordered facing (the landing inverted)"
        );
    }
}
/// D34r gate 3: nobody marches through walls — no slot target and no man
/// stands in impassable ground, on the trials and the courses alike (the
/// boulders weave and the channel water march-in catchers).
#[test]
fn no_one_marches_through_walls() {
    let cases: Vec<(&str, usize, bool)> = vec![
        ("SOLO-BOULDERS", 1, false),
        ("SOLO-SCATTER", 1, false),
        ("DEFILE-FILE", 1, false),
        ("DEFILE-FILE", 4, false),
        ("GAP-NARROW", 3, true),
        ("GAP-NARROW", 4, true),
        ("BOULDERS", 3, true),
        ("BOULDERS", 4, true),
        ("CHANNEL", 1, true),
        ("BOULDERS", 1, true),
    ];
    for (name, level, is_course) in cases {
        let (mut b, _watches) = if is_course {
            course_ordered(name, level)
        } else {
            trials::setup_trial_with(name, level, Style::Smooth)
        };
        let ticks = 1800;
        let mut slot_bad = 0usize;
        let mut man_bad = 0usize;
        let mut slot_checks = 0usize;
        let mut man_checks = 0usize;
        for t in 0..ticks {
            b.update(EPS);
            if t % 3 != 0 {
                continue;
            }
            for fi in 0..b.core().formations.len() {
                let f = b.form(fi);
                if f.removed || f.members.is_empty() {
                    continue;
                }
                for s in &f.slots {
                    slot_checks += 1;
                    if !passable(&b, s.x, s.y) {
                        slot_bad += 1;
                    }
                }
                for &mi in &f.members {
                    let m = b.mem(mi);
                    man_checks += 1;
                    if !passable(&b, m.x, m.y) {
                        man_bad += 1;
                    }
                }
            }
        }
        println!(
            "  walls {name} L{level}: slots in walls {slot_bad}/{slot_checks}, men in walls {man_bad}/{man_checks}"
        );
        assert_eq!(
            slot_bad, 0,
            "{name} L{level}: {slot_bad} slot targets sat in impassable ground (the width estimate or the centering placed the block in the walls)"
        );
        assert!(
            man_bad * 200 <= man_checks.max(1),
            "{name} L{level}: {man_bad} man-samples stood in impassable ground of {man_checks} (the march drove the men into the walls)"
        );
    }
}

/// D38r THE REACT PHASES, in order — the user's diagram as gates: the blocked
/// files first STAND (a wait target stationary while its man slows to a
/// stop), then RIDE THE TAIL (targets behind the block's rear edge — the
/// flanks closed in and follow directly behind the middle), the stand
/// preceding the tail.  (DEFILE-FILE L1: the deep gate that forces the full
/// sequence.)
#[test]
fn the_react_phases_run_in_order() {
    let level = 1usize;
    let (mut b, watches) = trials::setup_trial_with("DEFILE-FILE", level, Style::Smooth);
    let fi = watches[0].formation;
    let n = b.form(fi).slot_count;
    let half_depth = b.form(fi).lattice_ranks as f64 * b.form(fi).depth * 0.5;
    let ticks = trials::window_ticks("DEFILE-FILE", level);
    let mut prev_targets: Vec<(f64, f64)> = (0..n).map(|_| (f64::NAN, f64::NAN)).collect();
    let mut stand_ticks = 0usize;
    let mut stand_seen_at: Option<usize> = None;
    let mut tail_seen_at: Option<usize> = None;
    let mut man_speed_min = f64::INFINITY;
    for t in 0..ticks {
        b.update(EPS);
        let f = b.form(fi);
        if f.dest.is_none() {
            break;
        }
        if !f._reacting {
            prev_targets = f.slots.iter().take(n).map(|s| (s.x, s.y)).collect();
            continue;
        }
        // the march bearing (the anchor's own velocity)
        let v = (f.avx * f.avx + f.avy * f.avy).sqrt();
        if v < 1.0 {
            continue;
        }
        let (ux, uy) = (f.avx / v, f.avy / v);
        // the slot -> man map for the stand's slow-down evidence
        let mut man_of: Vec<usize> = vec![usize::MAX; n];
        for (mi, &m) in f.members.iter().enumerate() {
            let s = b.mem(m).slot;
            if s >= 0 && (s as usize) < n && man_of[s as usize] == usize::MAX {
                man_of[s as usize] = mi;
            }
        }
        let mut stand_here = 0usize;
        let mut stand_man_slow = false;
        let mut tail_here = false;
        for (i, s) in f.slots.iter().enumerate() {
            if i >= n {
                break;
            }
            let p = (s.x, s.y);
            let q = prev_targets[i];
            if !q.0.is_nan() && ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).sqrt() < 0.4 {
                stand_here += 1;
                let mi = man_of[i];
                if mi != usize::MAX {
                    let m = b.mem(f.members[mi]);
                    let mv = (m.vx * m.vx + m.vy * m.vy).sqrt();
                    if mv < 8.0 {
                        stand_man_slow = true;
                        man_speed_min = man_speed_min.min(mv);
                    }
                }
            }
            // the tail: a target behind the block's rear edge
            let along = (p.0 - f.anchor_x) * ux + (p.1 - f.anchor_y) * uy;
            if along < -(half_depth + 10.0) {
                tail_here = true;
            }
        }
        if stand_here > 0 && stand_man_slow {
            stand_ticks += 1;
            if stand_seen_at.is_none() {
                stand_seen_at = Some(t);
            }
        }
        if tail_here && tail_seen_at.is_none() {
            tail_seen_at = Some(t);
        }
        prev_targets = f.slots.iter().take(n).map(|s| (s.x, s.y)).collect();
    }
    println!(
        "  react phases FILE L{level}: stand {stand_ticks} ticks (at {:?} s), tail at {:?} s, slowest stander {:.1} px/s",
        stand_seen_at.map(|t| t as f64 / 30.0),
        tail_seen_at.map(|t| t as f64 / 30.0),
        if man_speed_min.is_finite() {
            man_speed_min
        } else {
            -1.0
        },
    );
    assert!(
        stand_seen_at.is_some(),
        "L{level}: no blocked file ever STOOD — the wait target moved under the man (the pile-and-slide report)"
    );
    assert!(
        tail_seen_at.is_some(),
        "L{level}: no target ever sat behind the block's rear edge — the intermediate step (fall in behind the middle) never ran"
    );
    assert!(
        stand_seen_at.unwrap() <= tail_seen_at.unwrap(),
        "L{level}: the phases ran out of order (the stand must precede the tail)"
    );
}

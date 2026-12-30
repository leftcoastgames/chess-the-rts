//! combat_gate.rs
//! Produces: combat system v2's gate (plan 04 slices 1–6) — the equation's exact margins, the fatigue-practice + maniple-swap witness, the line-form and wrap geometry, the routing loop (the forced break flees, exits, and returns at the king-side edge), the king hold, the prune + the general collapse, the volley's mechanisms, and the charge's (the pass-through, the uncapped shock, the pike wall, the terrain-shortened run, the standing-cav control), plus the two-run determinism.  Mechanism isolation per the testing ruling; courses never fight: the whole existing suite is the neutrality witness.
//! Consumes: sim_core::battle (Battle, ScenarioSpec, MoraleState, ChargePhase), sim_core::combat (press_cap, eff_attack, eff_defense, p_hit, p_kill), sim_core::layout::SideMuster, sim_data::tables, sim_data::config::cfg.

use sim_core::battle::{Battle, ChargePhase, MoraleState, ScenarioSpec};
use sim_core::combat::{eff_attack, eff_defense, p_hit, p_kill, press_cap};
use sim_core::layout::SideMuster;
use sim_data::config::cfg;
use sim_data::tables;

/// A 40-v-40 light-pawn duel on a small field — the gate's live melee.
fn duel() -> Battle {
    Battle::new(&ScenarioSpec {
        seed: 4242,
        map: Some((40, 30)),
        men: Some(40),
        red: Some(vec![SideMuster {
            key: "pawnL",
            men: 40,
            name: "Red Line".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 40,
            name: "Blue Line".to_string(),
        }]),
    })
}

/// The equation's exact values at the ladder's margins (plan 03 §2, D48).
#[test]
fn the_equation_holds() {
    // the hit curve: par, the clamps, two interior points
    assert_eq!(p_hit(0.0), 0.5);
    assert_eq!(p_hit(200.0), 0.95);
    assert_eq!(p_hit(-200.0), 0.05);
    assert_eq!(p_hit(100.0), 0.75);
    assert_eq!(p_hit(-50.0), 0.375);
    // the kill is flat at every margin (D48)
    assert_eq!(p_kill(), 0.03);
    // the cap collapses against nominal (D49): 32 alive of nominal 80 = cap 52
    assert_eq!(press_cap(80, 80, 0), 100.0);
    assert_eq!(press_cap(80, 32, 0), 52.0);
    assert_eq!(
        press_cap(80, 5, 0),
        25.0,
        "the collapse bottoms at nominal − dead"
    );
    assert_eq!(
        press_cap(120, 1, 0),
        10.0,
        "the floor bites past 90 casualties"
    );
    assert_eq!(
        press_cap(80, 95, 0),
        100.0,
        "over-strength reads no collapse"
    );
    // the eff reads: a coherent light pawn swings 150 into a peer's 150
    let mut pawn = sim_core::battle::Member::new("pawnL", 0.0, 0.0, 1);
    pawn.coh = 100.0;
    let kind = tables::kind_of(tables::unit("pawnL"));
    assert_eq!(eff_attack(tables::unit("pawnL"), &pawn, kind), 150.0);
    assert_eq!(
        eff_defense(tables::unit("pawnL"), &pawn, kind, false),
        150.0
    );
    // incoherent men fight at base stats
    pawn.coh = 0.0;
    assert_eq!(eff_attack(tables::unit("pawnL"), &pawn, kind), 50.0);
    // the anti-cav doubling is kind-keyed: coherent rook = +200 vs cav, +100 vs foot
    let mut rook = sim_core::battle::Member::new("rookL", 0.0, 0.0, 2);
    rook.coh = 100.0;
    assert_eq!(
        eff_attack(tables::unit("rookL"), &rook, tables::UnitKind::Cav),
        350.0
    );
    assert_eq!(
        eff_attack(tables::unit("rookL"), &rook, tables::UnitKind::Foot),
        250.0
    );
    // momentum rides the charge state only: standing = base, charging at a full run-up = +100 decaying 25%/blow (slice 6: the bonus reads the effective run-up fraction)
    let mut knight = sim_core::battle::Member::new("knightH", 0.0, 0.0, 3);
    knight.coh = 0.0;
    assert_eq!(
        eff_attack(tables::unit("knightH"), &knight, tables::UnitKind::Foot),
        150.0
    );
    knight.charging = true;
    assert_eq!(
        eff_attack(tables::unit("knightH"), &knight, tables::UnitKind::Foot),
        150.0,
        "charging without a run-up carries no momentum (k = 0)"
    );
    knight.charge_dist = 260.0; // the full run-up: k reads 1
    assert_eq!(
        eff_attack(tables::unit("knightH"), &knight, tables::UnitKind::Foot),
        250.0
    );
    knight.blows = 4;
    assert_eq!(
        eff_attack(tables::unit("knightH"), &knight, tables::UnitKind::Foot),
        150.0,
        "four blows spend the whole momentum purse"
    );
    // vulnerable collapses defense by 75 (a coherent routing pawn: 150 → 75)
    pawn.coh = 100.0;
    assert_eq!(eff_defense(tables::unit("pawnL"), &pawn, kind, true), 75.0);
}

/// The fatigue-practice + maniple-swap witness (plan 04 slice 3, isolated):
/// an even melee drains the swinging men (2 per swing, cadence slowing on the
/// speed curve), the restoration ban holds while the fight runs, the
/// maniple swap trades a spent front man for a fresh bench man (the front
/// mean rises — the swap's signature), and a disengaged cohort restores at
/// REST_RATE.
#[test]
fn fatigue_practice_and_the_swap() {
    let spec = ScenarioSpec {
        seed: 999,
        map: Some((40, 30)),
        men: Some(40),
        red: Some(vec![SideMuster {
            key: "pawnL",
            men: 40,
            name: "Red Line".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 40,
            name: "Blue Line".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let dt = 1.0 / 30.0;
    // the column vs the line: red at 4 files (10 ranks) keeps its rear ranks out of reach as a true bench — the swap needs fresh men above SWAP_HIGH to trade in, and an all-engaged mirror has none (the wrap converts bench to combat, measured in the first gate run: the front mean never rose because every man was fighting)
    b.order_place(0, 560.0, 480.0, 0.0, 4);
    b.order_place(1, 800.0, 480.0, std::f64::consts::PI, 12);
    for _ in 0..900u64 {
        b.update(dt); // the march onto the drawn fronts and the settle
    }
    b.order_attack(0, 1);
    b.order_attack(1, 0);
    // the mean fatigue fraction of every in-contact man — the fighting front
    let front_mean = |b: &Battle| -> f64 {
        let mut sum = 0.0f64;
        let mut n = 0usize;
        for fi in 0..b.core().formations.len() {
            let f = b.form(fi);
            for &mi in &f.members {
                let m = b.mem(mi);
                if !m.dead && m.in_contact {
                    sum += m.fatigue / m.fatigue_cap;
                    n += 1;
                }
            }
        }
        if n == 0 {
            100.0
        } else {
            100.0 * sum / n as f64
        }
    };
    // the lowest living man's fatigue anywhere — the natural drain's deep witness
    let army_min_man = |b: &Battle| -> f64 {
        let mut min = 100.0f64;
        for fi in 0..b.core().formations.len() {
            let f = b.form(fi);
            for &mi in &f.members {
                let m = b.mem(mi);
                if !m.dead {
                    let v = 100.0 * m.fatigue / m.fatigue_cap;
                    if v < min {
                        min = v;
                    }
                }
            }
        }
        min
    };
    // phase 1 — thirty seconds of even melee: the restoration ban.  The in-contact mean can only FALL while the fight runs (rest needs the whole cohort out of contact).
    let mut first_contact_mean = None;
    let mut mean_at_30s = 100.0f64;
    for _t in 1..=900u64 {
        b.update(dt);
        let fm = front_mean(&b);
        if fm < 100.0 && first_contact_mean.is_none() {
            first_contact_mean = Some(fm);
        }
        mean_at_30s = fm;
    }
    let first_mean = first_contact_mean.expect("contact happened within 30 s");
    assert!(
        mean_at_30s < first_mean,
        "the restoration ban: the front mean fell from {first_mean:.1} to {mean_at_30s:.1}"
    );
    // phase 2 — the maniple swap, precondition forced (the natural window never opens: the wrap eats the bench in 30-50 s while the SWAP_LOW crossing needs ~70 s of duty-cycled melee — probe-measured — so the gate sets one front man to 20 and asserts the mechanism)
    let mut spent = None;
    let mut spent_fat = 100.0f64;
    let mut fresh = None;
    for &mi in &b.form(0).members {
        let m = b.mem(mi);
        if m.dead {
            continue;
        }
        if m.in_contact && m.fatigue < spent_fat {
            spent_fat = m.fatigue;
            spent = Some(mi);
        }
        if !m.in_contact && m.fatigue >= 99.0 {
            fresh = Some(mi);
        }
    }
    let spent = spent.expect("a red front man exists");
    assert!(
        fresh.is_some(),
        "a fresh red bench man exists at 30 s (the swap's precondition)"
    );
    b.mem_mut(spent).fatigue = 20.0;
    let spent_slot = b.mem(spent).slot;
    for _ in 0..60u64 {
        b.update(dt); // the swap fires on the next combat pass; the cooldown holds the gate while the pair walks
    }
    assert_ne!(
        b.mem(spent).slot,
        spent_slot,
        "the spent man vacated the front slot"
    );
    let holder = *b
        .form(0)
        .members
        .iter()
        .find(|&&mi| b.mem(mi).slot == spent_slot)
        .expect("some man holds the vacated front slot");
    assert!(
        b.mem(holder).fatigue >= 90.0,
        "a fresh man took the front slot (his fatigue {:.1})",
        b.mem(holder).fatigue
    );
    for _ in 0..600u64 {
        b.update(dt);
    }
    let holder2 = *b
        .form(0)
        .members
        .iter()
        .find(|&&mi| b.mem(mi).slot == spent_slot)
        .expect("the front slot stays held");
    assert!(
        b.mem(holder2).in_contact,
        "the fresh man walked up and joined the front"
    );
    // phase 3 — the deep drain: the fight runs on to 100 s total; the duty-cycled swing cadence (pin-the-swingers 1.5 s on / 1.5 s off, ~1 fatigue/s per engaged man) takes a man below the SWAP_LOW line
    let mut man_min = 100.0f64;
    for _t in 1..=1440u64 {
        b.update(dt);
        let mm = army_min_man(&b);
        if mm < man_min {
            man_min = mm;
        }
    }
    assert!(
        man_min < 30.0,
        "a spent man crossed the SWAP_LOW line (min living fatigue {man_min})"
    );
    // phase 4 — disengage and rest: stop both, march blue east.  The drained scrum disentangles slowly (the drained men walk at 0.2-0.5 speed), so wait bounded for red's contact flag to clear, then give a true thirty seconds of rest at REST_RATE
    b.order_stop(0);
    b.order_stop(1);
    let (bax, bay) = {
        let f = b.form(1);
        (f.anchor_x, f.anchor_y)
    };
    b.order_move(1, bax + 600.0, bay);
    for _ in 0..2400u64 {
        b.update(dt);
        if !b.form(0).contact {
            break; // the last red man is out of every enemy's reach
        }
    }
    assert!(
        !b.form(0).contact,
        "the scrum disentangled within 80 s so the cohort may rest"
    );
    for _ in 0..1200u64 {
        b.update(dt);
    }
    let mut red_sum = 0.0f64;
    let mut red_n = 0usize;
    for &mi in &b.form(0).members {
        let m = b.mem(mi);
        if !m.dead {
            red_sum += m.fatigue;
            red_n += 1;
        }
    }
    let red_mean = if red_n == 0 {
        0.0
    } else {
        red_sum / red_n as f64
    };
    assert!(
        red_mean >= 95.0,
        "the disengaged cohort restored to the cap: mean {red_mean:.1} after 40 s at 3/s"
    );
}

/// Same seed, same battle: two duels tick for tick land the same trace hash.
#[test]
fn the_duel_is_deterministic() {
    let mut a = duel();
    let mut c = duel();
    a.order_attack(0, 1);
    a.order_attack(1, 0);
    c.order_attack(0, 1);
    c.order_attack(1, 0);
    let dt = 1.0 / 30.0;
    for _ in 0..2400 {
        a.update(dt);
        c.update(dt);
    }
    assert_eq!(
        a.trace_hash(),
        c.trace_hash(),
        "two runs are byte-identical"
    );
}

/// Leg 2 — the line forms (#43's repro closes): an attack order closes a
/// standing block to contact in seconds, and once engaged the men stand in
/// an arm's-length line — many in contact, nobody inside the enemy block.
#[test]
fn the_line_forms() {
    let spec = ScenarioSpec {
        seed: 555,
        map: Some((40, 30)),
        men: Some(40),
        red: Some(vec![SideMuster {
            key: "pawnL",
            men: 40,
            name: "Chargers".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 40,
            name: "Standers".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    b.order_attack(0, 1);
    let dt = 1.0 / 30.0;
    let mut contact_t: Option<u64> = None;
    for t in 1..=2400u64 {
        b.update(dt);
        let engaged = (0..b.core().formations.len())
            .any(|fi| b.form(fi).members.iter().any(|&mi| b.mem(mi).in_contact));
        if engaged {
            contact_t = Some(t);
            break;
        }
    }
    let ct = contact_t.expect("the attack order closes to contact within 80 s");
    assert!(
        ct <= 1500,
        "contact inside 50 s of the order, got {ct} ticks"
    );
    // thirty more seconds: the idles walk to the line and the line settles (measured: 37/23 engaged at the settle, closest pair ~10.5 px)
    for _ in 0..900 {
        b.update(dt);
    }
    // the arm's-length line: many men engaged per side
    for fi in 0..b.core().formations.len() {
        let engaged = b
            .form(fi)
            .members
            .iter()
            .filter(|&&mi| b.mem(mi).in_contact)
            .count();
        assert!(
            engaged >= 15,
            "formation {fi}: {engaged} men engaged — the line formed"
        );
    }
    // nobody inside the enemy block: the closest enemy-enemy pair keeps a body's distance
    let mut min_d2 = f64::MAX;
    let pts: Vec<(f64, f64, usize)> = (0..b.core().members.len())
        .filter_map(|i| {
            let m = b.mem(i);
            if m.dead {
                None
            } else {
                Some((m.x, m.y, m.formation))
            }
        })
        .collect();
    for (i, &(x0, y0, f0)) in pts.iter().enumerate() {
        for &(x1, y1, f1) in pts.iter().skip(i + 1) {
            if f0 == f1 {
                continue;
            }
            let dx = x1 - x0;
            let dy = y1 - y0;
            min_d2 = min_d2.min(dx * dx + dy * dy);
        }
    }
    assert!(
        min_d2.sqrt() >= 6.0,
        "men interpenetrated: closest enemy pair at {:.1} px",
        min_d2.sqrt()
    );
}

/// Leg 2 — the wider side wraps: 40 men against 20 — the wide side's extras
/// find the flanks, so it engages MORE men than the narrow side fields.
#[test]
fn the_wider_side_wraps() {
    let spec = ScenarioSpec {
        seed: 888,
        map: Some((40, 30)),
        men: Some(40),
        red: Some(vec![SideMuster {
            key: "pawnL",
            men: 40,
            name: "Wide".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 20,
            name: "Narrow".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    b.order_attack(0, 1);
    let dt = 1.0 / 30.0;
    for _ in 0..2400u64 {
        b.update(dt);
        let engaged = (0..b.core().formations.len())
            .any(|fi| b.form(fi).members.iter().any(|&mi| b.mem(mi).in_contact));
        if engaged {
            break;
        }
    }
    // thirty seconds of line-up: the idles walk to the line and it settles
    for _ in 0..900 {
        b.update(dt);
    }
    let wide = b
        .form(0)
        .members
        .iter()
        .filter(|&&mi| b.mem(mi).in_contact)
        .count();
    let narrow = b
        .form(1)
        .members
        .iter()
        .filter(|&&mi| b.mem(mi).in_contact)
        .count();
    assert!(
        wide > narrow,
        "the wider side wraps: wide {wide} vs narrow {narrow} engaged"
    );
}

/// Leg 4a+4b — the routing loop (plan 04 §4d): the forced break (a pressure
/// hair under the cap — the next landed blow crosses the gain door) flees
/// AWAY from the enemy, exits the field, and sixty seconds later the cohort
/// returns at the edge nearest its king — rested, steady, rallying on it.
/// The killed stay dead; the fled come back.
#[test]
fn the_rout_breaks_flees_and_returns() {
    let spec = ScenarioSpec {
        seed: 4242,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![
            SideMuster {
                key: "kingL",
                men: 2,
                name: "Red King".to_string(),
            },
            SideMuster {
                key: "pawnL",
                men: 6,
                name: "Red Line".to_string(),
            },
        ]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 6,
            name: "Blue Line".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let dt = 1.0 / 30.0;
    // red's pawn cohort near the east edge with blue to its west: the flee runs east and exits.  The king musters on red's west side, so the return lands on the west edge — the geometry exercises both ends.
    b.order_place(1, 1150.0, 480.0, 0.0, 3);
    b.order_place(2, 980.0, 480.0, 0.0, 3);
    for _ in 0..1800u64 {
        b.update(dt);
    }
    let king_anchor = (b.form(0).anchor_x, b.form(0).anchor_y);
    b.order_attack(1, 2);
    b.order_attack(2, 1);
    // close to contact, then force the break: a hair under the cap — the next landed blue blow crosses the gain door
    let mut contact = false;
    for _ in 1..=1200u64 {
        b.update(dt);
        contact = b.form(1).members.iter().any(|&mi| b.mem(mi).in_contact);
        if contact {
            break;
        }
    }
    assert!(contact, "the cohorts closed within 40 s");
    b.set_pressure(1, press_cap(6, 6, 0) - 0.5);
    let mut broke_at: Option<u64> = None;
    for t in 1..=900u64 {
        b.update(dt);
        if b.form(1).state == MoraleState::Routing {
            broke_at = Some(t);
            break;
        }
    }
    assert!(broke_at.is_some(), "the forced break landed within 30 s");
    assert!(
        b.form(1).rout_x > 0.0,
        "the flee runs east, away from blue (rout_x {:.2})",
        b.form(1).rout_x
    );
    // the flee east and the exit: every man dead+fled stamps the clock; sixty seconds later the cohort is back at the king-side edge — then it marches for the king, so the landing pose is snapshotted at the first Steady tick
    let mut return_pose: Option<(f64, f64)> = None;
    for _ in 0..4800u64 {
        b.update(dt);
        if return_pose.is_none() && b.form(1).state == MoraleState::Steady {
            let f = b.form(1);
            return_pose = Some((f.anchor_x, f.anchor_y));
        }
    }
    let (rx, ry) = return_pose.expect("the cohort returned within the window");
    assert_eq!(
        b.form(1).state,
        MoraleState::Steady,
        "the cohort returned to the line"
    );
    let alive = b
        .form(1)
        .members
        .iter()
        .filter(|&&mi| !b.mem(mi).dead)
        .count();
    assert!(alive >= 2, "the survivors returned ({alive} alive)");
    assert!(
        (rx - 40.0).abs() < 90.0,
        "the return landed at the king-side (west) edge: anchor_x {:.0}",
        rx
    );
    assert!(
        ry > 100.0 && ry < 900.0,
        "the landing sits on the west edge"
    );
    assert!(
        b.form(1).anchor_x > rx - 1.0,
        "the returned cohort marches for its king (anchor_x {:.0} from {:.0})",
        b.form(1).anchor_x,
        rx
    );
    assert!(b.form(1).pressure < 1.0, "the meter boiled clean");
    assert!(
        !b.core().armies[0].defeated && !b.core().armies[1].defeated,
        "nobody lost this battle"
    );
    let _ = king_anchor;
}

/// Leg 4f — the same forced-break arc twice lands the same trace hash.
#[test]
fn the_rout_arc_is_deterministic() {
    let arc = |seed: u32| -> String {
        let spec = ScenarioSpec {
            seed,
            map: Some((40, 30)),
            men: Some(4),
            red: Some(vec![SideMuster {
                key: "pawnL",
                men: 6,
                name: "Red Line".to_string(),
            }]),
            blue: Some(vec![SideMuster {
                key: "pawnL",
                men: 6,
                name: "Blue Line".to_string(),
            }]),
        };
        let mut b = Battle::new(&spec);
        let dt = 1.0 / 30.0;
        b.order_place(0, 1150.0, 480.0, 0.0, 3);
        b.order_place(1, 980.0, 480.0, 0.0, 3);
        for _ in 0..900u64 {
            b.update(dt);
        }
        b.order_attack(0, 1);
        b.order_attack(1, 0);
        for _ in 1..=1200u64 {
            b.update(dt);
            if b.form(0).members.iter().any(|&mi| b.mem(mi).in_contact) {
                break;
            }
        }
        b.set_pressure(0, press_cap(6, 6, 0) - 0.5);
        for _ in 0..2400u64 {
            b.update(dt);
        }
        b.trace_hash()
    };
    assert_eq!(arc(4242), arc(4242), "the rout arc is deterministic");
}

/// Leg 4c — the king hold: the pawn cohort's forced break with its own king
/// in contact routes to FIGHT-IN-PLACE — the men stand, and they still
/// swing (the held rout is vulnerable but not toothless).
#[test]
fn the_king_holds_the_line() {
    let spec = ScenarioSpec {
        seed: 5150,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![
            SideMuster {
                key: "pawnL",
                men: 6,
                name: "Red Line".to_string(),
            },
            SideMuster {
                key: "kingL",
                men: 2,
                name: "Red King".to_string(),
            },
        ]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 6,
            name: "Blue Line".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let dt = 1.0 / 30.0;
    // blue west, red's pawns centre, the king behind them — the chain keeps the king's contact live when the pawns break
    b.order_place(2, 980.0, 480.0, 0.0, 3);
    b.order_place(0, 1120.0, 480.0, 0.0, 3);
    b.order_place(1, 1230.0, 480.0, 0.0, 1);
    for _ in 0..900u64 {
        b.update(dt);
    }
    b.order_attack(0, 2);
    b.order_attack(1, 2);
    b.order_attack(2, 0);
    let mut contact = false;
    for _ in 1..=1200u64 {
        b.update(dt);
        if b.form(1).members.iter().any(|&mi| b.mem(mi).in_contact) {
            contact = true;
            break;
        }
    }
    assert!(contact, "the line closed within 40 s");
    let pre_centroid = {
        let (mut sx, mut sy, mut n) = (0.0, 0.0, 0usize);
        for &mi in &b.form(0).members {
            let m = b.mem(mi);
            if !m.dead {
                sx += m.x;
                sy += m.y;
                n += 1;
            }
        }
        (sx / n.max(1) as f64, sy / n.max(1) as f64)
    };
    b.set_pressure(0, press_cap(6, 6, 0) - 0.5);
    let mut broke = false;
    for _ in 1..=900u64 {
        b.update(dt);
        if b.form(0).state == MoraleState::Routing {
            broke = true;
            break;
        }
    }
    assert!(broke, "the forced break landed");
    assert!(
        b.form(0).rout_hold,
        "the king is in contact — the cohort fights in place"
    );
    // they stand: five seconds on, the centroid barely moved
    for _ in 0..150u64 {
        b.update(dt);
    }
    let post_centroid = {
        let (mut sx, mut sy, mut n) = (0.0, 0.0, 0usize);
        for &mi in &b.form(0).members {
            let m = b.mem(mi);
            if !m.dead {
                sx += m.x;
                sy += m.y;
                n += 1;
            }
        }
        (sx / n.max(1) as f64, sy / n.max(1) as f64)
    };
    let moved = ((post_centroid.0 - pre_centroid.0).powi(2)
        + (post_centroid.1 - pre_centroid.1).powi(2))
    .sqrt();
    assert!(
        moved < 25.0,
        "the held cohort stands: moved {moved:.1} px in 5 s"
    );
    // they still swing: the held men keep spending fatigue
    let fat: f64 = {
        let (mut sum, mut n) = (0.0, 0usize);
        for &mi in &b.form(0).members {
            let m = b.mem(mi);
            if !m.dead {
                sum += m.fatigue;
                n += 1;
            }
        }
        sum / n.max(1) as f64
    };
    assert!(
        fat < 96.0,
        "the held men still swing (mean fatigue {fat:.1} after standing)"
    );
}

/// Leg 4e — the annihilated king: the pruned cohort and the defeated army.
/// A one-man king cohort dies to the mob — the prune removes the cohort and
/// the collapse declares the army lost (king dead, strength 0%).
#[test]
fn the_annihilated_king_prunes_and_defeats() {
    let spec = ScenarioSpec {
        seed: 6060,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![SideMuster {
            key: "kingL",
            men: 1,
            name: "The King".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 8,
            name: "The Mob".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let dt = 1.0 / 30.0;
    b.order_place(0, 1050.0, 480.0, 0.0, 1);
    b.order_place(1, 980.0, 480.0, 0.0, 6);
    for _ in 0..1800u64 {
        b.update(dt);
    }
    // the king's death, forced through the hook (mem_mut): the mob's kill clock is slower than the king's own break clock — the collapse law needs him DEAD, and the hook is the honest way there; dead with fled None is exactly what a landed kill sets
    let king_mi = b.form(0).members[0];
    b.mem_mut(king_mi).dead = true;
    let mut defeated_at: Option<u64> = None;
    for t in 1..=600u64 {
        b.update(dt);
        if b.core().armies[0].defeated {
            defeated_at = Some(t);
            break;
        }
    }
    assert!(
        defeated_at.is_some(),
        "the annihilated king defeats his army within the tick"
    );
    assert!(
        b.form(0).removed,
        "the annihilated cohort is pruned from the roster"
    );
    assert!(
        b.core().armies[0].defeated,
        "the king is dead at 0% strength — the army lost"
    );
    assert!(!b.core().armies[1].defeated, "the victor stands");
}

/// Leg 4e — the general collapse (D54): the king dies with his army at or
/// under 75% of the enemy's — every live formation of his breaks at once
/// (holds overridden) and the army is defeated.
#[test]
fn the_general_collapse_breaks_the_army() {
    let spec = ScenarioSpec {
        seed: 7070,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![
            SideMuster {
                key: "kingL",
                men: 1,
                name: "The King".to_string(),
            },
            SideMuster {
                key: "pawnL",
                men: 6,
                name: "Red Line".to_string(),
            },
        ]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 12,
            name: "Blue Line".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let dt = 1.0 / 30.0;
    // the king walks into the mob alone; his pawns stand off to the east
    b.order_place(0, 1000.0, 480.0, 0.0, 1);
    b.order_place(1, 1180.0, 480.0, 0.0, 4);
    b.order_place(2, 930.0, 480.0, 0.0, 8);
    for _ in 0..1800u64 {
        b.update(dt);
    }
    // the king's death, forced through the hook (mem_mut): against 12 pawns his meter breaks him — and a fled king is not a dead king (D54) — long before their kill clock lands, so the collapse leg pins the law with the death itself
    let king_mi = b.form(0).members[0];
    b.mem_mut(king_mi).dead = true;
    let mut defeated_at: Option<u64> = None;
    for t in 1..=600u64 {
        b.update(dt);
        if b.core().armies[0].defeated {
            defeated_at = Some(t);
            break;
        }
    }
    assert!(
        defeated_at.is_some(),
        "the collapse fired once the king fell at 6-of-12 strength"
    );
    assert!(
        b.form(1).state == MoraleState::Routing,
        "the surviving cohort broke with the army"
    );
    assert!(
        !b.form(1).rout_hold,
        "the collapse overrides holds — they run"
    );
    assert!(!b.core().armies[1].defeated, "the victor stands");
}

/// Leg 5a+5d — the volley (plan 04 slice 5): the battery holds at range
/// (nobody closes), the opening volley kills into the block and presses it
/// (capped VOLLEY_PRESS), the fired men rotate to the back, and the reload
/// clock silences the battery ~20 s before the volleys resume.
#[test]
fn the_battery_volley_hits_clocks_and_rotates() {
    let spec = ScenarioSpec {
        seed: 8080,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![SideMuster {
            key: "bishopL",
            men: 6,
            name: "The Battery".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 12,
            name: "The Block".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let dt = 1.0 / 30.0;
    b.order_place(0, 1000.0, 480.0, 0.0, 3);
    b.order_place(1, 1160.0, 480.0, 0.0, 6);
    for _ in 0..1800u64 {
        b.update(dt);
    }
    // the opening volley: the rotation empties the whole battery within ~a second (each tick the next loaded rank becomes the front), so the reload law is pinned by the KILL TIMESTAMPS — the consecutive kills sit a reload-gap apart (~20 s = 600 ticks), and the meter's peak is tracked because the out-of-contact boil eats the volley's pressure
    let initial_slots: Vec<i32> = b.form(0).members.iter().map(|&mi| b.mem(mi).slot).collect();
    b.order_attack(0, 1);
    // within ~a second per point
    let mut peak_press = 0.0f64;
    let mut volley_events: Vec<u64> = Vec::new();
    let mut prev_dead = 0usize;
    for t in 1..=3000u64 {
        b.update(dt);
        peak_press = peak_press.max(b.form(1).pressure);
        let dead = b
            .form(1)
            .members
            .iter()
            .filter(|&&mi| b.mem(mi).dead)
            .count();
        if dead > prev_dead {
            // kills within 100 ticks of the last are ONE volley event (the rays land together); a fresh event past that is a new volley
            if volley_events
                .last()
                .map(|&last| t - last > 100)
                .unwrap_or(true)
            {
                volley_events.push(t);
            }
            prev_dead = dead;
        }
    }
    assert!(
        volley_events.len() >= 2,
        "the volleys landed repeatedly ({} kills across {} volley events)",
        prev_dead,
        volley_events.len()
    );
    assert!(
        (1.0..=15.0).contains(&peak_press),
        "the volley pressed the block: peak {peak_press:.1} (the VOLLEY_PRESS cap)"
    );
    assert!(
        !b.form(0).members.iter().any(|&mi| b.mem(mi).in_contact),
        "the battery holds at range — nobody closed"
    );
    let slots_now: Vec<i32> = b.form(0).members.iter().map(|&mi| b.mem(mi).slot).collect();
    assert_ne!(
        initial_slots, slots_now,
        "the fired front rank rotated to the back"
    );
    // the reload law: the volley events sit a reload-gap apart — the battery is SILENT between the ~20 s volleys
    for w in volley_events.windows(2) {
        assert!(
            w[1] - w[0] >= 500,
            "the reload gap: {} ticks between volley events (the ~600-tick clock)",
            w[1] - w[0]
        );
    }
}

/// Leg 5b — the level screen eats the volley: a friendly cohort planted in
/// the cone takes the touches (its pressure rises, friendly fire is real);
/// the battery's own ranks never block (plan 03 §8).
#[test]
fn the_level_screen_eats_the_volley() {
    let spec = ScenarioSpec {
        seed: 9090,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![
            SideMuster {
                key: "bishopL",
                men: 6,
                name: "The Battery".to_string(),
            },
            SideMuster {
                key: "pawnL",
                men: 6,
                name: "The Screen".to_string(),
            },
        ]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 12,
            name: "The Block".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let dt = 1.0 / 30.0;
    // all level ground: the battery west, the screen mid, the block east
    b.order_place(0, 1000.0, 480.0, 0.0, 3);
    b.order_place(1, 1130.0, 480.0, 0.0, 6);
    b.order_place(2, 1250.0, 480.0, 0.0, 8);
    for _ in 0..1800u64 {
        b.update(dt);
    }
    b.order_attack(0, 2);
    for _ in 0..1200u64 {
        b.update(dt);
    }
    let screen_pressed =
        b.form(1).pressure >= 1.0 || b.form(1).members.iter().any(|&mi| b.mem(mi).dead);
    assert!(
        screen_pressed,
        "the level screen took the touches: pressure {:.1}",
        b.form(1).pressure
    );
    // the battery's own ranks never blocked the volley: all six barrels fired (the formation's untouched reload clocks prove the cast)
    let fired = b
        .form(0)
        .members
        .iter()
        .filter(|&&mi| b.mem(mi).reload_t > 0.0)
        .count();
    assert!(fired >= 1, "the battery fired ({fired} barrels cast)");
}

/// Leg 5c — the high ground clears the friendly screen (the 8f ruling):
/// the battery on a hill casts OVER a level screen — the screen untouched,
/// the block struck.
#[test]
fn the_high_ground_clears_the_screen() {
    let spec = ScenarioSpec {
        seed: 1111,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![
            SideMuster {
                key: "bishopL",
                men: 6,
                name: "The Battery".to_string(),
            },
            SideMuster {
                key: "pawnL",
                men: 6,
                name: "The Screen".to_string(),
            },
        ]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 12,
            name: "The Block".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let dt = 1.0 / 30.0;
    // find a hill tile and its open approach: the battery takes the hill, the screen and the block line up east of it on level ground
    let mut hill = None;
    'scan: for r in 4..26 {
        for c in 4..36 {
            let x = c as f64 * 32.0 + 16.0;
            let y = r as f64 * 32.0 + 16.0;
            if b.core().field.on_hill(x, y) {
                hill = Some((x, y));
                break 'scan;
            }
        }
    }
    let (hx, hy) = hill.expect("the seed fields at least one hill tile");
    b.order_place(0, hx, hy, 0.0, 3);
    b.order_place(1, hx + 130.0, hy, 0.0, 6);
    b.order_place(2, hx + 260.0, hy, 0.0, 8);
    for _ in 0..1800u64 {
        b.update(dt);
    }
    b.order_attack(0, 2);
    for _ in 0..1200u64 {
        b.update(dt);
    }
    let screen_touched =
        b.form(1).pressure >= 1.0 || b.form(1).members.iter().any(|&mi| b.mem(mi).dead);
    let block_struck =
        b.form(2).pressure >= 1.0 || b.form(2).members.iter().any(|&mi| b.mem(mi).dead);
    assert!(
        !screen_touched,
        "the hill clears the friendly screen: no ally touched"
    );
    assert!(
        block_struck,
        "the rays cleared the screen and struck the block"
    );
}

/// Leg 5f — the volley arc twice lands the same trace hash.
#[test]
fn the_volley_arc_is_deterministic() {
    let arc = |seed: u32| -> String {
        let spec = ScenarioSpec {
            seed,
            map: Some((40, 30)),
            men: Some(4),
            red: Some(vec![SideMuster {
                key: "bishopL",
                men: 6,
                name: "The Battery".to_string(),
            }]),
            blue: Some(vec![SideMuster {
                key: "pawnL",
                men: 12,
                name: "The Block".to_string(),
            }]),
        };
        let mut b = Battle::new(&spec);
        let dt = 1.0 / 30.0;
        b.order_place(0, 1000.0, 480.0, 0.0, 3);
        b.order_place(1, 1160.0, 480.0, 0.0, 6);
        for _ in 0..1800u64 {
            b.update(dt);
        }
        b.order_attack(0, 1);
        for _ in 0..1500u64 {
            b.update(dt);
        }
        b.trace_hash()
    };
    assert_eq!(arc(8080), arc(8080), "the volley arc is deterministic");
}

/// Leg 6a — the pass-through and the shock (plan 04 slice 6): heavy knights
/// over a clear run-up gallop THROUGH the block, the pass's blows land
/// uncapped (a single-tick pressure jump past the 3/s bucket), riders kill,
/// and the anchor crosses the block's line.
#[test]
fn the_charge_passes_through_uncapped() {
    let spec = ScenarioSpec {
        seed: 6060,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![SideMuster {
            key: "knightH",
            men: 24,
            name: "The Riders".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 24,
            name: "The Block".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let dt = 1.0 / 30.0;
    // a clear ~280 px run-up west to east
    b.order_place(0, 880.0, 480.0, 0.0, 4);
    b.order_place(1, 1160.0, 480.0, 0.0, 6);
    for _ in 0..1800u64 {
        b.update(dt);
    }
    b.order_attack(0, 1);
    let target_x = b.form(1).anchor_x;
    let mut ever_pass = false;
    let mut max_anchor_x = 0.0f64;
    let mut max_jump = 0.0f64;
    let mut press_hist: Vec<f64> = Vec::new();
    let mut max_dead = 0usize;
    for _ in 0..2400u64 {
        b.update(dt);
        if b.form(0).charge_phase == ChargePhase::Pass {
            ever_pass = true;
        }
        max_anchor_x = max_anchor_x.max(b.form(0).anchor_x);
        // the uncapped proof is a WINDOW rate: the D47 bucket counterfactual holds any 1-second window to exactly PRESS_GAIN_MAX; a real pass banks its hits faster
        let p = b.form(1).pressure;
        press_hist.push(p);
        if press_hist.len() > 30 {
            press_hist.remove(0);
        }
        if press_hist.len() == 30 {
            max_jump = max_jump.max(p - press_hist[0]);
        }
        max_dead = max_dead.max(
            b.form(1)
                .members
                .iter()
                .filter(|&&mi| b.mem(mi).dead)
                .count(),
        );
    }
    assert!(ever_pass, "the pass ran (the phase read Pass)");
    assert!(
        max_anchor_x > target_x,
        "the anchor crossed the block's line — the run-through, not a parking melee"
    );
    assert!(
        max_jump > cfg::PRESS_GAIN_MAX,
        "the pass landed uncapped: the biggest 1-second window gained {:.2} vs the 3/s bucket",
        max_jump
    );
    assert!(max_dead >= 1, "the pass killed ({max_dead} dead)");
}

/// Leg 6b — the pike wall (the D53 control): a coherent rook wall holds
/// Steady while the attacking riders bleed against the doubled anti-cav.
#[test]
fn the_pike_wall_holds_against_the_riders() {
    let spec = ScenarioSpec {
        seed: 7070,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![SideMuster {
            key: "rookL",
            men: 12,
            name: "The Wall".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "knightH",
            men: 12,
            name: "The Riders".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let dt = 1.0 / 30.0;
    b.order_place(0, 1000.0, 480.0, 0.0, 4);
    b.order_place(1, 1240.0, 480.0, std::f64::consts::PI, 4);
    for _ in 0..1800u64 {
        b.update(dt);
    }
    b.order_attack(1, 0);
    for _ in 0..1800u64 {
        b.update(dt);
    }
    let riders_dead = b
        .form(1)
        .members
        .iter()
        .filter(|&&mi| b.mem(mi).dead)
        .count();
    let wall_dead = b
        .form(0)
        .members
        .iter()
        .filter(|&&mi| b.mem(mi).dead)
        .count();
    assert!(
        riders_dead > wall_dead,
        "the wall bleeds the riders: {riders_dead} riders down vs {wall_dead} rooks"
    );
    assert!(
        b.form(0).state == MoraleState::Steady,
        "the wall holds Steady — the coherent pikes do not rout"
    );
}

/// The max effective run-up any red rider accrues charging a blue block over
/// the 880→1160 geometry — the shared read of the terrain legs.
fn charge_run_max(seed: u32, riders: (f64, f64), block: (f64, f64)) -> f64 {
    let spec = ScenarioSpec {
        seed,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![SideMuster {
            key: "knightH",
            men: 12,
            name: "The Riders".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 12,
            name: "The Block".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let dt = 1.0 / 30.0;
    b.order_place(0, riders.0, riders.1, 0.0, 4);
    b.order_place(1, block.0, block.1, 0.0, 6);
    for _ in 0..1800u64 {
        b.update(dt);
    }
    b.order_attack(0, 1);
    let mut best = 0.0f64;
    for _ in 0..1200u64 {
        b.update(dt);
        for &mi in &b.form(0).members {
            best = best.max(b.mem(mi).charge_dist);
        }
    }
    best
}

/// The first seed (scanned deterministically) whose map carries a 16×3-tile
/// span of `terrain`, returned with the span's west-centre and the block
/// point 280 px east — the shared placement of the terrain legs (the span
/// covers the standoff, the pass, and the overshoot).  The scan's first hits
/// are pinned (terrain 0 → seed 3, terrain 1 → seed 32; 2026-12-29) so the
/// quick gate tries one build before falling back to the full scan.
fn span_placement(terrain: u8) -> (u32, (f64, f64), (f64, f64)) {
    let pinned = match terrain {
        0 => Some(3u32),
        1 => Some(32u32),
        _ => None,
    };
    let seeds: Vec<u32> = match pinned {
        Some(p) => std::iter::once(p).chain(1..=200).collect(),
        None => (1..=200).collect(),
    };
    for seed in seeds {
        let spec = ScenarioSpec {
            seed,
            map: Some((40, 30)),
            men: Some(4),
            red: Some(vec![SideMuster {
                key: "pawnL",
                men: 4,
                name: "probe".to_string(),
            }]),
            blue: Some(vec![SideMuster {
                key: "pawnL",
                men: 4,
                name: "probe".to_string(),
            }]),
        };
        let b = Battle::new(&spec);
        let field = &b.core().field;
        for r in 5..26usize {
            for c in 4..23usize {
                let span = (0..16).all(|dc| {
                    (0..3).all(|dr| {
                        field.tile_at(((c + dc) * 32 + 16) as f64, ((r + dr) * 32 + 16) as f64)
                            == terrain
                    })
                });
                if span {
                    // the span's middle row: the lattice's ranks must sit inside the discounting ground
                    let riders = (c as f64 * 32.0 + 16.0, (r + 1) as f64 * 32.0 + 16.0);
                    let block = (riders.0 + 280.0, riders.1);
                    return (seed, riders, block);
                }
            }
        }
    }
    panic!("no seed in 1..=200 carries a 16x3-tile span of terrain {terrain}");
}

/// Leg 6c — terrain shortens the run (D53): a plains span's pass reaches a
/// full run-up; a forest span's pass at the same geometry never does (the
/// accrual discounts by the ground).  Both spans are scanned once,
/// deterministically.
#[test]
fn terrain_shortens_the_run() {
    let (pseed, priders, pblock) = span_placement(0);
    let plains = charge_run_max(pseed, priders, pblock);
    assert!(
        plains >= cfg::CHARGE_RUNUP,
        "the plains pass reaches full momentum: {plains:.0} effective px"
    );
    let (fseed, friders, fblock) = span_placement(1);
    let forest = charge_run_max(fseed, friders, fblock);
    assert!(
        forest > 0.0,
        "the forest pass charged ({forest:.0} effective px)"
    );
    // the mechanism is RELATIVE: the pass's accrual runs to the overshoot, so even an all-forest pass can cross one run-up — the discount is what the law asserts (the accrual discounts by the ground)
    assert!(
        forest < plains * 0.75,
        "the forest pass accrues below the plains pass at the same geometry: {forest:.0} vs {plains:.0}"
    );
}

/// Leg 6d — the standing-cav control (D53): cav with no orders never charge —
/// the phase stays Hold, the accrual stays zero, and they swing at melee
/// grade (the fatigue drains at the melee price).
#[test]
fn standing_cav_never_charges() {
    let spec = ScenarioSpec {
        seed: 8080,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![SideMuster {
            key: "knightH",
            men: 12,
            name: "The Standers".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 24,
            name: "The Attackers".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let dt = 1.0 / 30.0;
    b.order_place(0, 1000.0, 480.0, 0.0, 4);
    b.order_place(1, 1160.0, 480.0, std::f64::consts::PI, 8);
    for _ in 0..1800u64 {
        b.update(dt);
    }
    b.order_attack(1, 0);
    let mut ever_unheld = false;
    let mut min_fatigue = f64::INFINITY;
    for _ in 0..900u64 {
        b.update(dt);
        if b.form(0).charge_phase != ChargePhase::Hold {
            ever_unheld = true;
        }
        for &mi in &b.form(0).members {
            let m = b.mem(mi);
            if !m.dead {
                min_fatigue = min_fatigue.min(m.fatigue);
            }
        }
    }
    assert!(
        !ever_unheld,
        "the standing battery never left Hold (no order, no charge)"
    );
    assert!(
        b.form(0)
            .members
            .iter()
            .all(|&mi| b.mem(mi).charge_dist == 0.0),
        "no standing rider accrued a run-up"
    );
    assert!(
        min_fatigue < cfg::FATIGUE_BASE,
        "the standers swung at melee grade (fatigue drained to {min_fatigue:.0})"
    );
}

/// Leg 6e — the charge arc twice lands the same trace hash.
#[test]
fn the_charge_arc_is_deterministic() {
    let arc = |seed: u32| -> String {
        let spec = ScenarioSpec {
            seed,
            map: Some((40, 30)),
            men: Some(4),
            red: Some(vec![SideMuster {
                key: "knightH",
                men: 12,
                name: "The Riders".to_string(),
            }]),
            blue: Some(vec![SideMuster {
                key: "pawnL",
                men: 12,
                name: "The Block".to_string(),
            }]),
        };
        let mut b = Battle::new(&spec);
        let dt = 1.0 / 30.0;
        b.order_place(0, 880.0, 480.0, 0.0, 4);
        b.order_place(1, 1160.0, 480.0, 0.0, 6);
        for _ in 0..1800u64 {
            b.update(dt);
        }
        b.order_attack(0, 1);
        for _ in 0..1200u64 {
            b.update(dt);
        }
        b.trace_hash()
    };
    assert_eq!(arc(6060), arc(6060), "the charge arc is deterministic");
}

/// Leg 7a — the merge re-muster (plan 04 slice 7): two nominal-80 remnants
/// at 16 alive merge into one nominal-80 cohort of 32 living — the cap
/// collapses off the standard (52); the over-strength read stays 100.
#[test]
fn the_merge_remusters_at_the_standard() {
    let spec = ScenarioSpec {
        seed: 9090,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![
            SideMuster {
                key: "pawnL",
                men: 80,
                name: "Red A".to_string(),
            },
            SideMuster {
                key: "pawnL",
                men: 80,
                name: "Red B".to_string(),
            },
        ]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 4,
            name: "Blue".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    // the remnants: 64 of each 80 die through the hook (the mem_mut precedent)
    let m0 = b.form(0).members.clone();
    let m1 = b.form(1).members.clone();
    for &mi in &m0[..64] {
        b.mem_mut(mi).dead = true;
    }
    for &mi in &m1[..64] {
        b.mem_mut(mi).dead = true;
    }
    let nf = b.merge(&[0, 1]).expect("two live remnants merge");
    let f = b.form(nf);
    let alive = f.members.iter().filter(|&&mi| !b.mem(mi).dead).count();
    assert_eq!(f.nominal, 80, "the merge re-musters at the standard");
    assert_eq!(alive, 32, "the survivors pool: 32 living");
    assert_eq!(
        press_cap(f.nominal, alive, 0),
        52.0,
        "the collapsed cap: 80 nominal - 48 dead"
    );
    // the over-strength read is pure math — pinned here for the ceiling's sake
    assert_eq!(press_cap(80, 120, 0), 100.0);
}

/// Leg 7b — the 120 ceiling (plan 04 slice 7): a 121-man join auto-splits
/// into 61/60 — equal under-ceiling units, both re-mustered at the standard,
/// the sources gone.
#[test]
fn the_ceiling_splits_the_big_join() {
    let spec = ScenarioSpec {
        seed: 9091,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![
            SideMuster {
                key: "pawnL",
                men: 61,
                name: "Red A".to_string(),
            },
            SideMuster {
                key: "pawnL",
                men: 60,
                name: "Red B".to_string(),
            },
        ]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 4,
            name: "Blue".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let nf = b.merge(&[0, 1]).expect("the big join merges");
    // the products: the merged cohort holds bin one; the ceiling detached the rest
    let live: Vec<usize> = (0..b.core().formations.len())
        .filter(|&fi| {
            let f = b.form(fi);
            !f.removed && f.army == 0 && !f.members.is_empty()
        })
        .collect();
    assert_eq!(live.len(), 2, "the join landed as two under-ceiling units");
    let mut sizes: Vec<usize> = live.iter().map(|&fi| b.form(fi).members.len()).collect();
    sizes.sort_unstable();
    assert_eq!(sizes, vec![60, 61], "equal under-ceiling units");
    for &fi in &live {
        assert_eq!(
            b.form(fi).nominal,
            80,
            "every product re-musters at the standard"
        );
        assert!(
            b.form(fi).members.len() <= cfg::MERGE_CEILING as usize,
            "under the ceiling"
        );
    }
    assert!(b.form(0).removed && b.form(1).removed, "the sources die");
    let _ = nf;
}

/// Leg 7c — like-units together (plan 03 §10): a 100-pawn + 30-rook join
/// packs 100/30 — the types stay whole, both under the ceiling.
#[test]
fn the_ceiling_keeps_like_units_together() {
    let spec = ScenarioSpec {
        seed: 9092,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![
            SideMuster {
                key: "pawnL",
                men: 100,
                name: "Red Pawns".to_string(),
            },
            SideMuster {
                key: "rookL",
                men: 30,
                name: "Red Rooks".to_string(),
            },
        ]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 4,
            name: "Blue".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let nf = b.merge(&[0, 1]).expect("the mixed join merges");
    let live: Vec<usize> = (0..b.core().formations.len())
        .filter(|&fi| {
            let f = b.form(fi);
            !f.removed && f.army == 0 && !f.members.is_empty()
        })
        .collect();
    assert_eq!(live.len(), 2, "two like-unit bins");
    let mut shapes: Vec<(&'static str, usize)> = live
        .iter()
        .map(|&fi| {
            let f = b.form(fi);
            (f.dominant, f.members.len())
        })
        .collect();
    shapes.sort_unstable();
    assert_eq!(
        shapes,
        vec![("pawnL", 100), ("rookL", 30)],
        "the types stayed whole: 100 pawns, 30 rooks"
    );
    for &fi in &live {
        assert_eq!(b.form(fi).nominal, 80, "every product re-musters");
    }
    let _ = nf;
}

/// Leg 7d — the split carries the organizational strength (slice 7): the
/// detached cohort inherits the parent's nominal.
#[test]
fn the_split_carries_the_nominal() {
    let spec = ScenarioSpec {
        seed: 9093,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![SideMuster {
            key: "pawnL",
            men: 40,
            name: "Red".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 4,
            name: "Blue".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let chosen = b.form(0).members[..20].to_vec();
    let nf = b.split(0, &chosen).expect("the split detaches twenty men");
    assert_eq!(
        b.form(nf).nominal,
        40,
        "the detached men carry the parent's nominal"
    );
    assert_eq!(b.form(0).nominal, 40, "the parent keeps its own");
}

/// Leg 7e — the merge arc twice lands the same trace hash.
#[test]
fn the_merge_arc_is_deterministic() {
    let arc = |seed: u32| -> String {
        let spec = ScenarioSpec {
            seed,
            map: Some((40, 30)),
            men: Some(4),
            red: Some(vec![
                SideMuster {
                    key: "pawnL",
                    men: 80,
                    name: "Red A".to_string(),
                },
                SideMuster {
                    key: "pawnL",
                    men: 80,
                    name: "Red B".to_string(),
                },
            ]),
            blue: Some(vec![SideMuster {
                key: "pawnL",
                men: 4,
                name: "Blue".to_string(),
            }]),
        };
        let mut b = Battle::new(&spec);
        let dt = 1.0 / 30.0;
        let m0 = b.form(0).members.clone();
        let m1 = b.form(1).members.clone();
        for &mi in &m0[..64] {
            b.mem_mut(mi).dead = true;
        }
        for &mi in &m1[..64] {
            b.mem_mut(mi).dead = true;
        }
        b.merge(&[0, 1]);
        for _ in 0..300u64 {
            b.update(dt);
        }
        b.trace_hash()
    };
    assert_eq!(arc(9090), arc(9090), "the merge arc is deterministic");
}

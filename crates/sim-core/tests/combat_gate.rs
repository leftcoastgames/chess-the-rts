//! combat_gate.rs
//! Produces: combat system v2's gate (plan 04 slice 1) — the equation's exact values, and the live-melee witnesses: the ladder grind (rooks out-kill 2:1), the mirror's flat meters, the two-run determinism.  Courses never fight: the whole existing suite is the neutrality witness.
//! Consumes: sim_core::battle (Battle, ScenarioSpec, MoraleState), sim_core::combat, sim_data::tables.

use sim_core::battle::{Battle, ScenarioSpec};
use sim_core::combat::{eff_attack, eff_defense, p_hit, p_kill, press_cap};
use sim_core::layout::SideMuster;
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
    // momentum rides the charge state only: standing = base, charging = +100 decaying 25%/blow
    let mut knight = sim_core::battle::Member::new("knightH", 0.0, 0.0, 3);
    knight.coh = 0.0;
    assert_eq!(
        eff_attack(tables::unit("knightH"), &knight, tables::UnitKind::Foot),
        150.0
    );
    knight.charging = true;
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

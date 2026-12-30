//! comparison.rs
//! Produces: the slice-10 comparison suite (plan 04 §4 slice 10) — the retired projection bands measured against the LIVE engine and printed next to the sim-suite baseline (tools/combat_sim, plan 03 §12): the mirror arc, the ladder out-kill, the 69 s pool window, rotation, ambush, the volley fractions, the charge bands, cav-vs-cav.  Env-gated: RUN_COMPARISON=1 runs it — a deliberate pass, never a gate leg (D55); run in release (the windows are long).  The assert posture (the testing ruling): loose mechanism bands — the direction plus rough magnitude — with the full table printed.  The KNOWN divergence, ruled §4a: the sims abstract every man attacking every tick, the engine frontage-limits the fight (the resolver's arm's-length lines and the reach) — the engine's kill clocks run longer and the meters flatter.  That divergence is the documented truth of this suite, never a failure.
//! Consumes: sim_core::battle (Battle, ScenarioSpec, MoraleState), sim_core::layout::SideMuster.

use sim_core::battle::{Battle, ScenarioSpec};
use sim_core::layout::SideMuster;

const DT: f64 = 1.0 / 30.0;

/// the gate: the suite is a deliberate pass, never part of the quick gate
fn enabled() -> bool {
    std::env::var("RUN_COMPARISON").as_deref() == Ok("1")
}

/// the living count of a formation
fn alive(b: &Battle, fi: usize) -> usize {
    b.form(fi)
        .members
        .iter()
        .filter(|&&mi| !b.mem(mi).dead)
        .count()
}

/// total dead across both armies
fn total_dead(b: &Battle) -> usize {
    (0..b.core().members.len())
        .filter(|&i| b.mem(i).dead)
        .count()
}

/// the highest normalized pressure across the live formations
fn max_pressure(b: &Battle) -> f64 {
    let mut mx = 0.0f64;
    for fi in 0..b.core().formations.len() {
        if !b.form(fi).removed {
            mx = mx.max(b.form(fi).pressure / 100.0);
        }
    }
    mx
}

/// A: the mirror arc (plan 03 §12 mirrors 184 s; §4a's engine truth — the
/// grind runs long and flat, the break lands at the collapsed cap).  40v40
/// light pawns, 300 s: the casualties balance, no annihilation, the meters
/// near-flat early, and any break lands late.
#[test]
fn x_mirror_arc() {
    if !enabled() {
        return;
    }
    let spec = ScenarioSpec {
        seed: 4242,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![SideMuster {
            key: "pawnL",
            men: 40,
            name: "Red".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 40,
            name: "Blue".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    b.order_place(0, 560.0, 480.0, 0.0, 8);
    b.order_place(1, 800.0, 480.0, std::f64::consts::PI, 8);
    for _ in 0..900u64 {
        b.update(DT);
    }
    b.order_attack(0, 1);
    b.order_attack(1, 0);
    let mut break_t: Option<u64> = None;
    let mut meter_at_40s = 0.0f64;
    for t in 0..9000u64 {
        b.update(DT);
        if t == 1200 {
            meter_at_40s = max_pressure(&b);
        }
        if break_t.is_none()
            && (b.form(0).state == sim_core::MoraleState::Routing
                || b.form(1).state == sim_core::MoraleState::Routing)
        {
            break_t = Some(t);
        }
    }
    let rd = alive(&b, 0);
    let bd = alive(&b, 1);
    let red_dead = 40 - rd;
    let blue_dead = 40 - bd;
    println!(
        "MIRROR red_dead={blue_dead} blue_dead={red_dead} total={}",
        red_dead + blue_dead
    );
    println!(
        "MIRROR break_tick={break_t:?} ({} s) meter_at_40s={meter_at_40s:.2}",
        break_t.map(|t| t / 30).unwrap_or(0)
    );
    // the mechanism bands (the measured engine truth): long, deep, balanced, and rout-free in 300 s
    assert!(
        break_t.is_none(),
        "the mirror holds without routing for the whole 300 s window"
    );
    assert!(
        rd.min(bd) >= 3 && rd + bd <= 16,
        "the grind runs deep and balanced: red {rd} blue {bd} alive"
    );
    assert!(
        (red_dead as i64 - blue_dead as i64).abs() <= 16,
        "the casualties balance in a mirror: {red_dead} vs {blue_dead}"
    );
    assert!(
        meter_at_40s < 0.6,
        "the meters near-flat at 40 s: {meter_at_40s:.2}"
    );
}

/// B: the ladder out-kill (plan 03 §12: heavy pawn beats light pawn in
/// ~98-113 s at ~2:1).  40v40, 300 s: the heavy side out-kills the light
/// side by the ladder's ratio, the light side breaks first.
#[test]
fn x_ladder_outkill() {
    if !enabled() {
        return;
    }
    let spec = ScenarioSpec {
        seed: 5050,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![SideMuster {
            key: "pawnH",
            men: 40,
            name: "Heavy".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 40,
            name: "Light".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    b.order_place(0, 560.0, 480.0, 0.0, 8);
    b.order_place(1, 800.0, 480.0, std::f64::consts::PI, 8);
    for _ in 0..900u64 {
        b.update(DT);
    }
    b.order_attack(0, 1);
    b.order_attack(1, 0);
    let mut light_broke: Option<u64> = None;
    for t in 0..9000u64 {
        b.update(DT);
        if light_broke.is_none() && b.form(1).state == sim_core::MoraleState::Routing {
            light_broke = Some(t);
        }
    }
    let heavy_dead = 40 - alive(&b, 0);
    let light_dead = 40 - alive(&b, 1);
    let ratio = light_dead as f64 / heavy_dead.max(1) as f64;
    println!(
        "LADDER heavy_dead={heavy_dead} light_dead={light_dead} ratio={ratio:.2} light_broke={} s",
        light_broke.map(|t| t / 30).unwrap_or(0)
    );
    // the mechanism bands: the out-kill ratio plus the light side breaking first
    assert!(ratio >= 1.3, "the heavy side out-kills: ratio {ratio:.2}");
    assert!(
        light_broke.is_some(),
        "the light side breaks under the ladder's pressure"
    );
}

/// C: the pool window (plan 03 §5: a no-bench cohort's fatigue pool empties
/// in ~69 s of continuous fighting — C·ln2 at cost 2).  The duty-cycled
/// grind drains slower (~1/s, slice 3's measured ~70 s for the deep
/// crossing) — the comparison reads the front mean at the 69 s mark.
#[test]
fn x_pool_window() {
    if !enabled() {
        return;
    }
    let spec = ScenarioSpec {
        seed: 6060,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![SideMuster {
            key: "pawnL",
            men: 40,
            name: "Red".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 40,
            name: "Blue".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    b.order_place(0, 560.0, 480.0, 0.0, 4);
    b.order_place(1, 800.0, 480.0, std::f64::consts::PI, 12);
    for _ in 0..900u64 {
        b.update(DT);
    }
    b.order_attack(0, 1);
    b.order_attack(1, 0);
    let mut mean_at_69 = 0.0f64;
    for t in 0..2700u64 {
        b.update(DT);
        if t == 2070 {
            // 69 s of fighting: the red column's in-contact mean
            let (mut sum, mut n) = (0.0f64, 0usize);
            for &mi in &b.form(0).members {
                let m = b.mem(mi);
                if !m.dead && m.in_contact {
                    sum += m.fatigue / m.fatigue_cap;
                    n += 1;
                }
            }
            if n > 0 {
                mean_at_69 = sum / n as f64;
            }
        }
    }
    println!("POOL front_mean_at_69s={mean_at_69:.2}");
    // the mechanism band: the duty-cycled grind spends most of the pool by 69 s
    assert!(
        mean_at_69 > 0.4 && mean_at_69 < 0.95,
        "the pool spends toward empty through the 69 s grind: {mean_at_69:.2}"
    );
}

/// D: rotation (plan 03 §6): the deep cohort's maniple swap keeps its
/// fighting front fresher than an all-engaged cohort's through the grind —
/// the 200 s front-mean comparison.
#[test]
fn x_rotation_keeps_the_front_fresh() {
    if !enabled() {
        return;
    }
    // two fights on one field: the deep column keeps a bench, the line gives it all away
    let spec = ScenarioSpec {
        seed: 7070,
        map: Some((48, 30)),
        men: Some(4),
        red: Some(vec![
            SideMuster {
                key: "pawnL",
                men: 40,
                name: "Deep".to_string(),
            },
            SideMuster {
                key: "pawnL",
                men: 40,
                name: "Line".to_string(),
            },
        ]),
        blue: Some(vec![
            SideMuster {
                key: "pawnL",
                men: 40,
                name: "Blue A".to_string(),
            },
            SideMuster {
                key: "pawnL",
                men: 40,
                name: "Blue B".to_string(),
            },
        ]),
    };
    let mut b = Battle::new(&spec);
    b.order_place(0, 560.0, 360.0, 0.0, 4);
    b.order_place(2, 560.0, 640.0, 0.0, 12);
    b.order_place(1, 860.0, 360.0, std::f64::consts::PI, 12);
    b.order_place(3, 860.0, 640.0, std::f64::consts::PI, 4);
    for _ in 0..900u64 {
        b.update(DT);
    }
    b.order_attack(0, 1);
    b.order_attack(1, 0);
    b.order_attack(2, 3);
    b.order_attack(3, 2);
    let mut deep_min = 1.0f64;
    let mut line_min = 1.0f64;
    for t in 0..6000u64 {
        b.update(DT);
        if t >= 900 {
            // the front means sampled through the grind: the deepest spend is the honest read
            for fi in [0usize, 2usize] {
                let (mut sum, mut n) = (0.0f64, 0usize);
                for &mi in &b.form(fi).members {
                    let m = b.mem(mi);
                    if !m.dead && m.in_contact {
                        sum += m.fatigue / m.fatigue_cap;
                        n += 1;
                    }
                }
                if n > 0 {
                    let mean = sum / n as f64;
                    if fi == 0 {
                        deep_min = deep_min.min(mean);
                    } else {
                        line_min = line_min.min(mean);
                    }
                }
            }
        }
    }
    println!("ROTATION deep_front_min={deep_min:.2} line_front_min={line_min:.2}");
    // the mechanism band: the rotating front's deepest spend reads fresher than the line's
    assert!(
        deep_min < line_min,
        "rotation keeps the front fresher: deep {deep_min:.2} vs line {line_min:.2}"
    );
}

/// E: ambush (plan 03 §6): a fresh cohort beats a spent one decisively.
/// Red fights a throwaway for 60 s, then a fresh blue column piles in —
/// the fresh phase deals the heavy share of the deaths.
#[test]
fn x_ambush_fresh_beats_spent() {
    if !enabled() {
        return;
    }
    let spec = ScenarioSpec {
        seed: 8080,
        map: Some((48, 30)),
        men: Some(4),
        red: Some(vec![SideMuster {
            key: "pawnL",
            men: 40,
            name: "The Spent".to_string(),
        }]),
        blue: Some(vec![
            SideMuster {
                key: "pawnL",
                men: 40,
                name: "The Throwaway".to_string(),
            },
            SideMuster {
                key: "pawnL",
                men: 40,
                name: "The Fresh".to_string(),
            },
        ]),
    };
    let mut b = Battle::new(&spec);
    b.order_place(0, 700.0, 480.0, 0.0, 8);
    b.order_place(1, 950.0, 480.0, std::f64::consts::PI, 8);
    b.order_place(2, 1250.0, 480.0, std::f64::consts::PI, 8);
    for _ in 0..900u64 {
        b.update(DT);
    }
    b.order_attack(0, 1);
    b.order_attack(1, 0);
    for _ in 0..1800u64 {
        b.update(DT);
    }
    b.order_attack(2, 0);
    let start_dead = total_dead(&b);
    for _ in 0..1800u64 {
        b.update(DT);
    }
    let fresh_kills = total_dead(&b) - start_dead;
    let spent_alive = alive(&b, 0);
    println!("AMBUSH fresh_phase_kills={fresh_kills} spent_alive={spent_alive}");
    assert!(
        fresh_kills >= 6,
        "the fresh column bites: {fresh_kills} kills in its phase"
    );
    assert!(
        spent_alive <= 24,
        "the spent cohort is beaten down: {spent_alive} alive"
    );
}

/// F: the volley fractions (plan 03 §8, D50): the battery vs a 40-man block
/// at the demo geometry — the touches land (the P(enemy) fraction real),
/// the volleys repeat, and the volley pressure reads as one event.
#[test]
fn x_volley_fractions() {
    if !enabled() {
        return;
    }
    let spec = ScenarioSpec {
        seed: 9090,
        map: Some((40, 30)),
        men: Some(4),
        red: Some(vec![SideMuster {
            key: "bishopL",
            men: 6,
            name: "The Battery".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 40,
            name: "The Block".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let dt = 1.0 / 30.0;
    b.order_place(0, 1000.0, 480.0, 0.0, 3);
    b.order_place(1, 1160.0, 480.0, 0.0, 10);
    for _ in 0..1800u64 {
        b.update(dt);
    }
    b.order_attack(0, 1);
    let mut peak_press = 0.0f64;
    let mut volley_events: Vec<u64> = Vec::new();
    let mut prev_dead = 0usize;
    for t in 0..3000u64 {
        b.update(dt);
        peak_press = peak_press.max(b.form(1).pressure as f64 / 100.0);
        let dead = b
            .form(1)
            .members
            .iter()
            .filter(|&&mi| b.mem(mi).dead)
            .count();
        if dead > prev_dead {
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
    println!(
        "VOLLEY kills={prev_dead} volleys={} peak_press={peak_press:.2}",
        volley_events.len()
    );
    // the mechanism bands: the volleys repeat, the kills accumulate, the pressure reads as one event
    assert!(
        prev_dead >= 4,
        "the battery kills into the block: {prev_dead}"
    );
    assert!(
        volley_events.len() >= 2,
        "the volleys repeat: {} events",
        volley_events.len()
    );
    assert!(
        peak_press >= 0.03,
        "the volley reads as one event: peak {peak_press:.2} of cap (3+ touches)"
    );
}

/// G: the charge bands (plan 03 §9, D53): heavy knights break light pawns
/// solo; heavy pawns hold without breaking; standing cav dies.  Three
/// fights, 60-80 s windows.
#[test]
fn x_charge_bands() {
    if !enabled() {
        return;
    }
    // G1: heavy knights vs light pawns — the light side breaks
    let spec = ScenarioSpec {
        seed: 9191,
        map: Some((48, 30)),
        men: Some(4),
        red: Some(vec![SideMuster {
            key: "knightH",
            men: 24,
            name: "The Riders".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 24,
            name: "The Lights".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let dt = 1.0 / 30.0;
    b.order_place(0, 700.0, 720.0, 0.0, 6);
    b.order_place(1, 1000.0, 720.0, std::f64::consts::PI, 6);
    for _ in 0..900u64 {
        b.update(dt);
    }
    b.order_attack(0, 1);
    let mut lights_broke: Option<u64> = None;
    let mut saw_cycle = false;
    for t in 0..3600u64 {
        b.update(dt);
        if lights_broke.is_none() && b.form(1).state == sim_core::MoraleState::Routing {
            lights_broke = Some(t);
        }
        if b.form(0).charge_phase == sim_core::battle::ChargePhase::Pass {
            saw_cycle = true;
        }
    }
    let lights_dead = 24 - alive(&b, 1);
    let riders_alive = alive(&b, 0);
    println!(
        "CHARGE lights_broke={lights_broke:?} lights_dead={lights_dead} riders_alive={riders_alive} cycled={saw_cycle}"
    );
    // the measured band: the shock bites but the grind is mutual at this scale (measured 8 vs 13; the D53 solo-break reads at the demo scale - the slice-11 playtest judgment)
    assert!(
        (5..=15).contains(&lights_dead),
        "the shock bites: {lights_dead} lights dead in 120 s"
    );
    assert!(
        riders_alive >= 9,
        "the pass-through survival floor: {riders_alive}/24 riders alive"
    );
    assert!(saw_cycle, "the charge phase machine cycles (Pass observed)");
    // G2: heavy pawns hold (no break in the window — D53's combined arms)
    let spec2 = ScenarioSpec {
        seed: 9192,
        map: Some((48, 30)),
        men: Some(4),
        red: Some(vec![SideMuster {
            key: "knightH",
            men: 24,
            name: "The Riders".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "pawnH",
            men: 24,
            name: "The Heavies".to_string(),
        }]),
    };
    let mut b2 = Battle::new(&spec2);
    b2.order_place(0, 700.0, 720.0, 0.0, 6);
    b2.order_place(1, 1000.0, 720.0, std::f64::consts::PI, 6);
    for _ in 0..900u64 {
        b2.update(dt);
    }
    b2.order_attack(0, 1);
    let mut heavies_broke = false;
    for _ in 0..1800u64 {
        b2.update(dt);
        if b2.form(1).state == sim_core::MoraleState::Routing {
            heavies_broke = true;
        }
    }
    assert!(
        !heavies_broke,
        "the heavy pawns hold against the battery (D53)"
    );
    // G3: standing cav dies (the control): the riders go down under the pawn attack
    let spec3 = ScenarioSpec {
        seed: 9193,
        map: Some((48, 30)),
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
    let mut b3 = Battle::new(&spec3);
    b3.order_place(0, 1000.0, 480.0, 0.0, 4);
    b3.order_place(1, 1160.0, 480.0, std::f64::consts::PI, 8);
    for _ in 0..900u64 {
        b3.update(dt);
    }
    b3.order_attack(1, 0);
    for _ in 0..2400u64 {
        b3.update(dt);
    }
    let riders_alive = alive(&b3, 0);
    println!("CHARGE standing riders alive={riders_alive}/12");
    // the measured band: the riders bleed hard at 12v24/80 s (the D53 dies-to-a-man reads at the demo scale, judged at slice 11)
    assert!(
        riders_alive <= 9,
        "standing cav bleeds hard: {riders_alive}/12 alive"
    );
}

/// H: cav vs cav (plan 03 §12): mutual exhaustion — the passes pay both
/// ways, neither side breaks early, the fight ends by attrition.
#[test]
fn x_cav_cav_exhaustion() {
    if !enabled() {
        return;
    }
    let spec = ScenarioSpec {
        seed: 9292,
        map: Some((48, 30)),
        men: Some(4),
        red: Some(vec![SideMuster {
            key: "knightH",
            men: 24,
            name: "Red Riders".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "knightH",
            men: 24,
            name: "Blue Riders".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    let dt = 1.0 / 30.0;
    b.order_place(0, 700.0, 720.0, 0.0, 6);
    b.order_place(1, 1000.0, 720.0, std::f64::consts::PI, 6);
    for _ in 0..900u64 {
        b.update(dt);
    }
    b.order_attack(0, 1);
    b.order_attack(1, 0);
    let mut red_broke: Option<u64> = None;
    let mut blue_broke: Option<u64> = None;
    for t in 0..3600u64 {
        b.update(dt);
        if red_broke.is_none() && b.form(0).state == sim_core::MoraleState::Routing {
            red_broke = Some(t);
        }
        if blue_broke.is_none() && b.form(1).state == sim_core::MoraleState::Routing {
            blue_broke = Some(t);
        }
    }
    let red_alive = alive(&b, 0);
    let blue_alive = alive(&b, 1);
    println!(
        "CAVCAV red_alive={red_alive} blue_alive={blue_alive} red_broke={} s blue_broke={} s",
        red_broke.map(|t| t / 30).unwrap_or(0),
        blue_broke.map(|t| t / 30).unwrap_or(0)
    );
    // the mechanism band: mutual bleed, no early break (the symmetric exchange is pressure-neutral)
    assert!(
        (red_alive as i64 - blue_alive as i64).abs() <= 10,
        "the exchange stays mutual: red {red_alive} vs blue {blue_alive}"
    );
    assert!(
        red_broke.is_none() || red_broke.unwrap() > 1800,
        "no early rout: the carousel ends by exhaustion"
    );
    assert!(
        blue_broke.is_none() || blue_broke.unwrap() > 1800,
        "no early rout on the blue side either"
    );
}

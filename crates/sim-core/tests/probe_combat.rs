//! probe_combat.rs — SCRATCH (plan 04 slice 2): two env-gated state dumps — the 80v80 even grind's long arc (PROBE_MIRROR=1) and the 40v40 line-form state at +30 s past first contact (PROBE_COMBAT=1).
//! Run: PROBE_MIRROR=1 / PROBE_COMBAT=1 cargo test -p sim-core --test probe_combat -- --nocapture
//! Consumes: sim_core::battle (Battle, ScenarioSpec, MoraleState), sim_core::layout (SideMuster), sim_core::combat (press_cap).

use sim_core::battle::{Battle, MoraleState, ScenarioSpec};
use sim_core::layout::SideMuster;

#[test]
fn probe_mirror_arc() {
    if std::env::var("PROBE_MIRROR").as_deref() != Ok("1") {
        return;
    }
    let spec = ScenarioSpec {
        seed: 777,
        map: Some((75, 50)),
        men: Some(80),
        red: Some(vec![SideMuster {
            key: "pawnL",
            men: 80,
            name: "Left".to_string(),
        }]),
        blue: Some(vec![SideMuster {
            key: "pawnL",
            men: 80,
            name: "Right".to_string(),
        }]),
    };
    let mut b = Battle::new(&spec);
    b.order_attack(0, 1);
    b.order_attack(1, 0);
    let dt = 1.0 / 30.0;
    for t in 1..=7200u64 {
        b.update(dt);
        if t % 1800 == 0 {
            for fi in 0..b.core().formations.len() {
                let f = b.form(fi);
                let alive = f.members.iter().filter(|&&mi| !b.mem(mi).dead).count();
                let cap = sim_core::combat::press_cap(f.nominal, alive, 0);
                println!(
                    "t={:.0}s form{fi}: alive {alive} press {:.1} cap {:.1} state {:?}",
                    t as f64 / 30.0,
                    f.pressure,
                    cap,
                    f.state
                );
            }
        }
        let routed =
            b.form(0).state == MoraleState::Routing || b.form(1).state == MoraleState::Routing;
        let wiped = b.form(0).members.iter().all(|&mi| b.mem(mi).dead)
            || b.form(1).members.iter().all(|&mi| b.mem(mi).dead);
        if routed || wiped {
            println!(
                "resolved at tick {t} ({:.0} s): routed={routed} wiped={wiped}",
                t as f64 / 30.0
            );
            break;
        }
    }
}

/// SCRATCH (plan 04 slice 2): the 40v40 line-form state at +30 s past
/// first contact — per-man contact, slot targets and walkability.
#[test]
fn probe_line_state() {
    if std::env::var("PROBE_COMBAT").as_deref() != Ok("1") {
        return;
    }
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
    let mut contact_t = 0u64;
    for t in 1..=2400u64 {
        b.update(dt);
        let engaged = (0..b.core().formations.len())
            .any(|fi| b.form(fi).members.iter().any(|&mi| b.mem(mi).in_contact));
        if engaged {
            contact_t = t;
            break;
        }
    }
    for _ in 0..900 {
        b.update(dt);
    }
    println!(
        "contact at tick {contact_t} ({:.1} s), now {:.1} s",
        contact_t as f64 / 30.0,
        b.core().time
    );
    for fi in 0..b.core().formations.len() {
        let f = b.form(fi);
        println!(
            "form {fi}: anchor ({:.0},{:.0}) files {} contact {} dest {:?} attack {:?}",
            f.anchor_x, f.anchor_y, f.files, f.contact, f.dest, f.attack_target
        );
        let mut engaged = 0;
        for &mi in &f.members {
            let m = b.mem(mi);
            if m.dead {
                continue;
            }
            if m.in_contact {
                engaged += 1;
            }
            let s = if m.slot >= 0 && (m.slot as usize) < f.slots.len() {
                let s = &f.slots[m.slot as usize];
                let walkable =
                    sim_core::movement::line_walkable(&b.core().field, m.x, m.y, s.x, s.y, 0.0);
                format!("slot({:.0},{:.0}) walkable {}", s.x, s.y, walkable)
            } else {
                "slot(-)".to_string()
            };
            println!(
                "  m{mi}: pos({:.0},{:.0}) {} contact {} last_swing {:.1} fatigue {:.0}",
                m.x, m.y, s, m.in_contact, m.last_swing, m.fatigue
            );
        }
        println!("  engaged: {engaged}");
    }
    // the closest enemy pair
    let mut best = (f64::MAX, 0usize, 0usize);
    for i in 0..b.core().members.len() {
        let a = b.mem(i);
        if a.dead {
            continue;
        }
        for j in 0..b.core().members.len() {
            let c = b.mem(j);
            if c.dead || c.formation == a.formation {
                continue;
            }
            let d = ((a.x - c.x).powi(2) + (a.y - c.y).powi(2)).sqrt();
            if d < best.0 {
                best = (d, i, j);
            }
        }
    }
    println!(
        "closest enemy pair: {:.1} px (m{} vs m{})",
        best.0, best.1, best.2
    );
}

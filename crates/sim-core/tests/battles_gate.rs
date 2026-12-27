//! battles_gate.rs
//! Produces: the battle-scenarios gates (D46) — determinism with the AI rolls included, the interruption law, and the wide-field meeting bars behind RUN_FIELD=1.
//! Consumes: sim_core::ai (build_battle, BattleVariant), sim_core::battle::Battle.
use sim_core::ai::{self, BattleVariant};

/// the volume flag — the full-length meeting is the tiered leg (the battery
/// runs debug and the 2,560-man field is not cheap).
fn run_field() -> bool {
    std::env::var("RUN_FIELD").as_deref() == Ok("1")
}

/// one scripted march: the wide field raised, stepped, the end hash.
fn march(ticks: u64) -> String {
    let mut b = ai::build_battle(BattleVariant::SimpleMarch);
    for _ in 0..ticks {
        b.update(1.0 / 30.0);
    }
    b.trace_hash()
}

/// one random battle: the wide field raised with the brains armed, stepped.
fn random_battle(ticks: u64) -> (String, usize) {
    let mut b = ai::build_battle(BattleVariant::RandomBattle);
    for _ in 0..ticks {
        b.update(1.0 / 30.0);
    }
    let issued = (0..2)
        .filter_map(|a| b.core().ai[a].as_ref())
        .map(|brain| brain.orders_issued)
        .sum();
    (b.trace_hash(), issued)
}

#[test]
fn the_simple_march_is_deterministic() {
    let ticks = if run_field() { 1800 } else { 600 };
    let h1 = march(ticks);
    let h2 = march(ticks);
    assert_eq!(h1, h2, "same seed, same battle — the wide field included");
}

#[test]
fn the_random_battle_is_deterministic() {
    let (h1, n1) = random_battle(900);
    let (h2, n2) = random_battle(900);
    assert_eq!(h1, h2, "same seed, same orders at the same ticks");
    assert!(n1 >= 1, "blue's AI issued orders by tick 900: {}", n1);
    assert_eq!(n1, n2, "the order count is part of the battle");
}

#[test]
fn a_player_order_drops_reds_brain_and_blue_keeps_driving() {
    let mut b = ai::build_battle(BattleVariant::RandomBattle);
    for _ in 0..60 {
        b.update(1.0 / 30.0);
    }
    assert!(b.core().ai[0].is_some(), "red armed at load");
    assert!(b.core().ai[1].is_some(), "blue armed at load");
    // the player speaks — the interruption law (D46)
    b.order_move(0, 200.0, 900.0);
    assert!(b.core().ai[0].is_none(), "red's brain is dropped");
    assert!(b.core().ai[1].is_some(), "blue keeps driving");
    // blue's AI still lives past its first decision window (150–450 + 60)
    for _ in 0..900 {
        b.update(1.0 / 30.0);
    }
    let blue_orders = b.core().ai[1]
        .as_ref()
        .map(|brain| brain.orders_issued)
        .unwrap_or(0);
    assert!(blue_orders >= 1, "blue's AI issued orders: {}", blue_orders);
}

#[test]
fn the_meeting_bars_hold() {
    if !run_field() {
        return; // the full meeting is the tiered leg
    }
    let mut b = ai::build_battle(BattleVariant::SimpleMarch);
    let (mut peak_red, mut peak_blue) = (0.0f64, 0.0f64);
    let mut met = false;
    for _ in 0..1800u64 {
        b.update(1.0 / 30.0);
        for fi in 0..b.core().formations.len() {
            let f = b.form(fi);
            if f.removed || f.members.is_empty() {
                continue;
            }
            let fr = f.pressure / f.pressure_capacity.max(1.0);
            if fr > 0.0 {
                met = true;
            }
            if f.army == 0 {
                peak_red = peak_red.max(fr);
            } else {
                peak_blue = peak_blue.max(fr);
            }
        }
    }
    assert!(met, "the armies met: pressure was on");
    assert!(peak_red >= 0.9, "red's gauges engaged: {}", peak_red);
    assert!(peak_blue >= 0.9, "blue's gauges engaged: {}", peak_blue);
    let mut kings_alive = 0usize;
    let mut dead = 0usize;
    for fi in 0..b.core().formations.len() {
        let f = b.form(fi);
        if f.removed || f.members.is_empty() {
            continue;
        }
        if b.mem(f.members[0]).type_key == "king" {
            kings_alive += 1;
        }
    }
    for i in 0..b.core().members.len() {
        if b.mem(i).dead {
            dead += 1;
        }
    }
    assert_eq!(kings_alive, 2, "both kings stand at the window's end");
    // the pinned measured count (seed 31415926, 1800 ticks, the open field + the contact law) — the run is deterministic, so the count is exact (the press-course precedent)
    assert_eq!(
        dead, 115,
        "the pinned measured count (seed 31415926, 1800 ticks, the open field + the contact law)"
    );
    eprintln!(
        "MEETING dead {} peak_red {:.3} peak_blue {:.3}",
        dead, peak_red, peak_blue
    );
}

/// the drawn decisions are the seed's own — the head is pinned verbatim
/// (slice B's order-shape witness; blue's brain, army 1).
#[test]
fn the_order_shape_is_pinned_by_seed() {
    let mut b = ai::build_battle(BattleVariant::RandomBattle);
    for _ in 0..900 {
        b.update(1.0 / 30.0);
    }
    let head: Vec<(u64, usize, usize)> = b.core().ai[1]
        .as_ref()
        .expect("blue's brain")
        .decisions
        .iter()
        .take(2)
        .cloned()
        .collect();
    eprintln!("ORDER_SHAPE {:?}", head);
    // the measured draw (seed 31415926, 900 ticks): blue's bishopH attacks a pawn at 357, then a rook cohort at 641 — the seed's own sequence
    assert_eq!(
        head,
        [(357, 19, 13), (641, 19, 0)],
        "the drawn decisions are the seed's own"
    );
}

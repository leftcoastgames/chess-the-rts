//! battles_gate.rs
//! Produces: the battle-scenarios gates (D45) — determinism with the AI rolls included, the interruption law, and the wide-field meeting bars behind RUN_FIELD=1.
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
    // the engagement gate (pin 3) holds the whole window — the order count rides the hash, and it is zero until contact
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
    // the player speaks — the interruption law (D45)
    b.order_move(0, 200.0, 900.0);
    assert!(b.core().ai[0].is_none(), "red's brain is dropped");
    assert!(b.core().ai[1].is_some(), "blue keeps driving");
    // blue keeps driving under the engagement gate: the issues wait for contact (the synthetic leg's proof)
    for _ in 0..900 {
        b.update(1.0 / 30.0);
    }
    assert!(
        b.core().ai[1].is_some(),
        "blue's brain still drives under the gate"
    );
}

#[test]
fn the_meeting_bars_hold() {
    if !run_field() {
        return; // the full meeting is the tiered leg
    }
    let mut b = ai::build_battle(BattleVariant::SimpleMarch);
    for _ in 0..1800u64 {
        b.update(1.0 / 30.0);
    }
    let mut kings_alive = 0usize;
    let mut dead = 0usize;
    for fi in 0..b.core().formations.len() {
        let f = b.form(fi);
        if f.removed || f.members.is_empty() {
            continue;
        }
        if b.mem(f.members[0]).type_key == "kingH" {
            kings_alive += 1;
        }
    }
    for i in 0..b.core().members.len() {
        if b.mem(i).dead {
            dead += 1;
        }
    }
    assert_eq!(kings_alive, 2, "both kings stand at the window's end");
    // the gauge bars and the lethality pin no-op until combat system v2 (#45) — nothing feeds a gauge and nobody dies; the bars return when v2's morale feeds them
    eprintln!(
        "MEETING dead {} (the gauge bars and the lethality pin no-op — #45)",
        dead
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
    // the re-pinned draw: the gate holds the whole 900-tick window (the mirrors never touch inside 30 s)
    assert_eq!(head, vec![], "the gate held: no decisions before contact");
}

/// The gate opens (pin 3, plan 04 slice 8): with half the blue pawn cohorts
/// forced in contact (the formation-flag hook — the gates' mem_mut
/// precedent) at the brain's first decision tick, the brain draws and
/// issues — the seed's own post-contact sequence, measured synthetically.
#[test]
fn the_gate_opens_when_the_pawns_engage() {
    let mut b = ai::build_demo();
    let dt = 1.0 / 30.0;
    // march the clock to the tick BEFORE blue's first decision fires
    while b.core().ai[1]
        .as_ref()
        .expect("blue's brain")
        .next_decision_tick()
        > b.core().tick + 1
    {
        b.update(dt);
    }
    // half the blue pawn cohorts (24..28) stand in contact — the flag the gate reads, written between the ticks
    for fi in 24..28 {
        b.form_mut(fi).contact = true;
    }
    b.update(dt);
    let brain = b.core().ai[1].as_ref().expect("blue's brain");
    assert!(
        brain.orders_issued >= 1,
        "the gate opened: the brain issued"
    );
    let head: Vec<(u64, usize, usize)> = brain.decisions.iter().take(2).cloned().collect();
    eprintln!("OPEN_SHAPE {:?}", head);
    // the pinned draw (seed 31415926): the forced tick IS blue's first decision tick — the seed's own first decision, verbatim: the gate modulates when, never what
    assert_eq!(head, [(357, 19, 13)], "the seed's own post-contact draw");
}

/// The engagement gate holds (pin 3, plan 04 slice 8): blue's brain issues
/// NO reserve attacks before half the pawn cohorts have made contact —
/// sampled every tick across the window; the order-shape witness proves the
/// gate opens post-contact (its head lands).
#[test]
fn the_engagement_gate_holds_until_contact() {
    let mut b = ai::build_battle(BattleVariant::RandomBattle);
    let mut contact_t: Option<u64> = None;
    let mut issued_before_contact = 0usize;
    let mut issued_total = 0usize;
    for t in 0..900u64 {
        b.update(1.0 / 30.0);
        issued_total = (0..2)
            .filter_map(|a| b.core().ai[a].as_ref())
            .map(|brain| brain.orders_issued)
            .sum();
        if contact_t.is_none() {
            let touched = (0..b.core().formations.len()).any(|fi| {
                let f = b.form(fi);
                !f.removed
                    && !f.members.is_empty()
                    && b.mem(f.members[0]).type_key.starts_with("pawn")
                    && f.contact
            });
            if touched {
                contact_t = Some(t);
                issued_before_contact = issued_total;
            }
        }
    }
    eprintln!("GATE contact at {contact_t:?}, issued total {issued_total}");
    // the hold: nothing issued before the pawns touched — the whole window is the hold on this geometry (pinned)
    assert_eq!(
        issued_before_contact, 0,
        "no reserve attacks while the pawns stood apart (contact at {contact_t:?})"
    );
    if contact_t.is_none() {
        assert_eq!(
            issued_total, 0,
            "the gate held the whole window — the pawns never touched in 30 s"
        );
    }
}

/// The demo builder (plan 04 slice 8): blue armed with V2, red player-driven
/// from tick 0 — red stands in deployment with no orders; blue's pawns
/// carry attack orders on their mirrors and the blue reserve line is placed.
#[test]
fn the_demo_builder_arms_blue_and_leaves_red_free() {
    let b = ai::build_demo();
    assert!(b.core().ai[0].is_none(), "red is player-driven");
    assert!(b.core().ai[1].is_some(), "blue's brain is armed");
    // red: no orders anywhere
    for fi in 0..b.core().formations.len() {
        let f = b.form(fi);
        if f.removed || f.army != 0 {
            continue;
        }
        assert!(f.dest.is_none(), "red cohort {fi} has no march order");
        assert!(
            f.attack_target.is_none(),
            "red cohort {fi} has no attack order"
        );
    }
    // blue: the pawns (24..32) attack their mirrors (8..16)
    for fi in 24..32 {
        assert_eq!(
            b.form(fi).attack_target,
            Some(fi - 16),
            "blue pawn {fi} attacks its mirror"
        );
    }
    // the blue reserves stand placed behind the pawn front
    for fi in 16..24 {
        assert!(
            b.form(fi).dest.is_some(),
            "blue reserve {fi} placed behind the pawn front"
        );
    }
}

//! ai.rs
//! Produces: the battle scenarios' rudimentary AI (D45) — the per-side brains (variant, seeded ai_rng, decision cadence), the ai_phase the frame pipeline runs, and the two shipped variants: V1 the simple march and V2 the random battle.
//! Consumes: battle.rs (CoreState, ScenarioSpec, the accessors), lattice.rs (the inner order paths — the AI's own orders never trip the interruption law), rng.rs, sim-data (SCENARIOS).

use crate::battle::{Battle, CoreState, ScenarioSpec, form, mem};
use crate::rng::Mulberry32;
use bevy_ecs::world::World;
use sim_data::config::cfg;
use sim_data::tables;

/// the brain stream's salt — a brain seeds as `scenario.seed ^ AI_SEED_SALT`
/// (D45): the AI's draws never touch the battle's combat rng.
pub const AI_SEED_SALT: u32 = 0x1A11_5EED;

/// the shipped variants' ids, registry order (the bridge's battle_ids mirrors this verbatim).
pub const BATTLE_IDS: &[&str] = &["SIMPLE-MARCH", "RANDOM-BATTLE"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
/// The shipped variants: V1 the scripted swap, V2 the seeded reserve attacks.  V3 defers (D45).
pub enum BattleVariant {
    SimpleMarch,
    RandomBattle,
}

/// `id` → variant (the bridge's load_battle); unknown ids fall back to V1.
pub fn variant_from_id(id: &str) -> BattleVariant {
    match id {
        "RANDOM-BATTLE" => BattleVariant::RandomBattle,
        _ => BattleVariant::SimpleMarch,
    }
}

/// One side's brain — `CoreState.ai[army] == None` means player-driven or no AI asked: the phases no-op byte-identically (the neutrality law, D45).
pub struct AiBrain {
    pub variant: BattleVariant,
    pub army: usize,
    rng: Mulberry32,
    next_decision: u64,
    /// the orders this brain has issued (the smokes' counter witness)
    pub orders_issued: usize,
    /// the drawn decisions, in order: (tick, reserve fi, target fi) — the
    /// order-shape witness pins the head of this by seed (slice B)
    pub decisions: Vec<(u64, usize, usize)>,
}

impl AiBrain {
    /// arms a brain: the stream seeds off the scenario seed (D45); V2's first
    /// reserve decision lands 5–15 s in, V1 never decides (the orders are
    /// scripted at load).
    fn new(variant: BattleVariant, army: usize, seed: u32) -> Self {
        let mut rng = Mulberry32::new(seed ^ AI_SEED_SALT);
        let next_decision = match variant {
            BattleVariant::SimpleMarch => u64::MAX,
            BattleVariant::RandomBattle => 150 + rng.below(301) as u64,
        };
        Self {
            variant,
            army,
            rng,
            next_decision,
            orders_issued: 0,
            decisions: Vec::new(),
        }
    }
    /// The next tick the brain may decide at (the gates' read — the seed's cadence is pinned by the order-shape witness).
    pub fn next_decision_tick(&self) -> u64 {
        self.next_decision
    }
}

/// the wide field's Scenario (the ONE table's index 4 — key "5").
fn wide_field() -> &'static tables::Scenario {
    tables::SCENARIOS
        .iter()
        .find(|s| s.key == "5")
        .expect("the wide field in the ONE table")
}

/// Raise the wide field (D45) and arm both sides' brains; the variant's opening script issues through the inner order path (the AI's own orders never trip the interruption law).
pub fn build_battle(variant: BattleVariant) -> Battle {
    let scen = wide_field();
    let mut b = Battle::new(&ScenarioSpec {
        seed: scen.seed,
        map: Some((scen.map_cols, scen.map_rows)),
        men: Some(scen.men),
        red: None,
        blue: None,
    });
    let w = cfg::TILE as f64 * scen.map_cols as f64;
    let h = cfg::TILE as f64 * scen.map_rows as f64;
    let mut core = b
        .world
        .remove_resource::<CoreState>()
        .expect("core resource");
    let n = core.formations.len();
    // the muster is red 0..16 (back rank 0..8, pawns 8..16) then blue 16..32.
    match variant {
        BattleVariant::SimpleMarch => {
            // the swap: every cohort marches onto the 180° rotation of its own anchor — kings face kings, pawns cross pawns (the point-symmetric muster makes the rotation the exact counterpart slot).
            for fi in 0..n {
                let (ax, ay) = {
                    let f = form(&core, &b.world, fi);
                    (f.anchor_x, f.anchor_y)
                };
                Battle::order_move_inner(&mut core, &mut b.world, fi, w - ax, h - ay);
            }
        }
        BattleVariant::RandomBattle => {
            // V2's opening (plan 04 slice 8): the pawns take ATTACK orders on their mirrors (i ↔ i+16) — the chase lives and the mirrors fight; the eight reserves a side place a line behind their pawn front, facing the enemy.
            for fi in 8..16 {
                Battle::order_attack_inner(&mut core, &mut b.world, fi, fi + 16);
                Battle::order_attack_inner(&mut core, &mut b.world, fi + 16, fi);
            }
            for fi in 0..8 {
                let (rax, ray) = {
                    let f = form(&core, &b.world, fi);
                    (f.anchor_x, f.anchor_y)
                };
                Battle::order_place_inner(&mut core, &mut b.world, fi, rax - 260.0, ray, 0.0, 10);
                let (bax, bay) = {
                    let f = form(&core, &b.world, fi + 16);
                    (f.anchor_x, f.anchor_y)
                };
                Battle::order_place_inner(
                    &mut core,
                    &mut b.world,
                    fi + 16,
                    bax + 260.0,
                    bay,
                    std::f64::consts::PI,
                    10,
                );
            }
        }
    }
    let seed = core.seed;
    core.ai = [
        Some(AiBrain::new(variant, 0, seed)),
        Some(AiBrain::new(variant, 1, seed)),
    ];
    b.world.insert_resource(core);
    b
}

/// The combat demo's battle (plan 04 §6, slice 8): the wide field, blue
/// armed with V2's brain, red player-driven from tick 0 — red stands in
/// deployment with no orders; blue's opening issues for blue only (the
/// pawns attack their mirrors, the reserve line forms behind the pawn
/// front).  The interruption law is trivially satisfied: there is no red
/// brain to drop.
pub fn build_demo() -> Battle {
    let scen = wide_field();
    let mut b = Battle::new(&ScenarioSpec {
        seed: scen.seed,
        map: Some((scen.map_cols, scen.map_rows)),
        men: Some(scen.men),
        red: None,
        blue: None,
    });
    let mut core = b
        .world
        .remove_resource::<CoreState>()
        .expect("core resource");
    // blue's opening only: the blue pawns (24..32) attack their mirrors (8..16); the blue reserves (16..24) place a line behind their pawn front, facing the enemy
    for fi in 8..16 {
        Battle::order_attack_inner(&mut core, &mut b.world, fi + 16, fi);
    }
    for fi in 16..24 {
        let (bax, bay) = {
            let f = form(&core, &b.world, fi);
            (f.anchor_x, f.anchor_y)
        };
        Battle::order_place_inner(
            &mut core,
            &mut b.world,
            fi,
            bax + 260.0,
            bay,
            std::f64::consts::PI,
            10,
        );
    }
    let seed = core.seed;
    core.ai = [
        None,
        Some(AiBrain::new(BattleVariant::RandomBattle, 1, seed)),
    ];
    b.world.insert_resource(core);
    b
}

impl Battle {
    /// the frame pipeline's AI slot: the decisions run before the movement phases; None = no AI (the courses never arm one — the neutrality law).
    pub fn ai_phase(core: &mut CoreState, world: &mut World) {
        for army in 0..2 {
            let Some(brain) = core.ai[army].as_ref() else {
                continue;
            };
            if core.tick < brain.next_decision {
                continue;
            }
            if brain.variant == BattleVariant::RandomBattle {
                Self::random_battle_decide(core, world, army);
            }
        }
    }

    /// V2's draw: a random live reserve cohort attacks a random live enemy
    /// cohort; the next decision lands 5–15 s out.  Pin 3's engagement gate
    /// holds the door: no reserve attacks until half the side's pawn cohorts
    /// have any man in contact — a blocked decision reschedules without
    /// drawing (the salted stream stays clean).  The draws happen on the
    /// brain's borrow, the order issues after it drops (D45's contract).
    fn random_battle_decide(core: &mut CoreState, world: &mut World, army: usize) {
        let mine = live_reserves(core, world, army);
        let theirs = live_enemies(core, world, army);
        let pawns_engaged = {
            let (mut total, mut contacted) = (0usize, 0usize);
            for fi in 0..core.formations.len() {
                let f = form(core, world, fi);
                if f.removed || f.army != army || f.members.is_empty() {
                    continue;
                }
                let key = mem(core, world, f.members[0]).type_key;
                if key.starts_with("pawn") {
                    total += 1;
                    if f.contact {
                        contacted += 1;
                    }
                }
            }
            total > 0 && contacted * 2 >= total
        };
        let decision = {
            let Some(brain) = core.ai[army].as_mut() else {
                return;
            };
            if core.tick < brain.next_decision {
                return;
            }
            if mine.is_empty() || theirs.is_empty() || !pawns_engaged {
                brain.next_decision = core.tick + 150; // the gate holds (or nothing to order) — retry in 5 s, no draw
                None
            } else {
                let ri = brain.rng.below(mine.len() as u32) as usize;
                let ti = brain.rng.below(theirs.len() as u32) as usize;
                let gap = 150 + brain.rng.below(301) as u64;
                brain.next_decision = core.tick + gap;
                brain.orders_issued += 1;
                brain.decisions.push((core.tick, mine[ri], theirs[ti]));
                Some((mine[ri], theirs[ti]))
            }
        };
        if let Some((rfi, tfi)) = decision {
            Battle::order_attack_inner(core, world, rfi, tfi);
        }
    }
}

/// the live non-pawn cohorts of `army` (the reserves) in muster order.
fn live_reserves(core: &CoreState, world: &World, army: usize) -> Vec<usize> {
    let mut out = Vec::new();
    for fi in 0..core.formations.len() {
        let f = form(core, world, fi);
        if f.removed || f.army != army || f.members.is_empty() {
            continue;
        }
        let key = mem(core, world, f.members[0]).type_key;
        if !key.starts_with("pawn") {
            out.push(fi);
        }
    }
    out
}

/// the live cohorts of every army but `army`, in muster order.
fn live_enemies(core: &CoreState, world: &World, army: usize) -> Vec<usize> {
    let mut out = Vec::new();
    for fi in 0..core.formations.len() {
        let f = form(core, world, fi);
        if !f.removed && f.army != army && !f.members.is_empty() {
            out.push(fi);
        }
    }
    out
}

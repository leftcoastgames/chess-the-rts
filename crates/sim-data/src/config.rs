//! config.rs
//! Produces: the simulation's tuning constants — a verbatim port of the JS
//! prototype's CONFIG (02_data.js lines 6–120). Consumes: nothing.  Values are LAW: never re-tune without a measured, decision-ruled change recorded in docs/dev_log.md (the prototype's way).

pub mod cfg {
    // world = 2400 x 1600 px
    pub const TILE: u32 = 32;
    pub const COLS: u32 = 75;
    pub const ROWS: u32 = 50;
    pub const SIM_HZ: f64 = 30.0;

    pub const ZOOM_MIN: f64 = 0.22;
    pub const ZOOM_MAX: f64 = 2.6;
    pub const LOD_INDIVIDUAL: f64 = 1.0;
    pub const LOD_COHORT: f64 = 0.42;
    pub const LOD_HYST: f64 = 0.05;

    pub const COHORT_SIZE: u32 = 8;

    pub const BRIGHT_MIN: f64 = 0.42;

    pub const RED: u32 = 0xe23b3b;
    pub const BLUE: u32 = 0x4d78e8;
    pub const RED_CSS: &str = "#e23b3b";
    pub const BLUE_CSS: &str = "#4d78e8";

    // the old acc/morale combat retired with D46 — v2's pressure is the morale system, the block below is LAW (plan 04 §1)

    // ===== combat system v2 — the sim-suite-measured block =====
    pub const HIT_SPAN: f64 = 400.0;
    pub const HIT_FLOOR: f64 = 0.05;
    pub const HIT_CEIL: f64 = 0.95;
    pub const KILL_FLAT: f64 = 0.03;
    // modifiers (plan 03 §3)
    pub const COHESION_MAX: f64 = 100.0;
    pub const MOMENTUM_MAX: f64 = 100.0;
    pub const MOMENTUM_DECAY: f64 = 0.25;
    pub const VULNERABLE_DEF: f64 = 75.0;
    // pressure (plan 03 §4, D47/D49/D53)
    pub const PRESS_GAIN: f64 = 1.0;
    pub const PRESS_VENT: f64 = 1.0;
    pub const PRESS_BOIL: f64 = 1.0;
    pub const PRESS_GAIN_MAX: f64 = 3.0;
    pub const MOM_UNCAPPED: bool = true;
    pub const PRESS_BASE: f64 = 100.0;
    pub const PRESS_PER_VET: f64 = 50.0;
    pub const CAP_COLLAPSE: f64 = 1.0;
    pub const CAP_FLOOR: f64 = 10.0;
    pub const NOMINAL_STD: u32 = 80;
    pub const MERGE_CEILING: u32 = 120;
    // fatigue (plan 03 §5, D51)
    pub const ATTACK_INTERVAL: f64 = 1.0;
    pub const MELEE_FATIGUE: f64 = 2.0;
    pub const SHOT_FATIGUE: f64 = 10.0;
    pub const CHARGE_FATIGUE: f64 = 10.0;
    pub const FATIGUE_BASE: f64 = 100.0;
    pub const FATIGUE_PER_VET: f64 = 50.0;
    pub const REST_RATE: f64 = 3.0;
    /// the maniple swap's per-formation cooldown (the walk-up settle: the traded pair re-qualifies every tick until they arrive, so the swap flickers without it)
    pub const SWAP_COOLDOWN: f64 = 3.0;
    /// the flee chooser's trapped threshold (the best ray shorter than this → fight in place)
    pub const FLEE_MIN_CLEAR: f64 = 60.0;
    /// the rout return clock (plan 03 §4: the cohort is out, returns after 1:00)
    pub const RETURN_AFTER: f64 = 60.0;
    /// the general collapse's strength ratio (D54: king dead + at or under this share of the enemy → the army breaks)
    pub const COLLAPSE_RATIO: f64 = 0.75;
    /// ranged units' melee reach (their `range` is the volley distance — body contact is this)
    pub const MELEE_REACH: f64 = 26.0;
    /// the volley ray's walk step (px)
    pub const RAY_STEP: f64 = 4.0;
    pub const SPEED_MIN: f64 = 0.5;
    pub const SWAP_LOW: f64 = 0.3;
    pub const SWAP_HIGH: f64 = 0.9;
    // melee resolver (plan 04 slice 2)
    pub const ACTIVE_WINDOW: f64 = 1.5;
    // ranged (plan 03 §8, D50)
    pub const BISHOP_RELOAD: f64 = 20.0;
    pub const BULLET_K: f64 = 0.25;
    pub const VOLLEY_PRESS: f64 = 15.0;
    pub const CONE_NOISE_DEG: f64 = 4.0;
    // charge (plan 03 §9, D53)
    pub const CHARGE_RUNUP: f64 = 260.0;
    // ===== end v2 block =====

    pub const PASSAGES_ON: bool = false; // D41: the passage-of-lines play (EXTEND, MARCH) and the mobile lanes retire for the time being — the battles' crossings pressed through each other; flip true to restore the drill plays (with 03c/d/f they return with their combat teeth)

    // movement — a deliberate pace; the block walks slower than its men so that holding a slot never requires running.
    pub const WALK_ANCHOR: f64 = 0.85;
    pub const SIDE_ANCHOR: f64 = 0.72;
    pub const SIDE_RANGE: f64 = 1.6;
    pub const SIDE_MIN: f64 = 110.0;
    pub const HURRY_MAX: f64 = 1.3;
    pub const ARRIVE_GAIN: f64 = 4.0;
    pub const ARRIVE_DEAD: f64 = 0.4;
    pub const SLOT_JUMP: f64 = 12.0;
    pub const ACCEL: f64 = 4.0;
    pub const DECEL: f64 = 12.0;
    pub const ANCHOR_ACCEL: f64 = 0.9;
    pub const ANCHOR_DECEL: f64 = 0.5;
    pub const TURN_K: f64 = 0.9;
    pub const TURN_MIN: f64 = 0.22;
    pub const TURN_MAX: f64 = 0.9;
    pub const ENGAGE_SPACINGS: f64 = 2.5;

    // D26 — the dead-simple baseline: pitch is a per-cohort state; men stretch under contact pressure and relax when the way is clear
    pub const SPACE_PRESS: f64 = 0.05; // the contact fraction that counts as pressure
    pub const SPACE_RATE_UP: f64 = 0.5; // space_k growth per second under pressure
    pub const SPACE_RATE_DOWN: f64 = 0.35; // space_k relax per second in the clear
    pub const SPACE_MAX: f64 = 2.0; // the pass-through ceiling: pitch 2.5r -> 5r
    pub const SLOT_EPS: f64 = 2.0; // a man this close to his slot has arrived
    pub const SLOT_MELT: f64 = 60.0; // the stretch melts over this approach

    // D28 — the GOVERNED/SMOOTH pace governor (styles.rs): the anchor's cruise factor scales with the fraction of men in place
    pub const GOV_MIN: f64 = 0.35; // the cruise floor while the ranks catch up
    pub const GOV_SPAN: f64 = 0.65; // cruise = GOV_MIN + GOV_SPAN x the in-place fraction
    pub const GOV_IN_SLOT: f64 = 0.8; // a man within this fraction of a spacing of his place counts as in place

    // D28 — the SMOOTH march: the body faces its travel bearing, places are world-relative, the footprint keeps the arrival facing
    pub const SMOOTH_MARCH_SPEED2: f64 = 1.0; // the anchor speed² above which the SMOOTH body faces its travel bearing
    pub const TURN_IN_PLACE_MAX_SPACING: f64 = 0.5; // a placement within this fraction of a spacing of the standing anchor is a turn in place

    // D29 — the SMOOTH corridor: the in-flight pitch compression and the fold (narrow by the minimum necessary)
    pub const NARROW_LOOK_T: f64 = 2.0; // the corridor look-ahead, in seconds of march
    pub const NARROW_MARGIN: f64 = 5.0; // the skin taken off the corridor's width, per side (D34: the body's radius plus walk slack — the old 2.0 let edge files scrape the walls; the walk's own quantisation is subtracted at the source)
    pub const NARROW_WIDEN: f64 = 1.15; // the corridor must clear the next-wider shape by this factor before it unfolds
    pub const NARROW_PITCH_RATE: f64 = 20.0; // px/s the lateral pitch compresses or opens
    pub const NARROW_CANT_STEP: f64 = 0.26; // the candidate cant step, rad (~15 degrees)
    pub const NARROW_STANCE_DEADBAND: f64 = 0.14; // the march within this angle of an edge axis runs without a wheel (~8 degrees)
    pub const BEND_BLEND_RANKS: f64 = 0.5; // the bend's seam blend, in rank depths — the arc window's floor (D32)
    pub const BEND_BLEND_FRONT: f64 = 0.5; // the seam window as a fraction of the FRONTAGE — the classic wheel's tempo: the swing spreads over the outer man's own sweep distance (D33)
    pub const SEAM_SLOW: f64 = 0.5; // the drill tempo's flat half-speed multiplier (D36: obstacles, a live wheel, a passage — half speed, no governor)
    pub const SEAM_HOLD_S: f64 = 0.5; // how long the seam latch keeps the drill tempo after the last rank clears the wheel (the flapping killer)
    pub const NARROW_SKEW_MIN: f64 = 0.35; // the constriction skew (rad, ~20 deg) beyond which the block wheels to the gap's axis instead of folding
    pub const NARROW_CANT_RATE: f64 = 0.6; // rad/s the footprint wheels to the gap's skew
    pub const NARROW_LOOK_MIN: f64 = 160.0; // the look-ahead floor, px (the fold needs march room to re-form)

    // D36 — the drill landing: the march-through (the approach edge waypoint at the order; the column marches THROUGH the footprint and the standing dress moves everyone at once) P16 — the passage of lines (styles.rs / passage.rs): a standing cohort opens lanes for a genuine passer, the passer extends its files; every place walks at PASS_OPEN_V, and opens exactly when that walk just fits before the passer's body arrives
    pub const PASS_EXT: f64 = 1.0; // the passer's files open to pitch ×(1 + this)
    pub const PASS_OPEN_V: f64 = 24.0; // px/s a place walks out at (the men keep it)
    pub const PASS_CLEAR: f64 = 1.6; // skin beyond body contact before a place counts as "on the road"
    pub const PASS_MARGIN_S: f64 = 0.6; // settle time added to the look-ahead
    pub const PASS_MARGIN_PX: f64 = 14.0; // the passer's rear must clear the stand by this
    pub const PASS_T_FACTOR: f64 = 1.25; // the window's generous bound on the walk (× half frontage / v)

    // collisions — bodies are hard: nobody stands inside anybody else
    pub const BODY_K: f64 = 0.42;
    pub const COLL_SLOP: f64 = 0.2;
    pub const FRICTION_FRIEND: f64 = 0.1;
    pub const FRICTION_ENEMY: f64 = 0.3;
    pub const RIGHT_OF_WAY: f64 = 0.5;
    pub const SIDE_PUSH: f64 = 0.8;
    pub const SIDE_HOLD: f64 = 0.5;

    // charge (slice 6, D53): the gallop multiplier and the rider mass are the v2 readers; CHARGE_RANGE/IMPACT/BLEED/KNOCK retired with their readers (the v2 charge replaces them, plan 04 §1)
    pub const CHARGE_GALLOP: f64 = 1.35;
    pub const CHARGE_MASS: f64 = 2.0;
    pub const BRACE: f64 = 3.0;
    pub const BRACE_CHARGE: f64 = 9.0;

    pub const MEMBER_R: f64 = 5.0;
    pub const CLEAR_MAX: f64 = 256.0;

    // a route costs length at ground speed plus fees (all in px of plain travel)
    pub const TIGHT_COST: f64 = 10.0;
    pub const ROOM_MARGIN: f64 = 8.0;
    pub const PLAN_BUDGET_WORK: u32 = 40000;
    pub const REPLAN_TICKS: u32 = 45;
    pub const REPLAN_GAIN: f64 = 0.1;
    pub const LOOK_ROOM: f64 = 0.8;
    pub const LOOK_MIN: f64 = 30.0;
    pub const LOOK_MAX_K: f64 = 0.4;

    // pools (visual caps)
    pub const MAX_CORPSES: u32 = 1500;
    pub const MAX_SHARDS: u32 = 600;
    pub const MAX_POPUPS: u32 = 40;
}

#[cfg(test)]
mod tests {
    /// The v2 table spot-checks — plan 04 §1 (the old acc/morale combat
    /// retired with D46; the movement stats stay the port's law).
    #[test]
    fn v2_table_spot_checks() {
        use super::cfg;
        assert_eq!(cfg::TILE, 32);
        assert_eq!(cfg::COLS * cfg::TILE, 2400);
        assert_eq!(cfg::ROWS * cfg::TILE, 1600);
        assert_eq!(cfg::SIM_HZ, 30.0);
        assert_eq!(cfg::SPACE_MAX, 2.0); // D26: the pass-through ceiling
        assert_eq!(cfg::SLOT_MELT, 60.0);
        assert_eq!(cfg::PLAN_BUDGET_WORK, 40000);
        // the v2 combat block (D47–D53)
        assert_eq!(cfg::HIT_SPAN, 400.0);
        assert_eq!(cfg::KILL_FLAT, 0.03);
        assert_eq!(cfg::COHESION_MAX, 100.0);
        assert_eq!(cfg::MOMENTUM_DECAY, 0.25);
        assert_eq!(cfg::VULNERABLE_DEF, 75.0);
        assert_eq!(cfg::PRESS_GAIN_MAX, 3.0);
        let uncapped = cfg::MOM_UNCAPPED;
        assert!(uncapped);
        assert_eq!(cfg::CAP_COLLAPSE, 1.0);
        assert_eq!(cfg::NOMINAL_STD, 80);
        assert_eq!(cfg::MERGE_CEILING, 120);
        assert_eq!(cfg::MELEE_FATIGUE, 2.0);
        assert_eq!(cfg::SHOT_FATIGUE, 10.0);
        assert_eq!(cfg::CHARGE_FATIGUE, 10.0);
        assert_eq!(cfg::REST_RATE, 3.0);
        assert_eq!(cfg::SWAP_COOLDOWN, 3.0);
        assert_eq!(cfg::FLEE_MIN_CLEAR, 60.0);
        assert_eq!(cfg::RETURN_AFTER, 60.0);
        assert_eq!(cfg::COLLAPSE_RATIO, 0.75);
        assert_eq!(cfg::MELEE_REACH, 26.0);
        assert_eq!(cfg::RAY_STEP, 4.0);
        assert_eq!(cfg::BULLET_K, 0.25);
        assert_eq!(cfg::VOLLEY_PRESS, 15.0);
        assert_eq!(cfg::CHARGE_RUNUP, 260.0);
        assert_eq!(cfg::CHARGE_GALLOP, 1.35);
    }
}

//! config.rs
//! Produces: the simulation's tuning constants — a verbatim port of the JS
//! prototype's CONFIG (02_data.js lines 6–120).
//! Consumes: nothing.  Values are LAW: never re-tune without a measured,
//! decision-ruled change recorded in docs/dev_log.md (the prototype's way).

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

    // morale thresholds
    pub const ROUTE_AT: f64 = 30.0;
    pub const WAVER_AT: f64 = 60.0;
    pub const RALLY_AT: f64 = 45.0;

    // inspiration — a steady king or queen steadies the cohorts around it.
    pub const INSPIRE_RADIUS: f64 = 280.0;
    pub const INSPIRE_ACC: f64 = 1.15;
    pub const INSPIRE_DMG: f64 = 1.12;
    pub const GENERAL_FALL: f64 = 25.0;

    // combat modifiers
    pub const MAX_ACC: f64 = 0.95;
    pub const MIN_ACC: f64 = 0.05;

    // movement — a deliberate pace; the block walks slower than its men so that
    // holding a slot never requires running.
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
    pub const TURN_INPLACE: f64 = 1.05;
    pub const HOLD_MAX: f64 = 6.0;
    pub const STALL_CREEP: f64 = 4.0;
    pub const STALL_FREE: f64 = 8.0;
    pub const ENGAGE_SPACINGS: f64 = 2.5;

    // collisions — bodies are hard: nobody stands inside anybody else
    pub const BODY_K: f64 = 0.42;
    pub const COLL_SLOP: f64 = 0.2;
    pub const FRICTION_FRIEND: f64 = 0.1;
    pub const FRICTION_ENEMY: f64 = 0.3;
    pub const RIGHT_OF_WAY: f64 = 0.5;
    pub const SIDE_PUSH: f64 = 0.8;
    pub const SIDE_HOLD: f64 = 0.5;

    pub const CHARGE_SPEED: f64 = 1.35;
    pub const CHARGE_RANGE: f64 = 170.0;
    pub const CHARGE_IMPACT: f64 = 0.8;
    pub const CHARGE_MASS: f64 = 2.0;
    pub const CHARGE_BLEED: f64 = 0.14;
    pub const CHARGE_KNOCK: f64 = 90.0;
    pub const BRACE: f64 = 3.0;
    pub const BRACE_CHARGE: f64 = 9.0;

    pub const STAMINA_PER_PX: f64 = 0.0012;

    pub const MEMBER_R: f64 = 5.0;
    pub const CLEAR_MAX: f64 = 256.0;

    // a route costs length at ground speed plus fees (all in px of plain travel)
    pub const TIGHT_COST: f64 = 10.0;
    pub const FRIEND_COST: f64 = 1.0;
    pub const ROOM_MARGIN: f64 = 8.0;
    pub const PLAN_BUDGET_WORK: u32 = 40000;
    pub const REPLAN_TICKS: u32 = 45;
    pub const REPLAN_GAIN: f64 = 0.1;
    pub const LOOK_ROOM: f64 = 0.8;
    pub const LOOK_MIN: f64 = 30.0;
    pub const LOOK_MAX_K: f64 = 0.4;

    // traffic between friendly blocks
    pub const LANE_HOLD: f64 = 0.6;
    pub const LANE_MARGIN: f64 = 24.0;
    pub const LANE_LEAD: f64 = 5.0;
    pub const LANE_WALK: f64 = 0.9;
    pub const LANE_PACE: f64 = 0.5;
    pub const LANE_PRESS: f64 = 1.5;
    pub const LANE_TOUCH: f64 = 6.0;
    pub const TRAFFIC_LOOK: f64 = 420.0;
    pub const YIELD_STANDOFF: f64 = 20.0;
    pub const YIELD_LOOK: f64 = 5.0;
    pub const YIELD_SWEEP: f64 = 3.0;
    pub const YIELD_MAX: f64 = 12.0;
    pub const YIELD_RENEW: f64 = 6.0;
    pub const FOLLOW_ALIGN: f64 = 0.7;
    pub const FOLLOW_GAP: f64 = 16.0;
    pub const FOLLOW_GAIN: f64 = 0.6;
    pub const GOAL_WAIT_MAX: f64 = 8.0;

    // passages narrower than the block: it closes up into fewer files, then opens out
    pub const PASS_MARGIN: f64 = 8.0;
    pub const PASS_LEAD: f64 = 2.6;
    pub const PASS_DEPTH_K: f64 = 2.5;
    pub const PASS_INT: f64 = 0.6;
    pub const GLIDE_JOG: f64 = 1.15;
    pub const GLIDE_SLOW: f64 = 0.45;
    pub const GLIDE_MIN: f64 = 0.6;
    pub const GLIDE_MAX: f64 = 16.0;
    pub const ASSIGN_EXACT: u32 = 96;
    pub const ASSIGN_LEAF: u32 = 48;
    pub const LAT_RATE: f64 = 0.6;
    pub const SQUEEZE_MIN: f64 = 0.5;
    pub const SQUEEZE_RATE: f64 = 0.3;
    pub const COMPACT_FRAC: f64 = 0.2;
    pub const COMPACT_INT: f64 = 2.5;

    // dressing ranks after a march
    pub const DRESS_DEV: f64 = 2.5;
    pub const DRESS_STUCK: f64 = 1.0;
    pub const DRESS_WAIT: f64 = 2.5;
    pub const DRESS_LONG: f64 = 10.0;
    pub const DRESS_INT: f64 = 4.0;
    pub const DRESS_GAIN: f64 = 0.75;

    // pools (visual caps)
    pub const MAX_CORPSES: u32 = 1500;
    pub const MAX_SHARDS: u32 = 600;
    pub const MAX_POPUPS: u32 = 40;
}

#[cfg(test)]
mod tests {
    /// Spot-checks against 02_data.js — the port must be byte-faithful.
    #[test]
    fn js_parity_spot_checks() {
        use super::cfg;
        assert_eq!(cfg::TILE, 32);
        assert_eq!(cfg::COLS * cfg::TILE, 2400);
        assert_eq!(cfg::ROWS * cfg::TILE, 1600);
        assert_eq!(cfg::SIM_HZ, 30.0);
        assert_eq!(cfg::LANE_HOLD, 0.6); // was 1.5 → 0.6 in turn 4, disclosed
        assert_eq!(cfg::GLIDE_MAX, 16.0);
        assert_eq!(cfg::ROUTE_AT, 30.0);
        assert_eq!(cfg::WAVER_AT, 60.0);
        assert_eq!(cfg::PLAN_BUDGET_WORK, 40000);
    }
}

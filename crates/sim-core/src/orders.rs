//! orders.rs
//! Produces: the marching-orders read (D34; D38 the reactive vocabulary) — the drill command lines a formation is executing right now, composed from live state (the march, the reactive maneuver, the passage, the turn-in, the dress); pure read, no writes, no state — the view draws them along the block's top edge.
//! Consumes: battle.rs (the Formation's live fields), styles.rs (the shared turn-in window), sim-data (cfg).
use crate::battle::{Battle, form};
use sim_data::config::cfg;
impl Battle {
    /// the drill commands currently being executed, primary first (a composed
    /// movement — a passage WHILE reforming — shows both, one on top of the
    /// other)
    pub fn march_orders(&self, fi: usize) -> Vec<&'static str> {
        let (core, world) = (self.core(), &self.world);
        let f = form(core, world, fi);
        if f.removed || f.members.is_empty() {
            return Vec::new();
        }
        // the stand opens its lanes for a crossing passer (P16) — that overrides the halt: the cohort is executing an order even standing
        if f.dest.is_none() && f.pass_k > 0.05 {
            return vec!["OPEN RANKS, MARCH"];
        }
        let Some(goal) = f.dest else {
            return vec!["COMPANY, HALT"];
        };
        let (ax, ay) = (f.anchor_x, f.anchor_y);
        let d_goal = ((ax - goal.0).powi(2) + (ay - goal.1).powi(2)).sqrt();
        let speed2 = f.avx * f.avx + f.avy * f.avy;
        let in_window = Self::in_turn_in_window(core, world, fi);
        // PRIMARY: the drill-book precedence — the deploy, the passage, the reactive maneuver, the dress, the wait, the march
        let mut lines: Vec<&'static str> = Vec::new();
        if f.pass_k > 0.05 || f.lane_k > 0.05 {
            // the passer's files open for a passage of lines (P16)
            lines.push("EXTEND, MARCH");
            return lines;
        }
        if in_window {
            // D36 the march-through: the final leg runs the column through the destination footprint (the approach edge) — the deploy (P11)
            lines.push("FORWARD INTO LINE, MARCH");
            return lines;
        }
        // landed (or landing): the arrival dress while the men find their places
        if d_goal <= f.spacing {
            lines.push("DRESS RIGHT, DRESS");
            return lines;
        }
        // D38 THE REACTIVE MARCH: a man is waiting at a wall, following the middle, or queued behind the block — the formation is executing the reactive maneuver (the wheel's own uniform cant is part of the march, never named)
        if f._reacting {
            lines.push("REFORM, MARCH");
            return lines;
        }
        // on the march but standing this tick: the planning pause or a goal-wait — the block marks time
        if speed2 < cfg::SMOOTH_MARCH_SPEED2 {
            lines.push("MARK TIME, MARCH");
            return lines;
        }
        lines.push("QUICK TIME, MARCH");
        lines
    }
}

//! battle.rs
//! Produces: the faithful reference core — Battle, Formation, Member — plain
//! ordered structs mirroring 03_sim.js / 03b_battle.js 1:1, so the trace-parity discipline holds (insertion order is load-bearing).  Lattice methods live in lattice.rs, course builders in courses.rs, the 02e merge/split beside the muster below. Consumes: field.rs, terrain.rs, layout.rs, rng.rs, sim-data.

#![allow(dead_code)] // fields the later slices (01b–01f) consume
#![allow(clippy::too_many_arguments)] // the port keeps the JS constructors' arity

use crate::field::Field;
use crate::grid::SpatialGrid;
use crate::layout::{DeployBlock, SideMuster, deploy_layout};
use crate::rng::Mulberry32;
use crate::routes::{LastPlan, PlanOutcome};
use crate::styles::Style;
use crate::terrain::{build_clearance, gen_terrain};

use bevy_ecs::change_detection::Mut;
use bevy_ecs::component::Component;
use bevy_ecs::entity::Entity;
use bevy_ecs::query::QueryState;
use bevy_ecs::resource::Resource;
use bevy_ecs::schedule::{Schedule, SingleThreadedExecutor};
use bevy_ecs::world::World;
use sim_data::config::cfg;
use sim_data::tables;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// The morale ladder (03_sim): steady → wavering → routing — the cards'
/// state labels and the plan-03 behaviour gates.
pub enum MoraleState {
    Steady,
    Wavering,
    Routing,
}

/// The cavalry charge's formation phase (plan 04 slice 6): Hold before a
/// charge is raised or after it ends, RunUp walking to the standoff (the
/// arrival zeroes the momentum purse), Pass galloping through the target
/// block, Pursue running a broken target down.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChargePhase {
    Hold,
    RunUp,
    Pass,
    Pursue,
}

/// One place of the lattice (03_sim.js `this.slots[i]`).
#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub x: f64,
    pub y: f64,
    pub px: f64,
    pub py: f64,
    pub pt: f64,
    pub vx: f64,
    pub vy: f64,
}

/// One soldier — 03_sim.js Member ctor, field for field.  Each soldier is its
/// own bevy Entity (D10.1); the component holds the whole 03b field set until
/// the measured hot/cold split lands (plan 02a-1b, D13-gated).
#[derive(Component, Clone)]
pub struct Member {
    pub id: u32,
    pub type_key: &'static str,
    pub speed: f64,
    /// v2 fatigue (plan 03 §5): attacks drain it, REST_RATE restores it only
    /// while the whole cohort is out of contact; the speed curve reads f/cap
    pub fatigue: f64,
    /// the fatigue ceiling by veterancy (100 + 50/vet tier)
    pub fatigue_cap: f64,
    /// momentum blows landed since the last full run-up (−25% of max each)
    pub blows: u32,
    /// an enemy stood within melee reach this tick (the attack + rest gates)
    pub in_contact: bool,
    /// the last time this man swung — the resolver's pin window reads it
    pub last_swing: f64,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub kills: u32,
    pub vet: u32,
    /// index into Battle::formations (JS `f`)
    pub formation: usize,
    pub slot: i32,
    pub target: Option<usize>, // plan 03
    pub cd: f64,
    /// the volley clock (plan 04 slice 5): the barrel loads at this time
    pub reload_t: f64,
    pub acquire_off: u32,
    pub charging: bool,
    pub flash_t: f64,
    pub moved: bool,
    pub dead: bool,
    pub r: f64,
    pub dev: f64,
    pub dev_fore: f64,
    /// D43 the physical cohesion law: this man's own spacing quality — 100 at
    /// perfect neighbor pitch, falling as allies sit too far or too close.  The
    /// to-hit reads it (the broken flank fights worse); the formation's
    /// cohesion is the men's mean.
    pub coh: f64,
    pub stuck_t: f64,
    pub detouring: f64,
    pub pressure_t: f64,
    pub push_t: f64,
    /// D26: friend-contact marker (any friend overlap this pass; decays
    /// 0.2 s) — the stretch pressure's input
    pub contact_t: f64,
    /// D26: marks a press involving a formation with a live order (decays
    /// 0.2 s) — only this widens a stationary cohort (two standers pressing
    /// each other never trigger widening)
    pub mover_t: f64,
    pub dvx: f64,
    pub dvy: f64,
    pub side_x: f64,
    pub side_y: f64,
    pub side_t: f64,
    pub avoid_side: f64,
    pub avoid_t: f64,
    pub wall_t: f64,
    /// JS `fled` — undefined until a routing man exits the field
    pub fled: Option<bool>,
    // ---- contact-pass bookkeeping (resolveContacts) ----
    /// JS `_partWith` — the pusher this member agreed to part for
    pub part_with: Option<u32>,
    /// JS `_partS` — the fixed side for dead-on pairs
    pub part_s: Option<f64>,
    // ---- charge bookkeeping (the v2 charge: `charging` above + the run-up's effective px — plan 04 slice 6) ----
    pub charge_dist: f64,
    // ---- stuck checkpoints (integrate) ----
    /// JS `_hT` — next checkpoint time
    pub h_t: Option<f64>,
    /// JS `_hFlip` — which checkpoint pair is current
    /// JS `_hFlip` — undefined until the first checkpoint (Option: null in dumps)
    pub h_flip: Option<bool>,
    pub hx: Option<f64>,
    pub hy: Option<f64>,
    pub hx2: Option<f64>,
    pub hy2: Option<f64>,
}

impl Member {
    /// A fresh member of the given type at (x, y) — the muster unit.
    pub fn new(type_key: &'static str, x: f64, y: f64, id: u32) -> Self {
        let t = tables::unit(type_key);
        Self {
            id,
            type_key,
            speed: t.speed,
            fatigue: cfg::FATIGUE_BASE,
            fatigue_cap: cfg::FATIGUE_BASE,
            blows: 0,
            in_contact: false,
            last_swing: -10.0,
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            kills: 0,
            vet: 0,
            formation: 0,
            slot: 0,
            target: None,
            // JS: Math.random()*0.5 / ((Math.random()*6)|0) — unseeded there; the seeded ruling lands with plan 03 (movement never reads these)
            cd: 0.0,
            reload_t: 0.0,
            acquire_off: 0,
            charging: false,
            flash_t: 0.0,
            moved: false,
            dead: false,
            r: t.spacing * cfg::BODY_K,
            dev: 0.0,
            dev_fore: 0.0,
            coh: 100.0,
            stuck_t: 0.0,
            detouring: 0.0,
            pressure_t: 0.0,
            push_t: 0.0,
            contact_t: 0.0,
            mover_t: 0.0,
            dvx: 0.0,
            dvy: 0.0,
            side_x: 0.0,
            side_y: 0.0,
            side_t: 0.0,
            avoid_side: 0.0,
            avoid_t: 0.0,
            wall_t: 0.0,
            fled: None,
            part_with: None,
            part_s: None,
            charge_dist: 0.0,
            h_t: None,
            h_flip: None,
            hx: None,
            hy: None,
            hx2: None,
            hy2: None,
        }
    }
}

/// A formation — a rigid body: an anchor pose and a fixed slot lattice hanging
/// off it (03_sim.js Formation ctor + every field the movement systems touch).
/// One bevy Entity per cohort (D10.1): the formation is the command-level
/// entity the player interfaces with; its men are simulation-internal.
#[allow(dead_code)] // fields the later slices consume; the lint returns per slice
#[derive(Clone, Component)]
pub struct Formation {
    pub id: u32,
    pub army: usize,
    pub name: String,
    /// the per-cohort colour id — the view jitters the army hue within its
    /// range by this (D21: adjacent cohorts read apart).  Serializer-EXCLUDED
    /// (the frozen h2 shape never carries it); set to the formation index at
    /// muster, copied by merges / redrawn by splits in 02e.
    pub color_id: u32,
    pub anchor_x: f64,
    pub anchor_y: f64,
    pub facing: f64,
    /// D28 SMOOTH: the slot lattice's orientation (the footprint) — during a march the body facing follows the travel bearing while the footprint keeps the arrival facing; equal to `facing` for every other style
    pub lat_facing: f64,
    pub avx: f64,
    pub avy: f64,
    pub dest: Option<(f64, f64)>,
    /// the ordered destination lattice (D24): the slots as issued, in
    /// absolute sim coords — the frozen final answer the view draws from the
    /// order until the arrival wheel completes (recomputing it from the
    /// moving body's slots is what snapped the preview at arrival)
    pub dest_slots: Option<Vec<(f64, f64)>>,
    /// the anchor the destination lattice was recorded against (the arrow's
    /// in-front base; survives the arrival snap so the wheel keeps the read)
    pub dest_anchor: Option<(f64, f64)>,
    pub attack_target: Option<usize>, // plan 03
    /// the charge's phase (plan 04 slice 6) — cav only: the doctrine in
    /// charge.rs writes it from the anchor's attack block, the movement pass
    /// reads it for the gallop, the blow reads `charging` for the shock law
    pub charge_phase: ChargePhase,
    /// the whole-block widening (D26): 1.0 = close order, up to SPACE_MAX
    /// under friend pressure — in flight, or stationary under a mover's press
    pub space_k: f64,
    /// D27 DRILL style: the open-ranks ramp, 0 (closed) → 1 (open).  Rises
    /// while a genuine passer contests the cohort in flight; decays after —
    /// the ranks close as a march, never a snap.
    pub drill_k: f64,
    /// P16 passage of lines: the opening ramp, 0 (closed) → 1 (open).  A
    /// stand's places walk out along it; a passer's files open along it.
    pub pass_k: f64,
    /// D29 SMOOTH: the mobile stand's lane ramp — a mover yielding to a
    /// faster mover opens lanes along it (the extension keeps pass_k; a
    /// mover holds both roles at once without the ramps fighting).
    pub lane_k: f64,
    /// the latched passage plan (the road's bands) — set the tick a stand
    /// begins to open, kept while it closes, then dropped.
    pub pass_frame: Option<crate::passage::PassFrame>,
    /// frontage — persistent, set at muster or by an explicit placement
    pub files: u32,
    /// D29 SMOOTH: the in-flight lateral pitch while the corridor demands the ranks closed (≤ spacing; = spacing otherwise)
    pub narrow_pitch: f64,
    /// D29 SMOOTH: how many OUTER files have folded back into the inter-rank gaps in flight (0 = the drawn frontage; the count is the minimum the corridor allows)
    pub narrow_fold: u32,
    /// D31 law A: the committed fold count for the whole movement — the applied `narrow_fold` cascades toward it one settle-gated step at a time
    pub narrow_fold_target: u32,
    /// D29 SMOOTH: the footprint's wheel against the gap's skew, rad (0 = the drawn orientation; strictly in flight, undone on exit)
    pub narrow_cant: f64,
    pub files_ordered: bool,
    pub slots: Vec<Slot>,
    pub slot_count: usize,
    pub lattice_ranks: u32,
    pub free_slots: Vec<i32>,
    /// dominant unit type key
    pub dominant: &'static str,
    pub inspired: bool,
    pub fallen_fired: bool,
    pub spacing: f64,
    pub depth: f64,
    pub speed: f64,
    pub bound_radius: f64,
    pub half_depth: f64,
    pub cohesion: f64,
    pub shock: f64,
    /// v2 pressure (plan 03 §4): ±1 per landed attack, the D47 gain cap,
    /// boil out of contact, the D49 linear collapse against `nominal`
    pub pressure: f64,
    /// the lazy clock the boil and the token bucket refresh against
    pub press_clock: f64,
    /// the D47 token bucket (max PRESS_GAIN_MAX per second of gains)
    pub press_budget: f64,
    /// the organizational strength the collapse measures casualties against
    pub nominal: u32,
    /// any man of this cohort stood in an enemy's reach this tick
    pub contact: bool,
    /// the earliest time the maniple swap may fire again (the walk-up cooldown)
    pub swap_cd: f64,
    /// fight-in-place: the trapped or king-held rout (plan 04 §4d)
    pub rout_hold: bool,
    /// the break stamp (plan 04 §4d)
    pub rout_t: f64,
    /// when the cohort's last man left the field — the 1:00 return clock
    pub fled_t: Option<f64>,
    pub state: MoraleState,
    pub initial_count: u32,
    /// indices into Battle::members
    pub members: Vec<usize>,
    pub in_contact_t: f64,
    pub death_t: f64,
    pub charging_count: u32,
    pub anticipate_t: f64,
    pub rally_near: f64,
    // ---- routes (plan 01d) ----
    pub path: Option<Vec<(f64, f64)>>,
    pub path_idx: usize,
    pub _path_time: f64,
    pub _prev_goal: Option<(f64, f64)>,
    pub _order_t: Option<f64>,
    pub _route: Option<Vec<(f64, f64)>>,
    pub _route_len: Option<Vec<f64>>,
    pub _route_s: f64,
    pub _route_off: f64,
    pub _look: (f64, f64),
    pub _replan: bool,
    pub _plan_pending: bool,
    pub mean_dev: f64,
    /// the D26 pitch state: 1.0 = close order (the table pitch, 2.5r); it
    /// stretches toward SPACE_MAX (5r) while the men are in contact and
    /// relaxes when the way is clear.  The destination is NEVER stretched —
    /// this scales only the in-flight slot targets.
    pub dirty: bool,
    pub removed: bool,
    pub stats_t: f64,
    pub _rp: (f64, f64, f64, f64),
    /// JS `routX`/`routY` — the rout bearing (plan 03; `|| 1` / `|| 0`)
    pub rout_x: f64,
    pub rout_y: f64,
    /// JS `_stragglerPath(T)` — the shared straggler detour (plan 01d)
    pub straggler_path: Option<Vec<(f64, f64)>>,
    pub straggler_path_t: Option<f64>,
    /// JS `_escPath(T)` — the shared pocket-escape path (plan 01d)
    pub esc_path: Option<Vec<(f64, f64)>>,
    pub esc_path_t: Option<f64>,
    /// JS `_pathKey` — the current order's identity (a string in the JS)
    pub _path_key: Option<String>,
    /// JS `_foeNear` — nearest enemy projected on the line to the foe (plan 03)
    pub foe_near: Option<f64>,
    /// JS `_atFoe` — the front rank is within fighting reach (plan 03)
    pub _at_foe: bool,
    /// JS `_creepMul` — the stall-creep pace factor
    pub creep_mul: f64,
    /// D36: the seam's latch — `_seam_live` is this tick's raw read (bend_slots), `_seam_hold` the seconds of half-speed remaining (latched 0.5 s past the last live read, so the pace cannot flap while a wheel's tail clears).  The drill tempo reads the hold; the walk-pace law lives in march_anchor.
    pub _seam_live: bool,
    pub _seam_hold: f64,
    /// D38 THE REACTIVE MARCH: true while any man waits, follows, or queues — the orders read's REFORM line and the honest cohesion reading ride it
    pub _reacting: bool,
    /// D38r: the per-slot WAIT latch — the wall-face point computed once the tick a man first blocks (NaN = none); the target is stationary while he waits, so he stands instead of pressing
    pub _react_wait: Vec<(f64, f64)>,
    /// D36 the march-through: the approach edge waypoint — the point behind
    /// the destination (opposite the arrival facing) that the column reaches
    /// in stance before marching THROUGH the footprint to the goal, so the
    /// ranks arrive in the arrival orientation within ~a dozen pixels and
    /// the standing dress finishes ("DRESS RIGHT, DRESS").  Set at the order
    /// when the approach ground fits (the reversed leading-edge solver);
    /// None = the fallback centre landing.
    pub _approach: Option<(f64, f64)>,
    /// D34: the latched lateral centering (the commit's per-sample shift that
    /// centres the block in the gap it must thread: `Some((step, offs))` —
    /// the sample arc step and one offset per sample, +toward the route's own
    /// right).  The old block rode the route line whether or not the gap was
    /// centred on it — the shallow side's files scraped the wall.
    pub _lat_off: Option<(f64, Vec<f64>)>,
    /// JS `_stallY` — the stall-clock anchor's y (with `_stallX`)
    pub _stall_y: Option<f64>,
    /// JS `enemyGap` — edge-to-edge distance to the nearest enemy (plan 03)
    pub enemy_gap: f64,
    /// course bookkeeping (the harness's, not the engine's)
    pub facing0: Option<f64>,
}
// __IMPL__
impl Formation {
    /// 03_sim.js Formation ctor defaults.
    #[allow(clippy::too_many_arguments)]
    pub fn new(army: usize, x: f64, y: f64, facing: f64, name: String, id: u32) -> Self {
        Self {
            id,
            army,
            name,
            color_id: id, // the muster id doubles as the colour id (02e may copy/redraw it)
            anchor_x: x,
            anchor_y: y,
            facing: norm_a(facing),
            lat_facing: norm_a(facing),
            avx: 0.0,
            avy: 0.0,
            dest: None,
            dest_slots: None,
            dest_anchor: None,
            attack_target: None,
            charge_phase: ChargePhase::Hold,
            space_k: 1.0,
            drill_k: 0.0,
            pass_k: 0.0,
            pass_frame: None,
            files: 0,
            files_ordered: false,
            slots: Vec::new(),
            slot_count: 0,
            lattice_ranks: 1,
            free_slots: Vec::new(),
            dominant: "pawnL",
            inspired: false,
            fallen_fired: false,
            spacing: 14.0,
            narrow_pitch: 14.0,
            narrow_fold: 0,
            narrow_fold_target: 0,
            narrow_cant: 0.0,
            lane_k: 0.0,
            depth: 21.0,
            speed: 29.0,
            bound_radius: 40.0,
            half_depth: 10.0,
            cohesion: 100.0,
            shock: 0.0,
            pressure: 0.0,
            press_clock: 0.0,
            press_budget: 0.0,
            nominal: 1,
            contact: false,
            swap_cd: 0.0,
            rout_hold: false,
            rout_t: 0.0,
            fled_t: None,
            state: MoraleState::Steady,
            initial_count: 1,
            members: Vec::new(),
            foe_near: None,
            _at_foe: false,
            creep_mul: 0.0,
            _seam_live: false,
            _seam_hold: 0.0,
            _reacting: false,
            _react_wait: Vec::new(),
            _approach: None,
            _lat_off: None,
            _stall_y: None,
            enemy_gap: 9999.0,
            in_contact_t: 0.0,
            death_t: 99.0,
            charging_count: 0,
            anticipate_t: 0.0,
            rally_near: 0.0,
            path: None,
            path_idx: 0,
            _path_key: None,
            _path_time: -99.0,
            _prev_goal: None,
            _order_t: None,
            _route: None,
            _route_len: None,
            _route_s: 0.0,
            _route_off: 0.0,
            _look: (0.0, 0.0),
            _replan: false,
            _plan_pending: false,
            mean_dev: 0.0,

            dirty: true,
            removed: false,
            stats_t: -9.0,
            _rp: (0.0, 0.0, 1.0, 0.0),
            rout_x: 0.0,
            rout_y: 0.0,
            straggler_path: None,
            straggler_path_t: None,
            esc_path: None,
            esc_path_t: None,
            facing0: None,
        }
    }
}

/// shortest-path angle wrap (01_util.js normA)
pub fn norm_a(a: f64) -> f64 {
    let mut a = a % std::f64::consts::TAU;
    if a > std::f64::consts::PI {
        a -= std::f64::consts::TAU;
    } else if a < -std::f64::consts::PI {
        a += std::f64::consts::TAU;
    }
    a
}
// __BATTLE__
#[derive(Clone, Debug)]
/// One side's roster and banner state — armies[0] / armies[1] of the battle.
pub struct Army {
    pub id: usize,
    pub color: u32,
    pub is_player: bool,
    /// indices into Battle::formations
    pub formations: Vec<usize>,
    pub defeated: bool,
}

/// The scenario a battle is raised from (the JS constructor's `scenario`).
pub struct ScenarioSpec {
    pub seed: u32,
    pub map: Option<(u32, u32)>,
    /// soldiers per cohort when the chess muster is wanted (no red/blue given)
    pub men: Option<u32>,
    pub red: Option<Vec<SideMuster>>,
    pub blue: Option<Vec<SideMuster>>,
}

/// The simulation's plain state — everything that is NOT an entity component
/// and NOT the world itself.  Lives in the world as a Resource; the phase
/// systems borrow it (exclusively, via remove/insert in the exclusive gates,
/// or through `Res`/`ResMut` params once a phase goes param-shaped).
#[derive(Resource)]
pub struct CoreState {
    /// the scenario seed — the view-side terrain derives its noise from it
    pub seed: u32,
    pub field: Field,
    pub armies: [Army; 2],
    /// one Entity per cohort (D10.1), in muster order
    pub formations: Vec<Entity>,
    /// every live member — one Entity per man (D10.1), in battle order (the
    /// JS `this.members` index space; the fixtures and Formation.members
    /// index into THIS list)
    pub members: Vec<Entity>,
    /// the cached formation+member pair fetch state — one optional-component
    /// query matches BOTH archetypes, so `get_many_mut([fe, me])` yields
    /// `[(Some(f), None), (None, Some(m))]` (bevy validates disjointness).
    /// Serves formation+member and formation+formation mixed sites.  Built
    /// post-muster, permanent under §6.5.  The 'static is the FETCH type.
    pub form2_q: QueryState<(Option<&'static mut Formation>, Option<&'static mut Member>)>,
    /// the cached member fetch state — every member shares ONE archetype (the
    /// fixed-archetype law), so building this once after the muster is
    /// permanent; without it each pair fetch re-evaluated archetype matches
    /// (the D13 L3 regression's main term).  The 'static is the component
    /// FETCH type, not a data lifetime.
    pub pair_q: QueryState<&'static mut Member>,
    /// the spatial hash over the members (32 px cells, ±40 margin)
    pub grid: SpatialGrid,
    /// JS `lastPlan` — what the freshest plan would cost
    pub last_plan: Option<LastPlan>,
    /// JS `_astar` — the reused search scratch (f32 gs/fs, gen counters)
    pub astar_scratch: crate::routes::AstarScratch,
    pub rng: Mulberry32,
    /// D45: the per-side AI — None when the battle never asked for it (the courses) and after the interruption law drops it (a player order on the side).  None = every phase runs exactly as pre-D45 (the neutrality law).
    pub ai: [Option<crate::ai::AiBrain>; 2],
    pub time: f64,
    pub tick: u64,
    /// D27: the movement-style dial (see styles.rs).  DEFAULT SMOOTH (D33 — the product's march; the tests pick explicitly).
    pub movement_style: Style,
    /// route-search work, this tick and in all (03b `_work`/`_planWork`)
    pub work: f64,
    pub plan_work: f64,
    pub plan_tick: i64,
    pub winner: Option<i32>,
    pub member_seq: u32,
}

/// One frame's fixed step, handed in by the view (`update(dt)`) and read by
/// the schedule's first system.
#[derive(Resource)]
pub struct FrameInput {
    pub dt: f64,
}

/// D13's per-phase bench stamps (`BENCH_PHASES=1`): the gates write, the
/// frame prints.
#[derive(Resource)]
pub struct Bench {
    pub on: bool,
    pub ph: [std::time::Instant; 7],
}

/// The whole battle: the world (the Member/Formation entities), the
/// schedule (the JS phase pipeline), and every order entry point.  The view
/// reads snapshots; the sim writes only here.
pub struct Battle {
    /// the bevy World owning the CoreState/FrameInput resources and the
    /// Member + Formation entities.  Walk order is the `members` list, never
    /// query iteration.
    pub world: World,
    /// the JS phase pipeline as a bevy Schedule — .chain()ed in the exact
    /// prototype order, single-threaded executor (the §6.1/§6.2 laws).
    schedule: Schedule,
}

impl Battle {
    /// read access to the plain sim state (the Resource inside the world)
    #[inline]
    pub fn core(&self) -> &CoreState {
        self.world.resource::<CoreState>()
    }

    /// mutable access — the setup methods (muster/orders/loader) use the
    /// remove/insert idiom instead when they also touch the world's entities
    #[inline]
    pub fn core_mut(&mut self) -> Mut<'_, CoreState> {
        self.world.resource_mut::<CoreState>()
    }

    /// D45's interruption law: a player order on a side drops that side's
    /// brain for the rest of the battle.  The AI's own orders travel the
    /// inner paths and never reach this.
    pub(crate) fn ai_off(&mut self, fi: usize) {
        let army = {
            let core = self.core();
            form(core, &self.world, fi).army
        };
        if army < 2 {
            self.core_mut().ai[army] = None;
        }
    }
}

impl Battle {
    /// 03b_battle.js Battle constructor.
    pub fn new(scenario: &ScenarioSpec) -> Self {
        let mut rng = Mulberry32::new(scenario.seed);
        let cols = scenario.map.map_or(cfg::COLS as usize, |m| m.0 as usize);
        let rows = scenario.map.map_or(cfg::ROWS as usize, |m| m.1 as usize);
        let w = cfg::TILE as f64 * cols as f64;
        let h = cfg::TILE as f64 * rows as f64;
        let (red_list, blue_list) = match (&scenario.red, &scenario.blue) {
            (Some(r), Some(b)) => (r.clone(), b.clone()),
            _ => {
                let (r, b) = tables::chess_sides(scenario.men.unwrap_or(0));
                (
                    r.into_iter()
                        .map(|e| SideMuster {
                            key: e.type_key,
                            men: e.men,
                            name: e.name.to_string(),
                        })
                        .collect::<Vec<_>>(),
                    b.into_iter()
                        .map(|e| SideMuster {
                            key: e.type_key,
                            men: e.men,
                            name: e.name.to_string(),
                        })
                        .collect::<Vec<_>>(),
                )
            }
        };
        let (red_blocks, blue_blocks, band) = deploy_layout(&red_list, &blue_list, w, h);
        let tiles = gen_terrain(&mut rng, cols as u32, rows as u32, cfg::TILE as f64, band);
        let clearance = build_clearance(&tiles, cols, rows, cfg::TILE as f64, cfg::CLEAR_MAX);
        let border = crate::field::borders(cols, rows, cfg::TILE as f64);
        let field = Field {
            cols,
            rows,
            w,
            h,
            tiles,
            clearance,
            border,
            band,
        };
        // CoreState + FrameInput + Bench live IN the world as resources (02a-2 stage B) — the schedule's systems borrow them, and the phase functions take `(core, world)` as disjoint parts.
        let mut world = World::new();
        let pair_q = world.query::<&mut Member>();
        let form2_q = world.query::<(Option<&mut Formation>, Option<&mut Member>)>();
        let core = CoreState {
            seed: scenario.seed,
            field,
            armies: [
                Army {
                    id: 0,
                    color: cfg::RED,
                    is_player: true,
                    formations: Vec::new(),
                    defeated: false,
                },
                Army {
                    id: 1,
                    color: cfg::BLUE,
                    is_player: false,
                    formations: Vec::new(),
                    defeated: false,
                },
            ],
            formations: Vec::new(),
            members: Vec::new(),
            pair_q,
            form2_q,
            grid: SpatialGrid::new(-40.0, -40.0, w + 40.0, h + 40.0, 32.0),
            last_plan: None,
            astar_scratch: crate::routes::AstarScratch::default(),
            rng,
            ai: [None, None],
            time: 0.0,
            tick: 0,
            movement_style: Style::Smooth,
            work: 0.0,
            plan_work: 0.0,
            plan_tick: -1,
            winner: None,
            member_seq: 0,
        };
        world.insert_resource(core);
        world.insert_resource(FrameInput { dt: 1.0 / 30.0 });
        world.insert_resource(Bench {
            on: std::env::var("BENCH_PHASES").is_ok(),
            ph: [std::time::Instant::now(); 7],
        });
        let mut b = Self {
            world,
            schedule: Self::build_schedule(),
        };
        // spawn with core OUT of the world (the muster mutates core + spawns)
        let mut core = b
            .world
            .remove_resource::<CoreState>()
            .expect("core resource");
        Battle::spawn(&mut core, &mut b.world, &red_blocks, &blue_blocks);
        // the fetch states are built AFTER the muster: both archetypes now exist and cannot go stale (no component add/remove mid-battle, §6.5)
        core.pair_q = b.world.query::<&mut Member>();
        core.form2_q = b
            .world
            .query::<(Option<&mut Formation>, Option<&mut Member>)>();
        b.world.insert_resource(core);
        b
    }

    /// the JS phase pipeline as ONE exclusive system — deterministic by
    /// construction (no scheduling-order dependence): CoreState pops out of the
    /// world, the phases run inline in the exact prototype order (§6.1), core
    /// goes back.  02a-3 parallelizes the movement section inside this function
    /// (D16: per-member-independent ⇒ bit-identical).
    fn build_schedule() -> Schedule {
        let mut s = Schedule::default();
        s.add_systems(Self::frame_gate);
        s.set_executor(SingleThreadedExecutor::new());
        s
    }
}

// __SYSTEMS__
impl Battle {
    /// the frame — every phase, in the JS order, under one exclusive borrow
    fn frame_gate(world: &mut World) {
        let dt = world.resource::<FrameInput>().dt;
        let bench_on = world.resource::<Bench>().on;
        let mut core = world.remove_resource::<CoreState>().expect("core resource");

        core.time += dt;
        core.tick += 1;

        // AI — the battle scenarios' brains (D45): the decisions run before the movement phases; None = no AI (the courses never arm one)
        Battle::ai_phase(&mut core, world);

        // 1. formation anchors, slots — LIVE (plan 01c)
        for fi in 0..core.formations.len() {
            if !form(&core, world, fi).removed {
                Battle::update_anchor(&mut core, world, fi, dt);
            }
        }
        if bench_on {
            stamp(world, 2);
        }

        // 1b. the melee resolver (plan 04 slice 2): engaged foot formations' slot targets are the resolver's writes — pin-the-swingers, the battle line, the wrap and the bench.  Runs after the anchor loop's lattice so its writes survive; before the men move.
        Battle::resolver_phase(&mut core, world);

        // 2. rebuild spatial grid
        Battle::grid_rebuild(&mut core, world);
        for fi in 0..core.formations.len() {
            form_mut(&mut core, world, fi).charging_count = 0;
        }
        if bench_on {
            stamp(world, 3);
        }

        // 3. charging decisions + movement + stamina
        Battle::movement_phase(&mut core, world, dt);
        if bench_on {
            stamp(world, 4);
        }

        // 3b. hard collisions on the positions everyone has just moved to
        Battle::grid_rebuild(&mut core, world);
        Battle::resolve_contacts(&mut core, world);
        if bench_on {
            stamp(world, 5);
        }

        // 4. combat system v2 (plan 04 slice 1): engagement, the blow, rest, pressure flow, the break — courses never fight, so no rolls and no rng draws here
        Battle::combat_phase(&mut core, world, dt);

        // 7. formation-level systems (staggered every 2nd tick per formation)
        Battle::formation_systems(&mut core, world, dt);

        // 8. the formation lifecycle: the prune, the rout return, the general collapse (plan 04 §4d, D54)
        Battle::lifecycle_phase(&mut core, world);

        world.insert_resource(core);
    }
}

/// stamp a D13 bench boundary (`BENCH_PHASES=1`)
fn stamp(world: &mut World, k: usize) {
    let mut bench = world.resource_mut::<Bench>();
    if bench.on {
        bench.ph[k] = std::time::Instant::now();
    }
}
// __ENTITY__
/// The `(CoreState, World)` accessors — the phase functions' vocabulary once
/// the phases take disjoint parts (02a-2).  Same fetches as the methods below;
/// a phase function receives `(core, world)` directly and cannot use `self.`.
/// The formation read accessor (the (core, world) form) — the phase
/// functions' vocabulary.
#[inline]
pub fn form<'a>(core: &'a CoreState, world: &'a World, fi: usize) -> &'a Formation {
    world
        .get::<Formation>(core.formations[fi])
        .expect("formation entity alive")
}
/// The formation write accessor (the (core, world) form).
#[inline]
pub fn form_mut<'w>(core: &mut CoreState, world: &'w mut World, fi: usize) -> &'w mut Formation {
    world
        .get_mut::<Formation>(core.formations[fi])
        .expect("formation entity alive")
        .into_inner()
}
/// The member component by battle index (read).
#[inline]
pub fn mem<'a>(core: &'a CoreState, world: &'a World, i: usize) -> &'a Member {
    world
        .get::<Member>(core.members[i])
        .expect("member entity alive")
}
/// The member component by battle index (write).
#[inline]
pub fn mem_mut<'w>(core: &mut CoreState, world: &'w mut World, i: usize) -> &'w mut Member {
    world
        .get_mut::<Member>(core.members[i])
        .expect("member entity alive")
        .into_inner()
}
/// positions of every live member, in battle order (grid rebuilds)
pub fn member_poses(core: &CoreState, world: &World) -> Vec<(f64, f64)> {
    core.members
        .iter()
        .map(|&e| {
            let m = world.get::<Member>(e).expect("member entity alive");
            (m.x, m.y)
        })
        .collect()
}

impl Battle {
    /// shared member access — the spawn musters entities; these read them.
    /// The METHOD borrows all of `self`; at sites that hold another field of
    /// `self` (formations/field), inline `self.world.get::<Member>(..)` so
    /// borrowck sees disjoint fields (the §6.6 walk-order law stays: indices
    /// into `members` are the order, the fetch is O(1) either way).
    #[inline]
    pub fn mem(&self, i: usize) -> &Member {
        self.world
            .get::<Member>(self.core().members[i])
            .expect("member entity alive")
    }
    #[inline]
    /// The member component by battle index (write) — the method form for
    /// sites holding another `self` field.
    pub fn mem_mut(&mut self, i: usize) -> &mut Member {
        self.world
            .get_mut::<Member>(self.core().members[i])
            .expect("member entity alive")
            .into_inner()
    }
    /// The headless-test hook: pins a formation's pressure meter — the gates
    /// force the break precondition without grinding to it (plan 04 §4d).
    /// The view never calls this.
    pub fn set_pressure(&mut self, fi: usize, v: f64) {
        let mut core = self
            .world
            .remove_resource::<CoreState>()
            .expect("core resource");
        form_mut(&mut core, &mut self.world, fi).pressure = v;
        self.world.insert_resource(core);
    }
    /// two disjoint members (contacts' pair resolution).  Takes the cached
    /// query state + the fields (not `&mut self`) so the caller keeps
    /// `field`/`formations` borrowable while the pair is alive.
    #[inline]
    pub fn mems_pair_mut<'w>(
        q: &mut QueryState<&'static mut Member>,
        world: &'w mut World,
        members: &[Entity],
        i: usize,
        j: usize,
    ) -> (&'w mut Member, &'w mut Member) {
        let [a, b] = q
            .get_many_mut(world, [members[i], members[j]])
            .expect("disjoint member entities");
        (a.into_inner(), b.into_inner())
    }
    /// positions of every live member, in battle order (grid rebuilds)
    pub fn member_poses(&self) -> Vec<(f64, f64)> {
        let members = &self.core().members;
        members
            .iter()
            .map(|&e| {
                let m = self.world.get::<Member>(e).expect("member entity alive");
                (m.x, m.y)
            })
            .collect()
    }
    #[inline]
    /// The formation read accessor — the method form for sites holding
    /// another `self` field.
    pub fn form(&self, fi: usize) -> &Formation {
        self.world
            .get::<Formation>(self.core().formations[fi])
            .expect("formation entity alive")
    }
    #[inline]
    /// The formation write accessor — the method form for sites holding
    /// another `self` field.
    pub fn form_mut(&mut self, fi: usize) -> &mut Formation {
        self.world
            .get_mut::<Formation>(self.core().formations[fi])
            .expect("formation entity alive")
            .into_inner()
    }
}

// __SPAWN__
impl Battle {
    /// 03b_battle.js spawn — muster both armies from the layout blocks.
    fn spawn(core: &mut CoreState, world: &mut World, red: &[DeployBlock], blue: &[DeployBlock]) {
        for (army_idx, blocks) in [(0usize, red), (1usize, blue)] {
            for block in blocks {
                let fi = Battle::muster_at_inner(
                    core,
                    world,
                    army_idx,
                    block.key,
                    block.men,
                    block.x,
                    block.y,
                    block.facing,
                    block.name.clone(),
                    block.files,
                );
                core.armies[army_idx].formations.push(fi);
            }
        }
    }

    /// Muster one cohort at a pose — the view/course entry (the wrapper pops core
    /// for the inner body, which mutates core + spawns into the world).
    pub fn muster_at(
        &mut self,
        army_idx: usize,
        key: &'static str,
        men: u32,
        x: f64,
        y: f64,
        facing: f64,
        name: String,
        files: u32,
    ) -> usize {
        let mut core = self
            .world
            .remove_resource::<CoreState>()
            .expect("core resource");
        let fi = Battle::muster_at_inner(
            &mut core,
            &mut self.world,
            army_idx,
            key,
            men,
            x,
            y,
            facing,
            name,
            files,
        );
        self.world.insert_resource(core);
        self.form_mut(fi).color_id = fi as u32; // the D21 per-cohort colour id
        fi
    }

    /// 09_courses.js `cohort()` inner body — `(core, world)` parts.
    pub fn muster_at_inner(
        core: &mut CoreState,
        world: &mut World,
        army_idx: usize,
        key: &'static str,
        men: u32,
        x: f64,
        y: f64,
        facing: f64,
        name: String,
        files: u32,
    ) -> usize {
        let name = if name.is_empty() {
            crate::names::make_name(&mut core.rng)
        } else {
            name
        };
        let mut f = Formation::new(
            army_idx,
            x,
            y,
            facing,
            name,
            core.formations.len() as u32 + 1,
        );
        let mut members = Vec::with_capacity(men as usize);
        for _ in 0..men {
            members.push(core.members.len());
            let m = Member::new(key, x, y, core.member_seq + 1);
            core.member_seq += 1;
            let e = world.spawn(m).id();
            core.members.push(e);
        }
        let fi = core.formations.len();
        for &mi in &members {
            mem_mut(core, world, mi).formation = fi;
        }
        f.members = members.clone();
        f.slot_count = members.len();
        let fe = world.spawn(f).id();
        core.formations.push(fe);
        Self::adopt_members(core, world, fi, &members);
        {
            let f = form_mut(core, world, fi);
            f.nominal = men;
            f.initial_count = men;
        }
        // the muster frontage is the cohort's own: keep it through moves
        if files > 0 {
            {
                let f = form_mut(core, world, fi);
                f.files = files.min(men);
                f.files_ordered = true;
            }
            Battle::recompute_stats(core, world, fi);
            Battle::assign_slots_nearest(core, world, fi);
            Battle::compute_slots(core, world, fi);
        }
        // deploy directly into ranks, not stacked on the anchor
        let places: Vec<(f64, f64)> = members
            .iter()
            .map(|&mi| {
                let f = form(core, world, fi);
                let s = &f.slots[mem(core, world, mi).slot as usize];
                (s.x, s.y)
            })
            .collect();
        for (&mi, place) in members.iter().zip(places) {
            mem_mut(core, world, mi).x = place.0;
            mem_mut(core, world, mi).y = place.1;
        }
        core.armies[army_idx].formations.push(fi);
        fi
    }

    /// 03b_battle.js merge — dissolve the listed cohorts into one new cohort
    /// at the pooled men's centroid (02e; no JS oracle — the courses never
    /// call it, the gates live in tests/formation_orders.rs).  Returns the
    /// new cohort index, None when fewer than two sources survive the filter
    /// (removed / routing / empty).
    pub fn merge(&mut self, list: &[usize]) -> Option<usize> {
        let mut core = self
            .world
            .remove_resource::<CoreState>()
            .expect("core resource");
        let nf = Self::merge_inner(&mut core, &mut self.world, list);
        self.world.insert_resource(core);
        // the interruption law fires on the SUCCESSFUL order only — a refusal touches nothing, the brain included (D45)
        if nf.is_some() {
            self.ai_off(list[0]);
        }
        nf
    }

    fn merge_inner(core: &mut CoreState, world: &mut World, list: &[usize]) -> Option<usize> {
        let mut srcs: Vec<usize> = list
            .iter()
            .copied()
            .filter(|&fi| {
                let f = form(core, world, fi);
                !f.removed && f.state != MoraleState::Routing && !f.members.is_empty()
            })
            .collect();
        if srcs.len() < 2 {
            return None;
        }
        // list.sort((a, b) => b.members.length - a.members.length) — stable, so equal sizes keep roster order
        srcs.sort_by(|&a, &b| {
            form(core, world, b)
                .members
                .len()
                .cmp(&form(core, world, a).members.len())
        });
        let a_fi = srcs[0];
        let b_fi = srcs[1];
        let similar = {
            let an = form(core, world, a_fi).members.len() as f64;
            let bn = form(core, world, b_fi).members.len() as f64;
            an - bn <= an * 0.10
        };
        let mut pooled: Vec<usize> = Vec::new();
        let (mut cx, mut cy, mut n) = (0.0f64, 0.0f64, 0usize);
        for &fi in &srcs {
            let f = form(core, world, fi);
            for &mi in &f.members {
                let m = mem(core, world, mi);
                cx += m.x;
                cy += m.y;
                pooled.push(mi);
                n += 1;
            }
        }
        let (a_army, a_facing, a_color, a_name) = {
            let f = form(core, world, a_fi);
            (f.army, f.facing, f.color_id, f.name.clone())
        };
        let name = if similar {
            crate::names::make_name(&mut core.rng)
        } else {
            a_name
        };
        let nf = Formation::new(
            a_army,
            cx / n as f64,
            cy / n as f64,
            a_facing,
            name,
            core.formations.len() as u32 + 1,
        );
        let fe = world.spawn(nf).id();
        core.formations.push(fe);
        let fi = core.formations.len() - 1;
        Self::adopt_members(core, world, fi, &pooled);
        {
            let f = form_mut(core, world, fi);
            f.shock = 0.15;
            f.color_id = if similar { fi as u32 } else { a_color }; // D21: the larger's id, fresh when the join is of similar sizes
            // the v2 re-muster (plan 04 slice 7): the merge re-musters the survivors at the nominal standard — the cap collapses off it
            f.nominal = cfg::NOMINAL_STD;
        }
        // the 120 ceiling (plan 03 §10): a join of living men past it auto-splits into under-ceiling units, like-units together
        let pooled_living = pooled
            .iter()
            .filter(|&&mi| !mem(core, world, mi).dead)
            .copied()
            .collect::<Vec<_>>();
        if pooled_living.len() > cfg::MERGE_CEILING as usize {
            Self::ceiling_split(core, world, fi, &pooled_living);
        }
        // the sources are gone: flagged out of the engine (every reader checks `removed` first), spliced from their army rosters — `core.formations` stays index-stable (§6.6)
        for &s in &srcs {
            let army = form(core, world, s).army;
            form_mut(core, world, s).removed = true;
            core.armies[army].formations.retain(|&x| x != s);
        }
        core.armies[a_army].formations.push(fi);
        Some(fi)
    }

    /// The 120 ceiling's auto-split (plan 04 slice 7, plan 03 §10): the over-ceiling
    /// merge's living men pack into ceiling-bounded bins — type groups largest
    /// first, kept whole when they fit, a group past the ceiling split evenly —
    /// so like-units stay together and every unit lands under the ceiling.  Bin
    /// one stays in the merged cohort; the rest detach through the split
    /// machinery, each re-mustered at the standard.  The dead never pack: they
    /// ride the primary cohort inert (the prune owns them).
    fn ceiling_split(core: &mut CoreState, world: &mut World, fi: usize, living: &[usize]) {
        // the type groups, first-encounter order over the pooled living (deterministic)
        let mut groups: Vec<(&'static str, Vec<usize>)> = Vec::new();
        for &mi in living {
            let k = mem(core, world, mi).type_key;
            match groups.iter_mut().find(|(kk, _)| *kk == k) {
                Some((_, g)) => g.push(mi),
                None => groups.push((k, vec![mi])),
            }
        }
        groups.sort_by_key(|a| std::cmp::Reverse(a.1.len()));
        // pack: whole groups fill the first bin with room; a group past the ceiling pre-splits evenly across the pieces it needs
        let ceiling = cfg::MERGE_CEILING as usize;
        let mut bins: Vec<Vec<usize>> = vec![Vec::new()];
        for (_, g) in &groups {
            let mut pieces: Vec<&[usize]> = Vec::new();
            if g.len() > ceiling {
                let pieces_n = g.len().div_ceil(ceiling);
                let size = g.len().div_ceil(pieces_n);
                let mut start = 0usize;
                while start < g.len() {
                    let end = (start + size).min(g.len());
                    pieces.push(&g[start..end]);
                    start = end;
                }
            } else {
                pieces.push(g);
            }
            for piece in pieces {
                let mut placed = false;
                for bin in bins.iter_mut() {
                    if bin.len() + piece.len() <= ceiling {
                        bin.extend_from_slice(piece);
                        placed = true;
                        break;
                    }
                }
                if !placed {
                    let mut bin = Vec::new();
                    bin.extend_from_slice(piece);
                    bins.push(bin);
                }
            }
        }
        // bin one stays with the merged cohort; the rest detach (the sources are already gone)
        for bin in bins.into_iter().skip(1) {
            if let Some(nf) = Self::split_inner(core, world, fi, &bin) {
                form_mut(core, world, nf).nominal = cfg::NOMINAL_STD;
            }
        }
    }

    /// 03b_battle.js split — detach the `chosen` men into a new cohort at
    /// their centroid, facing the parent; the parent keeps its slot lattice
    /// and the vacated slots reopen (02e; gates in
    /// tests/formation_orders.rs).  Returns the new cohort index.
    pub fn split(&mut self, fi: usize, chosen: &[usize]) -> Option<usize> {
        let mut core = self
            .world
            .remove_resource::<CoreState>()
            .expect("core resource");
        let nf = Self::split_inner(&mut core, &mut self.world, fi, chosen);
        self.world.insert_resource(core);
        if nf.is_some() {
            self.ai_off(fi);
        }
        nf
    }

    fn split_inner(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        chosen: &[usize],
    ) -> Option<usize> {
        if form(core, world, fi).removed || form(core, world, fi).state == MoraleState::Routing {
            return None;
        }
        // partition in roster order: `leave` = the chosen men, `keep` = the rest
        let mut keep: Vec<usize> = Vec::new();
        let mut leave: Vec<usize> = Vec::new();
        for &mi in &form(core, world, fi).members {
            if chosen.contains(&mi) {
                leave.push(mi);
            } else {
                keep.push(mi);
            }
        }
        if leave.is_empty() || keep.is_empty() {
            return None;
        }
        let (mut cx, mut cy) = (0.0f64, 0.0f64);
        for &mi in &leave {
            let m = mem(core, world, mi);
            cx += m.x;
            cy += m.y;
        }
        let (army, facing) = {
            let f = form(core, world, fi);
            (f.army, f.facing)
        };
        let nf = Formation::new(
            army,
            cx / leave.len() as f64,
            cy / leave.len() as f64,
            facing,
            crate::names::make_name(&mut core.rng),
            core.formations.len() as u32 + 1,
        );
        let fe = world.spawn(nf).id();
        core.formations.push(fe);
        let nf_fi = core.formations.len() - 1;
        Self::adopt_members(core, world, nf_fi, &leave);
        {
            let f = form_mut(core, world, nf_fi);
            f.shock = 0.1;
            f.color_id = nf_fi as u32; // D21: a split draws a fresh colour id
        }
        // the parent keeps its slot lattice: survivors keep slots, vacated ones reopen
        let occupied: Vec<i32> = keep.iter().map(|&mi| mem(core, world, mi).slot).collect();
        let parent_nominal = form(core, world, fi).nominal;
        {
            let f = form_mut(core, world, fi);
            f.free_slots.clear();
            for i in 0..f.slot_count as i32 {
                if !occupied.contains(&i) {
                    f.free_slots.push(i);
                }
            }
            f.members = keep;
        }
        Self::recompute_stats(core, world, fi);
        form_mut(core, world, fi).dirty = true;
        core.armies[army].formations.push(nf_fi);
        // the split divides a unit — the detached men carry the organizational strength with them (slice 7)
        form_mut(core, world, nf_fi).nominal = parent_nominal;
        Some(nf_fi)
    }
}

// Dwarf-Flavored formation names (01_util.js makeName port — the fallback when a muster block carries no name). the Dwarf-Flavored formation names live in names.rs — the single source (01_util.js makeName; oracle: tests/reference/names.json)

impl Battle {
    /// The route-honest preview: run the REAL planner for `fi` to (gx, gy)
    /// against the real state, then restore every byte the planner touched
    /// (work, the plan budget, lastPlan, the fee cache, the astar scratch).
    /// Determinism is proven by order_roundtrip's preview test — the position
    /// hash and the full-state dump are byte-equal across a preview call.
    pub fn preview_route(&mut self, fi: usize, gx: f64, gy: f64) -> Option<Vec<(f64, f64)>> {
        let mut core = self
            .world
            .remove_resource::<CoreState>()
            .expect("core resource");
        let work0 = core.work;
        let plan_work0 = core.plan_work;
        let plan_tick0 = core.plan_tick;
        let last_plan0 = core.last_plan.clone();
        let scratch0 = core.astar_scratch.clone();
        let out = match Battle::plan_route(&mut core, &mut self.world, fi, gx, gy) {
            PlanOutcome::Route(r) => Some(r),
            _ => None,
        };
        core.work = work0;
        core.plan_work = plan_work0;
        core.plan_tick = plan_tick0;
        core.last_plan = last_plan0;
        core.astar_scratch = scratch0;
        self.world.insert_resource(core);
        out
    }

    /// The h1 determinism witness: FNV-1a 64 over every member's (x, y, vx, vy)
    /// then every anchor's (x, y), f64 little-endian — byte-identical to the
    /// harness's per-tick trace hash and the Godot smoke's assertion.
    pub fn trace_hash(&self) -> String {
        const OFFSET: u64 = 0xcbf29ce484222325;
        const PRIME: u64 = 0x100000001b3;
        let mut h = OFFSET;
        for (i, _) in self.core().members.iter().enumerate() {
            let m = self.mem(i);
            for v in [m.x, m.y, m.vx, m.vy] {
                for byte in v.to_le_bytes() {
                    h = (h ^ byte as u64).wrapping_mul(PRIME);
                }
            }
        }
        for (fi, _f) in self.core().formations.iter().enumerate() {
            let f = self.form(fi);
            for v in [f.anchor_x, f.anchor_y] {
                for byte in v.to_le_bytes() {
                    h = (h ^ byte as u64).wrapping_mul(PRIME);
                }
            }
        }
        format!("{h:016x}")
    }

    /// 03b_battle.js update(dt) — the tick pipeline, in the prototype's exact
    /// order.  Movement slice: the anchors (plan 01c), traffic (01e), combat
    /// and morale (03) are ordered stubs, each commented with its slice.
    /// The JS builds each formation's two shared paths — the straggler detour
    /// (03b 599-608) and the pocket-escape route (03b 723-736) — lazily inside
    /// moveMember, time-gated (0.5 s / 1.0 s).  Their gates read only
    /// phase-start state (slot targets, member positions, clearance), so
    /// detecting the needs and building here spends the same work for the
    /// same paths one step earlier.  (Found live on CONVOY L2 at tick 603.)
    fn prebuild_member_paths(core: &mut CoreState, world: &mut World, dt: f64) {
        let time = core.time;
        #[derive(PartialEq)]
        enum Detour {
            None,
            Anchor,
            Waypoint,
            Shared,
        }
        for mi in 0..core.members.len() {
            if mem(core, world, mi).dead {
                continue;
            }
            let fi = mem(core, world, mi).formation;
            let t = {
                let m = mem(core, world, mi);
                sim_data::tables::unit(m.type_key)
            };
            // ---- the detour target (03b 580-608), read-only pass ----
            let (detour, esc_gate) = {
                let f = form(core, world, fi);
                let m = mem(core, world, mi);
                let slot = if m.slot >= 0 && (m.slot as usize) < f.slots.len() {
                    Some(m.slot as usize)
                } else {
                    None
                };
                let (tx, ty) = match slot {
                    Some(si) => (f.slots[si].x, f.slots[si].y),
                    None => (f.anchor_x, f.anchor_y),
                };
                let dev = ((tx - m.x).powi(2) + (ty - m.y).powi(2)).sqrt();
                let detour = if slot.is_some()
                    && dev > t.spacing * 3.0
                    && !crate::movement::line_walkable(&core.field, m.x, m.y, tx, ty, 0.0)
                {
                    if crate::movement::line_walkable(
                        &core.field,
                        m.x,
                        m.y,
                        f.anchor_x,
                        f.anchor_y,
                        0.0,
                    ) {
                        Detour::Anchor
                    } else {
                        let wp_ok = f
                            .path
                            .as_ref()
                            .filter(|p| f.path_idx < p.len())
                            .and_then(|p| p.get(f.path_idx))
                            .map(|wp| {
                                crate::movement::line_walkable(
                                    &core.field,
                                    m.x,
                                    m.y,
                                    wp.0,
                                    wp.1,
                                    0.0,
                                )
                            })
                            .unwrap_or(false);
                        if wp_ok {
                            Detour::Waypoint
                        } else {
                            Detour::Shared
                        }
                    }
                } else {
                    Detour::None
                };
                // the escape gate reads the POST-detour target (03b 693)
                let (dtx, dty) = match detour {
                    Detour::None => (tx, ty),
                    Detour::Anchor => (f.anchor_x, f.anchor_y),
                    Detour::Waypoint => {
                        let wp = f
                            .path
                            .as_ref()
                            .and_then(|p| p.get(f.path_idx))
                            .expect("waypoint detour implies a path");
                        (wp.0, wp.1)
                    }
                    Detour::Shared => match &f.straggler_path {
                        Some(p) if !p.is_empty() => {
                            // first waypoint ahead of us (skip passed ones)
                            let mut k = 0;
                            while k < p.len() - 1
                                && crate::math::v8_hypot(p[k].0 - m.x, p[k].1 - m.y) < 24.0
                            {
                                k += 1;
                            }
                            (p[k].0, p[k].1)
                        }
                        _ => (tx, ty),
                    },
                };
                let esc_gate = m.stuck_t > 0.4
                    && (m.wall_t > 0.0
                        || !crate::movement::line_walkable(&core.field, m.x, m.y, dtx, dty, 0.0));
                (detour, esc_gate)
            };
            if detour == Detour::Shared {
                let stale = {
                    let f = form(core, world, fi);
                    f.straggler_path_t.is_none() || time - f.straggler_path_t.unwrap() > 0.5
                };
                if stale {
                    let (mx, my, ax, ay) = {
                        let f = form(core, world, fi);
                        let m = mem(core, world, mi);
                        (m.x, m.y, f.anchor_x, f.anchor_y)
                    };
                    let path = Battle::build_path(core, world, mx, my, ax, ay, 0.0);
                    {
                        let f = form_mut(core, world, fi);
                        f.straggler_path = path;
                        f.straggler_path_t = Some(time);
                    }
                }
            }
            if esc_gate {
                let moved2 = {
                    let m = mem(core, world, mi);
                    crate::movement::pocket_escape_trial(m, &core.field, dt).is_some()
                };
                if !moved2 {
                    let cache_ok = {
                        let f = form(core, world, fi);
                        f.esc_path.is_some() && time < f.esc_path_t.unwrap_or(0.0) + 1.0
                    };
                    if !cache_ok {
                        let (mx, my, tgt) = {
                            let m = mem(core, world, mi);
                            let here = core.field.clearance_at(m.x, m.y);
                            let (px, py) = core.field.nearest_clear_point(
                                m.x,
                                m.y,
                                (here + 16.0).min(cfg::CLEAR_MAX),
                            );
                            (m.x, m.y, (px, py))
                        };
                        let path = Battle::build_path(core, world, mx, my, tgt.0, tgt.1, 0.0);
                        {
                            let f = form_mut(core, world, fi);
                            f.esc_path = path;
                            f.esc_path_t = Some(time);
                        }
                    }
                }
            }
        }
    }

    /// One fixed tick of the whole battle — the frame_gate schedule run.
    pub fn update(&mut self, dt: f64) {
        self.world.resource_mut::<FrameInput>().dt = dt;
        self.schedule.run(&mut self.world);
        // D13 bench print — the gates stamped Bench.ph during the run
        let bench_on = self.world.resource::<Bench>().on;
        if bench_on {
            let bench = self.world.resource::<Bench>();
            let core = self.world.resource::<CoreState>();
            eprintln!(
                "phases t={} traffic={:?} anchors={:?} grid={:?} movement={:?} contacts={:?} cohesion={:?}",
                core.tick,
                bench.ph[1].duration_since(bench.ph[0]),
                bench.ph[2].duration_since(bench.ph[1]),
                bench.ph[3].duration_since(bench.ph[2]),
                bench.ph[4].duration_since(bench.ph[3]),
                bench.ph[5].duration_since(bench.ph[4]),
                bench.ph[6].duration_since(bench.ph[5])
            );
        }
    }

    /// phase 2/3b — the spatial hash over the members' current poses
    pub fn grid_rebuild(core: &mut CoreState, world: &World) {
        let poses = member_poses(core, world);
        core.grid.clear();
        for (i, (x, y)) in poses.into_iter().enumerate() {
            core.grid.insert(i as u32, x, y);
        }
    }

    /// phase 3 — charging decisions + movement + stamina (plan 03 owns the
    /// charge trigger; every man steers toward where he should be).
    ///
    /// D16 parallel pass: the per-member work writes ONLY the member itself
    /// and reads its formation (snapshotted before the pass), the field and
    /// time — no cross-member reads, no grid reads ⇒ thread order cannot
    /// affect results; the trace fixtures prove bit-identity anyway.
    pub fn movement_phase(core: &mut CoreState, world: &mut World, dt: f64) {
        Self::prebuild_member_paths(core, world, dt);
        // the parallel pass needs the task pool (lazy — initialized once)
        bevy_tasks::ComputeTaskPool::get_or_init(|| bevy_tasks::TaskPoolBuilder::default().build());
        // the formations as the pass sees them (cloned once — the members' chase is against this frozen view, exactly like the JS reads `f`)
        let forms: Vec<Formation> = (0..core.formations.len())
            .map(|fi| form(core, world, fi).clone())
            .collect();
        let mut mq = world.query::<&mut Member>();
        mq.par_iter_mut(world).for_each(|mut m| {
            if m.dead {
                return;
            }
            let f = &forms[m.formation];
            // tryStartCharge — enemy-gated (plan 03); courses have no enemies
            crate::movement::move_member(&mut m, f, &core.field, core.time, dt);
            if m.flash_t > 0.0 {
                m.flash_t -= dt;
            }
        });
    }

    /// The army's king cohort — the first roster cohort of king-piece men
    /// (removed cohorts skip; None when the muster fielded no king).
    fn king_cohort_of(core: &CoreState, world: &World, army: usize) -> Option<usize> {
        for &fi in &core.armies[army].formations {
            let f = form(core, world, fi);
            if f.removed {
                continue;
            }
            let first = f.members.first().map(|&mi| mem(core, world, mi).type_key);
            if matches!(first, Some("kingL") | Some("kingH")) {
                return Some(fi);
            }
        }
        None
    }

    /// The king reads dead: the king cohort removed (the prune's annihilated
    /// cohort — the collapse must still see the loss), or all its men
    /// KILLED — a fled king does not count, he returns (D54).
    fn king_is_dead(core: &CoreState, world: &World, army: usize) -> bool {
        for fi in 0..core.formations.len() {
            let f = form(core, world, fi);
            if f.army != army {
                continue;
            }
            let first = f.members.first().map(|&mi| mem(core, world, mi).type_key);
            if matches!(first, Some("kingL") | Some("kingH")) {
                if f.removed {
                    return true;
                }
                return f
                    .members
                    .iter()
                    .all(|&mi| mem(core, world, mi).fled.is_none() && mem(core, world, mi).dead);
            }
        }
        false
    }

    /// The army's living men on the field (fled and killed excluded — D54's
    /// strength measure).
    fn living_field_strength(core: &CoreState, world: &World, army: usize) -> u32 {
        let mut n = 0u32;
        for &fi in &core.armies[army].formations {
            let f = form(core, world, fi);
            if f.removed {
                continue;
            }
            n += f
                .members
                .iter()
                .filter(|&&mi| !mem(core, world, mi).dead)
                .count() as u32;
        }
        n
    }

    /// Cohorts awaiting their 1:00 return (all fled, not yet back).
    fn pending_return_count(core: &CoreState, world: &World, army: usize) -> u32 {
        let mut n = 0u32;
        for &fi in &core.armies[army].formations {
            let f = form(core, world, fi);
            if !f.removed && f.fled_t.is_some() {
                n += 1;
            }
        }
        n
    }

    /// The boundary point nearest a position, inset 40 px — the rout
    /// return's landing (plan 04 §4d).
    fn edge_point_near(field: &crate::field::Field, x: f64, y: f64) -> (f64, f64) {
        let cands = [
            (x, 40.0),
            (x, field.h - 40.0),
            (40.0, y),
            (field.w - 40.0, y),
        ];
        let mut best = cands[0];
        let mut bd = f64::INFINITY;
        for c in cands {
            let d = (c.0 - x).powi(2) + (c.1 - y).powi(2);
            if d < bd {
                bd = d;
                best = c;
            }
        }
        best
    }

    /// The 1:00 return (plan 04 §4d): the fled men come back at the field
    /// edge nearest the living own king — re-mustered on the kept lattice,
    /// rested and steady, rallying on the king.  The killed stay dead.
    fn rout_return(core: &mut CoreState, world: &mut World, fi: usize) {
        // the rally: the living own king's anchor, else the army's living centroid
        let army = form(core, world, fi).army;
        let king_alive = match Self::king_cohort_of(core, world, army) {
            Some(kfi) => !form(core, world, kfi)
                .members
                .iter()
                .all(|&mi| mem(core, world, mi).dead),
            None => false,
        };
        let (kx, ky) = if king_alive {
            let kfi = Self::king_cohort_of(core, world, army).expect("king just checked");
            let k = form(core, world, kfi);
            (k.anchor_x, k.anchor_y)
        } else {
            let (mut sx, mut sy, mut cnt) = (0.0, 0.0, 0usize);
            for &cfi in &core.armies[army].formations {
                let c = form(core, world, cfi);
                if c.removed {
                    continue;
                }
                for &mi in &c.members {
                    let m = mem(core, world, mi);
                    if !m.dead {
                        sx += m.x;
                        sy += m.y;
                        cnt += 1;
                    }
                }
            }
            if cnt > 0 {
                (sx / cnt as f64, sy / cnt as f64)
            } else {
                (core.field.w * 0.5, core.field.h * 0.5)
            }
        };
        let (rx, ry) = Self::edge_point_near(&core.field, kx, ky);
        let facing = (ky - ry).atan2(kx - rx);
        {
            let f = form_mut(core, world, fi);
            f.fled_t = None;
            f.rout_hold = false;
            f.state = MoraleState::Steady;
            f.pressure = 0.0;
            f.press_clock = core.time;
            f.press_budget = cfg::PRESS_GAIN_MAX;
            f.anchor_x = rx;
            f.anchor_y = ry;
            f.facing = facing;
            f.lat_facing = facing;
            f.dest = Some((kx, ky));
            f.dest_anchor = None;
            f.dest_slots = None;
            f.contact = false;
        }
        Battle::compute_slots(core, world, fi);
        let slot_pos: Vec<(f64, f64)> = {
            let f = form(core, world, fi);
            f.slots.iter().map(|s| (s.x, s.y)).collect()
        };
        let members = form(core, world, fi).members.clone();
        for &mi in &members {
            let (was_fled, slot) = {
                let m = mem(core, world, mi);
                (m.fled == Some(true), m.slot)
            };
            if !was_fled {
                continue;
            }
            let m = mem_mut(core, world, mi);
            m.dead = false;
            m.fled = None;
            m.in_contact = false;
            m.fatigue = m.fatigue_cap;
            let (sx, sy) = slot_pos
                .get(slot.max(0) as usize)
                .copied()
                .unwrap_or((rx, ry));
            m.x = sx;
            m.y = sy;
            m.vx = 0.0;
            m.vy = 0.0;
            m.dev = 0.0;
        }
    }

    /// phase 8 — the formation lifecycle: the prune (annihilated cohorts
    /// leave the roster), the rout return (the 1:00 clock, plan 04 §4d), and
    /// the general collapse (D54: the king dead and the strength at or under
    /// COLLAPSE_RATIO of the enemy's → every live formation breaks, the army
    /// is defeated).  Runs after the combat phase so this tick's exits and
    /// kills count.
    pub fn lifecycle_phase(core: &mut CoreState, world: &mut World) {
        let now = core.time;
        let n = core.formations.len();
        // the all-out stamp + the 1:00 return
        for fi in 0..n {
            let (removed, state, fled_t, members) = {
                let f = form(core, world, fi);
                (f.removed, f.state, f.fled_t, f.members.clone())
            };
            if removed || state != MoraleState::Routing {
                continue;
            }
            let living = members
                .iter()
                .filter(|&&mi| !mem(core, world, mi).dead)
                .count();
            let fled = members
                .iter()
                .filter(|&&mi| mem(core, world, mi).fled == Some(true))
                .count();
            if living == 0 && fled > 0 {
                match fled_t {
                    None => {
                        form_mut(core, world, fi).fled_t = Some(now);
                    }
                    Some(t0) if now >= t0 + cfg::RETURN_AFTER => {
                        Self::rout_return(core, world, fi);
                    }
                    _ => {}
                }
            }
        }
        // the prune: annihilated cohorts (every man killed, none fled)
        for fi in 0..n {
            let (removed, members) = {
                let f = form(core, world, fi);
                (f.removed, f.members.clone())
            };
            if removed || members.is_empty() {
                continue;
            }
            let any_living = members.iter().any(|&mi| !mem(core, world, mi).dead);
            let any_fled = members
                .iter()
                .any(|&mi| mem(core, world, mi).fled == Some(true));
            if !any_living && !any_fled {
                let army = form(core, world, fi).army;
                form_mut(core, world, fi).removed = true;
                core.armies[army].formations.retain(|&x| x != fi);
            }
        }
        // the general collapse (D54)
        for army in 0..2usize {
            if core.armies[army].defeated {
                continue;
            }
            let living = Self::living_field_strength(core, world, army);
            let pending = Self::pending_return_count(core, world, army);
            let enemy = Self::living_field_strength(core, world, army ^ 1);
            let king_dead = Self::king_is_dead(core, world, army);
            let collapse = if king_dead {
                living as f64 <= cfg::COLLAPSE_RATIO * enemy as f64
            } else {
                // a king-less army (test musters) loses by annihilation
                living == 0 && pending == 0
            };
            if !collapse {
                continue;
            }
            core.armies[army].defeated = true;
            let roster = core.armies[army].formations.clone();
            for &fi in &roster {
                let f = form(core, world, fi);
                if f.removed || f.state == MoraleState::Routing {
                    continue;
                }
                let living = f
                    .members
                    .iter()
                    .filter(|&&mi| !mem(core, world, mi).dead)
                    .count();
                if living == 0 {
                    continue;
                }
                // the collapse overrides every hold (D54: every formation breaks and runs)
                form_mut(core, world, fi).rout_hold = false;
                crate::combat::break_cohort(core, world, fi, None);
            }
        }
    }

    /// phase 7 — formation-level systems (staggered every 2nd tick per
    /// formation: cohesion now, morale flow in plan 03)
    pub fn formation_systems(core: &mut CoreState, world: &mut World, dt: f64) {
        for fi in 0..core.formations.len() {
            let (stagger, empty, removed, dirty, stats_t) = {
                let f = form(core, world, fi);
                (
                    (core.tick + f.id as u64).is_multiple_of(2),
                    f.members.is_empty(),
                    f.removed,
                    f.dirty,
                    f.stats_t,
                )
            };
            if removed || empty {
                continue;
            }
            if stagger {
                Self::update_cohesion(core, world, fi, dt * 2.0);
                // updateMorale — plan 03 (no combat → no morale flow in courses)
            }
            // JS: this.time - (f.statsT || -9) > 0.5 — statsT 0.0 is falsy → -9
            let st = if stats_t != 0.0 { stats_t } else { -9.0 };
            if dirty && core.time - st > 0.5 {
                let now = core.time;
                Self::recompute_stats(core, world, fi);
                let f = form_mut(core, world, fi);
                f.dirty = false;
                f.stats_t = now;
            }
        }
    }

    /// updateCohesion — D43 the physical cohesion law: a man's cohesion is the
    /// quality of his nearest allies' spacing (perfect pitch = 1.0; too far or
    /// too close both bleed it), computed per man and averaged into the
    /// formation's read.  Per-man, because the broken flank fights worse
    /// (melee_blow reads the man's own cohesion).  The march keeps mean_dev
    /// (the slot read) — the COHESION VALUE is the physical law now.
    pub fn update_cohesion(core: &mut CoreState, world: &mut World, fi: usize, dt: f64) {
        let n = form(core, world, fi).members.len();
        if n == 0 {
            return;
        }
        let spacing = form(core, world, fi).spacing.max(1.0);
        let radius = spacing * 2.6;
        let tol = spacing * 1.5; // a 50% spacing error saturates one neighbor's weight
        let near_k = 4usize; // the drilled block's own nearest ring
        let mut sum = 0.0f64;
        let mut ids: Vec<u32> = Vec::new();
        let mut dists: Vec<f64> = Vec::new();
        for &mi in &form(core, world, fi).members.clone() {
            let m = mem(core, world, mi);
            let (mx, my) = (m.x, m.y);
            if m.dead {
                mem_mut(core, world, mi).coh = 100.0;
                continue;
            }
            core.grid.query_circle(mx, my, radius, &mut ids);
            dists.clear();
            for &id in &ids {
                let j = id as usize;
                if j == mi {
                    continue;
                }
                let o = mem(core, world, j);
                if o.dead || o.formation != fi {
                    continue;
                }
                let dx = o.x - mx;
                let dy = o.y - my;
                let d = (dx * dx + dy * dy).sqrt();
                // D43 occlusion (plan 04 slice 2): a neighbor screened by another friendly standing near the midpoint doesn't count — two formations sharing ground both lose their networks
                let mid_x = (mx + o.x) * 0.5;
                let mid_y = (my + o.y) * 0.5;
                let mut occluded = false;
                for &k in &ids {
                    if k == id || k == mi as u32 {
                        continue;
                    }
                    let p = mem(core, world, k as usize);
                    if p.dead || p.formation != fi {
                        continue;
                    }
                    let pdx = p.x - mid_x;
                    let pdy = p.y - mid_y;
                    if pdx * pdx + pdy * pdy < (spacing * 0.55).powi(2) {
                        occluded = true;
                        break;
                    }
                }
                if occluded {
                    continue;
                }
                dists.push(d);
            }
            dists.sort_by(|a, b| a.total_cmp(b));
            let coh = if dists.is_empty() {
                1.0 // no allies in reach — nothing violates the pitch
            } else {
                let k = dists.len().min(near_k);
                let mean_dev =
                    dists[..k].iter().map(|d| (d - spacing).abs()).sum::<f64>() / k as f64;
                (1.0 - mean_dev / tol).clamp(0.0, 1.0)
            };
            mem_mut(core, world, mi).coh = coh * 100.0;
            sum += coh;
        }
        let mean = sum / n as f64;
        let mean_dev = form(core, world, fi)
            .members
            .iter()
            .map(|&mi| mem(core, world, mi).dev)
            .sum::<f64>()
            / n as f64;
        let f = form_mut(core, world, fi);
        // the slot read stays for the march's own diagnostics (the lattice at the moving anchor) — the COHESION VALUE is the physical law (D43)
        f.mean_dev = mean_dev;
        let geo = mean * 100.0;
        f.shock = (f.shock - 0.35 * dt).max(0.0);
        let val = (geo - f.shock).clamp(0.0, 1.0) * 100.0;
        f.cohesion += (val - f.cohesion) * (dt * 4.0).min(1.0);
    }
}

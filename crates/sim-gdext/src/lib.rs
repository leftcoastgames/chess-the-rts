//! sim-gdext
//! Produces: the GDExtension bridge — the SimHost node, Godot's one door into
//! the simulation (reset / step / reads).  The bridge depends on sim-core;
//! sim-core never depends on the bridge (boundary law).
//! Consumes: godot (gdext 0.5, API 4.5), sim-core.

use godot::prelude::*;
use sim_core::SimWorld;

struct ChessSimExtension;

#[gdextension]
unsafe impl ExtensionLibrary for ChessSimExtension {}

/// Godot's handle on the simulation.  The view reads snapshots and pushes
/// orders; it never touches the ECS directly.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct SimHost {
    sim: Option<SimWorld>,
    base: Base<Node>,
}

#[godot_api]
impl INode for SimHost {
    fn init(base: Base<Node>) -> Self {
        Self { sim: None, base }
    }
}

#[godot_api]
impl SimHost {
    /// Muster the founding demo (two pawn cohorts crossing) under `seed`.
    #[func]
    pub fn reset(&mut self, seed: u32) {
        self.sim = Some(SimWorld::demo(seed));
    }

    /// Advance the simulation one fixed tick (1/30 s).  The view calls this on
    /// its own fixed-step accumulator — never once per frame.
    #[func]
    pub fn step(&mut self) {
        if let Some(sim) = self.sim.as_mut() {
            sim.step();
        }
    }

    /// Ticks simulated so far.
    #[func]
    pub fn tick(&self) -> i64 {
        self.sim.as_ref().map_or(0, |s| s.tick() as i64)
    }

    /// Live member count.
    #[func]
    pub fn member_count(&self) -> i32 {
        self.sim.as_ref().map_or(0, |s| s.member_count() as i32)
    }

    /// Every live member's position as Vector2s (f64 → f32 at the boundary).
    #[func]
    pub fn member_positions(&self) -> PackedVector2Array {
        let mut arr = PackedVector2Array::new();
        let Some(sim) = self.sim.as_ref() else {
            return arr;
        };
        for (x, y) in sim.member_positions() {
            arr.push(Vector2::new(x as f32, y as f32));
        }
        arr
    }

    /// Mean slot deviation in px — the slice's health read, for on-screen debug.
    #[func]
    pub fn mean_slot_dev(&self) -> f64 {
        self.sim.as_ref().map_or(0.0, |s| s.mean_slot_dev())
    }
}

//! sim-gdext
//! Produces: the GDExtension bridge — the SimHost node, Godot's one door into
//! the simulation (reset / step / reads).  The bridge depends on sim-core;
//! sim-core never depends on the bridge (boundary law).
//! Consumes: godot (gdext 0.5, API 4.5), sim-core.

use godot::prelude::*;
use sim_core::battle::Battle;
use sim_core::courses;

struct ChessSimExtension;

#[gdextension]
unsafe impl ExtensionLibrary for ChessSimExtension {}

/// Godot's handle on the simulation.  The view reads snapshots and pushes
/// orders; it never touches the engine's internals directly.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct SimHost {
    battle: Option<Battle>,
    base: Base<Node>,
}

#[godot_api]
impl INode for SimHost {
    fn init(base: Base<Node>) -> Self {
        Self { battle: None, base }
    }
}

#[godot_api]
impl SimHost {
    /// Load the founding course posed and ordered (GAP-WIDE L1).  The seed
    /// argument is vestigial — course fields are painted, not generated.
    #[func]
    pub fn reset(&mut self, seed: u32) {
        let _ = seed;
        self.load_course("GAP-WIDE".to_string(), 1);
    }

    /// Load a scripted course posed and ordered — the `?course=` equivalent.
    #[func]
    pub fn load_course(&mut self, course: String, level: i32) {
        let (mut b, watches) = courses::build_course(&course, level.max(1) as usize);
        for wch in &watches {
            if let Some((ox, oy)) = wch.order {
                b.order_move(wch.formation, ox, oy);
            }
        }
        self.battle = Some(b);
    }

    /// Advance the simulation one fixed tick (1/30 s).  The view calls this on
    /// its own fixed-step accumulator — never once per frame.
    #[func]
    pub fn step(&mut self) {
        if let Some(b) = self.battle.as_mut() {
            b.update(1.0 / 30.0);
        }
    }

    /// Ticks simulated so far.
    #[func]
    pub fn tick(&self) -> i64 {
        self.battle.as_ref().map_or(0, |b| b.core().tick as i64)
    }

    /// Live member count.
    #[func]
    pub fn member_count(&self) -> i32 {
        self.battle
            .as_ref()
            .map_or(0, |b| b.core().members.len() as i32)
    }

    /// Formation count.
    #[func]
    pub fn formation_count(&self) -> i32 {
        self.battle
            .as_ref()
            .map_or(0, |b| b.core().formations.len() as i32)
    }

    /// Every live member's position as Vector2s (f64 → f32 at the boundary).
    #[func]
    pub fn member_positions(&self) -> PackedVector2Array {
        let mut arr = PackedVector2Array::new();
        if let Some(b) = self.battle.as_ref() {
            for (i, _) in b.core().members.iter().enumerate() {
                let m = b.mem(i);
                if m.dead {
                    continue;
                }
                arr.push(Vector2::new(m.x as f32, m.y as f32));
            }
        }
        arr
    }

    /// The per-member cohort index, parallel to member_positions.
    #[func]
    pub fn member_formations(&self) -> PackedInt32Array {
        let mut arr = PackedInt32Array::new();
        if let Some(b) = self.battle.as_ref() {
            for (i, _) in b.core().members.iter().enumerate() {
                let m = b.mem(i);
                if m.dead {
                    continue;
                }
                arr.push(m.formation as i32);
            }
        }
        arr
    }

    /// The per-member army index (0 red / 1 blue), parallel to
    /// member_positions — the view colors men by their army, never by index.
    #[func]
    pub fn member_armies(&self) -> PackedInt32Array {
        let mut arr = PackedInt32Array::new();
        if let Some(b) = self.battle.as_ref() {
            let army_of: Vec<i32> = (0..b.core().formations.len())
                .map(|fi| b.form(fi).army as i32)
                .collect();
            for (i, _) in b.core().members.iter().enumerate() {
                let m = b.mem(i);
                if m.dead {
                    continue;
                }
                arr.push(army_of[m.formation]);
            }
        }
        arr
    }

    /// The painted terrain dimensions — pair with field_tiles().
    #[func]
    pub fn field_cols(&self) -> i32 {
        self.battle
            .as_ref()
            .map_or(0, |b| b.core().field.cols as i32)
    }

    #[func]
    pub fn field_rows(&self) -> i32 {
        self.battle
            .as_ref()
            .map_or(0, |b| b.core().field.rows as i32)
    }

    /// The terrain tiles, row-major, cols × rows — 04_world.js TILE_COLOR
    /// gives the palette; the view paints the field under the men.
    #[func]
    pub fn field_tiles(&self) -> PackedByteArray {
        let mut tiles = PackedByteArray::new();
        if let Some(b) = self.battle.as_ref() {
            for &t in &b.core().field.tiles {
                tiles.push(t);
            }
        }
        tiles
    }

    /// Mean formation mean_dev in px — the slice's health read, for on-screen
    /// debug.
    #[func]
    pub fn mean_slot_dev(&self) -> f64 {
        let Some(b) = self.battle.as_ref() else {
            return 0.0;
        };
        if b.core().formations.is_empty() {
            return 0.0;
        }
        let sum: f64 = (0..b.core().formations.len())
            .map(|fi| b.form(fi).mean_dev)
            .sum();
        sum / b.core().formations.len() as f64
    }

    /// The h1 determinism witness (FNV-1a 64 over every member's x/y/vx/vy and
    /// every anchor) — the smoke asserts it against the harness fixtures.
    #[func]
    pub fn position_hash(&self) -> String {
        self.battle
            .as_ref()
            .map_or("0000000000000000".to_string(), |b| b.trace_hash())
    }

    /// Issue a move order — the view's only write besides step().
    #[func]
    pub fn order_move(&mut self, formation: i32, x: f64, y: f64) {
        if let Some(b) = self.battle.as_mut() {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                b.order_move(fi, x, y);
            }
        }
    }
}

//! formation.rs
//! Produces: the Formation component — a rigid body: an anchor pose (position +
//! facing) and a fixed slot lattice hanging off it (03_sim.js port skeleton).
//! A slot always sits at the same place RELATIVE to the pose, so the only things
//! that move a man's target are the body translating, wheeling, or a reform.
//! Consumes: sim-data (unit stats, cfg), math, member.

use crate::math::F64x2;
use crate::member::MoraleState;
use bevy_ecs::prelude::*;

/// One cohort's muster sheet — the bundle `SimWorld::spawn_formation` takes.
#[derive(Clone, Copy, Debug)]
pub struct Muster {
    /// 0 = red (player, west), 1 = blue (AI, east)
    pub army: u8,
    pub type_key: &'static str,
    /// soldiers in the cohort
    pub men: u32,
    pub x: f64,
    pub y: f64,
    /// rad; 0 looks along +x
    pub facing: f64,
    pub name: &'static str,
}

#[derive(Component, Debug)]
pub struct Formation {
    pub id: u32,
    /// 0 = red (player, west), 1 = blue (AI, east)
    pub army: u8,
    pub name: &'static str,
    pub anchor: F64x2,
    /// rad; 0 looks along +x (the player's army stands at the west edge)
    pub facing: f64,
    /// anchor velocity (px/s), acceleration-limited
    pub avx: f64,
    pub avy: f64,
    pub dest: Option<F64x2>,
    pub dest_facing: Option<f64>,
    /// files (frontage) — 0 until the lattice is set
    pub files: u32,
    pub spacing: f64,
    /// the body's own walk (≤ the men's: holding a slot never requires running)
    pub speed: f64,
    pub bound_radius: f64,
    pub turn_rate: f64,
    pub cohesion: f64,
    pub shock: f64,
    pub morale: f64,
    pub morale_base: f64,
    pub state: MoraleState,
    pub members: Vec<Entity>,
}

/// Lattice geometry helpers (SKELETON: the full recomputeStats port — frontage
/// rules, depth floors, dominant-type stats — is plan 01).
impl Formation {
    /// A roughly square lattice: files ≈ √men.
    pub fn lattice_files(men: u32) -> u32 {
        (men as f64).sqrt().ceil().max(1.0) as u32
    }

    /// Row pitch = spacing × 1.5 (the prototype's pawnL defaults: spacing 14,
    /// depth 21).  Local +x is forward along the facing, +y to the right; ranks
    /// stack behind the anchor, files centered on it.
    pub fn slot_local(files: u32, slot: u32, spacing: f64) -> F64x2 {
        let file = f64::from(slot % files);
        let rank = f64::from(slot / files);
        F64x2::new(
            -rank * spacing * 1.5,
            (file - f64::from(files - 1) / 2.0) * spacing,
        )
    }

    /// Radius of the circle covering the lattice (kept ≥ 20 px).
    pub fn bound_radius(files: u32, ranks: u32, spacing: f64) -> f64 {
        let half_front = f64::from(files) * spacing * 0.5;
        let half_depth = f64::from(ranks) * spacing * 1.5 * 0.5;
        (half_front.max(half_depth)).max(20.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lattice_centers_on_the_anchor() {
        let files = Formation::lattice_files(16); // 4×4
        assert_eq!(files, 4);
        let mut sum_x = 0.0;
        let mut sum_y = 0.0;
        for slot in 0..16 {
            let l = Formation::slot_local(files, slot, 13.0);
            sum_x += l.x;
            sum_y += l.y;
        }
        // ranks behind (negative forward), files centered on the facing line
        assert!(sum_x < 0.0);
        assert!(sum_y.abs() < 1e-9);
        // slot 0: front rank, leftmost file
        let l0 = Formation::slot_local(files, 0, 13.0);
        assert_eq!(l0.x, 0.0);
        assert_eq!(l0.y, -1.5 * 13.0);
    }
}

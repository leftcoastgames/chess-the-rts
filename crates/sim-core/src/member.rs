//! member.rs
//! Produces: the Member component — one soldier; a faithful subset of the JS
//! prototype's 03_sim.js Member (movement fields now; combat fields carried as
//! defaults — the full port is plans 01/03).
//! Consumes: sim-data (unit stats), math (F64x2), bevy_ecs.

use crate::math::F64x2;
use bevy_ecs::prelude::*;

/// steady | wavering | routing — the JS string, typed.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoraleState {
    Steady,
    Wavering,
    Routing,
}

/// One soldier.  Field names follow the JS Member so the port reads 1:1 against
/// docs/reference/js-prototype/03_sim.js.
#[derive(Component, Debug)]
pub struct Member {
    /// NEXT_ID — globally unique, assigned in spawn order
    pub id: u32,
    pub type_key: &'static str,
    /// t.speed — walking pace px/s
    pub speed: f64,
    pub hp: u8,
    pub stamina: f64,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    /// f — the formation this man belongs to
    pub formation: Entity,
    /// slot index into the lattice
    pub slot: u32,
    /// the man's place relative to the anchor pose (local +x forward, +y right)
    pub slot_local: F64x2,
    pub state: MoraleState,
    pub morale: f64,
    /// current slot deviation (px)
    pub dev: f64,
    /// seconds spent barely moving while wanting to
    pub stuck_t: f64,
    pub dead: bool,
}

//! sim-core
//! Produces: the deterministic field-battle simulation — formations, members,
//! movement, (later) traffic, combat and morale on bevy_ecs.
//! Consumes: sim-data (the ONE table) and bevy_ecs.  NEVER godot (boundary law,
//! enforced by tools/check.sh).

#![forbid(unsafe_code)]

pub mod formation;
pub mod grid;
pub mod math;
pub mod member;
pub mod rng;
pub mod systems;
pub mod world;

pub use formation::{Formation, Muster};
pub use math::F64x2;
pub use member::{Member, MoraleState};
pub use rng::Mulberry32;
pub use world::SimWorld;

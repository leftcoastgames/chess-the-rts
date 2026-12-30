//! sim-core
//! Produces: the deterministic field-battle simulation — formations, members,
//! movement, (later) traffic, combat and morale on bevy_ecs. Consumes: sim-data (the ONE table) and bevy_ecs.  NEVER godot (boundary law, enforced by tools/check.sh).

#![forbid(unsafe_code)]

pub mod ai;
pub mod anchor;
pub mod battle;
pub mod charge;
pub mod combat;
pub mod contacts;
pub mod courses;
pub mod field;
pub mod grid;
pub mod lattice;
pub mod layout;
pub mod math;
pub mod movement;
pub mod names;
pub mod orders;
pub mod passage;
pub mod ranged;
pub mod resolver;
pub mod rng;
pub mod routes;
pub mod styles;
pub mod terrain;
pub mod trials;
pub mod v8_trig;
pub mod view_terrain;

pub use battle::MoraleState;
pub use math::F64x2;
pub use rng::Mulberry32;

//! sim-core
//! Produces: the deterministic field-battle simulation — formations, members,
//! movement, (later) traffic, combat and morale on bevy_ecs.
//! Consumes: sim-data (the ONE table) and bevy_ecs.  NEVER godot (boundary law,
//! enforced by tools/check.sh).

#![forbid(unsafe_code)]

pub mod anchor;
pub mod battle;
pub mod contacts;
pub mod courses;
pub mod dress;
pub mod field;
pub mod formation;
pub mod grid;
pub mod lattice;
pub mod layout;
pub mod math;
pub mod member;
pub mod movement;
pub mod rng;
pub mod routes;
pub mod systems;
pub mod terrain;
pub mod traffic;
pub mod v8_trig;
pub mod world;

pub use formation::{Formation, Muster};
pub use math::F64x2;
pub use member::{Member, MoraleState};
pub use rng::Mulberry32;
pub use world::SimWorld;

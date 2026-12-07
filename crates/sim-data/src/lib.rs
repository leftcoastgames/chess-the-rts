//! sim-data
//! The ONE table — every tuning constant, unit stat, terrain rule and scenario
//! the simulation reads, ported from the JS prototype's 02_data.js.
//! Consumes: nothing (pure data crate; zero dependencies by boundary law).

pub mod config;
pub mod tables;

pub use config::cfg;
pub use tables::{
    COH_BANDS, CohBand, SCENARIOS, Scenario, SideEntry, TERRAIN, TYPES, TerrainType, UnitType,
    chess_sides, unit,
};

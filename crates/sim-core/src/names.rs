//! names.rs
//! Produces: the Dwarf-Flavored formation names — the verbatim 01_util.js
//! makeName port (ADJ/NOUN/OF tables + the three shape picks, drawn in the
//! JS's exact order), deterministic from the battle's seeded rng.
//! Consumes: rng.rs (Mulberry32).  Oracle: tests/reference/names.json
//! (JS-generated vectors, the 01a pattern).

use crate::rng::Mulberry32;

const ADJ: &[&str] = &[
    "Gilded",
    "Sorrowful",
    "Bronze",
    "Ashen",
    "Grim",
    "Verdant",
    "Hollow",
    "Ivory",
    "Salted",
    "Broken",
    "Iron",
    "Silent",
    "Bleak",
    "Amber",
    "Feral",
    "Molten",
];
const NOUN: &[&str] = &[
    "Cheeses", "Wells", "Wolves", "Oaths", "Banners", "Antlers", "Lanterns", "Bells", "Moors",
    "Comets", "Anvils", "Goblets", "Thorns", "Pilgrims", "Hinges", "Vultures",
];
const OF: &[&str] = &[
    "Wells",
    "Sorrow",
    "Ash",
    "Salt",
    "Bone",
    "Hunger",
    "Moors",
    "Old Rust",
    "Vale",
    "Molten Gold",
];

/// 01_util.js makeName — 55% "The Adj Noun", 30% "The Noun of Of", 15%
/// "The Adj Of"; the shape draw comes first, then one draw per word.
pub fn make_name(rng: &mut Mulberry32) -> String {
    let r = rng.f64();
    if r < 0.55 {
        format!("The {} {}", pick(rng, ADJ), pick(rng, NOUN))
    } else if r < 0.85 {
        format!("The {} of {}", pick(rng, NOUN), pick(rng, OF))
    } else {
        format!("The {} {}", pick(rng, ADJ), pick(rng, OF))
    }
}

/// JS `(rng() * len) | 0` — truncate toward zero on a non-negative draw.
fn pick(rng: &mut Mulberry32, table: &[&str]) -> String {
    table[(rng.f64() * table.len() as f64) as usize].to_string()
}

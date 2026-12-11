//! names_fixture.rs
//! Produces: the makeName oracle check — the port must produce the exact
//! Dwarf-Flavored names the archived prototype's own 01_util.js generates
//! for the same seeds (the 01a fixture pattern; regenerate via
//! tools/gen_name_fixture.mjs).
//! Consumes: sim-core names::make_name, rng::Mulberry32.
use sim_core::names::make_name;
use sim_core::rng::Mulberry32;

#[test]
fn names_match_the_js_vectors() {
    let fx: serde_json::Value = serde_json::from_str(include_str!("reference/names.json"))
        .expect("the names fixture must parse");
    for (seed, names) in fx.as_object().expect("fixture must be an object") {
        let mut rng = Mulberry32::new(seed.parse::<u32>().expect("seed"));
        for want in names.as_array().expect("names array") {
            let got = make_name(&mut rng);
            assert_eq!(
                got,
                want.as_str().expect("name string"),
                "seed {} diverged",
                seed
            );
        }
    }
}

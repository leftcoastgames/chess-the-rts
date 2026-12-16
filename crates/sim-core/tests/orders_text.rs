//! orders_text.rs
//! Produces: the D34 marching-orders read gate — each state names its drill command (the halt standing, the march in flight) and the primary line ends the way a drill command ends.
//! Consumes: sim_core::styles, sim_core::trials.
use sim_core::styles::Style;
use sim_core::trials;

const EPS: f64 = 1.0 / 30.0;

#[test]
fn the_orders_read_names_the_states() {
    // standing: the halt — the trial's order cleared, the cohort at rest
    let (mut b, watches) = trials::setup_trial_with("SOLO-PLAIN", 1, Style::Smooth);
    let fi = watches[0].formation;
    b.order_stop(fi);
    for _ in 0..30 {
        b.update(EPS);
    }
    let halt = b.march_orders(fi);
    assert_eq!(
        halt,
        vec!["COMPANY, HALT"],
        "a standing cohort reads the halt, got {halt:?}"
    );
    // in flight: the march — the trial's own order, past the planning pause
    let (mut b, watches) = trials::setup_trial_with("SOLO-PLAIN", 1, Style::Smooth);
    let fi = watches[0].formation;
    for _ in 0..60 {
        b.update(EPS);
    }
    let march = b.march_orders(fi);
    assert!(
        !march.is_empty(),
        "a cohort in flight reads at least one command"
    );
    assert!(
        march[0].ends_with("MARCH"),
        "the primary command on the march ends in MARCH, got {march:?}"
    );
    println!("  SOLO-PLAIN L1 in flight reads {march:?}");
    // the halt mid-march returns the block to the halt's words
    b.order_stop(fi);
    for _ in 0..30 {
        b.update(EPS);
    }
    let halt2 = b.march_orders(fi);
    assert_eq!(
        halt2,
        vec!["COMPANY, HALT"],
        "a halted-in-march cohort reads the halt again, got {halt2:?}"
    );
}

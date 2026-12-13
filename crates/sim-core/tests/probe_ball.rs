//! probe_ball.rs — diagnostic: what state each ball cohort ends in, per style (dest live? anchor distance? mean dev? pressed men?).  SCRATCH (turn 2): the reproduction recipe for the ball verdicts; run:
//!   PROBE_BALL=1 cargo test -p sim-core --test probe_ball -- --nocapture
//! Gated like its probe siblings (prints only — the full ball windows × six styles cost real minutes in the default suite).
use sim_core::styles::Style;
use sim_core::trials;

#[test]
fn probe_ball_states() {
    // scratch prints only — gated behind PROBE_BALL=1 like its siblings (prints alone cost real minutes in the default suite)
    if std::env::var("PROBE_BALL").is_err() {
        return;
    }
    for &style in Style::ALL {
        let (mut b, watches) = trials::setup_trial("BALL-LINE", 1);
        b.set_style(style);
        let ticks = trials::window_ticks("BALL-LINE", 1);
        for _ in 0..ticks {
            b.update(1.0 / 30.0);
        }
        eprintln!("=== {} BALL-LINE after {ticks} ticks", style.key());
        for w in &watches {
            let f = b.form(w.formation);
            let (dx, _dy) = match f.dest {
                Some((x, y)) => (
                    ((f.anchor_x - x).powi(2) + (f.anchor_y - y).powi(2)).sqrt(),
                    0.0,
                ),
                None => (-1.0, 0.0),
            };
            let pressed = f
                .members
                .iter()
                .filter(|&&mi| b.mem(mi).mover_t > 0.0)
                .count();
            eprintln!(
                "  {}: dest={} anchor_off={:.2} mean_dev={:.1} pressed={}/{} worst_man_true={:.2} worst_slot_vs_true={:.2} files={} ranks={}",
                w.name,
                f.dest.is_some(),
                dx,
                f.mean_dev,
                pressed,
                f.members.len(),
                {
                    // the completion deltas, computed here
                    let mut worst_man = 0.0f64;
                    let mut worst_slot = 0.0f64;
                    if let Some(ds) = &f.dest_slots {
                        for &mi in &f.members {
                            let m = b.mem(mi);
                            let si = m.slot;
                            if si < 0 || (si as usize) >= ds.len() {
                                continue;
                            }
                            worst_man = worst_man.max(
                                ((ds[si as usize].0 - m.x).powi(2)
                                    + (ds[si as usize].1 - m.y).powi(2))
                                .sqrt(),
                            );
                            if (si as usize) < f.slots.len() {
                                worst_slot = worst_slot.max(
                                    ((f.slots[si as usize].x - ds[si as usize].0).powi(2)
                                        + (f.slots[si as usize].y - ds[si as usize].1).powi(2))
                                    .sqrt(),
                                );
                            }
                        }
                    }
                    let _ = worst_man; // printed below via the format args
                    worst_man
                },
                {
                    let mut worst_slot = 0.0f64;
                    if let Some(ds) = &f.dest_slots {
                        for &mi in &f.members {
                            let si = b.mem(mi).slot;
                            if si < 0 || (si as usize) >= ds.len() || (si as usize) >= f.slots.len()
                            {
                                continue;
                            }
                            worst_slot = worst_slot.max(
                                ((f.slots[si as usize].x - ds[si as usize].0).powi(2)
                                    + (f.slots[si as usize].y - ds[si as usize].1).powi(2))
                                .sqrt(),
                            );
                        }
                    }
                    worst_slot
                },
                f.files,
                f.lattice_ranks
            );
        }
    }
}

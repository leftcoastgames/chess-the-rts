//! probe_passage.rs — SCRATCH (turn 3): the passage-of-lines numbers per style × level × passage course, printed as a table.  Run:
//!   PROBE_PASSAGE=1 cargo test -p sim-core --release --test probe_passage -- --nocapture   (optional: PASSAGE_LEVELS=1,2,3,4  PASSAGE_STYLES=BASE,DRILL  PASSAGE_COURSES=PASSAGE-FRONT,...)
//! Consumes: sim_core::trials (the passage four), sim_core::styles (the dial).
use sim_core::styles::Style;
use sim_core::trials::{self, TRIALS};
use std::time::Instant;

fn env_list(key: &str, default: &str) -> Vec<String> {
    std::env::var(key)
        .unwrap_or_else(|_| default.to_string())
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

#[test]
fn probe_passage() {
    // a scratch probe: off in the plain suite, on for the verification run
    if std::env::var("PROBE_PASSAGE").is_err() {
        eprintln!("probe_passage: skipped (set PROBE_PASSAGE=1 to run it)");
        return;
    }
    let levels: Vec<usize> = env_list("PASSAGE_LEVELS", "1,2,3,4")
        .iter()
        .map(|s| s.parse().unwrap())
        .collect();
    let style_keys = env_list("PASSAGE_STYLES", "BASE,SWARM,GOVERNED,YIELD,DRILL,GOVDRILL");
    let course_filter = env_list("PASSAGE_COURSES", "");
    println!(
        "{:<14} {:<2} {:<9} {:<9} {:>6} {:>6} {:>6} {:>6} {:>5} {:>5} {:>6} | {:>7} {:>7} {:>6} {:>5} {:>5} | {:>6}",
        "course",
        "L",
        "style",
        "role",
        "arr",
        "land",
        "vavg",
        "vmin",
        "cAvg",
        "cMin",
        "stuck",
        "dispMax",
        "dispEnd",
        "cohMin",
        "stuck",
        "ct%",
        "ms/kt"
    );
    for course in TRIALS.iter().filter(|c| trials::family(c) == "passage") {
        if !course_filter.is_empty() && !course_filter.iter().any(|c| c == course) {
            continue;
        }
        for &level in &levels {
            for key in &style_keys {
                let style: Style = match key.as_str() {
                    "BASE" => Style::Base,
                    "SWARM" => Style::Swarm,
                    "GOVERNED" => Style::Governed,
                    "YIELD" => Style::Yield,
                    "DRILL" => Style::Drill,
                    "GOVDRILL" => Style::GovernedDrill,
                    other => panic!("unknown style {other}"),
                };
                let ticks = trials::window_ticks(course, level);
                let (mut b, watches) = trials::setup_trial(course, level);
                b.set_style(style);
                let nw = watches.len();
                let is_mover: Vec<bool> = watches
                    .iter()
                    .map(|w| w.order.is_some() || w.place.is_some())
                    .collect();
                let mut arrive = vec![None::<f64>; nw];
                let mut land = vec![None::<f64>; nw];
                let mut vsum = vec![0.0f64; nw];
                let mut vn = vec![0usize; nw];
                let mut csum = vec![0.0f64; nw];
                let mut cn = vec![0usize; nw];
                let mut cmin = vec![f64::INFINITY; nw];
                let mut stmax = vec![0.0f64; nw];
                let mut ctsum = vec![0.0f64; nw];
                let mut dmax = vec![0.0f64; nw];
                let mut dend = vec![0.0f64; nw];
                let mut drift = vec![0.0f64; nw];
                let mut home: Vec<Option<Vec<(f64, f64)>>> = vec![None; nw];
                let mut settled_at = vec![None::<f64>; nw];
                let mut peak_mean = vec![0.0f64; nw];
                let mut plan_stat: Vec<Option<(f64, f64, usize)>> = vec![None; nw];
                let t0 = Instant::now();
                for tick in 0..ticks {
                    b.update(1.0 / 30.0);
                    let t = (tick + 1) as f64 / 30.0;
                    for (k, w) in watches.iter().enumerate() {
                        let f = b.form(w.formation);
                        let members = f.members.clone();
                        if !is_mover[k] {
                            let mut press = false;
                            for &mi in &members {
                                let m = b.mem(mi);
                                if m.contact_t > 0.0 || m.mover_t > 0.0 {
                                    press = true;
                                    break;
                                }
                            }
                            // the stand: every man's place the first tick the muster dress has settled (P16 moves a stand BEFORE anyone touches it, so "the last tick before contact" is no longer its home)
                            if settled_at[k].is_none() {
                                if f.mean_dev < 0.5 && !press {
                                    settled_at[k] = Some(t);
                                    home[k] = Some(
                                        members
                                            .iter()
                                            .map(|&mi| (b.mem(mi).x, b.mem(mi).y))
                                            .collect(),
                                    );
                                } else {
                                    continue;
                                }
                            }
                            peak_mean[k] = peak_mean[k].max(f.mean_dev);
                            if plan_stat[k].is_none()
                                && let Some(fr) = &f.pass_frame
                            {
                                let total: f64 =
                                    fr.off.iter().map(|o| (o.0 * o.0 + o.1 * o.1).sqrt()).sum();
                                plan_stat[k] = Some((
                                    fr.walk,
                                    total / fr.off.len().max(1) as f64,
                                    fr.off
                                        .iter()
                                        .filter(|o| (o.0 * o.0 + o.1 * o.1).sqrt() > 0.5)
                                        .count(),
                                ));
                            }
                            let mut worst = 0.0f64;
                            if let Some(h) = &home[k] {
                                for (j, &mi) in members.iter().enumerate() {
                                    let m = b.mem(mi);
                                    let (px, py) = h.get(j).map_or((m.x, m.y), |p| *p);
                                    worst = worst.max((m.x - px).hypot(m.y - py));
                                }
                                drift[k] = drift[k].max(
                                    (f.anchor_x - b.form(w.formation).anchor_x)
                                        .hypot(f.anchor_y - b.form(w.formation).anchor_y),
                                );
                            }
                            dmax[k] = dmax[k].max(worst);
                            dend[k] = worst;
                            csum[k] += f.cohesion;
                            cn[k] += 1;
                            cmin[k] = cmin[k].min(f.cohesion);
                            let mut ct = 0usize;
                            for &mi in &members {
                                let m = b.mem(mi);
                                stmax[k] = stmax[k].max(m.stuck_t);
                                if m.contact_t > 0.0 {
                                    ct += 1;
                                }
                            }
                            ctsum[k] += ct as f64 / members.len().max(1) as f64;
                            continue;
                        }
                        if f.dest.is_none() {
                            if arrive[k].is_none() && f.avx.hypot(f.avy) < 0.6 {
                                arrive[k] = Some(t);
                            }
                            continue;
                        }
                        if land[k].is_none()
                            && let Some((dx, dy)) = f.dest
                            && (f.anchor_x - dx).hypot(f.anchor_y - dy) <= 0.6
                        {
                            land[k] = Some(t);
                        }
                        vsum[k] += f.avx.hypot(f.avy);
                        vn[k] += 1;
                        csum[k] += f.cohesion;
                        cn[k] += 1;
                        cmin[k] = cmin[k].min(f.cohesion);
                        let mut ct = 0usize;
                        for &mi in &members {
                            let m = b.mem(mi);
                            stmax[k] = stmax[k].max(m.stuck_t);
                            if m.contact_t > 0.0 {
                                ct += 1;
                            }
                            dmax[k] = dmax[k].max(m.dev);
                        }
                        ctsum[k] += ct as f64 / members.len().max(1) as f64;
                    }
                }
                let ms = t0.elapsed().as_secs_f64() * 1000.0 / ticks as f64;
                for (k, _w) in watches.iter().enumerate() {
                    let ct = if cn[k] > 0 {
                        ctsum[k] / cn[k] as f64 * 100.0
                    } else {
                        0.0
                    };
                    println!(
                        "{:<14} {:<2} {:<9} {:<9} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} | {:>7} {:>7} {:>6} {:>5} {:>5} | {:>6.1}   [{}]",
                        course,
                        level,
                        style.key(),
                        if is_mover[k] { "mover" } else { "holder" },
                        arrive[k].map(|v| format!("{v:.1}")).unwrap_or("NA".into()),
                        land[k].map(|v| format!("{v:.1}")).unwrap_or("NA".into()),
                        if vn[k] > 0 {
                            format!("{:.1}", vsum[k] / vn[k] as f64)
                        } else {
                            0.0.to_string()
                        },
                        0.0,
                        if cn[k] > 0 {
                            format!("{:.1}", csum[k] / cn[k] as f64)
                        } else {
                            0.0.to_string()
                        },
                        if cn[k] > 0 {
                            format!("{:.1}", cmin[k])
                        } else {
                            0.0.to_string()
                        },
                        format!("{:.2}", stmax[k]),
                        format!("{:.1}", dmax[k]),
                        if is_mover[k] {
                            "NA".to_string()
                        } else {
                            format!("{:.1}", dend[k])
                        },
                        if cn[k] > 0 { cmin[k] } else { 0.0 },
                        stmax[k],
                        ct,
                        ms,
                        if is_mover[k] {
                            String::new()
                        } else {
                            format!(
                                "walk {} mean {} mv {} | drift {:.2} peak_mean {:.1} settled {:.1}",
                                plan_stat[k].map_or(0.0, |p| p.0),
                                plan_stat[k].map_or(0.0, |p| p.1),
                                plan_stat[k].map_or(0, |p| p.2),
                                drift[k],
                                peak_mean[k],
                                settled_at[k].unwrap_or(0.0)
                            )
                        },
                    );
                }
            }
        }
    }
}

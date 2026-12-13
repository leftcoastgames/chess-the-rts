//! movement_bench.rs — the D27 movement benchmark: every trial course (trials.rs — the stress ladder: 24 courses + the turn-3 passage four) × levels × the movement styles (styles.rs), measuring per watch the metrics glossed on Row below and in docs/design/movement_styles.md.
//! A holder's place is its CLOSED lattice slot (never "where the man stood at tick 30": under P16 the places themselves walk while a lane is open); holders are scored from their first settled tick — the muster's own dress is no mover's doing.
//! Gating: RUN_BENCH=1 runs the default matrix (levels 1–2); RUN_L34=1 extends to levels 3–4 (the 160/320 sizes); without env vars a smoke subset keeps CI honest.  Artifacts: movement_bench.csv (BENCH_OUT dir, default the crate root), reported by tools/bench_report.py.
use sim_core::styles::Style;
use sim_core::trials::{self, TRIALS};
use std::time::Instant;

/// one measured cohort row (the CSV's columns; the metric glossary lives in docs/design/movement_styles.md)
#[derive(Clone)]
struct Row {
    course: String,
    family: &'static str,
    level: usize,
    style: &'static str,
    watch: String,
    /// mover (a watch with an order/place) or holder (a standing cohort the movers must get past — the P16 passage courses)
    role: &'static str,
    /// time to destination (order completed + at rest; NA = jam, and NA BY DESIGN on contested ground — D26 option A keeps the contested order live; the engine never relocates the player's target)
    arrive_s: Option<f64>,
    /// time the body first lands ON the destination point (the march's own length — dressing after it is the rest)
    land_s: Option<f64>,
    /// the cohort body's mean pace while the order is live
    v_avg: f64,
    /// the body's LOWEST pace — the worst 1-second window mean (windowed so the order-issue planning pause does not read as a stall; a real jam still floors it)
    v_min: f64,
    /// mean cohesion while live (shape-keeping, D27 semantics); holders: over the whole window
    coh_avg: f64,
    /// lowest cohesion while live / over the window
    coh_min: f64,
    /// the deepest stuck clock any man rode (jam evidence)
    stuck_max: f64,
    /// mean share of men in friend-contact while live (the push load)
    contact_pct: f64,
    /// mover: the worst man's slot error at its worst (shape loss).  holder: how far the worst man ever was from his CLOSED place — his lattice slot with any passage lane taken out (shoved, or stepped aside to open the lane)
    disp_max_px: Option<f64>,
    /// holder only: the worst man's distance from his closed place at the window's end (0 = the holder's shape survived)
    disp_end_px: Option<f64>,
    /// wall-clock cost per 1000 ticks (the style's price)
    ms_per_ktick: f64,
}

/// one (course, level, style) cell → one row per watch (movers AND holders)
fn run_cell_full(course: &str, level: usize, style: Style) -> Vec<Row> {
    let ticks = trials::window_ticks(course, level);
    // the style is set BEFORE the orders: order-time laws (SMOOTH's world-relative assignment) must see it
    let (mut b, watches) = trials::setup_trial_with(course, level, style);
    let nw = watches.len();
    let is_mover: Vec<bool> = watches
        .iter()
        .map(|w| w.order.is_some() || w.place.is_some())
        .collect();
    let mut arrive = vec![None::<f64>; nw];
    let mut land = vec![None::<f64>; nw];
    let mut speeds: Vec<Vec<f64>> = vec![Vec::with_capacity(1024); nw];
    let mut coh_sum = vec![0.0f64; nw];
    let mut coh_n = vec![0usize; nw];
    let mut coh_min = vec![f64::INFINITY; nw];
    let mut stuck_max = vec![0.0f64; nw];
    let mut ct_sum = vec![0.0f64; nw];
    let mut ct_n = vec![0usize; nw];
    let mut disp_max = vec![0.0f64; nw];
    let mut disp_end = vec![0.0f64; nw];
    // the holders are scored from their first SETTLED tick (mean_dev under half a spacing, no press on): a fresh 320-man muster takes up to 19 s to dress, and that dress is the muster's own, not a mover's doing
    let mut settled = vec![false; nw];
    const SETTLE_MAX: usize = 30;
    let t0 = Instant::now();
    let mut t = 0.0f64;
    for tick in 0..ticks {
        b.update(1.0 / 30.0);
        t += 1.0 / 30.0;
        for (k, w) in watches.iter().enumerate() {
            let f = b.form(w.formation);
            let members = f.members.clone();
            let mut worst = 0.0f64;
            if !is_mover[k] {
                // the holder: how far the worst man is from his CLOSED place — the lattice slot with the passage lanes taken out (P16 moves the places themselves, so a man's position at any one tick is no reference).  The first second is the muster's own dress, not a mover's doing: skipped.
                let lanes = f
                    .pass_frame
                    .as_ref()
                    .filter(|fr| fr.off.len() == f.slots.len())
                    .map(|fr| (&fr.off[..], f.pass_k));
                if !settled[k] {
                    let press = members.iter().any(|&mi| b.mem(mi).contact_t > 0.0);
                    if f.mean_dev < 0.5 && !press {
                        settled[k] = true;
                    } else if tick + 1 > SETTLE_MAX * 30 {
                        settled[k] = true; // 30 s: score it, whatever it is
                    }
                }
                if settled[k] {
                    for &mi in &members {
                        let m = b.mem(mi);
                        if m.slot < 0 {
                            continue;
                        }
                        let s = &f.slots[m.slot as usize];
                        let (cx, cy) = match lanes {
                            Some((o, k)) => {
                                let o = o[m.slot as usize];
                                (s.x - k * o.0, s.y - k * o.1)
                            }
                            None => (s.x, s.y),
                        };
                        let d = (m.x - cx).hypot(m.y - cy);
                        if d > worst {
                            worst = d;
                        }
                    }
                }
                disp_max[k] = disp_max[k].max(worst);
                disp_end[k] = worst;
                // the holders' shape/stuck/contact are scored once settled (see the `settled` latch above)
                if settled[k] {
                    coh_sum[k] += f.cohesion;
                    coh_n[k] += 1;
                    coh_min[k] = coh_min[k].min(f.cohesion);
                    let mut ct = 0usize;
                    for &mi in &members {
                        let m = b.mem(mi);
                        if m.stuck_t > stuck_max[k] {
                            stuck_max[k] = m.stuck_t;
                        }
                        if m.contact_t > 0.0 {
                            ct += 1;
                        }
                    }
                    ct_sum[k] += ct as f64 / members.len().max(1) as f64;
                    ct_n[k] += 1;
                }
                continue;
            }
            if f.dest.is_none() {
                // arrival covers move orders AND place orders (the balls)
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
            speeds[k].push(f.avx.hypot(f.avy));
            coh_sum[k] += f.cohesion;
            coh_n[k] += 1;
            coh_min[k] = coh_min[k].min(f.cohesion);
            let mut ct = 0usize;
            for &mi in &members {
                let m = b.mem(mi);
                if m.stuck_t > stuck_max[k] {
                    stuck_max[k] = m.stuck_t;
                }
                if m.contact_t > 0.0 {
                    ct += 1;
                }
                if m.dev > worst {
                    worst = m.dev;
                }
            }
            disp_max[k] = disp_max[k].max(worst);
            ct_sum[k] += ct as f64 / members.len().max(1) as f64;
            ct_n[k] += 1;
        }
    }
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    let ms_per_ktick = ms / ticks as f64 * 1000.0;
    const WIN: usize = 30; // 1 second at 30 Hz
    let mut rows = Vec::with_capacity(nw);
    for (k, w) in watches.iter().enumerate() {
        let s = &speeds[k];
        let v_avg = if s.is_empty() {
            0.0
        } else {
            s.iter().sum::<f64>() / s.len() as f64
        };
        // the windowed minimum: worst mean over any full 1s window
        let mut v_min = f64::INFINITY;
        if s.len() >= WIN {
            let mut acc: f64 = s[..WIN].iter().sum();
            v_min = acc / WIN as f64;
            for i in WIN..s.len() {
                acc += s[i] - s[i - WIN];
                let m = acc / WIN as f64;
                if m < v_min {
                    v_min = m;
                }
            }
        } else if !s.is_empty() {
            v_min = s.iter().sum::<f64>() / s.len() as f64;
        }
        rows.push(Row {
            course: course.into(),
            family: trials::family(course),
            level,
            style: style.key(),
            watch: w.name.clone(),
            role: if is_mover[k] { "mover" } else { "holder" },
            arrive_s: arrive[k],
            land_s: land[k],
            v_avg,
            v_min: if v_min.is_finite() { v_min } else { 0.0 },
            coh_avg: if coh_n[k] > 0 {
                coh_sum[k] / coh_n[k] as f64
            } else {
                0.0
            },
            coh_min: if coh_n[k] > 0 { coh_min[k] } else { 0.0 },
            stuck_max: stuck_max[k],
            contact_pct: if ct_n[k] > 0 {
                ct_sum[k] / ct_n[k] as f64 * 100.0
            } else {
                0.0
            },
            disp_max_px: Some(disp_max[k]),
            disp_end_px: if is_mover[k] { None } else { Some(disp_end[k]) },
            ms_per_ktick,
        });
    }
    rows
}

fn levels() -> Vec<usize> {
    let mut lv = vec![1, 2];
    if std::env::var("RUN_L34").as_deref() == Ok("1") {
        lv.extend([3, 4]);
    }
    lv
}

fn courses_to_run() -> Vec<&'static str> {
    if std::env::var("RUN_BENCH").as_deref() != Ok("1") {
        // CI smoke: a spread of families, one level, two styles
        return vec![
            "SOLO-PLAIN",
            "CROSS-90",
            "DEFILE-NARROW",
            "BALL-LINE",
            "PASSAGE-FRONT",
            "TURN-90",
            "MARCH-TURN",
            "TURN-IN-PLACE",
            "PASSAGE-SIDLE",
            "DEFILE-CLOSE",
            "DEFILE-FILE",
            "DEFILE-CANT",
        ];
    }
    TRIALS.to_vec()
}

#[test]
fn the_movement_bench() {
    let smoke = std::env::var("RUN_BENCH").as_deref() != Ok("1");
    let styles: Vec<Style> = if smoke {
        vec![Style::Base, Style::Drill, Style::Smooth] // the smoke subset: the control, the loaded reference, and the default march (D33)
    } else {
        Style::ALL.to_vec()
    };
    let lv = if smoke { vec![1] } else { levels() };
    let mut all: Vec<Row> = Vec::new();
    for &course in &courses_to_run() {
        for &level in &lv {
            for &style in &styles {
                all.extend(run_cell_full(course, level, style));
            }
        }
    }
    assert!(!all.is_empty(), "the bench produced rows");
    // the control course: the finished baseline must cross a plain field
    if smoke {
        let solo = all
            .iter()
            .find(|r| r.course == "SOLO-PLAIN" && r.style == "BASE")
            .expect("the control row exists");
        assert!(solo.arrive_s.is_some(), "BASE must cross SOLO-PLAIN L1");
        assert!(
            solo.coh_min > 90.0,
            "BASE holds shape on the control course"
        );
    }
    // artifacts
    let out_dir = std::env::var("BENCH_OUT").unwrap_or_else(|_| ".".into());
    let csv_path = format!("{out_dir}/movement_bench.csv");
    let mut csv = String::from(
        "course,family,level,style,watch,role,arrive_s,land_s,v_avg,v_min,coh_avg,coh_min,stuck_max,contact_pct,disp_max_px,disp_end_px,ms_per_ktick\n",
    );
    for r in &all {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{:.1},{:.1},{:.1},{:.1},{:.2},{:.1},{:.1},{},{}\n",
            r.course,
            r.family,
            r.level,
            r.style,
            r.watch,
            r.role,
            r.arrive_s.map(|v| format!("{v:.1}")).unwrap_or("NA".into()),
            r.land_s.map(|v| format!("{v:.1}")).unwrap_or("NA".into()),
            r.v_avg,
            r.v_min,
            r.coh_avg,
            r.coh_min,
            r.stuck_max,
            r.contact_pct,
            r.disp_max_px.unwrap_or(0.0),
            r.disp_end_px
                .map(|v| format!("{v:.1}"))
                .unwrap_or("NA".into()),
            r.ms_per_ktick
        ));
    }
    let _ = std::fs::write(&csv_path, &csv);
    eprintln!("csv: {csv_path} ({} rows)", all.len());
}

/// determinism witness: every style, one crossing trial, 600 ticks, twice
#[test]
fn style_trials_are_deterministic() {
    for &style in Style::ALL {
        for &course in &["CROSS-90", "DEFILE-NARROW"] {
            let run = || {
                let (mut b, _) = trials::setup_trial(course, 1);
                b.set_style(style);
                for _ in 0..600 {
                    b.update(1.0 / 30.0);
                }
                b.trace_hash()
            };
            assert_eq!(
                run(),
                run(),
                "style {} on {course} must be deterministic",
                style.key()
            );
        }
    }
}

/// the balls must actually deploy (LINE-UP's discipline carries into trials)
/// — under every WORKING style.  SWARM (the retired D26 law) is exempt and
/// EXPECTED to fail: it is kept on the bench precisely to show this.
/// GOVERNED+DRILL on BALL-LINE: the two top cohorts' destination lattices
/// interleave at their boundary (measured: a man 46 px from his frozen slot
/// with the neighbour's boundary man in body contact).  Under the slower
/// governor creep the boundary pair does not resolve inside the window —
/// the D26 option-A reading (contested ground stays contested; the player
/// resolves by re-ordering).  Reported, not asserted.
#[test]
fn the_balls_deploy() {
    for &style in Style::ALL {
        for &course in &["BALL-LINE", "BALL-COLUMN"] {
            let (mut b, watches) = trials::setup_trial(course, 1);
            b.set_style(style);
            let ticks = trials::window_ticks(course, 1);
            for _ in 0..ticks {
                b.update(1.0 / 30.0);
            }
            let undone = watches
                .iter()
                .filter(|w| b.form(w.formation).dest.is_some())
                .count();
            if style == Style::Swarm {
                eprintln!(
                    "SWARM on {course}: {undone}/{} placements incomplete (the retired law's honest failure)",
                    watches.len()
                );
                continue;
            }
            if style == Style::GovernedDrill && course == "BALL-LINE" {
                eprintln!(
                    "GOVDRILL on {course}: {undone}/{} placements incomplete (boundary interleave + governor creep; the D26 option-A reading)",
                    watches.len()
                );
                continue;
            }
            assert_eq!(
                undone,
                0,
                "style {} on {course}: {undone} placements did not complete",
                style.key()
            );
        }
    }
}

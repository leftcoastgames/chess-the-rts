//! courses.rs
//! Produces: the course builders — verbatim twins of docs/reference/js-prototype/
//! 09_courses.js (which hides SCENES in its closure) and tools/proto/run_course.mjs. Keep all three in lockstep.  The paint ordering is load-bearing for parity: cohorts are built against the stale pre-paint clearance, exactly like the prototype (09_courses.js Run: build → paint). Consumes: battle.rs, terrain.rs, sim-data.

use crate::battle::{Battle, ScenarioSpec};
use sim_data::config::cfg;
use sim_data::tables;

/// a watch: the cohort, its display name, its order
pub struct Watch {
    pub name: String,
    pub formation: usize,
    pub order: Option<(f64, f64)>,
    /// a drag-placement order (x, y, facing, files) — the LINE-UP battery's
    /// share plan; applied as order_place by every builder consumer
    pub place: Option<(f64, f64, f64, u32)>,
    /// the 09_courses.js tickWatch state and results
    pub px0: Option<f64>,
    pub lx: f64,
    pub ly: f64,
    pub arrive_t: Option<f64>,
    pub coh_min: f64,
    pub stuck_max: f64,
    pub dev_max_sp: f64,
    pub walked: f64,
}

fn tile_rect(b: &mut Battle, c0: i64, r0: i64, c1: i64, r1: i64, ty: u8) {
    let cols = b.core().field.cols;
    for r in r0.max(0)..=(b.core().field.rows as i64 - 1).min(r1) {
        for c in c0.max(0)..=(b.core().field.cols as i64 - 1).min(c1) {
            b.core_mut().field.tiles[(r as usize) * cols + c as usize] = ty;
        }
    }
}

fn tile_disc(b: &mut Battle, cx: f64, cy: f64, rad: f64, ty: u8) {
    let ts = cfg::TILE as f64;
    let c0 = (cx / ts) as i64;
    let r0 = (cy / ts) as i64;
    let k = (rad / ts).ceil() as i64;
    let cols = b.core().field.cols;
    let rows = b.core().field.rows;
    for r in (r0 - k)..=(r0 + k) {
        for c in (c0 - k)..=(c0 + k) {
            if r < 0 || c < 0 || r >= rows as i64 || c >= cols as i64 {
                continue;
            }
            let dx = (c as f64 + 0.5) * ts - cx;
            let dy = (r as f64 + 0.5) * ts - cy;
            if dx * dx + dy * dy <= rad * rad {
                let idx = (r as usize) * cols + c as usize;
                b.core_mut().field.tiles[idx] = ty;
            }
        }
    }
}

/// (men, files) for a course cohort of `key` at `level` — 09_courses shape().
pub(crate) fn shape(level: usize, key: &str) -> (u32, u32) {
    let scen = &tables::SCENARIOS[level - 1];
    let h = scen.map_rows as f64 * cfg::TILE as f64;
    let n = scen.men;
    let share = (h - 2.0 * 60.0 - 7.0 * 48.0) / 8.0;
    let t = tables::unit(key);
    let files = ((share / t.spacing).floor() as i64).clamp(1, n as i64) as u32;
    (n, files)
}

/// the courses' empty-army battle (09_courses field()): no AI to step
fn field() -> Battle {
    Battle::new(&ScenarioSpec {
        seed: 77,
        map: None,
        men: None,
        red: Some(Vec::new()),
        blue: Some(Vec::new()),
    })
}

fn paint(b: &mut Battle) {
    let (tiles, cols, rows) = {
        let f = &b.core().field;
        (f.tiles.clone(), f.cols, f.rows)
    };
    let clearance =
        crate::terrain::build_clearance(&tiles, cols, rows, cfg::TILE as f64, cfg::CLEAR_MAX);
    b.core_mut().field.clearance = clearance;
}
// __SCENES__
/// Build a course scene — returns the battle and its watches (verbatim of
/// 09_courses.js SCENES; orders are applied by the caller after paint, like
/// the prototype's Run).
pub fn build_course(id: &str, level: usize) -> (Battle, Vec<Watch>) {
    let mut b = field();
    let mut watches: Vec<Watch> = Vec::new();
    let (n, files) = shape(level, "pawnL");
    let last_row = b.core_mut().field.rows as i64 - 1;
    match id {
        "PARADE" => {
            // the 02d-tweaks showcase (Rust-only, no JS oracle): a heavy-pawn cohort parked mid-road and a light-pawn cohort with DF names marching past it — the card table + sprite cells live show.
            b.core_mut().field.tiles.fill(0);
            let nm_h = crate::names::make_name(&mut b.core_mut().rng);
            let nm_l = crate::names::make_name(&mut b.core_mut().rng);
            let fh = b.muster_at(0, "pawnH", n, 560.0, 800.0, 0.0, nm_h.clone(), files);
            b.form_mut(fh).facing0 = Some(0.0);
            watches.push(Watch {
                px0: None,
                lx: 0.0,
                ly: 0.0,
                arrive_t: None,
                coh_min: f64::INFINITY,
                stuck_max: 0.0,
                dev_max_sp: 0.0,
                walked: 0.0,
                name: nm_h,
                formation: fh,
                order: Some((1300.0, 800.0)),
                place: None,
            });
            let fl = b.muster_at(0, "pawnL", n, 240.0, 800.0, 0.0, nm_l.clone(), files);
            b.form_mut(fl).facing0 = Some(0.0);
            watches.push(Watch {
                px0: None,
                lx: 0.0,
                ly: 0.0,
                arrive_t: None,
                coh_min: f64::INFINITY,
                stuck_max: 0.0,
                dev_max_sp: 0.0,
                walked: 0.0,
                name: nm_l,
                formation: fl,
                order: Some((2000.0, 800.0)),
                place: None,
            });
        }
        "GAP-WIDE" => {
            b.core_mut().field.tiles.fill(0);
            let g0 = 25 - (9 >> 1);
            tile_rect(&mut b, 37, 0, 38, g0 - 1, 3);
            tile_rect(&mut b, 37, g0 + 9, 38, last_row, 3);
            let fi = b.muster_at(0, "pawnL", n, 500.0, 800.0, 0.0, "C1".into(), files);
            b.form_mut(fi).facing0 = Some(0.0);
            watches.push(Watch {
                px0: None,
                lx: 0.0,
                ly: 0.0,
                arrive_t: None,
                coh_min: f64::INFINITY,
                stuck_max: 0.0,
                dev_max_sp: 0.0,
                walked: 0.0,
                name: "pawns".into(),
                formation: fi,
                order: Some((1900.0, 800.0)),
                place: None,
            });
        }
        "GAP-NARROW" => {
            b.core_mut().field.tiles.fill(0);
            let g0 = 25 - (4 >> 1);
            tile_rect(&mut b, 37, 0, 38, g0 - 1, 3);
            tile_rect(&mut b, 37, g0 + 4, 38, last_row, 3);
            let fi = b.muster_at(0, "pawnL", n, 500.0, 800.0, 0.0, "C1".into(), files);
            b.form_mut(fi).facing0 = Some(0.0);
            watches.push(Watch {
                px0: None,
                lx: 0.0,
                ly: 0.0,
                arrive_t: None,
                coh_min: f64::INFINITY,
                stuck_max: 0.0,
                dev_max_sp: 0.0,
                walked: 0.0,
                name: "pawns".into(),
                formation: fi,
                order: Some((1900.0, 800.0)),
                place: None,
            });
        }
        "BOULDERS" => {
            b.core_mut().field.tiles.fill(0);
            let mut s = 4242u32;
            let mut rnd = || {
                s = s.wrapping_mul(1664525).wrapping_add(1013904223);
                f64::from(s) / 4294967296.0
            };
            for _ in 0..16 {
                let x = 760.0 + rnd() * 1000.0;
                let y = 240.0 + rnd() * 1120.0;
                let (dx, dy) = (x - 800.0, y - 800.0);
                // Math.hypot in the JS — the skip comparison; sqrt is the same value at these magnitudes (documented parity risk)
                if (dx * dx + dy * dy).sqrt() < 260.0 {
                    continue;
                }
                tile_disc(&mut b, x, y, 40.0 + rnd() * 56.0, 3);
            }
            let fi = b.muster_at(0, "pawnL", n, 500.0, 800.0, 0.0, "C1".into(), files);
            b.form_mut(fi).facing0 = Some(0.0);
            watches.push(Watch {
                px0: None,
                lx: 0.0,
                ly: 0.0,
                arrive_t: None,
                coh_min: f64::INFINITY,
                stuck_max: 0.0,
                dev_max_sp: 0.0,
                walked: 0.0,
                name: "pawns".into(),
                formation: fi,
                order: Some((1900.0, 800.0)),
                place: None,
            });
        }
        "CHANNEL" => {
            b.core_mut().field.tiles.fill(0);
            tile_rect(&mut b, 26, 0, 52, last_row, 4);
            let cols = b.core().field.cols;
            let rows = b.core().field.rows;
            let (r0, r1, c0, c1, wd) = (9i64, 39i64, 26i64, 52i64, 7i64);
            for c in c0..=c1 {
                let rr = r0 as f64 + ((c - c0) as f64 * (r1 - r0) as f64) / (c1 - c0) as f64;
                for k in -(wd >> 1)..(wd >> 1) + 1 {
                    let r = rr.round() as i64 + k;
                    if r >= 0 && (r as usize) < rows {
                        b.core_mut().field.tiles[(r as usize) * cols + c as usize] = 0;
                    }
                }
            }
            let fi = b.muster_at(0, "pawnL", n, 600.0, 320.0, 0.0, "C1".into(), files);
            b.form_mut(fi).facing0 = Some(0.0);
            watches.push(Watch {
                px0: None,
                lx: 0.0,
                ly: 0.0,
                arrive_t: None,
                coh_min: f64::INFINITY,
                stuck_max: 0.0,
                dev_max_sp: 0.0,
                walked: 0.0,
                name: "pawns".into(),
                formation: fi,
                order: Some((2000.0, 1320.0)),
                place: None,
            });
        }
        "OPEN-RANKS" | "OVERTAKE" => {
            let moving = id == "OVERTAKE";
            b.core_mut().field.tiles.fill(0);
            let (ns, fs_p) = shape(level, "pawnL");
            let (_, fs_k) = shape(level, "knightL");
            let ws = if moving { 900.0 } else { 1250.0 };
            let wps = if moving { 480.0 } else { 560.0 };
            let si = b.muster_at(0, "pawnL", ns, ws, 800.0, 0.0, "C1".into(), fs_p);
            let fi = b.muster_at(0, "knightL", ns, wps, 800.0, 0.0, "C2".into(), fs_k);
            b.form_mut(fi).facing0 = Some(0.0);
            watches.push(Watch {
                px0: None,
                lx: 0.0,
                ly: 0.0,
                arrive_t: None,
                coh_min: f64::INFINITY,
                stuck_max: 0.0,
                dev_max_sp: 0.0,
                walked: 0.0,
                name: "pawns (slower)".into(),
                formation: si,
                // D22: the goals are distinct (the pawns halt short of the knights') — no cohort's order point is ever parked on by a friend, so the goal-wait cut never fires and the JS oracle stays meaningful
                order: if moving { Some((1500.0, 800.0)) } else { None },
                place: None,
            });
            watches.push(Watch {
                px0: None,
                lx: 0.0,
                ly: 0.0,
                arrive_t: None,
                coh_min: f64::INFINITY,
                stuck_max: 0.0,
                dev_max_sp: 0.0,
                walked: 0.0,
                name: "knights (faster)".into(),
                formation: fi,
                order: Some((2000.0, 800.0)),
                place: None,
            });
        }
        // __SCENES2__
        "FRIEND-LINE" => {
            b.core_mut().field.tiles.fill(0);
            let (ns, fs) = shape(level, "pawnL");
            let spacing = tables::unit("pawnL").spacing;
            let pitch = (fs - 1) as f64 * spacing + 48.0;
            let n_line = ((b.core_mut().field.h - 80.0) / pitch).ceil() as u32;
            let top = (b.core_mut().field.h - (n_line as f64 * pitch - 48.0)) / 2.0;
            for k in 0..n_line {
                let y = top + pitch * k as f64 + ((fs - 1) as f64 * spacing) / 2.0;
                // the JS harness names every cohort "C" + (formations.length + 1) at muster time (run_course.mjs cohort()) — never a hardcoded name.  (Found at FRIEND-LINE L1 tick 1: ours were all "C0".)
                let name = format!("C{}", b.core().formations.len() + 1);
                let fi = b.muster_at(0, "pawnL", ns, 1250.0, y, std::f64::consts::PI, name, fs);
                watches.push(Watch {
                    px0: None,
                    lx: 0.0,
                    ly: 0.0,
                    arrive_t: None,
                    coh_min: f64::INFINITY,
                    stuck_max: 0.0,
                    dev_max_sp: 0.0,
                    walked: 0.0,
                    name: format!("friend {}", k + 1),
                    formation: fi,
                    order: None,
                    place: None,
                });
            }
            let mover_name = format!("C{}", b.core().formations.len() + 1);
            let fi = b.muster_at(0, "pawnL", ns, 600.0, 800.0, 0.0, mover_name, fs);
            b.form_mut(fi).facing0 = Some(0.0);
            watches.insert(
                0,
                Watch {
                    px0: None,
                    lx: 0.0,
                    ly: 0.0,
                    arrive_t: None,
                    coh_min: f64::INFINITY,
                    stuck_max: 0.0,
                    dev_max_sp: 0.0,
                    walked: 0.0,
                    name: "pawns (mover)".into(),
                    formation: fi,
                    order: Some((2000.0, 800.0)),
                    place: None,
                },
            );
        }
        "CONVOY" => {
            b.core_mut().field.tiles.fill(0);
            tile_rect(&mut b, 37, 0, 38, 20, 3);
            tile_rect(&mut b, 37, 29, 38, last_row, 3);
            let (nr, fr) = shape(level, "rookH");
            let (np, fp) = shape(level, "pawnL");
            let (nk, fk) = shape(level, "knightL");
            let rk = b.muster_at(0, "rookH", nr, 820.0, 800.0, 0.0, "C1".into(), fr);
            let pw = b.muster_at(0, "pawnL", np, 600.0, 800.0, 0.0, "C2".into(), fp);
            let kn = b.muster_at(0, "knightL", nk, 380.0, 800.0, 0.0, "C3".into(), fk);
            for fi in [rk, pw, kn] {
                b.form_mut(fi).facing0 = Some(0.0);
            }
            watches.push(Watch {
                px0: None,
                lx: 0.0,
                ly: 0.0,
                arrive_t: None,
                coh_min: f64::INFINITY,
                stuck_max: 0.0,
                dev_max_sp: 0.0,
                walked: 0.0,
                name: "rooks".into(),
                formation: rk,
                // D22: distinct halts in depth after the gap — the fastest cohort takes the farthest spot, so no order point is ever parked on by a friend
                order: Some((1400.0, 800.0)),
                place: None,
            });
            watches.push(Watch {
                px0: None,
                lx: 0.0,
                ly: 0.0,
                arrive_t: None,
                coh_min: f64::INFINITY,
                stuck_max: 0.0,
                dev_max_sp: 0.0,
                walked: 0.0,
                name: "pawns".into(),
                formation: pw,
                order: Some((1700.0, 800.0)),
                place: None,
            });
            watches.push(Watch {
                px0: None,
                lx: 0.0,
                ly: 0.0,
                arrive_t: None,
                coh_min: f64::INFINITY,
                stuck_max: 0.0,
                dev_max_sp: 0.0,
                walked: 0.0,
                name: "knights".into(),
                formation: kn,
                order: Some((2000.0, 800.0)),
                place: None,
            });
        }
        // __LINEUP__
        "LINE-UP" => {
            // the deployment battery: the ball to one line, the share plan living HERE (Watch::place)
            b.core_mut().field.tiles.fill(0);
            let (n, files) = shape(level, "pawnL");
            const G0X: f64 = 500.0;
            const G0Y: f64 = 300.0;
            const G1X: f64 = 1900.0;
            const FACING: f64 = -std::f64::consts::FRAC_PI_2;
            // the ball: six cohorts jittered inside a disc, random facings
            let mut s = 20260111u32;
            let mut rnd = || {
                s = s.wrapping_mul(1664525).wrapping_add(1013904223);
                f64::from(s) / 4294967296.0
            };
            let mut ball: Vec<usize> = Vec::new();
            for _k in 0..6usize {
                let ang = rnd() * std::f64::consts::TAU;
                let rad = 40.0 + rnd() * 180.0;
                let x = 700.0 + ang.cos() * rad;
                let y = 800.0 + ang.sin() * rad;
                let facing = (rnd() - 0.5) * std::f64::consts::TAU;
                let name = format!("C{}", b.core().formations.len() + 1);
                let fi = b.muster_at(0, "pawnL", n, x, y, facing, name, files);
                b.form_mut(fi).facing0 = Some(facing);
                ball.push(fi);
            }
            // the share plan: equal shares left→right by anchor projection, the front rank on the line
            let mut order = ball.clone();
            order.sort_by(|&x, &y| b.form(x).anchor_x.partial_cmp(&b.form(y).anchor_x).unwrap());
            let share = (G1X - G0X) / ball.len() as f64;
            for (k, &fi) in order.iter().enumerate() {
                let center = G0X + ((k as f64) + 0.5) * share;
                let cnt = b.form(fi).members.len();
                let sp = b.form(fi).spacing;
                let fl = ((share / sp).floor() as u32).clamp(1, cnt as u32);
                let ranks = (((cnt as f64) / fl as f64).ceil() as u32).max(1);
                let dep = sp * 1.5;
                let px = center - FACING.cos() * ((ranks - 1) as f64 * dep) * 0.5;
                let py = G0Y - FACING.sin() * ((ranks - 1) as f64 * dep) * 0.5;
                watches.push(Watch {
                    px0: None,
                    lx: 0.0,
                    ly: 0.0,
                    arrive_t: None,
                    coh_min: f64::INFINITY,
                    stuck_max: 0.0,
                    dev_max_sp: 0.0,
                    walked: 0.0,
                    name: format!("ball {}", k + 1),
                    formation: fi,
                    order: None,
                    place: Some((px, py, FACING, fl)),
                });
            }
        }
        "CROSS" => {
            b.core_mut().field.tiles.fill(0);
            let (na, fa) = shape(level, "pawnL");
            let a = b.muster_at(0, "pawnL", na, 700.0, 560.0, 0.0, "C1".into(), fa);
            let c = b.muster_at(
                0,
                "pawnL",
                na,
                1700.0,
                1040.0,
                std::f64::consts::PI,
                "C2".into(),
                fa,
            );
            b.form_mut(a).facing0 = Some(0.0);
            b.form_mut(c).facing0 = Some(std::f64::consts::PI);
            watches.push(Watch {
                px0: None,
                lx: 0.0,
                ly: 0.0,
                arrive_t: None,
                coh_min: f64::INFINITY,
                stuck_max: 0.0,
                dev_max_sp: 0.0,
                walked: 0.0,
                name: "A (south-east bound)".into(),
                formation: a,
                order: Some((1700.0, 1040.0)),
                place: None,
            });
            watches.push(Watch {
                px0: None,
                lx: 0.0,
                ly: 0.0,
                arrive_t: None,
                coh_min: f64::INFINITY,
                stuck_max: 0.0,
                dev_max_sp: 0.0,
                walked: 0.0,
                name: "B (north-west bound)".into(),
                formation: c,
                order: Some((700.0, 560.0)),
                place: None,
            });
        }
        _ => panic!("no course {id}"),
    }
    paint(&mut b);
    (b, watches)
}

/// Build + apply the orders (the Run's full setup), ready to tick.
pub fn run_setup(id: &str, level: usize) -> (Battle, Vec<Watch>) {
    let (mut b, watches) = build_course(id, level);
    for w in &watches {
        if let Some((x, y)) = w.order {
            b.order_move(w.formation, x, y);
        }
    }
    (b, watches)
}

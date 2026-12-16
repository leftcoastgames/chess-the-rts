//! trials.rs
//! Produces: the movement stress-course ladder (D27 turn 2; D28 the turn trio + the sidle passage; D29 the two corridor gates) — 34 trials in seven families (solo marches, defiles, crossings, overtakes, balls, swaps+multi, the passage four) × levels L1–L4 (40/80/160/320 men per cohort), geometry scaled WITH the level so every size marches a proportionally identical course.  Conventions are courses.rs' own: plain field, rock walls, muster_at + Watch with order/place, paint before orders.  The ladder's doctrine lives in docs/design/movement_styles.md.
//! Consumes: battle.rs (Battle/ScenarioSpec/muster_at/order_place), courses.rs (Watch, shape), sim-data (tables).  Run by tests/movement_bench.rs, the gates and the bridge's load_trial.

use crate::battle::{Battle, ScenarioSpec};
use crate::courses::{Watch, shape};
use crate::styles::Style;
use sim_data::config::cfg;
use sim_data::tables;

/// the trial ladder, in family order (stable — CSV rows key on it).  A
/// watch with neither order nor place is a HOLDER: a standing cohort the
/// movers must get past — the bench scores its displacement, not an arrival.
pub const TRIALS: &[&str] = &[
    // solo
    "SOLO-PLAIN",
    "SOLO-BOULDERS",
    "SOLO-SCATTER",
    // defiles
    "DEFILE-WIDE",
    "DEFILE-NARROW",
    "DEFILE-SNAKE",
    "DEFILE-CLOSE",
    "DEFILE-FILE",
    "DEFILE-CANT",
    // crossings
    "CROSS-0",
    "CROSS-45",
    "CROSS-90",
    "CROSS-135",
    "CROSS-UNEQUAL",
    "CONVERGE-3",
    "CONVERGE-4",
    "CROSS-PILE",
    // overtakes
    "OVERTAKE-OPEN",
    "OVERTAKE-DEFILE",
    "OVERTAKE-COLUMN",
    // balls
    "BALL-LINE",
    "BALL-COLUMN",
    // swaps + multi
    "SWAP-LATERAL",
    "SWAP-THROUGH",
    "TRAIN-3",
    "STREAM-4",
    "FIELD-MARCH",
    // passage (P16): a standing holder on the mover's path
    "PASSAGE-FRONT",
    "PASSAGE-FLANK",
    "PASSAGE-OBLIQUE",
    "PASSAGE-GATE",
    // turn (D28: the world-relative assignment's exhibit) + the sidle passage
    "TURN-90",
    "MARCH-TURN",
    "TURN-IN-PLACE",
    "PASSAGE-SIDLE",
];

/// one line of the course's family (for the report's grouping)
pub fn family(id: &str) -> &'static str {
    match id {
        "SOLO-PLAIN" | "SOLO-BOULDERS" | "SOLO-SCATTER" => "solo",
        "DEFILE-WIDE" | "DEFILE-NARROW" | "DEFILE-SNAKE" | "DEFILE-CLOSE" | "DEFILE-FILE"
        | "DEFILE-CANT" => "defile",
        "CROSS-0" | "CROSS-45" | "CROSS-90" | "CROSS-135" | "CROSS-UNEQUAL" | "CONVERGE-3"
        | "CONVERGE-4" | "CROSS-PILE" => "cross",
        "OVERTAKE-OPEN" | "OVERTAKE-DEFILE" | "OVERTAKE-COLUMN" => "overtake",
        "BALL-LINE" | "BALL-COLUMN" => "ball",
        "PASSAGE-FRONT" | "PASSAGE-FLANK" | "PASSAGE-OBLIQUE" | "PASSAGE-GATE"
        | "PASSAGE-SIDLE" => "passage",
        "TURN-90" | "MARCH-TURN" | "TURN-IN-PLACE" => "turn",
        _ => "multi",
    }
}

/// the tick window per course at L1, growing with the level (deeper blocks
/// dress slower): `base + (level-1)*300`
pub fn window_ticks(id: &str, level: usize) -> usize {
    let base = match id {
        "SOLO-PLAIN" => 1900,
        "SOLO-BOULDERS" | "SOLO-SCATTER" => 2100,
        "DEFILE-WIDE" | "DEFILE-NARROW" => 2700,
        // D36: the drill tempo halves the march through the defiles — the windows own the march's length, the gates own the end state
        "DEFILE-CLOSE" | "DEFILE-FILE" => 3600,
        // D33: the CANT course rides the real diagonal (1823 px with two doglegs and the wheel's walk) — the window holds the march plus the bends plus the dress
        "DEFILE-CANT" => 3300,
        "DEFILE-SNAKE" => 3300,
        "CROSS-0" | "CROSS-45" | "CROSS-90" | "CROSS-135" => 2400,
        "CROSS-UNEQUAL" | "CONVERGE-3" | "CONVERGE-4" | "CROSS-PILE" => 2400,
        "OVERTAKE-OPEN" | "OVERTAKE-DEFILE" | "OVERTAKE-COLUMN" => 2400,
        "BALL-LINE" | "BALL-COLUMN" => 3200,
        "SWAP-LATERAL" | "SWAP-THROUGH" => 2400,
        "TRAIN-3" | "STREAM-4" => 2400,
        "FIELD-MARCH" => 2700,
        "PASSAGE-FRONT" | "PASSAGE-FLANK" | "PASSAGE-OBLIQUE" | "PASSAGE-GATE" => 2400,
        "TURN-90" => 1900,
        "MARCH-TURN" => 1900,
        "TURN-IN-PLACE" => 900,
        "PASSAGE-SIDLE" => 2400,
        _ => 2400,
    };
    base + (level - 1) * 300
}

// ---- shared helpers (courses.rs' geometry, level-scaled) ----

fn field() -> Battle {
    Battle::new(&ScenarioSpec {
        seed: 77,
        map: None,
        men: None,
        red: Some(Vec::new()),
        blue: Some(Vec::new()),
    })
}

fn tile_rect(b: &mut Battle, c0: i64, r0: i64, c1: i64, r1: i64, ty: u8) {
    let cols = b.core().field.cols;
    for r in r0.max(0)..=(b.core().field.rows as i64 - 1).min(r1) {
        for c in c0.max(0)..=(c1.min(b.core().field.cols as i64 - 1)) {
            b.core_mut().field.tiles[(r as usize) * cols + c as usize] = ty;
        }
    }
}

fn tile_disc(b: &mut Battle, cx: f64, cy: f64, rad: f64, ty: u8) {
    let ts = 32.0;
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

fn paint(b: &mut Battle) {
    let (tiles, cols, rows) = {
        let f = &b.core().field;
        (f.tiles.clone(), f.cols, f.rows)
    };
    let clearance =
        crate::terrain::build_clearance(&tiles, cols, rows, 32.0, sim_data::config::cfg::CLEAR_MAX);
    b.core_mut().field.clearance = clearance;
}

/// the cohort frontage at this level (files × pitch + a body at each end)
fn frontage(level: usize) -> f64 {
    let (n, files) = shape(level, "pawnL");
    let _ = n;
    (files - 1) as f64 * tables::unit("pawnL").spacing + 2.0 * tables::unit("pawnL").body_r
}

fn watch(name: impl Into<String>, fi: usize, order: Option<(f64, f64)>) -> Watch {
    Watch {
        name: name.into(),
        formation: fi,
        order,
        place: None,
        px0: None,
        lx: 0.0,
        ly: 0.0,
        arrive_t: None,
        coh_min: f64::INFINITY,
        stuck_max: 0.0,
        dev_max_sp: 0.0,
        walked: 0.0,
    }
}

fn watch_place(name: impl Into<String>, fi: usize, place: (f64, f64, f64, u32)) -> Watch {
    Watch {
        name: name.into(),
        formation: fi,
        order: None,
        place: Some(place),
        px0: None,
        lx: 0.0,
        ly: 0.0,
        arrive_t: None,
        coh_min: f64::INFINITY,
        stuck_max: 0.0,
        dev_max_sp: 0.0,
        walked: 0.0,
    }
}

/// a vertical wall band at tile cols `c0..=c1` with a gap of `gap_tiles`
/// centered on row 25 (y = 800)
fn wall_with_gap(b: &mut Battle, c0: i64, c1: i64, gap_tiles: i64) {
    let last_row = b.core().field.rows as i64 - 1;
    let g0 = 25 - (gap_tiles >> 1);
    tile_rect(b, c0, 0, c1, g0 - 1, 3);
    tile_rect(b, c0, g0 + gap_tiles, c1, last_row, 3);
}

/// scatter `k` boulder discs in a box with a seeded LCG (deterministic)
fn scatter(b: &mut Battle, k: usize, seed: u32, keep_off: &[(f64, f64, f64)]) {
    let mut s = seed;
    let mut rnd = || {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        f64::from(s) / 4294967296.0
    };
    for _ in 0..k {
        let x = 700.0 + rnd() * 1100.0;
        let y = 240.0 + rnd() * 1120.0;
        let mut ok = true;
        for &(kx, ky, kr) in keep_off {
            if ((x - kx).powi(2) + (y - ky).powi(2)).sqrt() < kr {
                ok = false;
                break;
            }
        }
        if ok {
            tile_disc(b, x, y, 40.0 + rnd() * 56.0, 3);
        }
    }
}

/// the ball: six jittered cohorts inside a disc (LINE-UP's pattern)
fn ball(b: &mut Battle, level: usize, cx: f64, cy: f64) -> Vec<usize> {
    let (n, files) = shape(level, "pawnL");
    let mut s = 20260111u32;
    let mut rnd = || {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        f64::from(s) / 4294967296.0
    };
    let mut ball: Vec<usize> = Vec::new();
    for _ in 0..6 {
        let ang = rnd() * std::f64::consts::TAU;
        let rad = 40.0 + rnd() * 180.0;
        let x = cx + ang.cos() * rad;
        let y = cy + ang.sin() * rad;
        let facing = (rnd() - 0.5) * std::f64::consts::TAU;
        let name = format!("C{}", b.core().formations.len() + 1);
        let fi = b.muster_at(0, "pawnL", n, x, y, facing, name, files);
        b.form_mut(fi).facing0 = Some(facing);
        ball.push(fi);
    }
    ball
}

// __TRIALS__
/// Build a trial — returns the battle and its watches (orders are applied by
/// `setup`, which settles the balls first, like LINE-UP's own battery).
pub fn build_trial(id: &str, level: usize) -> (Battle, Vec<Watch>) {
    let mut b = field();
    let mut watches: Vec<Watch> = Vec::new();
    let (n, files) = shape(level, "pawnL");
    let w_front = frontage(level);
    match id {
        // ---- solo ----
        "SOLO-PLAIN" => {
            b.core_mut().field.tiles.fill(0);
            let fi = b.muster_at(0, "pawnL", n, 400.0, 800.0, 0.0, "C1".into(), files);
            b.form_mut(fi).facing0 = Some(0.0);
            watches.push(watch("solo", fi, Some((2000.0, 800.0))));
        }
        "SOLO-BOULDERS" => {
            b.core_mut().field.tiles.fill(0);
            scatter(
                &mut b,
                20,
                4242,
                &[(400.0, 800.0, 260.0), (2000.0, 800.0, 260.0)],
            );
            let fi = b.muster_at(0, "pawnL", n, 400.0, 800.0, 0.0, "C1".into(), files);
            b.form_mut(fi).facing0 = Some(0.0);
            watches.push(watch("solo", fi, Some((2000.0, 800.0))));
        }
        "SOLO-SCATTER" => {
            b.core_mut().field.tiles.fill(0);
            // dense, and nothing kept off the line: the block must weave
            scatter(&mut b, 36, 9109, &[]);
            let fi = b.muster_at(0, "pawnL", n, 400.0, 800.0, 0.0, "C1".into(), files);
            b.form_mut(fi).facing0 = Some(0.0);
            watches.push(watch("solo", fi, Some((2000.0, 800.0))));
        }
        // ---- defiles ----
        "DEFILE-WIDE" => {
            b.core_mut().field.tiles.fill(0);
            let gt = ((w_front * 2.2) / 32.0).round().max(4.0) as i64;
            wall_with_gap(&mut b, 37, 38, gt);
            let fi = b.muster_at(0, "pawnL", n, 500.0, 800.0, 0.0, "C1".into(), files);
            b.form_mut(fi).facing0 = Some(0.0);
            watches.push(watch("solo", fi, Some((1900.0, 800.0))));
        }
        "DEFILE-NARROW" => {
            b.core_mut().field.tiles.fill(0);
            let gt = ((w_front * 1.15) / 32.0).round().max(3.0) as i64;
            wall_with_gap(&mut b, 37, 38, gt);
            let fi = b.muster_at(0, "pawnL", n, 500.0, 800.0, 0.0, "C1".into(), files);
            b.form_mut(fi).facing0 = Some(0.0);
            watches.push(watch("solo", fi, Some((1900.0, 800.0))));
        }
        "DEFILE-FILE" => {
            b.core_mut().field.tiles.fill(0);
            // D29: the corridor fits only the FOLDED block — the outer files step back half a rank and in (the fold), the pitch relaxing after; the drawn frontage cannot pass at any pitch
            let br = tables::unit("pawnL").body_r * 2.0;
            let min_p = br + 1.5;
            let width = |cols: u32, p: f64| (cols as f64 - 1.0) * p + br;
            let fold_cols = files.div_ceil(2);
            let gt = ((width(fold_cols, min_p) + width(files, min_p)) / 2.0 / 32.0)
                .round()
                .max(2.0) as i64;
            wall_with_gap(&mut b, 37, 38, gt);
            let fi = b.muster_at(0, "pawnL", n, 500.0, 800.0, 0.0, "C1".into(), files);
            b.form_mut(fi).facing0 = Some(0.0);
            watches.push(watch("solo", fi, Some((1900.0, 800.0))));
        }
        "DEFILE-CLOSE" => {
            b.core_mut().field.tiles.fill(0);
            // D29: the corridor fits the CLOSED ranks but not the drawn frontage — the pitch compresses, no fold.  D30: one tile under the drawn width (the probe's envelope read gap+40: the walk's over-read).  D34: re-sized for the HONEST span walk — the gap is the one-shallower shape's width plus the commit's own margins, rounded up to tiles: exactly one honest fold may fire, the pitch compression stays forced at every level
            let br = tables::unit("pawnL").body_r * 2.0;
            let min_p = br + 1.5;
            let width = |cols: u32, p: f64| (cols as f64 - 1.0) * p + br;
            let gt = (((width(files.max(1) - 1, min_p) + 2.0 * cfg::NARROW_MARGIN) / 32.0).ceil()
                as i64)
                .clamp(2, 12);
            wall_with_gap(&mut b, 37, 38, gt);
            let fi = b.muster_at(0, "pawnL", n, 500.0, 800.0, 0.0, "C1".into(), files);
            b.form_mut(fi).facing0 = Some(0.0);
            watches.push(watch("solo", fi, Some((1900.0, 800.0))));
        }
        "DEFILE-CANT" => {
            b.core_mut().field.tiles.fill(0);
            // D29: a NARROW DIAGONAL channel — the drawn square front cannot thread it at any pitch or fold: the footprint wheels to the channel's skew for the passage, then realigns on exit.  D33: the carve walks at exactly 45 degrees so adjacent columns SHARE rows — the tile thread is connected (the old 2.5-rows-per-column slope left the strip disconnected and the planner fell back to the goal ghost).  D34: the channel widens (wd 6, perpendicular ~136 px) — the honest span walk prices the stair-notched throat where the over-reading probe dreamed 40 px of phantom room: at wd 3 the column folded to 4-5 files and the wheel had nothing left to bend (the bend-fold interaction jammed), at wd 6 it threads 6-7 wide with honest body margins and the wheel is the passage's own work again
            let cols_f = b.core().field.cols;
            let rows_f = b.core().field.rows as i64;
            let last = rows_f - 1;
            tile_rect(&mut b, 28, 0, 43, last, 3);
            let (ra, ca, cb, wd) = (10i64, 28i64, 43i64, 6i64);
            for c in ca..=cb {
                let rr = ra + (c - ca);
                for kk in -(wd >> 1)..(wd >> 1) + 1 {
                    let r = rr + kk;
                    if r >= 0 && r < rows_f {
                        b.core_mut().field.tiles[(r as usize) * cols_f + c as usize] = 0;
                    }
                }
            }
            let fi = b.muster_at(0, "pawnL", n, 500.0, 800.0, 0.0, "C1".into(), files);
            b.form_mut(fi).facing0 = Some(0.0);
            watches.push(watch("solo", fi, Some((1900.0, 800.0))));
        }
        "DEFILE-SNAKE" => {
            b.core_mut().field.tiles.fill(0);
            // wall 1: gap south of center; wall 2: gap north — the S
            let gt = ((w_front * 1.1) / 32.0).round().max(6.0) as i64;
            let last_row = b.core().field.rows as i64 - 1;
            let g1 = 31 - (gt >> 1); // south gap
            tile_rect(&mut b, 30, 0, 31, g1 - 1, 3);
            tile_rect(&mut b, 30, g1 + gt, 31, last_row, 3);
            let g2 = 19 - (gt >> 1); // north gap
            tile_rect(&mut b, 44, 0, 45, g2 - 1, 3);
            tile_rect(&mut b, 44, g2 + gt, 45, last_row, 3);
            let fi = b.muster_at(0, "pawnL", n, 400.0, 700.0, 0.0, "C1".into(), files);
            b.form_mut(fi).facing0 = Some(0.0);
            watches.push(watch("solo", fi, Some((2000.0, 900.0))));
        }
        // ---- crossings ----
        "CROSS-0" => {
            b.core_mut().field.tiles.fill(0);
            let a = b.muster_at(0, "pawnL", n, 400.0, 750.0, 0.0, "C1".into(), files);
            let c = b.muster_at(
                0,
                "pawnL",
                n,
                2000.0,
                850.0,
                std::f64::consts::PI,
                "C2".into(),
                files,
            );
            b.form_mut(a).facing0 = Some(0.0);
            b.form_mut(c).facing0 = Some(std::f64::consts::PI);
            watches.push(watch("A (east bound)", a, Some((2000.0, 850.0))));
            watches.push(watch("B (west bound)", c, Some((400.0, 750.0))));
        }
        "CROSS-45" => {
            b.core_mut().field.tiles.fill(0);
            let a = b.muster_at(0, "pawnL", n, 400.0, 800.0, 0.0, "C1".into(), files);
            let bfi = b.muster_at(0, "pawnL", n, 700.0, 300.0, 0.0, "C2".into(), files);
            for &fi in &[a, bfi] {
                b.form_mut(fi).facing0 = Some(0.0);
            }
            watches.push(watch("A (east bound)", a, Some((2000.0, 800.0))));
            watches.push(watch(
                "B (south-east diagonal)",
                bfi,
                Some((1900.0, 1500.0)),
            ));
        }
        "CROSS-90" => {
            b.core_mut().field.tiles.fill(0);
            let a = b.muster_at(0, "pawnL", n, 400.0, 800.0, 0.0, "C1".into(), files);
            let c = b.muster_at(
                0,
                "pawnL",
                n,
                1200.0,
                1500.0,
                -std::f64::consts::FRAC_PI_2,
                "C2".into(),
                files,
            );
            b.form_mut(a).facing0 = Some(0.0);
            b.form_mut(c).facing0 = Some(-std::f64::consts::FRAC_PI_2);
            watches.push(watch("A (east bound)", a, Some((2000.0, 800.0))));
            watches.push(watch("B (north bound)", c, Some((1200.0, 100.0))));
        }
        "CROSS-135" => {
            b.core_mut().field.tiles.fill(0);
            let a = b.muster_at(0, "pawnL", n, 400.0, 800.0, 0.0, "C1".into(), files);
            let c = b.muster_at(
                0,
                "pawnL",
                n,
                1800.0,
                1430.0,
                std::f64::consts::PI * 0.75,
                "C2".into(),
                files,
            );
            b.form_mut(a).facing0 = Some(0.0);
            b.form_mut(c).facing0 = Some(std::f64::consts::PI * 0.75);
            watches.push(watch("A (east bound)", a, Some((2000.0, 800.0))));
            watches.push(watch("B (north-west oblique)", c, Some((450.0, 80.0))));
        }
        "CROSS-UNEQUAL" => {
            b.core_mut().field.tiles.fill(0);
            // the big block east-bound; the quarter-size block north-bound
            let a = b.muster_at(0, "pawnL", n, 400.0, 800.0, 0.0, "C1".into(), files);
            let nb = (n / 4).max(10);
            let fb = (files / 4).max(4);
            let c = b.muster_at(
                0,
                "pawnL",
                nb,
                1200.0,
                1500.0,
                -std::f64::consts::FRAC_PI_2,
                "C2".into(),
                fb,
            );
            b.form_mut(a).facing0 = Some(0.0);
            b.form_mut(c).facing0 = Some(-std::f64::consts::FRAC_PI_2);
            watches.push(watch("A (big east bound)", a, Some((2000.0, 800.0))));
            watches.push(watch("B (quarter north bound)", c, Some((1200.0, 100.0))));
        }
        "CONVERGE-3" => {
            b.core_mut().field.tiles.fill(0);
            // a D22-compliant tight cluster: adjacent destinations spaced by the frontage so the parked lattices just clear each other — the stress is the approach crossing, and completion is real
            let off = w_front * 0.75;
            let w = b.muster_at(0, "pawnL", n, 400.0, 800.0, 0.0, "C1".into(), files);
            let e = b.muster_at(
                0,
                "pawnL",
                n,
                2000.0,
                800.0,
                std::f64::consts::PI,
                "C2".into(),
                files,
            );
            let s = b.muster_at(
                0,
                "pawnL",
                n,
                1200.0,
                1450.0,
                -std::f64::consts::FRAC_PI_2,
                "C3".into(),
                files,
            );
            b.form_mut(w).facing0 = Some(0.0);
            b.form_mut(e).facing0 = Some(std::f64::consts::PI);
            b.form_mut(s).facing0 = Some(-std::f64::consts::FRAC_PI_2);
            watches.push(watch("W", w, Some((1200.0 + off, 800.0))));
            watches.push(watch("E", e, Some((1200.0 - off, 800.0))));
            watches.push(watch("S", s, Some((1200.0, 800.0 + off))));
        }
        "CONVERGE-4" => {
            b.core_mut().field.tiles.fill(0);
            let off = w_front * 0.75;
            let w = b.muster_at(0, "pawnL", n, 400.0, 800.0, 0.0, "C1".into(), files);
            let e = b.muster_at(
                0,
                "pawnL",
                n,
                2000.0,
                800.0,
                std::f64::consts::PI,
                "C2".into(),
                files,
            );
            let s = b.muster_at(
                0,
                "pawnL",
                n,
                1200.0,
                1450.0,
                -std::f64::consts::FRAC_PI_2,
                "C3".into(),
                files,
            );
            let nfi = b.muster_at(
                0,
                "pawnL",
                n,
                1200.0,
                150.0,
                std::f64::consts::FRAC_PI_2,
                "C4".into(),
                files,
            );
            b.form_mut(w).facing0 = Some(0.0);
            b.form_mut(e).facing0 = Some(std::f64::consts::PI);
            b.form_mut(s).facing0 = Some(-std::f64::consts::FRAC_PI_2);
            b.form_mut(nfi).facing0 = Some(std::f64::consts::FRAC_PI_2);
            watches.push(watch("W", w, Some((1200.0 + off, 800.0))));
            watches.push(watch("E", e, Some((1200.0 - off, 800.0))));
            watches.push(watch("S", s, Some((1200.0, 800.0 + off))));
            watches.push(watch("N", nfi, Some((1200.0, 800.0 - off))));
        }
        "CROSS-PILE" => {
            b.core_mut().field.tiles.fill(0);
            // two cohorts ordered onto the SAME point from opposite sides — the contested destination (the fit-slide's ground truth)
            let a = b.muster_at(0, "pawnL", n, 400.0, 700.0, 0.0, "C1".into(), files);
            let c = b.muster_at(
                0,
                "pawnL",
                n,
                2000.0,
                900.0,
                std::f64::consts::PI,
                "C2".into(),
                files,
            );
            b.form_mut(a).facing0 = Some(0.0);
            b.form_mut(c).facing0 = Some(std::f64::consts::PI);
            watches.push(watch("A (from the west)", a, Some((1200.0, 800.0))));
            watches.push(watch("B (from the east)", c, Some((1200.0, 800.0))));
        }
        // ---- overtakes ----
        "OVERTAKE-OPEN" => {
            b.core_mut().field.tiles.fill(0);
            let (np, fp) = shape(level, "pawnL");
            let (nk, fk) = shape(level, "knightL");
            let p = b.muster_at(0, "pawnL", np, 600.0, 800.0, 0.0, "C1".into(), fp);
            let k = b.muster_at(0, "knightL", nk, 300.0, 800.0, 0.0, "C2".into(), fk);
            for &fi in &[p, k] {
                b.form_mut(fi).facing0 = Some(0.0);
            }
            // D22: the halts are distinct (the fast one takes the farther spot)
            watches.push(watch("pawns (slow)", p, Some((1900.0, 800.0))));
            watches.push(watch("knights (fast)", k, Some((2000.0, 800.0))));
        }
        "OVERTAKE-DEFILE" => {
            b.core_mut().field.tiles.fill(0);
            let gt = ((w_front * 1.6) / 32.0).round().max(4.0) as i64;
            wall_with_gap(&mut b, 37, 38, gt);
            let (np, fp) = shape(level, "pawnL");
            let (nk, fk) = shape(level, "knightL");
            let p = b.muster_at(0, "pawnL", np, 600.0, 800.0, 0.0, "C1".into(), fp);
            let k = b.muster_at(0, "knightL", nk, 300.0, 800.0, 0.0, "C2".into(), fk);
            for &fi in &[p, k] {
                b.form_mut(fi).facing0 = Some(0.0);
            }
            watches.push(watch("pawns (slow)", p, Some((1900.0, 800.0))));
            watches.push(watch("knights (fast)", k, Some((2000.0, 800.0))));
        }
        "OVERTAKE-COLUMN" => {
            b.core_mut().field.tiles.fill(0);
            // three speeds in one lane: slowest starts ahead, nearest; the halts are spaced by the frontage (D22: never inside a parked friend's ground) — the stress is the shared-lane approach
            let (nr, fr) = shape(level, "rookH");
            let (np, fp) = shape(level, "pawnL");
            let (nk, fk) = shape(level, "knightL");
            let sep = w_front + 48.0;
            let r = b.muster_at(
                0,
                "rookH",
                nr,
                400.0 + 2.0 * sep,
                800.0,
                0.0,
                "C1".into(),
                fr,
            );
            let p = b.muster_at(0, "pawnL", np, 400.0 + sep, 800.0, 0.0, "C2".into(), fp);
            let k = b.muster_at(0, "knightL", nk, 400.0, 800.0, 0.0, "C3".into(), fk);
            for &fi in &[r, p, k] {
                b.form_mut(fi).facing0 = Some(0.0);
            }
            watches.push(watch("rooks (slowest)", r, Some((2000.0, 800.0))));
            watches.push(watch("pawns (mid)", p, Some((2000.0 - sep, 800.0))));
            watches.push(watch(
                "knights (fastest)",
                k,
                Some((2000.0 - 2.0 * sep, 800.0)),
            ));
        }
        // ---- balls ----
        "BALL-LINE" => {
            b.core_mut().field.tiles.fill(0);
            let ball = ball(&mut b, level, 700.0, 800.0);
            // the share plan: one line along x = 1200, y 350..1250, facing east
            const G0Y: f64 = 350.0;
            const G1Y: f64 = 1250.0;
            const FACING: f64 = 0.0;
            let mut order = ball.clone();
            order.sort_by(|&x, &y| b.form(x).anchor_y.partial_cmp(&b.form(y).anchor_y).unwrap());
            let share = (G1Y - G0Y) / ball.len() as f64;
            for (k, &fi) in order.iter().enumerate() {
                let center = G0Y + ((k as f64) + 0.5) * share;
                let cnt = b.form(fi).members.len();
                let sp = b.form(fi).spacing;
                let fl = ((share / sp).floor() as u32).clamp(1, cnt as u32);
                let ranks = (((cnt as f64) / fl as f64).ceil() as u32).max(1);
                let dep = sp * 1.5;
                let px = 1200.0 - FACING.cos() * ((ranks - 1) as f64 * dep) * 0.5;
                let py = center - FACING.sin() * ((ranks - 1) as f64 * dep) * 0.5;
                watches.push(watch_place(
                    format!("ball {}", k + 1),
                    fi,
                    (px, py, FACING, fl),
                ));
            }
        }
        "BALL-COLUMN" => {
            b.core_mut().field.tiles.fill(0);
            let ball = ball(&mut b, level, 700.0, 800.0);
            // the share plan: six narrow columns trailing in depth, the share pitch level-scaled so the whole train fits the field (files chosen so ranks*depth × 6 + gaps ≤ 1480 px)
            let n = b.form(ball[0]).members.len();
            let sp = b.form(ball[0]).spacing;
            let fl = ((n as f64 / 11.0).ceil() as u32).clamp(4, 30);
            let ranks = (((n as f64) / fl as f64).ceil() as u32).max(1);
            let dep = sp * 1.5;
            let share_d = ranks as f64 * dep;
            let gap = ((1480.0 - 6.0 * share_d) / 5.0).clamp(24.0, 96.0);
            let mut order = ball.clone();
            order.sort_by(|&x, &y| b.form(x).anchor_x.partial_cmp(&b.form(y).anchor_x).unwrap());
            for (k, &fi) in order.iter().enumerate() {
                let py = 60.0 + share_d * 0.5 + k as f64 * (share_d + gap);
                let px = 1400.0 - ((ranks - 1) as f64 * dep) * 0.5;
                watches.push(watch_place(
                    format!("ball {}", k + 1),
                    fi,
                    (px, py, 0.0, fl),
                ));
            }
        }
        // ---- swaps + multi ----
        "SWAP-LATERAL" => {
            b.core_mut().field.tiles.fill(0);
            let a = b.muster_at(0, "pawnL", n, 700.0, 550.0, 0.0, "C1".into(), files);
            let c = b.muster_at(0, "pawnL", n, 700.0, 1050.0, 0.0, "C2".into(), files);
            for &fi in &[a, c] {
                b.form_mut(fi).facing0 = Some(0.0);
            }
            watches.push(watch("A (north lane)", a, Some((1900.0, 1050.0))));
            watches.push(watch("B (south lane)", c, Some((1900.0, 550.0))));
        }
        "SWAP-THROUGH" => {
            b.core_mut().field.tiles.fill(0);
            let a = b.muster_at(0, "pawnL", n, 500.0, 800.0, 0.0, "C1".into(), files);
            let c = b.muster_at(
                0,
                "pawnL",
                n,
                1900.0,
                800.0,
                std::f64::consts::PI,
                "C2".into(),
                files,
            );
            b.form_mut(a).facing0 = Some(0.0);
            b.form_mut(c).facing0 = Some(std::f64::consts::PI);
            watches.push(watch("A (west home)", a, Some((1900.0, 800.0))));
            watches.push(watch("B (east home)", c, Some((500.0, 800.0))));
        }
        "TRAIN-3" => {
            b.core_mut().field.tiles.fill(0);
            // three in file onto depth-spaced halts (a frontage apart — D22: no halt inside a parked friend's ground): the serial squeeze is the shared-lane approach itself
            let sep = w_front + 48.0;
            let a = b.muster_at(0, "pawnL", n, 400.0, 800.0, 0.0, "C1".into(), files);
            let c = b.muster_at(0, "pawnL", n, 400.0 + sep, 800.0, 0.0, "C2".into(), files);
            let d = b.muster_at(
                0,
                "pawnL",
                n,
                400.0 + 2.0 * sep,
                800.0,
                0.0,
                "C3".into(),
                files,
            );
            for &fi in &[a, c, d] {
                b.form_mut(fi).facing0 = Some(0.0);
            }
            watches.push(watch("head", a, Some((2000.0, 800.0))));
            watches.push(watch("middle", c, Some((2000.0 - sep, 800.0))));
            watches.push(watch("tail", d, Some((2000.0 - 2.0 * sep, 800.0))));
        }
        "STREAM-4" => {
            b.core_mut().field.tiles.fill(0);
            // four lanes: the inner two swap, the outer two stream straight — the lane pitch level-scaled so rest lattices just clear
            let pitch = 160.0_f64.max(w_front + 40.0);
            let y0 = 800.0 - 1.5 * pitch;
            let lanes: Vec<f64> = (0..4).map(|k| y0 + k as f64 * pitch).collect();
            for (k, &y) in lanes.iter().enumerate() {
                let fi = b.muster_at(0, "pawnL", n, 400.0, y, 0.0, format!("C{}", k + 1), files);
                b.form_mut(fi).facing0 = Some(0.0);
                // the inner pair (1, 2) swaps lanes; the outer pair streams
                let dy = lanes[match k {
                    1 => 2,
                    2 => 1,
                    other => other,
                }];
                watches.push(watch(format!("stream {}", k + 1), fi, Some((2000.0, dy))));
            }
        }
        "FIELD-MARCH" => {
            b.core_mut().field.tiles.fill(0);
            // two ranks of three, both ordered into the OTHER rank's ground with mirrored columns — the six-way weave, spacing level-scaled
            let sep = 300.0_f64.max(w_front + 40.0);
            let rsep = 320.0_f64.max(w_front + 40.0);
            let ys = [800.0 - rsep * 0.5, 800.0 + rsep * 0.5];
            let mut k = 0;
            for (ri, &y) in ys.iter().enumerate() {
                for c in 0..3 {
                    k += 1;
                    let x = 400.0 + c as f64 * sep;
                    let fi = b.muster_at(0, "pawnL", n, x, y, 0.0, format!("C{k}"), files);
                    b.form_mut(fi).facing0 = Some(0.0);
                    // cross into the other rank, mirrored in column
                    let dy = ys[1 - ri];
                    let dx = 1600.0 + (2 - c) as f64 * sep;
                    watches.push(watch(format!("block {k}"), fi, Some((dx, dy))));
                }
            }
        }
        // ---- passage (P16: a mover through a standing holder) ----
        "PASSAGE-FRONT" => {
            b.core_mut().field.tiles.fill(0);
            // the forward passage of lines: the mover comes from the holder's REAR and walks out through its front, along the holder's facing — the file lanes run the way the mover walks
            let h = b.muster_at(0, "pawnL", n, 1200.0, 800.0, 0.0, "holder".into(), files);
            let x = b.muster_at(0, "pawnL", n, 400.0, 800.0, 0.0, "mover".into(), files);
            b.form_mut(h).facing0 = Some(0.0);
            b.form_mut(x).facing0 = Some(0.0);
            watches.push(watch("mover", x, Some((2000.0, 800.0))));
            watches.push(watch("holder", h, None));
        }
        "PASSAGE-FLANK" => {
            b.core_mut().field.tiles.fill(0);
            // the mover crosses the holder's front edge-on, flank to flank — the lanes it needs run BETWEEN THE RANKS (open ranks), not between the files: the opening axis is the mover's, not the holder's own front
            let h = b.muster_at(
                0,
                "pawnL",
                n,
                1200.0,
                800.0,
                -std::f64::consts::FRAC_PI_2,
                "holder".into(),
                files,
            );
            let x = b.muster_at(0, "pawnL", n, 400.0, 800.0, 0.0, "mover".into(), files);
            b.form_mut(h).facing0 = Some(-std::f64::consts::FRAC_PI_2);
            b.form_mut(x).facing0 = Some(0.0);
            watches.push(watch("mover", x, Some((2000.0, 800.0))));
            watches.push(watch("holder", h, None));
        }
        "PASSAGE-OBLIQUE" => {
            b.core_mut().field.tiles.fill(0);
            // the mover walks the 45° diagonal straight through the holder's centre (600,200) → (1800,1400): neither axis is the holder's.  It musters already facing its line of march — the course measures the passage, not a parade-ground wheel at the start
            let diag = std::f64::consts::FRAC_PI_4;
            let h = b.muster_at(0, "pawnL", n, 1200.0, 800.0, 0.0, "holder".into(), files);
            let x = b.muster_at(0, "pawnL", n, 600.0, 200.0, diag, "mover".into(), files);
            b.form_mut(h).facing0 = Some(0.0);
            b.form_mut(x).facing0 = Some(diag);
            watches.push(watch("mover", x, Some((1800.0, 1400.0))));
            watches.push(watch("holder", h, None));
        }
        "PASSAGE-GATE" => {
            b.core_mut().field.tiles.fill(0);
            // two holders with 0.6 of a frontage between their lattices — the mover (a full frontage wide, close order) does NOT fit: the inner files give ground, or the mover squeezes.  The smallest displacement that clears the lane is 0.2 frontage per side
            let off = 0.8 * w_front;
            let hn = b.muster_at(
                0,
                "pawnL",
                n,
                1200.0,
                800.0 - off,
                0.0,
                "holder N".into(),
                files,
            );
            let hs = b.muster_at(
                0,
                "pawnL",
                n,
                1200.0,
                800.0 + off,
                0.0,
                "holder S".into(),
                files,
            );
            let x = b.muster_at(0, "pawnL", n, 400.0, 800.0, 0.0, "mover".into(), files);
            for &fi in &[hn, hs, x] {
                b.form_mut(fi).facing0 = Some(0.0);
            }
            watches.push(watch("mover", x, Some((2000.0, 800.0))));
            watches.push(watch("holder N", hn, None));
            watches.push(watch("holder S", hs, None));
        }
        // ---- turn (D28: the world-relative assignment's exhibit) ----
        "TURN-90" => {
            b.core_mut().field.tiles.fill(0);
            // a 90-degree order: the world-relative assignment lerps the block onto the wide front (SMOOTH); the cohort-relative indices rotate it through its own centre (the references — measured, not asserted)
            let fi = b.muster_at(0, "pawnL", n, 400.0, 800.0, 0.0, "solo".into(), files);
            b.form_mut(fi).facing0 = Some(0.0);
            watches.push(watch("solo", fi, Some((400.0, 150.0))));
        }
        "MARCH-TURN" => {
            b.core_mut().field.tiles.fill(0);
            // D28: march facing != final facing — mustered facing west, placed facing south: on the march the body faces the travel bearing (west) while the footprint is already the arrival (south) orientation; at arrival the bodies turn south in place
            let fi = b.muster_at(0, "pawnL", n, 2000.0, 800.0, 0.0, "solo".into(), files);
            b.form_mut(fi).facing0 = Some(std::f64::consts::PI);
            watches.push(watch_place(
                "solo",
                fi,
                (
                    600.0,
                    800.0,
                    std::f64::consts::FRAC_PI_2,
                    shape(level, "pawnL").1,
                ),
            ));
        }
        "TURN-IN-PLACE" => {
            b.core_mut().field.tiles.fill(0);
            // D28: a turn in place moves nobody — the placement lands on the standing anchor with the same files, so only the body facing turns (SMOOTH); the references re-lay the lattice and walk the block through its centre
            let fi = b.muster_at(0, "pawnL", n, 800.0, 800.0, 0.0, "solo".into(), files);
            b.form_mut(fi).facing0 = Some(0.0);
            watches.push(watch_place(
                "solo",
                fi,
                (800.0, 800.0, std::f64::consts::FRAC_PI_2, files),
            ));
        }
        "PASSAGE-SIDLE" => {
            b.core_mut().field.tiles.fill(0);
            // the FLANK geometry, but the mover is PLACED facing front (across its course): the road must follow the line of march (the march frame), not the facing — under the references the stand never opens and the mover stretches; under SMOOTH the lanes open on time
            let h = b.muster_at(
                0,
                "pawnL",
                n,
                1200.0,
                800.0,
                -std::f64::consts::FRAC_PI_2,
                "holder".into(),
                files,
            );
            let x = b.muster_at(0, "pawnL", n, 400.0, 800.0, 0.0, "mover".into(), files);
            b.form_mut(h).facing0 = Some(-std::f64::consts::FRAC_PI_2);
            b.form_mut(x).facing0 = Some(0.0);
            watches.push(watch_place(
                "mover",
                x,
                (
                    2000.0,
                    800.0,
                    -std::f64::consts::FRAC_PI_2,
                    shape(level, "pawnL").1,
                ),
            ));
            watches.push(watch("holder", h, None));
        }
        _ => panic!("no trial {id}"),
    }
    paint(&mut b);
    (b, watches)
}

/// Build + settle the balls + apply the orders under `style` — the trials' Run.  The style is set BEFORE the orders so order-time laws (SMOOTH's world-relative assignment) see it.
pub fn setup_trial_with(id: &str, level: usize, style: Style) -> (Battle, Vec<Watch>) {
    let (mut b, watches) = build_trial(id, level);
    b.set_style(style);
    let has_place = watches.iter().any(|w| w.place.is_some());
    if has_place {
        // the ball settles into its clump first (LINE-UP's discipline)
        for _ in 0..30 {
            b.update(1.0 / 30.0);
        }
        for w in &watches {
            if let Some((px, py, pf, pfl)) = w.place {
                b.order_place(w.formation, px, py, pf, pfl);
            }
        }
    } else {
        for w in &watches {
            if let Some((x, y)) = w.order {
                b.order_move(w.formation, x, y);
            }
        }
    }
    (b, watches)
}

/// Build + settle the balls + apply the orders — the trials' Run (the default style).
pub fn setup_trial(id: &str, level: usize) -> (Battle, Vec<Watch>) {
    setup_trial_with(id, level, Style::Base)
}

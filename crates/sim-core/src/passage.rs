//! passage.rs
//! Produces: P16 — the passage of lines (drill handbook): a STANDING cohort (no order in hand) that a genuine passer will cross opens lanes for it, and the passer extends its files on approach.  The plan is drawn ONCE from the closed stand and latched in Formation.pass_frame; the places march out at PASS_OPEN_V; the lanes walk home when the passer's rear clears.  Carried by YIELD, DRILL and GOVERNED+DRILL (styles.rs); BASE/SWARM/GOVERNED keep the bare contact physics.  The plan/lanes/march/close doctrine lives in docs/design/movement_styles.md.
//! Consumes: battle.rs (slots/anchors/pass_k/pass_frame), styles.rs (the per-tick hook), v8_trig, sim-data (cfg::PASS_*, tables::body_r).

use crate::battle::{Battle, CoreState, form, form_mut};
use crate::v8_trig;
use bevy_ecs::world::World;
use sim_data::config::cfg;
use sim_data::tables;

/// the latched plan: the road as it was drawn the tick the opening began
#[derive(Clone, Debug, Default)]
pub struct PassFrame {
    /// the passer this plan was drawn for
    pub passer: usize,
    /// its anchor at plan time — the lateral origin of every band
    pub ox: f64,
    pub oy: f64,
    /// its facing: the files (the bands) run along this line
    pub facing: f64,
    /// the bands — each file's lateral offset from (ox, oy) at passage pitch
    pub bands: Vec<f64>,
    /// the passage pitch (a lane cell is this wide)
    pub pitch: f64,
    /// every place's walk to its lane at full open (world frame, from the
    /// CLOSED stand) — fixed the tick the plan is drawn, never re-solved
    pub off: Vec<(f64, f64)>,
    /// the longest of those walks: the opening's pace is PASS_OPEN_V / this
    pub walk: f64,
}

/// what a passer means to a standing cohort this tick
struct Link {
    /// body gap along the passer's facing (≤ 0: the bodies overlap)
    g: f64,
    /// the passer's pace along its facing
    v_d: f64,
    /// a genuine passer, on a crossing course, near enough that the plan
    /// may be needed (the window is deliberately generous; the exact moment
    /// is decided by the walk itself once the plan is drawn)
    fresh: bool,
    /// the stand's lateral extent about the passer's centre: [lo, hi_l].
    /// A stand entirely on one side (lo > 0, or hi_l < 0) flanks the road;
    /// one that straddles the axis is being passed through.
    lo: f64,
    hi_l: f64,
}

/// what "a file's own side of the road" means for one stand
#[derive(Clone, Copy)]
struct Side {
    /// half the sliver on the centre line (0 when a band sits on it)
    slack: f64,
    /// a straddling stand gives that lane to its left half (else its right)
    centre_left: bool,
    /// the stand has files on both sides of the centre line
    straddle: bool,
}

impl Side {
    /// may a file at `l` stand at `q`?  (never across the centre line)
    fn ok(self, l: f64, q: f64) -> bool {
        if l < 0.0 {
            q <= self.slack || (self.straddle && self.centre_left)
        } else if l > 0.0 {
            q >= -self.slack || (self.straddle && !self.centre_left)
        } else {
            true
        }
    }
}

const INF: f64 = 1e30;
/// the lane assignment's grid, in px
const LANE_STEP: f64 = 0.5;

impl Battle {
    /// the per-tick P16 hook — after the style's own slot law.  A cohort
    /// with no order in hand is the stand; a cohort in flight is the passer.
    /// D29 SMOOTH: a mover ALSO yields to a faster mover on its course — the
    /// lanes open between two moving formations (the slower opens for the
    /// faster; ties: the higher index yields).
    pub(crate) fn passage_of_lines(core: &mut CoreState, world: &mut World, fi: usize, dt: f64) {
        // D41: the play retires for the time being (cfg::PASSAGES_ON) — the flip restores it
        if !cfg::PASSAGES_ON {
            return;
        }
        let standing = form(core, world, fi).dest.is_none();
        if standing {
            Self::stand_opens(core, world, fi, dt, false);
        } else {
            Self::passer_extends(core, world, fi, dt);
            if core.movement_style.smooth_laws() {
                Self::stand_opens(core, world, fi, dt, true);
            }
        }
    }

    /// the passer: does a stand lie on my course?  → the files open, each
    /// at no more than PASS_OPEN_V, so the men keep their places.
    /// The opening is CAPPED by the ground it needs: a stand flanking the
    /// road (entirely on one side of the passer's axis) is what the files
    /// must clear, and the passer never opens past its inner edge + need.
    /// A stand the road runs through is passed at full passage pitch.
    fn passer_extends(core: &mut CoreState, world: &mut World, fi: usize, dt: f64) {
        let march = core.movement_style.uses_march_frame();
        // a stand that just took an order: its lanes are dropped (the men dress home on the march) and the extension starts from closed files.  D29 SMOOTH: a mover manages its own mobile-lane frame in stand_opens (it decays with the passer's link) — the drop here would kill the ramp every tick
        if !core.movement_style.smooth_laws() && form(core, world, fi).pass_frame.is_some() {
            let f = form_mut(core, world, fi);
            f.pass_frame = None;
            f.pass_k = 0.0;
            f.lane_k = 0.0;
        }
        let (fx, fy, ax, ay, avx, avy, half) = {
            let f = form(core, world, fi);
            let (r_fx, r_fy) = Self::road_axis(core, world, fi, march);
            let mut half = 0.0f64;
            for s in &f.slots {
                half = half.max((-(s.x - f.anchor_x) * r_fy + (s.y - f.anchor_y) * r_fx).abs());
            }
            (r_fx, r_fy, f.anchor_x, f.anchor_y, f.avx, f.avy, half)
        };
        let n = core.formations.len();
        let body_r = tables::unit(form(core, world, fi).dominant).body_r;
        let need = body_r * 2.0 + cfg::PASS_CLEAR;
        // the innermost flanking stand's edge, as a half-frontage the files may not exceed (a stand straddling the axis — the road runs through it — imposes no cap)
        let mut cap = f64::INFINITY;
        let mut on = false;
        for hi in 0..n {
            if hi == fi {
                continue;
            }
            let Some(lk) = Self::passage_link(core, world, hi, fi) else {
                continue;
            };
            if lk.g < 0.0
                || lk.fresh
                    && lk.g
                        <= lk.v_d * (cfg::PASS_EXT * half / cfg::PASS_OPEN_V + cfg::PASS_MARGIN_S)
            {
                on = true;
            }
            if lk.lo > 0.0 {
                cap = cap.min(lk.lo - need);
            }
            if lk.hi_l < 0.0 {
                cap = cap.min(-(lk.hi_l + need));
            }
        }
        // the half-frontage at full open: (1 + PASS_EXT) × the closed one, never past the cap
        let half_open = ((1.0 + cfg::PASS_EXT) * half).min(cap).max(0.0);
        let walk = (half_open - half).abs().max(1.0);
        // never below the closed half-frontage: an opening that cannot open (the cap is inside the closed frontage) is no opening at all
        let half_open = half_open.max(half);
        let k0 = form(core, world, fi).pass_k;
        let k = if on {
            (k0 + dt * cfg::PASS_OPEN_V / walk).min(1.0)
        } else {
            (k0 - dt * cfg::PASS_OPEN_V / walk).max(0.0)
        };
        let f = form_mut(core, world, fi);
        f.pass_k = k;
        if k <= 0.0 {
            return;
        }
        // every file interpolates between its closed lateral position and the open one (which is clamped to ±half_open), about the anchor
        let px = -fy;
        let py = fx;
        for s in f.slots.iter_mut() {
            let rx = s.x - ax;
            let ry = s.y - ay;
            let lat = rx * px + ry * py;
            let along = rx * fx + ry * fy;
            let open = if half > 0.0 {
                (lat * (1.0 + cfg::PASS_EXT)).min(half_open).max(-half_open)
            } else {
                lat
            };
            let lat_k = lat + (open - lat) * k;
            s.x = ax + px * lat_k + fx * along;
            s.y = ay + py * lat_k + fy * along;
            s.vx = avx;
            s.vy = avy;
        }
    }

    /// the stand: open the lanes a crossing passer needs, exactly when the
    /// walk out can just finish before its body arrives.  The plan is drawn
    /// ONCE — from the closed places — and from then on the tick only lays
    /// `k × off` over them, so every place walks its full distance at a
    /// pace of PASS_OPEN_V and they all reach their lanes together.
    fn stand_opens(core: &mut CoreState, world: &mut World, fi: usize, dt: f64, mobile: bool) {
        let n = core.formations.len();
        let (spacing, body_r) = {
            let f = form(core, world, fi);
            (f.spacing, tables::unit(f.dominant).body_r)
        };
        let need = body_r * 2.0 + cfg::PASS_CLEAR;
        // no plan, no opening: a just-landed passer's extension ramp never leaks into its lanes
        let (k_ext, slots, frame0) = {
            let f = form(core, world, fi);
            (
                if mobile { f.lane_k } else { f.pass_k },
                f.slots.iter().map(|s| (s.x, s.y)).collect::<Vec<_>>(),
                f.pass_frame.clone(),
            )
        };
        let mut frame = frame0;
        let k0 = if frame.is_some() { k_ext } else { 0.0 };
        let mut on = false;
        // the plan in hand keeps its passer while that passer is still linked (a second passer then only holds the lanes open: contacts cover what its own lanes would have)
        let mut keeper = frame.as_ref().map(|fr| fr.passer);
        if let Some(kp) = keeper
            && Self::passage_link(core, world, fi, kp).is_none()
        {
            keeper = None;
        }
        for pi in 0..n {
            if pi == fi {
                continue;
            }
            // D29: the MOBILE stand yields — the slower opens for the faster, ties to the higher index; a standing stand serves every genuine passer as before
            if mobile {
                let (my_speed, pi_speed) =
                    (form(core, world, fi).speed, form(core, world, pi).speed);
                let yields = my_speed < pi_speed || (my_speed == pi_speed && fi > pi);
                if !yields {
                    continue;
                }
            }
            let Some(lk) = Self::passage_link(core, world, fi, pi) else {
                continue;
            };
            let mine = keeper == Some(pi);
            if lk.g < 0.0 {
                // already in the ground: open, late or not
                if !mine && keeper.is_none() {
                    let dbg = std::env::var("P16_DEBUG").is_ok().then(|| {
                        let p = form(core, world, pi);
                        let h = form(core, world, fi);
                        (
                            p.facing, p.anchor_x, p.anchor_y, h.anchor_x, h.anchor_y, p.files,
                            p.spacing,
                        )
                    });
                    let fr = Self::draw_plan(core, world, pi, &slots, need, spacing);
                    if let Some((pf, px, py, hx, hy, fl, sp)) = dbg {
                        eprintln!(
                            "P16 latch#plan stand={fi} passer={pi} g={:.1} walk={:.1} via=g<0 | p.facing={:.4} p.anchor=({:.1},{:.1}) h.anchor=({:.1},{:.1}) p.files={} p.spacing={:.1}",
                            lk.g, fr.walk, pf, px, py, hx, hy, fl, sp
                        );
                    }
                    frame = Some(fr);
                }
                on = true;
            } else if lk.fresh || mine {
                let fr = match &frame {
                    Some(fr) if mine => fr.clone(),
                    _ => Self::draw_plan(core, world, pi, &slots, need, spacing),
                };
                // the moment it becomes needed: the longest walk just fits before the passer's body arrives (plus the settle time)
                if lk.g <= lk.v_d * (fr.walk / cfg::PASS_OPEN_V + cfg::PASS_MARGIN_S) {
                    if !mine && keeper.is_none() && std::env::var("P16_DEBUG").is_ok() {
                        eprintln!(
                            "P16 latch#plan stand={fi} passer={pi} g={:.1} v_d={:.2} walk={:.1} via=window",
                            lk.g, lk.v_d, fr.walk
                        );
                    }
                    on = true;
                    if mine || keeper.is_none() {
                        frame = Some(fr);
                    }
                }
            }
        }
        let Some(fr) = frame else {
            return;
        };
        if fr.walk <= 0.0 || fr.off.len() != slots.len() {
            if !on {
                let f = form_mut(core, world, fi);
                f.pass_frame = None;
                if mobile {
                    f.lane_k = 0.0;
                } else {
                    f.pass_k = 0.0;
                }
            }
            return;
        }
        let k = if on {
            (k0 + dt * cfg::PASS_OPEN_V / fr.walk).min(1.0)
        } else {
            (k0 - dt * cfg::PASS_OPEN_V / fr.walk).max(0.0)
        };
        let f = form_mut(core, world, fi);
        if mobile {
            f.lane_k = k;
        } else {
            f.pass_k = k;
        }
        if k <= 0.0 {
            f.pass_frame = None;
            return;
        }
        f.pass_frame = Some(fr.clone());
        for (si, o) in fr.off.iter().enumerate() {
            if let Some(s) = f.slots.get_mut(si) {
                s.x += k * o.0;
                s.y += k * o.1;
            }
        }
    }

    /// the passage road's axis for the passer `pi`: its facing — or, under the march frame (SMOOTH) while it actually moves, its line of march (the velocity bearing; the same rule YIELD's dress-right step uses).  A cross-body passer gets a road its men can actually walk
    fn road_axis(core: &CoreState, world: &World, pi: usize, march: bool) -> (f64, f64) {
        let p = form(core, world, pi);
        let spd2 = p.avx * p.avx + p.avy * p.avy;
        if march && spd2 > 1.0 {
            (p.avx / spd2.sqrt(), p.avy / spd2.sqrt())
        } else {
            (v8_trig::cos(p.facing), v8_trig::sin(p.facing))
        }
    }

    /// the stand `hi` and the passer `pi`: the geometry of a crossing, and
    /// whether the passer is a GENUINE one (still far from its own
    /// destination — the shared passer gate) near enough to plan for.
    fn passage_link(core: &CoreState, world: &World, hi: usize, pi: usize) -> Option<Link> {
        let h = form(core, world, hi);
        let p = form(core, world, pi);
        // D29 SMOOTH: a mover may be the stand for a genuine passer — the lanes open between two moving formations (the references keep the standing-only rule)
        let mobile = core.movement_style.smooth_laws();
        if (h.dest.is_some() && !mobile)
            || h.removed
            || h.slots.is_empty()
            || p.removed
            || p.slots.is_empty()
            || p.army != h.army
        {
            return None;
        }
        let d = p.dest?;
        let dist = ((p.anchor_x - d.0).powi(2) + (p.anchor_y - d.1).powi(2)).sqrt();
        if dist <= 0.6 {
            return None; // it has landed: it is standing, not passing
        }
        let genuine = dist > p.spacing * 4.0;
        let march = core.movement_style.uses_march_frame();
        let (fx, fy) = Self::road_axis(core, world, pi, march);
        let lx = -fy;
        let ly = fx;
        // the two bodies' extents in the passer's frame.  Anchor-relative extents lie for a mover: at order issue `record_dest_slots` lays the slots at the DESTINATION pose while the anchor is still at the start, and the open-lane displacement moves a stand's slots without moving its anchor — so each body is measured about its slot cloud's centre, which is right in every pose the hook sees
        let (h_cx, h_cy) = {
            let (mut sx, mut sy) = (0.0, 0.0);
            for s in &h.slots {
                sx += s.x;
                sy += s.y;
            }
            let m = h.slots.len().max(1) as f64;
            (sx / m, sy / m)
        };
        let (p_cx, p_cy) = {
            let (mut sx, mut sy) = (0.0, 0.0);
            for s in &p.slots {
                sx += s.x;
                sy += s.y;
            }
            let m = p.slots.len().max(1) as f64;
            (sx / m, sy / m)
        };
        let (mut h_along, mut lo, mut hi_l) = (0.0f64, f64::MAX, f64::MIN);
        for s in &h.slots {
            let rx = s.x - h_cx;
            let ry = s.y - h_cy;
            h_along = h_along.max((rx * fx + ry * fy).abs());
            let l = rx * lx + ry * ly;
            lo = lo.min(l);
            hi_l = hi_l.max(l);
        }
        let mut p_along = 0.0f64;
        for s in &p.slots {
            let rx = s.x - p_cx;
            let ry = s.y - p_cy;
            p_along = p_along.max((rx * fx + ry * fy).abs());
        }
        // where the stand sits relative to the passer: along its facing, and across it — the bodies' CENTRES, so the gap reads the same at every size (the extents are half-depths on top of it)
        let hx = h_cx - p_cx;
        let hy = h_cy - p_cy;
        let ahead = hx * fx + hy * fy;
        if ahead < -(p_along + h_along) - cfg::PASS_MARGIN_PX {
            return None; // the passer's rear is clear of the stand
        }
        let lat = hx * lx + hy * ly;
        let g = ahead - p_along - h_along;
        // the CLOSING pace along the road: the stand's own motion counts (a mobile stand recedes or closes — D29; a standing stand's anchor is at rest, so this is the passer's pace there, unchanged)
        let v_d = (p.avx - h.avx) * fx + (p.avy - h.avy) * fy;
        let body_r = tables::unit(p.dominant).body_r;
        let need = body_r * 2.0 + cfg::PASS_CLEAR;
        // the CLOSED frontage is the one that must touch the stand: files opened for a stand they would already have cleared help nobody.  The march frame (SMOOTH) reads the passer's real across-road footprint from its slot cloud — a cross-body mover's is its depth, not files x spacing
        let a_closed = if march {
            let mut a_lat = 0.0f64;
            for s in &p.slots {
                let rx = s.x - p_cx;
                let ry = s.y - p_cy;
                a_lat = a_lat.max((rx * lx + ry * ly).abs());
            }
            a_lat
        } else {
            0.5 * p.files as f64 * p.spacing
        };
        let b_lat = 0.5 * (hi_l - lo);
        // the window bounds the longest walk either side can need — the stand's files to clear ground the passer's own frontage covers — and is deliberately generous: the opening itself waits for the walk
        let reach = a_closed + b_lat + lat.abs() + need;
        let fresh = genuine
            && v_d > 0.0
            && lat + a_closed > lo - need
            && lat - a_closed < hi_l + need
            && g <= v_d * (cfg::PASS_T_FACTOR * reach / cfg::PASS_OPEN_V + cfg::PASS_MARGIN_S);
        Some(Link {
            g,
            v_d,
            fresh,
            lo,
            hi_l,
        })
    }

    /// draw the plan for the stand and the passer `pi` as they stand now:
    /// the passer's files opened to the passage pitch (the bands), and every
    /// closed place's walk to its lane.
    fn draw_plan(
        core: &mut CoreState,
        world: &mut World,
        pi: usize,
        slots: &[(f64, f64)],
        need: f64,
        spacing: f64,
    ) -> PassFrame {
        let p = form(core, world, pi);
        let march = core.movement_style.uses_march_frame();
        let pitch = p.spacing * (1.0 + cfg::PASS_EXT);
        let files = p.files.max(1) as f64;
        // the road's axis (SMOOTH: the passer's line of march) and the passer's lateral offsets about its anchor
        let (fx, fy) = Self::road_axis(core, world, pi, march);
        let lx = -fy;
        let ly = fx;
        let bands = if march {
            // the passer's closed lattice's across-road structure (its files — or its ranks, when it crabs), clustered at its own pitch and opened by (1 + PASS_EXT) about the anchor: on open ground this is exactly the files formula, and it never moves with the passer's own pass_k
            let closed = crate::lattice::static_slots(
                core,
                p.files,
                p.lattice_ranks,
                p.spacing,
                p.depth,
                p.slot_count,
                p.anchor_x,
                p.anchor_y,
                p.facing,
            );
            let mut lats: Vec<f64> = closed
                .iter()
                .map(|s| (s.0 - p.anchor_x) * lx + (s.1 - p.anchor_y) * ly)
                .collect();
            lats.sort_by(f64::total_cmp);
            let mut bands: Vec<f64> = Vec::new();
            let (mut sum, mut cnt, mut first) = (0.0f64, 0usize, 0.0f64);
            for l in lats {
                if cnt > 0 && l - first > spacing * 0.3 {
                    bands.push(sum / cnt as f64 * (1.0 + cfg::PASS_EXT));
                    sum = 0.0;
                    cnt = 0;
                }
                if cnt == 0 {
                    first = l;
                }
                sum += l;
                cnt += 1;
            }
            if cnt > 0 {
                bands.push(sum / cnt as f64 * (1.0 + cfg::PASS_EXT));
            }
            bands
        } else {
            (0..p.files.max(1) as usize)
                .map(|j| (j as f64 - (files - 1.0) / 2.0) * pitch)
                .collect()
        };
        let mut fr = PassFrame {
            passer: pi,
            ox: p.anchor_x,
            oy: p.anchor_y,
            facing: if march {
                v8_trig::atan2(fy, fx)
            } else {
                p.facing
            },
            bands,
            pitch,
            off: Vec::new(),
            walk: 0.0,
        };
        fr.off = Self::lane_offsets(slots, &fr, need, spacing);
        fr.walk = fr
            .off
            .iter()
            .map(|o| (o.0 * o.0 + o.1 * o.1).sqrt())
            .fold(0.0f64, f64::max);
        fr
    }

    /// the lanes: how far every place must move, at full open, to be off
    /// the road's bands — in the passer's frame.  A stand dressed on the
    /// passer's axis moves file by file (the order-preserving assignment);
    /// an oblique stand moves man by man (the comb).
    fn lane_offsets(
        slots: &[(f64, f64)],
        frame: &PassFrame,
        need: f64,
        spacing: f64,
    ) -> Vec<(f64, f64)> {
        let n = slots.len();
        let fx = v8_trig::cos(frame.facing);
        let fy = v8_trig::sin(frame.facing);
        let lx = -fy;
        let ly = fx;
        let bands = &frame.bands;
        let free = |q: f64| bands.iter().all(|b| (q - b).abs() >= need);
        let mut lat = Vec::with_capacity(n);
        let mut aln = Vec::with_capacity(n);
        let mut in_way = vec![false; n];
        for (i, &(sx, sy)) in slots.iter().enumerate() {
            let rx = sx - frame.ox;
            let ry = sy - frame.oy;
            let l = rx * lx + ry * ly;
            lat.push(l);
            aln.push(rx * fx + ry * fy);
            in_way[i] = !free(l);
        }
        if !in_way.iter().any(|&w| w) {
            return vec![(0.0, 0.0); n];
        }
        // half the sliver on the road's centre line, when the passer has an odd number of files (that lane belongs to neither side)
        let slack = (frame.pitch * 0.5 - need).max(0.0);

        // ---- the files: places grouped across the course ----
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&a, &b| lat[a].total_cmp(&lat[b]));
        let mut files: Vec<Vec<usize>> = Vec::new();
        for &i in &order {
            match files.last_mut() {
                Some(last) if lat[i] - lat[last[0]] <= spacing * 0.3 => last.push(i),
                _ => files.push(vec![i]),
            }
        }
        let mut new_lat = lat.clone();
        let mut new_aln = aln.clone();
        // the one lane ON the centre line belongs to a stand that straddles the road — to the half with the more files.  A one-sided stand (a gate's post) keeps strictly to its own side: the other half of the road may be another stand's ground, with its own claim.
        let left = lat.iter().filter(|&&l| l < -slack).count();
        let right = lat.iter().filter(|&&l| l > slack).count();
        let solved = files.iter().all(|g| g.len() >= 2)
            && Self::lane_dp(
                &files,
                &lat,
                bands,
                need,
                spacing,
                Side {
                    slack,
                    centre_left: left >= right,
                    straddle: left > 0 && right > 0,
                },
                &mut new_lat,
            );
        if !solved {
            Self::lane_comb(
                &lat,
                &aln,
                &in_way,
                bands,
                need,
                spacing,
                Side {
                    slack,
                    centre_left: left >= right,
                    straddle: left > 0 && right > 0,
                },
                &mut new_lat,
                &mut new_aln,
            );
        }
        (0..n)
            .map(|i| {
                let dl = new_lat[i] - lat[i];
                let da = new_aln[i] - aln[i];
                (dl * lx + da * fx, dl * ly + da * fy)
            })
            .collect()
    }

    /// the order-preserving assignment, on a half-pixel grid: every file to
    /// the free place that costs it the least walking — the sliver between
    /// two bands, or open ground beyond the outer bands at the stand's own
    /// pitch.  Walking is charged linearly (least total walking: the men who
    /// need to move move, the rest stay) plus a quadratic term that keeps
    /// one file from being sent far to spare the others.  A file never
    /// crosses the road's centre line: each half of the stand opens its own
    /// way, so nobody walks through the road — or through the stand beyond.
    #[allow(clippy::too_many_arguments)]
    fn lane_dp(
        files: &[Vec<usize>],
        lat: &[f64],
        bands: &[f64],
        need: f64,
        spacing: f64,
        side: Side,
        new_lat: &mut [f64],
    ) -> bool {
        let m = files.len();
        if m == 0 {
            return false;
        }
        let sep = spacing * 0.95;
        let (lmin, lmax) = lat
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), l| (a.min(*l), b.max(*l)));
        let lo = lmin.min(bands[0] - need) - sep * (m as f64 + 2.0);
        let hi = lmax.max(bands[bands.len() - 1] + need) + sep * (m as f64 + 2.0);
        let np = ((hi - lo) / LANE_STEP) as usize + 1;
        let home: Vec<f64> = files
            .iter()
            .map(|g| g.iter().map(|&k| lat[k]).sum::<f64>() / g.len() as f64)
            .collect();
        // the first grid index far enough left of index j for the file before
        let skip = (sep / LANE_STEP).ceil() as usize;
        let mut best = vec![INF; np];
        let mut from: Vec<Vec<usize>> = vec![Vec::new(); m];
        for i in 0..m {
            let li = home[i];
            // the running minimum of the previous row, with its index
            let mut prefix: Vec<(f64, usize)> = Vec::with_capacity(np);
            let (mut run_c, mut run_j) = (INF, usize::MAX);
            for &c in &best {
                if c < run_c {
                    run_c = c;
                    run_j = prefix.len();
                }
                prefix.push((run_c, run_j));
            }
            let mut row = vec![INF; np];
            let mut fr = vec![usize::MAX; np];
            for j in 0..np {
                let q = lo + LANE_STEP * j as f64;
                // its own side of the road, and off every band
                if !side.ok(li, q) || !bands.iter().all(|b| (q - b).abs() >= need) {
                    continue;
                }
                let d = q - li;
                let cost = d.abs() + d * d / (4.0 * spacing);
                if i == 0 {
                    row[j] = cost;
                    continue;
                }
                if j < skip {
                    continue;
                }
                let (c, jj) = prefix[j - skip];
                if jj == usize::MAX {
                    continue;
                }
                row[j] = c + cost;
                fr[j] = jj;
            }
            best = row;
            if i > 0 {
                from[i] = fr;
            }
        }
        let Some(mut j) = (0..np).min_by(|&a, &b| best[a].total_cmp(&best[b])) else {
            return false;
        };
        if best[j] >= INF {
            return false;
        }
        for i in (0..m).rev() {
            for &k in &files[i] {
                new_lat[k] = lo + LANE_STEP * j as f64;
            }
            if i > 0 {
                j = from[i][j];
            }
        }
        true
    }

    /// an oblique stand: man by man — each to the nearest free place on his
    /// own side of the road (the sliver between two bands, or the ground just
    /// clear of the outer file); the lane then makes room along the course,
    /// between the men who stay in it.
    #[allow(clippy::too_many_arguments)]
    fn lane_comb(
        lat: &[f64],
        aln: &[f64],
        in_way: &[bool],
        bands: &[f64],
        need: f64,
        spacing: f64,
        side: Side,
        new_lat: &mut [f64],
        new_aln: &mut [f64],
    ) {
        let n = lat.len();
        let sep = spacing * 0.95;
        let (b0, b1) = (bands[0], bands[bands.len() - 1]);
        let mut lanes: Vec<f64> = Vec::new();
        for w in bands.windows(2) {
            let c = (w[0] + w[1]) * 0.5;
            if bands.iter().all(|b| (c - b).abs() >= need) {
                lanes.push(c);
            }
        }
        lanes.push(b0 - need - 0.3);
        lanes.push(b1 + need + 0.3);
        let mut pick = vec![usize::MAX; n];
        for i in 0..n {
            if !in_way[i] {
                continue;
            }
            let (mut bi, mut bd) = (usize::MAX, f64::MAX);
            for (li, &q) in lanes.iter().enumerate() {
                if !side.ok(lat[i], q) {
                    continue;
                }
                let d = (lat[i] - q).abs();
                if d < bd {
                    bd = d;
                    bi = li;
                }
            }
            if bi == usize::MAX {
                continue; // no free place on this side: the contacts settle it
            }
            pick[i] = bi;
            new_lat[i] = lanes[bi];
        }
        // the lane's men along the course, stayers included: the whole sequence is forward-filled at full spacing, in along order.  The closed stand's own pitch can sit two lane-mates closer along the course than sep (an oblique compresses it), so the stayers take part — each shifts only when the man behind him needs the room, which is the whole point of the passage: room is made where the road goes, never more.
        let mut items: Vec<(usize, f64, bool, usize)> = Vec::with_capacity(n);
        for i in 0..n {
            if pick[i] != usize::MAX {
                items.push((pick[i], aln[i], false, i));
            } else if let Some(li) = lanes
                .iter()
                .enumerate()
                .find(|(_, q)| (lat[i] - *q).abs() < sep)
                .map(|(li, _)| li)
            {
                items.push((li, aln[i], true, i));
            }
        }
        items.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut s = 0;
        while s < items.len() {
            let mut e = s;
            while e < items.len() && items[e].0 == items[s].0 {
                e += 1;
            }
            // one forward pass over the lane's whole sequence
            let mut prev = f64::MIN;
            for &(_, a0, stays, si) in &items[s..e] {
                let mut a = a0;
                if a < prev + sep {
                    a = prev + sep;
                }
                if !stays || a > a0 {
                    new_aln[si] = a;
                    prev = a;
                } else {
                    prev = a0;
                }
            }
            s = e;
        }
    }
}

/// spread a run of places (sorted) to at least `spacing`, keeping the run
/// on its own ground: forward-fill pushes rightward only (a mover never
/// walks INTO the man before him), and the run starts no closer than
/// `spacing` to the stayer before it.  A run whose ground cannot hold it
/// at full spacing spills FORWARD past the right bound — the stayers' own
/// ground is not for sale, and two movers are never pressed together to
/// spare either.  Every output pair ends ≥ spacing apart.
#[allow(dead_code)] // kept: the comb's along-course fallback, unused this turn
fn relax_run(a: &mut [f64], spacing: f64, left: Option<f64>, right: Option<f64>) {
    let n = a.len();
    if n == 0 {
        return;
    }
    if let Some(l) = left {
        // the run starts no closer than spacing to the stayer before it
        a[0] = a[0].max(l + spacing);
    }
    // forward: no place closer than spacing to the one before it
    for i in 1..n {
        if a[i] < a[i - 1] + spacing {
            a[i] = a[i - 1] + spacing;
        }
    }
    let _ = right;
}

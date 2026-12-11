//! field.rs
//! Produces: the Field — ground tiles, the clearance map (px to the nearest
//! impassable tile, saturating at CLEAR_MAX), border distances and ground lookups — a byte-exact port of the prototype's typed arrays. Consumes: sim-data (TERRAIN, cfg).  See terrain.rs for the generators. PARITY: Float32Array storage is mirrored exactly (f64 compute → f32 store → f32 load).

#![allow(clippy::needless_range_loop)]

use sim_data::config::cfg;
use sim_data::tables;
use sim_data::tables::TERRAIN;

/// The field: ground, clearance and border distances — all f32, exactly like
/// the prototype's typed arrays.
#[derive(Clone)]
pub struct Field {
    pub cols: usize,
    pub rows: usize,
    pub w: f64,
    pub h: f64,
    pub tiles: Vec<u8>,
    pub clearance: Vec<f32>,
    pub border: Vec<f32>,
    /// the deployment zone depth (px) the generator kept free of water/rock
    pub band: f64,
}

impl Field {
    /// The tile type at a sim point (bounds-clamped).
    pub fn tile_at(&self, x: f64, y: f64) -> u8 {
        let c = ((x / cfg::TILE as f64) as i64).clamp(0, self.cols as i64 - 1) as usize;
        let r = ((y / cfg::TILE as f64) as i64).clamp(0, self.rows as i64 - 1) as usize;
        self.tiles[r * self.cols + c]
    }

    /// Whether the terrain at a sim point allows march.
    pub fn passable(&self, x: f64, y: f64) -> bool {
        TERRAIN[self.tile_at(x, y) as usize].passable
    }

    /// The movement multiplier the terrain applies at a sim point.
    pub fn terrain_speed_at(&self, x: f64, y: f64) -> f64 {
        TERRAIN[self.tile_at(x, y) as usize].speed
    }

    /// Hill-terrain test at a sim point.
    pub fn on_hill(&self, x: f64, y: f64) -> bool {
        self.tile_at(x, y) == 2
    }

    /// Forest-terrain test at a sim point.
    pub fn in_forest(&self, x: f64, y: f64) -> bool {
        self.tile_at(x, y) == 1
    }

    /// The clearance value at a sim point (the marched-through space).
    pub fn clearance_at(&self, x: f64, y: f64) -> f64 {
        let c = ((x / cfg::TILE as f64) as i64).clamp(0, self.cols as i64 - 1) as usize;
        let r = ((y / cfg::TILE as f64) as i64).clamp(0, self.rows as i64 - 1) as usize;
        self.clearance[r * self.cols + c] as f64
    }

    /// index of the tile a point is in, clamped to the map (03b cellAt)
    pub fn cell_at(&self, x: f64, y: f64) -> usize {
        let ts = cfg::TILE as f64;
        (((y / ts) as i64).clamp(0, self.rows as i64 - 1) as usize) * self.cols
            + (((x / ts) as i64).clamp(0, self.cols as i64 - 1) as usize)
    }

    /// 03b_battle.js nearestPassableTile — the tile itself when passable, else
    /// the nearest passable tile centre by expanding rings (up to 24).
    pub fn nearest_passable_tile(&self, i: usize) -> i64 {
        let cols = self.cols as i64;
        let rows = self.rows as i64;
        if tables::TERRAIN[self.tiles[i] as usize].passable {
            return i as i64;
        }
        let c0 = (i as i64) % cols;
        let r0 = (i as i64).div_euclid(cols);
        for rad in 1i64..=24 {
            for dc in -rad..=rad {
                for dr in -rad..=rad {
                    if dc.abs().max(dr.abs()) != rad {
                        continue;
                    }
                    let c = c0 + dc;
                    let r = r0 + dr;
                    if c >= 0
                        && c < cols
                        && r >= 0
                        && r < rows
                        && tables::TERRAIN[self.tiles[(r * cols + c) as usize] as usize].passable
                    {
                        return r * cols + c;
                    }
                }
            }
        }
        -1
    }

    /// nearest point to (x, y) with at least `need` px of clearance (spiral
    /// over tiles, ring by ring) — 03b_battle.js nearestClearPoint.
    pub fn nearest_clear_point(&self, x: f64, y: f64, need: f64) -> (f64, f64) {
        let ts = cfg::TILE as f64;
        let c0 = ((x / ts) as i64).clamp(0, self.cols as i64 - 1);
        let r0 = ((y / ts) as i64).clamp(0, self.rows as i64 - 1);
        if self.clearance_at(x, y) >= need {
            return (x, y);
        }
        for rad in 1i64..=12 {
            let mut bx: Option<(f64, f64)> = None;
            let mut bd = 1e12f64;
            for dc in -rad..=rad {
                for dr in -rad..=rad {
                    if dc.abs().max(dr.abs()) != rad {
                        continue;
                    }
                    let c = c0 + dc;
                    let r = r0 + dr;
                    if c < 0 || c >= self.cols as i64 || r < 0 || r >= self.rows as i64 {
                        continue;
                    }
                    if (self.clearance[(r as usize) * self.cols + c as usize] as f64) < need {
                        continue;
                    }
                    let px = (c as f64 + 0.5) * ts;
                    let py = (r as f64 + 0.5) * ts;
                    let dd = (x - px) * (x - px) + (y - py) * (y - py);
                    if dd < bd {
                        bd = dd;
                        bx = Some((px, py));
                    }
                }
            }
            if let Some(p) = bx {
                return p;
            }
        }
        (x, y)
    }

    /// nearest open tile centre to (x, y) — 03b_battle.js nearestOpenTile;
    /// `blocked` is the goal-wait's friendly-block predicate (03_sim 1062).
    pub fn nearest_open_tile(
        &self,
        x: f64,
        y: f64,
        fx: Option<f64>,
        fy: Option<f64>,
        blocked: Option<&dyn Fn(f64, f64) -> bool>,
    ) -> Option<(f64, f64)> {
        let ts = cfg::TILE as f64;
        let c0 = ((x / ts) as i64).clamp(0, self.cols as i64 - 1);
        let r0 = ((y / ts) as i64).clamp(0, self.rows as i64 - 1);
        for rad in 0i64..=20 {
            let mut best: Option<(f64, f64)> = None;
            let mut bd = f64::INFINITY;
            for dc in -rad..=rad {
                for dr in -rad..=rad {
                    if dc.abs().max(dr.abs()) != rad {
                        continue;
                    }
                    let c = c0 + dc;
                    let r = r0 + dr;
                    if c < 0 || c >= self.cols as i64 || r < 0 || r >= self.rows as i64 {
                        continue;
                    }
                    let idx = (r as usize) * self.cols + c as usize;
                    if !TERRAIN[self.tiles[idx] as usize].passable {
                        continue;
                    }
                    if (self.clearance[idx] as f64) < cfg::MEMBER_R * 0.8 {
                        continue;
                    }
                    let px = (c as f64 + 0.5) * ts;
                    let py = (r as f64 + 0.5) * ts;
                    if let Some(blocked) = blocked
                        && blocked(px, py)
                    {
                        continue;
                    }
                    let dd = match (fx, fy) {
                        (Some(fx), Some(fy)) => (fx - px) * (fx - px) + (fy - py) * (fy - py),
                        _ => (x - px) * (x - px) + (y - py) * (y - py),
                    };
                    if dd < bd {
                        bd = dd;
                        best = Some((px, py));
                    }
                }
            }
            if best.is_some() {
                return best;
            }
        }
        None
    }
}

/// How far each tile centre is from the field's border (a wall to a block).
pub fn borders(cols: usize, rows: usize, tile: f64) -> Vec<f32> {
    let w = cols as f64 * tile;
    let h = rows as f64 * tile;
    let mut out = vec![0f32; cols * rows];
    for r in 0..rows {
        for c in 0..cols {
            let px = (c as f64 + 0.5) * tile;
            let py = (r as f64 + 0.5) * tile;
            out[r * cols + c] = px.min(w - px).min(py).min(h - py) as f32;
        }
    }
    out
}

/// 03b_battle.js edgeDist — the distance from (x, y) to the nearest impassable
/// tile or field border, capped at `cap`.  The border is a wall; the clearance
/// shortcut answers for a whole tile when its centre has cap to spare beyond
/// the 24 px worst-case offset.  PARITY: plain arithmetic + sqrt; clearance is
/// f32 storage promoted exactly (01a).
pub fn edge_dist(field: &Field, x: f64, y: f64, cap: f64) -> f64 {
    let ts = cfg::TILE as f64;
    let cols = field.cols;
    let rows = field.rows;
    let c0 = (x / ts) as i32; // JS (x/ts)|0
    let r0 = (y / ts) as i32;
    // the border is a wall
    let mut best = cap.min(x).min(y).min(field.w - x).min(field.h - y);
    if best >= cap
        && c0 >= 0
        && (c0 as usize) < cols
        && r0 >= 0
        && (r0 as usize) < rows
        && field.clearance[r0 as usize * cols + c0 as usize] as f64 - ts / 2.0 - 24.0 >= cap
    {
        return cap;
    }
    let k = (cap / ts).ceil() as i32 + 1;
    for r in (r0 - k).max(0)..=(r0 + k).min(rows as i32 - 1) {
        for c in (c0 - k).max(0)..=(c0 + k).min(cols as i32 - 1) {
            let ri = r as usize;
            let ci = c as usize;
            if tables::TERRAIN[field.tiles[ri * cols + ci] as usize].passable {
                continue;
            }
            let dx = ((x - (ci as f64 + 0.5) * ts).abs() - ts / 2.0).max(0.0);
            let dy = ((y - (ri as f64 + 0.5) * ts).abs() - ts / 2.0).max(0.0);
            let d = (dx * dx + dy * dy).sqrt();
            if d < best {
                best = d;
            }
        }
    }
    best
}

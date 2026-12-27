//! terrain.rs
//! Produces: genTerrain and buildClearance (02_data.js ports, byte-exact — the canon scenarios; the D48 open-field branch postdates the parity window) —
//! the ground the battle stands on.  deployLayout lives in layout.rs. Consumes: rng.rs, sim-data. PARITY: buildClearance stores into Float32Arrays — every intermediate is f64-computed then f32-rounded exactly where the JS typed array stores it. Index-style loops are the port's own idiom (JS for-loops), hence the allow.

#![allow(clippy::needless_range_loop)]

use crate::rng::Mulberry32;
use sim_data::tables::TERRAIN;

const INF: f64 = 1e9;

/// genTerrain — 02_data.js, byte-exact (tile ops and rng draws land in the
/// same order; `| 0` coercions become truncating casts).
pub fn gen_terrain(rng: &mut Mulberry32, cols: u32, rows: u32, tile: f64, band: f64) -> Vec<u8> {
    let band = if band == 0.0 { 540.0 } else { band };
    let cols = cols as usize;
    let rows = rows as usize;
    let mut tiles = vec![0u8; cols * rows];

    fn set(tiles: &mut [u8], cols: usize, rows: usize, c: i64, r: i64, v: u8) {
        if c < 0 || c >= cols as i64 || r < 0 || r >= rows as i64 {
            return;
        }
        let i = (r as usize) * cols + c as usize;
        let cur = tiles[i];
        // water wins over everything; rock over woods and hills; woods and hills only over each other and open ground
        if v == 4 || (cur != 4 && (v == 3 || cur < 3)) {
            tiles[i] = v;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blob(
        tiles: &mut [u8],
        cols: usize,
        rows: usize,
        cx: i64,
        cy: i64,
        size: u32,
        ty: u8,
        rng: &mut Mulberry32,
    ) {
        // (cx |= 0, cy |= 0 in JS — the callers already pass truncated values)
        let (mut c, mut r) = (cx, cy);
        for _ in 0..size {
            set(tiles, cols, rows, c, r, ty);
            set(tiles, cols, rows, c + 1, r, ty);
            set(tiles, cols, rows, c - 1, r, ty);
            set(tiles, cols, rows, c, r + 1, ty);
            set(tiles, cols, rows, c, r - 1, ty);
            c += (rng.f64() * 3.0) as i32 as i64 - 1;
            r += (rng.f64() * 3.0) as i32 as i64 - 1;
            if rng.f64() < 0.25 {
                c = cx + (rng.f64() * 7.0) as i32 as i64 - 3;
                r = cy + (rng.f64() * 7.0) as i32 as i64 - 3;
            }
        }
    }

    let w = cols as f64 * tile;
    let safe = band - 20.0;
    let k = w / 2400.0;
    let area = (cols * rows) as f64 / (75.0 * 50.0);
    let many = |n: f64| (n * area.sqrt()).round().max(1.0) as u32;
    let size = |s: f64| (s * area.sqrt().sqrt()).round().max(8.0) as u32;
    let col = |px: f64, lo: i64, hi: i64| ((px / tile).round() as i64).clamp(lo, hi);
    let safe_c = |px: f64| {
        col(
            px,
            (safe / tile).ceil() as i64 + 2,
            ((w - safe) / tile).floor() as i64 - 2,
        )
    };
    let any_c = |px: f64| col(px, 2, cols as i64 - 3);

    // one lake + rocky spine in the middle (the canon fields), forests and hills scattered — the open fields (D48) skip the spine and thin the scatter
    let density = sim_data::tables::terrain_density(cols as u32, rows as u32);
    if density >= 1.0 {
        blob(
            &mut tiles,
            cols,
            rows,
            safe_c(1150.0 * k),
            8 + (rng.f64() * 10.0) as i32 as i64,
            size(90.0),
            4,
            rng,
        );
    }
    for _ in 0..many(5.0 * density) {
        blob(
            &mut tiles,
            cols,
            rows,
            safe_c((900.0 + rng.f64() * 600.0) * k),
            6 + (rng.f64() * (rows as f64 - 12.0)) as i32 as i64,
            size(30.0),
            3,
            rng,
        );
    }
    for _ in 0..many(9.0 * density) {
        blob(
            &mut tiles,
            cols,
            rows,
            any_c(rng.f64() * w),
            4 + (rng.f64() * (rows as f64 - 8.0)) as i32 as i64,
            size(55.0),
            1,
            rng,
        );
    }
    for _ in 0..many(7.0 * density) {
        blob(
            &mut tiles,
            cols,
            rows,
            any_c(rng.f64() * w),
            4 + (rng.f64() * (rows as f64 - 8.0)) as i32 as i64,
            size(40.0),
            2,
            rng,
        );
    }
    // the deployment bands stay clean — wipe any obstacle that leaked in
    let lim_l = (band / tile).ceil() as usize;
    let lim_r = cols.saturating_sub((band / tile).ceil() as usize);
    for r in 0..rows {
        for c in 0..lim_l.min(cols) {
            let t = tiles[r * cols + c];
            if t == 3 || t == 4 {
                set(&mut tiles, cols, rows, c as i64, r as i64, 0);
            }
        }
        for c in lim_r..cols {
            let t = tiles[r * cols + c];
            if t == 3 || t == 4 {
                set(&mut tiles, cols, rows, c as i64, r as i64, 0);
            }
        }
    }
    tiles
}

/// buildClearance — the two-pass Felzenszwalb 1D squared distance transform,
/// byte-exact down to the Float32Array stores (d, z, d2, out are all f32).
pub fn build_clearance(
    tiles: &[u8],
    cols: usize,
    rows: usize,
    tile: f64,
    clear_max: f64,
) -> Vec<f32> {
    let mut d = vec![0f32; cols * rows];
    for (i, t) in tiles.iter().enumerate() {
        d[i] = if TERRAIN[*t as usize].passable {
            INF as f32
        } else {
            0.0
        };
    }

    // 1D squared distance transform with lower-envelope parabolas; d2 is the reused scratch the JS closure wrote into (values past `n` are ignored)
    fn dt1d(f: &[f32], n: usize, d2: &mut [f32]) {
        let mut v = vec![0i32; n];
        let mut z = vec![0f32; n + 1];
        let mut k = 0usize;
        z[0] = -INF as f32;
        z[1] = INF as f32;
        for q in 1..n {
            let mut kk = k;
            let s;
            loop {
                let vk = v[kk] as usize;
                let num = (f[q] as f64 + (q * q) as f64) - (f[vk] as f64 + (vk * vk) as f64);
                let den = (2 * q - 2 * vk) as f64;
                let s_try = num / den;
                if (s_try as f32) <= z[kk] {
                    kk -= 1;
                } else {
                    s = s_try;
                    break;
                }
            }
            kk += 1;
            v[kk] = q as i32;
            z[kk] = s as f32;
            z[kk + 1] = INF as f32;
            k = kk;
        }
        k = 0;
        for q in 0..n {
            while (z[k + 1] as f64) < q as f64 {
                k += 1;
            }
            let vk = v[k] as usize;
            let diff = (q as i64 - vk as i64) as f64;
            d2[q] = (diff * diff + f[vk] as f64) as f32;
        }
    }

    let scratch_len = cols.max(rows);
    let mut d2 = vec![0f32; scratch_len];
    let mut tmp = vec![0f32; scratch_len];

    // rows
    for r in 0..rows {
        for c in 0..cols {
            tmp[c] = d[r * cols + c];
        }
        dt1d(&tmp, cols, &mut d2);
        for c in 0..cols {
            d[r * cols + c] = d2[c];
        }
    }
    // columns
    for c in 0..cols {
        for r in 0..rows {
            tmp[r] = d[r * cols + c];
        }
        dt1d(&tmp, rows, &mut d2);
        for r in 0..rows {
            d[r * cols + c] = d2[r];
        }
    }
    // squared tile distance -> pixel clearance, saturating
    let mut out = vec![0f32; cols * rows];
    for (i, di) in d.iter().enumerate() {
        out[i] = if (*di as f64) >= INF {
            clear_max as f32
        } else {
            ((*di as f64).sqrt() * tile).min(clear_max) as f32
        };
    }
    out
}

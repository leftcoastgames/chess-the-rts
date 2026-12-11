//! view_terrain.rs
//! Produces: the faithful 04_world.js view-side terrain port — the heightmap
//! (value noise + blurred hill/water/rock masks + the apron falloff), the terrain mesh arrays (two flat-shaded triangles per tile, per-tile colour, hash2 mottling, the apron ring) and the water surface quads.  The sim is 2D: this is presentation only (D11), so there is no fixture oracle — the bar is visual parity with the prototype's look. Consumes: field.rs (Field tiles), rng.rs (Mulberry32), sim-data (cfg). Mapping: sim (x, y) → world (x, height, z).  Heights are view-side f64 math ported 1:1 from the JS (no fixture oracle per the comment above).

use crate::rng::Mulberry32;
use sim_data::config::cfg;

const SEA: f64 = -14.0; // water surface height (px)
const LOW: f64 = -264.0; // the lowland the apron rolls down to
const APRON_TILES: i64 = 12; // apron width, in tiles
const APRON_COLOR: [f64; 3] = [0.13, 0.14, 0.10]; // the land outside the field: darker still
const TILE_COLOR: [[f64; 3]; 5] = [
    [0.16, 0.20, 0.12], // 0: plains — dark olive-green
    [0.10, 0.17, 0.10], // 1: forest floor — deep green
    [0.20, 0.17, 0.11], // 2: hill — dark umber
    [0.17, 0.17, 0.20], // 3: rock — dark slate
    [0.07, 0.12, 0.21], // 4: lake bed — deep blue
];

/// deterministic hash in [0, 1) — 04_world.js hash2 (Math.imul semantics)
fn hash2(x: i64, y: i64, seed: u32) -> f64 {
    let xi = x as i32;
    let yi = y as i32;
    let si = seed as i32;
    let mut h = xi
        .wrapping_mul(374761393)
        .wrapping_add(yi.wrapping_mul(668265263))
        .wrapping_add(si.wrapping_mul(1274126177));
    h = (h ^ (h as u32 >> 13) as i32).wrapping_mul(1103515245);
    h ^= ((h as u32) >> 16) as i32;
    (h as u32) as f64 / 4294967296.0
}

fn clampf(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

fn clampi(v: i64, lo: i64, hi: i64) -> i64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

/// smooth value noise: a few octaves of interpolated random lattices
/// (04_world.js makeNoise)
struct Noise {
    lats: Vec<Vec<f32>>,
    gxs: Vec<usize>,
    gys: Vec<usize>,
    oxs: Vec<f64>,
    oys: Vec<f64>,
    lens: Vec<f64>,
    amps: Vec<f64>,
}

impl Noise {
    fn new(octaves: &[(f64, f64)]) -> Self {
        let mut n = Noise {
            lats: Vec::new(),
            gxs: Vec::new(),
            gys: Vec::new(),
            oxs: Vec::new(),
            oys: Vec::new(),
            lens: Vec::new(),
            amps: Vec::new(),
        };
        for (l, a) in octaves {
            n.lens.push(*l);
            n.amps.push(*a);
            n.lats.push(Vec::new());
            n.gxs.push(0);
            n.gys.push(0);
            n.oxs.push(0.0);
            n.oys.push(0.0);
        }
        n
    }

    fn init(&mut self, w: f64, h: f64, rng: &mut Mulberry32) {
        for k in 0..self.lats.len() {
            let l = self.lens[k];
            let gx = ((w / l).ceil() as usize) + 3;
            let gy = ((h / l).ceil() as usize) + 3;
            let lat: Vec<f32> = (0..gx * gy)
                .map(|_| (rng.f64() * 2.0 - 1.0) as f32)
                .collect();
            let ox = rng.f64() * l;
            let oy = rng.f64() * l;
            self.lats[k] = lat;
            self.gxs[k] = gx;
            self.gys[k] = gy;
            self.oxs[k] = ox;
            self.oys[k] = oy;
        }
    }

    fn at(&self, x: f64, y: f64) -> f64 {
        let mut s = 0.0;
        for k in 0..self.lats.len() {
            let l = self.lens[k];
            let fx = (x + self.oxs[k]) / l;
            let fy = (y + self.oys[k]) / l;
            let ix = fx.floor() as i64;
            let iy = fy.floor() as i64;
            let mut tx = fx - ix as f64;
            let mut ty = fy - iy as f64;
            tx = tx * tx * (3.0 - 2.0 * tx);
            ty = ty * ty * (3.0 - 2.0 * ty);
            let gx = self.gxs[k] as i64;
            let gy = self.gys[k] as i64;
            let lat = &self.lats[k];
            let g = |i: i64, j: i64| -> f64 {
                lat[(clampi(j, 0, gy - 1) * gx + clampi(i, 0, gx - 1)) as usize] as f64
            };
            let a = g(ix, iy);
            let b = g(ix + 1, iy);
            let c = g(ix, iy + 1);
            let d = g(ix + 1, iy + 1);
            s += self.amps[k] * ((a + (b - a) * tx) * (1.0 - ty) + (c + (d - c) * tx) * ty);
        }
        s
    }
}

/// 3x3 box blur on a grid of nx columns (in place, edge clamped) — 04_world.js
fn blur3(grid: &mut [f32], nx: usize, ny: usize, passes: usize) {
    let mut tmp = vec![0f32; grid.len()];
    for _ in 0..passes {
        for j in 0..ny {
            for i in 0..nx {
                let mut s = 0.0;
                let mut n = 0u32;
                for dj in -1i64..=1 {
                    let jj = clampi(j as i64 + dj, 0, ny as i64 - 1);
                    for di in -1i64..=1 {
                        let ii = clampi(i as i64 + di, 0, nx as i64 - 1);
                        s += grid[jj as usize * nx + ii as usize];
                        n += 1;
                    }
                }
                tmp[j * nx + i] = s / n as f32;
            }
        }
        grid.copy_from_slice(&tmp);
    }
}

/// The view heightfield: one height per tile corner plus the apron easing.
// __HEIGHTFIELD__
/// 04_world.js buildHeightmap — one height per tile corner
pub struct HeightField {
    pub h: Vec<f32>,
    pub nx: usize,
    pub ny: usize,
    pub w: f64,
    pub hh: f64,
}

impl HeightField {
    /// height inside the field, split along the same diagonal (00-11) as the mesh
    fn field_at(&self, x: f64, y: f64) -> f64 {
        let t = cfg::TILE as f64;
        let x = clampf(x, 0.0, self.w - 0.001);
        let y = clampf(y, 0.0, self.hh - 0.001);
        let gx = x / t;
        let gy = y / t;
        let i = gx.floor() as i64;
        let j = gy.floor() as i64;
        let u = gx - i as f64;
        let v = gy - j as f64;
        let k = (j * self.nx as i64 + i) as usize;
        let nx = self.nx as i64;
        let h00 = self.h[k] as f64;
        let h10 = self.h[k + 1] as f64;
        let h01 = self.h[(k as i64 + nx) as usize] as f64;
        let h11 = self.h[(k as i64 + nx + 1) as usize] as f64;
        if u >= v {
            h00 + (h10 - h00) * u + (h11 - h10) * v
        } else {
            h00 + (h11 - h01) * u + (h01 - h00) * v
        }
    }

    /// outside the field the ground is the apron: the edge height easing down
    /// over APRON px to the lowland (04_world.js `at`)
    pub fn at(&self, x: f64, y: f64) -> f64 {
        if x >= 0.0 && y >= 0.0 && x < self.w && y < self.hh {
            return self.field_at(x, y);
        }
        let dx = if x < 0.0 {
            -x
        } else if x > self.w {
            x - self.w
        } else {
            0.0
        };
        let dy = if y < 0.0 {
            -y
        } else if y > self.hh {
            y - self.hh
        } else {
            0.0
        };
        let apron = APRON_TILES as f64 * cfg::TILE as f64;
        let t = clampf((dx * dx + dy * dy).sqrt() / apron, 0.0, 1.0);
        let s = t * t * (3.0 - 2.0 * t);
        self.field_at(x, y) * (1.0 - s) + LOW * s
    }
}

/// 04_world.js buildHeightmap — the heightfield for a battle's painted tiles
pub fn build_heightmap(tiles: &[u8], cols: usize, rows: usize, seed: u32) -> HeightField {
    let t = cfg::TILE as f64;
    let nx = cols + 1;
    let ny = rows + 1;
    let w = cols as f64 * t;
    let hh = rows as f64 * t;
    let mut rng = Mulberry32::new(seed ^ 0x9e3779b9);
    let mut noise = Noise::new(&[(1250.0, 30.0), (560.0, 13.0), (240.0, 5.0)]);
    noise.init(w, hh, &mut rng);

    let mut soft = vec![0f32; nx * ny]; // hills (+) and water (-): wide, gentle
    let mut hard = vec![0f32; nx * ny]; // rock: narrow, steep
    for r in 0..rows {
        for c in 0..cols {
            let tt = tiles[r * cols + c];
            let mut v = 0.0;
            if tt == 2 {
                v = 1.0;
            } else if tt == 4 {
                v = -0.55;
            }
            if v != 0.0 {
                for (dc, dr) in [(0usize, 0usize), (1, 0), (0, 1), (1, 1)] {
                    soft[(r + dr) * nx + c + dc] += (v * 0.25) as f32;
                }
            }
            if tt == 3 {
                for (dc, dr) in [(0usize, 0usize), (1, 0), (0, 1), (1, 1)] {
                    hard[(r + dr) * nx + c + dc] += 0.25f32;
                }
            }
        }
    }
    blur3(&mut soft, nx, ny, 4);
    blur3(&mut hard, nx, ny, 2);

    let mut h = vec![0f32; nx * ny];
    for j in 0..ny {
        for i in 0..nx {
            let k = j * nx + i;
            h[k] = (noise.at(i as f64 * t, j as f64 * t)
                + soft[k] as f64 * 62.0
                + hard[k] as f64 * 118.0) as f32;
        }
    }
    HeightField { h, nx, ny, w, hh }
}

// __MESH__
/// One flat-shaded triangle with a per-tile colour — 04_world.js pushTri.
/// The world mapping: sim (x, y) → world (x, height, z).
/// Godot adaptations: the JS world was z-up (height on z) and flipped normals
/// on `nz < 0`; here height rides Godot's Y, so the flip is on the height
/// axis (`ny < 0`) — same intent (normals face the sky).  `al` carries the
/// JS vertex-alpha flag (0 = field tile: flat colour + checker; ≥ 0.5 =
/// apron: lit, no checker — the JS stored 2.0, we store 1.0 because Godot's
/// PackedColorArray is 8-bit and would clamp 2.0; the shader branches at
/// < 0.5 either way) — consumed by terrain.gdshader.
#[allow(clippy::too_many_arguments)]
fn push_tri(
    pos: &mut Vec<f32>,
    nrm: &mut Vec<f32>,
    col: &mut Vec<f32>,
    a: (f64, f64, f64),
    b: (f64, f64, f64),
    c: (f64, f64, f64),
    r: f64,
    g: f64,
    bl: f64,
    al: f64,
) {
    let ux = b.0 - a.0;
    let uy = b.1 - a.1;
    let uz = b.2 - a.2;
    let wx = c.0 - a.0;
    let wy = c.1 - a.1;
    let wz = c.2 - a.2;
    let mut nx = uy * wz - uz * wy;
    let mut ny = uz * wx - ux * wz;
    let mut nz = ux * wy - uy * wx;
    let l = (nx * nx + ny * ny + nz * nz).sqrt();
    let l = if l == 0.0 { 1.0 } else { l };
    nx /= l;
    ny /= l;
    nz /= l;
    // the JS flipped on nz (its height axis, z-up); ours is ny (Godot y-up)
    if ny < 0.0 {
        nx = -nx;
        ny = -ny;
        nz = -nz;
    }
    for p in [a, b, c] {
        pos.push(p.0 as f32);
        pos.push(p.1 as f32);
        pos.push(p.2 as f32);
        nrm.push(nx as f32);
        nrm.push(ny as f32);
        nrm.push(nz as f32);
        col.push(r as f32);
        col.push(g as f32);
        col.push(bl as f32);
        col.push(al as f32);
    }
}

/// The terrain mesh arrays — 04_world.js buildTerrainMesh: the field's tiles
/// (hash2-mottled per-tile colours) plus the apron ring rolling down to LOW.
/// World mapping: (x, height, z).
pub fn terrain_mesh(
    tiles: &[u8],
    cols: usize,
    rows: usize,
    seed: u32,
    hf: &HeightField,
) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let t = cfg::TILE as f64;
    let mut pos = Vec::new();
    let mut nrm = Vec::new();
    let mut col = Vec::new();
    let corner = |i: i64, j: i64| -> (f64, f64, f64) {
        (
            i as f64 * t,
            hf.at(i as f64 * t, j as f64 * t),
            j as f64 * t,
        )
    };
    let quad = |pos: &mut Vec<f32>,
                nrm: &mut Vec<f32>,
                col: &mut Vec<f32>,
                c: i64,
                r: i64,
                cr: f64,
                cg: f64,
                cb: f64,
                flag: f64| {
        let p00 = corner(c, r);
        let p10 = corner(c + 1, r);
        let p01 = corner(c, r + 1);
        let p11 = corner(c + 1, r + 1);
        push_tri(pos, nrm, col, p00, p10, p11, cr, cg, cb, flag);
        push_tri(pos, nrm, col, p00, p11, p01, cr, cg, cb, flag);
    };
    for r in 0..rows {
        for c in 0..cols {
            let tt = tiles[r * cols + c] as usize;
            let base = TILE_COLOR[tt.min(4)];
            // a little mottling, so the checker stays the stronger pattern
            let v = 0.965 + 0.07 * hash2(c as i64, r as i64, seed);
            quad(
                &mut pos,
                &mut nrm,
                &mut col,
                c as i64,
                r as i64,
                base[0] * v,
                base[1] * v,
                base[2] * v,
                0.0,
            );
        }
    }
    // apron: lit plain ground, gently mottled, no checker
    let a = APRON_TILES;
    for r in -a..rows as i64 + a {
        for c in -a..cols as i64 + a {
            if (0..cols as i64).contains(&c) && (0..rows as i64).contains(&r) {
                continue;
            }
            let v = 0.9 + 0.2 * hash2(c, r, seed);
            quad(
                &mut pos,
                &mut nrm,
                &mut col,
                c,
                r,
                APRON_COLOR[0] * v,
                APRON_COLOR[1] * v,
                APRON_COLOR[2] * v,
                1.0,
            );
        }
    }
    (pos, nrm, col)
}

/// The water surface — one flat quad per water tile at sea level (04_world.js
/// buildWaterMesh: a decal over the sunken bed).  (positions + colors)
pub fn water_mesh(tiles: &[u8], cols: usize, rows: usize) -> (Vec<f32>, Vec<f32>) {
    let t = cfg::TILE as f64;
    let mut pos = Vec::new();
    let mut col = Vec::new();
    let q: [(f64, f64); 6] = [
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
    ];
    for r in 0..rows {
        for c in 0..cols {
            if tiles[r * cols + c] != 4 {
                continue;
            }
            let x0 = c as f64 * t;
            let y0 = r as f64 * t;
            for (dx, dy) in q {
                pos.push((x0 + dx * t) as f32);
                pos.push(SEA as f32);
                pos.push((y0 + dy * t) as f32);
                col.push(0.16);
                col.push(0.26);
                col.push(0.42);
                col.push(1.0);
            }
        }
    }
    (pos, col)
}

/// the corner-height grid for the view's bilinear heightAt (member placement)
pub fn height_grid(tiles: &[u8], cols: usize, rows: usize, seed: u32) -> (Vec<f32>, usize, usize) {
    let hf = build_heightmap(tiles, cols, rows, seed);
    (hf.h.clone(), hf.nx, hf.ny)
}

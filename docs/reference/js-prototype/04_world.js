// 04_world.js — the field as a place: heightmap, roads, meshes, camera, picking
// (pure JS: no DOM, no WebGL — every function here runs under node for the tests)
(function () {
  const U = (globalThis.URTS = globalThis.URTS || {});
  const C = U.CONFIG;
  const { clamp, mulberry32 } = U.util;

  const DEG = Math.PI / 180;
  const SEA = -14;            // water surface height (px)
  const LOW = -264;           // the lowland the apron around the field rolls down to
  const APRON_TILES = 12;     // apron width, in tiles
  const STRIDE = 17;          // floats per billboard instance (see packInstance)

  // deterministic hash in [0, 1)
  function hash2(x, y, seed) {
    let h = Math.imul(x | 0, 374761393) + Math.imul(y | 0, 668265263) + Math.imul(seed | 0, 1274126177);
    h = Math.imul(h ^ (h >>> 13), 1103515245);
    h ^= h >>> 16;
    return (h >>> 0) / 4294967296;
  }

  // smooth value noise: a few octaves of interpolated random lattices
  function makeNoise(rng, octaves) {
    const oct = octaves.map(([L, A]) => ({ L, A, gx: 0, gy: 0, lat: null, ox: 0, oy: 0 }));
    return {
      init(W, H) {
        for (const o of oct) {
          o.gx = Math.ceil(W / o.L) + 3; o.gy = Math.ceil(H / o.L) + 3;
          o.lat = new Float32Array(o.gx * o.gy);
          for (let i = 0; i < o.lat.length; i++) o.lat[i] = rng() * 2 - 1;
          o.ox = rng() * o.L; o.oy = rng() * o.L;
        }
      },
      at(x, y) {
        let s = 0;
        for (const o of oct) {
          const fx = (x + o.ox) / o.L, fy = (y + o.oy) / o.L;
          const ix = Math.floor(fx), iy = Math.floor(fy);
          let tx = fx - ix, ty = fy - iy;
          tx = tx * tx * (3 - 2 * tx); ty = ty * ty * (3 - 2 * ty);
          const g = (i, j) => o.lat[clamp(j, 0, o.gy - 1) * o.gx + clamp(i, 0, o.gx - 1)];
          const a = g(ix, iy), b = g(ix + 1, iy), c = g(ix, iy + 1), d = g(ix + 1, iy + 1);
          s += o.A * ((a + (b - a) * tx) * (1 - ty) + (c + (d - c) * tx) * ty);
        }
        return s;
      },
    };
  }

  // 3x3 box blur on a grid of nx columns (in place, edge clamped)
  function blur3(grid, nx, ny, passes) {
    const tmp = new Float32Array(grid.length);
    for (let p = 0; p < passes; p++) {
      for (let j = 0; j < ny; j++) {
        for (let i = 0; i < nx; i++) {
          let s = 0, n = 0;
          for (let dj = -1; dj <= 1; dj++) {
            const jj = clamp(j + dj, 0, ny - 1);
            for (let di = -1; di <= 1; di++) {
              const ii = clamp(i + di, 0, nx - 1);
              s += grid[jj * nx + ii]; n++;
            }
          }
          tmp[j * nx + i] = s / n;
        }
      }
      grid.set(tmp);
    }
  }

  // ---------- heightmap ----------
  // One height per tile corner.  Rolling ground comes from the noise; hill tiles
  // rise into broad mounds, water sinks below the sea-level surface, rock climbs
  // into steep crags.  The tile masks are blurred so the slopes roll instead of
  // stepping, and the mesh is built from the same corners, so what you see is
  // exactly the ground the men stand on.
  function buildHeightmap(battle) {
    const cols = battle.cols, rows = battle.rows, T = C.TILE;
    const nx = cols + 1, ny = rows + 1;
    const W = cols * T, H = rows * T;
    const APRON = APRON_TILES * T;
    const rng = mulberry32((battle.scenario.seed ^ 0x9e3779b9) >>> 0);
    const noise = makeNoise(rng, [[1250, 30], [560, 13], [240, 5]]);
    noise.init(W, H);

    const soft = new Float32Array(nx * ny);     // hills (+) and water (-): wide, gentle
    const hard = new Float32Array(nx * ny);     // rock: narrow, steep
    for (let r = 0; r < rows; r++) {
      for (let c = 0; c < cols; c++) {
        const t = battle.tiles[r * cols + c];
        let v = 0;
        if (t === 2) v = 1; else if (t === 4) v = -0.55;
        if (v) for (const [dc, dr] of [[0, 0], [1, 0], [0, 1], [1, 1]]) soft[(r + dr) * nx + c + dc] += v * 0.25;
        if (t === 3) for (const [dc, dr] of [[0, 0], [1, 0], [0, 1], [1, 1]]) hard[(r + dr) * nx + c + dc] += 0.25;
      }
    }
    blur3(soft, nx, ny, 4);
    blur3(hard, nx, ny, 2);

    const h = new Float32Array(nx * ny);
    for (let j = 0; j < ny; j++) {
      for (let i = 0; i < nx; i++) {
        const k = j * nx + i, sv = soft[k], hv = hard[k];
        // a rock in the sea, or a hill under a crag, simply adds up
        h[k] = noise.at(i * T, j * T) + sv * 62 + hv * 118;
      }
    }

    // height at a point, split along the same diagonal (00-11) as the mesh
    function fieldAt(x, y) {
      x = clamp(x, 0, W - 0.001); y = clamp(y, 0, H - 0.001);
      const gx = x / T, gy = y / T;
      const i = Math.floor(gx), j = Math.floor(gy);
      const u = gx - i, v = gy - j;
      const k = j * nx + i;
      const h00 = h[k], h10 = h[k + 1], h01 = h[k + nx], h11 = h[k + nx + 1];
      return u >= v ? h00 + (h10 - h00) * u + (h11 - h10) * v : h00 + (h11 - h01) * u + (h01 - h00) * v;
    }
    // outside the field the ground is the apron: the edge height easing down over
    // APRON px to the lowland (LOW), so the field sits in a landscape instead of on a wall
    function at(x, y) {
      if (x >= 0 && y >= 0 && x < W && y < H) return fieldAt(x, y);
      const dx = x < 0 ? -x : x > W ? x - W : 0;
      const dy = y < 0 ? -y : y > H ? y - H : 0;
      const t = clamp(Math.hypot(dx, dy) / APRON, 0, 1);
      const s = t * t * (3 - 2 * t);
      return fieldAt(x, y) * (1 - s) + LOW * s;
    }

    let min = Infinity, max = -Infinity;
    for (let i = 0; i < h.length; i++) { if (h[i] < min) min = h[i]; if (h[i] > max) max = h[i]; }
    return { h, nx, ny, T, W, H, cols, rows, at, fieldAt, min, max, sea: SEA };
  }

  // ---------- terrain mesh ----------
  // Two triangles per tile, each with its own flat normal and a per-tile colour:
  // the ground reads as the polygons it is made of.  The field is ringed by an
  // apron of the same polygons (flag 2: lit, no checker) that rolls down to the
  // lowland, so the map ends in a landscape, not in a wall.
  const TILE_COLOR = {
    0: [0.47, 0.43, 0.29],     // plains — dry grass
    1: [0.34, 0.50, 0.27],     // forest floor
    2: [0.62, 0.51, 0.31],     // hill
    3: [0.55, 0.55, 0.53],     // rock
    4: [0.27, 0.39, 0.47],     // lake bed
  };
  const APRON_COLOR = [0.40, 0.39, 0.30];   // the land outside the field: duller grass

  function pushTri(bufs, a, b, c, r, g, bl, al) {
    const ux = b[0] - a[0], uy = b[1] - a[1], uz = b[2] - a[2];
    const wx = c[0] - a[0], wy = c[1] - a[1], wz = c[2] - a[2];
    let nx = uy * wz - uz * wy, ny = uz * wx - ux * wz, nz = ux * wy - uy * wx;
    const L = Math.hypot(nx, ny, nz) || 1; nx /= L; ny /= L; nz /= L;
    if (nz < 0) { nx = -nx; ny = -ny; nz = -nz; }
    const p = bufs.pos, n = bufs.nrm, col = bufs.col;
    let vp = bufs.vp, vn = bufs.vn, vc = bufs.vc;
    p[vp++] = a[0]; p[vp++] = a[1]; p[vp++] = a[2];
    p[vp++] = b[0]; p[vp++] = b[1]; p[vp++] = b[2];
    p[vp++] = c[0]; p[vp++] = c[1]; p[vp++] = c[2];
    for (let i = 0; i < 3; i++) { n[vn++] = nx; n[vn++] = ny; n[vn++] = nz; col[vc++] = r; col[vc++] = g; col[vc++] = bl; col[vc++] = al; }
    bufs.vp = vp; bufs.vn = vn; bufs.vc = vc;
  }

  function buildTerrainMesh(battle, hm) {
    const cols = battle.cols, rows = battle.rows, T = C.TILE, seed = battle.scenario.seed;
    // the apron shares the field's corners along the seam, so there is no wall and no gap
    const corner = (i, j) => [i * T, j * T, hm.at(i * T, j * T)];
    const A = APRON_TILES;
    const apronCells = (cols + 2 * A) * (rows + 2 * A) - cols * rows;
    const nTri = cols * rows * 2 + apronCells * 2;
    const bufs = {
      pos: new Float32Array(nTri * 9), nrm: new Float32Array(nTri * 9), col: new Float32Array(nTri * 12),
      vp: 0, vn: 0, vc: 0,
    };
    const quad = (c, r, cr, cg, cb, flag) => {
      const p00 = corner(c, r), p10 = corner(c + 1, r), p01 = corner(c, r + 1), p11 = corner(c + 1, r + 1);
      pushTri(bufs, p00, p10, p11, cr, cg, cb, flag);
      pushTri(bufs, p00, p11, p01, cr, cg, cb, flag);
    };
    for (let r = 0; r < rows; r++) {
      for (let c = 0; c < cols; c++) {
        const t = battle.tiles[r * cols + c], base = TILE_COLOR[t];
        const v = 0.965 + 0.07 * hash2(c, r, seed);   // a little mottling, so the checker stays the stronger pattern
        quad(c, r, base[0] * v, base[1] * v, base[2] * v, 0);
      }
    }
    // apron: lit plain ground, gently mottled, no checker
    for (let r = -A; r < rows + A; r++) {
      for (let c = -A; c < cols + A; c++) {
        if (c >= 0 && r >= 0 && c < cols && r < rows) continue;
        const v = 0.9 + 0.2 * hash2(c, r, seed);
        quad(c, r, APRON_COLOR[0] * v, APRON_COLOR[1] * v, APRON_COLOR[2] * v, 2);
      }
    }
    return { pos: bufs.pos, nrm: bufs.nrm, col: bufs.col, count: nTri * 3 };
  }

  // water: one flat quad per water tile at sea level (a decal over the sunken bed)
  function buildWaterMesh(battle, hm) {
    const cols = battle.cols, rows = battle.rows, T = C.TILE;
    let n = 0;
    for (let i = 0; i < battle.tiles.length; i++) if (battle.tiles[i] === 4) n++;
    const out = new Float32Array(n * 6 * 7);   // x,y,z,r,g,b,a per vertex
    let k = 0;
    for (let r = 0; r < rows; r++) {
      for (let c = 0; c < cols; c++) {
        if (battle.tiles[r * cols + c] !== 4) continue;
        const x0 = c * T, y0 = r * T, x1 = x0 + T, y1 = y0 + T;
        const q = [[x0, y0], [x1, y0], [x1, y1], [x0, y0], [x1, y1], [x0, y1]];
        for (const [x, y] of q) {
          out[k++] = x; out[k++] = y; out[k++] = SEA; out[k++] = 0.30; out[k++] = 0.50; out[k++] = 0.68; out[k++] = 1;
        }
      }
    }
    return { data: out, count: n * 6 };
  }

  // ---------- roads ----------
  // A road walks from one edge of the field to the other through the open ground
  // (A* over the tiles, costing forest and hill more), with a branch to a side
  // edge.  It is drawn as a strip decal that follows the heightmap.
  // A* over the tiles, 8 ways (a diagonal step may not cut an obstacle corner)
  function astar(battle, c0, r0, c1, r1) {
    const cols = battle.cols, rows = battle.rows;
    const idx = (c, r) => r * cols + c;
    const pass = (c, r) => c >= 0 && r >= 0 && c < cols && r < rows && U.TERRAIN[battle.tiles[idx(c, r)]].pass;
    const cost = (c, r) => {
      const t = battle.tiles[idx(c, r)];
      return t === 1 ? 1.7 : t === 2 ? 1.4 : 1;
    };
    const g = new Float64Array(cols * rows).fill(Infinity);
    const from = new Int32Array(cols * rows).fill(-1);
    const closed = new Uint8Array(cols * rows);
    const open = [[0, c0, r0]];
    g[idx(c0, r0)] = 0;
    const h = (c, r) => Math.hypot(c - c1, r - r1);
    while (open.length) {
      // binary heap would be tidy; a sorted scan is plenty for 14k tiles
      let bi = 0;
      for (let i = 1; i < open.length; i++) if (open[i][0] < open[bi][0]) bi = i;
      const [f, c, r] = open.splice(bi, 1)[0];
      if (c === c1 && r === r1) break;
      if (closed[idx(c, r)]) continue;
      closed[idx(c, r)] = 1;
      for (const [dc, dr] of [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]]) {
        const nc = c + dc, nr = r + dr;
        if (!pass(nc, nr)) continue;
        if (dc && dr && !(pass(c + dc, r) && pass(c, r + dr))) continue;
        const ng = g[idx(c, r)] + cost(nc, nr) * (dc && dr ? 1.4142 : 1);
        if (ng < g[idx(nc, nr)]) {
          g[idx(nc, nr)] = ng; from[idx(nc, nr)] = idx(c, r);
          open.push([ng + h(nc, nr), nc, nr]);
        }
      }
    }
    if (from[idx(c1, r1)] < 0 && !(c0 === c1 && r0 === r1)) return null;
    const path = [];
    let cur = idx(c1, r1);
    while (cur >= 0) { path.push([cur % cols, (cur / cols) | 0]); cur = from[cur]; }
    path.reverse();
    return path;
  }

  // nearest passable tile centre to a point that landed on an obstacle
  function snapPassable(battle, x, y) {
    const T = C.TILE;
    if (battle.passable(x, y)) return [x, y];
    const c0 = Math.floor(x / T), r0 = Math.floor(y / T);
    for (let rad = 1; rad <= 3; rad++) {
      let best = null, bd = Infinity;
      for (let dc = -rad; dc <= rad; dc++) {
        for (let dr = -rad; dr <= rad; dr++) {
          if (Math.max(Math.abs(dc), Math.abs(dr)) !== rad) continue;
          const c = c0 + dc, r = r0 + dr;
          if (c < 0 || r < 0 || c >= battle.cols || r >= battle.rows) continue;
          if (!battle.passable((c + 0.5) * T, (r + 0.5) * T)) continue;
          const d = dc * dc + dr * dr;
          if (d < bd) { bd = d; best = [(c + 0.5) * T, (r + 0.5) * T]; }
        }
      }
      if (best) return best;
    }
    return [x, y];
  }

  function chaikin(pts, iters) {
    for (let k = 0; k < iters; k++) {
      const out = [pts[0]];
      for (let i = 0; i < pts.length - 1; i++) {
        const a = pts[i], b = pts[i + 1];
        out.push([a[0] * 0.75 + b[0] * 0.25, a[1] * 0.75 + b[1] * 0.25]);
        out.push([a[0] * 0.25 + b[0] * 0.75, a[1] * 0.25 + b[1] * 0.75]);
      }
      out.push(pts[pts.length - 1]);
      pts = out;
    }
    return pts;
  }

  function genRoads(battle) {
    const cols = battle.cols, rows = battle.rows, T = C.TILE, W = cols * T, H = rows * T;
    const rng = mulberry32((battle.scenario.seed ^ 0x51ed270b) >>> 0);
    const rm = () => Math.round(rows * (0.35 + rng() * 0.3));
    const cm = Math.round(cols * (0.3 + rng() * 0.4));
    const roads = [];
    const toLine = (tiles) => {
      let pts = tiles.map(([c, r]) => [(c + 0.5) * T, (r + 0.5) * T]);
      pts = chaikin(pts, 2);
      // resample every 20 px; a point the smoothing pushed onto an obstacle goes
      // back to the nearest open tile
      const out = [];
      for (let i = 0; i < pts.length - 1; i++) {
        const [ax, ay] = pts[i], [bx, by] = pts[i + 1];
        const L = Math.hypot(bx - ax, by - ay);
        const steps = Math.max(1, Math.ceil(L / 20));
        for (let s = 0; s < steps; s++) {
          const t = s / steps;
          out.push(snapPassable(battle, ax + (bx - ax) * t, ay + (by - ay) * t));
        }
      }
      const last = pts[pts.length - 1];
      out.push(snapPassable(battle, last[0], last[1]));
      return out;
    };
    // a tile centre, moved to open ground if the spot happens to be an obstacle
    const open = (c, r) => {
      const p = snapPassable(battle, (c + 0.5) * T, (r + 0.5) * T);
      return [Math.floor(p[0] / T), Math.floor(p[1] / T)];
    };
    // main road: west edge to east edge
    let p = astar(battle, ...open(0, rm()), ...open(cols - 1, rm()));
    if (p) roads.push(toLine(p));
    // branch: from the middle of the field to the south (or north) edge
    const r0 = rm();
    p = astar(battle, ...open(cm, r0), ...open(Math.round(cols * (0.5 + rng() * 0.3)), rng() < 0.5 ? 0 : rows - 1));
    if (p) roads.push(toLine(p));
    return roads;
  }

  // strip decal along a polyline, hugging the heightmap
  function buildRoadMesh(roads, hm, halfW) {
    let n = 0;
    for (const r of roads) n += (r.length - 1) * 6;
    const out = new Float32Array(n * 7);
    let k = 0;
    const vert = (x, y, shade, a) => {
      out[k++] = x; out[k++] = y; out[k++] = hm.at(x, y) + 1.4; out[k++] = 0.62 * shade; out[k++] = 0.53 * shade; out[k++] = 0.37 * shade; out[k++] = a;
    };
    for (const r of roads) {
      for (let i = 0; i < r.length - 1; i++) {
        const [ax, ay] = r[i], [bx, by] = r[i + 1];
        const L = Math.hypot(bx - ax, by - ay) || 1;
        const nxv = -(by - ay) / L * halfW, nyv = (bx - ax) / L * halfW;
        const a = [ax + nxv, ay + nyv], b = [ax - nxv, ay - nyv], c = [bx - nxv, by - nyv], d = [bx + nxv, by + nyv];
        // darker rim, lighter centre: three lanes
        const m = (p, q, t) => [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
        const a2 = m(a, b, 0.22), b2 = m(a, b, 0.78), d2 = m(d, c, 0.22), c2 = m(d, c, 0.78);
        vert(a[0], a[1], 0.75, 0.85); vert(a2[0], a2[1], 1.1, 0.9); vert(d2[0], d2[1], 1.1, 0.9);
        vert(a[0], a[1], 0.75, 0.85); vert(d2[0], d2[1], 1.1, 0.9); vert(d[0], d[1], 0.75, 0.85);
        vert(a2[0], a2[1], 1.1, 0.9); vert(b2[0], b2[1], 1.0, 0.9); vert(c2[0], c2[1], 1.0, 0.9);
        vert(a2[0], a2[1], 1.1, 0.9); vert(c2[0], c2[1], 1.0, 0.9); vert(d2[0], d2[1], 1.1, 0.9);
        vert(b2[0], b2[1], 1.0, 0.9); vert(b[0], b[1], 0.75, 0.85); vert(c[0], c[1], 0.75, 0.85);
        vert(b2[0], b2[1], 1.0, 0.9); vert(c[0], c[1], 0.75, 0.85); vert(c2[0], c2[1], 1.0, 0.9);
      }
    }
    return { data: out, count: k / 7 };
  }

  // deployment zone tint: every tile left of x1, lifted a hair above the ground
  function buildZoneMesh(x1, hm) {
    const cols = Math.min(hm.cols, Math.ceil(x1 / hm.T)), rows = hm.rows, T = hm.T, nx = hm.nx, h = hm.h;
    const out = new Float32Array(cols * rows * 6 * 7);
    let k = 0;
    const v = (x, y, z) => { out[k++] = x; out[k++] = y; out[k++] = z + 0.7; out[k++] = 0.95; out[k++] = 0.30; out[k++] = 0.22; out[k++] = 0.16; };
    for (let r = 0; r < rows; r++) {
      for (let c = 0; c < cols; c++) {
        const i = r * nx + c;
        const p00 = [c * T, r * T, h[i]], p10 = [(c + 1) * T, r * T, h[i + 1]], p01 = [c * T, (r + 1) * T, h[i + nx]], p11 = [(c + 1) * T, (r + 1) * T, h[i + nx + 1]];
        v(...p00); v(...p10); v(...p11); v(...p00); v(...p11); v(...p01);
      }
    }
    return { data: out, count: k / 7 };
  }

  // ---------- scatter: trees on forest tiles, crags on rock tiles ----------
  // Records (not yet instances): {x, y, z, frame, w, h, r, g, b, a}.  The renderer
  // packs them with the atlas frames.  Both armies muster on cleared ground: no tree
  // stands inside either deployment band, where it would hide the blocks from the
  // low opening camera (the forest floor keeps its colour and its cover).
  function buildScatter(battle, hm) {
    const cols = battle.cols, rows = battle.rows, T = C.TILE, seed = battle.scenario.seed;
    const muster = deployZone(battle).x1, W = cols * T;
    const out = [];
    for (let r = 0; r < rows; r++) {
      for (let c = 0; c < cols; c++) {
        const t = battle.tiles[r * cols + c];
        if (t !== 1 && t !== 3) continue;
        const cx = (c + 0.5) * T;
        if (t === 1 && (cx < muster || cx > W - muster)) continue;
        const n = t === 1 ? 1 + (hash2(c, r, seed + 11) * 3 | 0) : 1 + (hash2(c, r, seed + 12) * 2 | 0);
        for (let i = 0; i < n; i++) {
          const hx = hash2(c * 7 + i, r, seed + 3), hy = hash2(c, r * 7 + i, seed + 4), hv = hash2(c + i, r, seed + 5);
          const x = (c + 0.15 + hx * 0.7) * T, y = (r + 0.15 + hy * 0.7) * T;
          if (t === 1) {
            const spade = hv < 0.3;
            out.push({
              x, y, z: hm.at(x, y), frame: spade ? "tree2" : "tree",
              w: 26 + hv * 20, h: 30 + hv * 24,
              r: 0.22 + hv * 0.12, g: 0.46 + hx * 0.2, b: 0.22, a: 1,
            });
          } else {
            out.push({
              x, y, z: hm.at(x, y), frame: "rock",
              w: 22 + hv * 16, h: 18 + hv * 16,
              r: 0.5 + hx * 0.12, g: 0.5 + hx * 0.12, b: 0.48 + hx * 0.1, a: 1,
            });
          }
        }
      }
    }
    return out;
  }

  // pack records into a Float32Array of STRIDE-wide instances (uv rects from `frames`):
  // pos xyz | rect u0 v0 du dv | colour rgba | size w h | rot, mode | bias, shift
  //   mode 0: upright billboard, bottom edge on the anchor (shifted so the glyph's
  //           ink bottom sits on it: bias below, shift sideways, as fractions of size)
  //   mode 1: flat on the ground, centre on the anchor, aligned with the map axes
  //   mode 2: upright billboard, centred, turned by `rot` on the screen (arrows)
  //   mode 3: upright billboard, centred, unturned, drawn just in front (cracks)
  function packInstance(out, o, rec, frames, mode, rot, bias, shift) {
    const f = frames[rec.frame];
    out[o] = rec.x; out[o + 1] = rec.y; out[o + 2] = rec.z;
    out[o + 3] = f.u0; out[o + 4] = f.v0; out[o + 5] = f.du; out[o + 6] = f.dv;
    out[o + 7] = rec.r; out[o + 8] = rec.g; out[o + 9] = rec.b; out[o + 10] = rec.a;
    out[o + 11] = rec.w; out[o + 12] = rec.h;
    out[o + 13] = rot || 0; out[o + 14] = mode; out[o + 15] = bias || 0; out[o + 16] = shift || 0;
    return o + STRIDE;
  }

  // ---------- oriented boxes (deployment overlap) ----------
  function rectCorners(x, y, facing, hw, hd) {
    const fx = Math.cos(facing), fy = Math.sin(facing), rx = -fy, ry = fx;
    return [
      [x + rx * hw - fx * hd, y + ry * hw - fy * hd],
      [x + rx * hw + fx * hd, y + ry * hw + fy * hd],
      [x - rx * hw + fx * hd, y - ry * hw + fy * hd],
      [x - rx * hw - fx * hd, y - ry * hw - fy * hd],
    ];
  }

  function formationRect(f) {
    return { x: f.anchor.x, y: f.anchor.y, facing: f.facing, hw: f.files * f.spacing / 2, hd: f.latticeRanks * f.depth / 2 };
  }

  // separating-axis test for two oriented rectangles
  function rectsOverlap(a, b) {
    const ca = rectCorners(a.x, a.y, a.facing, a.hw, a.hd), cb = rectCorners(b.x, b.y, b.facing, b.hw, b.hd);
    const axes = [
      [Math.cos(a.facing), Math.sin(a.facing)], [-Math.sin(a.facing), Math.cos(a.facing)],
      [Math.cos(b.facing), Math.sin(b.facing)], [-Math.sin(b.facing), Math.cos(b.facing)],
    ];
    for (const [ax, ay] of axes) {
      let a0 = Infinity, a1 = -Infinity, b0 = Infinity, b1 = -Infinity;
      for (const p of ca) { const d = p[0] * ax + p[1] * ay; if (d < a0) a0 = d; if (d > a1) a1 = d; }
      for (const p of cb) { const d = p[0] * ax + p[1] * ay; if (d < b0) b0 = d; if (d > b1) b1 = d; }
      if (a1 <= b0 || b1 <= a0) return false;
    }
    return true;
  }

  // the player's deployment zone: exactly the band the terrain generator kept
  // free of rock and water (whole tiles, so it always covers the initial blocks)
  function deployZone(battle) {
    const x1 = Math.min(battle.W / 2, Math.ceil(battle.layout.band / C.TILE) * C.TILE);
    return { x0: 0, y0: 0, x1, y1: battle.H };
  }

  // Where a block may be deployed.  Clamps the anchor so the whole lattice stays
  // inside the zone, then checks the ground under every slot and the other
  // blocks of the army.  Returns the pose and why it was refused, if it was.
  function deployPose(battle, f, x, y, facing, files) {
    const zone = deployZone(battle);
    const n = f.members.length;
    files = clamp(Math.round(files), 1, Math.max(1, n));
    const sp = f.spacing, dep = sp * 1.5;
    const ranks = Math.ceil(n / files);
    const hw = files * sp / 2, hd = ranks * dep / 2;
    const c = Math.abs(Math.cos(facing)), s = Math.abs(Math.sin(facing));
    const ex = c * hd + s * hw, ey = s * hd + c * hw;      // half extents along the map axes
    const px = clamp(x, zone.x0 + ex + 4, Math.max(zone.x0 + ex + 4, zone.x1 - ex - 4));
    const py = clamp(y, zone.y0 + ey + 4, Math.max(zone.y0 + ey + 4, zone.y1 - ey - 4));
    const pose = { x: px, y: py, facing, files, ranks, ok: true, reason: "" };
    if (px + ex > zone.x1 - 2) { pose.ok = false; pose.reason = "the block is too deep for the deployment zone"; return pose; }
    // ground under every slot
    const fx = Math.cos(facing), fy = Math.sin(facing), rx = -fy, ry = fx;
    for (let i = 0; i < n; i++) {
      const along = ((i % files) - (files - 1) / 2) * sp, back = (((i / files) | 0) - (ranks - 1) / 2) * dep;
      if (!battle.passable(px + rx * along - fx * back, py + ry * along - fy * back)) {
        pose.ok = false; pose.reason = "no ground for the ranks there"; return pose;
      }
    }
    // other blocks of the same army
    const mine = { x: px, y: py, facing, hw: hw + 4, hd: hd + 4 };
    for (const o of battle.formations) {
      if (o === f || o.removed || o.army !== f.army || !o.members.length) continue;
      if (rectsOverlap(mine, formationRect(o))) { pose.ok = false; pose.reason = "another block stands there"; return pose; }
    }
    return pose;
  }

  // ---------- camera ----------
  // Orbit camera: a target on the ground, a yaw, a pitch below the horizon and
  // a distance.  Right-handed, z up; yaw 0 looks along +x (the player's army
  // stands at the west edge, the enemy east).
  class Camera {
    constructor() {
      this.tx = 0; this.ty = 0;
      this.yaw = 0; this.pitch = 0.62; this.dist = 1200;
      this.fov = 42 * DEG;
      this.near = 6; this.far = 18000;
      this.width = 800; this.height = 450;
      this.bounds = { x0: 0, y0: 0, x1: 2400, y1: 1600 };
      this.minDist = 60; this.maxDist = 9000;
      this.minPitch = 0.22; this.maxPitch = 1.5;
      this.heightAt = null;
      this.update();
    }

    setViewport(w, h) { this.width = Math.max(1, w); this.height = Math.max(1, h); this.update(); }

    groundZ(x, y) { return this.heightAt ? this.heightAt(x, y) : 0; }

    clampTarget() {
      const b = this.bounds;
      this.tx = clamp(this.tx, b.x0, b.x1);
      this.ty = clamp(this.ty, b.y0, b.y1);
    }

    // move the target in camera-relative ground directions (dx right, dy forward)
    pan(dx, dy, amount) {
      const cy = Math.cos(this.yaw), sy = Math.sin(this.yaw);
      this.tx += (cy * dy + sy * dx) * amount;
      this.ty += (sy * dy - cy * dx) * amount;
      this.clampTarget();
      this.update();
    }

    zoom(k, focus) {
      const nd = clamp(this.dist * k, this.minDist, this.maxDist);
      const real = nd / this.dist;
      if (focus && isFinite(focus.x)) {
        // keep the ground under the pointer under the pointer, roughly
        this.tx += (focus.x - this.tx) * (1 - real);
        this.ty += (focus.y - this.ty) * (1 - real);
        this.clampTarget();
      }
      this.dist = nd;
      this.update();
    }

    rotate(d) { this.yaw += d; this.update(); }
    tilt(d) { this.pitch = clamp(this.pitch + d, this.minPitch, this.maxPitch); this.update(); }

    update() {
      const cp = Math.cos(this.pitch), sp = Math.sin(this.pitch);
      const cy = Math.cos(this.yaw), sy = Math.sin(this.yaw);
      this.right = [sy, -cy, 0];
      const tz = this.groundZ(this.tx, this.ty);
      this.target = [this.tx, this.ty, tz];
      let ex = this.tx - cy * cp * this.dist, ey = this.ty - sy * cp * this.dist, ez = tz + sp * this.dist;
      // never let the eye sink under the ground it hovers over (the heightmap clamps
      // to the field's edge, so this holds outside the field as well)
      if (this.heightAt) {
        const floor = this.heightAt(ex, ey) + 12;
        if (ez < floor) ez = floor;
      }
      this.eye = [ex, ey, ez];
      // forward and up follow the eye as it was actually placed
      const fl = Math.hypot(this.tx - ex, this.ty - ey, tz - ez);
      this.fwd = [(this.tx - ex) / fl, (this.ty - ey) / fl, (tz - ez) / fl];
      const f = this.fwd, r = this.right;
      // up = right x forward (camera looks along -z in its own frame)
      this.up = [r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0]];
      this.view = lookAt(this.eye, this.target, [0, 0, 1]);
      this.proj = perspective(this.fov, this.width / this.height, this.near, this.far);
      this.vp = multiply(this.proj, this.view);
      this.f = 1 / Math.tan(this.fov / 2);
      this.tanHalfY = Math.tan(this.fov / 2);
      this.tanHalfX = this.tanHalfY * this.width / this.height;
    }

    // view-space depth (distance along the forward axis) of a world point
    depthOf(x, y, z) {
      const e = this.eye, f = this.fwd;
      return (x - e[0]) * f[0] + (y - e[1]) * f[1] + (z - e[2]) * f[2];
    }

    // screen pixels per world pixel for an upright thing at this depth
    ppuAtDepth(depth) { return depth > 0 ? (this.height / 2) * this.f / depth : 0; }
    ppuAt(x, y, z) { return this.ppuAtDepth(this.depthOf(x, y, z)); }

    // world -> screen.  ok is false when the point is behind the camera.
    project(x, y, z) {
      const m = this.vp;
      const w = m[3] * x + m[7] * y + m[11] * z + m[15];
      if (w <= 0.0001) return { x: 0, y: 0, depth: 0, w, ok: false };
      const cx = (m[0] * x + m[4] * y + m[8] * z + m[12]) / w;
      const cyy = (m[1] * x + m[5] * y + m[9] * z + m[13]) / w;
      return { x: (cx * 0.5 + 0.5) * this.width, y: (0.5 - cyy * 0.5) * this.height, depth: w, w, ok: true };
    }

    // screen pixel -> world ray
    ray(sx, sy) {
      const nx = (2 * sx / this.width - 1) * this.tanHalfX;
      const ny = (1 - 2 * sy / this.height) * this.tanHalfY;
      const r = this.right, u = this.up, f = this.fwd;
      const dx = r[0] * nx + u[0] * ny + f[0];
      const dy = r[1] * nx + u[1] * ny + f[1];
      const dz = r[2] * nx + u[2] * ny + f[2];
      const L = Math.hypot(dx, dy, dz);
      return { dx: dx / L, dy: dy / L, dz: dz / L };
    }

    // screen pixel -> point on the ground (walks the ray down onto the heightmap)
    pickGround(sx, sy, heightAt) {
      heightAt = heightAt || this.heightAt;
      if (!heightAt) return null;
      const r = this.ray(sx, sy);
      if (r.dz >= -0.02) return null;
      const e = this.eye;
      const cap = this.dist * 0.4;
      // start right at the eye (always above the ground): a start further along the
      // ray could already be inside a hill
      let t = this.near;
      let prevT = t, prevD = Infinity, crawl = 0;
      const clearance = (tt) => e[2] + r.dz * tt - heightAt(e[0] + r.dx * tt, e[1] + r.dy * tt);
      for (let i = 0; i < 600 && t < this.far; i++) {
        const x = e[0] + r.dx * t, y = e[1] + r.dy * t;
        const d = e[2] + r.dz * t - heightAt(x, y);
        // clearance lost per px of ray since the previous sample (negative: pulling away)
        const rate = prevD < Infinity ? (prevD - d) / (t - prevT) : 0;
        if (d <= 0.03) {
          if (d <= 0) {
            // crossed the surface between prevT and t: bisect
            let lo = prevT, hi = t;
            for (let k = 0; k < 24; k++) {
              const mid = (lo + hi) / 2;
              if (clearance(mid) > 0) lo = mid; else hi = mid;
            }
            t = (lo + hi) / 2;
          } else {
            // grazing the surface: creep on while the clearance keeps shrinking
            let bestT = t, bestD = d;
            for (let k = 0; k < 600; k++) {
              const t2 = bestT + 0.05;
              const d2 = clearance(t2);
              if (d2 <= 0) {
                let lo = bestT, hi = t2;
                for (let q = 0; q < 16; q++) {
                  const mid = (lo + hi) / 2;
                  if (clearance(mid) > 0) lo = mid; else hi = mid;
                }
                bestT = (lo + hi) / 2; break;
              }
              if (d2 >= bestD) break;
              bestT = t2; bestD = d2;
            }
            t = bestT;
          }
          return { x: e[0] + r.dx * t, y: e[1] + r.dy * t, z: e[2] + r.dz * t, t };
        }
        // the safe step shrinks with the clearance above the ground, so that no crag
        // (slope up to ~4) can be jumped over between two samples
        const safe = d * 0.2 + 0.05;
        // a ray that comes down onto a slope closes on it only slowly and would crawl:
        // use the measured closing rate to jump just past the expected contact (never
        // further than twice the safe step + 4 px, so a ridge is still sampled inside;
        // the overshoot is caught by the bisection above)
        let step = prevD === Infinity ? Math.max(safe, 24) : safe;
        if (rate > 1e-6) step = Math.min(safe * 2 + 4, Math.max(safe, (d / rate) * 1.15));
        // tangent to the ground: 40 px of ray spent within half a pixel of it is a hit
        crawl = d < 0.5 ? crawl + step : 0;
        if (crawl > 40) return { x, y, z: e[2] + r.dz * t, t };
        prevT = t; prevD = d;
        if (this.trace) this.trace.push(t, d, step);
        t += Math.min(step, cap);
      }
      // nothing under the pointer: fall back to the far plane, straight down onto z = 0
      const tf = this.far * 0.5;
      return { x: e[0] + r.dx * tf, y: e[1] + r.dy * tf, z: e[2] + r.dz * tf, t: tf, far: true };
    }

    // distance at which `span` world pixels of front fill ~90% of the screen
    // width, and the far edge of the field (at farEdgeX) stays below the horizon
    fitFront(span, farEdgeX) {
      const aspect = this.width / this.height;
      let d = span * this.f / (0.9 * 2 * aspect);
      const hp = this.pitch - this.fov / 2;
      if (hp > 0.05) {
        const reach = -Math.cos(this.pitch) + Math.sin(this.pitch) / Math.tan(hp);
        d = Math.max(d, (farEdgeX - this.tx) / reach);
      }
      return clamp(d, this.minDist, this.maxDist);
    }
  }

  // ---------- column-major mat4 ----------
  function perspective(fovY, aspect, near, far) {
    const f = 1 / Math.tan(fovY / 2), out = new Float32Array(16);
    out[0] = f / aspect; out[5] = f;
    out[10] = (far + near) / (near - far); out[11] = -1;
    out[14] = (2 * far * near) / (near - far);
    return out;
  }

  function lookAt(eye, tgt, up) {
    let zx = eye[0] - tgt[0], zy = eye[1] - tgt[1], zz = eye[2] - tgt[2];
    let L = Math.hypot(zx, zy, zz) || 1; zx /= L; zy /= L; zz /= L;
    let xx = up[1] * zz - up[2] * zy, xy = up[2] * zx - up[0] * zz, xz = up[0] * zy - up[1] * zx;
    L = Math.hypot(xx, xy, xz) || 1; xx /= L; xy /= L; xz /= L;
    const yx = zy * xz - zz * xy, yy = zz * xx - zx * xz, yz = zx * xy - zy * xx;
    const out = new Float32Array(16);
    // column-major: out[c*4+r] = row r, column c of [x y z t]
    out[0] = xx; out[1] = yx; out[2] = zx;
    out[4] = xy; out[5] = yy; out[6] = zy;
    out[8] = xz; out[9] = yz; out[10] = zz;
    out[12] = -(xx * eye[0] + xy * eye[1] + xz * eye[2]);
    out[13] = -(yx * eye[0] + yy * eye[1] + yz * eye[2]);
    out[14] = -(zx * eye[0] + zy * eye[1] + zz * eye[2]);
    out[15] = 1;
    return out;
  }

  function multiply(a, b) {
    const out = new Float32Array(16);
    for (let c = 0; c < 4; c++) {
      for (let r = 0; r < 4; r++) {
        out[c * 4 + r] = a[r] * b[c * 4] + a[4 + r] * b[c * 4 + 1] + a[8 + r] * b[c * 4 + 2] + a[12 + r] * b[c * 4 + 3];
      }
    }
    return out;
  }

  // The opening view, the Total War composition: behind the player's army, looking
  // at the enemy, far enough back that the whole front fills ~90% of the width of
  // the screen, the enemy about a fifth from the top and the player's line about
  // 70% down.  Those two screen positions and the front's width fix where the eye
  // must stand; the pitch that makes it all fit is solved for (about 31 degrees on
  // a wide screen).  A phone in portrait cannot take that shape (a front that fits
  // a narrow width puts the camera far back, both armies near the middle), so it
  // opens at a steeper cap with the enemy a little lower.
  const OPEN_PITCH_MIN = 26 * DEG;
  const OPEN_PITCH_MAX = [44 * DEG, 48 * DEG];   // wide screen / portrait phone
  const OPEN_ENEMY_Y = [0.22, 0.28];              // where the enemy's centre lands (fraction of the height)
  const OPEN_PLAYER_Y = 0.68;                    // where the player's line lands when the pitch has room
  function startPose(battle, cam) {
    const mean = (list) => {
      let x = 0, y = 0;
      for (const f of list) { x += f.anchor.x; y += f.anchor.y; }
      return list.length ? { x: x / list.length, y: y / list.length } : { x: 0, y: 0 };
    };
    const red = mean(battle.armies[0].formations), blue = mean(battle.armies[1].formations);
    const aspect = cam.width / cam.height;
    const tall = clamp((1.25 - aspect) / (1.25 - 0.65), 0, 1);      // 0 = wide screen, 1 = portrait phone
    const mix = (pair) => pair[0] + (pair[1] - pair[0]) * tall;
    cam.yaw = 0;
    const enemyY = mix(OPEN_ENEMY_Y), pitchMax = mix(OPEN_PITCH_MAX);
    cam.ty = battle.H / 2 + (red.y - battle.H / 2) * 0.5;
    // depth at which the front spans 85% of the width: the chess muster's back rank
    // stands ~800 px nearer than its pawns, and near ground magnifies, so the old
    // 90% fit left the wings hanging off-screen on the big levels
    const need = battle.H * 0.95 * cam.f / (0.85 * 2 * aspect);
    const delta = Math.max(1, blue.x - red.x);
    // flat-ground geometry: for a pitch p, the depression angles of the two lines are
    // p - th (enemy, at enemyY of the height) and p - tr (player, at OPEN_PLAYER_Y);
    // ez = Dr * tan(p - tr) = (Dr + delta) * tan(p - th) places the eye
    const th = Math.atan((1 - 2 * enemyY) * Math.tan(cam.fov / 2));
    const tr = Math.atan((1 - 2 * OPEN_PLAYER_Y) * Math.tan(cam.fov / 2));
    const both = (p) => {
      const tb = Math.tan(p - th), ta = Math.tan(p - tr);
      if (ta - tb < 1e-3) return null;
      const Dr = Math.max(60, delta * tb / (ta - tb));
      return { Dr, ez: Dr * ta, depth: Dr * Math.cos(p) + Dr * ta * Math.sin(p) };
    };
    // the pitch at which the player's line is exactly `need` deep, if the range allows;
    // otherwise the two screen positions cannot both hold, so the pitch sits at an
    // end of its range and only the enemy's place is kept (the depth is a hard rule)
    const enemyOnly = (p) => {
      const tb = Math.tan(p - th), sp = Math.sin(p), cp = Math.cos(p);
      const Dr = Math.max(60, (need - delta * tb * sp) / (cp + tb * sp));
      return { Dr, ez: (Dr + delta) * tb };
    };
    let pitch, geo;
    const gMax = both(pitchMax), gMin = both(OPEN_PITCH_MIN);
    if (gMax && gMin && gMax.depth >= need && gMin.depth <= need) {
      let lo = OPEN_PITCH_MIN, hi = pitchMax;
      for (let i = 0; i < 40; i++) {
        const mid = (lo + hi) / 2, g = both(mid);
        if (g && g.depth >= need) hi = mid; else lo = mid;
      }
      pitch = hi; geo = both(pitch);
    } else if (!gMax || gMax.depth < need) { pitch = pitchMax; geo = enemyOnly(pitch); }
    else { pitch = OPEN_PITCH_MIN; geo = enemyOnly(pitch); }
    cam.pitch = pitch;
    cam.tx = clamp(red.x - geo.Dr + geo.ez / Math.tan(pitch), 0, battle.W);
    cam.dist = clamp(geo.ez / Math.sin(pitch), cam.minDist, cam.maxDist);
    cam.clampTarget();
    const hp = cam.pitch - cam.fov / 2;
    const reach = hp > 0.05 ? -Math.cos(cam.pitch) + Math.sin(cam.pitch) / Math.tan(hp) : 0;
    // refine against the real projection (ground heights, exact depth): the distance
    // puts the whole front in the width, the target's x puts the enemy at enemyY
    // (walking the eye toward them lowers them in the frame); each changes the other
    let d = cam.dist, err = 1, gap = 1;
    for (let i = 0; i < 40; i++) {
      cam.dist = d;
      cam.clampTarget();
      cam.update();
      const depth = cam.depthOf(red.x, battle.H / 2, cam.groundZ(red.x, battle.H / 2));
      gap = need - depth;
      const p = cam.project(blue.x, blue.y, cam.groundZ(blue.x, blue.y));
      err = p.ok ? p.y / cam.height - enemyY : 1;
      if (Math.abs(gap) < 1 && Math.abs(err) < 0.001) break;
      d = clamp(d + gap, cam.minDist, cam.maxDist);
      if (reach > 0) d = Math.max(d, (battle.W - cam.tx) / reach);
      cam.tx = clamp(cam.tx - err * cam.dist * 2.5, 0, battle.W);
      cam.clampTarget();
    }
    cam.dist = d;
    cam.update();
    return { red, blue };
  }

  U.world = {
    DEG, SEA, LOW, APRON_TILES, STRIDE, hash2, makeNoise,
    buildHeightmap, buildTerrainMesh, buildWaterMesh, genRoads, buildRoadMesh, buildZoneMesh,
    buildScatter, packInstance, rectCorners, formationRect, rectsOverlap, deployZone, deployPose, startPose, OPEN_PITCH_MIN, OPEN_PITCH_MAX, OPEN_ENEMY_Y, OPEN_PLAYER_Y,
    Camera, perspective, lookAt, multiply,
  };
})();

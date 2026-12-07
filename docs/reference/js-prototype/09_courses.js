// 09_courses.js — the movement test courses, watchable in the page: ?course=ID&level=N
// The same scenes as scripts/test_courses.js (their checks stay in the node harness);
// this adds the terrain, the cohorts, the orders, a cut-down Watch and a panel that
// shows, live, where each cohort is.  window.__U.course reads the numbers.
(function () {
  const U = (globalThis.URTS = globalThis.URTS || {});
  const C = U.CONFIG, T = C.TILE;

  const clamp = (v, a, b) => (v < a ? a : v > b ? b : v);
  const f1 = (v) => (typeof v === "number" && isFinite(v) ? v.toFixed(1) : String(v));

  // ---- ground helpers (as in the harness) --------------------------------
  const tileRect = (b, c0, r0, c1, r1, type) => {
    for (let r = Math.max(0, r0); r <= Math.min(b.rows - 1, r1); r++)
      for (let c = Math.max(0, c0); c <= Math.min(b.cols - 1, c1); c++) b.tiles[r * b.cols + c] = type;
  };
  const tileDisc = (b, cx, cy, rad, type) => {
    const c0 = (cx / T) | 0, r0 = (cy / T) | 0, k = Math.ceil(rad / T);
    for (let r = r0 - k; r <= r0 + k; r++) for (let c = c0 - k; c <= c0 + k; c++) {
      if (r < 0 || c < 0 || r >= b.rows || c >= b.cols) continue;
      const dx = (c + 0.5) * T - cx, dy = (r + 0.5) * T - cy;
      if (dx * dx + dy * dy <= rad * rad) b.tiles[r * b.cols + c] = type;
    }
  };
  const shape = (level, key) => {
    const scen = U.SCENARIOS[level - 1];
    const H = (scen.map ? scen.map[1] : C.ROWS) * T;
    const n = scen.men, share = (H - 2 * 60 - 7 * 48) / 8, t = U.TYPES[key];
    return { n, files: clamp(Math.floor(share / t.spacing), 1, n) };
  };
  const cohort = (b, level, key, x, y, facing) => {
    const army = b.armies[0];
    const f = new U.Formation(army, x, y, facing, "C" + (b.formations.length + 1), b.rng);
    f.battle = b;
    const s = shape(level, key), members = [];
    for (let j = 0; j < s.n; j++) { const m = new U.Member(key, x, y); m.f = f; members.push(m); b.members.push(m); }
    f.adoptMembers(members);
    f.morale = f.moraleBase; f.initialCount = s.n;
    f.files = s.files; f.filesOrdered = true; f.recomputeStats(); f.assignSlotsNearest(); f.computeSlots();
    for (const m of members) { const sl = f.slots[m.slot]; if (sl) { m.x = sl.x; m.y = sl.y; } }
    army.formations.push(f); b.formations.push(f);
    return f;
  };
  const field = () => {
    const b = new U.Battle({ seed: 77, red: [], blue: [] });
    b.updateAI = () => {};
    return b;
  };
  const paint = (b, fn) => { fn(b); b.clearance = U.buildClearance(b.tiles, b.cols, b.rows, T, C.CLEAR_MAX); return b; };

  // ---- the scenes (builders paint the ground, make the cohorts, hand back watches)
  // A watch: the cohort, its display name, its order, and the numbers the panel shows.
  const W = (f, name, order) => ({ f, name, order, t0: null, arriveT: null, cohMin: 100, stuckMax: 0, devMaxSp: 0, px0: null, walked: 0, lx: null, ly: null });

  const openRanks = (moving) => (level, b) => {
    b.tiles.fill(0);
      const ws = W(cohort(b, level, "pawnL", moving ? 900 : 1250, 800, 0), "pawns (slower)", moving ? [2000, 800] : null);
      const wf = W(cohort(b, level, "knightL", moving ? 480 : 560, 800, 0), "knights (faster)", [2000, 800]);
      wf.f.facing0 = 0;
      return [ws, wf];
  };

  const SCENES = {
    "GAP-WIDE": {
      about: "a rock wall across the field, one 288 px way through",
      build(level, b) {
        b.tiles.fill(0);
        const g0 = 25 - (9 >> 1);
        tileRect(b, 37, 0, 38, g0 - 1, 3); tileRect(b, 37, g0 + 9, 38, b.rows - 1, 3);
        const f = cohort(b, level, "pawnL", 500, 800, 0); f.facing0 = 0;
        return [W(f, "pawns", [1900, 800])];
      },
    },
    "GAP-NARROW": {
      about: "the same wall, a 128 px way through",
      build(level, b) {
        b.tiles.fill(0);
        const g0 = 25 - (4 >> 1);
        tileRect(b, 37, 0, 38, g0 - 1, 3); tileRect(b, 37, g0 + 4, 38, b.rows - 1, 3);
        const f = cohort(b, level, "pawnL", 500, 800, 0); f.facing0 = 0;
        return [W(f, "pawns", [1900, 800])];
      },
    },
    "BOULDERS": {
      about: "a field of scattered rocks: thread them",
      build(level, b) {
        b.tiles.fill(0);
        let s = 4242;
        const rnd = () => (s = (s * 1664525 + 1013904223) >>> 0) / 4294967296;
        for (let i = 0; i < 16; i++) {
          const x = 760 + rnd() * 1000, y = 240 + rnd() * 1120;
          if (Math.hypot(x - 800, y - 800) < 260) continue;
          tileDisc(b, x, y, 40 + rnd() * 56, 3);
        }
        const f = cohort(b, level, "pawnL", 500, 800, 0); f.facing0 = 0;
        return [W(f, "pawns", [1900, 800])];
      },
    },
    "CHANNEL": {
      about: "a diagonal channel between two sheets of water",
      build(level, b) {
        b.tiles.fill(0);
        tileRect(b, 26, 0, 52, b.rows - 1, 4);
        const r0 = 9, r1 = 39, c0 = 26, c1 = 52, Wd = 7;
        for (let c = c0; c <= c1; c++) {
          const rr = r0 + (c - c0) * (r1 - r0) / (c1 - c0);
          for (let k = -(Wd >> 1); k < (Wd >> 1) + 1; k++) {
            const r = Math.round(rr) + k;
            if (r >= 0 && r < b.rows) b.tiles[r * b.cols + c] = 0;
          }
        }
        const f = cohort(b, level, "pawnL", 600, 320, 0); f.facing0 = 0;
        return [W(f, "pawns", [2000, 1320])];
      },
    },
    "OPEN-RANKS": { about: "knights ordered through a standing pawn cohort: it parts and closes", build: openRanks(false) },
    "OVERTAKE": { about: "knights overtake a pawn cohort on the march", build: openRanks(true) },
    "FRIEND-LINE": {
      about: "a rank of friendly cohorts spans the field: through it",
      build(level, b) {
        b.tiles.fill(0);
        const sh = shape(level, "pawnL");
        const pitch = (sh.files - 1) * U.TYPES.pawnL.spacing + 48;
        const n = Math.ceil((b.H - 80) / pitch);
        const top = (b.H - (n * pitch - 48)) / 2;
        const out = [];
        for (let k = 0; k < n; k++) {
          const y = top + pitch * k + ((sh.files - 1) * U.TYPES.pawnL.spacing) / 2;
          out.push(W(cohort(b, level, "pawnL", 1250, y, Math.PI), "friend " + (k + 1), null));
        }
        const f = cohort(b, level, "pawnL", 600, 800, 0); f.facing0 = 0;
        out.unshift(W(f, "pawns (mover)", [2000, 800]));
        return out;
      },
    },
    "CONVOY": {
      about: "rooks, pawns and knights in file through the gap",
      build(level, b) {
        b.tiles.fill(0);
        tileRect(b, 37, 0, 38, 20, 3); tileRect(b, 37, 29, 38, b.rows - 1, 3);
        const rk = W(cohort(b, level, "rookH", 820, 800, 0), "rooks", [2000, 800]);
        const pw = W(cohort(b, level, "pawnL", 600, 800, 0), "pawns", [2000, 800]);
        const kn = W(cohort(b, level, "knightL", 380, 800, 0), "knights", [2000, 800]);
        for (const w of [rk, pw, kn]) w.f.facing0 = 0;
        return [rk, pw, kn];
      },
    },
    "CROSS": {
      about: "two cohorts swap places head-on",
      build(level, b) {
        b.tiles.fill(0);
        const a = W(cohort(b, level, "pawnL", 700, 560, 0), "A (south-east bound)", [1700, 1040]);
        const c = W(cohort(b, level, "pawnL", 1700, 1040, Math.PI), "B (north-west bound)", [700, 560]);
        a.f.facing0 = 0; c.f.facing0 = Math.PI;
        return [a, c];
      },
    },
  };

  // ---- the watch tick: arrival, cohesion, stuck, ground covered ----------
  function tickWatch(w, t) {
    const f = w.f;
    if (w.px0 == null) { w.px0 = f.anchor.x; w.lx = f.anchor.x; w.ly = f.anchor.y; }
    if (w.order && w.arriveT == null && !f.dest && Math.hypot(f.avx, f.avy) < 0.6) w.arriveT = t;
    if (f.cohesion < w.cohMin) w.cohMin = f.cohesion;
    const sp = f.spacing || 1;
    for (const m of f.members) {
      if (m.stuckT > w.stuckMax) w.stuckMax = m.stuckT;
      const d = m.dev / sp; if (d > w.devMaxSp) w.devMaxSp = d;
    }
    w.walked += Math.hypot(f.anchor.x - w.lx, f.anchor.y - w.ly);
    w.lx = f.anchor.x; w.ly = f.anchor.y;
  }
  function watchLine(w, t) {
    const f = w.f;
    const where = w.order
      ? (w.arriveT != null ? "arrived " + f1(w.arriveT) + " s" : "on the way, " + Math.hypot(w.order[0] - f.anchor.x, w.order[1] - f.anchor.y).toFixed(0) + " px to go")
      : "standing";
    return w.name + ": " + where + " · coh " + Math.round(f.cohesion) + " (min " + Math.round(w.cohMin) + ") · stuck " + f1(w.stuckMax) + " s";
  }

  // ---- a run: battle from a scene, camera posed on it, the panel ----------
  class Run {
    constructor(game, id, level) {
      const scen = SCENES[id];
      if (!scen) throw new Error("no course " + id);
      const bad = clamp(level | 0, 1, U.SCENARIOS.length) !== level;
      if (bad) throw new Error("level must be 1.." + U.SCENARIOS.length);
      this.id = id; this.level = level; this.about = scen.about;
      const b = this.b = field();
      this.watches = scen.build(level, b);
      paint(b, () => {});
      this.t = 0; this.acc = 0; this.panelT = 0;
      // orders in, watch clocks at zero
      for (const w of this.watches) if (w.order) w.f.orderMove(w.order[0], w.order[1]);
      // camera on the scene
      const cam = this.cam = new U.world.Camera();
      cam.bounds = { x0: 0, y0: 0, x1: b.W, y1: b.H };
      cam.maxDist = Math.max(b.W, b.H) * 3.2;
      cam.setViewport(Math.max(1, game.glCanvas.clientWidth), Math.max(1, game.glCanvas.clientHeight));
      let x0 = 1e9, y0 = 1e9, x1 = -1e9, y1 = -1e9;
      for (const w of this.watches) {
        const a = w.f.anchor, r = Math.max(240, w.f.boundRadius);
        x0 = Math.min(x0, a.x - r); y0 = Math.min(y0, a.y - r); x1 = Math.max(x1, a.x + r); y1 = Math.max(y1, a.y + r);
      }
      cam.tx = (x0 + x1) / 2; cam.ty = (y0 + y1) / 2;
      cam.yaw = 0; cam.pitch = 0.62;
      const span = Math.max(x1 - x0, y1 - y0);
      cam.dist = clamp(span / (2 * Math.tan(cam.fov / 2)) * 1.15, cam.minDist, cam.maxDist);
      cam.update();
      this.r = new U.Renderer(game.glCanvas, game.ovCanvas, game.mmCanvas, b, cam, game.atlas);
    }
    tick(dt) {
      this.acc = Math.min(0.25, this.acc + dt);
      while (this.acc >= 1 / C.SIM_HZ) {
        this.b.update(1 / C.SIM_HZ);
        this.t += 1 / C.SIM_HZ;
        for (const w of this.watches) tickWatch(w, this.t);
        this.acc -= 1 / C.SIM_HZ;
      }
      this.panelT += dt;
      if (this.panelT > 0.25) { this.panelT = 0; this.draw(); }
    }
    report() {
      return {
        id: this.id, level: this.level, about: this.about, t: +this.t.toFixed(1),
        cohorts: this.watches.map((w) => ({
          name: w.name, arrived: w.arriveT != null, arriveT: w.arriveT == null ? null : +w.arriveT.toFixed(1),
          cohesion: Math.round(w.f.cohesion), cohMin: Math.round(w.cohMin),
          stuckMax: +w.stuckMax.toFixed(1), devMaxSp: +w.devMaxSp.toFixed(1), walked: Math.round(w.walked),
        })),
      };
    }
    draw() {
      let el = document.getElementById("coursePanel");
      if (!el) {
        const st = document.createElement("style");
        st.textContent = "#coursePanel{position:fixed;top:10px;right:10px;z-index:30;background:rgba(12,14,18,.82);color:#dfe6ee;" +
          "font:12px/1.5 ui-monospace,SFMono-Regular,Menlo,monospace;padding:8px 11px;border-radius:8px;max-width:min(52vw,360px);" +
          "pointer-events:none;white-space:pre-wrap}#coursePanel b{color:#ffd98a;font-weight:600}" +
          "@media (max-width:640px){#coursePanel{font-size:10px;max-width:64vw;top:auto;bottom:10px}}";
        document.head.appendChild(st);
        el = document.createElement("div");
        el.id = "coursePanel";
        document.body.appendChild(el);
      }
      const lines = this.watches.map((w) => watchLine(w, this.t));
      el.innerHTML = "<b>course " + this.id + " · level " + this.level + "</b> · t " + f1(this.t) + " s\n" +
        this.about + "\n" + lines.join("\n");
    }
  }

  U.courses = {
    list: Object.keys(SCENES),
    // FIELD is the game itself: the menu's levels are that course
    build(game, id, level) {
      if (id === "FIELD") throw new Error("FIELD is the game itself — open it with ?level=" + level);
      const run = new Run(game, id, level);
      return { b: run.b, cam: run.cam, r: run.r, run };
    },
  };
})();

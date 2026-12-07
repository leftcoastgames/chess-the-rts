// 08_main.js — the game: menu -> deployment -> battle -> outcome, the frame loop,
// and the debug hooks the automated checks read
(function () {
  const U = (globalThis.URTS = globalThis.URTS || {});
  const C = U.CONFIG;
  const W = U.world;
  const { clamp } = U.util;
  const STEP = 1 / C.SIM_HZ;

  class Game {
    constructor() {
      this.level = 0;
      this.phase = "menu";
      this.paused = false;
      this.b = null; this.r = null; this.input = null; this.hud = null; this.cam = null;
      this.acc = 0; this.last = 0; this.mmT = 0;
      this.glCanvas = document.getElementById("gl");
      this.ovCanvas = document.getElementById("ov");
      this.mmCanvas = document.getElementById("mm");
      this.loadSeq = 0;
    }

    async boot() {
      try { await U.atlas.loadGlyphFont(); } catch (e) { /* system fonts step in */ }
      this.atlas = U.atlas.bakeAtlas();
      this.hud = new U.HUD(this);
      document.getElementById("boot").style.display = "none";
      const q = new URLSearchParams(location.search);
      // courses take precedence: ?course=X&level=N is not a plain level load
      if (q.has("course")) this.loadCourse(q.get("course"), +q.get("level") || 2);
      else if (q.has("level")) this.load(clamp((+q.get("level") || 1) - 1, 0, U.SCENARIOS.length - 1), q.get("paused") === "0");
      else this.showMenu();
      requestAnimationFrame((t) => this.frame(t));
    }

    showMenu() {
      this.phase = "menu";
      this.disposeBattle();
      this.hud.showMenu();
    }

    disposeBattle() {
      const r = this.r;
      if (r) {
        const gl = r.gl;
        try {
          for (const v of [r.vaoTerrain, r.vaoFlat, r.vaoSprite]) gl.deleteVertexArray(v);
          for (const v of [r.bufTerrain, r.bufFlat, r.bufCorner, r.bufInst]) gl.deleteBuffer(v);
          gl.deleteTexture(r.tex);
          for (const p of Object.values(r.prog)) gl.deleteProgram(p.p);
        } catch (e) { /* the context may already be gone */ }
      }
      this.r = null; this.b = null; this.input = null; this.cam = null; this.run = null;
    }

    // build a level: a fresh battle, its renderer, the camera at the opening pose
    load(level, skipDeploy) {
      level = clamp(level | 0, 0, U.SCENARIOS.length - 1);
      const seq = ++this.loadSeq;
      this.disposeBattle();
      const sc = U.SCENARIOS[level];
      this.level = level;
      this.phase = "loading";
      this.hud.hideMenu(); this.hud.hideVictory();
      this.hud.mustering("mustering " + sc.name.toLowerCase() + " …");
      // let the message paint before the heavy work
      setTimeout(() => {
        if (seq !== this.loadSeq) return;         // a newer load was asked for meanwhile
        try { this.setup(level, !!skipDeploy); }
        catch (e) { this.fatal(e); }
      }, 40);
    }

    setup(level, skipDeploy) {
      const b = new U.Battle(U.SCENARIOS[level]);
      const cam = new W.Camera();
      cam.bounds = { x0: 0, y0: 0, x1: b.W, y1: b.H };
      cam.maxDist = Math.max(b.W, b.H) * 3.2;
      cam.setViewport(Math.max(1, this.glCanvas.clientWidth), Math.max(1, this.glCanvas.clientHeight));
      const r = new U.Renderer(this.glCanvas, this.ovCanvas, this.mmCanvas, b, cam, this.atlas);
      this.b = b; this.cam = cam; this.r = r;
      W.startPose(b, cam);
      this.openingDist = cam.dist;
      this.input = new U.InputController(this);
      // effects follow the simulation's events
      b.on("onCorpse", (m) => r.spawnCorpse(m));
      b.on("onRout", (f) => r.shatter(f));
      b.on("onKill", (t) => { if (Math.random() < 0.4 && r.band(t.f) === 0) r.popup(t); });
      b.on("onGeneralLost", (f) => this.hud.flash((f.army.isPlayer ? "Your" : "The enemy's") + (f.type === "king" ? " King has fallen" : " Queen has fallen") + " — the army wavers"));
      b.on("onVictory", (w) => this.victory(w));
      this.phase = skipDeploy ? "battle" : "deploy";
      this.paused = false;
      this.acc = 0;
      this.hud.clearMustering();
      this.hud.setPhase(this.phase, false);
      this.hud.refreshCards(this.input.sel, true);
      // the deployment banner already says how to deploy; only a battle opened without deployment needs a word
      if (skipDeploy) this.hud.flash("The battle is joined — P pauses");
    }

    fatal(e) {
      console.error(e);
      this.hud.clearMustering();
      const el = document.getElementById("fatal");
      document.getElementById("fatalMsg").textContent = (e && e.message) || String(e);
      el.style.display = "flex";
      this.phase = "menu";
    }

    // a movement test course (?course=ID&level=N): the run keeps phase "battle",
    // so the input, the pause and the order cards all work unchanged
    loadCourse(id, level) {
      const seq = ++this.loadSeq;
      this.disposeBattle();
      this.phase = "loading";
      this.hud.hideMenu(); this.hud.hideVictory();
      this.hud.mustering("course " + id + " · level " + level + " …");
      setTimeout(() => {
        if (seq !== this.loadSeq) return;         // a newer load was asked for meanwhile
        try { this.setupCourse(id, level); }
        catch (e) { this.fatal(e); }
      }, 40);
    }

    setupCourse(id, level) {
      const made = U.courses.build(this, id, level);
      this.b = made.b; this.cam = made.cam; this.r = made.r; this.run = made.run;
      this.openingDist = this.cam.dist;
      this.input = new U.InputController(this);
      // effects follow the simulation's events (a course has no enemy: no victory)
      this.b.on("onCorpse", (m) => this.r.spawnCorpse(m));
      this.b.on("onRout", (f) => this.r.shatter(f));
      this.b.on("onKill", (t) => { if (Math.random() < 0.4 && this.r.band(t.f) === 0) this.r.popup(t); });
      this.phase = "battle";
      this.paused = false;
      this.acc = 0;
      this.hud.clearMustering();
      this.hud.setPhase("battle", false);
      this.hud.refreshCards(this.input.sel, true);
      this.hud.flash("Course " + id + " · level " + level + " — P pauses");
    }

    startBattle() {
      if (this.phase !== "deploy") return;
      this.phase = "battle";
      this.paused = false;
      this.acc = 0;
      this.hud.setPhase("battle", false);
      this.hud.flash("The battle is joined — P pauses");
    }

    togglePause() {
      if (this.phase !== "battle") return;
      this.paused = !this.paused;
      this.acc = 0;
      this.hud.setPhase("battle", this.paused);
    }

    victory(winner) {
      if (this.phase === "over") return;
      this.phase = "over";
      this.paused = true;
      this.hud.showVictory(winner);
    }

    frame(t) {
      const dt = Math.min(0.1, Math.max(0, (t - this.last) / 1000));
      this.last = t;
      const g = this;
      try {
        if (g.b && g.r && (g.phase === "deploy" || g.phase === "battle" || g.phase === "over")) {
          g.input.update(dt);
          g.cam.update();
          if (g.phase === "battle" && !g.paused) {
            g.acc += dt;
            if (g.run) { g.run.tick(dt); g.acc = 0; }    // a course run steps the battle itself
            else {
              let n = 0;
              while (g.acc >= STEP && n < 8) { g.b.update(STEP); g.acc -= STEP; n++; }
              if (n === 8) g.acc = 0;             // drop the backlog rather than spiral
            }
            g.r.tick(dt);
          } else g.acc = 0;
          g.r.render(g.input, dt, g.phase);
          g.hud.tick(dt, g.input.sel);
          g.mmT += dt;
          if (g.mmT > 0.1) { g.mmT = 0; g.r.minimap(g.input, g.phase); }
        }
      } catch (e) {
        console.error(e);
      }
      requestAnimationFrame((tt) => g.frame(tt));
    }
  }

  // ---------------------------------------------------------------- debug hooks (read-only helpers for the automated checks)
  function installHooks(g) {
    const H = {
      get game() { return g; },
      get battle() { return g.b; },
      get camera() { return g.cam; },
      get phase() { return g.phase; },
      get paused() { return g.paused; },
      get level() { return g.level; },
      startBattle() { g.startBattle(); },
      pause(on) { if (g.phase === "battle" && g.paused !== !!on) g.togglePause(); },
      select(i) {
        const f = g.b && g.b.armies[0].formations[i];
        if (!f) return false;
        g.input.sel.formations = new Set([f]); g.input.sel.altMembers = null;
        return true;
      },
      selected() { return g.input ? [...g.input.sel.formations].map((f) => f.name) : []; },
      flash() { return document.getElementById("flash").textContent; },
      banner() { const b = document.getElementById("banner"); return b.style.display === "none" ? null : document.getElementById("bannerText").textContent; },
      // screen position (page px) of a world point on the ground
      project(x, y) { const p = g.cam.project(x, y, g.r.hm.at(x, y)); return p.ok ? [p.x, p.y] : null; },
      groundAt(sx, sy) { const p = g.cam.pickGround(sx, sy); return p ? [p.x, p.y] : null; },
      stats() {
        const bands = [0, 0, 0];
        for (const f of g.b.formations) bands[g.r.band(f)]++;
        return { instances: g.r.stats.instances, calls: g.r.stats.calls, bands, cell: C.TILE * [2, 4, 8][g.r.cellBand], dist: g.cam.dist, yaw: g.cam.yaw, pitch: g.cam.pitch };
      },
      // render one frame right now and read it back as a coarse luminance grid
      snapshot(cols, rows, region) {
        cols = cols || 12; rows = rows || 8;
        region = region || [0, 0, g.cam.width, g.cam.height];
        g.r.render(g.input, 0, g.phase);
        const gl = g.r.gl, dpr = g.r.dpr;
        const x = Math.round(region[0] * dpr), y = Math.round(region[1] * dpr);
        const w = Math.max(1, Math.round(region[2] * dpr)), h = Math.max(1, Math.round(region[3] * dpr));
        const px = new Uint8Array(w * h * 4);
        gl.readPixels(x, gl.drawingBufferHeight - (y + h), w, h, gl.RGBA, gl.UNSIGNED_BYTE, px);
        const grid = [], lut = " .:-=+*#%@";
        for (let r = 0; r < rows; r++) {
          let line = "";
          for (let c = 0; c < cols; c++) {
            let sum = 0, cnt = 0;
            const x0 = Math.floor(c * w / cols), x1 = Math.max(x0 + 1, Math.floor((c + 1) * w / cols));
            const y0 = Math.floor(r * h / rows), y1 = Math.max(y0 + 1, Math.floor((r + 1) * h / rows));
            for (let yy = y0; yy < y1; yy += 2) for (let xx = x0; xx < x1; xx += 2) {
              const o = ((h - 1 - yy) * w + xx) * 4;           // readPixels is bottom-up
              sum += 0.299 * px[o] + 0.587 * px[o + 1] + 0.114 * px[o + 2]; cnt++;
            }
            const l = sum / Math.max(1, cnt);
            line += lut[Math.min(9, (l / 25.6) | 0)];
          }
          grid.push(line);
        }
        // a few colour samples: down the middle column and across a lower row
        const sample = (sx, sy) => {
          const xx = Math.min(w - 1, Math.max(0, Math.round(sx * w))), yy = Math.min(h - 1, Math.max(0, Math.round((1 - sy) * h)));
          const o = (yy * w + xx) * 4;
          return [px[o], px[o + 1], px[o + 2]];
        };
        const colours = {};
        for (const [name, sx, sy] of [["top", 0.5, 0.05], ["upper", 0.5, 0.25], ["middle", 0.5, 0.5], ["lower", 0.5, 0.75], ["bottom", 0.5, 0.95], ["left", 0.1, 0.7], ["right", 0.9, 0.7]])
          colours[name] = sample(sx, sy);
        let redPx = 0, bluePx = 0, nonSky = 0, total = 0;
        for (let i = 0; i < px.length; i += 16) {
          const r0 = px[i], g0 = px[i + 1], b0 = px[i + 2];
          total++;
          if (r0 > 150 && r0 > g0 + 50 && r0 > b0 + 40) redPx++;
          if (b0 > 150 && b0 > r0 + 50) bluePx++;
          if (Math.abs(r0 - g0) + Math.abs(g0 - b0) > 24) nonSky++;
        }
        return { grid, colours, redPx, bluePx, coloured: nonSky, total, w, h };
      },
      // one rendered frame read back in horizontal and vertical bands: the mean colour of
      // each of n rows down the screen and n columns across it (0..255)
      bands(n, region) {
        n = n || 12;
        region = region || [0, 0, g.cam.width, g.cam.height];
        g.r.render(g.input, 0, g.phase);
        const gl = g.r.gl, dpr = g.r.dpr;
        const x = Math.round(region[0] * dpr), y = Math.round(region[1] * dpr);
        const w = Math.max(1, Math.round(region[2] * dpr)), h = Math.max(1, Math.round(region[3] * dpr));
        const px = new Uint8Array(w * h * 4);
        gl.readPixels(x, gl.drawingBufferHeight - (y + h), w, h, gl.RGBA, gl.UNSIGNED_BYTE, px);
        const mean = (x0, x1, y0, y1) => {       // y in top-down screen rows
          let r = 0, gr = 0, b = 0, cnt = 0;
          for (let yy = y0; yy < y1; yy += 2) for (let xx = x0; xx < x1; xx += 2) {
            const o = ((h - 1 - yy) * w + xx) * 4;
            r += px[o]; gr += px[o + 1]; b += px[o + 2]; cnt++;
          }
          cnt = Math.max(1, cnt);
          return [Math.round(r / cnt), Math.round(gr / cnt), Math.round(b / cnt)];
        };
        const rows = [], cols = [];
        for (let i = 0; i < n; i++) {
          const y0 = Math.floor(i * h / n), y1 = Math.max(y0 + 1, Math.floor((i + 1) * h / n));
          rows.push(mean(0, w, y0, y1));
          const x0 = Math.floor(i * w / n), x1 = Math.max(x0 + 1, Math.floor((i + 1) * w / n));
          cols.push(mean(x0, x1, 0, h));
        }
        return { rows, cols, w, h };
      },
      deployInfo() {
        const b = g.b, zn = W.deployZone(b);
        return { zone: [zn.x0, zn.y0, zn.x1, zn.y1], blocks: b.armies[0].formations.map((f) => ({ name: f.name, x: f.anchor.x, y: f.anchor.y, facing: f.facing, files: f.files, n: f.members.length })) };
      },
      // the movement test courses (?course=ID&level=N): live numbers, panel top right
      get course() { return g.run ? g.run.report() : null; },
      courseList() { return U.courses ? U.courses.list : []; },
    };
    globalThis.__U = H;
  }

  const game = new Game();
  installHooks(game);
  game.boot().catch((e) => {
    console.error(e);
    const el = document.getElementById("fatal");
    if (el) { document.getElementById("fatalMsg").textContent = (e && e.message) || String(e); el.style.display = "flex"; }
  });
})();

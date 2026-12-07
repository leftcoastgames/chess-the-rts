// 06_input.js — selection, orders, deployment drags, orbit-camera controls
(function () {
  const U = (globalThis.URTS = globalThis.URTS || {});
  const C = U.CONFIG;
  const W = U.world;
  const { clamp } = U.util;

  const HELP = [
    "WASD / arrows move · wheel zooms · Q E turn · Z X tilt · middle-drag orbits · H hides these keys",
    "L-drag select · R-click move / attack · R-drag sets a front line (zoomed in) · G merge · Space centre",
    "Deploy: L-drag a red block to move it, R-drag to set its front · Enter or the button starts the battle",
    "P pause · 1 2 3 level · R restart · Esc clear · Alt+L-drag picks part of a block to split off",
  ];

  class InputController {
    // g: the game — { b, cam, r, hud, phase, paused, startBattle(), load(level) }
    constructor(g) {
      this.g = g;
      this.b = g.b;
      this.cam = g.cam;
      this.sel = { formations: new Set(), altMembers: null };
      this.drag = null;
      this.orbit = null;
      this.pointers = new Map();
      this.pinch = null;
      this.keys = new Set();
      this.helpVisible = true;

      window.addEventListener("keydown", (e) => this.onKey(e, true));
      window.addEventListener("keyup", (e) => this.onKey(e, false));
      window.addEventListener("blur", () => this.keys.clear());
      window.addEventListener("pointerdown", (e) => this.onDown(e));
      window.addEventListener("pointermove", (e) => this.onMove(e));
      window.addEventListener("pointerup", (e) => this.onUp(e));
      window.addEventListener("pointercancel", (e) => this.onUp(e));
      window.addEventListener("wheel", (e) => this.onWheel(e), { passive: false });
      window.addEventListener("contextmenu", (e) => { if (!(e.target.closest && e.target.closest("[data-ui]"))) e.preventDefault(); });
      // a click on the minimap jumps the camera there
      if (g.mmCanvas) g.mmCanvas.addEventListener("pointerdown", (e) => {
        e.stopPropagation();
        const rc = g.mmCanvas.getBoundingClientRect();
        this.cam.tx = clamp((e.clientX - rc.left) / rc.width, 0, 1) * this.b.W;
        this.cam.ty = clamp((e.clientY - rc.top) / rc.height, 0, 1) * this.b.H;
        this.cam.clampTarget();
        this.cam.update();
      });
    }

    get phase() { return this.g.phase; }

    live() { return this.g.phase === "deploy" || this.g.phase === "battle"; }

    pick(sx, sy) { return this.cam.pickGround(sx, sy); }

    // ---------------------------------------------------------------- keys
    onKey(e, down) {
      const k = e.key.length === 1 ? e.key.toLowerCase() : e.key;
      if (e.target && e.target.tagName === "INPUT") return;
      if (down && (k === " " || k.startsWith("Arrow"))) e.preventDefault();
      if (down && this.keys.has(k)) return;
      if (down) this.keys.add(k); else this.keys.delete(k);
      if (!down || e.repeat) return;
      if (!this.live() && k !== "1" && k !== "2" && k !== "3" && k !== "h") return;
      switch (k) {
        case "g": this.mergeSelected(); break;
        case "Escape": this.clearSelection(); break;
        case " ": this.centerSelection(); break;
        case "h": this.g.hud.toggleHelp(); break;
        case "r": this.g.load(this.g.level); break;
        case "1": this.g.load(0); break;
        case "2": this.g.load(1); break;
        case "3": this.g.load(2); break;
        case "p": if (this.g.phase === "battle") this.g.togglePause(); break;
        case "Enter": if (this.g.phase === "deploy") this.g.startBattle(); break;
      }
    }

    // ---------------------------------------------------------------- camera
    onWheel(e) {
      if (!this.live()) return;
      e.preventDefault();
      const g = this.pick(e.clientX, e.clientY);
      this.cam.zoom(e.deltaY > 0 ? 1.14 : 0.88, g);
    }

    update(dt) {
      if (!this.live()) return;
      const k = this.keys, cam = this.cam;
      const sp = Math.max(60, cam.dist * 0.9) * dt;       // the ground slides at a steady pace whatever the zoom
      let dx = 0, dy = 0;
      if (k.has("w") || k.has("ArrowUp")) dy += 1;
      if (k.has("s") || k.has("ArrowDown")) dy -= 1;
      if (k.has("d") || k.has("ArrowRight")) dx += 1;
      if (k.has("a") || k.has("ArrowLeft")) dx -= 1;
      if (dx || dy) cam.pan(dx, dy, sp / Math.hypot(dx, dy));
      const rot = 1.6 * dt, tilt = 0.9 * dt;
      if (k.has("q")) cam.rotate(-rot);
      if (k.has("e")) cam.rotate(rot);
      if (k.has("z")) cam.tilt(-tilt);
      if (k.has("x")) cam.tilt(tilt);
      this.pruneSelection();
    }

    // ---------------------------------------------------------------- selection
    clearSelection() {
      this.sel.formations.clear();
      this.sel.altMembers = null;
    }

    // screen px per world px where the camera looks
    scaleHere() { return Math.max(0.05, this.cam.ppuAt(this.cam.tx, this.cam.ty, this.cam.groundZ(this.cam.tx, this.cam.ty))); }

    // pick tolerance in world px that stays about 14 screen px wide
    pickRadius() { return clamp(14 / this.scaleHere(), 10, 60); }

    formationAt(wx, wy) {
      let best = null, bd = 1e12;
      const m = this.nearestMember(wx, wy, this.pickRadius());
      for (const f of this.b.formations) {
        if (f.removed) continue;
        const c = f.centroid();
        let d = Math.hypot(wx - c.x, wy - c.y) - f.boundRadius;
        if (m && m.f === f) d = -1;
        if (d < bd) { bd = d; best = f; }
      }
      return best;
    }

    nearestMember(wx, wy, r) {
      let best = null, bd = r * r;
      this.b.grid.query(wx, wy, r, (m) => {
        const d = (m.x - wx) * (m.x - wx) + (m.y - wy) * (m.y - wy);
        if (d < bd) { bd = d; best = m; }
        return false;
      });
      return best;
    }

    enemyFormationAt(wx, wy) {
      let best = null, bd = 1e12;
      const cap = Math.max(60, 60 / this.scaleHere());   // must actually point AT the enemy
      for (const f of this.b.formations) {
        if (f.removed || f.army.isPlayer) continue;
        const c = f.centroid();
        const d = Math.hypot(wx - c.x, wy - c.y) - f.boundRadius;
        if (d < cap && d < bd) { bd = d; best = f; }
      }
      return best;
    }

    // ---------------------------------------------------------------- pointer flow
    onDown(e) {
      if (e.target.closest && e.target.closest("[data-ui]")) return;
      if (!this.live()) return;
      this.pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
      if (this.pointers.size === 2) {           // second finger: pinch zoom
        const [a, b] = [...this.pointers.values()];
        this.pinch = { d: Math.hypot(a.x - b.x, a.y - b.y) };
        this.drag = null;
        return;
      }
      const sx = e.clientX, sy = e.clientY;
      if (e.button === 1) { this.orbit = { x: sx, y: sy }; e.preventDefault(); return; }
      const g = this.pick(sx, sy);
      if (e.button === 0) {
        const alt = e.altKey || e.shiftKey;
        const f = g && this.formationAt(g.x, g.y);
        if (!alt && f && f.army.isPlayer && this.phase === "deploy") {
          this.sel.formations = new Set([f]); this.sel.altMembers = null;
          this.drag = { mode: "deploy", f, sx0: sx, sy0: sy, active: false, pose: null };
        } else {
          this.drag = { mode: alt ? "alt" : "box", sx0: sx, sy0: sy, x1: sx, y1: sy, active: true };
        }
      } else if (e.button === 2) {
        this.drag = { mode: "place", g0: g, sx0: sx, sy0: sy, x1: sx, y1: sy, g1: g, active: true };
      }
    }

    onMove(e) {
      const p = this.pointers.get(e.pointerId);
      if (p) { p.x = e.clientX; p.y = e.clientY; }
      if (this.pinch && this.pointers.size >= 2) {
        const [a, b] = [...this.pointers.values()];
        const d = Math.hypot(a.x - b.x, a.y - b.y);
        if (this.pinch.d > 0 && d > 0) this.cam.zoom(this.pinch.d / d);
        this.pinch.d = d;
        return;
      }
      if (this.orbit) {
        this.cam.rotate((e.clientX - this.orbit.x) * 0.006);
        this.cam.tilt((e.clientY - this.orbit.y) * 0.006);
        this.orbit = { x: e.clientX, y: e.clientY };
        return;
      }
      const d = this.drag;
      if (!d) return;
      d.x1 = e.clientX; d.y1 = e.clientY;
      if (d.mode === "box" || d.mode === "alt") return;
      const g = this.pick(d.x1, d.y1);
      if (d.mode === "place") { d.g1 = g; return; }
      // deployment drag: the ghost follows the pointer, clamped into the zone
      d.active = d.active || Math.hypot(d.x1 - d.sx0, d.y1 - d.sy0) > 2;
      if (!d.active || !g) { d.pose = null; d.rect = null; return; }
      const pose = W.deployPose(this.b, d.f, g.x, g.y, d.f.facing, d.f.files);
      const sp = d.f.spacing, dep = sp * 1.5;
      d.pose = pose;
      d.rect = { ok: pose.ok, corners: W.rectCorners(pose.x, pose.y, pose.facing, pose.files * sp / 2, pose.ranks * dep / 2) };
    }

    onUp(e) {
      this.pointers.delete(e.pointerId);
      if (this.pointers.size < 2) this.pinch = null;
      if (this.orbit && e.button === 1) { this.orbit = null; return; }
      const d = this.drag;
      if (!d) return;
      this.drag = null;
      if (!this.live()) return;
      const dragLen = Math.hypot(d.x1 - d.sx0, d.y1 - d.sy0);
      if (d.mode === "place") {
        // right button: a front line (individual zoom in battle, any zoom while deploying), else move / attack
        const len = d.g0 && d.g1 ? Math.hypot(d.g1.x - d.g0.x, d.g1.y - d.g0.y) : 0;
        const fine = this.phase === "deploy" || this.individualLod();
        if (dragLen > 24 && len > 20 && fine) this.orderPlacement(d.g0, d.g1);
        else if (this.phase === "battle") {
          const g = d.g1 || this.pick(d.x1, d.y1);
          if (g) this.orderMoveAttack(g.x, g.y);
        } else this.g.hud.flash("deployment: drag a block with the left button, set its front with the right — Enter starts the battle");
        return;
      }
      if (e.button === 2) return;
      if (d.mode === "deploy") {
        if (!d.active) return;                       // a plain click: the block is selected, nothing moves
        if (d.pose && d.pose.ok) {
          d.f.deployAt(d.pose.x, d.pose.y, d.pose.facing, d.pose.files);
          this.g.hud.flash(d.f.name + " deployed");
        } else this.g.hud.flash(d.pose ? "cannot deploy there: " + d.pose.reason : "cannot deploy there");
        return;
      }
      if (d.mode === "alt") {
        if (dragLen > 6) this.altSelect(d); else this.clickSelect(d.sx0, d.sy0);
      } else {
        if (dragLen > 6) this.boxSelect(d); else this.clickSelect(d.sx0, d.sy0);
      }
    }

    individualLod() {
      for (const f of this.sel.formations) return this.g.r.band(f) === 0;
      return false;
    }

    // a screen rectangle, tested against the projected soldiers
    membersInBox(x0, y0, x1, y1) {
      const lox = Math.min(x0, x1), hix = Math.max(x0, x1), loy = Math.min(y0, y1), hiy = Math.max(y0, y1);
      const out = [];
      const cam = this.cam, at = this.g.r.hm.at;
      for (const m of this.b.members) {
        if (m.dead) continue;
        const p = cam.project(m.x, m.y, at(m.x, m.y) + 5);
        if (p.ok && p.x >= lox && p.x <= hix && p.y >= loy && p.y <= hiy) out.push(m);
      }
      return out;
    }

    boxSelect(d) {
      const members = this.membersInBox(d.sx0, d.sy0, d.x1, d.y1);
      const set = new Set();
      for (const m of members) if (m.f.army.isPlayer) set.add(m.f);
      for (const f of set) if (f.removed || f.army.isPlayer === false) set.delete(f);
      this.sel.formations = set;
      this.sel.altMembers = null;
      this.g.hud.flash("selected " + set.size + (set.size === 1 ? " formation" : " formations"));
    }

    altSelect(d) {
      // drill down to members; only works if the formation renders as multiple sprites here
      const members = this.membersInBox(d.sx0, d.sy0, d.x1, d.y1);
      const byForm = new Map();
      for (const m of members) {
        if (m.f.army.isPlayer === false) continue;
        if (!byForm.has(m.f)) byForm.set(m.f, []);
        byForm.get(m.f).push(m);
      }
      const chosen = new Set();
      for (const [f, list] of byForm) {
        const band = this.g.r.band(f);
        if (band === 2) continue;   // single sprite: no cutting
        if (band === 1) {
          // cohort granularity: whole cohorts only
          const n = f.members.length;
          const cCount = Math.max(1, Math.ceil(n / C.COHORT_SIZE));
          const chunk = Math.ceil(n / cCount);
          const cohSet = new Set(list.map((m) => (m.slot / chunk) | 0));
          for (const ci of cohSet) {
            const lo = ci * chunk, hi = Math.min(n, lo + chunk);
            for (let i = lo; i < hi; i++) chosen.add(f.members[i]);
          }
        } else {
          for (const m of list) chosen.add(m);
        }
      }
      if (chosen.size) {
        this.sel.altMembers = chosen;
        this.sel.formations = new Set();
        this.g.hud.flash("split-select: " + chosen.size + " soldiers — give an order to detach");
      } else this.g.hud.flash("nothing selectable here");
    }

    clickSelect(sx, sy) {
      const g = this.pick(sx, sy);
      if (!g) return;
      const f = this.formationAt(g.x, g.y);
      if (f && f.army.isPlayer) {
        this.sel.formations = new Set([f]);
        this.sel.altMembers = null;
      } else if (!f) this.clearSelection();
    }

    // ---------------------------------------------------------------- orders
    applyOrder(fns, order) {
      for (const f of fns) {
        if (f.removed || f.state === "routing") continue;
        order(f);
      }
    }

    orderMoveAttack(wx, wy) {
      const enemy = this.enemyFormationAt(wx, wy);
      if (enemy && this.sel.formations.size) {
        this.applyOrder(this.sel.formations, (f) => f.orderAttack(enemy));
        this.g.hud.flash("attack: " + enemy.name);
        return;
      }
      if (this.sel.altMembers && this.sel.altMembers.size) {
        // split off and order the new formation
        const byForm = new Map();
        for (const m of this.sel.altMembers) {
          if (!m) continue;
          if (!byForm.has(m.f)) byForm.set(m.f, []);
          byForm.get(m.f).push(m);
        }
        const newFns = [];
        for (const [f, list] of byForm) {
          const nf = this.b.split(f, list);
          if (nf) {
            nf.orderMove(wx, wy);
            newFns.push(nf);
          }
        }
        this.sel.altMembers = null;
        this.sel.formations = new Set(newFns);
        this.g.hud.flash("detached " + newFns.length + " new formations");
        return;
      }
      if (this.sel.formations.size) {
        // a plain move keeps the block as it is: same files, same slots, no re-dealing
        this.applyOrder(this.sel.formations, (f) => f.orderMove(wx, wy));
        this.g.hud.flash("move");
      }
    }

    orderPlacement(g0, g1) {
      // the drag defines the FRONT line: start -> end; facing perpendicular; destination centred
      const len = Math.hypot(g1.x - g0.x, g1.y - g0.y);
      if (len < 1) return;
      const dirx = (g1.x - g0.x) / len, diry = (g1.y - g0.y) / len;
      const facing = Math.atan2(dirx, -diry);   // perpendicular; drag left -> right = face "up" (north)
      if (this.sel.altMembers && this.sel.altMembers.size) {
        // split + place
        const byForm = new Map();
        for (const m of this.sel.altMembers) {
          if (!byForm.has(m.f)) byForm.set(m.f, []);
          byForm.get(m.f).push(m);
        }
        const newFns = [];
        for (const [f, list] of byForm) {
          const nf = this.b.split(f, list);
          if (nf) newFns.push(nf);
        }
        this.sel.altMembers = null;
        this.sel.formations = new Set(newFns);
      }
      if (!this.sel.formations.size) return;
      const deploying = this.phase === "deploy";
      let refused = "";
      this.applyOrder(this.sel.formations, (f) => {
        const n = f.members.length;
        const sp = U.TYPES[f.type].spacing;
        const files = clamp(Math.round(len / sp), 1, n);
        const ranks = Math.ceil(n / files);
        const depth = sp * 1.5;
        const mx = (g0.x + g1.x) / 2, my = (g0.y + g1.y) / 2;
        // anchor so the FRONT RANK lies on the drag line; the drag is the one order that sets files
        const px = mx - Math.cos(facing) * ((ranks - 1) * depth) / 2, py = my - Math.sin(facing) * ((ranks - 1) * depth) / 2;
        if (deploying) {
          // during deployment the block is set down at once, inside the zone, on legal ground
          const pose = W.deployPose(this.b, f, px, py, facing, files);
          if (pose.ok) f.deployAt(pose.x, pose.y, pose.facing, pose.files);
          else refused = pose.reason;
        } else f.orderPlace({ x: px, y: py }, facing, files);
      });
      this.g.hud.flash(refused ? "cannot place there: " + refused : "formation placed — " + Math.round(len) + " px frontage");
    }

    mergeSelected() {
      const fns = [...this.sel.formations].filter((f) => f && !f.removed && f.army.isPlayer);
      if (fns.length < 2) { this.g.hud.flash("select 2+ formations to merge (G)"); return; }
      const nf = this.b.merge(fns);
      if (nf) {
        this.sel.formations = new Set([nf]);
        this.sel.altMembers = null;
        this.g.hud.flash("merged into: " + nf.name);
      }
    }

    centerSelection() {
      let cx = 0, cy = 0, n = 0;
      for (const f of this.sel.formations) { cx += f.anchor.x; cy += f.anchor.y; n++; }
      if (!n && this.sel.altMembers) {
        for (const m of this.sel.altMembers) { cx += m.x; cy += m.y; n++; }
      }
      if (!n) for (const f of this.b.armies[0].formations) { if (!f.removed) { cx += f.anchor.x; cy += f.anchor.y; n++; } }
      if (!n) return;
      this.cam.tx = cx / n; this.cam.ty = cy / n;
      this.cam.clampTarget();
      this.cam.update();
    }

    pruneSelection() {
      for (const f of [...this.sel.formations]) {
        if (!f || f.removed || f.members.length === 0) this.sel.formations.delete(f);
      }
      if (this.sel.altMembers) {
        for (const m of [...this.sel.altMembers]) {
          if (!m || m.dead || m.f.removed) this.sel.altMembers.delete(m);
        }
        if (this.sel.altMembers.size === 0) this.sel.altMembers = null;
      }
    }
  }

  U.InputController = InputController;
  U.HELP = HELP;
})();

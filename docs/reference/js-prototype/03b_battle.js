// 03b_battle.js — Army, Battle: movement, combat, charges, morale events, AI, merge/split
(function () {
  const U = (globalThis.URTS = globalThis.URTS || {});
  const { clamp, lerp, dist, dist2 } = U.util;
  const C = U.CONFIG;

  const normAngle = (a) => { a = a % (Math.PI * 2); if (a > Math.PI) a -= Math.PI * 2; if (a < -Math.PI) a += Math.PI * 2; return a; };
  const DX = [1, -1, 0, 0, 1, 1, -1, -1], DY = [0, 0, 1, -1, 1, -1, 1, -1];   // A* neighbour offsets (orthogonal, then diagonal)
  const STEP = [1, 1, 1, 1, Math.SQRT2, Math.SQRT2, Math.SQRT2, Math.SQRT2];
  const MAX_BODY_R = Math.max(...Object.values(U.TYPES).map((t) => t.spacing)) * C.BODY_K;

  // Deployment: every block starts fully on the field and clear of its neighbours.
  // A chess muster (the scenarios' `men` field) stands in two ranks: the back rank of
  // pieces nearest its map edge, the 8 pawn cohorts ahead of it; each cohort gets an
  // equal slice of its rank's frontage, so the rank always fits the field.  A short
  // custom list (the test harness) stands in one column as before.  Returns both
  // armies' blocks and the depth of the deployment zone (px), which the terrain
  // generator keeps free of water and rock.
  function deployLayout(scenario, W, H) {
    const GAP = 48, COL_GAP = 90, MARGIN = 60;
    const lists = scenario.red ? scenario : U.chessSides(scenario.men);
    const side = (list, dir) => {
      const twoRanks = list.length > 8;
      const perRank = twoRanks ? Math.ceil(list.length / 2) : list.length;
      const share = (H - 2 * MARGIN - (perRank - 1) * GAP) / perRank;
      const blocks = list.map(([key, n, name], i) => {
        const t = U.TYPES[key];
        const files = clamp(Math.floor(share / t.spacing), 1, n);
        const ranks = Math.ceil(n / files);
        // bishops step back out of the melee line, cavalry a little ahead of it
        const off = t.projectile ? -60 : (t.cavalry ? 40 : 0);
        return { key, n, name, files, off,
                 front: (files - 1) * t.spacing, deep: ranks * t.spacing * 1.5,
                 col: twoRanks ? (i < perRank ? 1 : 0) : 0 };
      });
      // stack each rank along the field, centred, frontage + GAP per block
      for (let c = 0; c < 2; c++) {
        const stack = blocks.filter((b) => b.col === c);
        if (!stack.length) continue;
        let used = 0;
        for (const b of stack) { b.top = used; used += b.front + GAP; }
        const height = used - GAP;
        for (const b of stack) b.y = (H - height) / 2 + b.top + b.front / 2;
      }
      // where each rank stands, from the rear one forward: nothing nearer than
      // MARGIN to the map edge, COL_GAP of open ground between the ranks
      const nCol = twoRanks ? 2 : 1;
      const line = new Array(nCol).fill(0);
      for (let c = nCol - 1; c >= 0; c--) {
        const here = blocks.filter((b) => b.col === c);
        if (!here.length) continue;
        if (c === nCol - 1) line[c] = Math.max(MARGIN - Math.min(...here.map((b) => b.off - b.deep / 2)), nCol === 1 ? 420 : 0);
        else {
          const ahead = blocks.filter((b) => b.col === c + 1);
          const backMax = Math.max(...ahead.map((b) => b.off + b.deep / 2));
          const backMin = Math.min(...here.map((b) => b.off - b.deep / 2));   // rearmost pixel of this rank
          line[c] = line[c + 1] + backMax + COL_GAP - backMin;
        }
      }
      for (const b of blocks) {
        b.d = line[b.col] + b.off;          // distance from the army's map edge
        b.edge = b.d + b.deep / 2;          // foremost pixel of the block
        b.x = dir > 0 ? b.d : W - b.d;
        b.facing = dir > 0 ? 0 : Math.PI;
      }
      return blocks;
    };
    const red = side(lists.red, 1), blue = side(lists.blue, -1);
    let band = 540;
    for (const b of red.concat(blue)) band = Math.max(band, Math.ceil(b.edge));
    return { red, blue, band };
  }

  class Army {
    constructor(id, color, isPlayer) {
      this.id = id; this.color = color; this.isPlayer = isPlayer;
      this.formations = [];
      this.defeated = false;
    }
    memberCount() { let n = 0; for (const f of this.formations) n += f.members.length; return n; }
  }

  class Battle {
    constructor(scenario) {
      const { mulberry32 } = U.util;
      this.rng = mulberry32(scenario.seed);
      this.scenario = scenario;
      // the field is sized to the level (SCENARIOS[].map, in tiles); 75 x 50 by default
      this.cols = scenario.map ? scenario.map[0] : C.COLS;
      this.rows = scenario.map ? scenario.map[1] : C.ROWS;
      this.W = C.TILE * this.cols; this.H = C.TILE * this.rows;
      this.layout = deployLayout(scenario, this.W, this.H);
      this.tiles = U.genTerrain(this.rng, this.cols, this.rows, C.TILE, this.layout.band);
      this.clearance = U.buildClearance(this.tiles, this.cols, this.rows, C.TILE, C.CLEAR_MAX);
      // the field's border is a wall to a block: how far each tile's centre is from it
      this.border = new Float32Array(this.cols * this.rows);
      for (let r = 0; r < this.rows; r++) for (let c = 0; c < this.cols; c++)
        this.border[r * this.cols + c] = Math.min((c + 0.5) * C.TILE, this.W - (c + 0.5) * C.TILE,
          (r + 0.5) * C.TILE, this.H - (r + 0.5) * C.TILE);
      this._work = 0; this._planWork = 0; this._planTick = -1;   // route-search work (this tick / in all)
      this.armies = [new Army(0, C.RED, true), new Army(1, C.BLUE, false)];
      this.formations = [];
      this.members = [];
      this.projectiles = [];
      this.pendingDeaths = [];   // [victim, srcTypeKey]
      this.hooks = {};
      this.time = 0; this.tick = 0;
      this.winner = null;
      this.stats = { fires: 0, kills: 0, routs: 0 };
      this.grid = new U.SpatialGrid(-40, -40, this.W + 40, this.H + 40, 32);
      this.spawn(scenario);
    }

    hook(name, ...args) { const hs = this.hooks[name]; if (hs) for (const h of hs) h(...args); }
    on(name, fn) { (this.hooks[name] = this.hooks[name] || []).push(fn); }

    tileAt(x, y) {
      const c = clamp((x / C.TILE) | 0, 0, this.cols - 1);
      const r = clamp((y / C.TILE) | 0, 0, this.rows - 1);
      return this.tiles[r * this.cols + c];
    }
    passable(x, y) { return U.TERRAIN[this.tileAt(x, y)].pass; }
    terrainSpeedAt(x, y) { return U.TERRAIN[this.tileAt(x, y)].speed; }
    onHill(x, y) { return this.tileAt(x, y) === 2; }
    inForest(x, y) { return this.tileAt(x, y) === 1; }

    // px of free space to the nearest obstacle (saturates at CLEAR_MAX)
    clearanceAt(x, y) {
      const c = clamp((x / C.TILE) | 0, 0, this.cols - 1);
      const r = clamp((y / C.TILE) | 0, 0, this.rows - 1);
      return this.clearance[r * this.cols + c];
    }

    // nearest point to (x,y) with at least `need` px of clearance (spiral over tiles)
    nearestClearPoint(x, y, need) {
      const ts = C.TILE, cols = this.cols, rows = this.rows;
      const c0 = clamp((x / ts) | 0, 0, cols - 1);
      const r0 = clamp((y / ts) | 0, 0, rows - 1);
      if (this.clearanceAt(x, y) >= need) return { x, y };
      for (let rad = 1; rad <= 12; rad++) {
        let bx = null, by = null, bd = 1e12;
        for (let dc = -rad; dc <= rad; dc++) {
          for (let dr = -rad; dr <= rad; dr++) {
            if (Math.max(Math.abs(dc), Math.abs(dr)) !== rad) continue;   // ring only
            const c = c0 + dc, r = r0 + dr;
            if (c < 0 || c >= cols || r < 0 || r >= rows) continue;
            if (this.clearance[r * cols + c] < need) continue;
            const px = (c + 0.5) * ts, py = (r + 0.5) * ts;
            const dd = dist2(x, y, px, py);
            if (dd < bd) { bd = dd; bx = px; by = py; }
          }
        }
        if (bx !== null) return { x: bx, y: by };
      }
      return { x, y };
    }

    // ---------- spawning ----------
    spawn(scenario) {
      const L = this.layout;
      const deploy = (army, blocks) => {
        for (let i = 0; i < blocks.length; i++) {
          const k = blocks[i].key, n = blocks[i].n, x = blocks[i].x, y = blocks[i].y;
          const f = new U.Formation(army, x, y, blocks[i].facing, blocks[i].name || U.util.makeName(this.rng), this.rng);
          f.battle = this;
          const members = [];
          for (let j = 0; j < n; j++) {
            const m = new U.Member(k, x, y);
            m.f = f;
            members.push(m);
            this.members.push(m);
          }
          f.adoptMembers(members);
          f.morale = f.moraleBase; f.initialCount = n;
          // the muster frontage is the cohort's own: keep it through moves and casualties
          if (blocks[i].files) {
            f.files = Math.min(blocks[i].files, n);
            f.filesOrdered = true;
            f.recomputeStats();
            f.assignSlotsNearest();
            // the slots are indexed on the new frontage: lay them out on it too,
            // or the men are mustered on the auto shape and shuffle at the first tick
            f.computeSlots();
          }
          // deploy directly into ranks, not stacked on the anchor
          for (const m of members) { m.x = f.slots[m.slot].x; m.y = f.slots[m.slot].y; }
          army.formations.push(f);
          this.formations.push(f);
        }
      };
      deploy(this.armies[0], L.red);
      deploy(this.armies[1], L.blue);
    }

    nearestEnemyFormation(f) {
      let best = null, bd = 1e12;
      for (const o of this.formations) {
        if (o.army === f.army || o.removed || o.members.length === 0) continue;
        const d = dist2(f.anchor.x, f.anchor.y, o.anchor.x, o.anchor.y);
        if (d < bd) { bd = d; best = o; }
      }
      return best;
    }

    // ---------- merge / split ----------
    merge(list) {
      list = list.filter((f) => !f.removed && f.state !== "routing" && f.members.length > 0);
      if (list.length < 2) return null;
      list.sort((a, b) => b.members.length - a.members.length);
      const a = list[0], b = list[1];
      const similar = (a.members.length - b.members.length) <= a.members.length * 0.10;
      let cx = 0, cy = 0, n = 0, msum = 0;
      for (const f of list) for (const m of f.members) { cx += m.x; cy += m.y; n++; }
      for (const f of list) msum += f.morale * f.members.length;
      const members = [];
      for (const f of list) for (const m of f.members) members.push(m);
      const nf = new U.Formation(a.army, cx / n, cy / n, a.facing,
        similar ? U.util.makeName(this.rng) : a.name, this.rng);
      nf.battle = this;
      nf.adoptMembers(members);
      nf.morale = msum / n;
      nf.shock = 0.15;
      for (const f of list) this.removeFormation(f, true);
      this.formations.push(nf); nf.army.formations.push(nf);
      this.hook("onMerge", nf);
      return nf;
    }

    split(f, chosen) {
      if (f.removed || f.state === "routing") return null;
      const set = new Set(chosen);
      const keep = [], leave = [];
      for (const m of f.members) (set.has(m) ? leave : keep).push(m);
      if (!leave.length || !keep.length) return null;
      let cx = 0, cy = 0;
      for (const m of leave) { cx += m.x; cy += m.y; }
      const nf = new U.Formation(f.army, cx / leave.length, cy / leave.length, f.facing, U.util.makeName(this.rng), this.rng);
      nf.battle = this;
      nf.adoptMembers(leave);
      nf.shock = 0.1;
      // parent keeps its slot lattice: surviving members keep slots, vacated ones reopen
      f.freeSlots.length = 0;
      const occupied = new Set(keep.map((m) => m.slot));
      for (let i = 0; i < f.slotCount; i++) if (!occupied.has(i)) f.freeSlots.push(i);
      f.members = keep;
      f.recomputeStats(); f.dirty = true;
      this.formations.push(nf); nf.army.formations.push(nf);
      this.hook("onSplit", nf);
      return nf;
    }

    removeFormation(f, keepMembers) {
      f.removed = true;
      const i = this.formations.indexOf(f); if (i >= 0) this.formations.splice(i, 1);
      const j = f.army.formations.indexOf(f); if (j >= 0) f.army.formations.splice(j, 1);
      this.hook("onFormationGone", f);
    }

    // ---------- fallen generals ----------
    // When the king or the queen is lost — routed, or cut down to a man — the whole
    // army feels it at once: an army-wide morale hit and a spell of shock.  Fires
    // once per general, whichever way the loss happens.
    generalFallen(f) {
      if (f.fallenFired || f.removed || !U.TYPES[f.type] || !U.TYPES[f.type].general) return;
      f.fallenFired = true;
      const loss = f.type === "king" ? C.GENERAL_FALL : Math.round(C.GENERAL_FALL * 0.6);
      for (const o of f.army.formations) {
        if (o === f || o.state === "routing" || o.members.length === 0) continue;
        o.morale = Math.max(0, o.morale - loss);
        o.shock = Math.min(0.6, o.shock + 0.2);
        o.deathT = 0;                       // the rally clock restarts too
        if (o.morale < U.CONFIG.ROUTE_AT) o.setRouting(this);
      }
      this.hook("onGeneralLost", f, loss);
    }

    // ---------- main fixed-step update ----------
    update(dt) {
      this.time += dt; this.tick++;
      const forms = this.formations;

      // AI (blue) every 2s, staggered per formation
      if ((this.tick % 60) === 0) this.updateAI();

      // 0. traffic between friendly blocks: lanes held open, right of way
      if (this.tick % 5 === 0) this.updateTraffic(dt);

      // 1. formation anchors, slots
      for (const f of forms) if (!f.removed) f.updateAnchor(dt, this);

      // 2. rebuild spatial grid
      this.grid.clear();
      for (let i = 0; i < this.members.length; i++) this.grid.insert(this.members[i]);
      for (const f of forms) f.chargingCount = 0;

      // 3. charging decisions + movement (each man steers toward where he should be)
      for (let i = 0; i < this.members.length; i++) {
        const m = this.members[i];
        if (m.dead) continue;
        if (m.charging) this.updateTrample(m, dt);
        else { this.tryStartCharge(m); this.moveMember(m, dt); }
        // stamina & flash timers — a man pays for the ground he covers at a
        // hurry, not for the march: at the old rate per px walked a column
        // arrived from across the field blown, its men too slow to keep up with
        // their own block
        if (!m.charging) {
          if (m.moved) {
            const hurry = Math.max(0, Math.hypot(m.vx, m.vy) - m.t.speed * C.WALK_ANCHOR);
            m.stamina = Math.max(0, m.stamina - (m.f.state === "routing" ? 0.05 : hurry * C.STAMINA_PER_PX) * dt);
          } else m.stamina = Math.min(1, m.stamina + 0.06 * dt);
        }
        if (m.flashT > 0) m.flashT -= dt;
      }

      // 3b. hard collisions on the positions everyone has just moved to
      this.grid.clear();
      for (let i = 0; i < this.members.length; i++) this.grid.insert(this.members[i]);
      this.resolveContacts();

      // 4. target acquisition + attacks
      for (let i = 0; i < this.members.length; i++) {
        const m = this.members[i];
        if (m.dead || m.charging) continue;
        m.cd -= dt;
        // target hygiene: drop unreachable / long-stale targets so acquisition can re-run
        if (m.target) {
          const dd2 = dist2(m.x, m.y, m.target.x, m.target.y);
          if (m.t.melee) {
            if (dd2 > 260 * 260) m.target = null;
          } else {
            const rr = m.t.range * (this.onHill(m.x, m.y) ? 1.15 : 1) * 1.3;
            if (dd2 > rr * rr) m.target = null;
          }
          if (m.target && (this.tick + m.acquireOff) % 30 === 0) {
            const better = this.acquire(m);
            if (better && better !== m.target) m.target = better;
          }
        }
        if (!m.target && (this.tick + m.acquireOff) % 8 === 0) m.target = this.acquire(m);
        if (m.target && (m.target.dead || m.target.f.removed)) { m.target = null; continue; }
        if (m.cd <= 0 && m.target) {
          const d = Math.sqrt(dist2(m.x, m.y, m.target.x, m.target.y));
          if (m.t.melee) {
            if (d <= m.t.range) this.meleeAttack(m, m.target);
          } else {
            const rng = m.t.range * (this.onHill(m.x, m.y) ? 1.15 : 1);
            if (d <= rng) this.fireArrow(m, m.target, d, rng);
            else if (d > rng * 1.3) m.target = null;
          }
        }
      }

      // 5. projectiles
      for (let i = this.projectiles.length - 1; i >= 0; i--) {
        const p = this.projectiles[i];
        p.x += p.vx * dt; p.y += p.vy * dt; p.ttl -= dt;
        if (p.ttl <= 0) {
          const t = p.target;
          // generous impact tolerance: fast/moving targets drift during flight
          if (p.hit && t && !t.dead && !t.f.removed &&
              Math.sqrt(dist2(p.x, p.y, t.x, t.y)) < t.t.spacing * 2.2 + 25) {
            this.damage(t, p.dmg * (t.f.state === "routing" ? 1.5 : 1), p.src);
          }
          this.hook("onProjectileDone", p);
          this.projectiles.splice(i, 1);
        }
      }

      // 6. deaths cleanup
      for (let i = this.members.length - 1; i >= 0; i--) {
        const m = this.members[i];
        if (!m.dead) continue;
        const f = m.f;
        if (!m.fled) {
          this.pendingDeaths.push(m);
          this.hook("onCorpse", m);
        } else this.hook("onFled", m);
        // remove from formation WITHOUT swap (slot indices must stay stable);
        // the vacated slot reopens for compaction to fill later
        const fi = f.members.indexOf(m);
        if (fi >= 0) f.members.splice(fi, 1);
        if (m.slot >= 0 && m.slot < f.slotCount) {
          f.freeSlots.push(m.slot);
          if (f.freeSlots.length > 64) f.freeSlots.sort((a, b) => a - b);
        }
        m.slot = -1;
        f.dirty = true;
        // remove from battle
        this.members[i] = this.members[this.members.length - 1];
        this.members.pop();
      }
      this.pendingDeaths.length = 0;

      // 6b. inspiration: a steady general (king or queen) steadies the cohorts around
      // it — stats only, never morale.  Recomputed twice a second; few generals exist.
      if ((this.tick % 15) === 0) {
        const gens = [];
        for (const g of forms) {
          if (!g.removed && g.members.length > 0 && U.TYPES[g.type] && U.TYPES[g.type].general) gens.push(g);
        }
        for (const f of forms) {
          if (f.removed || f.members.length === 0) { f.inspired = false; continue; }
          let on = false;
          for (const g of gens) {
            if (g === f || g.army !== f.army || g.state !== "steady") continue;
            if (dist(f.anchor.x, f.anchor.y, g.anchor.x, g.anchor.y) <= C.INSPIRE_RADIUS) { on = true; break; }
          }
          f.inspired = on;
        }
      }

      // 7. formation-level systems (staggered every 2nd tick per formation)
      for (const f of forms) {
        if (f.removed || f.members.length === 0) continue;
        if ((this.tick + f.id) % 2 === 0) {
          f.updateCohesion(dt * 2, this);
          f.updateMorale(dt * 2, this);
        }
        if (f.dirty && this.time - (f.statsT || -9) > 0.5) {
          f.recomputeStats(); f.dirty = false; f.statsT = this.time;
        }
      }

      // 8. prune empty formations + victory
      for (let i = forms.length - 1; i >= 0; i--) {
        const f = forms[i];
        if (f.members.length === 0) {
          if (U.TYPES[f.type] && U.TYPES[f.type].general) this.generalFallen(f);
          this.removeFormation(f, false);
        }
      }
      if ((this.tick % 30) === 0 && this.winner === null) {
        const a0 = this.armies[0].formations.length === 0;
        const a1 = this.armies[1].formations.length === 0;
        if (a0 && a1) this.winner = -1;
        else if (a0) this.winner = 1;
        else if (a1) this.winner = 0;
        if (this.winner !== null) this.hook("onVictory", this.winner);
      }
    }

    // ---------- AI (blue army) ----------
    updateAI() {
      const blue = this.armies[1];
      const red = this.armies[0];
      for (const f of blue.formations) {
        if (f.removed || f.state === "routing" || f.members.length === 0) continue;
        if (f.attackTarget && !f.attackTarget.removed && f.attackTarget.members.length > 0) continue;
        const isCav = U.TYPES[f.type].cavalry;
        const isArcher = !U.TYPES[f.type].melee;
        let target = null, bd = 1e12;
        for (const ef of red.formations) {
          if (ef.removed || ef.members.length === 0) continue;
          let d = dist2(f.anchor.x, f.anchor.y, ef.anchor.x, ef.anchor.y);
          if (isCav && !U.TYPES[ef.type].melee && d < 800 * 800) d *= 0.3; // prefer archers
          if (d < bd) { bd = d; target = ef; }
        }
        if (!target) continue;
        // the king and queen hold the rear: they join only when the fight comes to them
        if (U.TYPES[f.type].general && bd > 520 * 520) { if (f.dest) f.dest = null; continue; }
        const d = Math.sqrt(bd);
        if (isArcher) {
          // skirmish: close to shooting distance, then stand and shoot
          if (d > 200) {
            const k = (d - 190) / d;
            f.orderMove(f.anchor.x + (target.anchor.x - f.anchor.x) * k, f.anchor.y + (target.anchor.y - f.anchor.y) * k);
          } else if (f.dest) f.dest = null;
        } else {
          f.orderAttack(target);
        }
      }
    }

    // ---------- member movement & steering ----------
    tryStartCharge(m) {
      const t = m.t, f = m.f;
      if (!t.cavalry || f.state === "routing") return;
      if (!f.attackTarget || f.attackTarget.removed || f.attackTarget.members.length === 0) return;
      if ((this.tick + m.id) % 8 !== 0) return;   // staggered trigger checks
      // a rider charges when there is an enemy body within reach of a short gallop —
      // not from across the field (start / stop / start again on every check)
      let best = null, bd = C.CHARGE_RANGE * C.CHARGE_RANGE;
      this.grid.query(m.x, m.y, C.CHARGE_RANGE, (o) => {
        if (o.f.army === f.army || o.dead) return false;
        const dd = dist2(m.x, m.y, o.x, o.y);
        if (dd < bd) { bd = dd; best = o; }
        return false;
      });
      if (!best) return;
      m.charging = true;
      m.chargeDist = 0;
      m.chargeSpd = t.speed * C.CHARGE_SPEED;
      const dl = Math.sqrt(bd) || 1;
      m.chargeDirX = (best.x - m.x) / dl;
      m.chargeDirY = (best.y - m.y) / dl;
      m.target = best;
      this.hook("onChargeStart", m);
    }

    updateTrample(m, dt) {
      const t = m.t, f = m.f;
      m.chargeDist += Math.hypot(m.vx, m.vy) * dt;
      m.stamina = Math.max(0, m.stamina - 0.09 * dt);
      m.pushT = Math.max(0, m.pushT - dt);
      m.pressureT = Math.max(0, m.pressureT - dt);
      f.chargingCount++;
      // momentum is a state, not a velocity order: the collision pass takes it away
      // again when the rider runs into a body that will not move
      const cvx = m.chargeDirX * m.chargeSpd, cvy = m.chargeDirY * m.chargeSpd;
      m.dvx = cvx; m.dvy = cvy;
      const k = Math.min(1, dt * 10);
      m.vx += (cvx - m.vx) * k; m.vy += (cvy - m.vy) * k;
      m.moved = true;
      {
        const slot = m.slot >= 0 && m.slot < f.slots.length ? f.slots[m.slot] : null;
        m.dev = slot ? Math.sqrt(dist2(m.x, m.y, slot.x, slot.y)) : 0;
      }
      // impact: a rider still at charge speed strikes the body he runs into.  Each
      // strike costs a quarter of his speed, so a charge lands one or two blows and
      // is then over — a rider leaning on a rank is an ordinary melee fight.
      m.cd -= dt;
      if (m.cd <= 0 && m.chargeSpd > t.speed * C.CHARGE_IMPACT) {
        const mom = clamp(m.chargeDist / 260, 0, 1);
        let victim = null, bd = (t.range * 0.9) * (t.range * 0.9);
        this.grid.query(m.x, m.y, t.range * 0.9, (o) => {
          if (o.f.army === f.army || o.dead) return false;
          // only enemies roughly in the path of the charge
          const tox = o.x - m.x, toy = o.y - m.y;
          const tl = Math.sqrt(tox * tox + toy * toy) || 1;
          if ((tox / tl) * m.chargeDirX + (toy / tl) * m.chargeDirY < 0.2) return false;
          const dd = tox * tox + toy * toy;
          if (dd < bd) { bd = dd; victim = o; }
          return false;
        });
        if (victim) {
          const bonus = Math.floor(mom * (t.weight * 2 - 1));
          const acc = clamp(t.acc + 0.2, C.MIN_ACC, C.MAX_ACC);
          m.cd = 0.6;
          m.chargeSpd *= 0.75;               // the blow costs momentum
          if (this.rng() < acc) {
            this.damage(victim, (t.dmg + bonus) * (victim.f.state === "routing" ? 1.5 : 1), m);
            victim.f.shock = Math.min(0.6, victim.f.shock + 0.05);
            victim.f.morale -= 1.2;
            this.hook("onTrample", m, victim);
          }
          if (victim.f.morale < C.ROUTE_AT && victim.f.state !== "routing") victim.f.setRouting(this);
        } else {
          m.cd = 0.15;
        }
      }
      // charge ends: out of momentum, or nobody left within a short gallop
      let enemyNear = true;
      if ((this.tick + m.id) % 10 === 0) {
        enemyNear = false;
        this.grid.query(m.x, m.y, C.CHARGE_RANGE, (o) => { if (o.f.army !== f.army) { enemyNear = true; return true; } return false; });
      }
      if (m.chargeSpd < t.speed * 0.5 || !enemyNear) {
        m.charging = false;
        this.hook("onChargeEnd", m);
      }
      // integrate with obstacle slide
      this.integrate(m, dt);
    }

    moveMember(m, dt) {
      const t = m.t, f = m.f;
      m.pushT = Math.max(0, m.pushT - dt);
      m.pressureT = Math.max(0, m.pressureT - dt);
      let tx, ty, vmax = t.speed, stand = 0;   // stand: stop this far short of the target
      let keepSlot = null;                     // the place he keeps, when the target is his place
      if (f.state === "routing") {
        tx = m.x + (f.routX || 1) * 320;
        ty = m.y + (f.routY || 0) * 320;
        vmax = t.speed * (0.7 + 0.3 * m.stamina);
        m.dev = 0;
      } else {
        const slot = m.slot >= 0 && m.slot < f.slots.length ? f.slots[m.slot] : null;
        tx = slot ? slot.x : f.anchor.x;
        ty = slot ? slot.y : f.anchor.y;
        const sdx = tx - m.x, sdy = ty - m.y;
        const dev = Math.sqrt(sdx * sdx + sdy * sdy);
        m.dev = dev;
        m.devFore = Math.abs(sdx * Math.cos(f.facing) + sdy * Math.sin(f.facing));   // the part along the body's facing
        if (m.detouring > 0) m.detouring -= dt;
        // STRAGGLER DETOUR (0 A.D.: members path independently toward their offset).
        // A man cut off from his place rejoins by a walkable route: straight to the
        // body if that is open, else along the body's own route, else a shared path.
        if (slot && dev > t.spacing * 3 && !this.lineWalkable(m.x, m.y, tx, ty, 0)) {
          if (this.lineWalkable(m.x, m.y, f.anchor.x, f.anchor.y, 0)) {
            tx = f.anchor.x; ty = f.anchor.y;
          } else {
            const wp = (f.path && f.pathIdx < f.path.length) ? f.path[f.pathIdx] : null;
            if (wp && this.lineWalkable(m.x, m.y, wp.x, wp.y, 0)) {
              tx = wp.x; ty = wp.y;
            } else {
              // one shared path per formation, rebuilt at most twice a second (15k men must not each path)
              if (!f._stragglerPathT || this.time - f._stragglerPathT > 0.5) {
                f._stragglerPath = this.buildPath(m.x, m.y, f.anchor.x, f.anchor.y, 0);
                f._stragglerPathT = this.time;
              }
              const p = f._stragglerPath;
              if (p && p.length) {
                let k = 0;
                while (k < p.length - 1 && Math.hypot(p[k].x - m.x, p[k].y - m.y) < 24) k++;
                tx = p[k].x; ty = p[k].y;
              }
            }
          }
          m.detouring = 0.5;
        }
        // a man behind his place may jog — never sprint — to catch up
        vmax = t.speed * (1 + (C.HURRY_MAX - 1) * clamp((dev / t.spacing - 1) / 3, 0, 1));
        // melee men step at a target within reach of their place (the body advances as one).
        // The same reach for attackers and defenders: two ranks of a block fight, not three.
        if (slot && m.target && t.melee) {
          const maxEng = t.spacing * (f.flankContactT > 0 ? 4.5 : C.ENGAGE_SPACINGS);
          const dT = Math.sqrt(dist2(m.x, m.y, m.target.x, m.target.y));
          const dST = Math.sqrt(dist2(tx, ty, m.target.x, m.target.y));
          if (dT <= maxEng + dev && dST <= maxEng + t.spacing) {
            tx = m.target.x; ty = m.target.y;
            stand = m.r + m.target.r;     // close to arm's length, not into the man
            vmax = t.speed * 1.1;
          }
        }
        keepSlot = slot && tx === slot.x && ty === slot.y ? slot : null;
      }
      const dx = tx - m.x, dy = ty - m.y;
      const d = Math.sqrt(dx * dx + dy * dy);
      // his place moves with the body: a man keeps step with it.  The place's own
      // motion is his base pace; the approach below corrects what is left of his
      // miss.  (Aiming at a moving place alone, every man trails it by pace / gain:
      // half a spacing for infantry, near one for horse.)
      const terr = this.terrainSpeedAt(m.x, m.y);
      const lim = vmax * terr * (m.stamina < 0.15 ? 0.75 : 1);
      let dvx = keepSlot && keepSlot.vx ? keepSlot.vx : 0, dvy = keepSlot && keepSlot.vy ? keepSlot.vy : 0;
      if (d - stand > C.ARRIVE_DEAD) {
        // approach speed proportional to what is left to cover: no overshoot, no fidget
        let sp = Math.min(lim, (d - stand) * C.ARRIVE_GAIN);
        let ang = Math.atan2(dy, dx);
        const a0 = ang;
        // look ahead: where the ground has no room for the body, bend around it
        const look = 10 + sp * 0.3;
        if (this.clearanceAt(m.x + Math.cos(a0) * look, m.y + Math.sin(a0) * look) < C.MEMBER_R) {
          if (m.avoidT > 0) m.avoidT -= dt; else m.avoidSide = 0;
          const sides = m.avoidSide ? [m.avoidSide, -m.avoidSide] : [1, -1];
          let found = false;
          for (let ring = 1; ring <= 5 && !found; ring++) {
            for (const s of sides) {
              const a = a0 + 0.35 * ring * s;
              if (this.clearanceAt(m.x + Math.cos(a) * look * 0.5, m.y + Math.sin(a) * look * 0.5) >= C.MEMBER_R &&
                  this.clearanceAt(m.x + Math.cos(a) * look, m.y + Math.sin(a) * look) >= C.MEMBER_R) {
                ang = a; m.avoidSide = s; m.avoidT = 0.7; found = true; break;
              }
            }
          }
          sp *= Math.max(0.5, Math.cos(ang - a0));
        } else if (m.avoidT > 0) m.avoidT -= dt; else m.avoidSide = 0;
        dvx += Math.cos(ang) * sp; dvy += Math.sin(ang) * sp;
      }
      // never faster than he can go: a place that outruns its man is caught up by the approach
      if (keepSlot) {
        const vl = Math.sqrt(dvx * dvx + dvy * dvy);
        if (vl > lim) { dvx *= lim / vl; dvy *= lim / vl; }
      }
      // step-aside from friendly traffic (set by the collision pass)
      if (m.sideT > 0) {
        const k = Math.min(1, m.sideT / 0.25);
        dvx += m.sideX * k; dvy += m.sideY * k;
        m.sideT -= dt;
        // a side-step bends a man's path; it never makes him faster than he can walk
        const lim = vmax * this.terrainSpeedAt(m.x, m.y);
        const vl = Math.sqrt(dvx * dvx + dvy * dvy);
        if (vl > lim) { dvx *= lim / vl; dvy *= lim / vl; }
      }
      m.dvx = dvx; m.dvy = dvy;
      // velocity changes at a bounded rate: brisk start, immediate stop, never a glide
      const ex = dvx - m.vx, ey = dvy - m.vy;
      const eT = Math.sqrt(ex * ex + ey * ey);
      const speeding = (dvx * dvx + dvy * dvy) > (m.vx * m.vx + m.vy * m.vy);
      const cap = t.speed * (speeding ? C.ACCEL : C.DECEL) * dt;
      if (eT <= cap) { m.vx = dvx; m.vy = dvy; }
      else { const k = cap / eT; m.vx += ex * k; m.vy += ey * k; }

      // ---- pocket escape: stragglers wedged against walls climb the clearance gradient ----
      // (last-ditch guard against concave-pocket stranding. NOTE: this never resets
      // stuckT itself — the 1s net-movement history is the sole judge of "escaped",
      // otherwise a 2px nudge + crowd push-back forms an infinite limit cycle.)
      // Only for a man the GROUND is holding up: one whose step the ground refused, or
      // whose way to his place runs through water or rock.  A man held up by his own
      // comrades on open ground is not in a pocket — nudged "toward clearer ground" he
      // would drift away from his place for good.
      m.wallT = Math.max(0, (m.wallT || 0) - dt);
      if (m.stuckT > 0.4 && (m.wallT > 0 || !this.lineWalkable(m.x, m.y, tx, ty, 0))) {
        const e = C.TILE;
        // gradient at increasing scales until a real slope is found
        let ex = 0, ey = 0;
        for (const scale of [1, 2, 4]) {
          const gx = this.clearanceAt(m.x + e * scale, m.y) - this.clearanceAt(m.x - e * scale, m.y);
          const gy = this.clearanceAt(m.x, m.y + e * scale) - this.clearanceAt(m.x, m.y - e * scale);
          const gl = Math.hypot(gx, gy);
          if (gl > 0.5) { ex = gx / gl; ey = gy / gl; break; }
        }
        let moved2 = false;
        const here = this.clearanceAt(m.x, m.y);
        if (ex || ey) {
          for (const spd of [70, 110, 160]) {
            const nx2 = m.x + ex * spd * dt;
            const ny2 = m.y + ey * spd * dt;
            const nc = this.clearanceAt(nx2, ny2);
            // only accept a step that lands on STRICTLY clearer ground —
            // inside a pocket the gradient can point at a wall, and accepting
            // a 2px wall-press counts as "moved" while achieving nothing
            if (nc > here || (nc >= C.MEMBER_R && nc >= here - 1 && this.clearanceAt((m.x + nx2) / 2, (m.y + ny2) / 2) > here)) {
              m.x = nx2; m.y = ny2;
              moved2 = true;
              break;
            }
          }
        }
        if (!moved2) {
          // plateau or boxed-in pocket: path (BFS) to the nearest point with real room.
          // A straight-line walk to it can be wall-blocked — pockets are concave.
          // One shared path per formation per second: stuck members cluster, and
          // per-member BFS at 15k members would melt the tick budget.
          const cacheOk = f._escPath && this.time < (f._escPathT || 0) + 1.0;
          if (!cacheOk) {
            const p = this.nearestClearPoint(m.x, m.y, Math.min(here + 16, C.CLEAR_MAX));
            f._escPath = this.buildPath(m.x, m.y, p.x, p.y, 0);
            f._escPathT = this.time;
          }
          const esc = f._escPath;
          if (esc && esc.length) {
            // first waypoint ahead of us (skip ones we've already passed)
            let k = 0;
            while (k < esc.length - 1 && Math.hypot(esc[k].x - m.x, esc[k].y - m.y) < 20) k++;
            const tgt = esc[k];
            const dl2 = Math.hypot(tgt.x - m.x, tgt.y - m.y) || 1;
            const step = Math.min(dl2, 120 * dt);
            const nx2 = m.x + (tgt.x - m.x) / dl2 * step;
            const ny2 = m.y + (tgt.y - m.y) / dl2 * step;
            if (this.clearanceAt(nx2, ny2) >= C.MEMBER_R) { m.x = nx2; m.y = ny2; }
          }
        }
      }

      this.integrate(m, dt);
    }

    // ---------- traffic between friendly blocks ----------
    // A block meaningfully slower than one pressing through it parts: its ranks
    // are held open along the pusher's line, and close again a moment after the
    // last pusher is through.  Two blocks in one stream — one behind the other,
    // headed the same way — do not wait for each other: the one behind keeps a
    // gap and takes its pace from the one ahead.  Only crossing courses are
    // settled by right of way: the later order halts short of the ground the
    // earlier one is about to cover, and goes on once that ground is clear.
    updateTraffic(dt) {
      const C2 = U.CONFIG, forms = this.formations;
      const elapsed = Math.max(0, this.time - (this._trafficT == null ? this.time : this._trafficT));
      this._trafficT = this.time;
      const now = this.time;
      const ordered = (q) => !!(q.dest || q.attackTarget);
      for (const f of forms) {
        if (f.removed || !f.members.length) { f.laneT = 0; f._holdback = null; f._leader = null; continue; }
        f._leader = null;
        if (f.laneT > 0) {
          f.laneT = Math.max(0, f.laneT - elapsed);
          if (f.laneT <= 0) { f._laneT0 = now; f._laneReady = false; }   // let go: the wings walk home from now
        }
        if (!ordered(f)) f._holdback = null;
      }
      // -- lanes: the slower block parts for a meaningfully faster presser ----
      for (const p of forms) {
        if (p.removed || !p.members.length || !ordered(p)) continue;
        const vP = Math.hypot(p.avx, p.avy);
        const pd = p.dest ? p.dest : p.attackTarget.centroid();
        if (dist(p.anchor.x, p.anchor.y, pd.x, pd.y) < p.boundRadius + 120) continue;
        for (const s of forms) {
          if (s === p || s.removed || !s.members.length) continue;
          if (s.army !== p.army || s.state === "routing") continue;
          // a stander: no order in hand, and not going anywhere — it parts for any marcher
          const stander = !ordered(s) && Math.hypot(s.avx, s.avy) < 5;
          // a block held at a yielding point parts for the marcher it is held for:
          // it is standing in the ground that marcher is about to cover, and
          // standing there in close ranks is the one thing that does not help
          const held = !!(s._holdback && s._holdback._for === p);
          const parts = stander || held;
          // otherwise only a block meaningfully slower than the presser parts —
          // cavalry through foot; foot that walks a little quicker follows
          // instead.  A block that is itself on the march, held up or waiting
          // otherwise keeps its ranks: it is traffic, not furniture
          if (!(s.speed * C2.LANE_PRESS <= p.speed || parts)) continue;
          // a host on the march parts only for a presser that is itself on the
          // move, not one held up a few steps behind it; a stander or a held
          // block parts for the marcher whoever is moving — the ground is wanted
          // either way
          if (vP < 8 && !parts) continue;
          const gate = s.boundRadius + p.boundRadius * 0.6;
          // the ranks are parted in time if they part while the presser is this
          // far off at the pace it is making: a block far away, or one that is
          // itself held up, parts for nobody.  A stander parts as soon as the
          // marcher's way lies through it, within a look ahead: it has nothing
          // else to do, and a marcher held up on the road still needs the ground
          const reach = parts ? gate + C2.TRAFFIC_LOOK : gate + vP * C2.LANE_LEAD;
          // past the block, the lane is let go as soon as the presser's last
          // rank has cleared it
          const cphi = Math.abs(Math.cos(s.facing - p.facing)), sphi = Math.abs(Math.sin(s.facing - p.facing));
          const passed = (p.latticeRanks * p.depth + s.latticeRanks * s.depth * cphi + s.files * s.spacing * sphi) / 2 + 12;
          // on the presser's way (its route ahead — the facing alone lies at a corner)
          // the nearest point of that way to the block, and the direction of travel
          // there: the lane is laid along it, through that point
          let nearD = Infinity, nearX = 0, nearY = 0, dirX = Math.cos(p.facing), dirY = Math.sin(p.facing);
          if (p._route) {
            // only the part of the route still ahead of the presser: a block it
            // has already passed does not need parting
            const L = p._routeLen;
            for (let k = p.pathIdx; k < p._route.length - 1; k++) {
              const A = p._route[k], Bq = p._route[k + 1];
              const ex = Bq.x - A.x, ey = Bq.y - A.y;
              const l2 = ex * ex + ey * ey || 1;
              let t = ((s.anchor.x - A.x) * ex + (s.anchor.y - A.y) * ey) / l2;
              const qS = L[k] + Math.sqrt(l2) * clamp(t, 0, 1);      // where on the route that is
              if (qS < p._routeS - passed) continue;                  // behind the presser
              if (qS - p._routeS > reach) continue;                   // not near enough to matter yet
              t = clamp(t, 0, 1);
              const qx = A.x + ex * t, qy = A.y + ey * t;
              const d = dist(s.anchor.x, s.anchor.y, qx, qy);
              if (d < nearD) { nearD = d; nearX = qx; nearY = qy; dirX = ex / Math.sqrt(l2); dirY = ey / Math.sqrt(l2); }
            }
          } else {
            const dx = s.anchor.x - p.anchor.x, dy = s.anchor.y - p.anchor.y;
            if (dx * dirX + dy * dirY >= -passed && Math.hypot(dx, dy) <= reach) {
              const along = dx * dirX + dy * dirY;
              nearD = Math.abs(dx * -dirY + dy * dirX); nearX = p.anchor.x + dirX * along; nearY = p.anchor.y + dirY * along;
            }
          }
          if (nearD > gate) continue;
          // … and the presser's own body, on that line, runs into the block: a line
          // that brushes past a corner, or passes beside it, wants no parting
          const laneAxis = Math.atan2(dirY, dirX);
          if (!this.blocksOverlap({ facing: laneAxis, files: p.files, spacing: p.spacing, latticeRanks: p.latticeRanks, depth: p.depth },
                                  nearX, nearY, s, s.anchor.x, s.anchor.y, C2.LANE_TOUCH)) continue;
          // the parting must fit where the other block stands: its slices pack back
          // from the lane's edges, on walkable ground (a passage refuses — the
          // presser follows at the slower block's pace through it instead).  The
          // lane runs where the presser will pass, not through the block's centre;
          // where one wing would have no ground, what lies in the lane packs
          // with the other wing
          const laneHalf = p.boundRadius + C2.LANE_MARGIN;
          const lfx = Math.cos(laneAxis), lfy = Math.sin(laneAxis);
          const laneOff = (nearX - s.anchor.x) * -lfy + (nearY - s.anchor.y) * lfx;
          const room = this.laneRoom(s, laneAxis, laneHalf, laneOff);
          if (room == null) continue;
          // the parting opens from closed; while a presser keeps coming the lane
          // simply stays open, and the places are home again a moment after the
          // last presser is through
          if (s.laneT <= 0) { s._laneT0 = now; s._laneDone = null; }
          s.laneT = C2.LANE_HOLD;
          s.laneFor = p.id;
          s.laneHalf = laneHalf;
          s.laneAxis = laneAxis;
          s.laneOff = laneOff;
          s.laneSide = room;
          // a block on the march that parts is not held for anybody; one held at a
          // yielding point keeps its hold — it is parting for the block it is held for
          if (!held) s._holdback = null;
          // the wings are home in their places outboard of the lane — it is fully
          // open and the men are near it — or they have had all the time they can
          // be given: a presser may ride through now
          if (!s._laneReady && (s._laneW >= laneHalf - 1 && s.meanDev <= s.spacing * 1.25 ||
                                now - s._laneT0 >= 1.2 + (laneHalf * 2) / Math.max(12, s.speed * 0.5))) s._laneReady = true;
        }
      }
      // -- friends on the march: the stream a block is in, and who gives way ----
      for (const f of forms) {
        if (f.removed || !f.members.length || !ordered(f)) continue;
        if (f.laneT > 0) {
          // letting somebody by.  A block held at a yielding point that is parting
          // for the very block it is held for stays held — standing right where it
          // is, ranks open, its holding point kept to its own two feet — until that
          // block is through and the lane is let go
          if (f._holdback && f.laneFor === f._holdback._for.id)
            f._holdback = { x: f.anchor.x, y: f.anchor.y, d: 0, _for: f._holdback._for };
          else f._holdback = null;
          continue;
        }
        const fx = Math.cos(f.facing), fy = Math.sin(f.facing);
        // how f goes on if it goes on: as it does when it marches; straight ahead
        // at half a walk while it stands at a holding point of its own
        const avF = Math.hypot(f.avx, f.avy);
        const vfx = avF > 4 ? f.avx : fx * f.speed * C2.WALK_ANCHOR * 0.5;
        const vfy = avF > 4 ? f.avy : fy * f.speed * C2.WALK_ANCHOR * 0.5;
        const ft = f._orderT != null ? f._orderT : -9;
        const waived = f._yieldOff && now < f._yieldOff.until ? f._yieldOff.id : -1;
        let lead = null, leadGap = Infinity, leadV = 0, hold = null;
        for (const o of forms) {
          if (o === f || o.removed || !o.members.length || o.army !== f.army || !ordered(o)) continue;
          if (o.state === "routing") continue;               // fleeing: not in the way
          const dx = o.anchor.x - f.anchor.x, dy = o.anchor.y - f.anchor.y;
          const reach = C2.TRAFFIC_LOOK + o.boundRadius + f.boundRadius;
          if (dx * dx + dy * dy > reach * reach) continue;
          const cphi = Math.cos(o.facing - f.facing);          // signed: alike, or meeting head-on
          // who has the way: the earlier order, equal times the lower id (stable)
          const ot = o._orderT != null ? o._orderT : -9;
          const givesWay = ft > ot || (Math.abs(ot - ft) < 1e-6 && f.id > o.id);
          // f presses o when f is meaningfully the faster, o is a stander with no
          // order in hand, or o is held at a yielding point for f (it parts for f)
          const presses = o.speed * C2.LANE_PRESS <= f.speed || (!ordered(o) && Math.hypot(o.avx, o.avy) < 5) ||
                          (o.laneT > 0 && !!o._holdback && o._holdback._for === f);
          // o is parting along a lane.  For a presser of its own on that line the
          // ground is clear once the wings are home — it rides through — and until
          // then it keeps its distance like any follower.  For everybody else a
          // parting block is simply not in the way
          const laneIn = o.laneT > 0 && presses && Math.cos(f.facing - o.laneAxis) >= C2.FOLLOW_ALIGN;
          if (o.laneT > 0 && !laneIn) continue;
          // an alike-headed friend whose anchor is behind f's, along f's facing, is
          // no leader for f and no block to be held by: it goes when f goes, or
          // parts for f if it is the faster
          if (cphi >= C2.FOLLOW_ALIGN && dx * fx + dy * fy < 0) continue;
          // f walks along its facing unless it sidles (a short hop, a holding point):
          // then what lies ahead is not where it is going, and the pair is left to
          // the rule for crossing courses
          const sidling = avF > 4 && (f.avx * fx + f.avy * fy) / avF < C2.FOLLOW_ALIGN;
          if ((cphi >= C2.FOLLOW_ALIGN || laneIn) && !sidling) {
            // headed the same way: is o on f's path ahead, and how much ground has
            // f in hand before its ranks are within FOLLOW_GAP of o's?  A
            // follower does not wait for the block ahead: it keeps that ground
            // and takes its pace as it runs out
            let freeHit = -1;
            for (let s = 0; s <= C2.TRAFFIC_LOOK; s += 8)
              if (this.blocksOverlap(f, f.anchor.x + fx * s, f.anchor.y + fy * s, o, o.anchor.x, o.anchor.y, C2.FOLLOW_GAP)) { freeHit = s; break; }
            if (freeHit >= 0) {
              if (laneIn && o._laneReady) continue;             // parted for this very block, wings home: ride through
              // whoever has the way between them, the block behind keeps that
              // ground and takes its pace from the block ahead: into its ranks
              // it does not go
              if (freeHit < leadGap) { leadGap = freeHit; lead = o; leadV = o.avx * fx + o.avy * fy; }
              continue;
            }
            if (laneIn) continue;                               // on its line, but not in f's way
          }
          if (o.laneT > 0) continue;
          // crossing courses
          if (!givesWay) continue;                             // f has the way
          if (o._leader === f) continue;                      // o follows f: behind it, and goes when f goes
          if (o.id === waived) continue;                     // stood long enough for this one: not again just yet
          const h = this.yieldPoint(f, o, vfx, vfy);
          if (h && (!hold || h.d < hold.d)) hold = h;
        }
        f._leader = lead; f._leadGap = leadGap; f._leadV = leadV;
        if (hold && (f._yieldWait || 0) > C2.YIELD_MAX) {
          // stood long enough: go on anyhow, and do not stop for that friend again at once
          f._yieldOff = { id: hold._for.id, until: now + C2.YIELD_RENEW };
          f._yieldWait = 0; hold = null;
        }
        f._holdback = hold;
      }
      // a queue: this block is held up by traffic, or follows one that is, up the
      // stream — not a stall.  Read off the stream once the pass is done, and
      // with a bound: a ring of followers each waiting for the next is no queue
      for (const f of forms) {
        let q = f, k = 0;
        while (q && !q._holdback && !q._goalWaitPt && q._leader && k++ < forms.length) q = q._leader;
        f._queueWait = !!(q && (q._holdback || q._goalWaitPt));
      }
    }

    // Room for block `s` to part along a lane: half-width `laneHalf`, running in
    // direction `axis`, its centre line `off` px from the block's anchor measured
    // along the lane's right-hand normal.  The block's slices (files, or its ranks
    // when it stands across the lane) on either side of the lane pack back from
    // its edge, each wing on its own ground.  A wing that would have no ground is
    // given up: what lies in the lane on that side packs beyond the other.
    //   -> 0: both wings have ground; 1 / -1: only the wing on that side; null: neither
    laneRoom(s, axis, laneHalf, off) {
      const fx = Math.cos(s.facing), fy = Math.sin(s.facing);
      const lfx = Math.cos(axis), lfy = Math.sin(axis);
      const par = Math.abs(fx * lfx + fy * lfy);            // 1: files run across the lane
      const step = par >= 0.5 ? s.spacing : s.depth;
      const nSl = par >= 0.5 ? s.files : s.latticeRanks;
      const k1 = fy * lfy + fx * lfx, k2 = fx * -lfy + fy * lfx;   // across = along*k1 - back*k2
      let n0 = 0, n1 = 0;
      for (let g = 0; g < nSl; g++) {
        const aSl = par >= 0.5 ? (g - (s.files - 1) / 2) * s.spacing : 0;
        const bSl = par >= 0.5 ? 0 : (g - (s.latticeRanks - 1) / 2) * s.depth;
        if (aSl * k1 - bSl * k2 < off) n0++; else n1++;
      }
      const hx = (par >= 0.5 ? (s.latticeRanks - 1) * s.depth : (s.files - 1) * s.spacing) / 2 + s.spacing;
      const pad = s.spacing * C.BODY_K, MR = C.MEMBER_R, W = this.W, H = this.H;
      // the packed rectangle of a wing on `side`: `width` wide from the lane's edge
      const hasGround = (side, width) => {
        const edge = off + (side ? laneHalf : -laneHalf);
        const outer = edge + (side ? 1 : -1) * (width + pad);
        for (const v of [edge, (edge + outer) / 2, outer]) for (const u of [-hx, 0, hx]) {
          const px = s.anchor.x + -lfy * v + lfx * u, py = s.anchor.y + lfx * v + lfy * u;
          if (px < MR || py < MR || px > W - MR || py > H - MR || this.clearanceAt(px, py) < MR) return false;
        }
        return true;
      };
      const w0 = step * n0, w1 = step * n1;
      if (hasGround(0, w0) && hasGround(1, w1)) return 0;
      if (hasGround(1, w1 + w0)) return 1;
      if (hasGround(0, w0 + w1)) return -1;
      return null;
    }

    // Where a block that must give way to `o` can still go: the last point along
    // its own facing, up to a look-ahead, on ground that `o` does not cover within
    // YIELD_SWEEP seconds — or null when their courses do not cross in time, or
    // when they are already upon each other (then walking on clears soonest).
    // `vfx, vfy` is how the block would go on if it went on.
    //   -> { x, y, d, _for }: the point, how far off it is (0: stand right here), the friend
    yieldPoint(f, o, vfx, vfy) {
      const C2 = U.CONFIG;
      // o as it is: standing still while it stands (held, waiting, jammed)
      const vo = Math.hypot(o.avx, o.avy) > 4 ? 1 : 0;
      const vox = o.avx * vo, voy = o.avy * vo;
      const ox = o.anchor.x, oy = o.anchor.y, ax = f.anchor.x, ay = f.anchor.y;
      let cross = false;
      for (let t = 0; t <= C2.YIELD_LOOK && !cross; t += 0.4)
        cross = this.blocksOverlap(f, ax + vfx * t, ay + vfy * t, o, ox + vox * t, oy + voy * t, C2.YIELD_STANDOFF);
      if (!cross) return null;
      // already touching: too late to wait — walk on and clear
      if (this.blocksOverlap(f, ax, ay, o, ox, oy, 4)) return null;
      const fx = Math.cos(f.facing), fy = Math.sin(f.facing);
      const inSweep = (s) => {
        const px = ax + fx * s, py = ay + fy * s;
        for (let t = 0; t <= C2.YIELD_SWEEP + 1e-6; t += 0.5)
          if (this.blocksOverlap(f, px, py, o, ox + vox * t, oy + voy * t, C2.YIELD_STANDOFF)) return true;
        return false;
      };
      if (inSweep(0)) {
        // … unless walking on clears.  If f goes straight on at its walk from where
        // it stands, and the two blocks — with half the standoff between them —
        // never meet, then standing here, in the ground o is about to cover, is
        // the worse move
        const wv = f.speed * C2.WALK_ANCHOR;
        let meets = false;
        for (let t = 0.2; t <= C2.YIELD_LOOK + C2.YIELD_SWEEP && !meets; t += 0.2)
          meets = this.blocksOverlap(f, ax + fx * wv * t, ay + fy * wv * t, o, ox + vox * t, oy + voy * t, C2.YIELD_STANDOFF * 0.5);
        if (!meets) return null;
        return { x: ax, y: ay, d: 0, _for: o };   // in the ground o is about to cover: stand
      }
      let s = 8;
      for (; s < C2.TRAFFIC_LOOK; s += 8) if (inSweep(s)) break;
      if (s >= C2.TRAFFIC_LOOK) return null;                    // a look-ahead of clear ground: nothing to wait for
      return { x: ax + fx * (s - 8), y: ay + fy * (s - 8), d: s - 8, _for: o };
    }

    // ---------- hard collisions: nobody ever stands inside anybody else ----------
    // Position-based, run on the positions everyone has just moved to.  An overlap is
    // pushed apart at once (split by mass), the approaching part of the relative
    // velocity is cancelled (a bump, never a bounce) and a little tangential
    // friction is applied.  Friendly traffic out of one another's way is a
    // side-step bias on the two men involved — not a force on everyone nearby.
    resolveContacts() {
      const SLOP = C.COLL_SLOP, MR = C.MEMBER_R;
      const reach = MAX_BODY_R + 6;
      const W = this.W, H = this.H;
      const members = this.members;
      const grid = this.grid;
      // The man whose way is blocked steps around the other; a man of ANOTHER
      // friendly block shuffles aside the same way.  The side comes from the
      // geometry; dead-on pairs keep a fixed side so they do not dither.
      const sidestep = (pusher, holder, moveHolder) => {
        pusher.pushT = 0.2;
        const px = pusher.dvx, py = pusher.dvy;
        const pl = Math.sqrt(px * px + py * py);
        if (pl <= 1) return;
        let lat = (px * (holder.y - pusher.y) - py * (holder.x - pusher.x)) / pl;
        if (Math.abs(lat) < 2.5) {
          if (holder._partWith !== pusher.id) {
            holder._partWith = pusher.id;
            holder._partS = ((holder.id + pusher.id) & 1) ? 1 : -1;
          }
          lat = holder._partS;
        } else lat = lat > 0 ? 1 : -1;
        const lx = (-py / pl) * lat, ly = (px / pl) * lat;   // toward the holder's side
        if (!pusher.charging) {
          pusher.sideX = -lx * pusher.t.speed * C.SIDE_PUSH; pusher.sideY = -ly * pusher.t.speed * C.SIDE_PUSH;
          pusher.sideT = 0.3;
        }
        if (moveHolder && !holder.charging) {
          holder.sideX = lx * holder.t.speed * C.SIDE_HOLD; holder.sideY = ly * holder.t.speed * C.SIDE_HOLD;
          holder.sideT = 0.45;
        }
      };
      let again = true;
      // two sweeps: the first may push a man into a third, the second settles that
      for (let sweep = 0; sweep < 2 && again; sweep++) {
        again = false;
        for (let i = 0; i < members.length; i++) {
          const m = members[i];
          if (m.dead) continue;
          let seen = 0;
          grid.query(m.x, m.y, m.r + reach, (o) => {
            if (o === m || o.dead) return false;
            if (++seen > 48) return true;
            let dx = o.x - m.x, dy = o.y - m.y;
            const rr = m.r + o.r;
            const d2 = dx * dx + dy * dy;
            const lim = sweep > 0 ? rr - SLOP : rr;
            if (d2 >= lim * lim) return false;
            let d = Math.sqrt(d2), nx, ny;
            if (d < 0.01) {          // exactly stacked: deterministic split
              const flip = ((m.id * 7 + o.id * 13) & 1);
              nx = flip ? 0.70710678 : 1; ny = flip ? 0.70710678 : 0;
            } else { nx = dx / d; ny = dy / d; }
            const corr = rr - d - SLOP;
            if (sweep > 0 && corr <= 0) return false;
            const friend = o.f.army === m.f.army;
            const sameF = o.f === m.f;
            // intent: how hard each is trying to move through the other
            const a = m.dvx * nx + m.dvy * ny;        // m presses toward o
            const b = -(o.dvx * nx + o.dvy * ny);     // o presses toward m
            let wm = m.t.weight, wo = o.t.weight;
            const mM = m.charging ? 1 + C.CHARGE_MASS * clamp(m.chargeDist / 260, 0, 1) : 0;
            const oM = o.charging ? 1 + C.CHARGE_MASS * clamp(o.chargeDist / 260, 0, 1) : 0;
            if (m.charging) wm *= mM;
            else if (!friend && m.f.state !== "routing") {
              // a man standing in his place in the ranks is braced: far harder to
              // shove than one knocked out of it — and against a charging rider the
              // ranks behind him take the shove with him (archers brace badly)
              wm *= 1 + (oM ? C.BRACE_CHARGE : C.BRACE) * clamp(1 - m.dev / (2 * m.t.spacing), 0, 1) * (m.t.melee ? 1 : 0.35);
            }
            if (o.charging) wo *= oM;
            else if (!friend && o.f.state !== "routing") {
              wo *= 1 + (mM ? C.BRACE_CHARGE : C.BRACE) * clamp(1 - o.dev / (2 * o.t.spacing), 0, 1) * (o.t.melee ? 1 : 0.35);
            }
            let im = 1 / wm, io = 1 / wo;
            let mGo = false, oGo = false;
            if (friend) {
              const vm = Math.sqrt(m.dvx * m.dvx + m.dvy * m.dvy), vo = Math.sqrt(o.dvx * o.dvx + o.dvy * o.dvy);
              mGo = a > 4 && a > 0.5 * vm;     // pressing INTO the other, not brushing past
              oGo = b > 4 && b > 0.5 * vo;
              // right of way: whoever has somewhere to go is the harder to stop — and
              // of two both going somewhere, the one with farther to go goes first
              if (mGo && !oGo) im *= C.RIGHT_OF_WAY;
              else if (oGo && !mGo) io *= C.RIGHT_OF_WAY;
              // … but not to a charging rider: his weight is momentum, not errand
              else if (mGo && oGo && !m.charging && !o.charging) {
                if (m.dev > o.dev * 1.5 + 8) io *= C.RIGHT_OF_WAY;
                else if (o.dev > m.dev * 1.5 + 8) im *= C.RIGHT_OF_WAY;
              }
            }
            if (corr > 0) {
              again = true;
              const inv = im + io;
              let sM = corr * im / inv, sO = corr * io / inv;
              // never shove a man into a wall: the other side takes that share — but
              // only onto free ground (the merged share is probed again; two men both
              // wedged against rock keep their overlap this tick rather than clip in)
              if (sM > 0 && this.clearanceAt(m.x - nx * sM, m.y - ny * sM) < MR * 0.8) { sO += sM; sM = 0; }
              if (sO > 0 && this.clearanceAt(o.x + nx * sO, o.y + ny * sO) < MR * 0.8) {
                sM += sO; sO = 0;
                if (sM > 0 && this.clearanceAt(m.x - nx * sM, m.y - ny * sM) < MR * 0.8) sM = 0;
              }
              m.x = clamp(m.x - nx * sM, 4, W - 4); m.y = clamp(m.y - ny * sM, 4, H - 4);
              o.x = clamp(o.x + nx * sO, 4, W - 4); o.y = clamp(o.y + ny * sO, 4, H - 4);
              if (!friend) { m.pressureT = 0.4; o.pressureT = 0.4; m.pushT = 0.2; o.pushT = 0.2; }
            }
            if (sweep > 0) return false;
            // bump: cancel the approaching normal velocity (inelastic — men do not bounce off men)
            const rvx = o.vx - m.vx, rvy = o.vy - m.vy;
            const vn = rvx * nx + rvy * ny;
            const inv = im + io;
            if (vn < 0) {
              const j = -vn / inv;
              m.vx -= nx * j * im; m.vy -= ny * j * im;
              o.vx += nx * j * io; o.vy += ny * j * io;
            }
            // tangential rubbing
            const vt = -rvx * ny + rvy * nx;
            if (vt !== 0) {
              const jt = -vt * (friend ? C.FRICTION_FRIEND : C.FRICTION_ENEMY) / inv;
              m.vx += ny * jt * im; m.vy -= nx * jt * im;
              o.vx -= ny * jt * io; o.vy += nx * jt * io;
            }
            if (!friend && vn < -1) {
              // a charge bleeds momentum on every body it runs into — fast against a
              // braced rank, slowly through men already running
              if (m.charging && m._bleedTick !== this.tick) {
                m._bleedTick = this.tick;
                m.chargeSpd *= 1 - C.CHARGE_BLEED * (wo / (wm + wo));
              }
              if (o.charging && o._bleedTick !== this.tick) {
                o._bleedTick = this.tick;
                o.chargeSpd *= 1 - C.CHARGE_BLEED * (wm / (wm + wo));
              }
              // impact: a body a rider runs into is thrown back, not leaned on
              if (mM && o.f.state !== "routing" && this.time - (m._knockAt || -9) > 0.2) {
                m._knockAt = this.time;
                const k = C.CHARGE_KNOCK * (mM - 1) / C.CHARGE_MASS;
                o.vx += nx * k; o.vy += ny * k;
              }
              if (oM && m.f.state !== "routing" && this.time - (o._knockAt || -9) > 0.2) {
                o._knockAt = this.time;
                const k = C.CHARGE_KNOCK * (oM - 1) / C.CHARGE_MASS;
                m.vx -= nx * k; m.vy -= ny * k;
              }
            }
            if (friend && (mGo || oGo)) {
              const laneF = sameF && m.f.laneT > 0;
              if (laneF && (mGo !== oGo)) {
                // the block's ranks are held open for this very pusher: the man in
                // the lane stands his place, the pusher presses through
                sidestep(mGo ? m : o, mGo ? o : m, false);
              } else if (mGo && oGo) {            // both pressing: both give way
                sidestep(m, o, false); sidestep(o, m, false);
              } else {
                const pusher = mGo ? m : o, holder = mGo ? o : m;
                // a man of the same block stands his place — unless the one behind him
                // has much farther to go: then he shuffles aside and lets him past
                sidestep(pusher, holder, !sameF || pusher.dev > holder.dev * 1.5 + 8);
              }
            }
            return false;
          });
        }
      }
    }

    integrate(m, dt) {
      let nx = m.x + m.vx * dt;
      let ny = m.y + m.vy * dt;
      // clearance gate: allow the move only if the new spot has room for our body.
      // Each axis is judged on ITS OWN step: a man whose diagonal step is cut off by
      // a wall still walks along it (x alone, or y alone).
      const free = (x, y) => this.clearanceAt(x, y) >= C.MEMBER_R * 0.8 && this.passable(x, y);
      const bx = !free(nx, m.y) || !free(nx, ny);     // no step in x (alone or with y)
      const by = !free(m.x, ny) || !free(nx, ny);     // no step in y
      const spd = Math.hypot(m.vx, m.vy);
      // the slide looks for free ground nearest the direction he WANTS to go (his
      // steering), not the direction a previous slide left him moving in: following
      // its own wake, a man pressed against a shore walks away from his place for good
      const dl = Math.hypot(m.dvx || 0, m.dvy || 0);
      const want = dl > 1 ? Math.atan2(m.dvy, m.dvx) : Math.atan2(m.vy, m.vx);   // read before anything zeroes it
      if (bx && by) {
        // pinned or embedded: snap out to the nearest clear point (no more stranding)
        m.vx = 0; m.vy = 0;
        m.wallT = 0.3;             // the ground itself refused this step (gates the pocket escape)
        if (this.clearanceAt(m.x, m.y) < C.MEMBER_R * 0.8) {
          const p = this.nearestClearPoint(m.x, m.y, C.MEMBER_R);
          m.x = p.x; m.y = p.y;
          m.moved = true;
        } else if (spd > 1 || dl > 1) {
          // slide along the obstacle: the free bearing nearest the wanted direction.
          // Not from a standing start every tick: he feels his way at half his pace.
          const step = Math.max(spd, Math.min(dl, m.t.speed) * 0.5);
          for (const off of [0.5, -0.5, 1.0, -1.0, 1.6, -1.6]) {
            const a = want + off;
            const ex = m.x + Math.cos(a) * step * dt;
            const ey = m.y + Math.sin(a) * step * dt;
            if (free(ex, ey)) {
              m.x = clamp(ex, 4, this.W - 4);
              m.y = clamp(ey, 4, this.H - 4);
              m.moved = true;
              // keep the velocity that actually happened: a man brushing a wall
              // keeps walking along it instead of restarting from rest every tick
              m.vx = Math.cos(a) * step; m.vy = Math.sin(a) * step;
              break;
            }
          }
        }
      } else {
        if (bx) { nx = m.x; m.vx = 0; m.wallT = 0.15; }
        if (by) { ny = m.y; m.vy = 0; m.wallT = 0.15; }
        m.x = clamp(nx, 4, this.W - 4);
        m.y = clamp(ny, 4, this.H - 4);
      }
      m.moved = Math.abs(m.vx) + Math.abs(m.vy) > 8;
      // stuck detection by net progress: compare against the position ~0.5s ago.
      // Per-tick displacement lies when escape nudges and crowd pushes cancel out.
      // (two alternating checkpoints: alloc-free and catches stalls within half a second)
      if (m._hT === undefined || this.time >= m._hT) {
        m._hT = this.time + 0.5;
        if (m._hFlip = !m._hFlip) { m._hx = m.x; m._hy = m.y; }
        else { m._hx2 = m.x; m._hy2 = m.y; }
      }
      const wants = m.dev > m.t.spacing * 2.5 || (m.f.dest || m.f.attackTarget);
      // a man keeping his place in a wheeling body is not stuck: he sweeps
      // r x turnRate px/s around the pivot, and near the pivot that is under
      // any checkpoint's threshold however well he does his job (a standing
      // start's first wheel flagged a third of a cohort for 2+ s).  Off his
      // place, he counts wherever he is — a real jam is a man far from his
      // place or against a wall, and those are untouched.
      const onPlaceInWheel = m.f.wheeling && m.dev < m.t.spacing * 0.8;
      if (wants && !onPlaceInWheel) {
        const dx1 = Math.min(
          m._hx !== undefined ? Math.abs(m.x - m._hx) + Math.abs(m.y - m._hy) : 99,
          m._hx2 !== undefined ? Math.abs(m.x - m._hx2) + Math.abs(m.y - m._hy2) : 99);
        if (dx1 < 6) m.stuckT = Math.min((m.stuckT || 0) + dt, 3);
        else m.stuckT = Math.max(0, (m.stuckT || 0) - dt * 2);
      } else m.stuckT = Math.max(0, (m.stuckT || 0) - dt * 2);   // nothing to want: not stuck
      // routing members exit the field at the boundary
      if (m.f.state === "routing" &&
          (m.x <= 8 || m.x >= this.W - 8 || m.y <= 8 || m.y >= this.H - 8)) {
        m.dead = true; m.fled = true;
      }
    }

    // ---------- route search: weighted A* over the tiles ----------
    // One route per block, never per man.  A route costs what the block would spend
    // walking it — length at ground speed — plus soft fees, so the search weighs a
    // squeeze against a detour instead of forbidding either:
    //   room     a tile whose free radius (clearance less half a tile) falls short of
    //            the block's half frontage costs more, quadratically as it tightens;
    //   friends  ground under a friendly block, grown by this block's own extent,
    //            costs its width again: the route rounds a friend when that is
    //            cheaper than crossing its ranks, and goes through when it is not.
    // Straight lines are judged by the same cost, so smoothing never trades room or
    // a friend for length behind the search's back.
    // Returns the tile indices from start to goal, or null when there is no way.
    nearestPassableTile(i) {
      const cols = this.cols, rows = this.rows, tiles = this.tiles;
      if (U.TERRAIN[tiles[i]].pass) return i;
      const c0 = i % cols, r0 = (i / cols) | 0;
      for (let rad = 1; rad <= 24; rad++) {
        for (let dc = -rad; dc <= rad; dc++) for (let dr = -rad; dr <= rad; dr++) {
          if (Math.max(Math.abs(dc), Math.abs(dr)) !== rad) continue;
          const c = c0 + dc, r = r0 + dr;
          if (c >= 0 && c < cols && r >= 0 && r < rows && U.TERRAIN[tiles[r * cols + c]].pass) return r * cols + c;
        }
      }
      return -1;
    }

    // index of the tile a point is in (clamped to the map)
    cellAt(x, y) {
      const ts = C.TILE;
      return clamp((y / ts) | 0, 0, this.rows - 1) * this.cols + clamp((x / ts) | 0, 0, this.cols - 1);
    }

    // What one pixel of travel in tile `i` costs a block that wants `want` px of room:
    // the ground's speed, the fee for tight ground and the fee for friends on it.
    tileFee(i, want, kEff, fc) {
      const t = U.TERRAIN[this.tiles[i]];
      if (!t.pass) return -1;
      if (want <= 0) return 1 / t.speed;
      // the room at the tile's centre: to the nearest rock or water, or to the border
      const d = clamp((want - Math.min(this.clearance[i] - C.TILE / 2, this.border[i])) / want, 0, 1);
      return (1 + kEff * d * d) / t.speed + (fc ? fc[i] : 0);
    }

    // Soft fees for the friendly blocks in `friends`: the tiles where `mover` would
    // overlap them, i.e. each friend's rectangle grown by the mover's own extent.
    friendFees(mover, friends) {
      if (!friends.length) return null;
      const cols = this.cols, rows = this.rows, ts = C.TILE, N = cols * rows;
      if (!this._fc || this._fc.length !== N) this._fc = new Float32Array(N);
      const fc = this._fc;
      fc.fill(0);
      const mHx = (mover.files - 1) * mover.spacing / 2, mHy = (mover.latticeRanks - 1) * mover.depth / 2;
      for (const o of friends) {
        // a friend this mover is meaningfully faster than will open ranks (the
        // traffic pass guarantees it) — it is not in the way
        if (mover.speed >= o.speed * C.LANE_PRESS) continue;
        // nor is a stander with no order in hand, where its ranks have ground to
        // part into for a lane along the mover's line of approach
        if (!(o.dest || o.attackTarget) && Math.hypot(o.avx, o.avy) < 5) {
          const th = Math.atan2(o.anchor.y - mover.anchor.y, o.anchor.x - mover.anchor.x);
          if (this.laneRoom(o, th, mover.boundRadius + C.LANE_MARGIN, 0) != null) continue;
        }
        const th = Math.atan2(o.anchor.y - mover.anchor.y, o.anchor.x - mover.anchor.x);
        const d = th - o.facing;
        // the mover's extent across the friend's frontage, and along its depth
        const eu = mHx * Math.abs(Math.cos(d)) + mHy * Math.abs(Math.sin(d));
        const ev = mHx * Math.abs(Math.sin(d)) + mHy * Math.abs(Math.cos(d));
        const hx = (o.files - 1) * o.spacing / 2 + eu + C.MEMBER_R + ts / 2;
        const hy = (o.latticeRanks - 1) * o.depth / 2 + ev + C.MEMBER_R + ts / 2;
        const fx = Math.cos(o.facing), fy = Math.sin(o.facing);
        const R = Math.hypot(hx, hy);
        const c0 = clamp(((o.anchor.x - R) / ts) | 0, 0, cols - 1), c1 = clamp(((o.anchor.x + R) / ts) | 0, 0, cols - 1);
        const r0 = clamp(((o.anchor.y - R) / ts) | 0, 0, rows - 1), r1 = clamp(((o.anchor.y + R) / ts) | 0, 0, rows - 1);
        for (let r = r0; r <= r1; r++) for (let c = c0; c <= c1; c++) {
          const px = (c + 0.5) * ts - o.anchor.x, py = (r + 0.5) * ts - o.anchor.y;
          const u = -px * fy + py * fx, v = px * fx + py * fy;
          if (Math.abs(u) <= hx && Math.abs(v) <= hy) fc[r * cols + c] = C.FRIEND_COST;
        }
      }
      return fc;
    }

    // 8-connected weighted A*.  `want` > 0 searches for a block (fees apply), 0 for a
    // lone man.  Returns { cells, fc }, or null when there is no way.
    astar(sx, sy, gx, gy, want, kEff, fc) {
      const cols = this.cols, rows = this.rows, ts = C.TILE, N = cols * rows;
      const TER = U.TERRAIN, tiles = this.tiles;
      const s = this.nearestPassableTile(this.cellAt(sx, sy)), g = this.nearestPassableTile(this.cellAt(gx, gy));
      if (s < 0 || g < 0) return null;
      const A = this._astar || (this._astar = {
        gs: new Float32Array(N), fs: new Float32Array(N), par: new Int32Array(N),
        seen: new Uint32Array(N), shut: new Uint32Array(N), gen: 0, heap: [],
      });
      const gs = A.gs, fs = A.fs, par = A.par, seen = A.seen, shut = A.shut, heap = A.heap;
      const gen = ++A.gen;
      heap.length = 0;
      const gc = g % cols, gr = (g / cols) | 0;
      const hfun = (i) => {
        const dc = Math.abs(i % cols - gc), dr = Math.abs(((i / cols) | 0) - gr);
        return (dc > dr ? dc + 0.41421356 * dr : dr + 0.41421356 * dc) * ts;
      };
      const push = (i) => {
        heap.push(i);
        for (let k = heap.length - 1; k > 0;) {
          const p = (k - 1) >> 1;
          if (fs[heap[p]] <= fs[heap[k]]) break;
          const t = heap[p]; heap[p] = heap[k]; heap[k] = t; k = p;
        }
      };
      gs[s] = 0; par[s] = -1; seen[s] = gen; shut[s] = 0; fs[s] = hfun(s); push(s);
      let found = false;
      while (heap.length) {
        const cur = heap[0], last = heap.pop();
        if (heap.length) {
          heap[0] = last;
          for (let k = 0;;) {
            const l = 2 * k + 1, r = l + 1;
            let m = k;
            if (l < heap.length && fs[heap[l]] < fs[heap[m]]) m = l;
            if (r < heap.length && fs[heap[r]] < fs[heap[m]]) m = r;
            if (m === k) break;
            const t = heap[m]; heap[m] = heap[k]; heap[k] = t; k = m;
          }
        }
        if (shut[cur] === gen) continue;
        shut[cur] = gen;
        this._work += 8;
        if (cur === g) { found = true; break; }
        const cc = cur % cols, cr = (cur / cols) | 0, gcur = gs[cur];
        for (let k = 0; k < 8; k++) {
          const nc = cc + DX[k], nr = cr + DY[k];
          if (nc < 0 || nc >= cols || nr < 0 || nr >= rows) continue;
          const ni = nr * cols + nc, w = this.tileFee(ni, want, kEff, fc);
          if (w < 0) continue;
          // no cutting corners: a diagonal step needs both orthogonal tiles open
          if (k >= 4 && (!TER[tiles[cr * cols + nc]].pass || !TER[tiles[nr * cols + cc]].pass)) continue;
          const ng = gcur + STEP[k] * ts * w;
          if (seen[ni] !== gen || ng < gs[ni]) {
            seen[ni] = gen; shut[ni] = 0; gs[ni] = ng; par[ni] = cur; fs[ni] = ng + hfun(ni);
            push(ni);
          }
        }
      }
      if (!found) return null;
      const cells = [];
      for (let i = g; i >= 0; i = par[i]) cells.push(i);
      cells.reverse();
      return { cells, fc };
    }

    // True distance from a point to the edge of the nearest impassable tile (to the
    // map's edge), never more than `cap`.  The clearance map is kept per tile and
    // answers for the tile's centre; this answers for the point.
    edgeDist(x, y, cap) {
      const ts = C.TILE, cols = this.cols, rows = this.rows, tiles = this.tiles;
      const c0 = (x / ts) | 0, r0 = (y / ts) | 0;
      // the border is a wall
      let best = Math.min(cap, x, y, this.W - x, this.H - y);
      // the map answers for the tile's centre, and no point of a tile is more than 23 px from it
      if (best >= cap && c0 >= 0 && c0 < cols && r0 >= 0 && r0 < rows && this.clearance[r0 * cols + c0] - ts / 2 - 24 >= cap) return cap;
      const k = Math.ceil(cap / ts) + 1;
      for (let r = Math.max(0, r0 - k); r <= Math.min(rows - 1, r0 + k); r++)
        for (let c = Math.max(0, c0 - k); c <= Math.min(cols - 1, c0 + k); c++) {
        if (U.TERRAIN[tiles[r * cols + c]].pass) continue;
        const dx = Math.max(Math.abs(x - (c + 0.5) * ts) - ts / 2, 0);
        const dy = Math.max(Math.abs(y - (r + 0.5) * ts) - ts / 2, 0);
        const d = Math.sqrt(dx * dx + dy * dy);
        if (d < best) best = d;
      }
      return best;
    }

    // What a block would pay to walk the straight line from (x0, y0) to (x1, y1):
    // length at ground speed plus fees, or -1 where it crosses impassable ground.
    // The starting point is not judged: a block standing by a wall must still leave.
    lineCost(x0, y0, x1, y1, want, kEff, fc) {
      const d = Math.sqrt(dist2(x0, y0, x1, y1)), steps = Math.max(1, Math.ceil(d / 12)), h = d / steps;
      let c = 0;
      this._work += steps;
      for (let i = 1; i <= steps; i++) {
        const t = i / steps;
        if (!this.passable(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t)) return -1;
        c += this.tileFee(this.cellAt(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t), want, kEff, fc) * h;
      }
      return c;
    }

    // The route of a whole block to an order point: waypoints (the last one the point
    // itself), or null when the straight line is as good.  The block wants its half
    // frontage plus a margin of free ground on either side of its line; it gives that
    // up only where the ground has no such room, and then never for less than the
    // route it had.
    planRoute(f, gx, gy) {
      // a tick's worth of searching is shared out — by work done, not by the clock,
      // so that the same orders give the same routes on every machine.  A block that
      // misses out (undefined) plans next tick.  (this._work counts tile-fee
      // evaluations: 8 per tile the A* expands, 1 per step a line samples.)
      if (this._planTick !== this.tick) { this._planTick = this.tick; this._planWork = 0; }
      if (this._planWork > C.PLAN_BUDGET_WORK) return undefined;
      const w0 = this._work;
      const route = this._planRoute(f, gx, gy);
      this._planWork += this._work - w0;
      return route;
    }

    _planRoute(f, gx, gy) {
      const r = f.spacing * C.BODY_K;
      const hw = (f.files - 1) * f.spacing / 2 + r;
      const want = hw + C.ROOM_MARGIN;
      // deep blocks have slack: their ranks flow around a bump that a thin line must round
      const kEff = C.TIGHT_COST * clamp(5 / f.latticeRanks, 0.3, 1);
      const ax = f.anchor.x, ay = f.anchor.y;
      const friends = [];
      for (const o of this.formations) {
        if (o === f || o.army !== f.army || o.removed || o.state === "routing" || !o.members.length) continue;
        // any friend within reach of the line from here to the goal
        const reach = f.boundRadius + o.boundRadius + 320;
        const dx = gx - ax, dy = gy - ay, len2 = dx * dx + dy * dy || 1;
        const t = clamp(((o.anchor.x - ax) * dx + (o.anchor.y - ay) * dy) / len2, 0, 1);
        if (dist2(ax + dx * t, ay + dy * t, o.anchor.x, o.anchor.y) < reach * reach) friends.push(o);
      }
      const fc = this.friendFees(f, friends);
      const dStraight = Math.sqrt(dist2(ax, ay, gx, gy));
      const straight = this.lineCost(ax, ay, gx, gy, want, kEff, fc);
      // what this plan would cost, for the caller to weigh it against the route it has
      this.lastPlan = { cost: straight >= 0 ? straight : Infinity, want, kEff, fc };
      if (straight >= 0 && straight <= dStraight + 8) return null;
      const res = this.astar(ax, ay, gx, gy, want, kEff, fc);
      if (!res) {
        if (this.lineWalkable(ax, ay, gx, gy, 0)) return null;
        this.lastPlan.cost = dStraight * 1.5;
        return [{ x: gx, y: gy }];
      }
      const { cells } = res, cols = this.cols, ts = C.TILE;
      const pts = cells.map((i) => ({ x: ((i % cols) + 0.5) * ts, y: (((i / cols) | 0) + 0.5) * ts }));
      pts[pts.length - 1] = { x: gx, y: gy };
      // cost of the tile route, cumulative
      const cost = new Float64Array(pts.length);
      for (let k = 1; k < pts.length; k++) {
        const a = cells[k - 1], b = cells[k];
        const dc = Math.abs(a % cols - b % cols), dr = Math.abs(((a / cols) | 0) - ((b / cols) | 0));
        cost[k] = cost[k - 1] + (dc > dr ? dc + 0.41421356 * dr : dr + 0.41421356 * dc) * ts * this.tileFee(b, want, kEff, fc);
      }
      // string-pull: jump to the farthest point a straight line reaches for no more
      // than the tile route it replaces costs (the farthest point is found by halving:
      // the test is not quite monotone, but near enough)
      const out = [];
      let fx = ax, fy = ay, base = 0, i = 0;
      const ok = (j) => {
        const c = this.lineCost(fx, fy, pts[j].x, pts[j].y, want, kEff, fc);
        return c >= 0 && c <= cost[j] - base + 8;
      };
      while (i < pts.length - 1) {
        let lo = i + 1, hi = pts.length - 1, j;
        if (ok(hi)) j = hi;
        else {
          while (hi - lo > 1) {
            const mid = (lo + hi) >> 1;
            if (ok(mid)) lo = mid; else hi = mid;
          }
          j = lo;
        }
        out.push(pts[j]); fx = pts[j].x; fy = pts[j].y; base = cost[j]; i = j;
      }
      let total = 0;
      fx = ax; fy = ay;
      for (let k = 0; k < out.length; k++) {
        const c = this.lineCost(fx, fy, out[k].x, out[k].y, want, kEff, fc);
        total += c >= 0 ? c : cost[cost.length - 1];
        fx = out[k].x; fy = out[k].y;
      }
      this.lastPlan.cost = total;
      return out.length ? out : null;
    }

    // What it would cost `f` to keep on along the route it has, from where it stands.
    routeCost(f) {
      const R = f._route, p = this.lastPlan;
      if (!R || R.length < 2 || !p) return -1;
      let c = this.lineCost(f.anchor.x, f.anchor.y, R[f.pathIdx + 1].x, R[f.pathIdx + 1].y, p.want, p.kEff, p.fc);
      for (let k = f.pathIdx + 1; c >= 0 && k < R.length - 1; k++) {
        c += this.lineCost(R[k].x, R[k].y, R[k + 1].x, R[k + 1].y, p.want, p.kEff, p.fc);
      }
      return c;
    }

    // A walking man's route (a straggler rejoining his block): any passable way.
    buildPath(sx, sy, gx, gy, radius) {
      const res = this.astar(sx, sy, gx, gy, 0, 0, null);
      if (!res) return null;
      const cells = res.cells, cols = this.cols, ts = C.TILE;
      const pts = cells.map((i) => ({ x: ((i % cols) + 0.5) * ts, y: (((i / cols) | 0) + 0.5) * ts }));
      pts[pts.length - 1] = { x: gx, y: gy };
      const out = [];
      let from = { x: sx, y: sy }, i = 0;
      while (i < pts.length - 1) {
        let j = pts.length - 1;
        for (; j > i + 1; j--) if (this.lineWalkable(from.x, from.y, pts[j].x, pts[j].y, radius)) break;
        out.push(pts[j]); from = pts[j]; i = j;
      }
      return out;
    }
    lineWalkable(x0, y0, x1, y1, radius, ub) {
      const R = Math.min(radius || 0, C.CLEAR_MAX - 1);
      const d = Math.sqrt(dist2(x0, y0, x1, y1));
      const steps = Math.max(1, (d / 12) | 0);
      for (let i = 1; i <= steps; i++) {
        const t = i / steps;
        const x = x0 + (x1 - x0) * t, y = y0 + (y1 - y0) * t;
        if (!this.passable(x, y)) return false;
        if (R > 0 && this.clearanceAt(x, y) < R * 0.9) return false;
        if (ub && ub(x, y)) return false;
      }
      return true;
    }

    // Do the two blocks' rectangles overlap when `a` stands at (ax, ay) and `b` at
    // (bx, by), each with its own facing?  (Separating-axis test; `pad` px of free
    // ground wanted around a.)  A block's rectangle is its frontage across its
    // facing and its ranks' depth along it.  With `asLine`, a is taken as it
    // stands when it has opened out of a passage again (the shape it has at a
    // goal), not as the column it is in just now.
    blocksOverlap(a, ax, ay, b, bx, by, pad, asLine) {
      const ca = Math.cos(a.facing), sa = Math.sin(a.facing), cb = Math.cos(b.facing), sb = Math.sin(b.facing);
      let da = a.latticeRanks * a.depth / 2 + pad, fa = a.files * a.spacing / 2 + pad;   // a: half-depth, half-frontage
      if (asLine && a.column && a.filesLine > 0) {
        fa = a.filesLine * a.spacing / 2 + pad;
        da = Math.ceil((a.slotCount || 1) / a.filesLine) * a.depth / 2 + pad;
      }
      const db = b.latticeRanks * b.depth / 2, fb = b.files * b.spacing / 2;
      const dx = bx - ax, dy = by - ay;
      // b's facing on a's two axes (along and across); a's facing on b's axes is the same pair
      const c1 = cb * ca + sb * sa, s1 = -cb * sa + sb * ca;
      if (Math.abs(dx * ca + dy * sa) > da + db * Math.abs(c1) + fb * Math.abs(s1)) return false;
      if (Math.abs(-dx * sa + dy * ca) > fa + db * Math.abs(s1) + fb * Math.abs(c1)) return false;
      if (Math.abs(dx * cb + dy * sb) > db + da * Math.abs(c1) + fa * Math.abs(s1)) return false;
      if (Math.abs(-dx * sb + dy * cb) > fb + da * Math.abs(s1) + fa * Math.abs(c1)) return false;
      return true;
    }

    // Friendly blocks as obstacles for another block's order point.  A point is
    // blocked for the mover `f` when f's own rectangle standing there would overlap
    // a friendly block's: two blocks side by side need no more room than their two
    // half-frontages, one behind the other no more than their two half-depths.
    // Routing friends and enemies are not obstacles.
    //   blocked(x, y)    some friend's ground, grown by the mover, holds the point
    //   holders(x, y)    those friends
    //   parkedAt(x, y)   every one of them has no order in hand
    //   restingAt(x, y)  every one of them is parked, or stands still with an order
    unitBlocker(f) {
      const rects = [];
      for (const g of this.formations) {
        if (g === f || g.army !== f.army || g.removed || g.state === "routing" || g.members.length === 0) continue;
        const d = dist(f.anchor.x, f.anchor.y, g.anchor.x, g.anchor.y);
        if (d > f.boundRadius + g.boundRadius + 320) continue;
        rects.push({ g, x: g.anchor.x, y: g.anchor.y, parked: !(g.dest || g.attackTarget) });
      }
      if (!rects.length) return null;
      // the mover as it will stand there: in line, not in the column it may be in now
      const holders = (x, y) => rects.filter((r) => this.blocksOverlap(f, x, y, r.g, r.x, r.y, 4, true));
      // "resting": parked, or going slower than a quarter of its walking pace — a
      // block crawling in a jam is not getting out of the way
      const still = (h) => h.every((r) => r.parked || Math.hypot(r.g.avx, r.g.avy) < Math.max(3, r.g.speed * U.CONFIG.WALK_ANCHOR * 0.25));
      const parkedAt = (x, y) => { const h = holders(x, y); return h.length > 0 && h.every((r) => r.parked); };
      const restingAt = (x, y) => { const h = holders(x, y); return h.length > 0 && still(h); };
      return { rects, blocked: (x, y) => holders(x, y).length > 0, holders, parkedAt, restingAt };
    }

    // nearest tile centre that is open ground and not inside a friendly block's zone
    // (given fx, fy — the mover — equally near ones are taken on its side)
    nearestOpenTile(x, y, blocked, fx, fy) {
      const ts = C.TILE;
      const c0 = clamp((x / ts) | 0, 0, this.cols - 1), r0 = clamp((y / ts) | 0, 0, this.rows - 1);
      for (let rad = 0; rad <= 20; rad++) {
        let best = null, bd = Infinity;
        for (let dc = -rad; dc <= rad; dc++) for (let dr = -rad; dr <= rad; dr++) {
          if (Math.max(Math.abs(dc), Math.abs(dr)) !== rad) continue;
          const c = c0 + dc, r = r0 + dr;
          if (c < 0 || c >= this.cols || r < 0 || r >= this.rows) continue;
          const px = (c + 0.5) * ts, py = (r + 0.5) * ts;
          if (!U.TERRAIN[this.tiles[r * this.cols + c]].pass) continue;
          if (this.clearance[r * this.cols + c] < C.MEMBER_R * 0.8) continue;
          if (blocked && blocked(px, py)) continue;
          const dd = fx == null ? dist2(x, y, px, py) : dist2(fx, fy, px, py);
          if (dd < bd) { bd = dd; best = { x: px, y: py }; }
        }
        if (best) return best;
      }
      return null;
    }

    // ---------- combat ----------
    acquire(m) {
      const f = m.f, t = m.t;
      const R = t.melee ? 90 : t.range;   // melee members strike within ~30px; 90 covers approach
      if (f.enemyGap > R + 80) return null;   // nobody close enough to bother
      let best = null, bd = 1e12;
      const want = f.attackTarget;
      if (want && !want.removed && want.members.length > 0) {
        this.grid.query(m.x, m.y, R, (o) => {
          if (o.f === want) {
            const dd = dist2(m.x, m.y, o.x, o.y);
            if (dd < bd) { bd = dd; best = o; }
          }
          return false;
        });
        if (best) return best;
        bd = 1e12;
      }
      this.grid.query(m.x, m.y, R, (o) => {
        if (o.f.army !== f.army) {
          const dd = dist2(m.x, m.y, o.x, o.y);
          if (dd < bd) { bd = dd; best = o; }
        }
        return false;
      });
      return best;
    }

    meleeAttack(m, target) {
      const fA = m.f, fD = target.f;
      fA.inContactT = 0.6; fD.inContactT = 0.6;
      // flank / rear check relative to defender's formation facing
      const ang = Math.atan2(m.y - fD.anchor.y, m.x - fD.anchor.x);
      const rel = Math.abs(normAngle(ang - fD.facing));
      if (rel > 0.96) {
        const rear = rel > 2.0;
        fD.flankContactT = 1.2;
        fD.shock = Math.min(0.6, fD.shock + (rear ? 0.16 : 0.10));
        fD.morale -= rear ? 0.18 : 0.10;
      }
      let acc = m.t.acc + 0.08 * (m.vet - target.vet);
      if (fD.state === "routing") acc += 0.25;
      acc *= U.cohMul(fA.cohesion) / U.cohMul(fD.cohesion);
      if (fA.state === "wavering") acc *= 0.8;
      if (fA.inspired) acc *= C.INSPIRE_ACC;
      acc = clamp(acc, C.MIN_ACC, C.MAX_ACC);
      m.cd = m.t.interval * (1.55 - 0.65 * m.stamina);
      m.stamina = Math.max(0, m.stamina - 0.03);
      if (this.rng() < acc) {
        this.damage(target, m.t.dmg * (fA.inspired ? C.INSPIRE_DMG : 1) * (fD.state === "routing" ? 1.5 : 1), m);
        this.hook("onMeleeHit", m, target);
      }
    }

    fireArrow(m, target, d, rng) {
      const t = m.t, fA = m.f, fD = target.f;
      const flight = d / 260;
      const tx = target.x + target.vx * flight * 0.75;
      const ty = target.y + target.vy * flight * 0.75;
      let acc = t.acc + 0.08 * (m.vet - target.vet)
        - 0.15 * (d / rng)
        - 0.12 * (target.moved ? 1 : 0)
        - 0.12 * (m.moved ? 1 : 0)
        - 0.15 * (this.inForest(target.x, target.y) ? 1 : 0);
      if (fD.state === "routing") acc += 0.25;
      acc *= U.cohMul(fA.cohesion) / U.cohMul(fD.cohesion);
      if (fA.state === "wavering") acc *= 0.8;
      if (fA.inspired) acc *= C.INSPIRE_ACC;
      acc = clamp(acc, C.MIN_ACC, C.MAX_ACC);
      const hit = this.rng() < acc;
      m.cd = t.interval * (1.55 - 0.65 * m.stamina);
      m.stamina = Math.max(0, m.stamina - 0.025);
      const ang = Math.atan2(ty - m.y, tx - m.x);
      this.projectiles.push({
        x: m.x, y: m.y,
        vx: Math.cos(ang) * 260, vy: Math.sin(ang) * 260,
        ttl: flight + 0.25, hit, target, dmg: t.dmg * (fA.inspired ? C.INSPIRE_DMG : 1), src: m,
        ang,
      });
      this.hook("onFire", m, target);
      this.stats.fires++;
    }

    damage(target, dmg, src) {
      if (target.dead) return;
      target.hp -= dmg;
      target.flashT = 0.12;
      if (target.hp <= 0) {
        target.dead = true;
        if (src) { src.kills++; src.vet = Math.min(3, src.kills >> 1); }
        target.f.onDeath(target, src ? src.type : "pawnL", this);
        this.stats.kills++;
        this.hook("onKill", target, src);
      }
    }
  }

  U.Army = Army;
  U.Battle = Battle;
})();

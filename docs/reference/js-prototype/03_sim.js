// 03_sim.js — spatial grid, Member, Formation (pure JS, no Phaser)
(function () {
  const U = (globalThis.URTS = globalThis.URTS || {});
  const { clamp, dist, dist2 } = U.util;
  const TAU = Math.PI * 2;
  const normA = (a) => { a = a % TAU; if (a > Math.PI) a -= TAU; if (a < -Math.PI) a += TAU; return a; };
  const autoFiles = (n) => clamp(Math.round(Math.sqrt(Math.max(1, n) * 2.2)), 1, Math.max(1, n));

  // ---------- spatial hash grid (uniform, reused arrays) ----------
  class SpatialGrid {
    constructor(minX, minY, maxX, maxY, cell) {
      this.minX = minX; this.minY = minY; this.cell = cell;
      this.cols = Math.ceil((maxX - minX) / cell) + 1;
      this.rows = Math.ceil((maxY - minY) / cell) + 1;
      this.cells = new Array(this.cols * this.rows);
      for (let i = 0; i < this.cells.length; i++) this.cells[i] = [];
    }
    clear() { for (let i = 0; i < this.cells.length; i++) if (this.cells[i].length) this.cells[i].length = 0; }
    insert(m) {
      const c = clamp(((m.x - this.minX) / this.cell) | 0, 0, this.cols - 1);
      const r = clamp(((m.y - this.minY) / this.cell) | 0, 0, this.rows - 1);
      this.cells[r * this.cols + c].push(m);
    }
    // visit members within radius of (x,y); fn returns true to stop
    query(x, y, radius, fn) {
      const c0 = clamp(((x - radius - this.minX) / this.cell) | 0, 0, this.cols - 1);
      const c1 = clamp(((x + radius - this.minX) / this.cell) | 0, 0, this.cols - 1);
      const r0 = clamp(((y - radius - this.minY) / this.cell) | 0, 0, this.rows - 1);
      const r1 = clamp(((y + radius - this.minY) / this.cell) | 0, 0, this.rows - 1);
      const r2 = radius * radius;
      for (let r = r0; r <= r1; r++) {
        const base = r * this.cols;
        for (let c = c0; c <= c1; c++) {
          const arr = this.cells[base + c];
          for (let i = 0; i < arr.length; i++) {
            const m = arr[i];
            if (!m.dead && dist2(x, y, m.x, m.y) <= r2) if (fn(m)) return;
          }
        }
      }
    }
  }

  // ---------- Member ----------
  let NEXT_ID = 1;
  class Member {
    constructor(typeKey, x, y) {
      this.id = NEXT_ID++;
      this.type = typeKey;
      this.t = U.TYPES[typeKey];
      this.x = x; this.y = y;
      this.vx = 0; this.vy = 0;
      this.hp = this.t.hp;
      this.stamina = 1;
      this.kills = 0; this.vet = 0;
      this.f = null; this.slot = 0;
      this.target = null;
      this.cd = Math.random() * 0.5;
      this.acquireOff = (Math.random() * 6) | 0;
      this.charging = false; this.chargeDirX = 0; this.chargeDirY = 0; this.chargeDist = 0;
      this.flashT = 0; this.moved = false; this.dead = false;
      this.r = this.t.spacing * U.CONFIG.BODY_K;   // body radius for collisions (re-set per formation)
      this.dev = 0;                  // current slot deviation (px)
      this.devFore = 0;             // … its fore-and-aft part, along the body's facing
      this.stuckT = 0;               // seconds spent barely moving while wanting to
      this.detouring = 0;            // following formation path waypoint (visual hint)
      this.pressureT = 0;            // seconds of enemy body contact remaining
      this.pushT = 0;                // seconds of "pushing against something that will not move" remaining
      this.dvx = 0; this.dvy = 0;    // this tick's intended velocity (collision bookkeeping)
      this.sideX = 0; this.sideY = 0; this.sideT = 0;   // step-aside bias from friendly traffic
      this.avoidSide = 0; this.avoidT = 0;              // remembered obstacle-avoidance side
      this.wallT = 0;                // s — how recently the ground refused a step
    }
  }

  // ---------- Formation ----------
  // A formation is a rigid body: an anchor pose (position + facing) and a fixed
  // slot lattice hanging off it.  Slot i always sits at the same place RELATIVE to
  // the pose for the formation's whole life, so the only things that ever move a
  // man's target are (a) the body translating, (b) the body wheeling, (c) an
  // explicit reform ordered by the player, (d) closing gaps after casualties,
  // (e) dressing the ranks once the body stands still and men are stuck far
  // from their places.
  let NEXT_F = 1;
  class Formation {
    constructor(army, x, y, facing, name, rng) {
      this.id = NEXT_F++;
      this.army = army;
      this.members = [];
      this.anchor = { x, y };
      this.facing = normA(facing);
      this.avx = 0; this.avy = 0;      // anchor velocity (px/s), acceleration-limited
      this.dest = null; this.destFacing = null; this.destFacingHold = false;
      this.attackTarget = null;
      this.files = 0;                  // files (frontage) — persistent, 0 until set
      this.filesOrdered = false;       // set by a drag-placement order
      this.slots = [];
      this.slotCount = 0;              // lattice size — frozen once set
      this.latticeRanks = 1;           // ranks in the lattice — frozen once set
      this.freeSlots = [];
      this.filesLine = 0;         // the frontage to open out into again after a passage
      this.column = false;        // closed up into a narrower, deeper lattice to thread a passage
      this.latShift = 0;          // the lattice stands this far to one side of its anchor
      this._pass = null; this._colT = -99;
      this.laneT = 0;               // > 0: the ranks are held open for a faster friend
      this.laneHalf = 0;            // half the lane's width, px (valid while laneT > 0)
      this.laneAxis = 0;            // the lane's direction of travel (facing of the pusher)
      this.laneOff = 0;             // its centre line, px from the anchor along its right-hand normal (the presser's line)
      this.laneSide = 0;            // 0: it parts both ways; 1 / -1: one wing had no ground — all that lies in the lane packs on the other side
      this.laneFor = 0;             // the id of the marcher the lane is open for
      this._laneW = 0; this._laneWT = null;   // how wide the parting really is (it opens and closes at a walking pace); when it last widened
      this._holdback = null;        // {x, y}: stand here until the friend with right of way is through
      this._rp = { x: 0, y: 0, dx: 1, dy: 0 };   // scratch: a point on the route
      this._mA = null; this._mB = null;          // a lattice being glided into: where each slot started (along, back)
      this._mT = 1; this._mDur = 1;
      this._mK = null;                // … and how far into its own glide each place is when the longest one is done (it is done at once when this is huge)
      this.keepFacing = false;         // the current order translates without turning
      this.type = "pawnL";             // dominant
      this.inspired = false;           // standing in a steady general's aura
      this.fallenFired = false;        // generals: the army-wide shock has fired
      this.spacing = 14; this.depth = 21;
      this.speed = 29; this.boundRadius = 40; this.halfDepth = 10;
      this.turnRate = 0.3;             // rad/s the body may wheel at
      this.cohesion = 100; this.shock = 0;
      this.morale = 70; this.moraleBase = 70;
      this.state = "steady";          // steady | wavering | routing
      this.initialCount = 1;
      this.name = name || ("Formation " + NEXT_F);
      this.rng = rng;
      this.compressT = 0;             // charge-anticipation squeeze
      this._compactDone = false;      // ranks have nothing left to close up
      this.flankContactT = 0;         // recent flank contact (relaxes engage distance)
      this.inContactT = 0;            // any member in melee contact
      this.deathT = 99;               // seconds since last casualty
      this.chargingCount = 0;
      this.anticipateT = 0; this.rallyNear = 0;
      this.path = null; this.pathIdx = 0; this._pathKey = null; this._pathTime = -99;
      this._orderT = null;            // when the current order was given (right of way between friends)
      this._goalWaitPt = null;        // {x, y}: where the body waits for a friend passing through its order point
      this._goalWaitT = 0;            // s spent waiting there
      this._leader = null;             // the block ahead in the same stream: its pace is followed
      this._leadGap = 0; this._leadV = 0;   // the ground in hand before the leader's ranks (Battle.updateTraffic)
      this._queueWait = false;         // held up by traffic, or following a block that is: not a stall
      this._yieldWait = 0;             // s — how long the body has stood at its holding point
      this._yieldOff = null;           // { id, until }: let go after a longest wait; not held again for that friend until then
      this._laneReady = false;         // the parted wings have had their walking time: a presser may ride through
      this._route = null; this._routeLen = null;   // the route as walked: [start, ...waypoints], arc length to each
      this._routeS = 0; this._routeOff = 0;        // how far along it the body is, and how far off it
      this._look = { x: 0, y: 0 }; this._replan = false;
      this._planPending = false;       // a new order whose route is not searched yet
      this._prevGoal = null;
      this.moving = false; this.wheeling = false;
      this.bodyDrag = false; this.holdT = 0;
      this.stallT = 0; this._stallX = undefined; this.creeping = false;
      this.farFrac = 0; this.blockFrac = 0; this.meanDev = 0;
      this.compactT2 = -9; this._settleT = 0;
      this.dressT2 = -99; this._dressT = 0; this._dressDone = false;
      this.dirty = true;
      this.removed = false;
      this.battle = null;
    }

    centroid() {
      const n = this.members.length; if (!n) return { x: this.anchor.x, y: this.anchor.y };
      let sx = 0, sy = 0;
      for (let i = 0; i < n; i++) { sx += this.members[i].x; sy += this.members[i].y; }
      return { x: sx / n, y: sy / n };
    }

    recomputeStats() {
      const n = this.members.length;
      if (!n) return;
      // dominant type by count
      const counts = {};
      for (const m of this.members) counts[m.type] = (counts[m.type] || 0) + 1;
      let best = null, bc = -1;
      for (const k in counts) if (counts[k] > bc) { bc = counts[k]; best = k; }
      this.type = best;
      const dt = U.TYPES[best];
      this.spacing = dt.spacing;
      this.depth = dt.spacing * 1.5;
      this.speed = 999;
      let mb = 0;
      for (const m of this.members) { this.speed = Math.min(this.speed, m.t.speed); mb += m.t.moraleBase; }
      this.speed = this.speed === 999 ? 29 : this.speed;
      this.moraleBase = mb / n;
      // Frontage is a persistent property of the block: set once from the strength it
      // was raised at (auto), or changed by an explicit placement.  Casualties and
      // plain move orders never touch it — that is what kept re-dealing every slot.
      if (!this.filesOrdered) this.files = autoFiles(this.slotCount || n);
      this.files = clamp(this.files, 1, Math.max(1, this.slotCount || n));
      const sc = Math.max(1, this.slotCount || n);
      this.latticeRanks = Math.max(1, Math.ceil(sc / this.files));
      this.boundRadius = Math.max(this.files * this.spacing, this.latticeRanks * this.depth) / 2;
      this.halfDepth = (this.latticeRanks * this.depth) / 2;
      // wheel rate: the man on the outer file must be able to walk, not sprint, to keep up
      this.turnRate = clamp(U.CONFIG.TURN_K * this.speed / Math.max(40, this.boundRadius),
        U.CONFIG.TURN_MIN, U.CONFIG.TURN_MAX);
      const br = this.spacing * U.CONFIG.BODY_K;
      for (const m of this.members) m.r = br;
      // the block's own frontage: whatever it is whenever it is not closed up for a passage
      if (!this.column) this.filesLine = this.files;
      this.initialCount = Math.max(this.initialCount, n);
    }

    // slot positions for the CURRENT lattice (slots that fall inside an obstacle are
    // slid back out of it along their ray from the anchor)
    computeSlots() {
      const n = this.slotCount;
      const battle = this.battle;
      if (!n) { this.slots.length = 0; return; }
      const files = this.files, ranks = this.latticeRanks;
      const sp = this.spacing, dep = this.depth;
      const fx = Math.cos(this.facing), fy = Math.sin(this.facing);
      const rx = -fy, ry = fx;
      const comp = this.compressT > 0 ? 0.88 : 1.0;
      const mA = this._mA, mB = this._mB, mK = this._mK;
      // the lattice is laid out about its own centre, which may stand a little to one
      // side of the anchor (squarely in a passage)
      const ax = this.anchor.x + rx * this.latShift, ay = this.anchor.y + ry * this.latShift;
      // ranks held open for a faster friend: the lane runs through the block at
      // laneAxis; a slot inside it steps to the nearer edge (its own side of the
      // block) — the parting travels through the ranks as a body
      // the parting opens from closed at a pace the wings can walk, and closes
      // again at one they can walk home: a place never outruns its man (the body
      // takes a slow pace meanwhile — LANE_PACE — so there is a walk to spare).
      // Let go (laneT hit 0, _laneT0 set to that moment) the wings walk straight
      // back at that same pace, and the ranks are in order before long
      let lane = 0;
      if (this.laneHalf > 0 && battle) {
        const tNow = battle.time;
        if (!(this._laneW > 0) && !(this._laneW < 0)) this._laneW = 0;
        const ddt = this._laneWT != null && tNow > this._laneWT ? Math.min(0.25, tNow - this._laneWT) : 0;
        this._laneWT = tNow;
        if (ddt > 0) {
          // a man shares his walk between the body's pace along the lane and his
          // walk across it: the lane widens at what is left, short of the limit
          const along = Math.abs(this.avx * Math.cos(this.laneAxis) + this.avy * Math.sin(this.laneAxis));
          const walk = this.speed * (battle.terrainSpeedAt ? battle.terrainSpeedAt(this.anchor.x, this.anchor.y) : 1);
          const share = walk * U.CONFIG.LANE_WALK;
          const pace = Math.sqrt(Math.max(0, share * share - along * along));
          this._laneW += clamp((this.laneT > 0 ? this.laneHalf : 0) - this._laneW, -pace * ddt, pace * ddt);
        }
        lane = this._laneW;
        // keep laneHalf as the record of how wide the parting was until the wings
        // are home (the cohesion window below reads it); the lane itself is `lane`
        if (lane <= 0.5 && this.laneT <= 0 && this._laneDone == null) this._laneDone = tNow;
        if (this._laneDone != null && tNow - this._laneDone > 5) { this.laneHalf = 0; this._laneDone = null; this._laneW = 0; }
      }
      const lfx = lane ? Math.cos(this.laneAxis) : 0, lfy = lane ? Math.sin(this.laneAxis) : 0;
      // Each wing is re-dealt rather than shoved: the slices on one side of the
      // lane (files, or ranks when the block stands across the lane) keep their
      // order and pack up against the lane's edge, so no two men land on one
      // spot and the parting is the same shape whatever the block's facing.
      let laneTarget = null;
      if (lane) {
        const par = Math.abs(fx * lfx + fy * lfy);          // 1: files run across the lane
        const nSl = par >= 0.5 ? files : ranks;
        const k1 = rx * -lfy + ry * lfx, k2 = fx * -lfy + fy * lfx;   // across = along*k1 - back*k2
        const T = this._laneT2 || (this._laneT2 = []);
        T.length = nSl;
        const pos = [];
        for (let g = 0; g < nSl; g++) {
          const aSl = par >= 0.5 ? (g - (files - 1) / 2) * sp : 0;
          const bSl = par >= 0.5 ? 0 : (g - (ranks - 1) / 2) * dep;
          pos[g] = { g, across: aSl * k1 - bSl * k2 };
        }
        const step = par >= 0.5 ? sp : dep;
        for (let g = 0; g < nSl; g++) T[g] = pos[g].across;   // where it stands: it keeps it unless it lies in the lane
        // the lane's edges, across: it is centred laneOff from the anchor — the
        // presser's line, not the block's own
        const off = this.laneOff || 0, lo = off - lane, hi = off + lane;
        const inLane = (q) => q.across >= lo && q.across < hi;
        // a slice on one side of the lane packs against that side's edge, order
        // kept.  One-sided (laneSide: the other wing had no ground): only what
        // lies in the lane on the side without ground crosses over, and packs
        // with the wing that has; the rest of that side keeps its place
        const only = this.laneSide || 0;
        const wings = [pos.filter((q) => q.across < off), pos.filter((q) => q.across >= off)];
        if (only) {
          const from = only > 0 ? 0 : 1;
          wings[1 - from] = wings[1 - from].concat(wings[from].filter(inLane));
          wings[from] = wings[from].filter((q) => !inLane(q));
        }
        wings[0].sort((a2, b2) => b2.across - a2.across);
        wings[1].sort((a2, b2) => a2.across - b2.across);
        for (const side of [0, 1]) {
          const wing = wings[side];
          for (let j = 0; j < wing.length; j++)
            T[wing[j].g] = side ? hi + step * 0.5 + step * j : lo - step * 0.5 - step * j;
        }
        laneTarget = T;
      }
      const MR = U.CONFIG.MEMBER_R;
      const clr = battle && battle.clearanceAt ? battle.clearanceAt.bind(battle) : null;
      for (let i = 0; i < n; i++) {
        const col = i % files, row = (i / files) | 0;
        let along = (col - (files - 1) / 2) * sp;
        let back = (row - (ranks - 1) / 2) * dep;
        if (this._mT < 1 && i < mA.length) {
          // a lattice being glided into: this slot is still on its way from the old
          // place — each on a glide as long as its own walk needed
          let t = this._mT * mK[i]; if (t > 1) t = 1;
          const k = t * t * (3 - 2 * t);
          along += (mA[i] - along) * (1 - k);
          back += (mB[i] - back) * (1 - k);
        }
        along *= comp; back *= comp;
        let sx = ax + rx * along - fx * back;
        let sy = ay + ry * along - fy * back;
        if (laneTarget) {
          // this slot's slice steps to its wing's packed place (order kept)
          const across = along * (rx * -lfy + ry * lfx) - back * (fx * -lfy + fy * lfx);
          const g = Math.abs(fx * lfx + fy * lfy) >= 0.5 ? col : row;
          const push = laneTarget[g] - across;
          sx += -lfy * push;
          sy += lfx * push;
        }
        if (clr && clr(sx, sy) < MR) {
          if (clr(ax, ay) < MR) {
            // the anchor itself is wedged in (narrow-pass fallback): fall back to nearest clear ground
            const p = battle.nearestClearPoint(sx, sy, MR);
            sx = p.x; sy = p.y;
          } else {
            // keep sliding the slot back along its own ray from the anchor until the
            // ground has room — continuous, so slots glide along a wall instead of jumping
            const L = Math.sqrt((sx - ax) * (sx - ax) + (sy - ay) * (sy - ay)) || 1;
            const steps = Math.min(64, Math.max(4, Math.ceil(L / 4)));
            let gx = ax, gy = ay;
            for (let s = 1; s <= steps; s++) {
              const t = s / steps, px = ax + (sx - ax) * t, py = ay + (sy - ay) * t;
              if (clr(px, py) < MR) break;
              gx = px; gy = py;
            }
            sx = gx; sy = gy;
          }
        }
        const s = this.slots[i] || (this.slots[i] = { x: sx, y: sy, px: sx, py: sy, pt: -1, vx: 0, vy: 0 });
        // the place's own motion since the last tick (fed forward to the man who
        // keeps it: Battle.moveMember).  Dealt more than once in a tick — an order, a
        // passage — the earlier stand is the one it is measured from.  A place that
        // jumped (a lattice dealt anew, a lane let go) has no motion of its own this tick.
        const nowT = battle ? battle.time : 0;
        if (s.pt >= 0 && nowT > s.pt) {
          const ddt = nowT - s.pt, mx = sx - s.px, my = sy - s.py;
          if (mx * mx + my * my <= U.CONFIG.SLOT_JUMP * U.CONFIG.SLOT_JUMP) { s.vx = mx / ddt; s.vy = my / ddt; }
          else { s.vx = 0; s.vy = 0; }
        }
        s.px = sx; s.py = sy; s.pt = nowT;
        s.x = sx; s.y = sy;
      }
      this.slots.length = n;
    }

    // hand the men their slots so that nobody crosses the block: each man, in rank
    // order, takes the free lattice position nearest to where he already stands
    assignSlotsNearest() {
      const n = this.slotCount, members = this.members;
      this.freeSlots.length = 0;
      if (!n || !members.length) return;
      const files = this.files, ranks = this.latticeRanks, sp = this.spacing, dep = this.depth;
      const fx = Math.cos(this.facing), fy = Math.sin(this.facing);
      const rx = -fy, ry = fx;
      const ax = this.anchor.x, ay = this.anchor.y;
      const xs = new Float32Array(n), ys = new Float32Array(n);
      for (let i = 0; i < n; i++) {
        const col = i % files, row = (i / files) | 0;
        xs[i] = ax + rx * (col - (files - 1) / 2) * sp - fx * (row - (ranks - 1) / 2) * dep;
        ys[i] = ay + ry * (col - (files - 1) / 2) * sp - fy * (row - (ranks - 1) / 2) * dep;
      }
      const taken = new Uint8Array(n);
      const order = members.slice().sort((a, b) => (a.slot - b.slot) || (a.id - b.id));
      const half = files + 6, small = n <= 240;
      for (let k = 0; k < order.length; k++) {
        const m = order[k];
        let best = -1, bd = Infinity;
        const pick = (i) => {
          if (taken[i]) return;
          const d = dist2(m.x, m.y, xs[i], ys[i]);
          if (d < bd) { bd = d; best = i; }
        };
        if (small) {
          for (let i = 0; i < n; i++) pick(i);
        } else {
          // big blocks: search a window around the man's proportional place first
          const c = clamp(Math.round(k * n / order.length), 0, n - 1);
          for (let i = Math.max(0, c - half); i <= Math.min(n - 1, c + half); i++) pick(i);
          if (best < 0) for (let i = 0; i < n; i++) pick(i);
        }
        if (best >= 0) { m.slot = best; taken[best] = 1; } else m.slot = 0;
      }
      for (let i = 0; i < n; i++) if (!taken[i]) this.freeSlots.push(i);
    }

    // Deal the men their places for the least walking in all.  Nobody crosses the
    // block on the way: two paths that cross are both made shorter by swapping their
    // ends, so the shortest deal in all has no crossing.  (Each man taking the free
    // place nearest his feet, man by man, deals a column's foremost places to men
    // standing at its rear and the far flank to men on the other side: they cross
    // the whole block, and the body waits for them.)  Every place of the lattice is
    // in the deal: the places left over are the gaps, where they cost the most to
    // fill — the rear corners.  (Only the places held before: a column of 75 men
    // opening out into a line of 90 places would pack its last rank into the three
    // places held there, and send the men of its right rear corner a hundred pixels
    // forward to the front rank.)
    assignSlotsLeastWalking() {
      const n = this.slotCount, members = this.members, nm = members.length;
      this.freeSlots.length = 0;
      if (!n || !nm) return;
      const files = this.files, ranks = this.latticeRanks, sp = this.spacing, dep = this.depth;
      const fx = Math.cos(this.facing), fy = Math.sin(this.facing);
      const rx = -fy, ry = fx;
      const ax = this.anchor.x, ay = this.anchor.y;
      // (the lattice may stand a little to one side of the anchor: computeSlots)
      const xs = new Float32Array(n), ys = new Float32Array(n);
      const shift = this.latShift || 0;
      for (let i = 0; i < n; i++) {
        const along = shift + (i % files - (files - 1) / 2) * sp, back = (((i / files) | 0) - (ranks - 1) / 2) * dep;
        xs[i] = ax + rx * along - fx * back;
        ys[i] = ay + ry * along - fy * back;
      }
      // every man, and every place of the lattice
      const im = [], is = [];
      for (let k = 0; k < nm && k < n; k++) im.push(k);
      for (let i = 0; i < n; i++) is.push(i);
      // across the front and ahead of the anchor, in the body's own terms
      const mA = new Float64Array(nm), mF = new Float64Array(nm);
      for (let k = 0; k < nm; k++) {
        const dx = members[k].x - ax, dy = members[k].y - ay;
        mA[k] = dx * rx + dy * ry; mF[k] = dx * fx + dy * fy;
      }
      const sA = new Float64Array(n), sF = new Float64Array(n);
      for (let i = 0; i < n; i++) {
        const dx = xs[i] - ax, dy = ys[i] - ay;
        sA[i] = dx * rx + dy * ry; sF[i] = dx * fx + dy * fy;
      }
      this._dealPlaces({ members, mA, mF, sA, sF, W: this.glideWeight() }, im, is);
      const held = new Uint8Array(n);
      for (let k = 0; k < nm; k++) { const j = members[k].slot; if (j >= 0 && j < n) held[j] = 1; }
      for (let i = 0; i < n; i++) if (!held[i]) this.freeSlots.push(i);
    }

    // D: the men and the places, each as footing across and ahead of the anchor in
    // the body's own terms (mA, mF, sA, sF), and W: how much a step fore or aft is
    // worth beside one across (glideWeight).  im: men; is: places, at least as many
    // as men.  A piece small enough is dealt exactly; a bigger one is cut through
    // the middle — along the side on which the men or the places run longest, and in
    // a gap of the ranks or files, so that none is split: a file cut in half sends
    // its front men one way and its rear men the other, across their neighbours'
    // paths — and each half on its own.  (The exact deal of five hundred men costs
    // the better part of a second; this costs a few milliseconds, for a few percent
    // more walking.)
    _dealPlaces(D, im, is) {
      const C2 = U.CONFIG, { mA, mF, sA, sF, W } = D;
      const k = im.length, m0 = is.length;
      if (k > C2.ASSIGN_EXACT && m0 > C2.ASSIGN_EXACT) {
        const span = (list, keyA, keyF) => {
          let loA = Infinity, hiA = -Infinity, loF = Infinity, hiF = -Infinity;
          for (let q = 0; q < list.length; q++) {
            const a = keyA[list[q]], f = keyF[list[q]];
            if (a < loA) loA = a; if (a > hiA) hiA = a;
            if (f < loF) loF = f; if (f > hiF) hiF = f;
          }
          return [hiA - loA, (hiF - loF) * W];
        };
        const em = span(im, mA, mF), es = span(is, sA, sF);
        const across = Math.max(em[0], es[0]) >= Math.max(em[1], es[1]);
        const km = across ? mA : mF, ks = across ? sA : sF;
        im.sort((p, q) => km[p] - km[q] || p - q);
        is.sort((p, q) => ks[p] - ks[q] || p - q);
        // the cut nearest the middle that falls between two different standings
        const cut = (list, key, want, least, most) => {
          if (want < least) want = least;
          if (want > most) want = most;
          for (let d = 0; d < list.length; d++) {
            for (const c of d ? [want + d, want - d] : [want]) {
              if (c >= least && c <= most && key[list[c - 1]] < key[list[c]]) return c;
            }
          }
          return want;
        };
        const h = cut(im, km, k >> 1, 1, k - 1);
        const c = cut(is, ks, Math.round(m0 * h / k), h, m0 - (k - h));
        this._dealPlaces(D, im.slice(0, h), is.slice(0, c));
        this._dealPlaces(D, im.slice(h), is.slice(c));
        return;
      }
      // the exact deal: the shortest-augmenting-path assignment (Jonker–Volgenant)
      // on the walking from a man's feet to a place, fore and aft weighed against
      // across — a norm, so no two men's paths cross (assignSlotsLeastWalking)
      const INF = 1e18, W2 = W * W;
      const cost = new Float64Array(k * m0);
      for (let a = 0; a < k; a++) {
        const pm = im[a], ma = mA[pm], mf = mF[pm];
        for (let j = 0; j < m0; j++) {
          const q = is[j], df = sF[q] - mf, da = sA[q] - ma;
          cost[a * m0 + j] = Math.sqrt(df * df * W2 + da * da);
        }
      }
      const u = new Float64Array(k + 1), v = new Float64Array(m0 + 1), p = new Int32Array(m0 + 1), way = new Int32Array(m0 + 1);
      for (let a = 1; a <= k; a++) {
        p[0] = a; let j0 = 0;
        const minv = new Float64Array(m0 + 1).fill(INF), used = new Uint8Array(m0 + 1);
        do {
          used[j0] = 1; const i0 = p[j0], r0 = (i0 - 1) * m0;
          let delta = INF, j1 = 0;
          for (let j = 1; j <= m0; j++) if (!used[j]) {
            const cur = cost[r0 + j - 1] - u[i0] - v[j];
            if (cur < minv[j]) { minv[j] = cur; way[j] = j0; }
            if (minv[j] < delta) { delta = minv[j]; j1 = j; }
          }
          for (let j = 0; j <= m0; j++) {
            if (used[j]) { u[p[j]] += delta; v[j] -= delta; } else minv[j] -= delta;
          }
          j0 = j1;
        } while (p[j0] !== 0);
        do { const j1 = way[j0]; p[j0] = p[j1]; j0 = j1; } while (j0);
      }
      for (let j = 1; j <= m0; j++) if (p[j]) D.members[im[p[j] - 1]].slot = is[j - 1];
    }

    // how much a step fore or aft is worth beside one across when the walking is
    // weighed: the geometric mean of what coming forward costs (what a light jog
    // leaves over the body's pace) and what dropping back costs (what that pace
    // leaves over a crawl) against a step across (glideTime).  A norm, so the least
    // walking in all has no crossing paths
    glideWeight() {
      const C2 = U.CONFIG;
      return Math.sqrt((C2.GLIDE_JOG + C2.WALK_ANCHOR) / Math.max(0.05, C2.WALK_ANCHOR - C2.GLIDE_SLOW));
    }

    // How long a place takes to travel by (fore, across) px from where its man
    // stands while the body marches on at its walking pace.  Over the ground it
    // moves at the body's pace and its own together; the glide is quickest in its
    // middle, at half again its average, and that quickest moment is kept between
    // GLIDE_SLOW and GLIDE_JOG of the man's walk.  Coming forward he has only what
    // a light jog leaves over the body's pace; dropping back he may fall to a crawl
    // but not to a standstill — a man who barely moves while the body marches on
    // looks stuck — and he steps across rather than walking backwards; only a place
    // too far back to be reached at a crawl within GLIDE_MAX is reached walking back.
    glideTime(du, dw) {
      const C2 = U.CONFIG, v = Math.max(1, this.speed);
      const vb = v * C2.WALK_ANCHOR, jog = v * C2.GLIDE_JOG, slow = v * C2.GLIDE_SLOW;
      const d2 = du * du + dw * dw;
      if (d2 < 1) return 0;
      // how fast the place travels, in times its walk per second: at `quick` the man
      // is at his light jog in the middle of the glide …
      const back = -vb * du;
      const quick = (back + Math.sqrt(Math.max(0, vb * vb * du * du + d2 * (jog * jog - vb * vb)))) / d2;
      let x = quick;
      if (du < 0) {
        const disc = vb * vb * du * du - d2 * (vb * vb - slow * slow);
        if (disc >= 0) {
          // … and between `crawling` and `backing` he would all but stand still
          const r = Math.sqrt(disc);
          const crawling = (back - r) / d2, backing = (back + r) / d2;
          if (quick > crawling) x = crawling;
          if (1.5 / x > C2.GLIDE_MAX) x = Math.max(backing, Math.min(quick, 1.5 / C2.GLIDE_MAX));
        } else {
          // his step across keeps him moving: he does not walk backwards, unless he cannot help it
          x = Math.min(quick, Math.max(vb / -du, 1.5 / C2.GLIDE_MAX));
        }
      }
      return clamp(1.5 / x, C2.GLIDE_MIN, C2.GLIDE_MAX);
    }

    adoptMembers(list) {
      for (const m of list) m.f = this;
      this.members = list;
      this.slotCount = list.length;
      this.slots.length = 0;
      if (!this.filesOrdered) this.files = 0;
      this.recomputeStats();
      this.assignSlotsNearest();
      this.initialCount = Math.max(this.initialCount, list.length);
      let msum = 0;
      for (const m of list) msum += m.t.moraleBase;
      this.moraleBase = msum / list.length;
      this.morale = clamp(this.morale, 1, this.moraleBase);
      this.computeSlots();
    }

    // ---- orders (the only way the input / AI steers a block) ----
    orderMove(x, y) {
      // the whole block stays on the field: an order past the edge stops short of it
      const b = this.battle;
      if (b) {
        const march = dist(this.anchor.x, this.anchor.y, x, y) >
          Math.max(U.CONFIG.SIDE_MIN, this.boundRadius * U.CONFIG.SIDE_RANGE);
        const fa = march ? Math.atan2(y - this.anchor.y, x - this.anchor.x) : this.facing;
        const hw = this.files * this.spacing / 2, hd = this.latticeRanks * this.depth / 2;
        const c = Math.abs(Math.cos(fa)), s = Math.abs(Math.sin(fa));
        const mx = Math.min(c * hd + s * hw + 8, b.W / 2), my = Math.min(s * hd + c * hw + 8, b.H / 2);
        x = clamp(x, mx, b.W - mx); y = clamp(y, my, b.H - my);
        // ground for the ranks: an order onto water, rock or a shore is taken at the
        // nearest spot where the whole block can stand as it will face on arrival
        if (!b.passable(x, y)) {
          const p = b.nearestOpenTile(x, y);
          if (p) { x = p.x; y = p.y; }
        }
        if (!this.latticeFitsAt(b, x, y, fa)) {
          const p = this.fitLattice(b, x, y, fa);
          if (p) { x = p.x; y = p.y; }
        }
      }
      this.dest = { x, y };
      this.attackTarget = null;
      this.destFacing = null; this.destFacingHold = false;
      this.path = null; this._pathKey = null; this._prevGoal = null;
      this._orderT = b ? b.time : 0;
      this._goalWaitPt = null; this._goalWaitT = 0;
    }
    orderAttack(enemy) {
      this._orderT = this.battle ? this.battle.time : 0;
      this._goalWaitPt = null; this._goalWaitT = 0;
      this.attackTarget = enemy;
      this.dest = null; this.destFacing = null; this.destFacingHold = false;
      this.path = null; this._pathKey = null; this._prevGoal = null;
    }
    // drag-placement: walk to `dest`, then dress ranks on the drawn front line
    orderPlace(dest, facing, files) {
      const n = this.members.length;
      this.filesOrdered = true;
      this.files = clamp(files, 1, Math.max(1, n));
      this.slotCount = n;
      this.recomputeStats();
      this.assignSlotsNearest();
      // the drawn front needs ground under all its ranks
      if (this.battle && !this.latticeFitsAt(this.battle, dest.x, dest.y, facing)) {
        const p = this.fitLattice(this.battle, dest.x, dest.y, facing);
        if (p) dest = p;
      }
      this.dest = { x: dest.x, y: dest.y };
      this.destFacing = normA(facing); this.destFacingHold = true;
      this.attackTarget = null;
      this.path = null; this._pathKey = null; this._prevGoal = null;
      this._orderT = this.battle ? this.battle.time : 0;
      this._goalWaitPt = null; this._goalWaitT = 0;
      this._settleT = 0;
      this.computeSlots();
    }
    // deployment phase: the block is set down at once where the player puts it.
    // (the ground and the neighbours have been checked by U.world.deployPose first)
    deployAt(x, y, facing, files) {
      const n = this.members.length;
      this.filesOrdered = true;
      this.files = clamp(Math.round(files), 1, Math.max(1, n));
      this.slotCount = n;
      this.anchor.x = x; this.anchor.y = y;
      this.facing = normA(facing);
      this.dest = null; this.destFacing = null; this.destFacingHold = false;
      this.attackTarget = null;
      this.path = null; this.pathIdx = 0; this._pathKey = null; this._prevGoal = null;
      this.avx = 0; this.avy = 0;
      this.recomputeStats();
      this.assignSlotsNearest();
      this.computeSlots();
      for (const m of this.members) {
        const s = this.slots[m.slot];
        m.x = s.x; m.y = s.y; m.vx = 0; m.vy = 0; m.dvx = 0; m.dvy = 0;
        m.dev = 0; m.stuckT = 0; m.wallT = 0; m.sideT = 0; m.avoidT = 0; m.detouring = 0;
        m.pushT = 0; m.pressureT = 0; m.moved = false; m.charging = false;
        m.target = null;
      }
      this.moving = false; this.wheeling = false; this.holdT = 0; this.stallT = 0;
      this.creeping = false; this.compressT = 0; this._settleT = 0; this.dressT2 = -99;
      this.column = false; this.latShift = 0; this._pass = null;
      this.farFrac = 0; this.blockFrac = 0; this.meanDev = 0;
      this._stallX = undefined;
      this.dirty = true;
    }

    // ---- ground for the ranks -------------------------------------------------
    // Every slot of the lattice needs free ground under it.  Without this a block
    // ordered onto a shore or a rock edge arrives exactly on the point, half its
    // slots fall in the water and are slid back onto a strip too narrow for them,
    // and those men push each other forever.
    latticeFitsAt(battle, x, y, facing) {
      const files = this.files, ranks = this.latticeRanks, sp = this.spacing, dep = this.depth;
      const fx = Math.cos(facing), fy = Math.sin(facing), rx = -fy, ry = fx;
      const W = battle.W, H = battle.H, M = U.CONFIG.MEMBER_R;   // a man is kept this far inside the border
      for (let i = 0; i < this.slotCount; i++) {
        const along = ((i % files) - (files - 1) / 2) * sp, back = (((i / files) | 0) - (ranks - 1) / 2) * dep;
        const sx = x + rx * along - fx * back, sy = y + ry * along - fy * back;
        if (sx < M || sy < M || sx > W - M || sy > H - M) return false;   // over the border
        if (!battle.passable(sx, sy)) return false;
      }
      return true;
    }

    // nearest spot (16 px steps, up to 256 px away) where the whole lattice fits
    fitLattice(battle, x, y, facing) {
      const STEP = 16, RINGS = 16;
      for (let k = 0; k <= RINGS; k++) {
        for (let i = -k; i <= k; i++) for (let j = -k; j <= k; j++) {
          if (Math.max(Math.abs(i), Math.abs(j)) !== k) continue;
          const px = x + i * STEP, py = y + j * STEP;
          if (px < 8 || py < 8 || px > battle.W - 8 || py > battle.H - 8) continue;
          if (this.latticeFitsAt(battle, px, py, facing)) return { x: px, y: py };
        }
      }
      return null;
    }

    // ---- passages: a block wider than the way ahead closes up to thread it ---------
    // The men cannot stand closer than a body's width, so a block that is wider than
    // the way ahead keeps its order by changing it.  A way only a little narrower than
    // the block is met by the files standing closer; one narrower than that, while
    // there is still room to do so, by laying the lattice out anew with fewer files
    // and more ranks — the same men, nobody crossing the block.  The block threads the
    // passage, and opens out again once its last rank is through.  Where the way is
    // merely tighter than the block's margins the lattice steps sideways instead, to
    // stand squarely in the room there is.  (A block that would trail too far if it
    // closed up as much as the way calls for closes up as far as its depth allows,
    // and squeezes through what is left of the way.)
    updatePassage(battle, dt) {
      const C2 = U.CONFIG, n = this.slotCount;
      if (!n || !(C2.PASS_DEPTH_K > 0 || C2.LAT_RATE > 0)) return;   // close-up switched off: no probing
      const marching = !!(this.dest || this.attackTarget);
      const avMag = Math.sqrt(this.avx * this.avx + this.avy * this.avy);
      if (!this._pass || (battle.tick + this.id) % 3 === 0) {
        const sp = this.spacing, files = this.files, ranks = this.latticeRanks;
        const fx = Math.cos(this.facing), fy = Math.sin(this.facing), rx = -fy, ry = fx;
        // the ground an outer file needs beyond its centre, and what the line needs in all
        const need = sp * C2.BODY_K + C2.PASS_MARGIN;
        const line = Math.max(1, this.column ? this.filesLine : files);
        // (beyond what the line needs in all with room to spare, the width no longer matters)
        const cap = (line - 1) * sp + 2 * need + 32;
        const half = (files - 1) * sp / 2;
        // where the body will be further along its way, and which way it will face.
        // The block looks further ahead by the ground it covers while its places
        // glide into the lattice it may change into (glideLead): closing up for a
        // narrow way takes seconds, and so does opening out — a column does not open
        // out when a narrow way lies that close ahead.  Further ahead than the block
        // is deep, it looks in steps no longer than the block, so that no thin wall
        // lies unseen between where it stands and where it looks
        const lead = C2.PASS_LEAD * this.speed + this.glideLead();
        const nAdv = Math.max(1, Math.ceil(lead / (ranks * this.depth + 2 * need) - 1e-6));
        const adv = this._adv || (this._adv = []);
        adv.length = 0;
        for (let a = 1; a <= nAdv; a++) {
          const off = lead * a / nAdv;
          let qx = this.anchor.x, qy = this.anchor.y, qdx = fx, qdy = fy;
          if (this.path && this._route) {
            const q = this._routePoint(this._routeS + off, this.pathIdx);
            qx = q.x; qy = q.y; qdx = q.dx; qdy = q.dy;
          } else {
            const g = this.dest || (this.attackTarget ? this.attackTarget.centroid() : null);
            if (g) {
              const d = dist(this.anchor.x, this.anchor.y, g.x, g.y) || 1;
              qdx = (g.x - this.anchor.x) / d; qdy = (g.y - this.anchor.y) / d;
              qx += qdx * off; qy += qdy * off;
            }
          }
          // a step of the look that lies to or past a wall is no way at all:
          // there the way is over, not shut (past the border edgeDist answers
          // negatively and _freeSide would read "shut" in the open field).
          // What the way does beside the wall is told by the steps before it,
          // which stand no more than a block's depth further back
          if (battle.edgeDist(qx, qy, need) < need) continue;
          adv.push({ x: qx, y: qy, dx: qdx, dy: qdy });
        }
        let wCur = cap, wAdv = cap, lo = -cap / 2, hi = cap / 2;
        for (let i = 0; i < ranks; i++) {
          const back = (i - (ranks - 1) / 2) * this.depth;
          {   // as the block stands — but a rank standing to or past a wall
              // tells nothing about the way: the way there is over, not shut
            const sx = this.anchor.x - fx * back, sy = this.anchor.y - fy * back;
            if (battle.edgeDist(sx, sy, need) >= need) {
              const wl = this._freeSide(battle, sx, sy, -rx, -ry, need, cap);
              const wr = this._freeSide(battle, sx, sy, rx, ry, need, cap);
              if (wl + wr < wCur) wCur = wl + wr;
              lo = Math.max(lo, need + half - wl); hi = Math.min(hi, wr - need - half);
            }
          }
          // as it will stand at each step of the look further along its way —
          // and a rank shifted to or past a wall is skipped like a step: the
          // way there is over, not shut, and what it does beside the wall is
          // told by the ranks and steps before it, which stand no more than a
          // rank's depth further back
          for (let a = 0; a < adv.length; a++) {
            const q = adv[a];
            const sx = q.x - q.dx * back, sy = q.y - q.dy * back;
            if (battle.edgeDist(sx, sy, need) < need) continue;
            const wl = this._freeSide(battle, sx, sy, -q.dy, q.dx, need, cap);
            const wr = this._freeSide(battle, sx, sy, q.dy, -q.dx, need, cap);
            if (wl + wr < wAdv) wAdv = wl + wr;
          }
        }
        this._pass = { wCur, wAdv, lo, hi, need };
      }
      const P = this._pass, sp = this.spacing;
      const line = Math.max(1, this.column ? this.filesLine : this.files);
      const moving = marching && avMag > 3;
      // f files stand in a way `w` wide when their outer men keep their margin
      const filesIn = (w) => clamp(Math.floor((w - 2 * P.need) / sp) + 1, 1, n);
      // …and the line fits `w` (half a file of give, so it does not flap at the edge)
      const lineFits = (w) => w >= (line - 1) * sp + 2 * P.need - 0.5 * sp;
      // the fewest files the block may close up into: ceil(n / f) ranks against ceil(n / line) now
      const deepest = Math.floor(Math.ceil(n / line) * C2.PASS_DEPTH_K);
      const fewest = deepest >= 1 ? clamp(Math.ceil(n / deepest), 1, line) : line;
      const since = battle.time - this._colT;
      const folding = this._mT < 1;
      if (!this.column) {
        // as few files as the way calls for — but no fewer than the depth allows: a
        // way too narrow for the block to close up for is threaded by the narrowest
        // column it may make, squeezing what is left, not by the open line
        const f = Math.max(filesIn(P.wAdv), fewest);
        if (moving && !lineFits(P.wAdv) && f < line) {
          this.column = true; this._filesAuto = !this.filesOrdered; this.filesOrdered = true;
          this.redeal(f); this._colT = battle.time;
        }
      } else if (lineFits(P.wCur) && lineFits(P.wAdv) && this._mT >= 1 && since > C2.PASS_INT) {
        this.column = false; this.filesOrdered = !this._filesAuto;
        this.redeal(line); this._colT = battle.time;
      } else {
        // the same depth rule as the first fold: a column narrows for a way, but
        // never into a queue — a way too narrow for even its fewest files is
        // squeezed through, not queued for
        const f = Math.max(filesIn(P.wAdv), fewest);
        // a narrower stretch still to come — but one fold at a time: no re-deal
        // while a glide runs, and afterwards only for a strictly narrower way
        if (moving && since > C2.PASS_INT && !lineFits(P.wAdv) && !folding && f < this.files) {
          this.redeal(f); this._colT = battle.time;
        }
      }
      // stand squarely in what room there is
      const limit = (this.files - 1) * sp / 2 + 24;
      const cT = clamp(P.lo <= P.hi ? clamp(0, P.lo, P.hi) : (P.lo + P.hi) / 2, -limit, limit);
      const rate = this.speed * C2.LAT_RATE * dt;
      this.latShift += clamp(cT - this.latShift, -rate, rate);
    }

    // how far the ground stays walkable from (px, py) in the direction (dx, dy) —
    // with `need` px of free ground beyond every point — up to `cap`
    _freeSide(battle, px, py, dx, dy, need, cap) {
      let d = 0;
      // at least 4 px a step, and enough steps to reach the cap: a walk that
      // runs along a wall keeps the wall at the same distance every step, and
      // with a 2 px step and 40 steps it stopped at 80 px and read a corridor
      // 80 px wide where there was open ground (level II OPEN-RANKS: a
      // look-ahead rank 17 px from the map's edge had the whole field read
      // 160 px across, and the line folded for a way that was not there)
      for (let k = 0; k < 120; k++) {
        const q = battle.edgeDist(px + dx * d, py + dy * d, cap + need) - need;
        if (q < 0) break;
        d += Math.max(4, q * 0.8);
        if (d >= cap) return cap;
      }
      return Math.min(d, cap);
    }

    // How much further ahead a block looks for the narrow way: the ground it covers
    // while its places glide into the lattice it may change into — a column into
    // its own frontage again, a line into the narrowest it would close up into.  A
    // deeper lattice stands as much further ahead of the anchor as it gains in
    // depth, so whoever takes its foremost rank comes forward by most of the gain
    // (seven tenths of it: the longest walk is a diagonal one), at what a light jog
    // leaves over the body's pace (glideTime) — and never more than the body covers
    // in the longest glide
    glideLead() {
      const C2 = U.CONFIG, n = Math.max(1, this.slotCount);
      const line = Math.max(1, this.column ? this.filesLine : this.files), ranks = Math.max(1, this.latticeRanks);
      let f = line;
      if (!this.column) {
        const deepest = Math.floor(Math.ceil(n / line) * C2.PASS_DEPTH_K);
        if (deepest >= 1) f = clamp(Math.ceil(n / deepest), 1, line);
      }
      const t = 1.5 / Math.max(0.05, C2.GLIDE_JOG - C2.WALK_ANCHOR) * Math.abs(Math.ceil(n / f) - ranks) * this.depth * 0.7 / Math.max(1, this.speed);
      return this.speed * C2.WALK_ANCHOR * Math.min(t, C2.GLIDE_MAX);
    }

    // Lay the lattice out anew with `files` files.  The men are dealt the places for
    // the least walking in all (assignSlotsLeastWalking), and the places themselves
    // glide there: for a moment every slot travels from where its man stood to where
    // the new lattice puts it, so the block narrows or widens as a body instead of
    // every man being suddenly out of position.  The body keeps its pace; each
    // place takes as long as its own walk needs beside it (glideTime), so nobody is
    // left behind by the change itself, nobody all but stands still while the body
    // marches on, and a short walk is in place long before a long one is.
    redeal(files) {
      const C2 = U.CONFIG, n = this.slotCount, sp = this.spacing, dep = this.depth;
      const files0 = this.files, ranks0 = this.latticeRanks;
      if (!this._mA || this._mA.length < n) { this._mA = new Float32Array(n); this._mB = new Float32Array(n); this._mK = new Float32Array(n); }
      const mA = this._mA, mB = this._mB, mK = this._mK, members = this.members, nm = members.length;
      // where every man stands in lattice terms right now (half-way through an
      // earlier glide included)
      const a0 = new Float32Array(nm), b0 = new Float32Array(nm);
      for (let k = 0; k < nm; k++) {
        const j = members[k].slot;
        if (j < 0) continue;
        let a = ((j % files0) - (files0 - 1) / 2) * sp, b = (((j / files0) | 0) - (ranks0 - 1) / 2) * dep;
        if (this._mT < 1 && j < n) {
          let t = this._mT * mK[j]; if (t > 1) t = 1;
          const tt = t * t * (3 - 2 * t);
          a += (mA[j] - a) * (1 - tt); b += (mB[j] - b) * (1 - tt);
        }
        a0[k] = a; b0[k] = b;
      }
      this.files = clamp(files, 1, Math.max(1, n));
      this.recomputeStats();
      this.assignSlotsLeastWalking();
      // a place nobody holds is where the lattice puts it from the start
      for (let i = 0; i < n; i++) {
        mA[i] = ((i % this.files) - (this.files - 1) / 2) * sp;
        mB[i] = (((i / this.files) | 0) - (this.latticeRanks - 1) / 2) * dep;
        mK[i] = 1e9;
      }
      // each held place starts where the man who now owns it stood a moment ago, and
      // takes as long to travel as that walk needs beside the marching body
      let dur = C2.GLIDE_MIN;
      for (let k = 0; k < nm; k++) {
        const i = members[k].slot;
        if (i >= n || i < 0 || mK[i] !== 1e9) continue;
        const col = (i % this.files) - (this.files - 1) / 2, row = ((i / this.files) | 0) - (this.latticeRanks - 1) / 2;
        mA[i] = a0[k]; mB[i] = b0[k];
        const d = this.glideTime(b0[k] - row * dep, col * sp - a0[k]);
        mK[i] = -d;                     // its own glide's length, for now
        if (d > dur) dur = d;
      }
      // … against the longest: how far into its own glide each place is when that one is done
      for (let i = 0; i < n; i++) if (mK[i] < 0) mK[i] = dur / -mK[i];
      this._mT = 0;
      this._mDur = dur;
      this.computeSlots();
      this.dirty = true;
    }

    // the point at arc length `s` along the route (looking from segment `from` on)
    // and the route's direction there
    _routePoint(s, from) {
      const R = this._route, L = this._routeLen, n = R.length, out = this._rp;
      let j = clamp(from | 0, 0, n - 2);
      while (j < n - 2 && s > L[j + 1]) j++;
      const a = R[j], b = R[j + 1], segL = L[j + 1] - L[j] || 1;
      const t = clamp((s - L[j]) / segL, 0, 1);
      out.x = a.x + (b.x - a.x) * t; out.y = a.y + (b.y - a.y) * t;
      out.dx = (b.x - a.x) / segL; out.dy = (b.y - a.y) / segL;
      return out;
    }

    // ---- following a route: pure pursuit by arc length ------------------------
    // The body keeps its place on the route by projecting itself onto it — never
    // backwards — and steers for a point a little further along.  The look-ahead is
    // short where the ground is tight, so a passage is threaded and not cut, and long
    // in the open, so the line is smooth.
    _setRoute(route, x, y) {
      this.path = route; this.pathIdx = 0;
      if (!route) { this._route = null; return; }
      const R = this._route || (this._route = []);
      R.length = 0; R.push({ x, y });
      for (let i = 0; i < route.length; i++) R.push(route[i]);
      const L = this._routeLen || (this._routeLen = []);
      L.length = R.length; L[0] = 0;
      for (let i = 1; i < R.length; i++) L[i] = L[i - 1] + dist(R[i - 1].x, R[i - 1].y, R[i].x, R[i].y);
      this._routeS = 0; this._routeOff = 0;
    }

    // returns the distance still to travel along the route
    _pursue(battle) {
      const R = this._route, L = this._routeLen, n = R.length;
      const ax = this.anchor.x, ay = this.anchor.y;
      // the nearest point on this leg and the two after it: at a corner the next leg
      // can be the nearer one
      let best = this.pathIdx, bestOff = Infinity, bestS = this._routeS;
      const last = Math.min(n - 2, this.pathIdx + 2);
      for (let k = this.pathIdx; k <= last; k++) {
        const a = R[k], b = R[k + 1];
        const dx = b.x - a.x, dy = b.y - a.y, l2 = dx * dx + dy * dy || 1;
        const t = clamp(((ax - a.x) * dx + (ay - a.y) * dy) / l2, 0, 1);
        const off = dist(ax, ay, a.x + dx * t, a.y + dy * t);
        if (off < bestOff) { best = k; bestOff = off; bestS = L[k] + Math.sqrt(l2) * t; }
      }
      // progress along the route is one-way
      if (bestS >= this._routeS) { this.pathIdx = best; this._routeS = bestS; }
      this._routeOff = bestOff;
      const C2 = U.CONFIG, sEnd = L[n - 1];
      const room = battle.clearanceAt(ax, ay) - C2.TILE / 2;
      const look = clamp(room * C2.LOOK_ROOM, C2.LOOK_MIN, Math.max(C2.LOOK_MIN, this.boundRadius * C2.LOOK_MAX_K));
      const q = this._routePoint(Math.min(sEnd, this._routeS + look), this.pathIdx);
      this._look.x = q.x; this._look.y = q.y;
      return Math.max(0, sEnd - this._routeS);
    }

    // ---- anchor motion: the body walks where it looks, at a pace a man can hold ----
    updateAnchor(dt, battle) {
      const C2 = U.CONFIG;
      const ax = this.anchor.x, ay = this.anchor.y;
      const sp = this.spacing, nM = this.members.length;

      if (this.attackTarget && (this.attackTarget.removed || this.attackTarget.members.length === 0)) {
        this.attackTarget = null;
        this._foeNear = undefined;
        const near = battle.nearestEnemyFormation(this);
        if (near && dist(ax, ay, near.anchor.x, near.anchor.y) < 600) this.attackTarget = near;
      }

      // ---- where the body is going ----
      let goal = null, attacking = false;
      this._atFoe = false;
      if (this.attackTarget) {
        const e = this.attackTarget.centroid();
        const ux0 = e.x - ax, uy0 = e.y - ay;
        const dE = Math.sqrt(ux0 * ux0 + uy0 * uy0) || 1;
        // how far away is the NEAREST enemy body, measured from here along the line to it?
        // (the block advances until its own front rank is within fighting reach of that)
        if (this._foeNear === undefined || (battle.tick + this.id) % 5 === 0) {
          const dxu = ux0 / dE, dyu = uy0 / dE;
          let best = Infinity;
          const em = this.attackTarget.members;
          for (let i = 0; i < em.length; i++) {
            const p = (em[i].x - ax) * dxu + (em[i].y - ay) * dyu;
            if (p < best) best = p;
          }
          this._foeNear = best;
        }
        const frontOff = ((this.latticeRanks - 1) / 2) * this.depth * (this.compressT > 0 ? 0.88 : 1);
        const gap = !U.TYPES[this.type].melee ? U.TYPES[this.type].range * 0.8 : this.spacing * 0.9;
        const lead = this._foeNear - frontOff - gap;
        this._atFoe = lead <= this.spacing * 2.5;
        attacking = true;
        if (lead > 0.5) {
          const k = lead / dE;
          goal = { x: ax + ux0 * k, y: ay + uy0 * k };
          attacking = true;
        }
      } else if (this.dest) {
        if (dist(ax, ay, this.dest.x, this.dest.y) <= 0.5) { this.dest = null; this.avx = 0; this.avy = 0; }
        else goal = { x: this.dest.x, y: this.dest.y };
      }

      // A friend has right of way: the body walks to the holding point and stands
      // there until the friend is through.  (Set by Battle.updateTraffic; cleared
      // there too — never here.)  The holding point is a place to wait, not an
      // order: while the body is held, nothing below may cut it back or "arrive" at
      // it, or the block takes its waiting place for its destination and forgets
      // where it was going.
      let held = false, waiting = false, yielding = false;
      if (this._holdback && goal) {
        yielding = true;
        if (dist(ax, ay, this._holdback.x, this._holdback.y) > 6) {
          goal = { x: this._holdback.x, y: this._holdback.y };
          held = true;
        } else {
          goal = null; this.avx *= 0.5; this.avy *= 0.5;   // stand
          waiting = true;
        }
      }

      // Ground for the order point.  A friendly block parked on it is not walked
      // through: the order ends at that block's edge, at the nearest free ground on
      // this side of it.  A friend merely passing through the point is waited out:
      // the body walks to the edge of its ground and stands, order in hand, and goes
      // on when the way is clear.  (Never while held: a holding point is not an
      // order.)  Looked at every fifth tick: a friend on the march moves the edge.
      let waitPt = null;
      if (goal && !held) {
        if (!this._goalWaitPt || (battle.tick + this.id) % 5 === 0) {
          const avoid = battle.unitBlocker ? battle.unitBlocker(this) : null;
          let p = null, cut = attacking;
          if (avoid && avoid.blocked(goal.x, goal.y)) {
            p = battle.nearestOpenTile(goal.x, goal.y, avoid.blocked, ax, ay);
            // ends the order: a friend parked there, or one that has stood in the
            // way for good while; a friend on the march is only waited out
            cut = cut || avoid.parkedAt(goal.x, goal.y) ||
              (this._goalWaitT > U.CONFIG.GOAL_WAIT_MAX && avoid.restingAt(goal.x, goal.y));
          }
          if (p && cut) {
            this._goalWaitPt = null;
            goal = { x: p.x, y: p.y };
            if (!attacking) this.dest = { x: p.x, y: p.y };
          } else this._goalWaitPt = p;
        }
        waitPt = this._goalWaitPt;
      } else this._goalWaitPt = null;
      this._goalWaitT = waitPt ? (this._goalWaitT || 0) + dt : 0;
      if (waitPt) {
        // a friend is passing through the order point: stand at the edge of its
        // ground, the order intact, until it has gone by
        if (dist(ax, ay, waitPt.x, waitPt.y) > 6) { goal = { x: waitPt.x, y: waitPt.y }; held = true; }
        else { goal = null; this.avx *= 0.5; this.avy *= 0.5; waiting = true; }
      }
      // how long the body has stood at a holding point (Battle.updateTraffic lets
      // it go after YIELD_MAX)
      this._yieldWait = yielding ? (this._yieldWait || 0) + dt : 0;
      // (held at a holding point, or waiting at the order point, the block keeps
      // the route of its order: a holding point is walked to in a straight line)
      if (goal && !held) {
        const key = (attacking ? "a" + this.attackTarget.id : "m" + ((goal.x / 8) | 0) + "," + ((goal.y / 8) | 0));
        // A new order decides how the block travels, once, and plans its route at
        // once.  Short hops slide sideways / backwards keeping their facing; only a
        // real march turns.  (An order that merely creeps a few px — AI standoff
        // shuffles — is the same order and keeps its policy.)
        const fresh = key !== this._pathKey;
        if (fresh) {
          this._pathKey = key; this._pathTime = battle.time;
          if (!this.path) this._planPending = true;     // no route in hand for this order yet
          const jump = !this._prevGoal ||
            dist(goal.x, goal.y, this._prevGoal.x, this._prevGoal.y) > Math.max(30, this.boundRadius * 0.5);
          if (jump || !this.moving) {
            const dGoal = dist(ax, ay, goal.x, goal.y);
            const range = Math.max(C2.SIDE_MIN, this.boundRadius * C2.SIDE_RANGE);
            this.keepFacing = !attacking && dGoal <= range;
          }
        }
        this._prevGoal = goal;
        // Afterwards the route is looked at again every 1.5 s, each block in its own
        // tick — sooner when the body has been shoved off it.  One route per block:
        // the search weighs a squeeze, a detour and a friend's ranks against each
        // other, so the block threads a passage with the room it needs, rounds a
        // friend when that is cheap and goes through its ranks when it is not.
        const review = battle.tick % C2.REPLAN_TICKS === (this.id * 11) % C2.REPLAN_TICKS;
        const stray = !!(this.path && this._route && this._routeOff > Math.max(40, this.boundRadius * 0.8));
        if (fresh || this._replan || review || stray) {
          const route = battle.planRoute(this, goal.x, goal.y);
          if (route === undefined) this._replan = true;           // out of search time this tick
          else {
            this._replan = false; this._planPending = false;
            let take = true;
            // an existing route is kept unless the fresh one is clearly better: a
            // friend drifting about must not make the block waver between two ways
            if (!fresh && !stray && !attacking && this.path && this._route) {
              const old = battle.routeCost(this);
              take = old < 0 || battle.lastPlan.cost < old * (1 - C2.REPLAN_GAIN);
            }
            if (take) this._setRoute(route, ax, ay);
          }
        }
      } else if (!this.dest && !this.attackTarget) {
        // no order in hand at all
        this._pathKey = null; this._prevGoal = null; this.path = null; this._replan = false;
      }

      // travel target: a point a little ahead on the route, or the goal itself when
      // the way is straight
      let tx = goal ? goal.x : ax, ty = goal ? goal.y : ay;
      let dRem = goal ? dist(ax, ay, goal.x, goal.y) : 0;   // distance still to travel
      if (goal && !held && this.path && this._route) {
        dRem = this._pursue(battle);
        tx = this._look.x; ty = this._look.y;
      }

      // ---- the body votes: men lagging behind, or blocked by a wall of bodies, slow the anchor ----
      // ranks parting for a friend, or closing again after one (five seconds of
      // grace): a wing's places have moved sideways by as much as the lane is
      // wide, and a man on his way out or home is no straggler.  What leaves a
      // man behind is the body's own march: while a lane is open, or just
      // closed, only the fore-and-aft part of a man's miss is judged
      const laneTol = this.laneHalf || 0;
      let far = 0, blocked = 0, foe = 0;
      for (let i = 0; i < nM; i++) {
        const mm = this.members[i];
        if (laneTol > 0 ? mm.devFore > sp * 3 : mm.dev > sp * 3) far++;
        if (mm.pushT > 0) blocked++;
        if (mm.pressureT > 0) foe++;          // in contact with an enemy: a fight, not a jam
      }
      const farFrac = nM ? far / nM : 0, blockFrac = nM ? blocked / nM : 0;
      this.farFrac = farFrac; this.blockFrac = blockFrac;
      let bodyMul = 1;
      this.bodyDrag = false;
      if (farFrac > 0.08) { bodyMul = clamp(1 - (farFrac - 0.08) / 0.17, 0, 1); this.bodyDrag = true; }
      // a block that has closed up into a column is pressing the walls by design:
      // pressing is not jamming, and the body walks on
      if (this.column) {
        if (blockFrac > 0.6) {
          const b2 = clamp(1 - (blockFrac - 0.6) / 0.3, 0, 1);
          if (b2 < bodyMul) bodyMul = b2;
        }
        bodyMul = Math.max(bodyMul, 0.3);
      }
      // never wait forever on stragglers that cannot come: after a while, creep on
      if (farFrac > 0.25 && blockFrac <= 0.3) {
        this.holdT += dt;
        if (this.holdT > C2.HOLD_MAX) bodyMul = Math.max(bodyMul, 0.5);
      } else this.holdT = 0;
      // never freeze for good: a body that has stood on one spot for a while with
      // somewhere to go — ranks jammed on a shore, wedged in a pass — walks on.
      // Not while it is fighting: then the standstill is the enemy's doing.
      this.creeping = false; this._creepMul = 0;
      if (goal && foe === 0 && (!attacking || !this._atFoe) && this.stallT > C2.STALL_CREEP) {
        const k = clamp((this.stallT - C2.STALL_CREEP) / (C2.STALL_FREE - C2.STALL_CREEP), 0, 1);
        bodyMul = Math.max(bodyMul, 0.4 + 0.6 * k);
        this._creepMul = 0.4 + 0.6 * k;
        this.creeping = true;
      }

      // ---- move the body ----
      const terr = battle.terrainSpeedAt(ax, ay);
      const vWalk = this.speed * C2.WALK_ANCHOR * terr;
      let tvx = 0, tvy = 0;
      this.wheeling = false;
      if (goal) {
        if (this.keepFacing) {
          // translate toward the target without turning; ease into the stop
          const dx = tx - ax, dy = ty - ay;
          const d = Math.sqrt(dx * dx + dy * dy) || 1;
          const vFull = this.speed * C2.SIDE_ANCHOR * terr * bodyMul;
          const vStop = Math.sqrt(2 * (this.speed * C2.SIDE_ANCHOR / C2.ANCHOR_DECEL) * Math.max(0, dRem - 0.3));
          const v = this._planPending ? 0 : Math.min(vFull, vStop, d / dt);
          tvx = (dx / d) * v; tvy = (dy / d) * v;
        } else {
          // march: face the way of travel at the block's wheel rate, step off once aligned.
          // In a fight the facing is frozen (a block wrestling does not pivot after
          // a shifting centroid) unless the new goal is well away from where it looks.
          const dT = dist(ax, ay, tx, ty) || 1;
          const ux = (tx - ax) / dT, uy = (ty - ay) / dT;
          const wantFace = Math.atan2(uy, ux);
          const diff = normA(wantFace - this.facing);
          const turnMax = this.turnRate * terr * dt;
          const wrestling = (this.inContactT > 0 || this._atFoe) && Math.abs(diff) < 0.9;
          if (!wrestling) this.facing = normA(this.facing + clamp(diff, -turnMax, turnMax));
          const align = Math.abs(normA(wantFace - this.facing));
          this.wheeling = align > 0.3;
          const vFull = vWalk * bodyMul;
          const vStop = Math.sqrt(2 * (vWalk / C2.ANCHOR_DECEL) * Math.max(0, dRem - 0.3));
          let v = align > C2.TURN_INPLACE ? 0 : vFull * clamp(Math.cos(align), 0.35, 1);
          v = Math.min(v, vStop);
          // a new order whose route is not searched yet (this tick's search went
          // to others): stand, never step off blind — it is planned next tick
          if (this._planPending) v = 0;
          // ranks parting for a friend, or closing after one: the wings want their
          // walk sideways just now, so for those few seconds the body takes a slow
          // pace (the lane widens at what is left of the men's walk: computeSlots)
          if (this.laneHalf > 0 && this._laneW > 0.5 && this._laneW < this.laneHalf - 0.5) v = Math.min(v, vWalk * C2.LANE_PACE);
          // (the lattice being laid out anew — closing up for a passage, opening out
          // after it — costs the body nothing: each place takes as long as its own
          // walk needs beside the marching body, Formation.glideTime)
          // a friend ahead in the same stream sets the pace (Battle.updateTraffic):
          // the gap to it is kept, not closed — unless the body has stood so long
          // at it that it must creep on
          if (this._leader) {
            const follow = Math.max(0, this._leadV + C2.FOLLOW_GAIN * this._leadGap);
            v = Math.min(v, this.creeping ? Math.max(follow, vFull * this._creepMul) : follow);
          }
          // a corner is taken on the circle the look-ahead point lays through the body,
          // and never faster than the body can wheel round that circle
          if (this.path && dRem > this.boundRadius) {
            const curve = 2 * Math.sin(align) / Math.max(8, dT);
            if (curve > 1e-4) v = Math.min(v, this.turnRate * terr / curve);
          }
          // the body walks where it looks — but on the last stretch it settles onto
          // the exact order point even if the facing is a few degrees off
          let dirx = Math.cos(this.facing), diry = Math.sin(this.facing);
          if (align < 1.2 && dRem < 2 * this.boundRadius + 1 && !attacking) {
            const k = clamp(1 - dRem / (2 * this.boundRadius + 1), 0, 1);
            dirx += (ux - dirx) * k; diry += (uy - diry) * k;
            const dl = Math.sqrt(dirx * dirx + diry * diry) || 1;
            dirx /= dl; diry /= dl;
          }
          tvx = dirx * v; tvy = diry * v;
        }
      }
      // acceleration-limited anchor: no teleport starts, no glide stops
      {
        const dvx = tvx - this.avx, dvy = tvy - this.avy;
        const dvT = Math.sqrt(dvx * dvx + dvy * dvy);
        const cap = ((tvx * tvx + tvy * tvy) > (this.avx * this.avx + this.avy * this.avy)
          ? vWalk / C2.ANCHOR_ACCEL : vWalk / C2.ANCHOR_DECEL) * dt;
        if (dvT <= cap || dvT === 0) { this.avx = tvx; this.avy = tvy; }
        else { const k = cap / dvT; this.avx += dvx * k; this.avy += dvy * k; }
        this.anchor.x += this.avx * dt;
        this.anchor.y += this.avy * dt;
      }
      // arrival: land exactly on the order point (never a holding point: that is a
      // wait, not an order)
      if (goal && !attacking && !held) {
        const dNow = dist(this.anchor.x, this.anchor.y, goal.x, goal.y);
        const step = Math.sqrt(this.avx * this.avx + this.avy * this.avy) * dt;
        if (dNow <= Math.max(0.6, step + 0.05)) {
          // the ranks must have ground: if the lattice as it stands overhangs water
          // or rock (a shore reached by another way than the order foresaw), the
          // block sidles on to the nearest spot where all of it fits
          const fa = this.destFacing != null ? this.destFacing : this.facing;
          const fit = this.latticeFitsAt(battle, goal.x, goal.y, fa) ? null : this.fitLattice(battle, goal.x, goal.y, fa);
          if (fit && dist(fit.x, fit.y, goal.x, goal.y) > 0.6) {
            this.dest = { x: fit.x, y: fit.y };
            this.path = null; this._pathKey = null; this._prevGoal = null;
          } else {
            this.anchor.x = goal.x; this.anchor.y = goal.y;
            this.avx = 0; this.avy = 0;
            this.dest = null;
          }
        }
      }

      // ---- dressing ranks: after a placement, wheel onto the drawn facing once the body has closed up ----
      // (not while the body stands at a holding point or a wait, for a friend)
      if (!goal && !waiting && this.destFacing != null) {
        const settled = !nM || this.meanDev < sp * 0.5;
        this._settleT += dt;
        if (settled || this._settleT > 3) {
          const diff = normA(this.destFacing - this.facing);
          const turnMax = this.turnRate * dt;
          this.facing = normA(this.facing + clamp(diff, -turnMax, turnMax));
          this.wheeling = Math.abs(diff) > 0.02;
          if (Math.abs(diff) < 0.01) {
            this.facing = normA(this.destFacing);
            this.destFacing = null; this.destFacingHold = false;
            this.wheeling = false;
          }
        }
      } else this._settleT = 0;
      const avMag = Math.sqrt(this.avx * this.avx + this.avy * this.avy);
      this.moving = !!goal || avMag > 0.5 || this.wheeling;

      // ---- stall clock: how long the body has stayed within half its radius of one
      // spot while it had somewhere to go (a wheel into position is not a stall) ----
      // (a queue behind a block that traffic holds up is not a stall)
      if (goal && !this.wheeling && !this._queueWait) {
        if (this._stallX === undefined || dist(this.anchor.x, this.anchor.y, this._stallX, this._stallY) > Math.max(24, this.boundRadius * 0.5)) {
          this._stallX = this.anchor.x; this._stallY = this.anchor.y; this.stallT = 0;
        } else this.stallT += dt;
      } else { this._stallX = undefined; this.stallT = 0; }

      // ---- closing gaps after casualties: only when halted, out of contact, and the dying has stopped ----
      if (!goal && avMag < 0.5 && this.destFacing == null && nM &&
          this.inContactT <= 0 && this.deathT > 1.2 && !this._compactDone &&
          battle.time - this.compactT2 > C2.COMPACT_INT &&
          this.freeSlots.length > Math.max(2, this.slotCount * C2.COMPACT_FRAC)) {
        this.compactRanks();
        this.compactT2 = battle.time;
      }

      // ---- dressing ranks after a march: men a wheel or a squeeze left on the wrong
      // side of comrades in place cannot push through them (bodies are hard); once
      // the body has stood still a moment they take the nearest free places ----
      if (!goal && avMag < 0.5 && this.destFacing == null && nM && !this.wheeling &&
          this.state !== "routing" && this.inContactT <= 0) {
        this._dressT += dt;
        if (!this._dressDone && this._dressT > C2.DRESS_WAIT && battle.time - this.dressT2 > C2.DRESS_INT &&
            (battle.tick + this.id) % 15 === 0 && this.dressNeeded()) {
          if (!this.dressRanks()) this._dressDone = true;
          this.dressT2 = battle.time;
        }
      } else { this._dressT = 0; this._dressDone = false; }

      // how far the nearest enemy block is, edge-to-edge (gates per-member acquisition)
      if ((battle.tick + this.id) % 10 === 0) {
        const near = battle.nearestEnemyFormation(this);
        this.enemyGap = near
          ? dist(this.anchor.x, this.anchor.y, near.anchor.x, near.anchor.y) - this.boundRadius - near.boundRadius
          : 9999;
      }
      this.updatePassage(battle, dt);
      if (this._mT < 1) this._mT = Math.min(1, this._mT + dt / this._mDur);
      this.computeSlots();
    }

    // ---- closing gaps after casualties: men close up along their own file ----
    // Whoever has a hole in front of him steps forward into it; nobody changes
    // file, so nobody ever crosses the block to reach a gap.  Holes at the back
    // stay holes until the block is down to a remnant.
    compactRanks() {
      const n = this.members.length, files = this.files;
      if (!n) return;
      if (n < this.slotCount * 0.5) {
        // a remnant: re-lay the lattice around the survivors (nearest-fit, nobody crosses)
        this.slotCount = n;
        this.recomputeStats();
        this.assignSlotsNearest();
        this.dirty = true;
        this._compactDone = true;
        return;
      }
      const order = new Map();      // file -> the men standing in it
      for (const m of this.members) {
        const c = m.slot % files;
        const l = order.get(c);
        if (l) l.push(m); else order.set(c, [m]);
      }
      let moved = 0;
      for (const list of order.values()) {
        list.sort((a, b) => a.slot - b.slot);          // front first
        for (let k = 0; k < list.length; k++) {
          const want = k * files + (list[k].slot % files);
          if (want !== list[k].slot) { list[k].slot = want; list[k].compactFlash = 0.5; moved++; }
        }
      }
      const occupied = new Uint8Array(this.slotCount);
      for (const m of this.members) occupied[m.slot] = 1;
      this.freeSlots.length = 0;
      for (let i = 0; i < this.slotCount; i++) if (!occupied[i]) this.freeSlots.push(i);
      this.dirty = true;
      if (!moved) this._compactDone = true;      // nothing left to close: wait for the next death
    }

    // ---- dressing ranks after a march ------------------------------------------------
    // A sharp wheel, or a squeeze past water, can leave men on the wrong side of
    // comrades who are already in place.  Hard bodies cannot push through them, so
    // the block would stand with a hollow flank for good.  Once the body has been at
    // rest a moment, every jammed man far from his place is given the free place
    // nearest to where he stands, in the rank he stands in: the men of that rank
    // shuffle along it by a file or two, nobody crosses the block, men in place keep
    // their rank, and a man who is merely late (still walking in) keeps his place.
    // Returns how many men were re-seated; 0 when nothing would be gained, and the
    // caller stops asking until the body moves again.
    dressNeeded() {
      const C2 = U.CONFIG, lim = this.spacing * C2.DRESS_DEV;
      const long = this._dressT > C2.DRESS_LONG;
      for (const m of this.members) if (m.dev > lim && (long || m.stuckT > C2.DRESS_STUCK)) return true;
      return false;
    }

    dressRanks() {
      const C2 = U.CONFIG;
      const members = this.members, n = members.length;
      const files = this.files, ranks = this.latticeRanks, sp = this.spacing, dep = this.depth, nS = this.slotCount;
      if (!n || !files || !nS || !ranks) return 0;
      const comp = this.compressT > 0 ? 0.88 : 1.0;
      const fx = Math.cos(this.facing), fy = Math.sin(this.facing), rx = -fy, ry = fx;
      const ax = this.anchor.x, ay = this.anchor.y;
      const lim = sp * C2.DRESS_DEV, long = this._dressT > C2.DRESS_LONG;
      const nInRow = (r) => Math.min(files, nS - r * files);          // places in that rank
      const vRow = (r) => -(r - (ranks - 1) / 2) * dep * comp;        // its line, in the body's frame
      const uOf = new Float32Array(n), vOf = new Float32Array(n);
      const mover = new Uint8Array(n);                 // re-seated …
      const pinned = new Uint8Array(n);                // … late but walking: keeps his exact place
      const rowMen = [], rowFree = [], taken = new Uint8Array(nS);
      for (let r = 0; r < ranks; r++) { rowMen.push([]); rowFree.push([]); }
      let any = false;
      for (let i = 0; i < n; i++) {
        const m = members[i];
        const dx = m.x - ax, dy = m.y - ay;
        uOf[i] = dx * rx + dy * ry; vOf[i] = dx * fx + dy * fy;
        const hasPlace = m.slot >= 0 && m.slot < nS;
        const row = clamp(Math.round(-vOf[i] / (dep * comp) + (ranks - 1) / 2), 0, ranks - 1);
        if (!hasPlace || (m.dev > lim && (long || m.stuckT > C2.DRESS_STUCK))) { mover[i] = 1; any = true; rowMen[row].push(i); }
        else if (m.dev > lim) pinned[i] = 1;
        else rowMen[clamp((m.slot / files) | 0, 0, ranks - 1)].push(i);
      }
      if (!any) return 0;
      // the places each rank may hand out: all of its own, less those held by a late walker
      for (let i = 0; i < n; i++) if (pinned[i]) taken[members[i].slot] = 1;
      for (let r = 0; r < ranks; r++) for (let k = 0; k < nInRow(r); k++) if (!taken[r * files + k]) rowFree[r].push(r * files + k);
      // a rank with more men than places.  First choice: the men between a re-seated
      // man and an empty place in another rank step up into it, one rank each — the
      // way a file closes up after a casualty — and he takes the place this opens in
      // the rank where he stands.  Only when no empty place can be reached that way
      // is he passed to the nearest rank with room.
      const holder = new Int32Array(nS).fill(-1);
      for (let i = 0; i < n; i++) if (!mover[i] && members[i].slot >= 0 && members[i].slot < nS) holder[members[i].slot] = i;
      const slotU = (s) => (s % files - (files - 1) / 2) * sp * comp;
      const chainTouched = new Uint8Array(ranks), noChain = new Uint8Array(n);
      for (let r = 0; r < ranks; r++) {
        let guard = 0;
        while (rowMen[r].length > rowFree[r].length && guard++ < n + 8) {
          const mi = rowMen[r].find((i) => mover[i] && !noChain[i]);
          if (mi === undefined) break;
          const holes = [];
          for (let s = 0; s < nS; s++) if (holder[s] < 0 && ((s / files) | 0) !== r) holes.push(s);
          holes.sort((a, b) => (Math.abs(((a / files) | 0) - r) - Math.abs(((b / files) | 0) - r)) ||
            (Math.abs(slotU(a) - uOf[mi]) - Math.abs(slotU(b) - uOf[mi])));
          let chained = false;
          for (const hole of holes) {
            const d = Math.sign(r - ((hole / files) | 0));     // from the empty place toward the man's rank
            const path = [];
            let cur = hole;
            for (let rr = ((hole / files) | 0) + d; rr >= 0 && rr < ranks; rr += d) {
              let s = -1, bd = Infinity;                 // the man of this rank nearest the place steps into it
              for (const i of rowMen[rr]) {
                if (mover[i]) continue;
                const dd = Math.abs(uOf[i] - slotU(cur));
                if (dd < bd) { bd = dd; s = i; }
              }
              if (s < 0) break;
              path.push([rr, s, (cur / files) | 0]);
              cur = members[s].slot;
              if (rr === r) { chained = true; break; }
            }
            if (!chained) continue;
            for (const [from, s, to] of path) {
              rowMen[from].splice(rowMen[from].indexOf(s), 1);
              rowMen[to].push(s);
              chainTouched[from] = 1; chainTouched[to] = 1;
            }
            break;
          }
          if (chained) continue;
          noChain[mi] = 1;
          let best = -1, bestD = Infinity, bestR = -1;
          for (const i of rowMen[r]) {
            if (!mover[i]) continue;
            for (let dir = -1; dir <= 1; dir += 2) {
              for (let r2 = r + dir; r2 >= 0 && r2 < ranks; r2 += dir) {
                if (rowMen[r2].length < rowFree[r2].length) {
                  const dd = Math.abs(vOf[i] - vRow(r2));
                  if (dd < bestD) { bestD = dd; best = i; bestR = r2; }
                  break;
                }
              }
            }
          }
          if (best < 0) break;
          rowMen[r].splice(rowMen[r].indexOf(best), 1);
          rowMen[bestR].push(best);
        }
      }
      // along each rank, in order: the men standing there take its places left to right
      const newSlot = new Int32Array(n).fill(-1);
      for (let r = 0; r < ranks; r++) {
        const list = rowMen[r];
        if (!chainTouched[r] && !list.some((i) => mover[i])) continue;   // nothing to make room for: the rank keeps its places
        list.sort((a, b) => uOf[a] - uOf[b]);
        for (let k = 0; k < list.length && k < rowFree[r].length; k++) newSlot[list[k]] = rowFree[r][k];
      }
      for (let i = 0; i < n; i++) if (newSlot[i] < 0) newSlot[i] = members[i].slot;   // untouched ranks and late walkers
      // worth it only if the jammed men end up markedly nearer than they stand now
      const place = (s) => {
        const col = s % files, row = (s / files) | 0;
        return [ax + rx * (col - (files - 1) / 2) * sp * comp - fx * vRow(row),
                ay + ry * (col - (files - 1) / 2) * sp * comp - fy * vRow(row)];
      };
      let before = 0, after = 0;
      for (let i = 0; i < n; i++) {
        if (!mover[i]) continue;
        const m = members[i], p = place(newSlot[i]);
        before += m.dev; after += Math.hypot(p[0] - m.x, p[1] - m.y);
      }
      if (!(after <= before * C2.DRESS_GAIN)) return 0;
      let changed = 0;
      for (let i = 0; i < n; i++) {
        if (newSlot[i] === members[i].slot) continue;
        members[i].slot = newSlot[i]; changed++;
      }
      this.freeSlots.length = 0;
      const occupied = new Uint8Array(nS);
      for (const m of members) if (m.slot >= 0 && m.slot < nS) occupied[m.slot] = 1;
      for (let i = 0; i < nS; i++) if (!occupied[i]) this.freeSlots.push(i);
      this.dirty = true;
      return changed;
    }

    // ---- cohesion: derived from slot deviation, decayed shock ----
    updateCohesion(dt, battle) {
      const n = this.members.length;
      if (!n) return;
      let sum = 0;
      for (let i = 0; i < n; i++) sum += this.members[i].dev;
      const mean = sum / n;
      this.meanDev = mean;
      // wide tolerance while squeezing past obstacles or in melee, and while the
      // ranks are held open for a faster friend: the empty lane is the order, not disorder
      // the window opens with the parting and stays open until the wings are
      // home: how long the farthest wing man needs to walk back, from the clock
      const opening = ((this.laneHalf > 0 || this.laneT > 0) && this._laneT0 != null &&
        battle.time - this._laneT0 < 1.2 + (this.laneHalf * 2) / Math.max(12, this.speed * 0.5)) ||
        this._mT < 1;      // a fold into fewer files: the slots themselves are gliding
      const tol = this.spacing * (this.inContactT > 0 ? 4.5 :
        (this.bodyDrag || opening ? 4.5 + (this.laneHalf / this.spacing) * 0.9 + (this._mT < 1 ? 1.2 : 0)
          : this.column ? 3.6 : 2.4));
      const geo = clamp(1 - mean / tol, 0, 1);
      this.shock = Math.max(0, this.shock - 0.35 * dt);
      const val = clamp(geo - this.shock, 0, 1) * 100;
      this.cohesion += (val - this.cohesion) * Math.min(1, dt * 4);
    }

    // ---- morale: events, drains, rally, states ----
    updateMorale(dt, battle) {
      const n = this.members.length;
      if (!n) return;
      this.deathT += dt;
      this.inContactT = Math.max(0, this.inContactT - dt);
      this.flankContactT = Math.max(0, this.flankContactT - dt);
      this.compressT = Math.max(0, this.compressT - dt);
      this.anticipateT = Math.max(0, this.anticipateT - dt);

      if (this.state === "routing") {
        // rally logic: no enemies nearby -> recover; friendly presence accelerates
        const near = battle.nearestEnemyFormation(this);
        const d = near ? dist(this.anchor.x, this.anchor.y, near.anchor.x, near.anchor.y) : 9999;
        if (d > 380) {
          let rate = 2.5;
          let friends = 0;
          for (const f of this.army.formations) {
            if (f !== this && f.state === "steady" && dist(this.anchor.x, this.anchor.y, f.anchor.x, f.anchor.y) < 400) friends++;
          }
          if (friends >= 1) rate += 1.5;
          this.morale += rate * dt;
          if (this.morale >= U.CONFIG.RALLY_AT) {
            this.state = "steady";
            this.shock = 0.35;
            const c = this.centroid();
            this.anchor.x = c.x; this.anchor.y = c.y;
            this.avx = 0; this.avy = 0;
            this.dest = null; this.attackTarget = null; this.destFacing = null; this.destFacingHold = false;
            this.path = null; this._pathKey = null; this._prevGoal = null;
            this.recomputeStats();
            // the rallied men take the nearest places in the ranks
            this.assignSlotsNearest();
            this.computeSlots();
            battle.hook("onRally", this);
          }
        }
        return;
      }

      // charge anticipation: enemy cavalry bearing down on us
      if (this.anticipateT <= 0) {
        for (const ef of battle.formations) {
          if (ef.army === this.army || ef.chargingCount < 4 || ef.state === "routing") continue;
          const d = dist(this.anchor.x, this.anchor.y, ef.anchor.x, ef.anchor.y);
          if (d < 340) {
            let avgMom = 0, cnt = 0;
            for (const m of ef.members) if (m.charging) { avgMom += clamp(m.chargeDist / 260, 0, 1); cnt++; }
            avgMom = cnt ? avgMom / cnt : 0;
            this.morale -= 4 + 10 * avgMom;
            this.compressT = 1.2;
            this.anticipateT = 4;
            battle.hook("onAnticipate", this, avgMom);
            if (this.morale < U.CONFIG.ROUTE_AT) this.setRouting(battle);
            break;
          }
        }
      }

      // allied rout panic (checked ~2x/sec)
      if ((battle.tick & 15) === (this.id & 15)) {
        for (const f of this.army.formations) {
          if (f !== this && f.state === "routing" &&
              dist(this.anchor.x, this.anchor.y, f.anchor.x, f.anchor.y) < 300) {
            this.morale -= 2.5 * dt;
            break;
          }
        }
      }

      // exhaustion drain
      let st = 0;
      for (const m of this.members) st += m.stamina;
      if (st / n < 0.25) this.morale -= 0.8 * dt;

      // calm recovery
      if (this.deathT > 4 && this.inContactT <= 0 && this.morale < this.moraleBase) {
        this.morale += 1.2 * dt;
      }
      this.morale = clamp(this.morale, 0, 100);

      // state transitions
      if (this.morale < U.CONFIG.ROUTE_AT) this.setRouting(battle);
      else if (this.morale < U.CONFIG.WAVER_AT) { if (this.state !== "wavering") { this.state = "wavering"; battle.hook("onWaver", this); } }
      else if (this.state !== "steady") this.state = "steady";
    }

    setRouting(battle) {
      if (this.state === "routing") return;
      this.state = "routing";
      this.attackTarget = null; this.dest = null; this.destFacing = null; this.destFacingHold = false;
      this.path = null; this._pathKey = null; this._prevGoal = null;
      // flee away from nearest enemy formation, toward nearest edge
      const near = battle.nearestEnemyFormation(this);
      let dx = 0, dy = 0;
      if (near) { dx = this.anchor.x - near.anchor.x; dy = this.anchor.y - near.anchor.y; }
      const W = battle.W, H = battle.H;
      const toEdgeX = this.anchor.x < W / 2 ? -this.anchor.x : W - this.anchor.x;
      const toEdgeY = this.anchor.y < H / 2 ? -this.anchor.y : H - this.anchor.y;
      if (Math.abs(toEdgeX) < Math.abs(toEdgeY)) dx = Math.sign(toEdgeX) * 100 || -100; else dy = Math.sign(toEdgeY) * 100 || 100;
      const dl = Math.sqrt(dx * dx + dy * dy) || 1;
      this.routX = dx / dl; this.routY = dy / dl;
      this.morale = Math.min(this.morale, U.CONFIG.ROUTE_AT - 1);
      battle.stats.routs++;
      battle.hook("onRout", this);
      // a general taking flight is the army's bad news too
      if (U.TYPES[this.type] && U.TYPES[this.type].general) battle.generalFallen(this);
    }

    onDeath(victim, srcType, battle) {
      this.deathT = 0;
      this._compactDone = false;
      let shock = 14 / Math.sqrt(this.initialCount);
      const src = U.TYPES[srcType];
      if (victim.t.projectile && src && src.melee) shock *= 2;  // "we weren't supposed to be this close!"
      this.morale -= shock;
      this.dirty = true;
      if (this.morale < U.CONFIG.ROUTE_AT && this.state !== "routing") this.setRouting(battle);
    }
  }

  U.SpatialGrid = SpatialGrid;
  U.autoFiles = autoFiles;
  U.Member = Member;
  U.Formation = Formation;
  U.normA = normA;
})();

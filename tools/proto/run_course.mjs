#!/usr/bin/env node
// run_course.mjs — the reference harness over the archived JS prototype.
// The engine files are DOM-free and load headless; the course builders below are
// verbatim twins of docs/reference/js-prototype/09_courses.js (that file hides
// SCENES inside its closure) — keep them in lockstep.
//
//   node tools/proto/run_course.mjs --static COURSE LEVEL
//       one JSON line: tiles/clearance/border as hex + every cohort's lattice
//       and member positions — the byte-exact oracle for the Rust port
//   node tools/proto/run_course.mjs --field LEVEL
//       the same, for a FIELD level (the game itself: full chess muster)
//   node tools/proto/run_course.mjs --trace COURSE LEVEL [TICKS]
//       JSONL movement trace: per-tick anchors + member hash, snapshots
//       every 90 ticks + final watch report (consumed from plan 01b on)
//   node tools/proto/run_course.mjs --list
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, "..", "..");
const REF = path.join(ROOT, "docs", "reference", "js-prototype");

const U = (globalThis.URTS = {});
for (const f of ["01_util.js", "02_data.js", "03_sim.js", "03b_battle.js"])
  (0, eval)(fs.readFileSync(path.join(REF, f), "utf8"));
if (process.env.COH_DEBUG) {
  // log the cohesion update whenever the reading dips under the threshold
  const src3 = fs.readFileSync(path.join(REF, "03_sim.js"), "utf8");
  const anchor = "      this.cohesion += (val - this.cohesion) * Math.min(1, dt * 4);";
  if (!src3.includes(anchor)) throw new Error("coh-debug anchor missing");
  (0, eval)(src3.replace(anchor, anchor + `
      if (this.cohesion < Number(process.env.COH_DEBUG)) console.log("coh t=" + battle.time.toFixed(3) + " mean=" + this.meanDev + " tol=" + tol + " col=" + this.column + " drag=" + this.bodyDrag + " opening=" + opening + " mT=" + this._mT + " coh=" + this.cohesion + " val=" + val);`));
}
if (process.env.FACELOG) {
  // per-tick facing/velocity/anchor from updatePassage's entry (per formation)
  const src3 = fs.readFileSync(path.join(REF, "03_sim.js"), "utf8");
  const anchor = "        const nAdv =";
  if (!src3.includes(anchor)) throw new Error("facelog anchor missing");
  const entry_anchor = "    updatePassage(battle, dt) {";
  let patched = src3;
  if (patched.includes(entry_anchor)) {
    patched = patched.replace(entry_anchor, entry_anchor + `
    if (battle.tick < 5) console.error("UPDPASS tick=" + battle.tick);`);
  } else console.error("ENTRY ANCHOR MISSING");
  patched = patched.replace(anchor, `      if (battle.tick >= Number(process.env.FACELOG)) console.log("face t=" + battle.time.toFixed(4) + " tick=" + battle.tick + " facing=" + this.facing + " avx=" + this.avx + " avy=" + this.avy + " ax=" + this.anchor.x + " ay=" + this.anchor.y);
` + anchor);
  console.error("FACELOG INJECTION:", patched.includes("face t="), "len delta:", patched.length - src3.length);
  (0, eval)(patched);
  console.error("POST-EVAL patched method:", U.Formation.prototype.updatePassage.toString().includes("face t="));
}

const C = U.CONFIG, T = C.TILE;

// ---- builders (verbatim twins of 09_courses.js) --------------------------
const clamp = (v, a, b) => (v < a ? a : v > b ? b : v);
const tileRect = (b, c0, r0, c1, r1, type) => {
  for (let r = Math.max(0, r0); r <= Math.min(b.rows - 1, r1); r++)
    for (let c = Math.max(0, c0); c <= Math.min(b.cols - 1, c1); c++)
      b.tiles[r * b.cols + c] = type;
};
const tileDisc = (b, cx, cy, rad, type) => {
  const c0 = (cx / T) | 0, r0 = (cy / T) | 0, k = Math.ceil(rad / T);
  for (let r = r0 - k; r <= r0 + k; r++)
    for (let c = c0 - k; c <= c0 + k; c++) {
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
  for (let j = 0; j < s.n; j++) {
    const m = new U.Member(key, x, y);
    m.f = f;
    members.push(m);
    b.members.push(m);
  }
  f.adoptMembers(members);
  f.morale = f.moraleBase; f.initialCount = s.n;
  f.files = s.files; f.filesOrdered = true;
  f.recomputeStats(); f.assignSlotsNearest(); f.computeSlots();
  for (const m of members) { const sl = f.slots[m.slot]; if (sl) { m.x = sl.x; m.y = sl.y; } }
  army.formations.push(f); b.formations.push(f);
  return f;
};
const field = () => {
  const b = new U.Battle({ seed: 77, red: [], blue: [] });
  b.updateAI = () => {};
  return b;
};
const paint = (b, fn) => {
  fn(b);
  b.clearance = U.buildClearance(b.tiles, b.cols, b.rows, T, C.CLEAR_MAX);
  return b;
};
// __SCENES__
const W = (f, name, order) => ({ f, name, order, t0: null, arriveT: null, cohMin: 100, stuckMax: 0, devMaxSp: 0, px0: null, walked: 0, lx: null, ly: null });

const openRanks = (moving) => (level, b) => {
  b.tiles.fill(0);
  // D22: the goals are distinct (the pawns halt short of the knights') — no order point is ever parked on by a friend, so the goal-wait cut never fires
  const ws = W(cohort(b, level, "pawnL", moving ? 900 : 1250, 800, 0), "pawns (slower)", moving ? [1500, 800] : null);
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
      const rnd = () => ((s = (s * 1664525 + 1013904223) >>> 0) / 4294967296);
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
        const rr = r0 + ((c - c0) * (r1 - r0)) / (c1 - c0);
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
      // D22: distinct halts in depth after the gap — the fastest cohort takes the farthest spot, so no order point is ever parked on by a friend
      const rk = W(cohort(b, level, "rookH", 820, 800, 0), "rooks", [1400, 800]);
      const pw = W(cohort(b, level, "pawnL", 600, 800, 0), "pawns", [1700, 800]);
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
// ---- dumps ---------------------------------------------------------------
const hex = (a) => Buffer.from(a.buffer, a.byteOffset, a.byteLength).toString("hex");

function cohortJson(wt) {
  return {
    name: wt.name,
    files: wt.f.files, ranks: wt.f.latticeRanks, spacing: wt.f.spacing, depth: wt.f.depth,
    slots: wt.f.slots.map((s) => [s.x, s.y]),
    members: wt.f.members.map((m) => [m.x, m.y]),
  };
}

function dumpStatic(id, level) {
  const scen = SCENES[id];
  if (!scen) throw new Error("no course " + id);
  const b = field();
  const watches = scen.build(level, b);
  paint(b, () => {});
  console.log(JSON.stringify({
    kind: "static", course: id, level, cols: b.cols, rows: b.rows,
    tiles: hex(b.tiles), clearance: hex(b.clearance), border: hex(b.border),
    cohorts: watches.map(cohortJson),
  }));
}

function dumpField(level) {
  const b = new U.Battle({ ...U.SCENARIOS[level - 1] });
  console.log(JSON.stringify({
    kind: "field", level, cols: b.cols, rows: b.rows,
    tiles: hex(b.tiles), clearance: hex(b.clearance), border: hex(b.border),
    cohorts: b.formations.map((f) => ({
      name: f.name,
      files: f.files, ranks: f.latticeRanks, spacing: f.spacing, depth: f.depth,
      slots: f.slots.map((s) => [s.x, s.y]),
      members: f.members.map((m) => [m.x, m.y]),
    })),
  }));
}

// runAstarDump — capture every astar call of a full live run: (inputs, cells).
// astar is a pure function of the field + its args, so the Rust side replays
// each call directly against the same static field.  Single-cohort courses
// have no friend fees; the format asserts fc === null (extend if that ever
// changes).
function runAstarDump(id, level) {
  const scen = SCENES[id];
  if (!scen) throw new Error("no course " + id);
  const b = field();
  const calls = [];
  const origAstar = U.Battle.prototype.astar;
  U.Battle.prototype.astar = function (sx, sy, gx, gy, want, kEff, fc) {
    if (fc !== null) throw new Error("astar dump format assumes fc === null");
    const res = origAstar.call(this, sx, sy, gx, gy, want, kEff, fc);
    calls.push({
      sx, sy, gx, gy, want, kEff,
      cells: res ? res.cells : null,
    });
    return res;
  };
  const watches = scen.build(level, b);
  paint(b, () => {});
  for (const w of watches) if (w.order) w.f.orderMove(w.order[0], w.order[1]);
  const dt = 1 / C.SIM_HZ;
  for (let i = 0; i < 2400; i++) b.update(dt);
  U.Battle.prototype.astar = origAstar;
  console.log(JSON.stringify({ kind: "astar", course: id, level, calls }));
}

function runTrace(id, level, ticks) {
  const scen = SCENES[id];
  if (!scen) throw new Error("no course " + id);
  // the movement-era contract: plan-03 systems run neutralized here, exactly
  // as in the replay captures (F.updateMorale advances deathT + morale flow —
  // the plan-03 stub freezes both).  updateMorale is NOT a no-op on the
  // multi-cohort courses (the standing blocks go "wavering"), so this
  // neutralization is what makes the trace an honest movement gate.  When
  // plan 03 lands, this line comes out and the traces re-dump.
  const F = U.Formation.prototype;
  F.updateMorale = () => {};      // plan 03 (advances deathT + morale flow)
  // the stall-gate probe (03_sim 1310) — re-eval the patched engine source
  if (process.env.STALL_DEBUG) {
    let src3 = fs.readFileSync(path.join(REF, "03_sim.js"), "utf8");
    console.error("STALLPATCH APPLIED");
    const stall_anchor = "      } else { this._stallX = undefined; this.stallT = 0; }";
    if (!src3.includes(stall_anchor)) throw new Error("stall anchor missing");
    (0, eval)(src3.replace(stall_anchor, stall_anchor + `\n      if (process.env.STALL_DEBUG && battle.tick >= Number(process.env.STALL_DEBUG)) console.log("stall tick=" + battle.tick + " goal=" + (goal ? "some" : "null") + " dest=" + (this.dest ? "some" : "null") + " avMag=" + (typeof avMag !== "undefined" ? avMag.toFixed(3) : "?") + " moving=" + this.moving + " wheeling=" + this.wheeling + " qwait=" + this._queueWait + " stallT=" + this.stallT.toFixed(4) + " sx=" + this._stallX + " sy=" + this._stallY);`));
  }
  if (process.env.TVTICK) {
    let src3 = fs.readFileSync(path.join(REF, "03_sim.js"), "utf8");
    const tvMarch = "          tvx = dirx * v; tvy = diry * v;";
    const tvAcc = "        if (dvT <= cap || dvT === 0) { this.avx = tvx; this.avy = tvy; }";
    if (!src3.includes(tvMarch)) throw new Error("tv march anchor missing");
    if (!src3.includes(tvAcc)) throw new Error("tv acc anchor missing");
    src3 = src3.replace(tvMarch, tvMarch + `\n      if (this.id === Number(process.env.TVID || 0) && battle.tick === Number(process.env.TVTICK)) console.log("JS tv tick=" + battle.tick + " ax=" + ax + " ay=" + ay + " tx=" + tx + " ty=" + ty + " terr=" + terr + " vWalk=" + vWalk + " bodyMul=" + bodyMul + " dRem=" + dRem + " dT=" + dT + " ux=" + ux + " uy=" + uy + " wantFace=" + wantFace + " facing=" + this.facing + " diff=" + diff + " align=" + align + " vFull=" + vFull + " vStop=" + vStop + " v=" + v + " dirx=" + dirx + " diry=" + diry + " tvx=" + tvx + " tvy=" + tvy + " bR=" + this.boundRadius + " path=" + (this.path ? 1 : 0) + " laneHalf=" + this.laneHalf + " laneW=" + this._laneW + " lead=" + (this._leader ? this._leader.id : -1) + " leadV=" + this._leadV + " leadGap=" + this._leadGap + " creep=" + this.creeping + " creepMul=" + this._creepMul + " pend=" + this._planPending + " keep=" + this.keepFacing);`);
    src3 = src3.replace(tvAcc, `      if (this.id === Number(process.env.TVID || 0) && battle.tick === Number(process.env.TVTICK)) console.log("JS acc tick=" + battle.tick + " tvx=" + tvx + " tvy=" + tvy + " avx0=" + this.avx + " avy0=" + this.avy + " dvx=" + dvx + " dvy=" + dvy + " dvT=" + dvT + " cap=" + cap + " branch=" + (dvT <= cap ? "set" : "k"));\n` + tvAcc);
    console.error("TVPATCH APPLIED");
    (0, eval)(src3);
  }
  const b = field();
  const watches = scen.build(level, b);
  paint(b, () => {});
  for (const w of watches) if (w.order) w.f.orderMove(w.order[0], w.order[1]);

  // FNV-1a 64 over every member's (x, y, vx, vy) then every anchor — the
  // divergence detector; the Rust side computes it byte-for-byte the same way
  const buf = Buffer.alloc(8);
  const eat = (h, v) => {
    buf.writeDoubleLE(v, 0);
    for (const byte of buf) h = ((h ^ BigInt(byte)) * 0x100000001b3n) & 0xffffffffffffffffn;
    return h;
  };
  const fnv = () => {
    let h = 0xcbf29ce484222325n;
    for (const m of b.members) { h = eat(h, m.x); h = eat(h, m.y); h = eat(h, m.vx); h = eat(h, m.vy); }
    for (const f of b.formations) { h = eat(h, f.anchor.x); h = eat(h, f.anchor.y); }
    return h.toString(16).padStart(16, "0");
  };

  // h2 — full-state parity: FNV-1a 64 over dumpState() walked structurally
  // (sorted keys, every number as f64 bytes, strings as UTF-16 bytes, typed
  // tags for null/bool/array/object).  The Rust side walks its serde_json
  // mirror the same way, so h2 matches iff the whole state matches — the
  // unhashed-state class (dev/stuck/checkpoints/lane/hold) is covered every
  // tick, not just on the 90-tick snapshots.
  const eatStr = (h, s) => {
    for (let i = 0; i < s.length; i++) h = ((h ^ BigInt(s.charCodeAt(i))) * 0x100000001b3n) & 0xffffffffffffffffn;
    return h;
  };
  const walkState = (h, v) => {
    if (v === null) return eatStr(h, "\x00n");
    if (typeof v === "boolean") return eatStr(h, v ? "\x00t" : "\x00f");
    if (typeof v === "number") {
      // JSON cannot hold Infinity/NaN (the replay dumps already store them as
      // null) — normalize here so the live walk matches the Rust Value walk
      if (!isFinite(v)) return eatStr(h, "\x00n");
      return eat(h, v);
    }
    if (typeof v === "string") return eatStr(eatStr(h, "\x00s"), v);
    if (Array.isArray(v)) {
      h = eatStr(eatStr(h, "\x00a"), String(v.length));
      for (const x of v) h = walkState(h, x);
      return h;
    }
    const ks = Object.keys(v).sort();
    h = eatStr(eatStr(h, "\x00o"), String(ks.length));
    for (const k of ks) { h = eatStr(h, k); h = walkState(h, v[k]); }
    return h;
  };
  const fnv2 = () => walkState(0xcbf29ce484222325n, dumpState(b)).toString(16).padStart(16, "0");
  const fnv2round = () => walkState(0xcbf29ce484222325n, JSON.parse(JSON.stringify(dumpState(b)))).toString(16).padStart(16, "0");
  const liveDiff = () => {
    const live = dumpState(b), round = JSON.parse(JSON.stringify(live));
    const ks = Object.keys(live).sort();
    for (const k of ks) {
      const h1 = walkState(0xcbf29ce484222325n, live[k]).toString(16);
      const h2r = walkState(0xcbf29ce484222325n, round[k]).toString(16);
      if (h1 !== h2r) console.error("LIVEDIFF key=" + k + " live=" + h1 + " round=" + h2r);
    }
  };

  const line = (obj) => console.log(JSON.stringify(obj));
  line({ kind: "trace", course: id, level, ticks, men: b.members.length,
    formations: b.formations.map((f) => f.name) });
  let t = 0;
  const dt = 1 / C.SIM_HZ;
  const snap = () => line({ t: +t.toFixed(4),
    m: b.members.map((m) => [+m.x.toFixed(6), +m.y.toFixed(6), +m.vx.toFixed(6), +m.vy.toFixed(6), +m.dev.toFixed(6), +m.stuckT.toFixed(4)]) });
  snap();
  for (let i = 1; i <= ticks; i++) {
    b.update(dt);
    t += dt;
    // tickWatch (verbatim of 09_courses.js)
    for (const w of watches) {
      if (w.px0 == null) { w.px0 = w.f.anchor.x; w.lx = w.f.anchor.x; w.ly = w.f.anchor.y; }
      if (w.order && w.arriveT == null && !w.f.dest && Math.hypot(w.f.avx, w.f.avy) < 0.6) w.arriveT = t;
      if (w.f.cohesion < w.cohMin) w.cohMin = w.f.cohesion;
      const sp = w.f.spacing || 1;
      for (const m of w.f.members) {
        if (m.stuckT > w.stuckMax) w.stuckMax = m.stuckT;
        const d = m.dev / sp;
        if (d > w.devMaxSp) w.devMaxSp = d;
      }
      w.walked += Math.hypot(w.f.anchor.x - w.lx, w.f.anchor.y - w.ly);
      w.lx = w.f.anchor.x; w.ly = w.f.anchor.y;
    }
    if (process.env.LIVE_DIFF && i <= 2) liveDiff();
    if (process.env.STATE_DUMP && i === 1) console.log(JSON.stringify({ tracedump: dumpState(b) }));
    line({ t: +t.toFixed(4), a: b.formations.map((f) => [+f.anchor.x.toFixed(6), +f.anchor.y.toFixed(6)]), h: fnv(), h2: fnv2() });
    if (i % 90 === 0) snap();
  }
  snap();
  line({ report: { course: id, level, t: +t.toFixed(1),
    watches: watches.map((w) => ({ name: w.name,
      arriveT: w.arriveT == null ? null : +w.arriveT.toFixed(2),
      cohMin: +w.cohMin.toFixed(1), stuckMax: +w.stuckMax.toFixed(2),
      devMaxSp: +w.devMaxSp.toFixed(2), walked: +w.walked.toFixed(1) })) } });
}

// ---- state replay (plan 01b) ---------------------------------------------
// Live-run K ticks of the FULL engine, dump the complete state, neutralize
// the slices not yet ported (anchors 01c, traffic 01e, morale/charges 03),
// step exactly one tick, dump again.  The Rust side loads `before`, runs its
// own single tick, and must match `after` byte for byte.  astar/buildPath
// THROW during the replay tick — the gate courses never call them (probed),
// and if one ever would, the capture fails loudly instead of diverging.
const N = (v) => (v === undefined || v === null ? null : v);

function dumpState(b) {
  return {
    time: b.time, tick: b.tick, work: b._work, plan_work: b._planWork, plan_tick: b._planTick,
    _traffic_t: b._trafficT == null ? null : b._trafficT,
    formations: b.formations.map((f) => ({
      name: f.name,
      id: f.id, army: b.armies.indexOf(f.army),
      anchor: [f.anchor.x, f.anchor.y], facing: f.facing, av: [f.avx, f.avy],
      dest: f.dest ? [f.dest.x, f.dest.y] : null,
      dest_facing: N(f.destFacing), dest_facing_hold: f.destFacingHold,
      files: f.files, files_ordered: f.filesOrdered, slot_count: f.slotCount,
      lattice_ranks: f.latticeRanks, free_slots: f.freeSlots, files_line: f.filesLine,
      column: f.column, lat_shift: f.latShift, _col_t: f._colT,
      lane_t: f.laneT, lane_half: f.laneHalf, lane_axis: f.laneAxis, lane_off: f.laneOff,
      lane_side: f.laneSide, lane_for: f.laneFor, _lane_w: f._laneW, _lane_wt: N(f._laneWT),
      _lane_done: N(f._laneDone), _lane_t0: N(f._laneT0),
      keep_facing: f.keepFacing, dominant: f.type, inspired: f.inspired,
      spacing: f.spacing, depth: f.depth, speed: f.speed, bound_radius: f.boundRadius,
      half_depth: f.halfDepth, turn_rate: f.turnRate,
      cohesion: f.cohesion, shock: f.shock, morale: f.morale, morale_base: f.moraleBase,
      state: f.state, initial_count: f.initialCount,
      members: f.members.map((m) => b.members.indexOf(m)),
      slots: f.slots.map((s) => [s.x, s.y, s.px, s.py, s.pt, s.vx, s.vy]),
      compress_t: f.compressT, flank_contact_t: f.flankContactT, in_contact_t: f.inContactT,
      death_t: f.deathT, charging_count: f.chargingCount, anticipate_t: f.anticipateT,
      rally_near: f.rallyNear, moving: f.moving, wheeling: f.wheeling, body_drag: f.bodyDrag,
      hold_t: f.holdT, stall_t: f.stallT, creeping: f.creeping, far_frac: f.farFrac,
      _stall_x: N(f._stallX), _stall_y: N(f._stallY),
      block_frac: f.blockFrac, mean_dev: f.meanDev, compact_t2: f.compactT2,
      _settle_t: f._settleT, dress_t2: f.dressT2, _dress_t: f._dressT,
      _dress_done: f._dressDone, dirty: f.dirty, removed: f.removed, stats_t: f.statsT,
      _m_t: f._mT, _m_dur: f._mDur,
      // Float32Array serializes as an OBJECT under JSON.stringify — widen it
      _m_a: Array.from(f._mA || []), _m_b: Array.from(f._mB || []), _m_k: Array.from(f._mK || []),
      _pass: f._pass ? [f._pass.wCur, f._pass.wAdv, f._pass.lo, f._pass.hi, f._pass.need] : null,
      _files_auto: !!f._filesAuto,
      _straggler_path: f._stragglerPath ? f._stragglerPath.map((p) => [p.x, p.y]) : null,
      _straggler_path_t: N(f._stragglerPathT),
      _esc_path: f._escPath ? f._escPath.map((p) => [p.x, p.y]) : null,
      _esc_path_t: N(f._escPathT),
      _order_t: N(f._orderT), _goal_wait_t: f._goalWaitT,
      _goal_wait_pt: f._goalWaitPt ? [f._goalWaitPt.x, f._goalWaitPt.y] : null,
      _plan_pending: f._planPending,
      _replan: f._replan, _route_s: f._routeS, _route_off: f._routeOff,
      path_idx: f.pathIdx,
      _queue_wait: f._queueWait, _yield_wait: f._yieldWait, _lane_ready: f._laneReady,
      _holdback: f._holdback ? [f._holdback.x, f._holdback.y, f._holdback.d, f._holdback._for.name] : null,
      _leader: f._leader ? f._leader.name : null,
      _lead_gap: f._leadGap == null ? null : f._leadGap, _lead_v: f._leadV == null ? null : f._leadV,
      _path_key: N(f._pathKey),
      _prev_goal: f._prevGoal ? [f._prevGoal.x, f._prevGoal.y] : null,
      _look: [f._look.x, f._look.y],
      path: f.path ? f.path.map((p) => [p.x, p.y]) : null,
      _route: f._route ? f._route.map((p) => [p.x, p.y]) : null,
      _route_len: f._routeLen ? [...f._routeLen] : null,
    })),
    members: b.members.map((m) => ({
      id: m.id, type: m.type, x: m.x, y: m.y, vx: m.vx, vy: m.vy, hp: m.hp,
      stamina: m.stamina,
      formation: b.formations.indexOf(m.f),
      slot: m.slot, charging: m.charging,
      charge_spd: N(m.chargeSpd), charge_dist: N(m.chargeDist),
      charge_dir: [N(m.chargeDirX), N(m.chargeDirY)],
      flash_t: m.flashT, moved: m.moved, dead: m.dead, r: m.r, dev: m.dev,
      dev_fore: m.devFore, stuck_t: m.stuckT, detouring: m.detouring,
      pressure_t: m.pressureT, push_t: m.pushT,
      dv: [m.dvx, m.dvy], side: [m.sideX, m.sideY, m.sideT],
      avoid: [m.avoidSide, m.avoidT], wall_t: m.wallT || 0,
      part_with: N(m._partWith), part_s: N(m._partS),
      h_t: N(m._hT), h_flip: m._hFlip === undefined ? null : m._hFlip,
      h: [N(m._hx), N(m._hy)], h2: [N(m._hx2), N(m._hy2)],
      knock_at: N(m._knockAt), fled: N(m.fled),
    })),
  };
}

function runReplay(id, level, k) {
  const dt = 1 / C.SIM_HZ;
  const buildBattle = () => {
    const bb = field();
    const ws = SCENES[id].build(level, bb);
    paint(bb, () => {});
    for (const w of ws) if (w.order) w.f.orderMove(w.order[0], w.order[1]);
    return bb;
  };
  let passageBoundaryHit = false;
  // pass 1: the K-point validity probe — run the replay tick with passage
  // LIVE and record whether it would mutate anything (K on the boundary)
  {
    const b = buildBattle();
    const F = U.Formation.prototype, B = U.Battle.prototype;
    const origPassage = F.updatePassage;
    F.updateMorale = () => {};
    B.updateTraffic = () => {};
    B.tryStartCharge = () => {};
    B.updateTrample = () => {};
    if (id.startsWith("GAP-")) {
      B.astar = () => { throw new Error("astar fired during replay capture"); };
      B.buildPath = () => { throw new Error("buildPath fired during replay capture"); };
    }
    F.updatePassage = function (bb2, dt2) {
      const col = this.column, fl = this.files, ls = this.latShift, ct = this._colT, fll = this.filesLine;
      origPassage.call(this, bb2, dt2);
      if (this.column !== col || this.files !== fl || this.latShift !== ls || this._colT !== ct || this.filesLine !== fll) {
        // K sits on the passage boundary: the capture pass below neutralizes
        // updatePassage on both sides, so the fixture still verifies everything
        // BUT the passage at this state — record it, don't refuse (plan 01e:
        // BOULDERS L2's first mutation is tick 470, its glide 551)
        console.error(`note: K${k} sits on the ${id} L${level} passage boundary — fixture verifies all but updatePassage`);
        passageBoundaryHit = true;
      }
    };
    for (let i = 0; i < k; i++) b.update(dt);
    b.update(dt);
    F.updatePassage = origPassage;
  }
  // pass 2: the real capture — RELOAD THE ENGINE so the rebuilt battle gets
  // the same formation ids as pass 1 and as a fresh single-process run
  // (NEXT_F is a closure counter; a second build would otherwise hand the
  // cohort id 2 and shift every id-derived formula: the review tick
  // (id*11)%45, the cohesion stagger (tick+id)%2, the goal-wait (tick+id)%5)
  for (const f of ["01_util.js", "02_data.js", "03_sim.js", "03b_battle.js"])
    (0, eval)(fs.readFileSync(path.join(REF, f), "utf8"));
  if (process.env.TVTICK) {
    let src3 = fs.readFileSync(path.join(REF, "03_sim.js"), "utf8");
    const tvMarch = "          tvx = dirx * v; tvy = diry * v;";
    const tvAcc = "        if (dvT <= cap || dvT === 0) { this.avx = tvx; this.avy = tvy; }";
    if (!src3.includes(tvMarch)) throw new Error("tv march anchor missing");
    if (!src3.includes(tvAcc)) throw new Error("tv acc anchor missing");
    const tvGate = 'this.id === Number(process.env.TVID || 0) && Math.abs(battle.tick - Number(process.env.TVTICK)) <= 1';
    src3 = src3.replace(tvMarch, tvMarch + `\n      if (${tvGate}) console.log("JS tv tick=" + battle.tick + " ax=" + ax + " ay=" + ay + " tx=" + tx + " ty=" + ty + " terr=" + terr + " vWalk=" + vWalk + " bodyMul=" + bodyMul + " dRem=" + dRem + " dT=" + dT + " ux=" + ux + " uy=" + uy + " wantFace=" + wantFace + " facing=" + this.facing + " diff=" + diff + " align=" + align + " vFull=" + vFull + " vStop=" + vStop + " v=" + v + " dirx=" + dirx + " diry=" + diry + " tvx=" + tvx + " tvy=" + tvy + " bR=" + this.boundRadius + " path=" + (this.path ? 1 : 0) + " laneHalf=" + this.laneHalf + " laneW=" + this._laneW + " lead=" + (this._leader ? this._leader.id : -1) + " leadV=" + this._leadV + " leadGap=" + this._leadGap + " creep=" + this.creeping + " creepMul=" + this._creepMul + " pend=" + this._planPending + " keep=" + this.keepFacing);`);
    src3 = src3.replace(tvAcc, `      if (${tvGate}) console.log("JS acc tick=" + battle.tick + " tvx=" + tvx + " tvy=" + tvy + " avx0=" + this.avx + " avy0=" + this.avy + " dvx=" + dvx + " dvy=" + dvy + " dvT=" + dvT + " cap=" + cap + " branch=" + (dvT <= cap ? "set" : "k"));\n` + tvAcc);
    console.error("TVPATCH2 APPLIED");
    (0, eval)(src3);
  }
  if (process.env.GWDEBUG) {
    let src3 = fs.readFileSync(path.join(REF, "03_sim.js"), "utf8");
    const gwAnchor = "          } else this._goalWaitPt = p;";
    if (!src3.includes(gwAnchor)) throw new Error("gw anchor missing");
    src3 = src3.replace(gwAnchor, gwAnchor + `\n      if (Math.abs(battle.tick - Number(process.env.GWDEBUG)) <= 1) console.log("JS gw t=" + battle.tick + " id=" + this.id + " goal=" + goal.x + "," + goal.y + " avoid=" + (avoid ? 1 : 0) + " blocked=" + (avoid ? avoid.blocked(goal.x, goal.y) : 2) + " p=" + (p ? p.x + "," + p.y : "null") + " cut=" + cut + " gwt=" + this._goalWaitT);`);
    console.error("GWPATCH APPLIED");
    (0, eval)(src3);
  }
  if (process.env.RVDEBUG || process.env.PRDEBUG) {
    let src3 = fs.readFileSync(path.join(REF, "03_sim.js"), "utf8");
    const rvAnchor = "        const review = battle.tick % C2.REPLAN_TICKS === (this.id * 11) % C2.REPLAN_TICKS;";
    if (!src3.includes(rvAnchor)) throw new Error("rv anchor missing");
    const prAnchor = "          const route = battle.planRoute(this, goal.x, goal.y);";
    if (!src3.includes(prAnchor)) throw new Error("pr anchor missing");
    const gateAnchor = "        if (fresh || this._replan || review || stray) {";
    if (!src3.includes(gateAnchor)) throw new Error("rv gate anchor missing");
    src3 = src3.replace(gateAnchor, `      if (process.env.RVDEBUG && Math.abs(battle.tick - Number(process.env.RVDEBUG)) <= 1) console.log("JS rv t=" + battle.tick + " id=" + this.id + " goal=" + (goal ? goal.x + "," + goal.y : "null") + " held=" + (held ? 1 : 0) + " waitPt=" + (waitPt ? waitPt.x + "," + waitPt.y : "null") + " gwp=" + (this._goalWaitPt ? this._goalWaitPt.x + "," + this._goalWaitPt.y : "null") + " key=" + key + " pk=" + this._pathKey + " fresh=" + fresh + " replan=" + this._replan + " review=" + review + " stray=" + stray + " off=" + this._routeOff + " dest=" + (this.dest ? this.dest.x + "," + this.dest.y : "null"));\n` + gateAnchor);
    src3 = src3.replace(prAnchor, `      if (process.env.PRDEBUG && Math.abs(battle.tick - Number(process.env.PRDEBUG)) <= 1) console.log("JS pr t=" + battle.tick + " id=" + this.id + " fresh=" + fresh + " replan=" + this._replan + " review=" + review + " stray=" + stray + " off=" + this._routeOff + " held=" + (held ? 1 : 0) + " pWork=" + battle._planWork + " pTick=" + battle._planTick + " work=" + battle._work);\n` + prAnchor);
    console.error("RVPATCH APPLIED");
    (0, eval)(src3);
  }
  if (process.env.TRDEBUG) {
    let src3b = fs.readFileSync(path.join(REF, "03b_battle.js"), "utf8");
    const hitAnchor = "              if (freeHit < leadGap) { leadGap = freeHit; lead = o; leadV = o.avx * fx + o.avy * fy; }";
    if (!src3b.includes(hitAnchor)) throw new Error("tr hit anchor missing");
    src3b = src3b.replace(hitAnchor, `      if (process.env.TRDEBUG && Math.abs(battle.tick - Number(process.env.TRDEBUG)) <= 1) console.log("JS trhit t=" + battle.tick + " f=" + f.id + " o=" + o.id + " freeHit=" + freeHit + " laneIn=" + laneIn + " sidling=" + sidling + " cphi=" + cphi);\n` + hitAnchor);
    const leadAnchor = "        f._leader = lead; f._leadGap = leadGap; f._leadV = leadV;";
    if (!src3b.includes(leadAnchor)) throw new Error("tr lead anchor missing");
    src3b = src3b.replace(leadAnchor, `      if (process.env.TRDEBUG && Math.abs(battle.tick - Number(process.env.TRDEBUG)) <= 1) console.log("JS trlead t=" + battle.tick + " f=" + f.id + " lead=" + (lead ? lead.id : "null") + " gap=" + leadGap + " hold=" + (hold ? hold.d : "null"));\n` + leadAnchor);
    console.error("TRPATCH APPLIED");
    (0, eval)(src3b);
  }
  if (process.env.DTDEBUG) {
    let src3b = fs.readFileSync(path.join(REF, "03b_battle.js"), "utf8");
    const dtAnchor = "        if (slot && dev > t.spacing * 3 && !this.lineWalkable(m.x, m.y, tx, ty, 0)) {";
    if (!src3b.includes(dtAnchor)) throw new Error("dt anchor missing");
    src3b = src3b.replace(dtAnchor, `      if (Math.abs(this.tick - Number(process.env.DTDEBUG)) <= 1 && slot && dev > t.spacing * 3) console.log("JS dt t=" + this.tick + " id=" + m.id + " dev=" + dev + " lim=" + (t.spacing * 3) + " lw=" + this.lineWalkable(m.x, m.y, tx, ty, 0) + " slot=" + m.slot + " work=" + this._work);\n` + dtAnchor);
    const dtEnd = "          m.detouring = 0.5;";
    if (!src3b.includes(dtEnd)) throw new Error("dt end anchor missing");
    src3b = src3b.replace(dtEnd, `      if (Math.abs(this.tick - Number(process.env.DTDEBUG)) <= 1 && m.detouring === 0.5) console.log("JS dtend t=" + this.tick + " id=" + m.id + " tx=" + tx + " ty=" + ty + " work=" + this._work);\n` + dtEnd);
    console.error("DTPATCH2 APPLIED");
    (0, eval)(src3b);
  }
  if (process.env.WKDEBUG) {
    const wrap = (proto, name, tag, tickExpr) => {
      const orig = proto[name];
      if (!orig) throw new Error("wk missing: " + name);
      proto[name] = function (...a) {
        const bt = this.battle || this;
        const w0 = bt._work;
        const r = orig.apply(this, a);
        const tk = tickExpr ? eval(tickExpr) : this.tick;
        if (tk !== undefined && Math.abs(tk - Number(process.env.WKDEBUG)) <= 1) console.log("JS wk t=" + tk + " " + tag + " dw=" + (bt._work - w0));
        return r;
      };
    };
    wrap(U.Battle.prototype, "update", "update");
    wrap(U.Battle.prototype, "updateTraffic", "traffic");
    wrap(U.Formation.prototype, "updateAnchor", "anchor", "this.battle && this.battle.tick");
    wrap(U.Formation.prototype, "updatePassage", "passage", "this.battle && this.battle.tick");
    wrap(U.Formation.prototype, "computeSlots", "slots", "this.battle && this.battle.tick");
    wrap(U.Formation.prototype, "updateCohesion", "coh", "this.battle && this.battle.tick");
    console.error("WKPATCH APPLIED");
  }
  if (process.env.LWDEBUG) {
    const LW = U.Battle.prototype.lineWalkable;
    U.Battle.prototype.lineWalkable = function (x0, y0, x1, y1, r, ub) {
      const w0 = this._work;
      const res = LW.call(this, x0, y0, x1, y1, r, ub);
      if (Math.abs(this.tick - Number(process.env.LWDEBUG)) <= 1) console.log("JS lw t=" + this.tick + " (" + x0 + "," + y0 + ")>(" + x1 + "," + y1 + ") r=" + r + " res=" + res + " dw=" + (this._work - w0));
      return res;
    };
    console.error("LWPATCH APPLIED");
  }
  if (process.env.LCPATCH) {
    const LC = U.Battle.prototype.lineCost;
    U.Battle.prototype.lineCost = function (x0, y0, x1, y1, want, kEff, fc) {
      const w0 = this._work;
      const res = LC.call(this, x0, y0, x1, y1, want, kEff, fc);
      if (Math.abs(this.tick - Number(process.env.LCPATCH)) <= 1) console.log("JS lc t=" + this.tick + " (" + x0 + "," + y0 + ")>(" + x1 + "," + y1 + ") res=" + res + " dw=" + (this._work - w0));
      return res;
    };
    console.error("LCPATCH APPLIED");
  }
  if (process.env.PAIR_DEBUG === "pass") {
    // log the passage probe verdict every tick (updatePassage's tail)
    const src3 = fs.readFileSync(path.join(REF, "03_sim.js"), "utf8");
    const anchor = "      this.latShift += clamp(cT - this.latShift, -rate, rate);";
    if (!src3.includes(anchor)) throw new Error("passage-debug anchor missing");
    (0, eval)(src3.replace(anchor, anchor + `
      console.log("pass t=" + battle.time.toFixed(3) + " col=" + this.column + " files=" + this.files + " line=" + (this.column ? this.filesLine : this.files) + " wCur=" + (this._pass && this._pass.wCur) + " wAdv=" + (this._pass && this._pass.wAdv) + " lo=" + (this._pass && this._pass.lo) + " hi=" + (this._pass && this._pass.hi) + " need=" + (this._pass && this._pass.need) + " lead=" + (U.CONFIG.PASS_LEAD * this.speed + this.glideLead()));
      if (this.laneT > 0 || this.laneHalf > 0) console.log("lane t=" + battle.time.toFixed(3) + " laneT=" + this.laneT + " half=" + this.laneHalf + " axis=" + this.laneAxis + " off=" + this.laneOff + " side=" + this.laneSide + " for=" + this.laneFor + " W=" + this._laneW + " ready=" + this._laneReady + " meanDev=" + this.meanDev);`));
  } else if (process.env.DEVLOG_TICK) {
    // log every man's dev/target at one tick (the far-count threshold hunt)
    let src3b = fs.readFileSync(path.join(REF, "03b_battle.js"), "utf8");
    const danchor = "      const d = Math.sqrt(dx * dx + dy * dy);";
    if (!src3b.includes(danchor)) throw new Error("devlog anchor missing");
    src3b = src3b.replace(danchor, danchor + `\n      if (this.tick === Number(process.env.DEVLOG_TICK)) console.log("dev " + m.id + " slot=" + m.slot + " " + m.dev + " stuck=" + m.stuckT + " tx=" + tx + " ty=" + ty);`);
    (0, eval)(src3b);
    // dressNeeded inputs + the dress gain check (03_sim 1397-1402, 1519)
    let src3 = fs.readFileSync(path.join(REF, "03_sim.js"), "utf8");
    // the stall gate at the arrival ticks (the h2 hunt, plan 01g finish)
    if (process.env.STALL_DEBUG) {
      const stall_anchor = "      } else { this._stallX = undefined; this.stallT = 0; }";
      if (!src3.includes(stall_anchor)) throw new Error("stall anchor missing");
      src3 = src3.replace(stall_anchor, stall_anchor + `\n      if (process.env.STALL_DEBUG && battle.tick >= Number(process.env.STALL_DEBUG)) console.log("stall tick=" + battle.tick + " goal=" + (goal ? "some" : "null") + " dest=" + (this.dest ? "some" : "null") + " avMag=" + (typeof avMag !== "undefined" ? avMag.toFixed(3) : "?") + " moving=" + this.moving + " wheeling=" + this.wheeling + " qwait=" + this._queueWait + " stallT=" + this.stallT.toFixed(4) + " sx=" + this._stallX + " sy=" + this._stallY);`);
    }
    const dn_anchor = "      const C2 = U.CONFIG, lim = this.spacing * C2.DRESS_DEV;";
    if (!src3.includes(dn_anchor)) throw new Error("dressneeded anchor missing");
    const for_anchor = "      for (const m of this.members) if (m.dev > lim && (long || m.stuckT > C2.DRESS_STUCK)) return true;";
    if (!src3.includes(for_anchor)) throw new Error("dressneeded for-anchor missing");
    src3 = src3.replace(for_anchor, `      { let mxD = null, mxS = null, over = false; for (const mm of this.members) if (mm.dev > lim) { over = true; mxD = mxD == null ? mm.dev : Math.max(mxD, mm.dev); mxS = mxS == null ? mm.stuckT : Math.max(mxS, mm.stuckT); } if (over) console.log("dress_needed t=" + this._dressT.toFixed(3) + " long=" + long + " lim=" + lim + " max_dev=" + mxD + " max_stuck=" + mxS); }
` + for_anchor);
    const dress_anchor = "      if (!(after <= before * C2.DRESS_GAIN)) return 0;";
    if (!src3.includes(dress_anchor)) throw new Error("dress anchor missing");
    (0, eval)(src3.replace(dress_anchor, dress_anchor + `\n      console.log("dress t=" + this.battle.time.toFixed(3) + " before=" + before + " after=" + after + " newslot=" + Array.from(newSlot));`));
  } else if (process.env.PAIR_DEBUG) {
    let src3b = fs.readFileSync(path.join(REF, "03b_battle.js"), "utf8");
    // inject inside the bump branch (vn, inv, j all in scope there)
    const anchor = "              const j = -vn / inv;";
    if (!src3b.includes(anchor)) throw new Error("pair-debug anchor missing");
    src3b = src3b.replace(anchor, anchor + `
              if (globalThis.PAIR_M && (m === globalThis.PAIR_M || o === globalThis.PAIR_M)) console.log("pair m=" + m.id + " o=" + o.id + " sweep=" + sweep + " vn=" + vn + " j=" + j + " im=" + im + " io=" + io + " nx=" + nx + " ny=" + ny + " mvy=" + m.vy + " ovy=" + o.vy + " rvx=" + rvx + " rvy=" + rvy);`);
    (0, eval)(src3b);
  }
  const b2 = buildBattle();
  const F = U.Formation.prototype, B = U.Battle.prototype;
  F.updateMorale = () => {};      // plan 03 (advances deathT + morale flow)
  // updateTraffic stays LIVE from plan 01g on — the port is real
  B.tryStartCharge = () => {};    // plan 03
  B.updateTrample = () => {};     // plan 03
  if (id.startsWith("GAP-")) {
    B.astar = () => { throw new Error("astar fired during replay capture"); };
    B.buildPath = () => { throw new Error("buildPath fired during replay capture"); };
  }
  // updatePassage stays LIVE from plan 01f on — the port is real; the
  // pass-1 note records when a capture tick sits on the passage boundary
  if (process.env.PAIR_DEBUG) globalThis.PAIR_M = b2.members[Number(process.env.PAIR_DEBUG)];
  for (let i = 0; i < k; i++) b2.update(dt);
  if (process.env.PAIR_DEBUG && globalThis.PAIR_M) console.error("PAIR_LOG_START after-before");
  const before = dumpState(b2);
  b2.update(dt);
  const after = dumpState(b2);
  console.log(JSON.stringify({
    kind: "replay", course: id, level, k, dt: 1 / C.SIM_HZ, passage_boundary: passageBoundaryHit, before, after,
  }));
}

// ---- FIELD: the game itself (scenario battles, standing muster) -----------
// FIELD has no scripted orders — the menu's levels are the course (09_courses
// throws on id "FIELD"), and the original 132-check harness died with the
// remote.  What IS honest here: byte-determinism of the full scenario battle
// (the muster musters identically, every tick hashes identically) and the
// standing-block watches (cohesion floor, stuck ceiling) at L1/L2/L3 — the
// L3 run doubles as the perf measurement the plan-04 budget needs.  Arrival
// bars do not apply: nobody has ordered the blocks anywhere.
function runFieldTrace(level, ticks) {
  const b = new U.Battle({ ...U.SCENARIOS[level - 1] });
  // the movement-slice FIELD gate: morale/charges/inspiration are plan 03 —
  // neutralized on both sides exactly like the courses' replay captures, so
  // this verifies the MOVEMENT engine's determinism on the scenario battle.
  // The chess muster has a general: clearing the type flag empties the
  // inspiration aura (03b 395-410) instead of porting it.
  U.Formation.prototype.updateMorale = () => {};
  U.Battle.prototype.tryStartCharge = () => {};
  U.Battle.prototype.updateTrample = () => {};
  // the chess opening AI (updateAI) is plan 03/04 — without this it orders
  // pieces at tick 60 and the battle stops being a standing muster
  U.Battle.prototype.updateAI = () => {};
  for (const k of Object.keys(U.TYPES)) U.TYPES[k].general = false;
  const buf = Buffer.alloc(8);
  const eat = (h, v) => {
    buf.writeDoubleLE(v, 0);
    for (const byte of buf) h = ((h ^ BigInt(byte)) * 0x100000001b3n) & 0xffffffffffffffffn;
    return h;
  };
  const eatStr = (h, s) => {
    for (let i = 0; i < s.length; i++) h = ((h ^ BigInt(s.charCodeAt(i))) * 0x100000001b3n) & 0xffffffffffffffffn;
    return h;
  };
  const walkState = (h, v) => {
    if (v === null) return eatStr(h, "\x00n");
    if (typeof v === "boolean") return eatStr(h, v ? "\x00t" : "\x00f");
    if (typeof v === "number") {
      if (!isFinite(v)) return eatStr(h, "\x00n");
      return eat(h, v);
    }
    if (typeof v === "string") return eatStr(eatStr(h, "\x00s"), v);
    if (Array.isArray(v)) {
      h = eatStr(eatStr(h, "\x00a"), String(v.length));
      for (const x of v) h = walkState(h, x);
      return h;
    }
    const ks = Object.keys(v).sort();
    h = eatStr(eatStr(h, "\x00o"), String(ks.length));
    for (const k of ks) { h = eatStr(h, k); h = walkState(h, v[k]); }
    return h;
  };
  const fnv = () => {
    let h = 0xcbf29ce484222325n;
    for (const m of b.members) { h = eat(h, m.x); h = eat(h, m.y); h = eat(h, m.vx); h = eat(h, m.vy); }
    for (const f of b.formations) { h = eat(h, f.anchor.x); h = eat(h, f.anchor.y); }
    return h.toString(16).padStart(16, "0");
  };
  const fnv2 = () => walkState(0xcbf29ce484222325n, dumpState(b)).toString(16).padStart(16, "0");
  const forms = b.formations;
  const w = forms.map((f) => ({ name: f.name, cohMin: 100, stuckMax: 0 }));
  const line = (obj) => console.log(JSON.stringify(obj));
  line({ kind: "trace", course: "FIELD", level, ticks, men: b.members.length,
    formations: forms.map((f) => f.name) });
  let t = 0;
  const dt = 1 / C.SIM_HZ;
  for (let i = 1; i <= ticks; i++) {
    b.update(dt);
    t += dt;
    for (let fi = 0; fi < forms.length; fi++) {
      const f = forms[fi];
      if (f.cohesion < w[fi].cohMin) w[fi].cohMin = f.cohesion;
      for (const m of f.members) if (m.stuckT > w[fi].stuckMax) w[fi].stuckMax = m.stuckT;
    }
    if (process.env.STATE_DUMP !== undefined && Number(process.env.STATE_DUMP) === i)
      console.log(JSON.stringify({ tracedump: dumpState(b) }));
    line({ t: +t.toFixed(4), a: forms.map((f) => [+f.anchor.x.toFixed(6), +f.anchor.y.toFixed(6)]), h: fnv(), h2: fnv2() });
  }
  line({ report: { course: "FIELD", level, t: +t.toFixed(1),
    watches: w.map((x) => ({ name: x.name,
      arriveT: null, cohMin: +x.cohMin.toFixed(1), stuckMax: +x.stuckMax.toFixed(2),
      devMaxSp: null, walked: null })) } });
}

// ---- CLI -----------------------------------------------------------------
const args = process.argv.slice(2);
const mode = args[0];
if (mode === "--list") console.log(Object.keys(SCENES).join("\n"));
else if (mode === "--static") dumpStatic(args[1], Number(args[2]));
else if (mode === "--field") dumpField(Number(args[1]));
else if (mode === "--trace") runTrace(args[1], Number(args[2]), Number(args[3] ?? 3600));
else if (mode === "--replay") runReplay(args[1], Number(args[2]), Number(args[3]));
else if (mode === "--astar-dump") runAstarDump(args[1], Number(args[2]));
else if (mode === "--field-trace") runFieldTrace(Number(args[1]), Number(args[2]));
else {
  console.error("usage: run_course.mjs --static C L | --field L | --trace C L [TICKS] | --astar-dump C L | --list");
  process.exit(1);
}



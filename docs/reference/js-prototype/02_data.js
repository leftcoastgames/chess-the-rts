// 02_data.js — tuning tables, unit types, terrain, scenarios
(function () {
  const U = (globalThis.URTS = globalThis.URTS || {});
  const { clamp } = U.util;

  const CONFIG = {
    TILE: 32, COLS: 75, ROWS: 50,           // world = 2400 x 1600 px
    SIM_HZ: 30,
    ZOOM_MIN: 0.22, ZOOM_MAX: 2.6,
    LOD_INDIVIDUAL: 1.0, LOD_COHORT: 0.42,  // zoom thresholds (legion below cohort)
    LOD_HYST: 0.05,
    COHORT_SIZE: 8,                          // members per cohort sprite
    BRIGHT_MIN: 0.42,                        // glyph brightness at cohesion 0
    RED: 0xe23b3b, BLUE: 0x4d78e8,
    RED_CSS: "#e23b3b", BLUE_CSS: "#4d78e8",
    // morale thresholds
    ROUTE_AT: 30, WAVER_AT: 60, RALLY_AT: 45,
    // inspiration — a steady king or queen steadies the cohorts around it.
    // Stats only, as chosen: no morale flow while it stands, no aura bar, just fight.
    INSPIRE_RADIUS: 280,     // px from the general's anchor
    INSPIRE_ACC: 1.15,       // × accuracy of an inspired cohort's blows and shots
    INSPIRE_DMG: 1.12,       // × damage of an inspired cohort's blows and shots
    GENERAL_FALL: 25,        // army-wide morale hit when the king falls (queen: 15)
    // combat modifiers
    MAX_ACC: 0.95, MIN_ACC: 0.05,
    // movement — a deliberate pace.  A man covers about two body-widths a second,
    // a horse about four; the block itself walks slower than its men so that
    // holding a slot never requires running.
    WALK_ANCHOR: 0.85,      // the body moves at this fraction of member walk speed
    SIDE_ANCHOR: 0.72,      // short hops (no turn) are slower still
    SIDE_RANGE: 1.6,        // × bound radius — with SIDE_MIN: orders inside this range translate without turning
    SIDE_MIN: 110,          // px
    HURRY_MAX: 1.3,         // a man far from his slot may jog at most this fast
    ARRIVE_GAIN: 4.0,       // 1/s — approach speed ∝ distance to the slot (no overshoot, no fidget)
    ARRIVE_DEAD: 0.4,       // px — inside this a man is home: velocity exactly zero
    SLOT_JUMP: 12,          // px in one tick — a place that moved further was dealt anew: no motion of its own
    ACCEL: 4, DECEL: 12,    // × walk per second — how fast a man's velocity may change
    ANCHOR_ACCEL: 0.9,      // s for the body to reach walking speed
    ANCHOR_DECEL: 0.5,      // s for the body to shed it
    TURN_K: 0.9, TURN_MIN: 0.22, TURN_MAX: 0.9,   // rad/s wheel rate: clamp(0.9·walk / boundRadius)
    TURN_INPLACE: 1.05,     // rad — more misaligned than this and the body wheels before stepping off
    HOLD_MAX: 6,             // s — longest the body waits for stragglers before creeping on
    STALL_CREEP: 4,          // s — a body that has stood still this long with somewhere to go walks on at a creep …
    STALL_FREE: 8,           // s — … and at full pace after this long (never in a fight)
    ENGAGE_SPACINGS: 2.5,    // how far (in spacings) a man may lean out of his place to strike
    // collisions — bodies are hard: nobody stands inside anybody else
    BODY_K: 0.42,           // body radius = 0.42 × spacing (a compressed rank still fits)
    COLL_SLOP: 0.2,         // px — allowed overlap before positions are corrected
    FRICTION_FRIEND: 0.1,   // tangential rubbing between men of the same army
    FRICTION_ENEMY: 0.3,    // … and between enemies locked in melee
    RIGHT_OF_WAY: 0.5,      // a man with somewhere to go is this much harder to stop (inverse-mass scaling)
    SIDE_PUSH: 0.8,         // step-aside bias (× walk) for the man whose way is blocked
    SIDE_HOLD: 0.5,         // … and for the man standing in it
    CHARGE_SPEED: 1.35,     // × cav walk
    CHARGE_RANGE: 170,      // px — a rider charges an enemy this close, no further
    CHARGE_IMPACT: 0.8,     // trample blows only while still above this × walk (each blow costs 25%)
    CHARGE_MASS: 2.0,       // × weight at full charge momentum
    CHARGE_BLEED: 0.14,     // fraction of charge speed lost per tick of contact (scaled by the mass ratio)
    CHARGE_KNOCK: 90,       // px/s a body is thrown back per hit from a charging rider (× momentum)
    BRACE: 3.0,             // × mass of a man who is standing his ground against an enemy shove
    BRACE_CHARGE: 9.0,      // … and against a charging rider: the ranks behind him take the shove
    STAMINA_PER_PX: 0.0012, // stamina cost per px walked at a hurry (faster than the block's marching pace: the march itself is free)
    MEMBER_R: 5,             // px — individual clearance radius vs obstacles
    CLEAR_MAX: 256,          // px — clearance map saturation (a level-III block is 330 px wide)
    // a route costs length at ground speed plus fees (all in px of plain travel) —
    TIGHT_COST: 10,          // × d² — fee per px for a tile whose free radius falls short of the block's half frontage (× 5 / ranks, at least × 0.3)
    FRIEND_COST: 1.0,        // px per px — fee for ground under a friendly block: crossing it costs its width again
    ROOM_MARGIN: 8,          // px of free ground wanted beyond the block's own half frontage
    PLAN_BUDGET_WORK: 40000, // route-search work (tile-fee evaluations) per tick at most (a block that misses out plans next tick)
    REPLAN_TICKS: 45,        // ticks between looks at an existing route (1.5 s), each block in its own tick
    REPLAN_GAIN: 0.1,        // a reviewed route is swapped only for one at least this much cheaper (no wavering)
    LOOK_ROOM: 0.8,          // × room — look-ahead along the route: short where the ground is tight, so a passage is threaded, not cut
    LOOK_MIN: 30,            // px — shortest look-ahead
    LOOK_MAX_K: 0.4,         // × bound radius — longest look-ahead (a corner costs the same time at any look-ahead: the wheel rate is the limit)
    // ---- traffic between friends ----
    // traffic between friendly blocks
    LANE_HOLD: 0.6,          // s — a lane stays held this long after the last pusher through it
    LANE_MARGIN: 24,         // px of lane beyond the pusher's half frontage, each side
    LANE_LEAD: 5,            // s — a lane opens while the presser is this many seconds off, at the pace it is making
    LANE_WALK: 0.9,          // of the walk — how fast the wings are asked to walk out or home, across the lane
    LANE_PACE: 0.5,          // of the walk — the body's pace while its wings walk out or home
    LANE_PRESS: 1.5,         // x — a marcher at least this much faster than a block parts its ranks (cavalry through foot; foot follows foot)
    LANE_TOUCH: 6,           // px — a lane opens only where the presser's body on its line comes within this of the block
    TRAFFIC_LOOK: 420,       // px — how far ahead a marching block looks for friends on its way
    YIELD_STANDOFF: 20,      // px — it halts this far short of the block that has right of way
    YIELD_LOOK: 5,           // s — courses that cross within this time are waited for
    YIELD_SWEEP: 3,          // s — … standing clear of the ground the other covers in this time
    YIELD_MAX: 12,           // s — longest it stands at a holding point before going on anyway
    YIELD_RENEW: 6,          // s — … and is not held again for the same friend inside this time
    FOLLOW_ALIGN: 0.7,       // rad — a friend ahead, headed within this of one's own facing, is the same stream
    FOLLOW_GAP: 16,          // px — the open ground a follower keeps to the block ahead
    FOLLOW_GAIN: 0.6,        // 1/s — how quickly a follower closes or opens that gap
    GOAL_WAIT_MAX: 8,        // s — how long a block waits for a standing friend that still has an order
    // ---- passages narrower than the block: it closes up into fewer files, then opens out ----
    PASS_MARGIN: 8,          // px of free ground an outer file's man wants between himself and the wall
    PASS_LEAD: 2.6,          // × speed — how far ahead of its front rank a block starts closing up
    PASS_DEPTH_K: 2.5,       // a block closes up only while its depth stays within this multiple (deeper blocks flow instead)
    PASS_INT: 0.6,           // s at least between two changes of frontage
    GLIDE_JOG: 1.15,         // × the walk — the quickest a place may travel over the ground to where a lattice laid out anew puts it: its man keeps it with a light jog
    GLIDE_SLOW: 0.45,        // × the walk — and the slowest: a man who all but stood still while the body marched on would look stuck
    GLIDE_MIN: 0.6,          // s — the shortest such glide
    GLIDE_MAX: 16,           // s — the longest: a place further out than its man can reach in that time is dealt in a body that waits for him
    ASSIGN_EXACT: 96,        // men — a block up to this size is dealt its places in one piece (a few milliseconds)
    ASSIGN_LEAF: 48,         // men — a bigger one is cut in halves, down to pieces of this size
    LAT_RATE: 0.6,           // × speed — how fast the lattice steps sideways to stand squarely in a passage
    SQUEEZE_MIN: 0.5,        // widest compression of the frontage (the depth grows in proportion)
    SQUEEZE_RATE: 0.3,       // per s — how fast the ranks close up / open out again
    COMPACT_FRAC: 0.2,       // close gaps when >20% of the lattice is empty
    COMPACT_INT: 2.5,        // s — minimum interval between gap-closing
    // dressing ranks after a march: men a wheel or a squeeze left stuck on the wrong
    // side of comrades in place are re-seated once the body is at rest (dressRanks)
    DRESS_DEV: 2.5,          // × spacing — farther than this from his place: a man is adrift
    DRESS_STUCK: 1.0,        // s — without net progress: jammed, not merely late
    DRESS_WAIT: 2.5,         // s — the body must have stood still this long first
    DRESS_LONG: 10,          // s — at rest this long, every adrift man is re-seated, jammed or not
    DRESS_INT: 4,            // s — least interval between two re-seatings
    DRESS_GAIN: 0.75,        // a re-seating must cut the adrift men's remaining way to this fraction
    // pools (visual caps)
    MAX_CORPSES: 1500, MAX_SHARDS: 600, MAX_POPUPS: 40,
  };

  // Cohesion bands -> attack & defense multipliers (Total-War style bands)
  const COH_BANDS = [
    { min: 75, mul: 1.25, label: "Ordered" },
    { min: 50, mul: 1.10, label: "Close" },
    { min: 25, mul: 0.90, label: "Loose" },
    { min: 0, mul: 0.75, label: "Disordered" },
  ];
  const cohMul = (c) => { for (const b of COH_BANDS) if (c >= b.min) return b.mul; return 0.75; };
  const cohLabel = (c) => { for (const b of COH_BANDS) if (c >= b.min) return b.label; return "?"; };

  // Unit types — the Chess RTS roster.  range acts as melee contact radius for melee
  // units.  speed = walking pace in px/s (≈ 2 body-widths/s on foot, ≈ 4 mounted).
  // The white (outline) glyph is the light variant of a piece, the black (filled)
  // glyph the heavy one; armies are tinted red / blue on top, as before.
  //   pawns   – numerous and cheap; dmg 1, thin skins, the battle's filler
  //   bishops – ranged; the light one outranges, the heavy one hits harder
  //   knights – cavalry; the heavy pair is the shock arm
  //   rooks   – heavy infantry: slow, hp 4–6, the grinding anvil
  //   king    – a general: slow, harmless, and worth 25 army morale while alive
  //   queen   – a combat general: fights like cavalry and inspires the same way
  const TYPES = {
    pawnL:   { name: "Pawns (light)",   glyph: "♙", hp: 2, speed: 34, range: 26,  dmg: 1, interval: 1.2,
               acc: 0.50, moraleBase: 55, spacing: 13, weight: 1.0,  melee: true },
    pawnH:   { name: "Pawns (heavy)",   glyph: "♟", hp: 3, speed: 31, range: 26,  dmg: 1, interval: 1.0,
               acc: 0.55, moraleBase: 65, spacing: 13, weight: 1.15, melee: true },
    bishopL: { name: "Bishops (light)", glyph: "♗", hp: 2, speed: 34, range: 250, dmg: 1, interval: 1.9,
               acc: 0.48, moraleBase: 60, spacing: 16, weight: 0.6,  melee: false, projectile: true },
    bishopH: { name: "Bishops (heavy)", glyph: "♝", hp: 3, speed: 30, range: 185, dmg: 2, interval: 2.5,
               acc: 0.55, moraleBase: 70, spacing: 16, weight: 0.8,  melee: false, projectile: true },
    knightL: { name: "Knights (light)", glyph: "♘", hp: 3, speed: 82, range: 34,  dmg: 1, interval: 0.9,
               acc: 0.60, moraleBase: 60, spacing: 19, weight: 1.0,  melee: true, cavalry: true },
    knightH: { name: "Knights (heavy)", glyph: "♞", hp: 4, speed: 88, range: 36,  dmg: 2, interval: 1.0,
               acc: 0.65, moraleBase: 80, spacing: 21, weight: 1.5,  melee: true, cavalry: true },
    rookL:   { name: "Rooks (light)",   glyph: "♖", hp: 4, speed: 30, range: 30,  dmg: 1, interval: 1.1,
               acc: 0.62, moraleBase: 80, spacing: 14, weight: 1.3,  melee: true },
    rookH:   { name: "Rooks (heavy)",   glyph: "♜", hp: 6, speed: 27, range: 30,  dmg: 2, interval: 1.3,
               acc: 0.66, moraleBase: 92, spacing: 14, weight: 1.6,  melee: true },
    king:    { name: "King",            glyph: "♔", hp: 4, speed: 24, range: 28,  dmg: 1, interval: 1.4,
               acc: 0.50, moraleBase: 95, spacing: 15, weight: 1.2,  melee: true, general: true },
    queen:   { name: "Queen",           glyph: "♛", hp: 4, speed: 84, range: 34,  dmg: 2, interval: 0.95,
               acc: 0.65, moraleBase: 90, spacing: 20, weight: 1.5,  melee: true, cavalry: true, general: true },
  };

  // Terrain. gen avoids the deployment bands near either edge.
  const TERRAIN = {
    0: { glyph: "·", color: "#584f40", speed: 1.0, pass: true,  name: "plains" },  // plains
    1: { glyph: "♣", color: "#3f7a3a", speed: 0.6, pass: true,  name: "forest" },  // forest
    2: { glyph: "△", color: "#8a744a", speed: 0.85, pass: true, name: "hill" },    // hill
    3: { glyph: "▲", color: "#7d7d7d", speed: 1.0, pass: false, name: "rock" },    // rock
    4: { glyph: "≈", color: "#3f6f9f", speed: 1.0, pass: false, name: "water" },   // water
  };

  // Terrain for a field of COLS x ROWS tiles.  The deployment zones (the outermost
  // `band` px at each side) stay free of water and rock.  Features are placed by
  // fraction of the field and their number and size grow with its area, so a larger
  // level gets a field of the same character (the 75 x 50 field comes out as before).
  function genTerrain(rng, COLS, ROWS, TILE, band) {
    band = band || 540;
    const tiles = new Uint8Array(COLS * ROWS);
    const at = (c, r) => tiles[r * COLS + c];
    // water wins over everything; rock over woods and hills; woods and hills only
    // over each other and open ground — so a lake is never buried by a later wood
    const set = (c, r, v) => {
      if (c < 0 || c >= COLS || r < 0 || r >= ROWS) return;
      const i = r * COLS + c, cur = tiles[i];
      if (v === 4 || (cur !== 4 && (v === 3 || cur < 3))) tiles[i] = v;
    };

    // blob: random-walk clump of terrain type (whole tiles only: a fractional
    // index into the typed array writes nothing)
    function blob(cx, cy, size, type) {
      cx |= 0; cy |= 0;
      let c = cx, r = cy;
      for (let i = 0; i < size; i++) {
        set(c, r, type);
        set(c + 1, r, type); set(c - 1, r, type); set(c, r + 1, type); set(c, r - 1, type);
        c += ((rng() * 3) | 0) - 1; r += ((rng() * 3) | 0) - 1;
        if (rng() < 0.25) { c = cx + ((rng() * 7) | 0) - 3; r = cy + ((rng() * 7) | 0) - 3; }
      }
    }
    // deployment bands are x<band-20 and x>COLS*TILE-(band-20) px
    const W = COLS * TILE, safe = band - 20;
    const k = W / 2400;                                  // horizontal scale of the field
    const area = (COLS * ROWS) / (75 * 50);              // area scale of the field
    // more blobs, each a little bigger, so that the covered share of the field
    // stays the same whatever its size (count x size^2 grows with the area)
    const many = (n) => Math.max(1, Math.round(n * Math.sqrt(area)));
    const size = (s) => Math.max(8, Math.round(s * Math.sqrt(Math.sqrt(area))));
    // a feature's x in pixels -> a whole tile column; `safe` keeps clear of both
    // deployment bands (rock and water), `any` lets woods and hills cover the field
    const col = (px, lo, hi) => clamp(Math.round(px / TILE), lo, hi);
    const safeC = (px) => col(px, Math.ceil(safe / TILE) + 2, Math.floor((W - safe) / TILE) - 2);
    const anyC = (px) => col(px, 2, COLS - 3);

    // one lake + rocky spine in the middle, forests and hills scattered
    blob(safeC(1150 * k), 8 + (rng() * 10 | 0), size(90), 4);
    for (let i = 0; i < many(5); i++) blob(safeC((900 + rng() * 600) * k), 6 + (rng() * (ROWS - 12) | 0), size(30), 3);
    for (let i = 0; i < many(9); i++) blob(anyC(rng() * W), 4 + (rng() * (ROWS - 8) | 0), size(55), 1);
    for (let i = 0; i < many(7); i++) blob(anyC(rng() * W), 4 + (rng() * (ROWS - 8) | 0), size(40), 2);
    // deployment bands (x<band / x>W-band) stay clean — wipe any obstacle that leaked in
    const limL = Math.ceil(band / TILE);
    const limR = COLS - Math.ceil(band / TILE);
    for (let r = 0; r < ROWS; r++) {
      for (let c = 0; c < limL; c++) if (at(c, r) === 3 || at(c, r) === 4) set(c, r, 0);
      for (let c = limR; c < COLS; c++) if (at(c, r) === 3 || at(c, r) === 4) set(c, r, 0);
    }
    return tiles;
  }

  // Euclidean distance transform (two-pass Felzenszwalb 1D squared distance, per row/column).
  // clearance[i] = pixel distance to the nearest impassable tile center (saturating at CLEAR_MAX).
  function buildClearance(tiles, COLS, ROWS, TILE, CLEAR_MAX) {
    const INF = 1e9;
    const d = new Float32Array(COLS * ROWS);
    for (let i = 0; i < d.length; i++) d[i] = U.TERRAIN[tiles[i]].pass ? INF : 0;

    // 1D squared distance transform with lower-envelope parabolas
    const dt1d = (f, n) => {
      const v = new Int32Array(n), z = new Float32Array(n + 1);
      let k = 0;
      v[0] = 0; z[0] = -INF; z[1] = INF;
      for (let q = 1; q < n; q++) {
        let s;
        while (true) {
          s = ((f[q] + q * q) - (f[v[k]] + v[k] * v[k])) / (2 * q - 2 * v[k]);
          if (s <= z[k]) k--;
          else break;
        }
        k++;
        v[k] = q; z[k] = s; z[k + 1] = INF;
      }
      k = 0;
      for (let q = 0; q < n; q++) {
        while (z[k + 1] < q) k++;
        d2[q] = (q - v[k]) * (q - v[k]) + f[v[k]];
      }
    };
    const d2 = new Float32Array(Math.max(COLS, ROWS));
    const tmp = new Float32Array(Math.max(COLS, ROWS));

    // rows
    for (let r = 0; r < ROWS; r++) {
      for (let c = 0; c < COLS; c++) tmp[c] = d[r * COLS + c];
      dt1d(tmp, COLS);
      for (let c = 0; c < COLS; c++) d[r * COLS + c] = d2[c];
    }
    // columns
    for (let c = 0; c < COLS; c++) {
      for (let r = 0; r < ROWS; r++) tmp[r] = d[r * COLS + c];
      dt1d(tmp, ROWS);
      for (let r = 0; r < ROWS; r++) d[r * COLS + c] = d2[r];
    }
    // squared tile distance -> pixel clearance, saturating
    const out = new Float32Array(COLS * ROWS);
    for (let i = 0; i < out.length; i++) {
      out[i] = d[i] >= INF ? CLEAR_MAX : Math.min(CLEAR_MAX, Math.sqrt(d[i]) * TILE);
    }
    return out;
  }

  // The Chess RTS muster.  Each side fields one chess army scaled up to `men` men a
  // cohort: 8 pawn cohorts in the front rank, and rooks, knights, bishops, the king
  // and the queen in the back rank — 16 equal cohorts (the chosen split).  Light
  // variants hold the queenside wing, heavy the kingside.  Blue's list runs h-file →
  // a-file from the north, so the two armies are point-symmetric like a real board:
  // the kings face each other on the e-file, the queens on the d-file.
  function chessSides(men) {
    const Q = men;
    const red = [
      // back rank, a-file → h-file (north → south)
      ["rookL", Q, "Queen's Rook"], ["knightL", Q, "Queen's Knight"], ["bishopL", Q, "Queen's Bishop"],
      ["queen", Q, "The Queen"], ["king", Q, "The King"],
      ["bishopH", Q, "King's Bishop"], ["knightH", Q, "King's Knight"], ["rookH", Q, "King's Rook"],
      // front rank of pawns, a → h
      ["pawnL", Q, "Queen's Rook's Pawns"], ["pawnL", Q, "Queen's Knight's Pawns"],
      ["pawnL", Q, "Queen's Bishop's Pawns"], ["pawnL", Q, "Queen's Pawns"],
      ["pawnH", Q, "King's Pawns"], ["pawnH", Q, "King's Bishop's Pawns"],
      ["pawnH", Q, "King's Knight's Pawns"], ["pawnH", Q, "King's Rook's Pawns"],
    ];
    const blue = [
      // same a-file → h-file order as red (kings on the e-file, queens on the d),
      // with the variants point-symmetric: blue's queenside wing is the heavy one
      ["rookH", Q, "Queen's Rook"], ["knightH", Q, "Queen's Knight"], ["bishopH", Q, "Queen's Bishop"],
      ["queen", Q, "The Queen"], ["king", Q, "The King"],
      ["bishopL", Q, "King's Bishop"], ["knightL", Q, "King's Knight"], ["rookL", Q, "King's Rook"],
      ["pawnH", Q, "Queen's Rook's Pawns"], ["pawnH", Q, "Queen's Knight's Pawns"],
      ["pawnH", Q, "Queen's Bishop's Pawns"], ["pawnH", Q, "Queen's Pawns"],
      ["pawnL", Q, "King's Pawns"], ["pawnL", Q, "King's Bishop's Pawns"],
      ["pawnL", Q, "King's Knight's Pawns"], ["pawnL", Q, "King's Rook's Pawns"],
    ];
    return { red, blue };
  }

  // `men` = soldiers per cohort (equal cohorts).  Red (player) musters in the west,
  // Blue (AI) in the east; every level fights the same chess board at its own scale.
  const SCENARIOS = [
    { key: "1", name: "I · SKIRMISH", sub: "~600 soldiers — chess armies", seed: 20261205, men: 19 },
    { key: "2", name: "II · BATTLE", sub: "~2,400 soldiers — chess armies", seed: 77, map: [75, 75], men: 75 },
    { key: "3", name: "III · CARNAGE", sub: "~15,000 soldiers — chess armies, stress test", seed: 4242, map: [144, 100], men: 469 },
  ];

  U.CONFIG = CONFIG;
  U.COH_BANDS = COH_BANDS;
  U.cohMul = cohMul;
  U.cohLabel = cohLabel;
  U.TYPES = TYPES;
  U.TERRAIN = TERRAIN;
  U.genTerrain = genTerrain;
  U.buildClearance = buildClearance;
  U.SCENARIOS = SCENARIOS;
  U.chessSides = chessSides;
})();

// 04_atlas.js — font loading, glyph atlas (one plain 2D canvas), minimap canvas
(function () {
  const U = (globalThis.URTS = globalThis.URTS || {});
  const C = U.CONFIG;

  const FONT_CSS = "'GlyphFont','Segoe UI Symbol','Noto Sans Symbols','DejaVu Sans',sans-serif";

  // every glyph we bake — one font, one atlas, any character (the "raid Unicode" principle)
  const UNIT_GLYPHS = ["♙", "♟", "♖", "♜", "♘", "♞", "♗", "♝", "♔", "♛"];
  const ATLAS_W = 1024, ATLAS_H = 192;

  async function loadGlyphFont() {
    const load = async () => {
      const bin = atob(globalThis.URTS_FONT_B64);
      const bytes = new Uint8Array(bin.length);
      for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
      const ff = new FontFace("GlyphFont", bytes.buffer);
      await ff.load();
      document.fonts.add(ff);
    };
    await Promise.race([load(), new Promise((r) => setTimeout(r, 3000))]);
    try { await document.fonts.load("40px GlyphFont", "♙♟♖♜♘♞♗♝♔♛▲△♣♠†↑»×·0123456789-"); } catch (e) { /* fall through */ }
  }

  function drawChar(ctx, ch, cx, base, size, color) {
    ctx.fillStyle = color;
    ctx.font = size + "px " + FONT_CSS;
    ctx.textAlign = "center";
    ctx.textBaseline = "alphabetic";
    // VS15 keeps ♟ in text presentation on platforms with emoji fallbacks
    ctx.fillText(ch + (ch === "♟" ? "\uFE0E" : ""), cx, base);
  }

  // Bake everything white into one canvas (tinted per instance in the shader).
  // A frame records where its cell sits in the atlas and, for glyphs, the ink
  // bounds inside the cell, so a billboard can put the ink's bottom on the ground.
  function bakeAtlas() {
    const cv = document.createElement("canvas");
    cv.width = ATLAS_W; cv.height = ATLAS_H;
    const ctx = cv.getContext("2d");
    const frames = {};
    let x = 2, y = 2, rowH = 0;
    const place = (name, w, h, draw) => {
      if (x + w + 2 > ATLAS_W) { x = 2; y += rowH + 2; rowH = 0; }
      const f = {
        name, x, y, w, h, ink: null, bias: 0, shift: 0,
        u0: (x + 0.5) / ATLAS_W, v0: (y + 0.5) / ATLAS_H, du: (w - 1) / ATLAS_W, dv: (h - 1) / ATLAS_H,
      };
      draw(f);
      frames[name] = f;
      x += w + 2;
      rowH = Math.max(rowH, h);
    };
    // a glyph drawn in the middle of its cell; the ink bounds come from measureText
    const glyph = (ch, size, dy = 0) => (f) => {
      const cx = f.x + f.w / 2, base = f.y + f.h / 2 + size * 0.36 + dy;
      drawChar(ctx, ch, cx, base, size, "#ffffff");
      const m = ctx.measureText(ch + (ch === "♟" ? "\uFE0E" : ""));
      const l = m.actualBoundingBoxLeft || 0, r = m.actualBoundingBoxRight || 0;
      const a = m.actualBoundingBoxAscent || size * 0.7, d = m.actualBoundingBoxDescent || 0;
      f.ink = { x0: cx - l, y0: base - a, x1: cx + r, y1: base + d };
      f.bias = (f.y + f.h - f.ink.y1) / f.h;                       // cell below the ink (fraction)
      f.shift = ((f.ink.x0 + f.ink.x1) / 2 - cx) / f.w;             // ink centre off the cell centre
    };
    const solid = (f) => { f.ink = { x0: f.x, y0: f.y, x1: f.x + f.w, y1: f.y + f.h }; };

    // unit glyphs
    for (const g of UNIT_GLYPHS) place("u" + g, 56, 72, glyph(g, 48));
    // digits and count signs (cohort / banner labels)
    for (let i = 0; i < 10; i++) place("d" + i, 26, 36, glyph(String(i), 28));
    place("x", 28, 36, glyph("×", 26));
    place("minus", 22, 36, glyph("-", 28));
    // scenery billboards (tinted: two kinds of tree, a rock crag)
    place("tree", 72, 96, glyph("♣", 84));
    place("tree2", 72, 96, glyph("♠", 84));
    place("rock", 80, 96, glyph("▲", 80));
    // arrow projectile
    place("arrow", 28, 36, glyph("↑", 30));
    // corpse marker
    place("corpse", 26, 36, glyph("†", 28));
    // procedural cracks (morale damage) — jagged polylines from the centre
    const crack = (segs, seed) => (f) => {
      const cx = f.x + f.w / 2, cy = f.y + f.h / 2;
      ctx.strokeStyle = "#ffffff";
      ctx.lineWidth = 2.5;
      ctx.lineCap = "round";
      let rnd = seed;
      const rand = () => (rnd = (rnd * 9301 + 49297) % 233280) / 233280;
      for (let i = 0; i < segs; i++) {
        const a = (i / segs) * Math.PI * 2 + rand() * 0.9;
        let px = cx, py = cy, len = 0;
        const total = 7 + rand() * 10;
        ctx.beginPath();
        ctx.moveTo(px, py);
        while (len < total) {
          const step = 3 + rand() * 4;
          const na = a + (rand() - 0.5) * 1.1;
          px += Math.cos(na) * step; py += Math.sin(na) * step;
          len += step;
          ctx.lineTo(px, py);
        }
        ctx.stroke();
      }
      solid(f);
    };
    place("crackA", 44, 44, crack(3, 7));
    place("crackB", 44, 44, crack(6, 99));
    // shatter shards (small triangles)
    for (let i = 0; i < 3; i++) {
      place("shard" + i, 16, 16, (f) => {
        const cx = f.x + f.w / 2, cy = f.y + f.h / 2, s = 4 + i * 2;
        ctx.fillStyle = "#ffffff";
        ctx.beginPath();
        ctx.moveTo(cx - s, cy + s * 0.7);
        ctx.lineTo(cx + s * 0.9, cy - s * 0.4);
        ctx.lineTo(cx - s * 0.2, cy - s);
        ctx.closePath();
        ctx.fill();
        solid(f);
      });
    }
    return { canvas: cv, frames };
  }

  // ink height of a frame in cell units (1 for non-glyph frames)
  function inkScale(f) {
    return f.ink ? (f.ink.y1 - f.ink.y0) / f.h : 1;
  }

  // minimap: the field as colour patches (one pixel block per tile) with the
  // roads drawn on top; the renderer adds formations and the camera footprint
  function buildMinimapCanvas(battle, roads, colors) {
    const px = 8;
    const cv = document.createElement("canvas");
    const cols = battle.cols, rows = battle.rows;
    cv.width = cols * px; cv.height = rows * px;
    const ctx = cv.getContext("2d");
    for (let r = 0; r < rows; r++) {
      for (let c = 0; c < cols; c++) {
        const k = battle.tiles[r * cols + c];
        const col = colors[k] || [0.5, 0.5, 0.5];
        ctx.fillStyle = `rgb(${Math.round(col[0] * 255)},${Math.round(col[1] * 255)},${Math.round(col[2] * 255)})`;
        ctx.fillRect(c * px, r * px, px, px);
      }
    }
    if (roads && roads.length) {
      ctx.strokeStyle = "#c9b98c";
      ctx.lineWidth = px * 0.9;
      ctx.lineJoin = "round";
      ctx.lineCap = "round";
      for (const road of roads) {
        ctx.beginPath();
        road.forEach(([x, y], i) => { if (i === 0) ctx.moveTo(x / C.TILE * px, y / C.TILE * px); else ctx.lineTo(x / C.TILE * px, y / C.TILE * px); });
        ctx.stroke();
      }
    }
    return cv;
  }

  U.atlas = { FONT_CSS, UNIT_GLYPHS, ATLAS_W, ATLAS_H, loadGlyphFont, bakeAtlas, inkScale, buildMinimapCanvas };
})();

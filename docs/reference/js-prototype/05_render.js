// 05_render.js — WebGL2 field renderer: polygon terrain with a zoom-scaled checker,
// water / road / zone decals, world-upright glyph billboards in three LOD bands,
// effects, a 2D overlay for selection + orders, and the minimap
(function () {
  const U = (globalThis.URTS = globalThis.URTS || {});
  const C = U.CONFIG;
  const W = U.world, A = U.atlas;
  const { clamp } = U.util;
  const STRIDE = W.STRIDE;

  const SKY_TOP = [0.33, 0.46, 0.63], SKY_HORIZON = [0.87, 0.88, 0.84];
  const GROUND_FAR = [0.38, 0.37, 0.285];           // = the apron's colour under the flat-ground light
  const LIGHT = (() => { const l = [-0.48, -0.36, 0.80], L = Math.hypot(l[0], l[1], l[2]); return [l[0] / L, l[1] / L, l[2] / L]; })();
  const CELL_TILES = [2, 4, 8];                 // checker cell per LOD band (in tiles)
  const INK_H = 1.6, COHORT_H = 2.6;            // glyph ink height, in spacings
  const STATE_COLOR = { steady: [0.95, 0.93, 0.89], wavering: [1.0, 0.72, 0.30], routing: [1.0, 0.36, 0.30] };

  // ---------------------------------------------------------------- shaders
  const VERT_SKY = `#version 300 es
  precision highp float;
  out vec2 vY;
  void main(){
    vec2 p = vec2(gl_VertexID == 1 ? 3.0 : -1.0, gl_VertexID == 2 ? 3.0 : -1.0);
    vY = p;
    gl_Position = vec4(p, 0.9999, 1.0);
  }`;
  const FRAG_SKY = `#version 300 es
  precision highp float;
  in vec2 vY;
  uniform vec3 uTop; uniform vec3 uHorizon; uniform vec2 uRange;
  out vec4 o;
  void main(){
    float y = vY.y * 0.5 + 0.5;                       // 0 bottom .. 1 top of the screen
    vec3 c = y > uRange.y ? mix(uHorizon, uTop, pow(clamp((y - uRange.y) / max(uRange.x, 0.02), 0.0, 1.0), 0.65))
                          : mix(uHorizon, uTop * 0.55 + 0.2, clamp((uRange.y - y) / 0.3, 0.0, 1.0));
    o = vec4(c, 1.0);
  }`;

  const VERT_TERRAIN = `#version 300 es
  precision highp float;
  layout(location=0) in vec3 aPos;
  layout(location=1) in vec3 aNrm;
  layout(location=2) in vec4 aCol;
  uniform mat4 uVP;
  out vec3 vCol; out vec3 vWorld; out vec3 vNrm; out float vFlat;
  void main(){
    gl_Position = uVP * vec4(aPos, 1.0);
    vWorld = aPos; vNrm = aNrm; vCol = aCol.rgb; vFlat = aCol.a;
  }`;
  const FRAG_TERRAIN = `#version 300 es
  precision highp float;
  in vec3 vCol; in vec3 vWorld; in vec3 vNrm; in float vFlat;
  uniform float uCell; uniform vec3 uEye; uniform vec3 uFog; uniform vec3 uFogCol; uniform vec3 uLight;
  out vec4 o;
  void main(){
    vec3 col = vCol;
    if (vFlat < 1.5) {
      vec3 n = normalize(vNrm);
      if (vFlat < 0.5) {
        // checkerboard in cells that scale with the zoom (same LOD as the units)
        vec2 g = floor(vWorld.xy / uCell);
        col *= 1.0 + (mod(g.x + g.y, 2.0) - 0.5) * 0.18;
        vec2 fw = fwidth(vWorld.xy / uCell);
        vec2 f = fract(vWorld.xy / uCell);
        float e = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y));
        float ePx = e / max(fw.x, fw.y);                                   // screen px to the nearest cell edge
        float vis = smoothstep(5.0, 14.0, 1.0 / max(fw.x, fw.y));          // lines fade out when cells get tiny
        col *= 1.0 - 0.2 * vis * (1.0 - smoothstep(0.0, 1.5, ePx));
        // height contours every 40 px: the relief reads straight off the polygons
        float hc = fract(vWorld.z / 40.0);
        float dl = min(hc, 1.0 - hc) * 40.0 / max(fwidth(vWorld.z), 1e-4);
        col *= 1.0 - 0.10 * vis * (1.0 - smoothstep(0.0, 1.2, dl));
      }
      // one sun, flat per polygon (the apron outside the field is lit but plain)
      col *= 0.55 + 0.5 * max(0.0, dot(n, uLight));
    }
    float fog = uFog.z * smoothstep(uFog.x, uFog.y, distance(vWorld, uEye));
    o = vec4(mix(col, uFogCol, fog), 1.0);
  }`;

  const VERT_FLAT = `#version 300 es
  precision highp float;
  layout(location=0) in vec3 aPos;
  layout(location=1) in vec4 aCol;
  uniform mat4 uVP;
  out vec4 vCol; out vec3 vWorld;
  void main(){
    gl_Position = uVP * vec4(aPos, 1.0);
    vCol = aCol; vWorld = aPos;
  }`;
  const FRAG_FLAT = `#version 300 es
  precision highp float;
  in vec4 vCol; in vec3 vWorld;
  uniform float uKind; uniform float uTime; uniform vec3 uEye; uniform vec3 uFog; uniform vec3 uFogCol;
  out vec4 o;
  void main(){
    vec3 col = vCol.rgb;
    if (uKind > 0.5) {
      float w = sin(vWorld.x * 0.09 + uTime * 1.3) * sin(vWorld.y * 0.07 - uTime * 0.9);
      col *= 1.0 + 0.10 * w;
      col += 0.05 * smoothstep(0.6, 1.0, sin(vWorld.x * 0.05 - vWorld.y * 0.04 + uTime * 0.7));
    }
    float fog = uFog.z * smoothstep(uFog.x, uFog.y, distance(vWorld, uEye));
    o = vec4(mix(col, uFogCol, fog), uKind > 0.5 ? 0.78 : vCol.a);   // water: the bed shows through
  }`;

  const VERT_SPRITE = `#version 300 es
  precision highp float;
  layout(location=0) in vec2 aCorner;
  layout(location=1) in vec3 aPos;
  layout(location=2) in vec4 aRect;
  layout(location=3) in vec4 aColor;
  layout(location=4) in vec2 aSize;
  layout(location=5) in vec2 aRotMode;
  layout(location=6) in vec2 aBiasShift;
  uniform mat4 uVP; uniform vec3 uEye; uniform vec3 uRight; uniform vec3 uUp;
  out vec2 vUv; out vec4 vColor; out vec3 vWorld;
  void main(){
    float mode = aRotMode.y, w = aSize.x, h = aSize.y;
    vec3 base = aPos;
    vec3 rx, uy; float ox, oy;
    vec3 toEye = uEye - base;
    vec3 th = vec3(toEye.xy, 0.0);
    float L = length(th);
    // a standing billboard faces the eye: it keeps its whole shape and size at any
    // camera tilt (a merely upright quad would flatten as the camera looks down),
    // while its bottom edge stays glued to the man's place on the map
    rx = uRight; uy = uUp;
    if (mode < 0.5) {
      // corner.y = 0 is the TOP of the atlas cell, so it must rise: the cell spans
      // from bias*h below the anchor to (1 - bias)*h above it (ink bottom on the anchor)
      ox = ((aCorner.x - 0.5) + aBiasShift.y) * w;
      oy = ((1.0 - aCorner.y) - aBiasShift.x) * h;
    } else if (mode < 1.5) {
      float c = cos(aRotMode.x), s = sin(aRotMode.x);
      vec2 q = (aCorner - 0.5) * vec2(w, h);
      rx = vec3(c, s, 0.0); uy = vec3(-s, c, 0.0);
      ox = q.x; oy = q.y;
    } else {
      float c = cos(aRotMode.x), s = sin(aRotMode.x);
      vec2 q = vec2((aCorner.x - 0.5) * w, (0.5 - aCorner.y) * h);   // unflipped text
      ox = q.x * c - q.y * s; oy = q.x * s + q.y * c;
      base += toEye / max(length(toEye), 1.0) * 1.5;     // just in front of the glyph it lies on
    }
    vec3 p = base + rx * ox + uy * oy;
    vWorld = p;
    vUv = aRect.xy + aCorner * aRect.zw;
    vColor = aColor;
    gl_Position = uVP * vec4(p, 1.0);
  }`;
  const FRAG_SPRITE = `#version 300 es
  precision highp float;
  precision highp sampler2D;
  in vec2 vUv; in vec4 vColor; in vec3 vWorld;
  uniform sampler2D uTex; uniform vec3 uEye; uniform vec3 uFog; uniform vec3 uFogCol;
  out vec4 o;
  void main(){
    float a = texture(uTex, vUv).a;
    if (a < 0.12) discard;
    float fog = uFog.z * smoothstep(uFog.x, uFog.y, distance(vWorld, uEye));
    o = vec4(mix(vColor.rgb, uFogCol, fog), min(1.0, a * 1.25) * vColor.a);
  }`;

  function makeProgram(gl, vsSrc, fsSrc) {
    const sh = (type, src) => {
      const s = gl.createShader(type);
      gl.shaderSource(s, src);
      gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error("shader: " + gl.getShaderInfoLog(s));
      return s;
    };
    const p = gl.createProgram();
    gl.attachShader(p, sh(gl.VERTEX_SHADER, vsSrc));
    gl.attachShader(p, sh(gl.FRAGMENT_SHADER, fsSrc));
    gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error("link: " + gl.getProgramInfoLog(p));
    const u = {};
    const n = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS);
    for (let i = 0; i < n; i++) {
      const info = gl.getActiveUniform(p, i);
      u[info.name.replace(/\[0\]$/, "")] = gl.getUniformLocation(p, info.name);
    }
    return { p, u };
  }

  function interleave(pos, nrm, col, count) {
    const out = new Float32Array(count * 10);
    for (let i = 0, o = 0; i < count; i++, o += 10) {
      out[o] = pos[i * 3]; out[o + 1] = pos[i * 3 + 1]; out[o + 2] = pos[i * 3 + 2];
      out[o + 3] = nrm[i * 3]; out[o + 4] = nrm[i * 3 + 1]; out[o + 5] = nrm[i * 3 + 2];
      out[o + 6] = col[i * 4]; out[o + 7] = col[i * 4 + 1]; out[o + 8] = col[i * 4 + 2]; out[o + 9] = col[i * 4 + 3];
    }
    return out;
  }

  class Renderer {
    constructor(glCanvas, ovCanvas, mmCanvas, battle, cam, atlas) {
      this.cv = glCanvas; this.ov = ovCanvas; this.mm = mmCanvas;
      this.b = battle; this.cam = cam; this.frames = atlas.frames;
      this.ovCtx = ovCanvas.getContext("2d");
      this.mmCtx = mmCanvas.getContext("2d");
      this.dpr = 1;
      this.time = 0;
      this.gl = glCanvas.getContext("webgl2", { antialias: true, alpha: false, powerPreference: "high-performance" });
      if (!this.gl) throw new Error("WebGL 2 is not available in this browser");
      const gl = this.gl;
      this.prog = {
        sky: makeProgram(gl, VERT_SKY, FRAG_SKY),
        terrain: makeProgram(gl, VERT_TERRAIN, FRAG_TERRAIN),
        flat: makeProgram(gl, VERT_FLAT, FRAG_FLAT),
        sprite: makeProgram(gl, VERT_SPRITE, FRAG_SPRITE),
      };
      gl.enable(gl.DEPTH_TEST);
      gl.depthFunc(gl.LEQUAL);
      gl.disable(gl.CULL_FACE);
      gl.enable(gl.BLEND);
      gl.blendFuncSeparate(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);

      // glyph texture
      this.tex = gl.createTexture();
      gl.bindTexture(gl.TEXTURE_2D, this.tex);
      gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
      gl.pixelStorei(gl.UNPACK_COLORSPACE_CONVERSION_WEBGL, gl.NONE);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, atlas.canvas);
      gl.generateMipmap(gl.TEXTURE_2D);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      const aniso = gl.getExtension("EXT_texture_filter_anisotropic");
      if (aniso) gl.texParameterf(gl.TEXTURE_2D, aniso.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(8, gl.getParameter(aniso.MAX_TEXTURE_MAX_ANISOTROPY_EXT)));

      // the field
      this.hm = W.buildHeightmap(battle);
      this.cam.heightAt = this.hm.at;
      this.roads = W.genRoads(battle);
      const terra = W.buildTerrainMesh(battle, this.hm);
      this.water = W.buildWaterMesh(battle, this.hm);
      this.roadMesh = W.buildRoadMesh(this.roads, this.hm, 13);
      this.zone = W.buildZoneMesh(W.deployZone(battle).x1, this.hm);
      this.scatter = W.buildScatter(battle, this.hm);

      // buffers
      this.vaoTerrain = gl.createVertexArray();
      this.bufTerrain = gl.createBuffer();
      gl.bindVertexArray(this.vaoTerrain);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.bufTerrain);
      gl.bufferData(gl.ARRAY_BUFFER, interleave(terra.pos, terra.nrm, terra.col, terra.count), gl.STATIC_DRAW);
      gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 40, 0);
      gl.enableVertexAttribArray(1); gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 40, 12);
      gl.enableVertexAttribArray(2); gl.vertexAttribPointer(2, 4, gl.FLOAT, false, 40, 24);
      this.nTerrain = terra.count;
      gl.bindVertexArray(null);

      // decals: roads + zone + water + the far ground (continues the apron's lowland), one buffer
      const flat = [this.roadMesh, this.zone, this.water].map((m) => m.data);
      const plane = new Float32Array(6 * 7);
      { const E = 60000, z = W.LOW, c = GROUND_FAR; let k = 0;
        const v = (x, y) => { plane[k++] = x; plane[k++] = y; plane[k++] = z; plane[k++] = c[0]; plane[k++] = c[1]; plane[k++] = c[2]; plane[k++] = 1; };
        v(-E, -E); v(E, -E); v(E, E); v(-E, -E); v(E, E); v(-E, E); }
      flat.push(plane);
      this.vaoFlat = gl.createVertexArray();
      this.bufFlat = gl.createBuffer();
      gl.bindVertexArray(this.vaoFlat);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.bufFlat);
      const all = new Float32Array(flat.reduce((a, d) => a + d.length, 0));
      let off = 0;
      this.ranges = flat.map((d, i) => { const r = { start: off / 7, count: d.length / 7, kind: i === 2 ? 1 : 0 }; all.set(d, off); off += d.length; return r; });
      gl.bufferData(gl.ARRAY_BUFFER, all, gl.STATIC_DRAW);
      gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 28, 0);
      gl.enableVertexAttribArray(1); gl.vertexAttribPointer(1, 4, gl.FLOAT, false, 28, 12);
      gl.bindVertexArray(null);

      // sprites: instanced quads
      this.vaoSprite = gl.createVertexArray();
      this.bufCorner = gl.createBuffer();
      this.bufInst = gl.createBuffer();
      this.cap = 8192;
      this.buf = new Float32Array(this.cap * STRIDE);
      this.setupSpriteVao();

      // static scenery, packed once
      this.staticInst = this.packScatter();

      // effects state
      this.corpses = [];
      this.shards = [];
      this.popups = [];
      this.cellBand = 0;
      this.stats = { instances: 0, calls: 0 };
      this.armyRgb = battle.armies.map((a) => [(a.color >> 16) & 255, (a.color >> 8) & 255, a.color & 255].map((v) => v / 255));
      this.mmBase = A.buildMinimapCanvas(battle, this.roads, { 0: [0.47, 0.43, 0.29], 1: [0.34, 0.50, 0.27], 2: [0.62, 0.51, 0.31], 3: [0.55, 0.55, 0.53], 4: [0.30, 0.50, 0.68] });
      this.minimapFrame = 0;
    }

    setupSpriteVao() {
      const gl = this.gl;
      gl.bindVertexArray(this.vaoSprite);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.bufCorner);
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1]), gl.STATIC_DRAW);
      gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.bufInst);
      gl.bufferData(gl.ARRAY_BUFFER, this.buf.byteLength, gl.DYNAMIC_DRAW);
      const S = STRIDE * 4;
      const attr = (loc, n, o) => { gl.enableVertexAttribArray(loc); gl.vertexAttribPointer(loc, n, gl.FLOAT, false, S, o); gl.vertexAttribDivisor(loc, 1); };
      attr(1, 3, 0); attr(2, 4, 12); attr(3, 4, 28); attr(4, 2, 44); attr(5, 2, 52); attr(6, 2, 60);
      gl.bindVertexArray(null);
    }

    grow(min) {
      while (this.cap < min) this.cap *= 2;
      this.buf = new Float32Array(this.cap * STRIDE);
      this.setupSpriteVao();
    }

    // one frame as an instance at `o` (floats) in `buf`.  h = wanted ink height in
    // world px; the cell quad is sized so the ink comes out at h and its bottom sits
    // on the anchor (mode 0).  w overrides the quad width (square cracks, labels).
    put(buf, o, name, x, y, z, h, r, g, b, a, mode, rot, w) {
      const f = this.frames[name];
      const H = h / A.inkScale(f);
      buf[o] = x; buf[o + 1] = y; buf[o + 2] = z;
      buf[o + 3] = f.u0; buf[o + 4] = f.v0; buf[o + 5] = f.du; buf[o + 6] = f.dv;
      buf[o + 7] = r; buf[o + 8] = g; buf[o + 9] = b; buf[o + 10] = a;
      buf[o + 11] = w !== undefined ? w : H * f.w / f.h; buf[o + 12] = H;
      buf[o + 13] = rot; buf[o + 14] = mode; buf[o + 15] = f.bias; buf[o + 16] = f.shift;
      return o + STRIDE;
    }

    packScatter() {
      const out = new Float32Array(this.scatter.length * STRIDE);
      let o = 0;
      for (const rec of this.scatter) o = this.put(out, o, rec.frame, rec.x, rec.y, rec.z, rec.h, rec.r, rec.g, rec.b, rec.a, 0, 0);
      return out.subarray(0, o);
    }

    // shortcut into the live instance buffer
    put1(o, name, x, y, z, h, r, g, b, a, mode, rot, w) {
      return this.put(this.buf, o, name, x, y, z, h, r, g, b, a, mode, rot, w);
    }

    memberBright(m) {
      const f = m.f;
      const base = f.cohesion / 100;
      const devPen = clamp(m.dev / (m.t.spacing * 4), 0, 1);
      return C.BRIGHT_MIN + (1 - C.BRIGHT_MIN) * base * (1 - 0.3 * devPen);
    }

    crackStage(m) {
      const f = m.f;
      if (f.morale >= 60 || f.state === "routing") return 0;
      let stage = 0;
      if (m.r < (60 - f.morale) / 60) stage = 1;
      if (f.morale < 35 && m.r < (35 - f.morale) / 35) stage = 2;
      return stage;
    }

    // LOD band from the on-screen scale at the formation (with hysteresis)
    updateLod() {
      const cam = this.cam;
      for (const f of this.b.formations) {
        const c = f.centroid();
        f._cx = c.x; f._cy = c.y;
        const ppu = cam.ppuAt(c.x, c.y, this.hm.at(c.x, c.y));
        const band = ppu >= C.LOD_INDIVIDUAL ? 0 : ppu >= C.LOD_COHORT ? 1 : 2;
        const cur = f._lodBand === undefined ? 2 : f._lodBand;
        if (band !== cur) {
          if (band > cur) {
            const thr = cur === 0 ? C.LOD_INDIVIDUAL : C.LOD_COHORT;
            if (ppu < thr - C.LOD_HYST) f._lodBand = band;
          } else {
            const thr = cur === 1 ? C.LOD_INDIVIDUAL : C.LOD_COHORT;
            if (ppu > thr + C.LOD_HYST) f._lodBand = band;
          }
        } else f._lodBand = band;
        if (f._lodBand === undefined) f._lodBand = band;
      }
      // the checker follows the camera target's scale, with the same hysteresis
      const ppuT = cam.ppuAt(cam.tx, cam.ty, cam.groundZ(cam.tx, cam.ty));
      const band = ppuT >= C.LOD_INDIVIDUAL ? 0 : ppuT >= C.LOD_COHORT ? 1 : 2;
      if (band !== this.cellBand) {
        if (band > this.cellBand) { const thr = this.cellBand === 0 ? C.LOD_INDIVIDUAL : C.LOD_COHORT; if (ppuT < thr - C.LOD_HYST) this.cellBand = band; }
        else { const thr = this.cellBand === 1 ? C.LOD_INDIVIDUAL : C.LOD_COHORT; if (ppuT > thr + C.LOD_HYST) this.cellBand = band; }
      }
    }

    band(f) { return f._lodBand === undefined ? 2 : f._lodBand; }

    // ---------------------------------------------------------------- frame
    render(input, dt, phase) {
      const gl = this.gl, cam = this.cam;
      this.time += dt;
      this.resize();
      this.updateLod();

      gl.viewport(0, 0, gl.drawingBufferWidth, gl.drawingBufferHeight);
      gl.clearColor(SKY_HORIZON[0], SKY_HORIZON[1], SKY_HORIZON[2], 1);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
      this.stats.calls = 0;

      // sky
      const sky = this.prog.sky;
      gl.useProgram(sky.p);
      gl.disable(gl.DEPTH_TEST);
      const far = cam.project(cam.eye[0] + cam.fwd[0] * 1e5, cam.eye[1] + cam.fwd[1] * 1e5, cam.eye[2]);
      const hor = far.ok ? 1 - far.y / cam.height : 2;
      gl.uniform3fv(sky.u.uTop, SKY_TOP);
      gl.uniform3fv(sky.u.uHorizon, SKY_HORIZON);
      gl.uniform2f(sky.u.uRange, 0.7, hor);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      this.stats.calls++;
      gl.enable(gl.DEPTH_TEST);

      // fog: everything past the camera's own reach dissolves into the horizon haze
      const dist = cam.dist;
      const fogT = [dist * 0.9, dist * 2.2 + 600, 0.85];
      const fogS = [dist * 1.1, dist * 2.0 + 500, 0.8];

      // terrain
      const tp = this.prog.terrain;
      gl.useProgram(tp.p);
      gl.uniformMatrix4fv(tp.u.uVP, false, cam.vp);
      gl.uniform1f(tp.u.uCell, C.TILE * CELL_TILES[this.cellBand]);
      gl.uniform3fv(tp.u.uEye, cam.eye);
      gl.uniform3fv(tp.u.uFog, fogT);
      gl.uniform3fv(tp.u.uFogCol, SKY_HORIZON);
      gl.uniform3fv(tp.u.uLight, LIGHT);
      gl.bindVertexArray(this.vaoTerrain);
      gl.drawArrays(gl.TRIANGLES, 0, this.nTerrain);
      this.stats.calls++;

      // decals
      const fp = this.prog.flat;
      gl.useProgram(fp.p);
      gl.uniformMatrix4fv(fp.u.uVP, false, cam.vp);
      gl.uniform1f(fp.u.uTime, this.time);
      gl.uniform3fv(fp.u.uEye, cam.eye);
      gl.uniform3fv(fp.u.uFogCol, SKY_HORIZON);
      gl.bindVertexArray(this.vaoFlat);
      gl.enable(gl.POLYGON_OFFSET_FILL);
      gl.polygonOffset(-1, -1);
      for (const r of this.ranges) {
        if (r.kind === 0 && r === this.ranges[1] && phase !== "deploy") continue;   // zone tint only while deploying
        gl.uniform1f(fp.u.uKind, r.kind);
        gl.uniform3fv(fp.u.uFog, fogT);
        gl.drawArrays(gl.TRIANGLES, r.start, r.count);
        this.stats.calls++;
      }
      gl.disable(gl.POLYGON_OFFSET_FILL);

      // sprites
      const n = this.buildInstances(phase);
      const sp = this.prog.sprite;
      gl.useProgram(sp.p);
      gl.uniformMatrix4fv(sp.u.uVP, false, cam.vp);
      gl.uniform3fv(sp.u.uEye, cam.eye);
      { const rt = cam.right, fw = cam.fwd; gl.uniform3fv(sp.u.uRight, rt); gl.uniform3fv(sp.u.uUp, [rt[1] * fw[2] - rt[2] * fw[1], rt[2] * fw[0] - rt[0] * fw[2], rt[0] * fw[1] - rt[1] * fw[0]]); }
      gl.uniform3fv(sp.u.uFog, fogS);
      gl.uniform3fv(sp.u.uFogCol, SKY_HORIZON);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, this.tex);
      gl.uniform1i(sp.u.uTex, 0);
      gl.bindVertexArray(this.vaoSprite);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.bufInst);
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.buf.subarray(0, n));
      gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, n / STRIDE);
      this.stats.instances = n / STRIDE;
      this.stats.calls++;

      this.drawOverlay(input, phase);
    }

    resize() {
      const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
      const cw = Math.max(1, this.cv.clientWidth), ch = Math.max(1, this.cv.clientHeight);
      const w = Math.round(cw * dpr), h = Math.round(ch * dpr);
      if (this.cv.width !== w || this.cv.height !== h || this.dpr !== dpr || this.cam.width !== cw || this.cam.height !== ch) {
        this.dpr = dpr;
        this.cv.width = w; this.cv.height = h;
        this.ov.width = w; this.ov.height = h;
        this.cam.setViewport(cw, ch);
        this.cam.update();
      }
      // the minimap keeps the field's aspect ratio; its CSS width comes from the stylesheet
      const mmw = Math.round(Math.max(1, this.mm.clientWidth) * dpr);
      const mmh = Math.max(1, Math.round(mmw * this.b.rows / this.b.cols));
      if (this.mm.width !== mmw || this.mm.height !== mmh) { this.mm.width = mmw; this.mm.height = mmh; }
    }

    // ---------------------------------------------------------------- sprites
    buildInstances(phase) {
      const b = this.b, cam = this.cam, hm = this.hm;
      let need = (this.staticInst.length + STRIDE * (b.members.length * 2 + 400)) / STRIDE;
      if (need > this.cap) this.grow(need);
      const buf = this.buf;
      buf.set(this.staticInst, 0);
      let o = this.staticInst.length;
      const at = hm.at;
      // corpses: flat dark marks on the ground
      for (const c of this.corpses) {
        o = this.put1(o, "corpse", c.x, c.y, at(c.x, c.y) + 1.2, 10, 0.30, 0.27, 0.23, c.a, 1, c.rot, 12);
      }
      // units
      for (const f of b.formations) {
        const band = this.band(f);
        if (band === 0) o = this.drawIndividuals(f, o);
        else if (band === 1) o = this.drawCohorts(f, o);
        else o = this.drawBanner(f, o);
      }
      // projectiles: screen-turned arrows flying low
      for (const p of b.projectiles) {
        const z = at(p.x, p.y) + 8;
        const a = cam.project(p.x, p.y, z);
        const bx = p.x - p.vx * 0.15, by = p.y - p.vy * 0.15;
        const q = cam.project(bx, by, at(bx, by) + 8);
        const rot = a.ok && q.ok ? Math.atan2(-(a.x - q.x), -(a.y - q.y)) : 0;
        const rgb = p.src && p.src.f ? this.armyRgb[p.src.f.army.id] : [1, 1, 1];
        o = this.put1(o, "arrow", p.x, p.y, z, 18, rgb[0], rgb[1], rgb[2], 1, 2, rot);
      }
      // shards and damage popups
      for (const s of this.shards) {
        const u = s.age / 0.55, arc = 40 * 4 * u * (1 - u);
        o = this.put1(o, "shard" + s.k, s.x, s.y, at(s.x, s.y) + 6 + arc, 9 + s.k * 3, s.r, s.g, s.bl, 1 - u, 2, s.rot);
      }
      for (const p of this.popups) {
        const u = p.age / 0.6;
        o = this.label(o, "-1", p.x, p.y, at(p.x, p.y) + 14 + u * 14, 12, [1.0, 0.85, 0.82], 1 - u);
      }
      // deployment: nothing else
      return o;
    }

    drawIndividuals(f, o) {
      const buf = this.buf, at = this.hm.at, frames = this.frames;
      const rgb = this.armyRgb[f.army.id];
      const crackFrames = ["", "crackA", "crackB"];
      for (const m of f.members) {
        const fr = frames["u" + m.t.glyph];
        const inkH = INK_H * m.t.spacing;
        const H = inkH / A.inkScale(fr);
        const W = H * fr.w / fr.h;
        const z = at(m.x, m.y);
        const bright = m.flashT > 0 ? 1 : this.memberBright(m);
        const q = Math.round(bright * 15) / 15;
        const stage = this.crackStage(m);
        o = this.put1(o, "u" + m.t.glyph, m.x, m.y, z, inkH, rgb[0] * q, rgb[1] * q, rgb[2] * q, 1, 0, 0);
        if (stage > 0) {
          const cw = inkH * 1.1;
          o = this.put1(o, stage === 1 ? "crackA" : "crackB", m.x, m.y, z + inkH * 0.5, cw, 0.06, 0.05, 0.04, 0.85, 2, m.r * 6.283, cw);
        }
      }
      return o;
    }

    drawCohorts(f, o) {
      const rgb = this.armyRgb[f.army.id], at = this.hm.at, frames = this.frames;
      const n = f.members.length;
      const cCount = Math.max(1, Math.ceil(n / C.COHORT_SIZE));
      const chunk = Math.ceil(n / cCount);
      const inkH = COHORT_H * f.spacing;
      for (let ci = 0; ci < cCount; ci++) {
        const lo = ci * chunk, hi = Math.min(n, lo + chunk);
        if (lo >= n) break;
        let sx = 0, sy = 0, bright = 0, cnt = 0;
        const counts = {};
        for (let i = lo; i < hi; i++) {
          const m = f.members[i];
          sx += m.x; sy += m.y; bright += this.memberBright(m); cnt++;
          counts[m.type] = (counts[m.type] || 0) + 1;
        }
        let dom = f.members[lo].type, bc = 0;
        for (const k in counts) if (counts[k] > bc) { bc = counts[k]; dom = k; }
        const x = sx / cnt, y = sy / cnt, z = at(x, y);
        const br = Math.round((bright / cnt) * 15) / 15;
        o = this.put1(o, "u" + U.TYPES[dom].glyph, x, y, z, inkH, rgb[0] * br, rgb[1] * br, rgb[2] * br, 1, 0, 0);
        if (f.morale < 45 && ((ci * 7 + f.id) % 10) / 10 < (45 - f.morale) / 45) {
          o = this.put1(o, "crackB", x, y, z + inkH * 0.5, inkH * 1.1, 0.06, 0.05, 0.04, 0.7, 2, ((ci * 3 + f.id) % 8) * 0.785, inkH * 1.1);
        }
      }
      // count label above the block
      const c = { x: f._cx, y: f._cy };
      o = this.label(o, "×" + n, c.x, c.y, at(c.x, c.y) + f.boundRadius * 0.6 + 20, 13, STATE_COLOR[f.state] || STATE_COLOR.steady, 1);
      return o;
    }

    drawBanner(f, o) {
      const rgb = this.armyRgb[f.army.id], at = this.hm.at;
      const c = { x: f._cx, y: f._cy };
      const inkH = clamp(0.5 * f.boundRadius, 24, 220);
      const z = at(c.x, c.y);
      const br = Math.round((f.cohesion / 100) * 15) / 15;
      o = this.put1(o, "u" + U.TYPES[f.type].glyph, c.x, c.y, z, inkH, rgb[0] * br, rgb[1] * br, rgb[2] * br, 1, 0, 0);
      if (f.morale < 45) {
        o = this.put1(o, "crackB", c.x, c.y, z + inkH * 0.5, inkH * 1.1, 0.06, 0.05, 0.04, clamp((45 - f.morale) / 30, 0.25, 0.9), 2, (f.id * 1.7) % 6.283, inkH * 1.1);
      }
      o = this.label(o, "×" + f.members.length, c.x, c.y, z + inkH + 6, Math.max(10, inkH * 0.28), STATE_COLOR[f.state] || STATE_COLOR.steady, 1);
      return o;
    }

    // a short piece of text (digits, ×, -) as upright centred sprites side by side
    label(o, text, x, y, z, h, col, alpha) {
      const cw = h * 0.62;
      const n = text.length, rx = this.cam.right;
      for (let i = 0; i < n; i++) {
        const ch = text[i];
        const name = ch === "×" ? "x" : ch === "-" ? "minus" : "d" + ch;
        if (!this.frames[name]) continue;
        const dx = (i - (n - 1) / 2) * cw;
        o = this.put1(o, name, x + rx[0] * dx, y + rx[1] * dx, z, h, col[0], col[1], col[2], alpha, 2, 0, cw);
      }
      return o;
    }

    // ---------------------------------------------------------------- effects
    spawnCorpse(m) {
      if (C.MAX_CORPSES && this.corpses.length >= C.MAX_CORPSES) this.corpses.shift();
      this.corpses.push({ x: m.x, y: m.y, rot: m.r * 6.283, t: this.b.time, a: 0.9 });
    }

    shatter(f) {
      const rgb = this.armyRgb[f.army.id];
      let spawned = 0;
      for (const m of f.members) {
        if (spawned++ >= 24) break;
        for (let k = 0; k < 3; k++) {
          if (this.shards.length >= C.MAX_SHARDS) break;
          const a = Math.random() * 6.283;
          this.shards.push({
            x: m.x, y: m.y, k, r: rgb[0], g: rgb[1], bl: rgb[2], rot: Math.random() * 6.283,
            vx: Math.cos(a) * (30 + Math.random() * 60), vy: Math.sin(a) * (30 + Math.random() * 60), age: 0,
          });
        }
      }
    }

    popup(m) {
      if (this.popups.length >= C.MAX_POPUPS) return;
      this.popups.push({ x: m.x, y: m.y, age: 0 });
    }

    tick(dt) {
      for (let i = this.corpses.length - 1; i >= 0; i--) {
        const c = this.corpses[i];
        const age = this.b.time - c.t;
        if (age > 10) this.corpses.splice(i, 1);
        else c.a = age > 7 ? 0.9 * (1 - (age - 7) / 3) : 0.9;
      }
      for (let i = this.shards.length - 1; i >= 0; i--) {
        const s = this.shards[i];
        s.age += dt;
        if (s.age > 0.55) this.shards.splice(i, 1);
        else { s.x += s.vx * dt; s.y += s.vy * dt; s.rot += 0.2 * dt * 30; }
      }
      for (let i = this.popups.length - 1; i >= 0; i--) {
        const p = this.popups[i];
        p.age += dt;
        if (p.age > 0.6) this.popups.splice(i, 1);
      }
    }

    // ---------------------------------------------------------------- overlay
    drawOverlay(input, phase) {
      const ctx = this.ovCtx, cam = this.cam, w = cam.width, h = cam.height;
      ctx.setTransform(this.dpr, 0, 0, this.dpr, 0, 0);
      ctx.clearRect(0, 0, w, h);
      if (!input) return;
      ctx.lineCap = "round"; ctx.lineJoin = "round";
      const P = (x, y, lift) => cam.project(x, y, this.hm.at(x, y) + (lift || 1.5));
      const poly = (pts, style, width, alpha, close) => {
        ctx.strokeStyle = style; ctx.lineWidth = width; ctx.globalAlpha = alpha;
        ctx.beginPath();
        let first = true;
        for (const [x, y] of pts) {
          const p = P(x, y);
          if (!p.ok) { first = true; continue; }
          if (first) { ctx.moveTo(p.x, p.y); first = false; } else ctx.lineTo(p.x, p.y);
        }
        if (close) ctx.closePath();
        ctx.stroke();
      };
      const ring = (x, y, r, style, alpha, width) => {
        const pts = [];
        for (let i = 0; i <= 36; i++) { const a = i / 36 * Math.PI * 2; pts.push([x + Math.cos(a) * r, y + Math.sin(a) * r]); }
        poly(pts, style, width, alpha, false);
      };
      ctx.globalAlpha = 1;

      // deployment zone edge
      if (phase === "deploy") {
        const zn = W.deployZone(this.b);
        poly([[zn.x1, 0], [zn.x1, this.b.H]], "rgba(255,120,96,0.95)", 2, 1);
      }
      const sel = input.sel;
      if (sel && sel.formations && sel.formations.size) {
        if (sel.altMembers && sel.altMembers.size) {
          const parents = new Set();
          for (const m of sel.altMembers) parents.add(m.f);
          for (const f of parents) { const c = f.centroid(); ring(c.x, c.y, f.boundRadius + 6, "#ffffff", 0.18, 1); }
          let drawn = 0;
          for (const m of sel.altMembers) {
            if (++drawn > 400) break;
            ring(m.x, m.y, m.t.spacing * 0.7, "#7dd87d", 0.95, 1);
          }
        }
        for (const f of sel.formations) {
          if (f.removed) continue;
          const col = f.army === this.b.armies[0] ? "#ff7b6e" : "#7b9dff";
          const c = f.centroid();
          ring(c.x, c.y, f.boundRadius + 6, col, 0.9, 1.5);
          // facing tick
          poly([[c.x + Math.cos(f.facing) * (f.boundRadius + 2), c.y + Math.sin(f.facing) * (f.boundRadius + 2)],
                [c.x + Math.cos(f.facing) * (f.boundRadius + 14), c.y + Math.sin(f.facing) * (f.boundRadius + 14)]], "#ffffff", 2, 0.9);
          if (f.dest) {
            poly([[c.x, c.y], [f.dest.x, f.dest.y]], "#d8d2c0", 1, 0.5);
            const s = 6;
            poly([[f.dest.x - s, f.dest.y - s], [f.dest.x + s, f.dest.y + s]], "#d8d2c0", 1.5, 0.9);
            poly([[f.dest.x - s, f.dest.y + s], [f.dest.x + s, f.dest.y - s]], "#d8d2c0", 1.5, 0.9);
          } else if (f.attackTarget && !f.attackTarget.removed) {
            const e = f.attackTarget.centroid();
            poly([[c.x, c.y], [e.x, e.y]], "#ff5b4d", 1, 0.45);
          }
        }
      }
      // drag previews (the input controller supplies them)
      const d = input.drag;
      if (d && d.active) {
        if (d.mode === "box" || d.mode === "alt") {
          ctx.strokeStyle = d.mode === "alt" ? "#7dd87d" : "#ffffff"; ctx.globalAlpha = 0.7; ctx.lineWidth = 1;
          ctx.strokeRect(Math.min(d.sx0, d.x1), Math.min(d.sy0, d.y1), Math.abs(d.x1 - d.sx0), Math.abs(d.y1 - d.sy0));
        } else if (d.mode === "place" && d.g0 && d.g1) {
          // the drag line is the front; dots mark one file per man's spacing
          poly([[d.g0.x, d.g0.y], [d.g1.x, d.g1.y]], "#ffd24d", 2, 0.9);
          const first = input.sel && input.sel.formations && input.sel.formations.values().next().value;
          const sp = first ? U.TYPES[first.type].spacing : 14;
          const files = clamp(Math.round(Math.hypot(d.g1.x - d.g0.x, d.g1.y - d.g0.y) / sp), 1, 60);
          for (let i = 0; i <= files; i++) {
            const t = i / Math.max(1, files);
            const px = d.g0.x + (d.g1.x - d.g0.x) * t, py = d.g0.y + (d.g1.y - d.g0.y) * t;
            ring(px, py, 2.5, "#ffd24d", 0.6, 1);
          }
        } else if (d.mode === "deploy" && d.rect) {
          const r = d.rect;
          poly(r.corners, r.ok ? "#7dd87d" : "#ff5b4d", 2, 0.95, true);
        }
      }
      ctx.globalAlpha = 1;
    }

    // ---------------------------------------------------------------- minimap
    minimap(input, phase) {
      const ctx = this.mmCtx, cv = this.mm, cam = this.cam, b = this.b;
      const w = cv.width, h = cv.height;
      if (!w) return;
      ctx.clearRect(0, 0, w, h);
      const base = this.mmBase;
      ctx.imageSmoothingEnabled = false;
      ctx.drawImage(base, 0, 0, w, h);
      const sx = w / b.W, sy = h / b.H;
      if (phase === "deploy") {
        const zn = W.deployZone(b);
        ctx.fillStyle = "rgba(226,59,59,0.18)";
        ctx.fillRect(zn.x0 * sx, zn.y0 * sy, (zn.x1 - zn.x0) * sx, (zn.y1 - zn.y0) * sy);
      }
      for (const f of b.formations) {
        const c = f.centroid();
        const s = clamp(2 + Math.sqrt(f.members.length) * 0.25, 2, 7);
        ctx.fillStyle = f.army === b.armies[0] ? "#ff6a5c" : "#7b9dff";
        ctx.fillRect(c.x * sx - s / 2, c.y * sy - s / 2, s, s);
      }
      if (input && input.sel && input.sel.formations) {
        ctx.strokeStyle = "#ffffff"; ctx.lineWidth = 1;
        for (const f of input.sel.formations) {
          if (f.removed) continue;
          const c = f.centroid();
          ctx.strokeRect(c.x * sx - 4, c.y * sy - 4, 8, 8);
        }
      }
      // camera footprint: the screen corners + edge midpoints picked onto the ground
      if ((this.minimapFrame++ & 3) === 0) {
        const pts = [];
        const vw = cam.width, vh = cam.height;
        const cs = [[0, 0], [vw / 2, 0], [vw, 0], [vw, vh / 2], [vw, vh], [vw / 2, vh], [0, vh], [0, vh / 2]];
        for (const [x, y] of cs) {
          const g = cam.pickGround(x, y);
          if (g) pts.push([clamp(g.x, 0, b.W), clamp(g.y, 0, b.H)]);
        }
        this._foot = pts;
      }
      if (this._foot && this._foot.length >= 3) {
        ctx.strokeStyle = "rgba(255,255,255,0.85)"; ctx.lineWidth = 1;
        ctx.beginPath();
        this._foot.forEach(([x, y], i) => { if (i === 0) ctx.moveTo(x * sx, y * sy); else ctx.lineTo(x * sx, y * sy); });
        ctx.closePath(); ctx.stroke();
      }
    }
  }

  U.Renderer = Renderer;
})();

#!/usr/bin/env node
// gen_trig_battery.mjs — the v8_trig random battery: ~50k cases across the
// engine's trig input ranges with the true V8 result attached.  Seeded (LCG),
// so the fixture is reproducible — regenerate, never hand-edit.  Same record
// format as the engine-call fixtures: [kind, a1, a2, result] with kind
// 0 = atan2(a1, a2), 1 = sin(a1), 2 = cos(a1).
import fs from "node:fs";

const dest = new URL("../../crates/sim-core/tests/reference/trig/battery.json", import.meta.url)
  .pathname;
const out = [];
let s = 0xbad5eed >>> 0;
const rnd = () => ((s = (s * 1664525 + 1013904223) >>> 0) / 4294967296);
const rec = (kind, a1, a2, r) => out.push([kind, a1, a2, r]);
const oa = Math.atan2, os = Math.sin, oc = Math.cos;
const sg = () => (rnd() < 0.5 ? -1 : 1);

// ---- atan2 (20k) -----------------------------------------------------------
// uniform engine-range coords
for (let i = 0; i < 8000; i++) {
  const y = (rnd() * 2 - 1) * 2e3, x = (rnd() * 2 - 1) * 2e3;
  rec(0, y, x, oa(y, x));
}
// log-uniform magnitudes (1e-6 .. 2e3), all sign combos
for (let i = 0; i < 8000; i++) {
  const my = Math.pow(10, -6 + rnd() * 9.3), mx = Math.pow(10, -6 + rnd() * 9.3);
  const y = my * sg(), x = mx * sg();
  rec(0, y, x, oa(y, x));
}
// structured cases: zeros, x=1, extreme ratios, y == ±x
for (let i = 0; i < 4000; i++) {
  const a = Math.pow(10, -6 + rnd() * 9.3);
  const b = Math.pow(10, -6 + rnd() * 9.3);
  const t = i % 8;
  let y, x;
  if (t === 0) { y = 0; x = b * sg(); }
  else if (t === 1) { y = a * sg(); x = 0; }
  else if (t === 2) { y = a * sg(); x = 1; }
  else if (t === 3) { y = a * sg() * 1e12; x = b; }
  else if (t === 4) { y = a * sg(); x = b * sg() * 1e12; }
  else if (t === 5) { y = a * sg(); x = a; }
  else if (t === 6) { y = a * sg(); x = -a; }
  else { y = a * sg(); x = b * sg(); }
  rec(0, y, x, oa(y, x));
}

// ---- sin/cos (15k each) ----------------------------------------------------
const WHEEL = 0.008717948717948718; // the 0.5° turn step
const gen = (kind, fn) => {
  // uniform around the wheel
  for (let i = 0; i < 8000; i++) {
    const u = (rnd() * 2 - 1) * 4 * Math.PI;
    rec(kind, u, 0, fn(u));
  }
  // the exact wheel-step grid the march produces
  for (let i = 0; i < 601; i++) {
    const u = (i - 300) * WHEEL;
    rec(kind, u, 0, fn(u));
  }
  // reduction-path values (|x| > pi/4) up to 1e5, plus a few huge
  for (let i = 0; i < 6000; i++) {
    const u = (rnd() * 2 - 1) * 1e5;
    rec(kind, u, 0, fn(u));
  }
  for (const u of [1e6, -3e6, 7.5e5, 1.9e6 * (Math.PI / 2), -4.7e6]) {
    rec(kind, u, 0, fn(u));
  }
};
gen(1, os);
gen(2, oc);

fs.writeFileSync(dest, JSON.stringify(out));
console.log("wrote", out.length, "battery cases to", dest);
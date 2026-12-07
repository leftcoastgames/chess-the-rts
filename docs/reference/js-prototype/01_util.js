// 01_util.js — math, RNG, procedural names
(function () {
  const U = (globalThis.URTS = globalThis.URTS || {});

  const clamp = (v, a, b) => (v < a ? a : v > b ? b : v);
  const lerp = (a, b, t) => a + (b - a) * t;
  const dist2 = (ax, ay, bx, by) => { const dx = ax - bx, dy = ay - by; return dx * dx + dy * dy; };
  const dist = (ax, ay, bx, by) => Math.sqrt(dist2(ax, ay, bx, by));
  // shortest-path angular lerp (radians)
  const lerpAngle = (a, b, t) => {
    let d = (b - a) % (Math.PI * 2);
    if (d > Math.PI) d -= Math.PI * 2;
    if (d < -Math.PI) d += Math.PI * 2;
    return a + d * t;
  };

  // mulberry32 — seeded PRNG, deterministic battles
  function mulberry32(seed) {
    let s = seed >>> 0;
    const next = function () {
      s = (s + 0x6D2B79F5) | 0;
      let t = Math.imul(s ^ (s >>> 15), 1 | s);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
    return next;
  }

  // Dwarf-Flavored formation names
  const ADJ = ["Gilded", "Sorrowful", "Bronze", "Ashen", "Grim", "Verdant", "Hollow",
    "Ivory", "Salted", "Broken", "Iron", "Silent", "Bleak", "Amber", "Feral", "Molten"];
  const NOUN = ["Cheeses", "Wells", "Wolves", "Oaths", "Banners", "Antlers", "Lanterns",
    "Bells", "Moors", "Comets", "Anvils", "Goblets", "Thorns", "Pilgrims", "Hinges", "Vultures"];
  const OF = ["Wells", "Sorrow", "Ash", "Salt", "Bone", "Hunger", "Moors", "Old Rust", "Vale", "Molten Gold"];
  function makeName(rng) {
    const r = rng();
    if (r < 0.55) return "The " + ADJ[(rng() * ADJ.length) | 0] + " " + NOUN[(rng() * NOUN.length) | 0];
    if (r < 0.85) return "The " + NOUN[(rng() * NOUN.length) | 0] + " of " + OF[(rng() * OF.length) | 0];
    return "The " + ADJ[(rng() * ADJ.length) | 0] + " " + OF[(rng() * OF.length) | 0];
  }

  U.util = { clamp, lerp, dist, dist2, lerpAngle, mulberry32, makeName };
})();

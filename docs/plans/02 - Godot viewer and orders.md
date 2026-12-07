# Plan 02 — Godot viewer, selection and orders

**Goal:** the slice becomes playable — select a cohort, drag an order, watch
the march.

**Scope:**

- camera: pan/zoom (ZOOM_MIN/MAX) — the prototype's 04_world Camera port
- picking + selection (06_input port): click a member → its cohort; drag → an
  order through SimHost
- drawing: formation glyphs across the LOD_INDIVIDUAL/LOD_COHORT thresholds
  with LOD_HYST, cohesion brightening (BRIGHT_MIN)
- HUD: formation cards, army strength, phase banner (07_hud port)
- a watch scene: run a course posed, step on demand (the `?course=`
  equivalent)

**Gate:** same-seed determinism holds through the view (the view drives
`step()` only); input round-trips through SimHost orders; no sim state mutated
outside SimHost.

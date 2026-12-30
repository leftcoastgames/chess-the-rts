//! sim-gdext
//! Produces: the GDExtension bridge — the SimHost node, Godot's one door into
//! the simulation (reset / step / reads / the order entries: move, halt, the route preview, and the 02e place / merge / split).  The bridge depends on sim-core; sim-core never depends on the bridge (boundary law). Consumes: godot (gdext 0.5, API 4.5), sim-core.

use godot::prelude::*;
use sim_core::battle::Battle;
use sim_core::courses;
use sim_core::styles::Style;
use sim_core::trials;
use sim_core::view_terrain;
use sim_data::tables;

struct ChessSimExtension;

#[gdextension]
unsafe impl ExtensionLibrary for ChessSimExtension {}

/// Godot's handle on the simulation.  The view reads snapshots and pushes
/// orders; it never touches the engine's internals directly.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct SimHost {
    battle: Option<Battle>,
    /// the style the next load starts under (the dial before there is a battle; order-time laws need it set before the orders)
    pending_style: Option<Style>,
    base: Base<Node>,
}

#[godot_api]
impl INode for SimHost {
    fn init(base: Base<Node>) -> Self {
        Self {
            battle: None,
            pending_style: None,
            base,
        }
    }
}

#[godot_api]
impl SimHost {
    /// Load the demo showcase (PARADE: named light + heavy pawn cohorts, the
    /// light one overtaking).  The seed argument is vestigial — course fields
    /// are painted, not generated.
    #[func]
    pub fn reset(&mut self, seed: u32) {
        let _ = seed;
        self.load_course("PARADE".to_string(), 1);
    }

    /// Load a scripted course posed and ordered — the `?course=` equivalent.
    #[func]
    pub fn load_course(&mut self, course: String, level: i32) {
        let (mut b, watches) = courses::build_course(&course, level.max(1) as usize);
        if let Some(s) = self.pending_style {
            b.set_style(s);
        }
        for wch in &watches {
            if let Some((ox, oy)) = wch.order {
                b.order_move(wch.formation, ox, oy);
            }
            if let Some((px, py, pf, pfl)) = wch.place {
                b.order_place(wch.formation, px, py, pf, pfl);
            }
        }
        self.battle = Some(b);
    }

    /// Load a stress trial from the D27 ladder (trials.rs) posed and
    /// ordered — the movement-workshop equivalent.  The setup's own settle
    /// pass (the balls settle first) is included.
    #[func]
    pub fn load_trial(&mut self, trial: String, level: i32) {
        let id = trial.to_string();
        let (b, _watches) = trials::setup_trial_with(
            &id,
            level.max(1) as usize,
            self.pending_style.unwrap_or(Style::Smooth), // D33: SMOOTH is the product's default march — the dial can still pick any
        );
        self.battle = Some(b);
    }

    /// Load a battle scenario (D45): the wide field with both sides' AI armed —
    /// the simple march or the random battle.  Same seed, same battle.
    #[func]
    pub fn load_battle(&mut self, id: String) {
        let mut b = if id == "COMBAT-DEMO" {
            sim_core::ai::build_demo()
        } else {
            let variant = sim_core::ai::variant_from_id(&id);
            sim_core::ai::build_battle(variant)
        };
        if let Some(s) = self.pending_style {
            b.set_style(s);
        }
        self.battle = Some(b);
    }

    /// The battle scenarios' ids, registry order (D45).
    #[func]
    pub fn battle_ids(&self) -> PackedStringArray {
        let mut out = PackedStringArray::new();
        for id in sim_core::ai::BATTLE_IDS {
            out.push(*id);
        }
        out
    }

    /// Is `army` still AI-driven?  False once the interruption law has dropped
    /// it (a player order on the side) or the battle isn't a scenario.
    #[func]
    pub fn ai_active(&self, army: i32) -> bool {
        self.battle
            .as_ref()
            .map(|b| (0..2).contains(&army) && b.core().ai[army as usize].is_some())
            .unwrap_or(false)
    }

    /// The trial ladder's ids, in ladder order (family order is stable).
    #[func]
    pub fn trial_ids(&self) -> PackedStringArray {
        let mut a = PackedStringArray::new();
        for id in trials::TRIALS {
            a.push(&GString::from(*id));
        }
        a
    }

    /// One line's family (for the report's grouping).
    #[func]
    pub fn trial_family(&self, trial: String) -> String {
        trials::family(&trial).to_string()
    }

    /// The movement-style keys, ordinal-stable (the dial and the bench key
    /// on the same order).
    #[func]
    pub fn style_keys(&self) -> PackedStringArray {
        let mut a = PackedStringArray::new();
        for s in Style::ALL {
            a.push(&GString::from(s.key()));
        }
        a
    }

    /// Set the movement style by its key ("BASE" … "SMOOTH").  Applies to the
    /// live battle AND is remembered for the next load — order-time laws
    /// (SMOOTH's world-relative assignment) need the style before the orders.
    #[func]
    pub fn set_style(&mut self, key: String) {
        if let Some(s) = Style::from_key(&key) {
            self.pending_style = Some(s);
            if let Some(b) = self.battle.as_mut() {
                b.set_style(s);
            }
        }
    }

    /// The current movement style's key (the dial's pending style while no battle is loaded).
    #[func]
    pub fn style_key(&self) -> String {
        if let Some(b) = self.battle.as_ref() {
            return b.style().key().to_string();
        }
        self.pending_style
            .map_or(String::new(), |s| s.key().to_string())
    }

    /// Advance the simulation one fixed tick (1/30 s).  The view calls this on
    /// its own fixed-step accumulator — never once per frame.
    #[func]
    pub fn step(&mut self) {
        if let Some(b) = self.battle.as_mut() {
            b.update(1.0 / 30.0);
        }
    }

    /// Ticks simulated so far.
    #[func]
    pub fn tick(&self) -> i64 {
        self.battle.as_ref().map_or(0, |b| b.core().tick as i64)
    }

    /// Live member count.
    #[func]
    pub fn member_count(&self) -> i32 {
        self.battle
            .as_ref()
            .map_or(0, |b| b.core().members.len() as i32)
    }

    /// Formation count.
    #[func]
    pub fn formation_count(&self) -> i32 {
        self.battle
            .as_ref()
            .map_or(0, |b| b.core().formations.len() as i32)
    }

    /// Every live member's position as Vector2s (f64 → f32 at the boundary).
    #[func]
    pub fn member_positions(&self) -> PackedVector2Array {
        let mut arr = PackedVector2Array::new();
        if let Some(b) = self.battle.as_ref() {
            for (i, _) in b.core().members.iter().enumerate() {
                let m = b.mem(i);
                if m.dead {
                    continue;
                }
                arr.push(Vector2::new(m.x as f32, m.y as f32));
            }
        }
        arr
    }

    /// The per-member velocity, parallel to member_positions.
    #[func]
    pub fn member_velocities(&self) -> PackedVector2Array {
        let mut arr = PackedVector2Array::new();
        if let Some(b) = self.battle.as_ref() {
            for (i, _) in b.core().members.iter().enumerate() {
                let m = b.mem(i);
                if m.dead {
                    continue;
                }
                arr.push(Vector2::new(m.vx as f32, m.vy as f32));
            }
        }
        arr
    }

    /// The per-member cohort index, parallel to member_positions.
    #[func]
    pub fn member_formations(&self) -> PackedInt32Array {
        let mut arr = PackedInt32Array::new();
        if let Some(b) = self.battle.as_ref() {
            for (i, _) in b.core().members.iter().enumerate() {
                let m = b.mem(i);
                if m.dead {
                    continue;
                }
                arr.push(m.formation as i32);
            }
        }
        arr
    }

    /// The per-member army index (0 red / 1 blue), parallel to
    /// member_positions — the view colors men by their army, never by index.
    #[func]
    pub fn member_armies(&self) -> PackedInt32Array {
        let mut arr = PackedInt32Array::new();
        if let Some(b) = self.battle.as_ref() {
            let army_of: Vec<i32> = (0..b.core().formations.len())
                .map(|fi| b.form(fi).army as i32)
                .collect();
            for (i, _) in b.core().members.iter().enumerate() {
                let m = b.mem(i);
                if m.dead {
                    continue;
                }
                arr.push(army_of[m.formation]);
            }
        }
        arr
    }

    /// The battle index of every live member, parallel to member_positions —
    /// packed arrays speak live order, split orders and alt-selections speak
    /// battle indices (02e).
    #[func]
    pub fn member_indices(&self) -> PackedInt32Array {
        let mut arr = PackedInt32Array::new();
        if let Some(b) = self.battle.as_ref() {
            for (i, _) in b.core().members.iter().enumerate() {
                if !b.mem(i).dead {
                    arr.push(i as i32);
                }
            }
        }
        arr
    }

    /// Positions for a set of battle indices — the alt-selection's ring read.
    #[func]
    pub fn member_positions_of(&self, indices: PackedInt32Array) -> PackedVector2Array {
        let mut arr = PackedVector2Array::new();
        if let Some(b) = self.battle.as_ref() {
            for &i in indices.as_slice() {
                let idx = i.max(0) as usize;
                if idx < b.core().members.len() {
                    let m = b.mem(idx);
                    arr.push(Vector2::new(m.x as f32, m.y as f32));
                }
            }
        }
        arr
    }

    /// The painted terrain dimensions — pair with field_tiles().
    #[func]
    pub fn field_cols(&self) -> i32 {
        self.battle
            .as_ref()
            .map_or(0, |b| b.core().field.cols as i32)
    }

    #[func]
    /// The painted terrain's row count.
    pub fn field_rows(&self) -> i32 {
        self.battle
            .as_ref()
            .map_or(0, |b| b.core().field.rows as i32)
    }

    /// The terrain tiles, row-major, cols × rows — 04_world.js TILE_COLOR
    /// gives the palette; the view paints the field under the men.
    #[func]
    pub fn field_tiles(&self) -> PackedByteArray {
        let mut tiles = PackedByteArray::new();
        if let Some(b) = self.battle.as_ref() {
            for &t in &b.core().field.tiles {
                tiles.push(t);
            }
        }
        tiles
    }

    /// The 04_world heightfield: one height per tile CORNER, grid is
    /// (field_grid.x) × (field_grid.y) — the view bilinear-interpolates it
    /// for member placement and builds the terrain mesh from the corners.
    #[func]
    pub fn field_heights(&self) -> PackedFloat32Array {
        let mut out = PackedFloat32Array::new();
        if let Some(b) = self.battle.as_ref() {
            let (h, _nx, _ny) = view_terrain::height_grid(
                &b.core().field.tiles,
                b.core().field.cols,
                b.core().field.rows,
                b.core().seed,
            );
            for v in h {
                out.push(v);
            }
        }
        out
    }

    /// The height-grid size: Vector2i(nx corners, ny corners) — corners are
    /// (cols+1) × (rows+1).
    #[func]
    pub fn field_grid(&self) -> Vector2i {
        self.battle.as_ref().map_or(Vector2i::ZERO, |b| {
            let hf = view_terrain::build_heightmap(
                &b.core().field.tiles,
                b.core().field.cols,
                b.core().field.rows,
                b.core().seed,
            );
            Vector2i::new(hf.nx as i32, hf.ny as i32)
        })
    }

    /// The 04_world terrain mesh — flat-shaded triangles, per-tile colours
    /// with hash2 mottling, plus the apron ring.  Positions are world-space
    /// (x, height, z).
    #[func]
    pub fn terrain_positions(&self) -> PackedVector3Array {
        let Some(b) = self.battle.as_ref() else {
            return PackedVector3Array::new();
        };
        let hf = view_terrain::build_heightmap(
            &b.core().field.tiles,
            b.core().field.cols,
            b.core().field.rows,
            b.core().seed,
        );
        let (pos, _nrm, _col) = view_terrain::terrain_mesh(
            &b.core().field.tiles,
            b.core().field.cols,
            b.core().field.rows,
            b.core().seed,
            &hf,
        );
        PackedVector3Array::from_iter(pos.chunks(3).map(|p| Vector3::new(p[0], p[1], p[2])))
    }

    /// The terrain vertex colours (RGBA), one per mesh vertex.
    #[func]
    pub fn terrain_colors(&self) -> PackedColorArray {
        let Some(b) = self.battle.as_ref() else {
            return PackedColorArray::new();
        };
        let hf = view_terrain::build_heightmap(
            &b.core().field.tiles,
            b.core().field.cols,
            b.core().field.rows,
            b.core().seed,
        );
        let (_pos, _nrm, col) = view_terrain::terrain_mesh(
            &b.core().field.tiles,
            b.core().field.cols,
            b.core().field.rows,
            b.core().seed,
            &hf,
        );
        PackedColorArray::from_iter(
            col.chunks(4)
                .map(|c| Color::from_rgba(c[0], c[1], c[2], c[3])),
        )
    }

    /// The water surface quads at sea level (positions), one quad (6 verts)
    /// per water tile.
    #[func]
    pub fn water_positions(&self) -> PackedVector3Array {
        let Some(b) = self.battle.as_ref() else {
            return PackedVector3Array::new();
        };
        let (pos, _col) = view_terrain::water_mesh(
            &b.core().field.tiles,
            b.core().field.cols,
            b.core().field.rows,
        );
        PackedVector3Array::from_iter(pos.chunks(3).map(|p| Vector3::new(p[0], p[1], p[2])))
    }

    /// The water quad colours (RGBA), parallel to water_positions.
    #[func]
    pub fn water_colors(&self) -> PackedColorArray {
        let Some(b) = self.battle.as_ref() else {
            return PackedColorArray::new();
        };
        let (_pos, col) = view_terrain::water_mesh(
            &b.core().field.tiles,
            b.core().field.cols,
            b.core().field.rows,
        );
        PackedColorArray::from_iter(
            col.chunks(4)
                .map(|c| Color::from_rgba(c[0], c[1], c[2], c[3])),
        )
    }

    /// The terrain vertex normals, one per mesh vertex.
    #[func]
    pub fn terrain_normals(&self) -> PackedVector3Array {
        let Some(b) = self.battle.as_ref() else {
            return PackedVector3Array::new();
        };
        let hf = view_terrain::build_heightmap(
            &b.core().field.tiles,
            b.core().field.cols,
            b.core().field.rows,
            b.core().seed,
        );
        let (_pos, nrm, _col) = view_terrain::terrain_mesh(
            &b.core().field.tiles,
            b.core().field.cols,
            b.core().field.rows,
            b.core().seed,
            &hf,
        );
        PackedVector3Array::from_iter(nrm.chunks(3).map(|n| Vector3::new(n[0], n[1], n[2])))
    }

    /// The per-member cohesion (0-100 → 0-1), parallel to member_positions —
    /// D43 the physical law: each man's OWN spacing quality; the 05_render
    /// BRIGHT_MIN brightening reads it.
    #[func]
    pub fn member_cohesion(&self) -> PackedFloat32Array {
        let mut arr = PackedFloat32Array::new();
        if let Some(b) = self.battle.as_ref() {
            for (i, _) in b.core().members.iter().enumerate() {
                let m = b.mem(i);
                if m.dead {
                    continue;
                }
                arr.push((m.coh.clamp(0.0, 100.0) / 100.0) as f32);
            }
        }
        arr
    }

    /// The per-member spent fraction, parallel to member_positions — the
    /// fatigue curve drives the view's spent tint (slice 9).
    #[func]
    pub fn member_fatigue(&self) -> PackedFloat32Array {
        let mut arr = PackedFloat32Array::new();
        if let Some(b) = self.battle.as_ref() {
            for (i, _) in b.core().members.iter().enumerate() {
                let m = b.mem(i);
                if m.dead {
                    continue;
                }
                arr.push(((m.fatigue / m.fatigue_cap).clamp(0.0, 1.0)) as f32);
            }
        }
        arr
    }

    /// The per-member strike flash, parallel to member_positions — the
    /// flash_t window drives the view's strike marks (slice 9).
    #[func]
    pub fn member_flash(&self) -> PackedFloat32Array {
        let mut arr = PackedFloat32Array::new();
        if let Some(b) = self.battle.as_ref() {
            for (i, _) in b.core().members.iter().enumerate() {
                let m = b.mem(i);
                if m.dead {
                    continue;
                }
                arr.push(((m.flash_t / 0.3).clamp(0.0, 1.0)) as f32);
            }
        }
        arr
    }

    /// Mean formation mean_dev in px — the slice's health read, for on-screen
    /// debug.  Removed cohorts (merged away) carry stale means and are skipped.
    #[func]
    pub fn mean_slot_dev(&self) -> f64 {
        let Some(b) = self.battle.as_ref() else {
            return 0.0;
        };
        let mut sum = 0.0f64;
        let mut n = 0usize;
        for fi in 0..b.core().formations.len() {
            let f = b.form(fi);
            if f.removed {
                continue;
            }
            sum += f.mean_dev;
            n += 1;
        }
        if n == 0 {
            return 0.0;
        }
        sum / n as f64
    }

    /// The h1 determinism witness (FNV-1a 64 over every member's x/y/vx/vy and
    /// every anchor) — the smoke asserts it against the harness fixtures.
    #[func]
    pub fn position_hash(&self) -> String {
        self.battle
            .as_ref()
            .map_or("0000000000000000".to_string(), |b| b.trace_hash())
    }

    /// Issue an attack order (D42) — the cohort's target becomes the living
    /// enemy formation; the player path trips the interruption law.
    #[func]
    pub fn order_attack(&mut self, formation: i32, target: i32) {
        if let Some(b) = self.battle.as_mut() {
            b.order_attack(formation.max(0) as usize, target.max(0) as usize);
        }
    }

    /// Issue a move order — the view's only write besides step().
    #[func]
    pub fn order_move(&mut self, formation: i32, x: f64, y: f64) {
        if let Some(b) = self.battle.as_mut() {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                b.order_move(fi, x, y);
            }
        }
    }

    /// The JS 06_input formationAt rule, sim-side (the view never scans
    /// arrays — D11): the formation owning the nearest member within
    /// `radius` wins outright; otherwise the formation whose centroid is
    /// closest minus its bound radius.  −1 = nothing.
    #[func]
    pub fn pick_formation(&self, wx: f64, wy: f64, radius: f64) -> i32 {
        let Some(b) = self.battle.as_ref() else {
            return -1;
        };
        // nearestMember: the closest live member within the radius (a min — order-free; query_circle's deduped candidate set is enough)
        let mut cand: Vec<u32> = Vec::new();
        b.core().grid.query_circle(wx, wy, radius, &mut cand);
        let mut hit_f: Option<usize> = None;
        let mut bd = radius * radius;
        for id in cand {
            let i = id as usize;
            if i >= b.core().members.len() {
                continue;
            }
            let m = b.mem(i);
            if m.dead {
                continue;
            }
            let d = (m.x - wx) * (m.x - wx) + (m.y - wy) * (m.y - wy);
            if d < bd {
                bd = d;
                hit_f = Some(m.formation);
            }
        }
        // the centroid rule (03_sim centroid(): mean of member positions, anchor fallback when empty)
        let mut best: Option<usize> = None;
        let mut fd = f64::INFINITY;
        for fi in 0..b.core().formations.len() {
            let f = b.form(fi);
            if f.removed {
                continue;
            }
            let (cx, cy) = if f.members.is_empty() {
                (f.anchor_x, f.anchor_y)
            } else {
                let n = f.members.len() as f64;
                let mut sx = 0.0;
                let mut sy = 0.0;
                for &mi in &f.members {
                    let m = b.mem(mi);
                    sx += m.x;
                    sy += m.y;
                }
                (sx / n, sy / n)
            };
            let mut d = ((wx - cx) * (wx - cx) + (wy - cy) * (wy - cy)).sqrt() - f.bound_radius;
            if hit_f == Some(fi) {
                d = -1.0;
            }
            if d < fd {
                fd = d;
                best = Some(fi);
            }
        }
        best.map_or(-1, |v| v as i32)
    }

    /// The formation's army index (0 red / 1 blue) — selection filters on it.
    #[func]
    pub fn formation_army(&self, formation: i32) -> i32 {
        self.battle.as_ref().map_or(-1, |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                b.form(fi).army as i32
            } else {
                -1
            }
        })
    }

    /// The formation's anchor (the body position) in sim coordinates.
    #[func]
    pub fn formation_anchor(&self, formation: i32) -> Vector2 {
        self.battle.as_ref().map_or(Vector2::ZERO, |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                let f = b.form(fi);
                Vector2::new(f.anchor_x as f32, f.anchor_y as f32)
            } else {
                Vector2::ZERO
            }
        })
    }

    /// The formation's bound radius in sim px (the selection ring's size).
    #[func]
    pub fn formation_bound_radius(&self, formation: i32) -> f32 {
        self.battle.as_ref().map_or(0.0, |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                b.form(fi).bound_radius as f32
            } else {
                0.0
            }
        })
    }

    /// The formation's name (the HUD flash and the later cohort cards).
    #[func]
    pub fn formation_name(&self, formation: i32) -> String {
        self.battle.as_ref().map_or(String::new(), |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                b.form(fi).name.clone()
            } else {
                String::new()
            }
        })
    }

    /// Raw roster length (JS members.length — includes not-yet-pruned dead).
    #[func]
    pub fn formation_men(&self, formation: i32) -> i32 {
        self.battle.as_ref().map_or(0, |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                b.form(fi).members.len() as i32
            } else {
                0
            }
        })
    }

    /// The formation's frontage in files (the drag-placement order sets it).
    #[func]
    pub fn formation_files(&self, formation: i32) -> i32 {
        self.battle.as_ref().map_or(0, |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                b.form(fi).files as i32
            } else {
                0
            }
        })
    }

    /// The formation's rank spacing in px (the dominant type's — the 06_input
    /// drag-frontage math divides the drawn length by it).
    #[func]
    pub fn formation_spacing(&self, formation: i32) -> f32 {
        self.battle.as_ref().map_or(0.0, |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                b.form(fi).spacing as f32
            } else {
                0.0
            }
        })
    }

    /// Alive per the JS pruneSelection rule: not removed and roster non-empty.
    #[func]
    pub fn formation_alive(&self, formation: i32) -> bool {
        self.battle.as_ref().is_some_and(|b| {
            let fi = formation.max(0) as usize;
            fi < b.core().formations.len() && {
                let f = b.form(fi);
                !f.removed && !f.members.is_empty()
            }
        })
    }

    /// The formation's cohesion (0-100 → 0-1) — the card's cohesion bar.
    #[func]
    pub fn formation_cohesion(&self, formation: i32) -> f32 {
        self.battle.as_ref().map_or(0.0, |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                (b.form(fi).cohesion as f32 / 100.0).clamp(0.0, 1.0)
            } else {
                0.0
            }
        })
    }

    /// The morale state ordinal (0 steady / 1 wavering / 2 routing) — the
    /// card's colored state line (07_hud STATE_LABEL/STATE_COLOR).
    #[func]
    pub fn formation_state(&self, formation: i32) -> i32 {
        use sim_core::battle::MoraleState;
        self.battle.as_ref().map_or(0, |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                match b.form(fi).state {
                    MoraleState::Steady => 0,
                    MoraleState::Wavering => 1,
                    MoraleState::Routing => 2,
                }
            } else {
                0
            }
        })
    }

    /// The formation type's chess glyph (♙ ♟ ♖ …) — from the ONE table.
    #[func]
    pub fn formation_glyph(&self, formation: i32) -> String {
        self.battle.as_ref().map_or(String::new(), |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                tables::unit(b.form(fi).dominant).glyph.to_string()
            } else {
                String::new()
            }
        })
    }

    /// The cohesion band label (the ONE table's COH_BANDS, JS U.cohLabel).
    #[func]
    pub fn formation_coh_label(&self, formation: i32) -> String {
        self.battle.as_ref().map_or(String::new(), |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                let c = b.form(fi).cohesion;
                for band in tables::COH_BANDS {
                    if c >= band.min {
                        return band.label.to_string();
                    }
                }
                "?".to_string()
            } else {
                String::new()
            }
        })
    }

    /// Live member count for one army — the strength line (07_hud tick).
    #[func]
    pub fn army_member_count(&self, army: i32) -> i32 {
        let Some(b) = self.battle.as_ref() else {
            return 0;
        };
        let mut n = 0i32;
        for i in 0..b.core().members.len() {
            let m = b.mem(i);
            if !m.dead {
                let fi = m.formation;
                if fi < b.core().formations.len() && b.form(fi).army == army.max(0) as usize {
                    n += 1;
                }
            }
        }
        n
    }

    /// The atlas cell for every live member's formation (parallel to
    /// member_positions): the dominant type's index in the ONE table's
    /// TYPES roster — the same order the atlas bake script writes cells in.
    #[func]
    pub fn member_cells(&self) -> PackedInt32Array {
        let mut arr = PackedInt32Array::new();
        if let Some(b) = self.battle.as_ref() {
            let cells: Vec<i32> = (0..b.core().formations.len())
                .map(|fi| {
                    tables::TYPES
                        .iter()
                        .position(|t| t.key == b.form(fi).dominant)
                        .map_or(0, |p| p as i32)
                })
                .collect();
            for i in 0..b.core().members.len() {
                let m = b.mem(i);
                if m.dead {
                    continue;
                }
                arr.push(cells.get(m.formation).copied().unwrap_or(0));
            }
        }
        arr
    }

    /// The atlas cell for one formation: the dominant type's index in the
    /// ONE table's TYPES roster — the same order the atlas bake writes.
    #[func]
    pub fn formation_cell(&self, formation: i32) -> i32 {
        self.battle.as_ref().map_or(0, |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                tables::TYPES
                    .iter()
                    .position(|t| t.key == b.form(fi).dominant)
                    .map_or(0, |p| p as i32)
            } else {
                0
            }
        })
    }

    /// The per-cohort colour id — the view jitters the army hue within its
    /// range by this (D21: adjacent cohorts read apart; 02e merge/split copy
    /// the larger's id or draw a fresh one).
    #[func]
    pub fn formation_color_id(&self, formation: i32) -> i32 {
        self.battle.as_ref().map_or(0, |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                b.form(fi).color_id as i32
            } else {
                0
            }
        })
    }

    /// The per-member cohort colour ids, parallel to member_positions.
    #[func]
    pub fn member_color_ids(&self) -> PackedInt32Array {
        let mut arr = PackedInt32Array::new();
        if let Some(b) = self.battle.as_ref() {
            let ids: Vec<i32> = (0..b.core().formations.len())
                .map(|fi| b.form(fi).color_id as i32)
                .collect();
            for i in 0..b.core().members.len() {
                let m = b.mem(i);
                if m.dead {
                    continue;
                }
                arr.push(ids.get(m.formation).copied().unwrap_or(0));
            }
        }
        arr
    }

    /// The halt order (02d-tweaks-3): stop the cohort where it stands —
    /// clears the destination/route state; the arrive law does the rest.
    #[func]
    pub fn order_stop(&mut self, formation: i32) {
        if let Some(b) = self.battle.as_mut() {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                b.order_stop(fi);
            }
        }
    }

    /// The 02e-tweaks placement preview (pure): where would a shape of `n`
    /// men at rank `spacing` stand if placed at (x, y, facing) `files` wide —
    /// the fit slide included, every slot laid out.  Returns
    /// `{dest, slots, half_depth, files}`, or an empty Dictionary when the
    /// shape cannot be placed.
    #[func]
    pub fn preview_place(
        &self,
        n: i32,
        spacing: f32,
        x: f64,
        y: f64,
        facing: f64,
        files: i32,
    ) -> VarDictionary {
        let mut out = VarDictionary::new();
        if let Some(b) = self.battle.as_ref()
            && n > 0
            && files > 0
            && let Some(pv) = Battle::preview_place_shape(
                b.core(),
                n as usize,
                spacing as f64,
                x,
                y,
                facing,
                files as u32,
            )
        {
            out.set("dest", Vector2::new(pv.dest.0 as f32, pv.dest.1 as f32));
            let mut slots = PackedVector2Array::new();
            for (sx, sy) in &pv.slots {
                slots.push(Vector2::new(*sx as f32, *sy as f32));
            }
            let slots_variant = slots.to_variant();
            out.set("slots", &slots_variant);
            out.set("half_depth", pv.half_depth as f32);
            out.set("files", pv.files as i32);
        }
        out
    }

    /// The formation's half depth in px (ranks × depth / 2) — the movement
    /// preview's arrowhead stands this far in front of the final spot.
    #[func]
    pub fn formation_half_depth(&self, formation: i32) -> f32 {
        self.battle.as_ref().map_or(0.0, |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                b.form(fi).half_depth as f32
            } else {
                0.0
            }
        })
    }

    /// The 02e drag-placement order (03_sim orderPlace): walk to (x, y), then
    /// dress `files` ranks on the drawn front and wheel onto `facing`; the
    /// ground check slides the dest to where the whole lattice fits.
    #[func]
    pub fn order_place(&mut self, formation: i32, x: f64, y: f64, facing: f64, files: i32) {
        if let Some(b) = self.battle.as_mut() {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() && files >= 1 {
                b.order_place(fi, x, y, facing, files as u32);
            }
        }
    }

    /// The 02e merge (03b merge): dissolve the listed player cohorts into one
    /// at the pooled men's centroid.  Returns the new cohort index, −1 when
    /// fewer than two sources survive the filter.
    #[func]
    pub fn merge(&mut self, list: PackedInt32Array) -> i32 {
        let Some(b) = self.battle.as_mut() else {
            return -1;
        };
        let srcs: Vec<usize> = list
            .as_slice()
            .iter()
            .map(|&fi| fi.max(0) as usize)
            .filter(|&fi| fi < b.core().formations.len())
            .collect();
        b.merge(&srcs).map_or(-1, |nf| nf as i32)
    }

    /// The 02e split (03b split): detach the listed men of one cohort into a
    /// new cohort at their centroid.  Returns the new cohort index, −1 when
    /// the split is refused (routing parent, everything-or-nothing).
    #[func]
    pub fn split(&mut self, formation: i32, members: PackedInt32Array) -> i32 {
        let Some(b) = self.battle.as_mut() else {
            return -1;
        };
        let fi = formation.max(0) as usize;
        if fi >= b.core().formations.len() {
            return -1;
        }
        let chosen: Vec<usize> = members
            .as_slice()
            .iter()
            .map(|&mi| mi.max(0) as usize)
            .filter(|&mi| mi < b.core().members.len())
            .collect();
        b.split(fi, &chosen).map_or(-1, |nf| nf as i32)
    }

    /// The route-honest move preview: what route WOULD this cohort plan to
    /// (gx, gy)?  Runs the real planner against a restored snapshot — the
    /// sim's state is byte-identical after (proven by order_roundtrip's
    /// preview test).  Empty when no route is needed/possible.
    #[func]
    pub fn preview_route(&mut self, formation: i32, gx: f64, gy: f64) -> PackedVector2Array {
        let mut arr = PackedVector2Array::new();
        if let Some(b) = self.battle.as_mut() {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len()
                && let Some(route) = b.preview_route(fi, gx, gy)
            {
                for (x, y) in route {
                    arr.push(Vector2::new(x as f32, y as f32));
                }
            }
        }
        arr
    }

    /// The cohort's current route waypoints (world coords) — empty when
    /// marching straight.
    #[func]
    pub fn formation_route(&self, formation: i32) -> PackedVector2Array {
        let mut arr = PackedVector2Array::new();
        if let Some(b) = self.battle.as_ref() {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len()
                && let Some(route) = &b.form(fi)._route
            {
                for (x, y) in route {
                    arr.push(Vector2::new(*x as f32, *y as f32));
                }
            }
        }
        arr
    }

    /// The ordered destination (sim coords); (NaN, NaN) when the cohort has
    /// no destination.
    #[func]
    pub fn formation_dest(&self, formation: i32) -> Vector2 {
        self.battle.as_ref().map_or(Vector2::ZERO, |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                b.form(fi)
                    .dest
                    .map_or(Vector2::ZERO, |d| Vector2::new(d.0 as f32, d.1 as f32))
            } else {
                Vector2::ZERO
            }
        })
    }

    /// Whether the cohort has an ordered destination.
    #[func]
    pub fn formation_has_dest(&self, formation: i32) -> bool {
        self.battle
            .as_ref()
            .is_some_and(|b| b.form(formation.max(0) as usize).dest.is_some())
    }

    /// The current facing (radians).
    #[func]
    pub fn formation_facing(&self, formation: i32) -> f32 {
        self.battle.as_ref().map_or(0.0, |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                b.form(fi).facing as f32
            } else {
                0.0
            }
        })
    }

    /// Each member's lattice slot index (D24 — the view marks only the
    /// formation's outer edge); -1 while between places.
    #[func]
    pub fn member_slots(&self) -> PackedInt32Array {
        let mut arr = PackedInt32Array::new();
        if let Some(b) = self.battle.as_ref() {
            for i in 0..b.core().members.len() {
                arr.push(b.mem(i).slot);
            }
        }
        arr
    }

    /// The facing the ordered movement ends at (radians) — D26: the order's
    /// facing, set the moment the order is given; NaN when unordered.
    #[func]
    pub fn formation_dest_facing(&self, formation: i32) -> f32 {
        self.battle.as_ref().map_or(f32::NAN, |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                let f = b.form(fi);
                if f.dest.is_some() {
                    f.facing as f32
                } else {
                    f32::NAN
                }
            } else {
                f32::NAN
            }
        })
    }

    /// The lattice slot positions (world coords) — the pips' standing
    /// positions relative to the cohort's current anchor/facing.
    #[func]
    pub fn formation_slots(&self, formation: i32) -> PackedVector2Array {
        let mut arr = PackedVector2Array::new();
        if let Some(b) = self.battle.as_ref() {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                for s in &b.form(fi).slots {
                    arr.push(Vector2::new(s.x as f32, s.y as f32));
                }
            }
        }
        arr
    }

    /// The ordered destination lattice (D24): the slots as issued, in
    /// absolute sim coords — empty while the cohort has no frozen
    /// destination.  The view draws THIS for the ordered read; the current
    /// slots belong to the settled read.
    #[func]
    pub fn formation_dest_slots(&self, formation: i32) -> PackedVector2Array {
        let mut arr = PackedVector2Array::new();
        if let Some(b) = self.battle.as_ref() {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len()
                && let Some(slots) = &b.form(fi).dest_slots
            {
                for (x, y) in slots {
                    arr.push(Vector2::new(*x as f32, *y as f32));
                }
            }
        }
        arr
    }

    /// The anchor the frozen destination lattice was recorded against (the
    /// arrow's in-front base); (NaN, NaN) when there is none.
    #[func]
    pub fn formation_dest_anchor(&self, formation: i32) -> Vector2 {
        self.battle.as_ref().map_or(Vector2::ZERO, |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                b.form(fi)
                    .dest_anchor
                    .map_or(Vector2::ZERO, |d| Vector2::new(d.0 as f32, d.1 as f32))
            } else {
                Vector2::ZERO
            }
        })
    }

    /// Whether there is a frozen destination anchor to read.
    #[func]
    pub fn formation_has_dest_anchor(&self, formation: i32) -> bool {
        self.battle
            .as_ref()
            .is_some_and(|b| b.form(formation.max(0) as usize).dest_anchor.is_some())
    }

    /// The v2 pressure gauge (plan 03 §4): the meter against its collapsing
    /// cap (D49), 0..1 — the card's PRESSURE bar.
    #[func]
    pub fn formation_pressure(&self, formation: i32) -> f32 {
        self.battle.as_ref().map_or(0.0, |b| {
            let fi = formation.max(0) as usize;
            if fi >= b.core().formations.len() {
                return 0.0;
            }
            let f = b.form(fi);
            let cap = sim_core::combat::press_cap(f.nominal, f.members.len(), 0);
            (f.pressure / cap).clamp(0.0, 1.0) as f32
        })
    }

    /// The marching-orders read (D34): the drill command lines the cohort is
    /// executing right now, primary first — a composed movement (a column
    /// turn WHILE compressing the files) shows two lines.  Empty when the
    /// cohort is dead or merged away.
    #[func]
    pub fn formation_orders(&self, formation: i32) -> PackedStringArray {
        let mut arr = PackedStringArray::new();
        if let Some(b) = self.battle.as_ref() {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                for line in b.march_orders(fi) {
                    arr.push(&GString::from(line));
                }
            }
        }
        arr
    }

    /// The footprint facing (D28): the slot lattice's orientation — the BODY
    /// faces the travel bearing on the march, this stays the drawn facing.
    /// The command lines align along the footprint's edges.
    #[func]
    pub fn formation_lat_facing(&self, formation: i32) -> f32 {
        self.battle.as_ref().map_or(0.0, |b| {
            let fi = formation.max(0) as usize;
            if fi < b.core().formations.len() {
                b.form(fi).lat_facing as f32
            } else {
                0.0
            }
        })
    }
}

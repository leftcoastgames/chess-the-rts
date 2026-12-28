//! resolver.rs
//! Produces: the melee formation handler (plan 04 slice 2) — for engaged foot formations without a live move order, pin-the-swingers slot targets: men who swung within ACTIVE_WINDOW hold their ground, the idles flow to the battle line against the nearest enemy formation (front rank at arm's length across the enemy's flank span, files past the span wrap the flanks, the rest bench behind at marching pitch).  Slot indices never reassign — only positions rewrite, so the arrive law paces the men and churn stays out.  Cav are never resolver members; formations with live move orders are skipped (passing units swing opportunistically).
//! Consumes: battle.rs (Member, Formation, MoraleState), combat.rs (the contact flags), sim-data (cfg, tables).

use crate::battle::{Battle, CoreState, MoraleState, form, form_mut, mem};
use bevy_ecs::world::World;
use sim_data::config::cfg;
use sim_data::tables;

impl Battle {
    /// pipeline phase 1b — the engaged formations' slot targets are the
    /// resolver's writes (plan 04 §3); the anchor loop's lattice ran first
    /// and lost.
    pub fn resolver_phase(core: &mut CoreState, world: &mut World) {
        for fi in 0..core.formations.len() {
            let (removed, empty, state, contact, dest, attack_target, dominant) = {
                let f = form(core, world, fi);
                (
                    f.removed,
                    f.members.is_empty(),
                    f.state,
                    f.contact,
                    f.dest,
                    f.attack_target,
                    f.dominant,
                )
            };
            if removed || empty || !contact || state == MoraleState::Routing {
                continue;
            }
            // cav are never resolver members (the run-through doctrine)
            if tables::unit(dominant).cavalry {
                continue;
            }
            // a live move order with no attack target is a passing unit — skip
            if dest.is_some() && attack_target.is_none() {
                continue;
            }
            // the nearest enemy formation by anchor distance (cut 1: one enemy)
            let (fax, fay, army) = {
                let f = form(core, world, fi);
                (f.anchor_x, f.anchor_y, f.army)
            };
            let mut efi = None;
            let mut best_d2 = f64::MAX;
            for ej in 0..core.formations.len() {
                let e = form(core, world, ej);
                if e.removed || e.members.is_empty() || e.army == army {
                    continue;
                }
                let dx = e.anchor_x - fax;
                let dy = e.anchor_y - fay;
                let d2 = dx * dx + dy * dy;
                if d2 < best_d2 {
                    best_d2 = d2;
                    efi = Some(ej);
                }
            }
            let Some(efi) = efi else {
                continue;
            };
            // a blocked walk aims the body's route at the battle line: the anchor marches there and the men's own walkable detours follow
            if let Some(center) = Self::line_up(core, world, fi, efi) {
                let f = form_mut(core, world, fi);
                if f.dest != Some(center) {
                    f.dest = Some(center);
                    f.path = None;
                    f._path_key = None;
                    f._replan = false;
                    f._plan_pending = true;
                }
            }
        }
    }

    /// Form `fi`'s battle line against `efi`: the approach axis from anchor to
    /// anchor, the enemy's living-men span on the flank axis, the front rank
    /// at arm's length across that span, the wrap past the flanks when this
    /// cohort is the wider, the bench behind when it is the deeper.  Returns
    /// the line's center when any idle's direct walk to the line is blocked
    /// (terrain between man and place) — the caller aims the body's route
    /// there so the men's walkable detours have a path to follow.
    fn line_up(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        efi: usize,
    ) -> Option<(f64, f64)> {
        let (fax, fay) = {
            let f = form(core, world, fi);
            (f.anchor_x, f.anchor_y)
        };
        // the approach unit vector (toward the enemy) and the enemy's living men projected on the flank axis and the approach axis
        let (eax, eay, ux, uy, s_lo, s_hi, face) = {
            let e = form(core, world, efi);
            let dx = fax - e.anchor_x;
            let dy = fay - e.anchor_y;
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let (ux, uy) = (dx / len, dy / len);
            let (px, py) = (-uy, ux);
            let mut s_lo = f64::MAX;
            let mut s_hi = f64::MIN;
            let mut face = f64::MIN;
            for &mi in &e.members {
                let m = mem(core, world, mi);
                if m.dead {
                    continue;
                }
                let rx = m.x - e.anchor_x;
                let ry = m.y - e.anchor_y;
                s_lo = s_lo.min(rx * px + ry * py);
                s_hi = s_hi.max(rx * px + ry * py);
                face = face.max(rx * ux + ry * uy);
            }
            if s_lo > s_hi {
                return None; // no living enemy men — nothing to line against
            }
            (
                e.anchor_x,
                e.anchor_y,
                ux,
                uy,
                s_lo - e.spacing * 0.5,
                s_hi + e.spacing * 0.5,
                face,
            )
        };
        let f = form(core, world, fi);
        let pitch = f.spacing;
        let n_slots = f.slots.len();
        let span_files = ((s_hi - s_lo) / pitch).round().max(1.0) as usize;
        let wider = f.files.max(1) as f64 > span_files as f64;
        let n_front = span_files;
        // the idles in sorted projection order; the actives pin where they stand
        let members = f.members.clone();
        let now = core.time;
        let mut idles: Vec<(usize, f64)> = Vec::new();
        let mut writes: Vec<(usize, f64, f64)> = Vec::new();
        for &mi in &members {
            let m = mem(core, world, mi);
            if m.dead {
                continue;
            }
            let slot = m.slot as usize;
            if now - m.last_swing < cfg::ACTIVE_WINDOW {
                // pinned: his slot target is where he stands (he swings there)
                if m.slot >= 0 && slot < n_slots {
                    writes.push((slot, m.x, m.y));
                }
            } else {
                let rx = m.x - eax;
                let ry = m.y - eay;
                idles.push((mi, rx * (-uy) + ry * ux));
            }
        }
        {
            let f = form_mut(core, world, fi);
            for (slot, x, y) in &writes {
                let s = &mut f.slots[*slot];
                s.x = *x;
                s.y = *y;
                s.vx = 0.0;
                s.vy = 0.0;
                s.px = *x;
                s.py = *y;
            }
        }
        if idles.is_empty() {
            return None;
        }
        idles.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut blocked = 0usize;
        let mut cx = 0.0f64;
        let mut cy = 0.0f64;
        for (k, (mi, _)) in idles.iter().enumerate() {
            let (slot, mx, my) = {
                let m = mem(core, world, *mi);
                (m.slot as usize, m.x, m.y)
            };
            if slot >= n_slots {
                continue;
            }
            let (s, rank) = if k < n_front {
                (s_lo + k as f64 * pitch, 0.0f64)
            } else if wider {
                // the wrap: extras alternate out past the nearest flank end
                let extra = (k - n_front) as f64;
                if (extra as usize).is_multiple_of(2) {
                    (s_hi + (extra / 2.0 + 1.0) * pitch, 0.0)
                } else {
                    (s_lo - (extra / 2.0).floor() * pitch - pitch, 0.0)
                }
            } else {
                // the bench: deeper ranks behind the front, same span order
                let rank = ((k - n_front) as f64 / n_front as f64).floor() + 1.0;
                let col = (k - n_front) as f64 - (rank - 1.0) * n_front as f64;
                (s_lo + col * pitch, rank)
            };
            let depth = face - pitch - rank * pitch * 1.5;
            let mut tx = eax + ux * depth - uy * s;
            let mut ty = eay + uy * depth + ux * s;
            // a line position on water or rock is a position nobody reaches — take the nearest open ground instead (the men's own walkable detour then converges)
            if !core.field.passable(tx, ty)
                && let Some(p) = core.field.nearest_open_tile(tx, ty, None, None, None)
            {
                tx = p.0;
                ty = p.1;
            }
            if !crate::movement::line_walkable(&core.field, mx, my, tx, ty, 0.0) {
                blocked += 1;
            }
            cx += tx;
            cy += ty;
            writes.push((slot, tx, ty));
        }
        let f = form_mut(core, world, fi);
        for (slot, x, y) in &writes {
            let s = &mut f.slots[*slot];
            s.x = *x;
            s.y = *y;
            s.vx = 0.0;
            s.vy = 0.0;
            s.px = *x;
            s.py = *y;
        }
        if blocked > 0 {
            Some((cx / writes.len() as f64, cy / writes.len() as f64))
        } else {
            None
        }
    }
}

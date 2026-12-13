"""D26 batch 3a: lattice.rs — recompute_stats + compute_slots."""
p = 'crates/sim-core/src/lattice.rs'
s = open(p).read()

def rep(old, new, why):
    global s
    assert old in s, 'lattice.rs missing: ' + why
    s = s.replace(old, new, 1)

# ---- recompute_stats: no turn_rate/column/files_line; bodies from body_r ----
rep('''        f.bound_radius = (f.files as f64 * f.spacing).max(f.lattice_ranks as f64 * f.depth) / 2.0;
        f.half_depth = (f.lattice_ranks as f64 * f.depth) / 2.0;
        // the man on the outer file must walk, not sprint, to keep up
        f.turn_rate =
            (cfg::TURN_K * f.speed / f.bound_radius.max(40.0)).clamp(cfg::TURN_MIN, cfg::TURN_MAX);
        let br = f.spacing * cfg::BODY_K;
        let member_list = f.members.clone();
        let not_column = !f.column;
        // the formation borrow ends at its last use above; the men's body radii are written after (both storages live in `world` now)
        for &mi in &member_list {
            mem_mut(core, world, mi).r = br;
        }
        let f = form_mut(core, world, fi);
        if not_column {
            f.files_line = f.files;
        }
        f.initial_count = f.initial_count.max(n as u32);''',
'''        f.bound_radius = (f.files as f64 * f.spacing).max(f.lattice_ranks as f64 * f.depth) / 2.0;
        f.half_depth = (f.lattice_ranks as f64 * f.depth) / 2.0;
        // bodies are the type's fixed radius — the pitch above is formation
        // geometry the D26 stretch may scale in flight, never the body
        let br = dt.body_r;
        let member_list = f.members.clone();
        // the formation borrow ends at its last use above; the men's body radii are written after (both storages live in `world` now)
        for &mi in &member_list {
            mem_mut(core, world, mi).r = br;
        }
        let f = form_mut(core, world, fi);
        f.initial_count = f.initial_count.max(n as u32);''', 'recompute_stats tail')

# ---- compute_slots: the static path only (lane/glide/compress/lat_shift gone) ----
start = s.index('    /// 03_sim.js computeSlots — the static path')
end = s.index('// __ASSIGN__')
new_compute = '''    /// computeSlots' static path (D26): the close-order lattice at the
    /// anchor's pose, the clearance slide, and the per-place motion
    /// feed-forward.  In flight the slot targets are overwritten by
    /// update_slot_targets' stretch law; this is the standing answer.
    pub fn compute_slots(core: &mut CoreState, world: &mut World, fi: usize) {
        let n = form(core, world, fi).slot_count;
        if n == 0 {
            form_mut(core, world, fi).slots.clear();
            return;
        }
        let (files, ranks) = (
            form(core, world, fi).files,
            form(core, world, fi).lattice_ranks,
        );
        let (sp, dep) = (form(core, world, fi).spacing, form(core, world, fi).depth);
        let (facing, ax, ay) = {
            let f = form(core, world, fi);
            (f.facing, f.anchor_x, f.anchor_y)
        };
        let slots = static_slots(core, files, ranks, sp, dep, n, ax, ay, facing);
        let now_t = core.time;
        let f = form_mut(core, world, fi);
        if f.slots.len() < n {
            f.slots.resize(
                n,
                Slot {
                    x: 0.0,
                    y: 0.0,
                    px: 0.0,
                    py: 0.0,
                    pt: -1.0,
                    vx: 0.0,
                    vy: 0.0,
                },
            );
        }
        f.slots.truncate(n);
        for (i, (sx, sy)) in slots.into_iter().enumerate() {
            let s = &mut f.slots[i];
            // the place's own motion since the last tick (fed forward to its man)
            if s.pt >= 0.0 && now_t > s.pt {
                let ddt = now_t - s.pt;
                let mx = sx - s.px;
                let my = sy - s.py;
                if mx * mx + my * my <= cfg::SLOT_JUMP * cfg::SLOT_JUMP {
                    s.vx = mx / ddt;
                    s.vy = my / ddt;
                } else {
                    // a place that jumped has no motion of its own this tick
                    s.vx = 0.0;
                    s.vy = 0.0;
                }
            }
            s.px = sx;
            s.py = sy;
            s.pt = now_t;
            s.x = sx;
            s.y = sy;
        }
    }
}

/// the formation's facing (the (core, world) read)
fn f_facing(core: &CoreState, world: &World, fi: usize) -> f64 {
    let _ = (core, world, fi);
    form(core, world, fi).facing
}

'''
s = s[:start] + new_compute + s[end:]

# ---- static_slots helper (the ONE layout law) ----
helper = '''
/// computeSlots' static layout, pure: a files x ranks close-order lattice of
/// n places at (x, y, facing), each slot clearance-slid back along its ray
/// from the anchor when the ground has no room.  The one layout law — the
/// placement preview, the order recording and the standing lattice all share
/// it, so the preview is byte-for-byte where the men will stand.
pub fn static_slots(
    core: &CoreState,
    files: u32,
    ranks: u32,
    sp: f64,
    dep: f64,
    n: usize,
    x: f64,
    y: f64,
    facing: f64,
) -> Vec<(f64, f64)> {
    let (fx, fy) = (v8_trig::cos(facing), v8_trig::sin(facing));
    let (rx, ry) = (-fy, fx);
    let mr = cfg::MEMBER_R;
    let mut slots = Vec::with_capacity(n);
    for i in 0..n {
        let col = (i % files as usize) as f64;
        let row = (i / files as usize) as f64;
        let along = (col - (files as f64 - 1.0) / 2.0) * sp;
        let back = (row - (ranks as f64 - 1.0) / 2.0) * dep;
        let mut sx = x + rx * along - fx * back;
        let mut sy = y + ry * along - fy * back;
        if core.field.clearance_at(sx, sy) < mr {
            if core.field.clearance_at(x, y) < mr {
                // the anchor itself is wedged in: fall back to nearest clear ground
                let p = core.field.nearest_clear_point(sx, sy, mr);
                sx = p.0;
                sy = p.1;
            } else {
                // slide the slot back along its ray from the anchor until the ground has room — continuous, so slots glide along a wall
                let l_raw = ((sx - x) * (sx - x) + (sy - y) * (sy - y)).sqrt();
                let l = if l_raw == 0.0 { 1.0 } else { l_raw };
                let steps = ((l / 4.0).ceil() as usize).clamp(4, 64);
                let mut gx = x;
                let mut gy = y;
                for s in 1..=steps {
                    let t = s as f64 / steps as f64;
                    let px = x + (sx - x) * t;
                    let py = y + (sy - y) * t;
                    if core.field.clearance_at(px, py) < mr {
                        break;
                    }
                    gx = px;
                    gy = py;
                }
                sx = gx;
                sy = gy;
            }
        }
        slots.push((sx, sy));
    }
    slots
}

/// record + install the frozen close-order answer for an order: dest_slots is
/// computed ONCE at the destination pose (static_slots) and never changes —
/// the view draws it from the order through arrival, and order completion is
/// judged against it.  f.slots start there too (the anchor follows next tick).
pub(crate) fn record_dest_slots(
    core: &mut CoreState,
    world: &mut World,
    fi: usize,
    dest: (f64, f64),
    facing: f64,
) {
    let (files, ranks, sp, dep, n, cur) = {
        let f = form(core, world, fi);
        (
            f.files,
            f.lattice_ranks,
            f.spacing,
            f.depth,
            f.slot_count,
            f.slots.clone(),
        )
    };
    let slots = static_slots(core, files, ranks, sp, dep, n, dest.0, dest.1, facing);
    let f = form_mut(core, world, fi);
    f.dest_anchor = Some(dest);
    f.dest_slots = Some(slots.clone());
    f.slots = cur;
    for (i, (sx, sy)) in slots.into_iter().enumerate() {
        if i >= f.slots.len() {
            break;
        }
        let s = &mut f.slots[i];
        s.x = sx;
        s.y = sy;
        s.vx = 0.0;
        s.vy = 0.0;
    }
}
'''
marker = '// __ASSIGN__'
s = s.replace(marker, helper + '\n' + marker, 1)

# ---- preview_place_shape uses static_slots ----
start = s.index("        // the slots: computeSlots'static path") if "computeSlots'static" in s else s.index('        // the slots: computeSlots')
old_prev = s[start:]
end_prev = old_prev.index('        Some(PlacePreview {')
s = s[:start] + "        let slots = static_slots(core, files, ranks, sp, dep, n, dest.0, dest.1, facing);\n" + old_prev[end_prev:]


# ---- the orders: the D26 baseline ----
# order_stop_inner
start = s.index('    fn order_stop_inner(core: &mut CoreState, world: &mut World, fi: usize) {')
end = s.index('    /// 03_sim.js orderPlace')
new_stop = '''    fn order_stop_inner(core: &mut CoreState, world: &mut World, fi: usize) {
        let f = form_mut(core, world, fi);
        f.dest = None;
        f.dest_slots = None;
        f.dest_anchor = None;
        f.attack_target = None;
        f.space_k = 1.0;
        f.path = None;
        f.path_idx = 0;
        f._path_key = None;
        f._path_time = -99.0;
        f._prev_goal = None;
        f._order_t = None;
        f._route = None;
        f._route_len = None;
        f._route_s = 0.0;
        f._look = (0.0, 0.0);
        f._replan = false;
        f._plan_pending = false;
        f.dirty = true;
    }

'''
s = s[:start] + new_stop + s[end:]

# order_place_inner
start = s.index('    fn order_place_inner(')
end = s.index('    fn order_move_inner(')
new_place = '''    fn order_place_inner(
        core: &mut CoreState,
        world: &mut World,
        fi: usize,
        x: f64,
        y: f64,
        facing: f64,
        files: u32,
    ) {
        let n = form(core, world, fi).members.len() as u32;
        {
            let f = form_mut(core, world, fi);
            f.files_ordered = true;
            f.files = files.clamp(1, n.max(1));
            f.slot_count = f.members.len();
        }
        Battle::recompute_stats(core, world, fi);
        // the drawn front needs ground under all its ranks
        let mut dx = x;
        let mut dy = y;
        if !Battle::lattice_fits_at(core, world, fi, dx, dy, facing)
            && let Some(p) = Battle::fit_lattice(core, world, fi, dx, dy, facing)
        {
            dx = p.0;
            dy = p.1;
        }
        let facing_n = norm_a(facing);
        let now = core.time;
        {
            // D26: the facing is the order's from the moment it is given — the
            // block never turns; the men walk onto a lattice already laid out
            // at the arrival pose (each man keeps his slot index, so the man
            // at the block's north-west always walks to the block's north-west)
            let f = form_mut(core, world, fi);
            f.facing = facing_n;
            f.dest = Some((dx, dy));
            f.attack_target = None;
            f.path = None;
            f._path_key = None;
            f._prev_goal = None;
            f._order_t = Some(now);
            f._replan = false;
            f._plan_pending = false;
            f.space_k = 1.0;
        }
        Self::record_dest_slots(core, world, fi, (dx, dy), facing_n);
    }

'''
s = s[:start] + new_place + s[end:]

# order_move_inner
start = s.index('    fn order_move_inner(')
end = s.index('}\n\n// ---- the glide')
if end == -1:
    end = s.index('// ---- the glide')
new_move = '''    fn order_move_inner(core: &mut CoreState, world: &mut World, fi: usize, x: f64, y: f64) {
        let (ax, ay, bound_radius, files, spacing, lattice_ranks, depth, facing) = {
            let f = form(core, world, fi);
            (
                f.anchor_x,
                f.anchor_y,
                f.bound_radius,
                f.files,
                f.spacing,
                f.lattice_ranks,
                f.depth,
                f.facing,
            )
        };
        let mut dx = x;
        let mut dy = y;
        let arr_f;
        {
            let march = ((ax - x) * (ax - x) + (ay - y) * (ay - y)).sqrt()
                > cfg::SIDE_MIN.max(bound_radius * cfg::SIDE_RANGE);
            arr_f = if march {
                v8_trig::atan2(y - ay, x - ax)
            } else {
                facing
            };
            let hw = files as f64 * spacing / 2.0;
            let hd = lattice_ranks as f64 * depth / 2.0;
            let c = v8_trig::cos(arr_f).abs();
            let s = v8_trig::sin(arr_f).abs();
            let mx = (c * hd + s * hw + 8.0).min(core.field.w / 2.0);
            let my = (s * hd + c * hw + 8.0).min(core.field.h / 2.0);
            dx = dx.clamp(mx, core.field.w - mx);
            dy = dy.clamp(my, core.field.h - my);
            // ground for the ranks: an order onto water, rock or a shore is taken at the nearest spot where the whole block can stand
            if !core.field.passable(dx, dy)
                && let Some(p) = core.field.nearest_open_tile(dx, dy, None, None, None)
            {
                dx = p.0;
                dy = p.1;
            }
            if !Battle::lattice_fits_at(core, world, fi, dx, dy, arr_f)
                && let Some(p) = Battle::fit_lattice(core, world, fi, dx, dy, arr_f)
            {
                dx = p.0;
                dy = p.1;
            }
        }
        let facing_n = norm_a(arr_f);
        let now = core.time;
        {
            // D26: the facing is the order's from the moment it is given
            let f = form_mut(core, world, fi);
            f.facing = facing_n;
            f.dest = Some((dx, dy));
            f.attack_target = None;
            f.path = None;
            f._path_key = None;
            f._prev_goal = None;
            f._order_t = Some(now);
            f._replan = false;
            f._plan_pending = false;
            f.space_k = 1.0;
        }
        Self::record_dest_slots(core, world, fi, (dx, dy), facing_n);
    }
}
'''
s = s[:start] + new_move

open(p, 'w').write(s)
print('lattice.rs: done (orders rewritten, glide section gone)')

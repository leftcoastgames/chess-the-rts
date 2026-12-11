//! common/mod.rs — shared test helpers: the full-state mirror
//! (battle_state_value) and the structural hash walker behind the trace
//! suite's h2 gate.  The Rust twin of tools/proto dumpState()/walkState().

use serde_json::{Value, json};
use sim_core::battle::{Battle, MoraleState};

/// JS `N(x)` — undefined/null → null.
fn n(v: Option<f64>) -> Value {
    match v {
        Some(x) => json!(x),
        None => Value::Null,
    }
}

fn state_str(s: MoraleState) -> &'static str {
    match s {
        MoraleState::Steady => "steady",
        MoraleState::Wavering => "wavering",
        MoraleState::Routing => "routing",
    }
}

/// The canonical full-state JSON value — the h2 basis (key set frozen).
pub fn battle_state_value(b: &Battle) -> Value {
    let formations: Vec<Value> = (0..b.core().formations.len())
        .map(|fi| {
            let f = b.form(fi);
            let holdback = f
                ._holdback
                .as_ref()
                .map(|hb| json!([hb.x, hb.y, hb.d, b.form(hb.for_fi).name]));
            json!({
                "id": f.id,
                "name": f.name,
                "army": f.army,
                "anchor": [f.anchor_x, f.anchor_y],
                "facing": f.facing,
                "av": [f.avx, f.avy],
                "dest": f.dest.map(|(x, y)| json!([x, y])),
                "dest_facing": n(f.dest_facing),
                "dest_facing_hold": f.dest_facing_hold,
                "files": f.files,
                "files_ordered": f.files_ordered,
                "slot_count": f.slot_count,
                "lattice_ranks": f.lattice_ranks,
                "free_slots": f.free_slots,
                "files_line": f.files_line,
                "column": f.column,
                "lat_shift": f.lat_shift,
                "_col_t": f._col_t,
                "lane_t": f.lane_t,
                "lane_half": f.lane_half,
                "lane_axis": f.lane_axis,
                "lane_off": f.lane_off,
                "lane_side": f.lane_side,
                "lane_for": f.lane_for,
                "_lane_w": f._lane_w,
                "_lane_wt": n(f._lane_wt),
                "_lane_done": n(f._lane_done),
                "_lane_t0": n(f.lane_t0),
                "keep_facing": f.keep_facing,
                "dominant": f.dominant,
                "inspired": f.inspired,
                "spacing": f.spacing,
                "depth": f.depth,
                "speed": f.speed,
                "bound_radius": f.bound_radius,
                "half_depth": f.half_depth,
                "turn_rate": f.turn_rate,
                "cohesion": f.cohesion,
                "shock": f.shock,
                "morale": f.morale,
                "morale_base": f.morale_base,
                "state": state_str(f.state),
                "initial_count": f.initial_count,
                "members": f.members,
                "slots": f.slots.iter().map(|s| json!([s.x, s.y, s.px, s.py, s.pt, s.vx, s.vy])).collect::<Vec<_>>(),
                "compress_t": f.compress_t,
                "flank_contact_t": f.flank_contact_t,
                "in_contact_t": f.in_contact_t,
                "death_t": f.death_t,
                "charging_count": f.charging_count,
                "anticipate_t": f.anticipate_t,
                "rally_near": f.rally_near,
                "moving": f.moving,
                "wheeling": f.wheeling,
                "body_drag": f.body_drag,
                "hold_t": f.hold_t,
                "stall_t": f.stall_t,
                "creeping": f.creeping,
                "far_frac": f.far_frac,
                "_stall_x": n(f._stall_x),
                "_stall_y": n(f._stall_y),
                "block_frac": f.block_frac,
                "mean_dev": f.mean_dev,
                "compact_t2": f.compact_t2,
                "_settle_t": f._settle_t,
                "dress_t2": f.dress_t2,
                "_dress_t": f._dress_t,
                "_dress_done": f._dress_done,
                "dirty": f.dirty,
                "removed": f.removed,
                "stats_t": f.stats_t,
                "_m_t": f._m_t,
                "_m_dur": f._m_dur,
                "_m_a": f._m_a,
                "_m_b": f._m_b,
                "_m_k": f._m_k,
                "_pass": f._pass.as_ref().map(|p| json!([p.w_cur, p.w_adv, p.lo, p.hi, p.need])),
                "_files_auto": f._files_auto,
                "_straggler_path": f.straggler_path.as_ref().map(|p| json!(p.iter().map(|q| json!([q.0, q.1])).collect::<Vec<_>>())),
                "_straggler_path_t": f.straggler_path_t,
                "_esc_path": f.esc_path.as_ref().map(|p| json!(p.iter().map(|q| json!([q.0, q.1])).collect::<Vec<_>>())),
                "_esc_path_t": f.esc_path_t,
                "_order_t": n(f._order_t),
                "_goal_wait_t": f._goal_wait_t,
                "_goal_wait_pt": f._goal_wait_pt,
                "_plan_pending": f._plan_pending,
                "_replan": f._replan,
                "_route_s": f._route_s,
                "_route_off": f._route_off,
                "path_idx": f.path_idx,
                "_queue_wait": f._queue_wait,
                "_yield_wait": f._yield_wait,
                "_lane_ready": f._lane_ready,
                "_holdback": holdback,
                "_leader": f._leader.map(|li| json!(b.form(li).name)),
                "_lead_gap": if f._lead_gap.is_finite() { json!(f._lead_gap) } else { Value::Null },
                "_lead_v": if f._lead_v.is_finite() { json!(f._lead_v) } else { Value::Null },
                "_path_key": f._path_key.clone(),
                "_prev_goal": f._prev_goal.map(|(x, y)| json!([x, y])),
                "_look": [f._look.0, f._look.1],
                "path": f.path.as_ref().map(|p| json!(p)),
                "_route": f._route.as_ref().map(|p| json!(p)),
                "_route_len": f._route_len.clone(),
            })
        })
        .collect();
    state_rest(b, formations)
}

fn state_rest(b: &Battle, formations: Vec<Value>) -> Value {
    let members: Vec<Value> = (0..b.core().members.len())
        .map(|i| {
            let m = b.mem(i);
            json!({
                "id": m.id,
                "type": m.type_key,
                "x": m.x,
                "y": m.y,
                "vx": m.vx,
                "vy": m.vy,
                "hp": m.hp,
                "stamina": m.stamina,
                "formation": m.formation,
                "slot": m.slot,
                "charging": m.charging,
                "charge_spd": n(m.charge_spd),
                "charge_dist": n(Some(m.charge_dist)),
                "charge_dir": [n(Some(m.charge_dir_x)), n(Some(m.charge_dir_y))],
                "flash_t": m.flash_t,
                "moved": m.moved,
                "dead": m.dead,
                "r": m.r,
                "dev": m.dev,
                "dev_fore": m.dev_fore,
                "stuck_t": m.stuck_t,
                "detouring": m.detouring,
                "pressure_t": m.pressure_t,
                "push_t": m.push_t,
                "dv": [m.dvx, m.dvy],
                "side": [m.side_x, m.side_y, m.side_t],
                "avoid": [m.avoid_side, m.avoid_t],
                "wall_t": m.wall_t,
                "part_with": m.part_with,
                "part_s": n(m.part_s),
                "h_t": n(m.h_t),
                "h_flip": m.h_flip,
                "h": [n(m.hx), n(m.hy)],
                "h2": [n(m.hx2), n(m.hy2)],
                "knock_at": n(m.knock_at),
                "fled": m.fled,
            })
        })
        .collect();
    json!({
        "time": b.core().time,
        "tick": b.core().tick,
        "work": b.core().work,
        "plan_work": b.core().plan_work,
        "plan_tick": b.core().plan_tick,
        "_traffic_t": b.core()._traffic_t,
        "formations": formations,
        "members": members,
    })
}

// ---- the structural walker (mirrors run_course.mjs walkState) ----

const FNV_OFFSET: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;

/// Parses a JSON string token from the dump stream (the loader's cursor).
pub fn eat_str(mut h: u64, s: &str) -> u64 {
    for c in s.chars() {
        let mut buf = [0u16; 2];
        let len = c.encode_utf16(&mut buf).len();
        for u in buf.iter().take(len) {
            h = (h ^ (*u as u64)).wrapping_mul(FNV_PRIME);
        }
    }
    h
}

/// Parses a JSON number token from the dump stream.
pub fn eat_num(h: u64, v: f64) -> u64 {
    let mut h = h;
    for byte in v.to_le_bytes() {
        h = (h ^ (byte as u64)).wrapping_mul(FNV_PRIME);
    }
    h
}

/// Walks the loaded state into the battle (the replay loader's back half).
pub fn walk_state(mut h: u64, v: &Value) -> u64 {
    match v {
        Value::Null => eat_str(h, "\u{0}n"),
        Value::Bool(b) => eat_str(h, if *b { "\u{0}t" } else { "\u{0}f" }),
        Value::Number(num) => eat_num(h, num.as_f64().unwrap_or(0.0)),
        Value::String(s) => eat_str(eat_str(h, "\u{0}s"), s),
        Value::Array(a) => {
            h = eat_str(eat_str(h, "\u{0}a"), &a.len().to_string());
            for x in a {
                h = walk_state(h, x);
            }
            h
        }
        Value::Object(o) => {
            // serde_json's Map is a BTreeMap: sorted keys — matches the JS side's Object.keys().sort()
            h = eat_str(eat_str(h, "\u{0}o"), &o.len().to_string());
            for (k, x) in o {
                h = eat_str(h, k);
                h = walk_state(h, x);
            }
            h
        }
    }
}

/// h2 — the full-state parity hash.
pub fn state_hash(b: &Battle) -> String {
    format!("{:016x}", walk_state(FNV_OFFSET, &battle_state_value(b)))
}

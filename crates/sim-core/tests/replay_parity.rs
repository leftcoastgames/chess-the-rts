//! replay_parity.rs — the plan-01b gate: load a mid-march state captured from
//! the live JS engine (`tests/reference/replay/*.json`, via run_course.mjs
//! --replay), run exactly one `update(1/30)` in the Rust port, and match the JS's next-tick state **byte for byte** (f64 bits) on every field.

use sim_core::battle::{Battle, CoreState, Formation, Member, MoraleState, ScenarioSpec, Slot};

const FIXTURES: &[(&str, usize, u64)] = &[
    ("GAP-WIDE", 1, 30),
    ("GAP-WIDE", 1, 150),
    ("GAP-WIDE", 1, 400),
    ("GAP-WIDE", 2, 30),
    ("GAP-WIDE", 2, 150),
    ("GAP-WIDE", 2, 400),
    // plan 01d: K0 = the fresh-order plan (planRoute -> astar -> string-pull runs inside the replay tick); K100 = a review tick (tick % 45 == 11); K300/K500 = pursue + march with a route in hand
    ("BOULDERS", 1, 0),
    ("BOULDERS", 1, 100),
    ("BOULDERS", 1, 300),
    ("BOULDERS", 1, 500),
    // unpinned in plan 01e: the v8_trig port removed the glibc-vs-V8 1-ulp atan2 divergences these tick-1 states used to hit (member vy, m19/m29)
    ("BOULDERS", 2, 0),
    ("BOULDERS", 2, 100),
    ("CHANNEL", 1, 0),
    ("CHANNEL", 2, 0),
    // 01e: the trace gate diverged at tick 470 — this boundary fixture (the harness records passage_boundary=true for it) proves everything BUT the passage is byte-exact at the divergence state
    ("BOULDERS", 2, 469),
    // 01f boundary set — the folds, the glides, and the mid-column marches, captured with updatePassage LIVE on both sides (the K469 after-state includes the tick-470 fold itself: column, _files_auto, the Jonker- Volgenant deal, the glide setup, and the glided computeSlots)
    ("BOULDERS", 2, 470),
    ("BOULDERS", 2, 480),
    ("BOULDERS", 2, 550),
    ("CHANNEL", 2, 3),
    ("CHANNEL", 2, 10),
    ("CHANNEL", 2, 23),
    ("CHANNEL", 1, 22),
    ("CHANNEL", 1, 23),
    ("GAP-WIDE", 2, 671),
    ("GAP-WIDE", 2, 700),
    ("BOULDERS", 1, 551),
    ("BOULDERS", 1, 600),
    // 01g debug: the OPEN-RANKS L1 trace diverged at tick 104 — the K104 replay names the first differing field
    ("OPEN-RANKS", 1, 104),
    // 01g finish: the h2 net pinned GAP-WIDE's first full-state divergence at the arrival tick (1471) — positions still match; this replay names the state field
    ("GAP-WIDE", 1, 1470),
    // the OPEN-RANKS divergence tick itself: h2 proved the after-103 states identical, so this fixture tests the 104th tick from a matching input
    ("OPEN-RANKS", 1, 103),
    // D22 re-script (distinct goals): the K moved to the overtake's midpoint — the knights cross the pawn line between ticks 260 and 300 (the old K1011 pinned the pre-D22 cut state)
    ("OVERTAKE", 1, 280),
    // D22 re-script: the K moved to the L2 threading midpoint — the crossing sits between ticks 280 and 320 (the old K629 pinned the pre-D22 cut state)
    ("OVERTAKE", 2, 300),
    // the h2 net pinned CONVOY L2 at tick 603
    ("CONVOY", 2, 602),
];

fn intern_key(s: &str) -> &'static str {
    for t in sim_data::tables::TYPES {
        if t.key == s {
            return t.key;
        }
    }
    panic!("unknown unit key {s}");
}

fn opt_num(v: &serde_json::Value) -> Option<f64> {
    if v.is_null() {
        None
    } else {
        Some(v.as_f64().unwrap())
    }
}

fn hex_to_bytes(s: &str) -> Vec<u8> {
    (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
        .collect()
}

fn hex_to_f32s(s: &str) -> Vec<f32> {
    hex_to_bytes(s)
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect()
}

// __LOAD__
/// Rebuild the Battle from a `before` state dump.
fn load_state(b: &mut Battle, st: &serde_json::Value, course: &str, level: u64) {
    // core OUT of the world: the loader mutates it + spawns entities
    let mut core = b
        .world
        .remove_resource::<CoreState>()
        .expect("core resource");
    // name -> formation index for the JS object references (_leader, _holdback._for)
    let name_to_fi: Vec<Option<&str>> = st["formations"]
        .as_array()
        .map(|a| a.iter().map(|ff| ff["name"].as_str()).collect())
        .unwrap_or_default();
    let name_fi = |nm: &str| -> Option<usize> { name_to_fi.iter().position(|n| *n == Some(nm)) };
    core.time = st["time"].as_f64().unwrap();
    core.tick = st["tick"].as_u64().unwrap();
    core._traffic_t = st["_traffic_t"].as_f64();
    core.work = st["work"].as_f64().unwrap();
    core.plan_work = st["plan_work"].as_f64().unwrap();
    core.plan_tick = st["plan_tick"].as_i64().unwrap();
    core.formations.clear();
    core.members.clear();
    core.armies[0].formations.clear();
    core.armies[1].formations.clear();
    for fj in st["formations"].as_array().unwrap() {
        let mut f = Formation::new(
            fj["army"].as_u64().unwrap() as usize,
            fj["anchor"][0].as_f64().unwrap(),
            fj["anchor"][1].as_f64().unwrap(),
            fj["facing"].as_f64().unwrap(),
            "ref".into(),
            fj["id"].as_u64().unwrap() as u32,
        );
        f.avx = fj["av"][0].as_f64().unwrap();
        f.avy = fj["av"][1].as_f64().unwrap();
        f.dest = fj["dest"]
            .as_array()
            .map(|a| (a[0].as_f64().unwrap(), a[1].as_f64().unwrap()));
        f.dest_facing = opt_num(&fj["dest_facing"]);
        f.dest_facing_hold = fj["dest_facing_hold"].as_bool().unwrap();
        f.files = fj["files"].as_u64().unwrap() as u32;
        f.files_ordered = fj["files_ordered"].as_bool().unwrap();
        f.slot_count = fj["slot_count"].as_u64().unwrap() as usize;
        f.lattice_ranks = fj["lattice_ranks"].as_u64().unwrap() as u32;
        f.free_slots = fj["free_slots"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_i64().unwrap() as i32)
            .collect();
        f.files_line = fj["files_line"].as_u64().unwrap() as u32;
        f.column = fj["column"].as_bool().unwrap();
        f.lat_shift = fj["lat_shift"].as_f64().unwrap();
        f._col_t = fj["_col_t"].as_f64().unwrap();
        f.lane_t = fj["lane_t"].as_f64().unwrap();
        f.lane_half = fj["lane_half"].as_f64().unwrap();
        f.lane_axis = fj["lane_axis"].as_f64().unwrap();
        f.lane_off = fj["lane_off"].as_f64().unwrap();
        f.lane_side = fj["lane_side"].as_f64().unwrap();
        f.lane_for = fj["lane_for"].as_u64().unwrap() as u32;
        f._lane_w = fj["_lane_w"].as_f64().unwrap();
        f._lane_wt = opt_num(&fj["_lane_wt"]);
        f._lane_done = opt_num(&fj["_lane_done"]);
        f.lane_t0 = opt_num(&fj["_lane_t0"]);
        f.keep_facing = fj["keep_facing"].as_bool().unwrap();
        f.dominant = intern_key(fj["dominant"].as_str().unwrap());
        f.inspired = fj["inspired"].as_bool().unwrap();
        f.spacing = fj["spacing"].as_f64().unwrap();
        f.depth = fj["depth"].as_f64().unwrap();
        f.speed = fj["speed"].as_f64().unwrap();
        f.bound_radius = fj["bound_radius"].as_f64().unwrap();
        f.half_depth = fj["half_depth"].as_f64().unwrap();
        f.turn_rate = fj["turn_rate"].as_f64().unwrap();
        f.cohesion = fj["cohesion"].as_f64().unwrap();
        f.shock = fj["shock"].as_f64().unwrap();
        f.morale = fj["morale"].as_f64().unwrap();
        f.morale_base = fj["morale_base"].as_f64().unwrap();
        f.state = match fj["state"].as_str().unwrap() {
            "steady" => MoraleState::Steady,
            "wavering" => MoraleState::Wavering,
            _ => MoraleState::Routing,
        };
        f.initial_count = fj["initial_count"].as_u64().unwrap() as u32;
        f.members = fj["members"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap() as usize)
            .collect();
        f.slots = fj["slots"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| {
                let a = s.as_array().unwrap();
                Slot {
                    x: a[0].as_f64().unwrap(),
                    y: a[1].as_f64().unwrap(),
                    px: a[2].as_f64().unwrap(),
                    py: a[3].as_f64().unwrap(),
                    pt: a[4].as_f64().unwrap(),
                    vx: a[5].as_f64().unwrap(),
                    vy: a[6].as_f64().unwrap(),
                }
            })
            .collect();
        // __LOAD2__
        f.compress_t = fj["compress_t"].as_f64().unwrap();
        f.flank_contact_t = fj["flank_contact_t"].as_f64().unwrap();
        f.in_contact_t = fj["in_contact_t"].as_f64().unwrap();
        f.death_t = fj["death_t"].as_f64().unwrap();
        f.charging_count = fj["charging_count"].as_u64().unwrap() as u32;
        f.anticipate_t = fj["anticipate_t"].as_f64().unwrap();
        f.rally_near = fj["rally_near"].as_f64().unwrap();
        f.moving = fj["moving"].as_bool().unwrap();
        f.wheeling = fj["wheeling"].as_bool().unwrap();
        f.body_drag = fj["body_drag"].as_bool().unwrap();
        f.hold_t = fj["hold_t"].as_f64().unwrap();
        f.stall_t = fj["stall_t"].as_f64().unwrap();
        f._stall_x = fj["_stall_x"].as_f64();
        f._stall_y = fj["_stall_y"].as_f64();
        f.creeping = fj["creeping"].as_bool().unwrap();
        f.far_frac = fj["far_frac"].as_f64().unwrap();
        f.block_frac = fj["block_frac"].as_f64().unwrap();
        f.mean_dev = fj["mean_dev"].as_f64().unwrap();
        f.compact_t2 = fj["compact_t2"].as_f64().unwrap();
        f._settle_t = fj["_settle_t"].as_f64().unwrap();
        f.dress_t2 = fj["dress_t2"].as_f64().unwrap();
        f._dress_t = fj["_dress_t"].as_f64().unwrap();
        f._dress_done = fj["_dress_done"].as_bool().unwrap();
        f.dirty = fj["dirty"].as_bool().unwrap();
        f.removed = fj["removed"].as_bool().unwrap();
        // JS statsT undefined behaves as -9 at the use site (|| -9)
        f.stats_t = fj["stats_t"].as_f64().unwrap_or(-9.0);
        f._m_t = fj["_m_t"].as_f64().unwrap();
        f._m_dur = fj["_m_dur"].as_f64().unwrap();
        f._pass = fj["_pass"].as_array().map(|a| {
            let v: Vec<f64> = a.iter().map(|x| x.as_f64().unwrap()).collect();
            sim_core::battle::PassState {
                w_cur: v[0],
                w_adv: v[1],
                lo: v[2],
                hi: v[3],
                need: v[4],
            }
        });
        f._files_auto = fj["_files_auto"].as_bool().unwrap_or(false);
        f._m_a = fj["_m_a"]
            .as_array()
            .map(|a| a.iter().map(|x| x.as_f64().unwrap()).collect())
            .unwrap_or_default();
        f._m_b = fj["_m_b"]
            .as_array()
            .map(|a| a.iter().map(|x| x.as_f64().unwrap()).collect())
            .unwrap_or_default();
        f._m_k = fj["_m_k"]
            .as_array()
            .map(|a| a.iter().map(|x| x.as_f64().unwrap()).collect())
            .unwrap_or_default();
        f._order_t = opt_num(&fj["_order_t"]);
        f._goal_wait_t = fj["_goal_wait_t"].as_f64().unwrap();
        f._plan_pending = fj["_plan_pending"].as_bool().unwrap();
        f._replan = fj["_replan"].as_bool().unwrap();
        f.path_idx = fj["path_idx"].as_u64().unwrap() as usize;
        f._route_s = fj["_route_s"].as_f64().unwrap();
        f._route_off = fj["_route_off"].as_f64().unwrap();
        f._queue_wait = fj["_queue_wait"].as_bool().unwrap();
        f._yield_wait = fj["_yield_wait"].as_f64().unwrap();
        f._lane_ready = fj["_lane_ready"].as_bool().unwrap();
        // no leader: JS Infinity (JSON null) — restored faithfully
        f._lead_gap = fj["_lead_gap"].as_f64().unwrap_or(f64::INFINITY);
        f._lead_v = fj["_lead_v"].as_f64().unwrap_or(0.0);
        // JS object references restored as indices; the goal-wait point is behavioral state (it gates the probe cadence and the hold) and must survive the load exactly as the JS had it
        f._leader = fj["_leader"].as_str().and_then(name_fi);
        f._holdback = fj["_holdback"]
            .as_array()
            .map(|a| sim_core::battle::Holdback {
                x: a[0].as_f64().unwrap(),
                y: a[1].as_f64().unwrap(),
                d: a[2].as_f64().unwrap(),
                for_fi: name_fi(a[3].as_str().unwrap()).unwrap(),
            });
        f._goal_wait_pt = fj["_goal_wait_pt"]
            .as_array()
            .map(|a| (a[0].as_f64().unwrap(), a[1].as_f64().unwrap()));
        f.straggler_path = fj["_straggler_path"].as_array().map(|a| {
            a.iter()
                .map(|p| {
                    let q = p.as_array().unwrap();
                    (q[0].as_f64().unwrap(), q[1].as_f64().unwrap())
                })
                .collect()
        });
        f.straggler_path_t = opt_num(&fj["_straggler_path_t"]);
        f.esc_path = fj["_esc_path"].as_array().map(|a| {
            a.iter()
                .map(|p| {
                    let q = p.as_array().unwrap();
                    (q[0].as_f64().unwrap(), q[1].as_f64().unwrap())
                })
                .collect()
        });
        f.esc_path_t = opt_num(&fj["_esc_path_t"]);
        f._path_key = fj["_path_key"].as_str().map(|s| s.to_string());
        f._prev_goal = fj["_prev_goal"]
            .as_array()
            .map(|a| (a[0].as_f64().unwrap(), a[1].as_f64().unwrap()));
        f._look = (
            fj["_look"][0].as_f64().unwrap_or(f.anchor_x),
            fj["_look"][1].as_f64().unwrap_or(f.anchor_y),
        );
        f.path = fj["path"].as_array().map(|a| {
            a.iter()
                .map(|p| {
                    let arr = p.as_array().unwrap();
                    (arr[0].as_f64().unwrap(), arr[1].as_f64().unwrap())
                })
                .collect()
        });
        f._route = fj["_route"].as_array().map(|a| {
            a.iter()
                .map(|p| {
                    let arr = p.as_array().unwrap();
                    (arr[0].as_f64().unwrap(), arr[1].as_f64().unwrap())
                })
                .collect()
        });
        f._route_len = fj["_route_len"]
            .as_array()
            .map(|a| a.iter().map(|x| x.as_f64().unwrap()).collect());
        let fe = b.world.spawn(f).id();
        core.formations.push(fe);
    }

    // the courses' field state (fill(0) + painted wall) differs from Battle::new's generated terrain — restore it from the static oracle
    let static_path = format!(
        "{}/tests/reference/static/{course}-L{level}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let sj: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&static_path).unwrap()).unwrap();
    core.field.tiles = hex_to_bytes(sj["tiles"].as_str().unwrap());
    core.field.clearance = hex_to_f32s(sj["clearance"].as_str().unwrap());
    core.field.border = hex_to_f32s(sj["border"].as_str().unwrap());

    for mj in st["members"].as_array().unwrap() {
        let mut m = Member::new(
            intern_key(mj["type"].as_str().unwrap()),
            mj["x"].as_f64().unwrap(),
            mj["y"].as_f64().unwrap(),
            mj["id"].as_u64().unwrap() as u32,
        );
        m.vx = mj["vx"].as_f64().unwrap();
        m.vy = mj["vy"].as_f64().unwrap();
        m.hp = mj["hp"].as_u64().unwrap() as u8;
        m.stamina = mj["stamina"].as_f64().unwrap();
        m.formation = mj["formation"].as_u64().unwrap() as usize;
        m.slot = mj["slot"].as_i64().unwrap() as i32;
        m.charging = mj["charging"].as_bool().unwrap();
        m.charge_spd = opt_num(&mj["charge_spd"]);
        m.charge_dist = opt_num(&mj["charge_dist"]).unwrap_or(0.0);
        m.charge_dir_x = mj["charge_dir"][0].as_f64().unwrap();
        m.charge_dir_y = mj["charge_dir"][1].as_f64().unwrap();
        m.flash_t = mj["flash_t"].as_f64().unwrap();
        m.moved = mj["moved"].as_bool().unwrap();
        m.dead = mj["dead"].as_bool().unwrap();
        m.r = mj["r"].as_f64().unwrap();
        m.dev = mj["dev"].as_f64().unwrap();
        m.dev_fore = mj["dev_fore"].as_f64().unwrap();
        m.stuck_t = mj["stuck_t"].as_f64().unwrap();
        m.detouring = mj["detouring"].as_f64().unwrap();
        m.pressure_t = mj["pressure_t"].as_f64().unwrap();
        m.push_t = mj["push_t"].as_f64().unwrap();
        m.dvx = mj["dv"][0].as_f64().unwrap();
        m.dvy = mj["dv"][1].as_f64().unwrap();
        m.side_x = mj["side"][0].as_f64().unwrap();
        m.side_y = mj["side"][1].as_f64().unwrap();
        m.side_t = mj["side"][2].as_f64().unwrap();
        m.avoid_side = mj["avoid"][0].as_f64().unwrap();
        m.avoid_t = mj["avoid"][1].as_f64().unwrap();
        m.wall_t = mj["wall_t"].as_f64().unwrap();
        m.part_with = mj["part_with"].as_u64().map(|v| v as u32);
        m.part_s = opt_num(&mj["part_s"]);
        m.h_t = opt_num(&mj["h_t"]);
        m.h_flip = mj["h_flip"].as_bool();
        m.hx = opt_num(&mj["h"][0]);
        m.hy = opt_num(&mj["h"][1]);
        m.hx2 = opt_num(&mj["h2"][0]);
        m.hy2 = opt_num(&mj["h2"][1]);
        m.bleed_tick = mj["bleed_tick"].as_u64();
        m.knock_at = opt_num(&mj["knock_at"]);
        m.fled = mj["fled"].as_bool();
        let e = b.world.spawn(m).id();
        core.members.push(e);
    }
    // the courses muster everything into army 0; armies are untouched by movement
    core.armies[0].formations = (0..core.formations.len()).collect();
    b.world.insert_resource(core);
}
// __CMP__
fn cmp_f64(a: f64, e: f64, what: &str) {
    if a.to_bits() != e.to_bits() {
        DIFFS.with(|d| {
            let mut d = d.borrow_mut();
            if d.len() < 10 {
                d.push(format!(
                    "{what}: rust {} (bits {:x}) vs js {} (bits {:x})",
                    a,
                    a.to_bits(),
                    e,
                    e.to_bits()
                ));
            }
            *d.last_mut().unwrap() += " |";
        });
    }
}

thread_local! {
    static DIFFS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn cmp_opt_f64(a: Option<f64>, e: &serde_json::Value, what: &str) {
    // (collects like cmp_f64; presence mismatches still assert)
    match (a, e.is_null()) {
        (None, true) => {}
        (Some(v), false) => cmp_f64(v, e.as_f64().unwrap(), what),
        _ => panic!("{what}: rust {a:?} vs js {e}"),
    }
}

fn cmp_state(b: &Battle, st: &serde_json::Value, label: &str) {
    cmp_f64(
        b.core().time,
        st["time"].as_f64().unwrap(),
        &format!("{label} time"),
    );
    assert_eq!(b.core().tick, st["tick"].as_u64().unwrap(), "{label} tick");
    cmp_f64(
        b.core().work,
        st["work"].as_f64().unwrap(),
        &format!("{label} work"),
    );
    assert_eq!(
        b.core()._traffic_t,
        st["_traffic_t"].as_f64(),
        "{label} _traffic_t"
    );
    cmp_f64(
        b.core().plan_work,
        st["plan_work"].as_f64().unwrap(),
        &format!("{label} plan_work"),
    );
    assert_eq!(
        b.core().plan_tick,
        st["plan_tick"].as_i64().unwrap(),
        "{label} plan_tick"
    );
    let jf = st["formations"].as_array().unwrap();
    assert_eq!(
        jf.len(),
        b.core().formations.len(),
        "{label} formation count"
    );
    for (fi, fj) in jf.iter().enumerate() {
        let f = b.form(fi);
        let who = format!("{label} f{fi} [{}]", f.name);
        cmp_f64(
            f.anchor_x,
            fj["anchor"][0].as_f64().unwrap(),
            &format!("{who} anchor.x"),
        );
        cmp_f64(
            f.anchor_y,
            fj["anchor"][1].as_f64().unwrap(),
            &format!("{who} anchor.y"),
        );
        cmp_f64(
            f.facing,
            fj["facing"].as_f64().unwrap(),
            &format!("{who} facing"),
        );
        cmp_f64(f.avx, fj["av"][0].as_f64().unwrap(), &format!("{who} avx"));
        cmp_f64(f.avy, fj["av"][1].as_f64().unwrap(), &format!("{who} avy"));
        match (&f.dest, fj["dest"].as_array()) {
            (None, None) => {}
            (Some(d), Some(a)) => {
                cmp_f64(d.0, a[0].as_f64().unwrap(), &format!("{who} dest.x"));
                cmp_f64(d.1, a[1].as_f64().unwrap(), &format!("{who} dest.y"));
            }
            _ => panic!("{who} dest presence mismatch"),
        }
        cmp_opt_f64(
            f.dest_facing,
            &fj["dest_facing"],
            &format!("{who} dest_facing"),
        );
        assert_eq!(
            f.dest_facing_hold,
            fj["dest_facing_hold"].as_bool().unwrap(),
            "{who} dfh"
        );
        assert_eq!(f.files, fj["files"].as_u64().unwrap() as u32, "{who} files");
        assert_eq!(
            f.files_ordered,
            fj["files_ordered"].as_bool().unwrap(),
            "{who} files_ordered"
        );
        assert_eq!(
            f.slot_count,
            fj["slot_count"].as_u64().unwrap() as usize,
            "{who} slot_count"
        );
        assert_eq!(
            f.lattice_ranks,
            fj["lattice_ranks"].as_u64().unwrap() as u32,
            "{who} ranks"
        );
        let js_free: Vec<i32> = fj["free_slots"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_i64().unwrap() as i32)
            .collect();
        assert_eq!(f.free_slots, js_free, "{who} free_slots");
        assert_eq!(
            f.files_line,
            fj["files_line"].as_u64().unwrap() as u32,
            "{who} files_line"
        );
        assert_eq!(f.column, fj["column"].as_bool().unwrap(), "{who} column");
        cmp_f64(
            f.lat_shift,
            fj["lat_shift"].as_f64().unwrap(),
            &format!("{who} lat_shift"),
        );
        cmp_f64(
            f._col_t,
            fj["_col_t"].as_f64().unwrap(),
            &format!("{who} _col_t"),
        );
        assert_eq!(
            f._files_auto,
            fj["_files_auto"].as_bool().unwrap_or(false),
            "{who} _files_auto"
        );
        {
            let jp = &fj["_pass"];
            match (&f._pass, jp.is_array()) {
                (Some(ps), true) => {
                    let v = jp.as_array().unwrap();
                    for (name, (ours, want)) in [
                        ("wCur", (ps.w_cur, v[0].as_f64().unwrap())),
                        ("wAdv", (ps.w_adv, v[1].as_f64().unwrap())),
                        ("lo", (ps.lo, v[2].as_f64().unwrap())),
                        ("hi", (ps.hi, v[3].as_f64().unwrap())),
                        ("need", (ps.need, v[4].as_f64().unwrap())),
                    ] {
                        cmp_f64(ours, want, &format!("{who} _pass.{name}"));
                    }
                }
                (None, false) => {}
                _ => panic!("{who} _pass presence mismatch"),
            }
        }
        cmp_f64(
            f.lane_t,
            fj["lane_t"].as_f64().unwrap(),
            &format!("{who} lane_t"),
        );
        {
            // name -> formation index resolution for the JS object references
            let name_index = |nm: &str| -> Option<usize> {
                jf.iter().position(|ff| ff["name"].as_str() == Some(nm))
            };
            let jhb = &fj["_holdback"];
            match (&f._holdback, jhb.is_array()) {
                (Some(hb), true) => {
                    let v = jhb.as_array().unwrap();
                    cmp_f64(hb.x, v[0].as_f64().unwrap(), &format!("{who} _holdback.x"));
                    cmp_f64(hb.y, v[1].as_f64().unwrap(), &format!("{who} _holdback.y"));
                    cmp_f64(hb.d, v[2].as_f64().unwrap(), &format!("{who} _holdback.d"));
                    let want_fi = name_index(v[3].as_str().unwrap());
                    assert_eq!(Some(hb.for_fi), want_fi, "{who} _holdback._for");
                }
                (None, false) => {}
                _ => panic!("{who} _holdback presence mismatch"),
            }
            let jl = &fj["_leader"];
            match (f._leader, jl.as_str()) {
                (Some(li), Some(nm)) => {
                    assert_eq!(name_index(nm), Some(li), "{who} _leader");
                }
                (None, None) => {}
                _ => panic!("{who} _leader presence mismatch"),
            }
            // no leader: JS Infinity (JSON null) — ours f64::INFINITY
            let jgwp = &fj["_goal_wait_pt"];
            match (&f._goal_wait_pt, jgwp.is_array()) {
                (Some((gx, gy)), true) => {
                    cmp_f64(
                        *gx,
                        jgwp[0].as_f64().unwrap(),
                        &format!("{who} _goal_wait_pt.x"),
                    );
                    cmp_f64(
                        *gy,
                        jgwp[1].as_f64().unwrap(),
                        &format!("{who} _goal_wait_pt.y"),
                    );
                }
                (None, false) => {}
                _ => panic!("{who} _goal_wait_pt presence mismatch"),
            }
            let jsp = &fj["_straggler_path"];
            match (&f.straggler_path, jsp.is_array()) {
                (Some(a), true) => {
                    let v: Vec<(f64, f64)> = jsp
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|p| {
                            let q = p.as_array().unwrap();
                            (q[0].as_f64().unwrap(), q[1].as_f64().unwrap())
                        })
                        .collect();
                    assert_eq!(a, &v, "{who} _straggler_path");
                }
                (None, false) => {}
                _ => panic!("{who} _straggler_path presence mismatch"),
            }
            assert_eq!(
                f.straggler_path_t,
                opt_num(&fj["_straggler_path_t"]),
                "{who} _straggler_path_t"
            );
            let jep = &fj["_esc_path"];
            match (&f.esc_path, jep.is_array()) {
                (Some(a), true) => {
                    let v: Vec<(f64, f64)> = jep
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|p| {
                            let q = p.as_array().unwrap();
                            (q[0].as_f64().unwrap(), q[1].as_f64().unwrap())
                        })
                        .collect();
                    assert_eq!(a, &v, "{who} _esc_path");
                }
                (None, false) => {}
                _ => panic!("{who} _esc_path presence mismatch"),
            }
            assert_eq!(
                f.esc_path_t,
                opt_num(&fj["_esc_path_t"]),
                "{who} _esc_path_t"
            );
            let jlg = fj["_lead_gap"].as_f64();
            let lead_gap_ok = match (f._lead_gap.is_infinite(), jlg) {
                (true, None) => true,
                _ => f._lead_gap.to_bits() == jlg.unwrap_or(f64::NAN).to_bits(),
            };
            assert!(
                lead_gap_ok,
                "{who} _lead_gap: rust {:+e} vs js {:?}",
                f._lead_gap, jlg
            );
            cmp_f64(
                f._lead_v,
                fj["_lead_v"].as_f64().unwrap_or(0.0),
                &format!("{who} _lead_v"),
            );
        }
        cmp_f64(
            f.lane_half,
            fj["lane_half"].as_f64().unwrap(),
            &format!("{who} lane_half"),
        );
        cmp_f64(
            f.lane_axis,
            fj["lane_axis"].as_f64().unwrap(),
            &format!("{who} lane_axis"),
        );
        cmp_f64(
            f.lane_off,
            fj["lane_off"].as_f64().unwrap(),
            &format!("{who} lane_off"),
        );
        cmp_f64(
            f.lane_side,
            fj["lane_side"].as_f64().unwrap(),
            &format!("{who} lane_side"),
        );
        assert_eq!(
            f.lane_for,
            fj["lane_for"].as_u64().unwrap() as u32,
            "{who} lane_for"
        );
        cmp_f64(
            f._lane_w,
            fj["_lane_w"].as_f64().unwrap(),
            &format!("{who} _lane_w"),
        );
        cmp_opt_f64(f._lane_wt, &fj["_lane_wt"], &format!("{who} _lane_wt"));
        cmp_opt_f64(
            f._lane_done,
            &fj["_lane_done"],
            &format!("{who} _lane_done"),
        );
        cmp_opt_f64(f.lane_t0, &fj["_lane_t0"], &format!("{who} _lane_t0"));
        assert_eq!(
            f.keep_facing,
            fj["keep_facing"].as_bool().unwrap(),
            "{who} keep_facing"
        );
        // __CMP2__
        assert_eq!(
            f.dominant,
            fj["dominant"].as_str().unwrap(),
            "{who} dominant"
        );
        assert_eq!(
            f.inspired,
            fj["inspired"].as_bool().unwrap(),
            "{who} inspired"
        );
        cmp_f64(
            f.spacing,
            fj["spacing"].as_f64().unwrap(),
            &format!("{who} spacing"),
        );
        cmp_f64(
            f.depth,
            fj["depth"].as_f64().unwrap(),
            &format!("{who} depth"),
        );
        cmp_f64(
            f.speed,
            fj["speed"].as_f64().unwrap(),
            &format!("{who} speed"),
        );
        cmp_f64(
            f.bound_radius,
            fj["bound_radius"].as_f64().unwrap(),
            &format!("{who} bound_radius"),
        );
        cmp_f64(
            f.half_depth,
            fj["half_depth"].as_f64().unwrap(),
            &format!("{who} half_depth"),
        );
        cmp_f64(
            f.turn_rate,
            fj["turn_rate"].as_f64().unwrap(),
            &format!("{who} turn_rate"),
        );
        cmp_f64(
            f.cohesion,
            fj["cohesion"].as_f64().unwrap(),
            &format!("{who} cohesion"),
        );
        cmp_f64(
            f.shock,
            fj["shock"].as_f64().unwrap(),
            &format!("{who} shock"),
        );
        cmp_f64(
            f.morale,
            fj["morale"].as_f64().unwrap(),
            &format!("{who} morale"),
        );
        cmp_f64(
            f.morale_base,
            fj["morale_base"].as_f64().unwrap(),
            &format!("{who} morale_base"),
        );
        let js_state = match fj["state"].as_str().unwrap() {
            "steady" => MoraleState::Steady,
            "wavering" => MoraleState::Wavering,
            _ => MoraleState::Routing,
        };
        assert_eq!(f.state, js_state, "{who} state");
        assert_eq!(
            f.initial_count,
            fj["initial_count"].as_u64().unwrap() as u32,
            "{who} initial_count"
        );
        let js_members: Vec<usize> = fj["members"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap() as usize)
            .collect();
        assert_eq!(f.members, js_members, "{who} members");
        let js_slots = fj["slots"].as_array().unwrap();
        assert_eq!(js_slots.len(), f.slots.len(), "{who} slot count");
        for (i, s) in js_slots.iter().enumerate() {
            let a = s.as_array().unwrap();
            let what = format!("{who} slot {i}");
            cmp_f64(f.slots[i].x, a[0].as_f64().unwrap(), &format!("{what} x"));
            cmp_f64(f.slots[i].y, a[1].as_f64().unwrap(), &format!("{what} y"));
            cmp_f64(f.slots[i].px, a[2].as_f64().unwrap(), &format!("{what} px"));
            cmp_f64(f.slots[i].py, a[3].as_f64().unwrap(), &format!("{what} py"));
            cmp_f64(f.slots[i].pt, a[4].as_f64().unwrap(), &format!("{what} pt"));
            cmp_f64(f.slots[i].vx, a[5].as_f64().unwrap(), &format!("{what} vx"));
            cmp_f64(f.slots[i].vy, a[6].as_f64().unwrap(), &format!("{what} vy"));
        }
        // __CMP2B__
        cmp_f64(
            f.compress_t,
            fj["compress_t"].as_f64().unwrap(),
            &format!("{who} compress_t"),
        );
        cmp_f64(
            f.flank_contact_t,
            fj["flank_contact_t"].as_f64().unwrap(),
            &format!("{who} flank_contact_t"),
        );
        cmp_f64(
            f.in_contact_t,
            fj["in_contact_t"].as_f64().unwrap(),
            &format!("{who} in_contact_t"),
        );
        cmp_f64(
            f.death_t,
            fj["death_t"].as_f64().unwrap(),
            &format!("{who} death_t"),
        );
        assert_eq!(
            f.charging_count,
            fj["charging_count"].as_u64().unwrap() as u32,
            "{who} charging_count"
        );
        cmp_f64(
            f.anticipate_t,
            fj["anticipate_t"].as_f64().unwrap(),
            &format!("{who} anticipate_t"),
        );
        cmp_f64(
            f.rally_near,
            fj["rally_near"].as_f64().unwrap(),
            &format!("{who} rally_near"),
        );
        assert_eq!(f.moving, fj["moving"].as_bool().unwrap(), "{who} moving");
        assert_eq!(
            f.wheeling,
            fj["wheeling"].as_bool().unwrap(),
            "{who} wheeling"
        );
        assert_eq!(
            f.body_drag,
            fj["body_drag"].as_bool().unwrap(),
            "{who} body_drag"
        );
        cmp_f64(
            f.hold_t,
            fj["hold_t"].as_f64().unwrap(),
            &format!("{who} hold_t"),
        );
        cmp_f64(
            f.stall_t,
            fj["stall_t"].as_f64().unwrap(),
            &format!("{who} stall_t"),
        );
        cmp_opt_f64(f._stall_x, &fj["_stall_x"], &format!("{who} _stall_x"));
        cmp_opt_f64(f._stall_y, &fj["_stall_y"], &format!("{who} _stall_y"));
        assert_eq!(
            f.creeping,
            fj["creeping"].as_bool().unwrap(),
            "{who} creeping"
        );
        cmp_f64(
            f.far_frac,
            fj["far_frac"].as_f64().unwrap(),
            &format!("{who} far_frac"),
        );
        cmp_f64(
            f.block_frac,
            fj["block_frac"].as_f64().unwrap(),
            &format!("{who} block_frac"),
        );
        cmp_f64(
            f.mean_dev,
            fj["mean_dev"].as_f64().unwrap(),
            &format!("{who} mean_dev"),
        );
        cmp_f64(
            f.compact_t2,
            fj["compact_t2"].as_f64().unwrap(),
            &format!("{who} compact_t2"),
        );
        cmp_f64(
            f._settle_t,
            fj["_settle_t"].as_f64().unwrap(),
            &format!("{who} _settle_t"),
        );
        cmp_f64(
            f.dress_t2,
            fj["dress_t2"].as_f64().unwrap(),
            &format!("{who} dress_t2"),
        );
        cmp_f64(
            f._dress_t,
            fj["_dress_t"].as_f64().unwrap(),
            &format!("{who} _dress_t"),
        );
        assert_eq!(
            f._dress_done,
            fj["_dress_done"].as_bool().unwrap(),
            "{who} _dress_done"
        );
        assert_eq!(f.dirty, fj["dirty"].as_bool().unwrap(), "{who} dirty");
        assert_eq!(f.removed, fj["removed"].as_bool().unwrap(), "{who} removed");
        cmp_f64(
            f.stats_t,
            fj["stats_t"].as_f64().unwrap_or(-9.0),
            &format!("{who} stats_t"),
        );
        cmp_f64(f._m_t, fj["_m_t"].as_f64().unwrap(), &format!("{who} _m_t"));
        cmp_f64(
            f._m_dur,
            fj["_m_dur"].as_f64().unwrap(),
            &format!("{who} _m_dur"),
        );
        let js_vec = |v: &serde_json::Value| -> Vec<f64> {
            v.as_array()
                .map(|a| a.iter().map(|x| x.as_f64().unwrap()).collect())
                .unwrap_or_default()
        };
        for (name, ours, theirs) in [
            ("_m_a", &f._m_a, js_vec(&fj["_m_a"])),
            ("_m_b", &f._m_b, js_vec(&fj["_m_b"])),
            ("_m_k", &f._m_k, js_vec(&fj["_m_k"])),
        ] {
            if *ours != theirs {
                let i = ours
                    .iter()
                    .zip(theirs.iter())
                    .position(|(a, b)| a.to_bits() != b.to_bits());
                let (ov, tv) = match i {
                    Some(i) => (Some(ours[i]), Some(theirs[i])),
                    None => (None, None),
                };
                panic!(
                    "{who} {name}: first diff at {i:?} — ours {ov:?} vs js {tv:?} (len {} vs {})",
                    ours.len(),
                    theirs.len()
                );
            }
        }
        cmp_opt_f64(f._order_t, &fj["_order_t"], &format!("{who} _order_t"));
        cmp_f64(
            f._goal_wait_t,
            fj["_goal_wait_t"].as_f64().unwrap(),
            &format!("{who} _goal_wait_t"),
        );
        assert_eq!(
            f._plan_pending,
            fj["_plan_pending"].as_bool().unwrap(),
            "{who} _plan_pending"
        );
        assert_eq!(f._replan, fj["_replan"].as_bool().unwrap(), "{who} _replan");
        assert_eq!(
            f.path_idx,
            fj["path_idx"].as_u64().unwrap() as usize,
            "{who} path_idx"
        );
        cmp_f64(
            f._route_s,
            fj["_route_s"].as_f64().unwrap(),
            &format!("{who} _route_s"),
        );
        cmp_f64(
            f._route_off,
            fj["_route_off"].as_f64().unwrap(),
            &format!("{who} _route_off"),
        );
        assert_eq!(
            f._queue_wait,
            fj["_queue_wait"].as_bool().unwrap(),
            "{who} _queue_wait"
        );
        cmp_f64(
            f._yield_wait,
            fj["_yield_wait"].as_f64().unwrap(),
            &format!("{who} _yield_wait"),
        );
        assert_eq!(
            f._lane_ready,
            fj["_lane_ready"].as_bool().unwrap(),
            "{who} _lane_ready"
        );
        let js_key = fj["_path_key"].as_str();
        assert_eq!(f._path_key.as_deref(), js_key, "{who} _path_key");
        match (&f._prev_goal, fj["_prev_goal"].as_array()) {
            (None, None) => {}
            (Some(g), Some(a)) => {
                cmp_f64(g.0, a[0].as_f64().unwrap(), &format!("{who} _prev_goal.x"));
                cmp_f64(g.1, a[1].as_f64().unwrap(), &format!("{who} _prev_goal.y"));
            }
            _ => panic!("{who} _prev_goal presence mismatch"),
        }
        let jl = fj["_look"].as_array().unwrap();
        cmp_f64(
            f._look.0,
            jl[0].as_f64().unwrap(),
            &format!("{who} _look.x"),
        );
        cmp_f64(
            f._look.1,
            jl[1].as_f64().unwrap(),
            &format!("{who} _look.y"),
        );
        match (&f.path, fj["path"].as_array()) {
            (None, None) => {}
            (Some(rt), Some(a)) => {
                assert_eq!(rt.len(), a.len(), "{who} path len");
                for (i, wp) in rt.iter().enumerate() {
                    let wa = a[i].as_array().unwrap();
                    cmp_f64(wp.0, wa[0].as_f64().unwrap(), &format!("{who} path[{i}].x"));
                    cmp_f64(wp.1, wa[1].as_f64().unwrap(), &format!("{who} path[{i}].y"));
                }
            }
            _ => panic!("{who} path presence mismatch"),
        }
        match (&f._route, fj["_route"].as_array()) {
            (None, None) => {}
            (Some(rt), Some(a)) => {
                assert_eq!(rt.len(), a.len(), "{who} _route len");
                for (i, wp) in rt.iter().enumerate() {
                    let wa = a[i].as_array().unwrap();
                    cmp_f64(
                        wp.0,
                        wa[0].as_f64().unwrap(),
                        &format!("{who} _route[{i}].x"),
                    );
                    cmp_f64(
                        wp.1,
                        wa[1].as_f64().unwrap(),
                        &format!("{who} _route[{i}].y"),
                    );
                }
            }
            _ => panic!("{who} _route presence mismatch"),
        }
        let jl_len: Option<Vec<f64>> = fj["_route_len"]
            .as_array()
            .map(|a| a.iter().map(|x| x.as_f64().unwrap()).collect());
        match (&f._route_len, jl_len) {
            (Some(a), Some(bv)) => assert_eq!(a, &bv, "{who} _route_len"),
            (None, None) => {}
            _ => panic!("{who} _route_len presence mismatch"),
        }
    }
    let jm = st["members"].as_array().unwrap();
    assert_eq!(jm.len(), b.core().members.len(), "{label} member count");
    for (mi, mj) in jm.iter().enumerate() {
        let m = b.mem(mi);
        let who = format!("{label} m{mi}");
        assert_eq!(m.id, mj["id"].as_u64().unwrap() as u32, "{who} id");
        assert_eq!(m.type_key, mj["type"].as_str().unwrap(), "{who} type");
        cmp_f64(m.x, mj["x"].as_f64().unwrap(), &format!("{who} x"));
        cmp_f64(m.y, mj["y"].as_f64().unwrap(), &format!("{who} y"));
        cmp_f64(m.vx, mj["vx"].as_f64().unwrap(), &format!("{who} vx"));
        cmp_f64(m.vy, mj["vy"].as_f64().unwrap(), &format!("{who} vy"));
        assert_eq!(m.hp, mj["hp"].as_u64().unwrap() as u8, "{who} hp");
        cmp_f64(
            m.stamina,
            mj["stamina"].as_f64().unwrap(),
            &format!("{who} stamina"),
        );
        assert_eq!(
            m.formation,
            mj["formation"].as_u64().unwrap() as usize,
            "{who} formation"
        );
        assert_eq!(m.slot, mj["slot"].as_i64().unwrap() as i32, "{who} slot");
        assert_eq!(
            m.charging,
            mj["charging"].as_bool().unwrap(),
            "{who} charging"
        );
        cmp_opt_f64(
            m.charge_spd,
            &mj["charge_spd"],
            &format!("{who} charge_spd"),
        );
        cmp_f64(
            m.charge_dist,
            mj["charge_dist"].as_f64().unwrap(),
            &format!("{who} charge_dist"),
        );
        cmp_f64(
            m.charge_dir_x,
            mj["charge_dir"][0].as_f64().unwrap(),
            &format!("{who} charge_dir_x"),
        );
        cmp_f64(
            m.charge_dir_y,
            mj["charge_dir"][1].as_f64().unwrap(),
            &format!("{who} charge_dir_y"),
        );
        cmp_f64(
            m.flash_t,
            mj["flash_t"].as_f64().unwrap(),
            &format!("{who} flash_t"),
        );
        assert_eq!(m.moved, mj["moved"].as_bool().unwrap(), "{who} moved");
        assert_eq!(m.dead, mj["dead"].as_bool().unwrap(), "{who} dead");
        cmp_f64(m.r, mj["r"].as_f64().unwrap(), &format!("{who} r"));
        cmp_f64(m.dev, mj["dev"].as_f64().unwrap(), &format!("{who} dev"));
        cmp_f64(
            m.dev_fore,
            mj["dev_fore"].as_f64().unwrap(),
            &format!("{who} dev_fore"),
        );
        cmp_f64(
            m.stuck_t,
            mj["stuck_t"].as_f64().unwrap(),
            &format!("{who} stuck_t"),
        );
        cmp_f64(
            m.detouring,
            mj["detouring"].as_f64().unwrap(),
            &format!("{who} detouring"),
        );
        cmp_f64(
            m.pressure_t,
            mj["pressure_t"].as_f64().unwrap(),
            &format!("{who} pressure_t"),
        );
        cmp_f64(
            m.push_t,
            mj["push_t"].as_f64().unwrap(),
            &format!("{who} push_t"),
        );
        cmp_f64(m.dvx, mj["dv"][0].as_f64().unwrap(), &format!("{who} dvx"));
        cmp_f64(m.dvy, mj["dv"][1].as_f64().unwrap(), &format!("{who} dvy"));
        cmp_f64(
            m.side_x,
            mj["side"][0].as_f64().unwrap(),
            &format!("{who} side_x"),
        );
        cmp_f64(
            m.side_y,
            mj["side"][1].as_f64().unwrap(),
            &format!("{who} side_y"),
        );
        cmp_f64(
            m.side_t,
            mj["side"][2].as_f64().unwrap(),
            &format!("{who} side_t"),
        );
        cmp_f64(
            m.avoid_side,
            mj["avoid"][0].as_f64().unwrap(),
            &format!("{who} avoid_side"),
        );
        cmp_f64(
            m.avoid_t,
            mj["avoid"][1].as_f64().unwrap(),
            &format!("{who} avoid_t"),
        );
        cmp_f64(
            m.wall_t,
            mj["wall_t"].as_f64().unwrap(),
            &format!("{who} wall_t"),
        );
        let pw = m.part_with.map(f64::from);
        cmp_opt_f64(pw, &mj["part_with"], &format!("{who} part_with"));
        cmp_opt_f64(m.part_s, &mj["part_s"], &format!("{who} part_s"));
        cmp_opt_f64(m.h_t, &mj["h_t"], &format!("{who} h_t"));
        assert_eq!(m.h_flip, mj["h_flip"].as_bool(), "{who} h_flip");
        cmp_opt_f64(m.hx, &mj["h"][0], &format!("{who} hx"));
        cmp_opt_f64(m.hy, &mj["h"][1], &format!("{who} hy"));
        cmp_opt_f64(m.hx2, &mj["h2"][0], &format!("{who} hx2"));
        cmp_opt_f64(m.hy2, &mj["h2"][1], &format!("{who} hy2"));
        if let Some(v) = mj["bleed_tick"].as_u64() {
            assert_eq!(m.bleed_tick, Some(v), "{who} bleed_tick");
        }
        cmp_opt_f64(m.knock_at, &mj["knock_at"], &format!("{who} knock_at"));
        assert_eq!(m.fled, mj["fled"].as_bool(), "{who} fled");
    }
}
// __TEST__
#[test]
fn replay_ticks_match_reference() {
    for (id, level, k) in FIXTURES {
        let root = env!("CARGO_MANIFEST_DIR");
        let path = format!("{root}/tests/reference/replay/{id}-L{level}-K{k}.json");
        let j: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let mut b = Battle::new(&ScenarioSpec {
            seed: 77,
            map: None,
            men: None,
            red: Some(Vec::new()),
            blue: Some(Vec::new()),
        });
        load_state(
            &mut b,
            &j["before"],
            j["course"].as_str().unwrap(),
            j["level"].as_u64().unwrap(),
        );
        let dt = j["dt"].as_f64().unwrap();
        b.update(dt);
        cmp_state(&b, &j["after"], &format!("{id} L{level} K{k}"));
        // report everything that differed in this fixture, not just the first
        DIFFS.with(|d| {
            let mut d = d.borrow_mut();
            if !d.is_empty() {
                let report = d.join(
                    "
  ",
                );
                let n = d.len();
                d.clear();
                panic!(
                    "{id} L{level} K{k}: {n} field diffs:
  {report}"
                );
            }
        });
    }
}

"""D26 batch 4a: routes.rs — header, fees, tile_fee, line_cost."""
p = 'crates/sim-core/src/routes.rs'
s = open(p).read()

def rep(old, new, why):
    global s
    assert old in s, 'routes.rs missing: ' + why
    s = s.replace(old, new, 1)

rep('//! work budget, the straight-line cost, friend fees, and the plan weigher — 03b_battle.js ports, line for line.',
    '//! work budget, the straight-line cost, and the plan weigher — 03b_battle.js\n//! bones with the friend fees removed (D26: a route predicts nothing about\n//! friends; units collide, contacts resolve, that is the whole traffic law).',
    'header')
rep('''    pub k_eff: f64,
    /// the friend-fee overlay used for this plan (f32, like the JS cache)
    pub fc: Option<Vec<f32>>,
}''', '''    pub k_eff: f64,
}''', 'LastPlan.fc')
rep('''pub fn tile_fee(
    core: &mut CoreState,
    _world: &mut World,
    i: usize,
    want: f64,
    k_eff: f64,
    fc: Option<&[f32]>,
) -> f64 {''', '''pub fn tile_fee(core: &mut CoreState, i: usize, want: f64, k_eff: f64) -> f64 {''', 'tile_fee sig')
rep('''    (1.0 + k_eff * d * d) / t.speed + fc.map_or(0.0, |fc| fc[i] as f64)
}''', '''    (1.0 + k_eff * d * d) / t.speed
}''', 'tile_fee body')
rep('''pub fn line_cost(
    core: &mut CoreState,
    world: &mut World,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    want: f64,
    k_eff: f64,
    fc: Option<&[f32]>,
) -> f64 {''', '''pub fn line_cost(
    core: &mut CoreState,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    want: f64,
    k_eff: f64,
) -> f64 {''', 'line_cost sig')
rep('        c += tile_fee(core, world, cell, want, k_eff, fc) * h;',
    '        c += tile_fee(core, cell, want, k_eff) * h;', 'line_cost call')
start = s.index('// __FEES__')
end = s.index('/// The three ways _planRoute can answer')
s = s[:start] + s[end:]

# ---- 4b: plan_route_inner, route_cost, astar ----
rep('''        let (r, f_files, f_spacing, f_ranks, ax, ay) = {
            let f = form(core, world, fi);
            (
                f.spacing * cfg::BODY_K,''', '''        let (r, f_files, f_spacing, f_ranks, ax, ay) = {
            let f = form(core, world, fi);
            (
                tables::unit(f.dominant).body_r,''', 'plan body_r')
start = s.index('        // any friend within reach of the line from here to the goal')
end = s.index('        let d_straight =')
s = s[:start] + s[end:]
rep('        let straight = line_cost(core, world, ax, ay, gx, gy, want, k_eff, fc_ref);',
    '        let straight = line_cost(core, ax, ay, gx, gy, want, k_eff);', 'plan straight call')
rep('''            want,
            k_eff,
            fc: fc.clone(),
        });''', '''            want,
            k_eff,
        });''', 'last_plan init')
rep('        let Some(cells) = Battle::astar(core, world, ax, ay, gx, gy, want, k_eff, fc_ref) else {',
    '        let Some(cells) = Battle::astar(core, ax, ay, gx, gy, want, k_eff) else {', 'plan astar call')
rep('            let fee = tile_fee(core, world, b, want, k_eff, fc_ref);',
    '            let fee = tile_fee(core, b, want, k_eff);', 'plan fee call')
rep('''        let ok = |core: &mut CoreState,
                  world: &mut World,
                  cx: f64,
                  cy: f64,
                  j: usize,
                  base: f64|
         -> bool {
            let c = line_cost(core, world, cx, cy, pts[j].0, pts[j].1, want, k_eff, fc_ref);
            c >= 0.0 && c <= cost[j] - base + 8.0
        };''', '''        let ok = |core: &mut CoreState, cx: f64, cy: f64, j: usize, base: f64| -> bool {
            let c = line_cost(core, cx, cy, pts[j].0, pts[j].1, want, k_eff);
            c >= 0.0 && c <= cost[j] - base + 8.0
        };''', 'plan ok closure')
s = s.replace('ok(core, world, fx, fy, hi, base)', 'ok(core, fx, fy, hi, base)')
s = s.replace('ok(core, world, fx, fy, mid, base)', 'ok(core, fx, fy, mid, base)')
rep('            let c = line_cost(core, world, fx, fy, wp.0, wp.1, want, k_eff, fc_ref);',
    '            let c = line_cost(core, fx, fy, wp.0, wp.1, want, k_eff);', 'plan total call')
rep('''    let (want, k_eff, fc) = match &core.last_plan {
        Some(p) => (p.want, p.k_eff, p.fc.clone()),
        None => return -1.0,
    };
    let fc_ref = fc.as_deref();
    let (ax, ay) = {
        let f = form(core, world, fi);
        (f.anchor_x, f.anchor_y)
    };
    let mut c = line_cost(
        core,
        world,
        ax,
        ay,
        r[path_idx + 1].0,
        r[path_idx + 1].1,
        want,
        k_eff,
        fc_ref,
    );
    for k in path_idx + 1..r.len() - 1 {
        if c < 0.0 {
            break;
        }
        c += line_cost(
            core,
            world,
            r[k].0,
            r[k].1,
            r[k + 1].0,
            r[k + 1].1,
            want,
            k_eff,
            fc_ref,
        );
    }
    c''', '''    let Some(p) = &core.last_plan else { return -1.0 };
    let (want, k_eff) = (p.want, p.k_eff);
    let (ax, ay) = {
        let f = form(core, world, fi);
        (f.anchor_x, f.anchor_y)
    };
    let mut c = line_cost(core, ax, ay, r[path_idx + 1].0, r[path_idx + 1].1, want, k_eff);
    for k in path_idx + 1..r.len() - 1 {
        if c < 0.0 {
            break;
        }
        c += line_cost(core, r[k].0, r[k].1, r[k + 1].0, r[k + 1].1, want, k_eff);
    }
    c''', 'route_cost')
rep('''    pub fn astar(
        core: &mut CoreState,
        world: &mut World,
        sx: f64,
        sy: f64,
        gx: f64,
        gy: f64,
        want: f64,
        k_eff: f64,
        fc: Option<&[f32]>,
    ) -> Option<Vec<u32>> {''', '''    pub fn astar(
        core: &mut CoreState,
        sx: f64,
        sy: f64,
        gx: f64,
        gy: f64,
        want: f64,
        k_eff: f64,
    ) -> Option<Vec<u32>> {''', 'astar sig')
rep('                let w = tile_fee(core, world, ni, want, k_eff, fc);',
    '                let w = tile_fee(core, ni, want, k_eff);', 'astar fee call')
rep('        let cells = Battle::astar(core, world, sx, sy, gx, gy, 0.0, 0.0, None)?;',
    '        let cells = Battle::astar(core, sx, sy, gx, gy, 0.0, 0.0)?;', 'build_path call')
s = s.replace('use crate::battle::{Battle, CoreState, MoraleState, form};', 'use crate::battle::{Battle, CoreState, form};')
if 'v8_trig::' not in s:
    s = s.replace('use crate::v8_trig;\n', '')

open(p, 'w').write(s)
print('routes.rs: done')

# ================= contacts.rs =================
p = 'crates/sim-core/src/contacts.rs'
s = open(p).read()

def crep(old, new, why):
    global s
    assert old in s, 'contacts.rs missing: ' + why
    s = s.replace(old, new, 1)

# max_body_r: the type's body_r now
crep('''fn max_body_r() -> f64 {
    tables::TYPES
        .iter()
        .map(|t| t.spacing)
        .fold(f64::NEG_INFINITY, f64::max)
        * cfg::BODY_K
}''', '''fn max_body_r() -> f64 {
    tables::TYPES
        .iter()
        .map(|t| t.body_r)
        .fold(f64::NEG_INFINITY, f64::max)
}''', 'max_body_r')

# the per-formation lane cache goes; army/routing stay
crep('''    let nf = core.formations.len();
    let mut army_of = vec![0usize; nf];
    let mut routing_of = vec![false; nf];
    let mut lane_t_of = vec![0.0f64; nf];
    for fi in 0..nf {
        let f = form(core, world, fi);
        army_of[fi] = f.army;
        routing_of[fi] = f.state == MoraleState::Routing;
        lane_t_of[fi] = f.lane_t;
    }''', '''    let nf = core.formations.len();
    let mut army_of = vec![0usize; nf];
    let mut routing_of = vec![false; nf];
    for fi in 0..nf {
        let f = form(core, world, fi);
        army_of[fi] = f.army;
        routing_of[fi] = f.state == MoraleState::Routing;
    }''', 'lane cache')

# the pair loop: same_f keeps, m_lane_t goes; D26 contact marking
crep('''                    let same_f = mfi == ofi;
                    let m_lane_t = lane_t_of[mfi];
                    let friend = m_army == o_army;''', '''                    let same_f = mfi == ofi;
                    let friend = m_army == o_army;''', 'm_lane_t read')

# D26: a friend overlap marks both men (the stretch pressure's input)
crep('''                    if d2 >= lim * lim {
                        continue;
                    }''', '''                    if d2 >= lim * lim {
                        continue;
                    }
                    // D26: a friend overlap marks both men — the cohort's
                    // stretch reads this (contact_t decays 0.2 s)
                    if friend {
                        m.contact_t = 0.2;
                        o.contact_t = 0.2;
                    }''', 'contact marking')

# the sidestep politics: the lane branch goes
crep('''                    if friend && (m_go || o_go) {
                        let lane_f = same_f && m_lane_t > 0.0;
                        if lane_f && m_go != o_go {
                            // the block's ranks are held open for this very pusher: the man in the lane stands his place, the pusher goes on
                            if m_go {
                                sidestep(m, o, false);
                            } else {
                                sidestep(o, m, false);
                            }
                        } else if m_go && o_go {''', '''                    if friend && (m_go || o_go) {
                        if m_go && o_go {''', 'lane branch')

open(p, 'w').write(s)
print('contacts.rs: done')

# ================= movement.rs =================
p = 'crates/sim-core/src/movement.rs'
s = open(p).read()
old = '''    integrate(
        m,
        field,
        time,
        dt,
        f.wheeling,
        f.dest.is_some(),
        f.state == MoraleState::Routing,
    );'''
assert old in s, 'movement integrate call'
s = s.replace(old, '''    integrate(
        m,
        field,
        time,
        dt,
        f.dest.is_some(),
        f.state == MoraleState::Routing,
    );''', 1)
old = '''pub fn integrate(
    m: &mut Member,
    field: &Field,
    time: f64,
    dt: f64,
    wheeling: bool,
    has_dest: bool,
    routing: bool,
) {'''
assert old in s, 'integrate sig'
s = s.replace(old, '''pub fn integrate(
    m: &mut Member,
    field: &Field,
    time: f64,
    dt: f64,
    has_dest: bool,
    routing: bool,
) {''', 1)
old = '''    let spacing = tables::unit(m.type_key).spacing;
    let wants = m.dev > spacing * 2.5 || has_dest;
    // a man keeping his place in a wheeling body is not stuck (r × turnRate sweeps under any checkpoint's threshold near the pivot — C10)
    let on_place_in_wheel = wheeling && m.dev < spacing * 0.8;
    if wants && !on_place_in_wheel {'''
assert old in s, 'wheel wants gate'
s = s.replace(old, '''    let spacing = tables::unit(m.type_key).spacing;
    let wants = m.dev > spacing * 2.5 || has_dest;
    if wants {''', 1)
open(p, 'w').write(s)
print('movement.rs: done')

"""D26 batch 5: contacts.rs + movement.rs (routes.rs already done)."""
# ================= contacts.rs =================
p = 'crates/sim-core/src/contacts.rs'
s = open(p).read()

def crep(old, new, why):
    global s
    assert old in s, 'contacts.rs missing: ' + why
    s = s.replace(old, new, 1)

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

crep('''        let nf = core.formations.len();
        let mut army_of = vec![0usize; nf];
        let mut routing_of = vec![false; nf];
        let mut lane_t_of = vec![0.0f64; nf];
        for fi in 0..nf {
            let f = form(core, world, fi);
            army_of[fi] = f.army;
            routing_of[fi] = f.state == MoraleState::Routing;
            lane_t_of[fi] = f.lane_t;
        }''', '''        let nf = core.formations.len();
        let mut army_of = vec![0usize; nf];
        let mut routing_of = vec![false; nf];
        for fi in 0..nf {
            let f = form(core, world, fi);
            army_of[fi] = f.army;
            routing_of[fi] = f.state == MoraleState::Routing;
        }''', 'lane cache')

crep('''                    let same_f = mfi == ofi;
                    let m_lane_t = lane_t_of[mfi];
                    let friend = m_army == o_army;''', '''                    let same_f = mfi == ofi;
                    let friend = m_army == o_army;''', 'm_lane_t read')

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

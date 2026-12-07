//! layout.rs
//! Produces: deployLayout — where each muster block stands, and how deep the
//! deployment zone is (03b_battle.js port, byte-exact arithmetic order) — plus
//! the muster-line types.
//! Consumes: sim-data (TYPES).

use sim_data::tables;

/// One muster line handed to the layout: the JS `[key, n, name]` triple.
#[derive(Clone, Debug)]
pub struct SideMuster {
    pub key: &'static str,
    pub men: u32,
    pub name: String,
}

/// One cohort's deployment block (deployLayout's `b`).
#[derive(Clone, Debug)]
pub struct DeployBlock {
    pub key: &'static str,
    pub men: u32,
    pub name: String,
    pub files: u32,
    pub off: f64,
    pub front: f64,
    pub deep: f64,
    pub col: usize,
    pub top: f64,
    pub y: f64,
    pub d: f64,
    pub edge: f64,
    pub x: f64,
    pub facing: f64,
}

/// Returns both armies' blocks and the depth of the deployment zone (px),
/// which the terrain generator keeps free of water and rock.
pub fn deploy_layout(
    red: &[SideMuster],
    blue: &[SideMuster],
    w: f64,
    h: f64,
) -> (Vec<DeployBlock>, Vec<DeployBlock>, f64) {
    const GAP: f64 = 48.0;
    const COL_GAP: f64 = 90.0;
    const MARGIN: f64 = 60.0;

    let side = |list: &[SideMuster], dir: f64| -> Vec<DeployBlock> {
        let two_ranks = list.len() > 8;
        let per_rank = if two_ranks {
            list.len().div_ceil(2)
        } else {
            list.len()
        };
        // JS computes this even when per_rank == 0 (Infinity — never consumed)
        let share = if per_rank > 0 {
            (h - 2.0 * MARGIN - (per_rank as f64 - 1.0) * GAP) / per_rank as f64
        } else {
            f64::INFINITY
        };
        let mut blocks: Vec<DeployBlock> = list
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let t = tables::unit(e.key);
                let files = ((share / t.spacing).floor() as u32).clamp(1, e.men);
                let ranks = e.men.div_ceil(files);
                // bishops step back out of the melee line, cavalry a little ahead
                let off = if t.ranged {
                    -60.0
                } else if t.cavalry {
                    40.0
                } else {
                    0.0
                };
                DeployBlock {
                    key: e.key,
                    men: e.men,
                    name: e.name.clone(),
                    files,
                    off,
                    front: (files as f64 - 1.0) * t.spacing,
                    deep: ranks as f64 * t.spacing * 1.5,
                    col: if two_ranks {
                        if i < per_rank { 1 } else { 0 }
                    } else {
                        0
                    },
                    top: 0.0,
                    y: 0.0,
                    d: 0.0,
                    edge: 0.0,
                    x: 0.0,
                    facing: 0.0,
                }
            })
            .collect();
        // stack each rank along the field, centred, frontage + GAP per block
        for c in 0..2 {
            let mut stack: Vec<&mut DeployBlock> =
                blocks.iter_mut().filter(|b| b.col == c).collect();
            if stack.is_empty() {
                continue;
            }
            let mut used = 0.0;
            for b in stack.iter_mut() {
                b.top = used;
                used += b.front + GAP;
            }
            let height = used - GAP;
            for b in stack.iter_mut() {
                b.y = (h - height) / 2.0 + b.top + b.front / 2.0;
            }
        }
        // where each rank stands, from the rear one forward: nothing nearer than
        // MARGIN to the map edge, COL_GAP of open ground between the ranks
        let n_col = if two_ranks { 2usize } else { 1usize };
        let mut line = vec![0.0f64; n_col];
        for c in (0..n_col).rev() {
            let here: Vec<&DeployBlock> = blocks.iter().filter(|b| b.col == c).collect();
            if here.is_empty() {
                continue;
            }
            if c == n_col - 1 {
                let min_back = here
                    .iter()
                    .map(|b| b.off - b.deep / 2.0)
                    .fold(f64::INFINITY, f64::min);
                line[c] = (MARGIN - min_back).max(if n_col == 1 { 420.0 } else { 0.0 });
            } else {
                let ahead: Vec<&DeployBlock> = blocks.iter().filter(|b| b.col == c + 1).collect();
                let back_max = ahead
                    .iter()
                    .map(|b| b.off + b.deep / 2.0)
                    .fold(f64::NEG_INFINITY, f64::max);
                let back_min = here
                    .iter()
                    .map(|b| b.off - b.deep / 2.0)
                    .fold(f64::INFINITY, f64::min);
                line[c] = line[c + 1] + back_max + COL_GAP - back_min;
            }
        }
        for b in blocks.iter_mut() {
            b.d = line[b.col] + b.off;
            b.edge = b.d + b.deep / 2.0;
            b.x = if dir > 0.0 { b.d } else { w - b.d };
            b.facing = if dir > 0.0 { 0.0 } else { std::f64::consts::PI };
        }
        blocks
    };

    let red_blocks = side(red, 1.0);
    let blue_blocks = side(blue, -1.0);
    let mut band: f64 = 540.0;
    for b in red_blocks.iter().chain(blue_blocks.iter()) {
        band = band.max(b.edge.ceil());
    }
    (red_blocks, blue_blocks, band)
}

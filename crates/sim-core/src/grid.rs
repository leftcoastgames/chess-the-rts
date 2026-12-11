//! grid.rs
//! Produces: SpatialGrid — a uniform spatial hash for neighbor queries
//! (port skeleton of 03_sim.js's SpatialGrid; the query surfaces grow in plan 01). Consumes: nothing.

/// Uniform spatial hash over the field.  Ids land in the bucket containing
/// their point; `query_circle` collects the buckets the circle overlaps.
pub struct SpatialGrid {
    min_x: f64,
    min_y: f64,
    cell: f64,
    cols: usize,
    rows: usize,
    buckets: Vec<Vec<u32>>,
}

impl SpatialGrid {
    /// A fresh uniform hash over the field bounds at the given cell size.
    pub fn new(min_x: f64, min_y: f64, max_x: f64, max_y: f64, cell: f64) -> Self {
        let cols = ((max_x - min_x) / cell).ceil() as usize + 1;
        let rows = ((max_y - min_y) / cell).ceil() as usize + 1;
        Self {
            min_x,
            min_y,
            cell,
            cols,
            rows,
            buckets: vec![Vec::new(); cols * rows],
        }
    }

    /// Empties every bucket (the per-tick rebuild's first half).
    pub fn clear(&mut self) {
        for b in &mut self.buckets {
            b.clear();
        }
    }

    fn bucket_of(&self, x: f64, y: f64) -> (usize, usize) {
        let c = (((x - self.min_x) / self.cell) as usize).min(self.cols - 1);
        let r = (((y - self.min_y) / self.cell) as usize).min(self.rows - 1);
        (c, r)
    }

    /// Places an id into the bucket containing its point.
    pub fn insert(&mut self, id: u32, x: f64, y: f64) {
        let (c, r) = self.bucket_of(x, y);
        self.buckets[r * self.cols + c].push(id);
    }

    /// Collect the ids in every bucket the circle touches (deduped, unordered).
    pub fn query_circle(&self, x: f64, y: f64, radius: f64, out: &mut Vec<u32>) {
        out.clear();
        let lo = self.bucket_of(x - radius, y - radius);
        let hi = self.bucket_of(x + radius, y + radius);
        for r in lo.1..=hi.1.min(self.rows - 1) {
            for c in lo.0..=hi.0.min(self.cols - 1) {
                out.extend_from_slice(&self.buckets[r * self.cols + c]);
            }
        }
        out.sort_unstable();
        out.dedup();
    }
    /// 03_sim.js SpatialGrid.query — EXACT iteration order (cells row-major,
    /// candidates in insertion order per cell), dead-skipped and
    /// distance-filtered here; results in battle-member order per cell.
    /// Contact resolution is order-sensitive: never sort or dedup.  `probe`
    /// answers (x, y) for a live id (None: dead) — the grid owns the ORDER,
    /// the caller owns the member storage.
    pub fn query_ordered(
        &self,
        x: f64,
        y: f64,
        radius: f64,
        mut probe: impl FnMut(u32) -> Option<(f64, f64)>,
        out: &mut Vec<usize>,
    ) {
        out.clear();
        let c0 = (((x - radius - self.min_x) / self.cell) as i64).clamp(0, self.cols as i64 - 1)
            as usize;
        let c1 = (((x + radius - self.min_x) / self.cell) as i64).clamp(0, self.cols as i64 - 1)
            as usize;
        let r0 = (((y - radius - self.min_y) / self.cell) as i64).clamp(0, self.rows as i64 - 1)
            as usize;
        let r1 = (((y + radius - self.min_y) / self.cell) as i64).clamp(0, self.rows as i64 - 1)
            as usize;
        let r2 = radius * radius;
        for r in r0..=r1 {
            let base = r * self.cols;
            for c in c0..=c1 {
                for &id in &self.buckets[base + c] {
                    let Some((mx, my)) = probe(id) else {
                        continue;
                    };
                    let dx = x - mx;
                    let dy = y - my;
                    if dx * dx + dy * dy <= r2 {
                        out.push(id as usize);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_neighbours_and_dedups_boundaries() {
        let mut g = SpatialGrid::new(0.0, 0.0, 100.0, 100.0, 10.0);
        g.insert(1, 5.0, 5.0);
        g.insert(2, 9.999, 10.0); // straddles a cell edge on the query ring
        g.insert(3, 95.0, 95.0);
        g.insert(4, 50.0, 20.0);

        let mut out = Vec::new();
        g.query_circle(8.0, 8.0, 6.0, &mut out);
        assert_eq!(out, vec![1, 2]);

        g.query_circle(50.0, 20.0, 1.0, &mut out);
        assert_eq!(out, vec![4]);

        // bucket-granular, like the prototype's query: (0,0)+1px touches only bucket (0,0), which holds id 1 — the caller distance-filters
        g.query_circle(0.0, 0.0, 1.0, &mut out);
        assert_eq!(out, vec![1]);
    }

    #[test]
    fn clear_empties_but_keeps_capacity() {
        let mut g = SpatialGrid::new(0.0, 0.0, 10.0, 10.0, 5.0);
        g.insert(7, 1.0, 1.0);
        g.clear();
        let mut out = Vec::new();
        g.query_circle(1.0, 1.0, 5.0, &mut out);
        assert!(out.is_empty());
    }
}

//! Capacity-weighted spatial bisection on the admissible nuclear blocks.
//! A cut is accepted only when both daughters remain face-connected.
use crate::morphology::Variation;
use glam::{IVec3, Vec3};
use std::collections::HashMap;

struct RegionGraph<'a> {
    positions: &'a [IVec3],
    neighbors: Vec<[usize; 6]>,
    scores: Vec<f32>,
    pending: Vec<bool>,
    stack: Vec<usize>,
}

impl<'a> RegionGraph<'a> {
    fn new(positions: &'a [IVec3]) -> Self {
        let index: HashMap<_, _> = positions.iter().enumerate().map(|(i, &p)| (p, i)).collect();
        let neighbors = positions
            .iter()
            .map(|&cell| {
                std::array::from_fn(|face| {
                    let mut next = cell;
                    next[face / 2] += if face % 2 == 0 { -1 } else { 1 };
                    index.get(&next).copied().unwrap_or(positions.len())
                })
            })
            .collect();
        Self {
            positions,
            neighbors,
            scores: vec![0.; positions.len()],
            pending: vec![false; positions.len() + 1],
            stack: Vec::new(),
        }
    }

    fn connected(&mut self, ids: &[usize]) -> bool {
        for &id in ids {
            self.pending[id] = true;
        }
        self.pending[ids[0]] = false;
        self.stack.push(ids[0]);
        let mut visited = 0;
        while let Some(id) = self.stack.pop() {
            visited += 1;
            for &neighbor in &self.neighbors[id] {
                if std::mem::take(&mut self.pending[neighbor]) {
                    self.stack.push(neighbor);
                }
            }
        }
        if visited != ids.len() {
            for &id in ids {
                self.pending[id] = false;
            }
        }
        visited == ids.len()
    }

    fn divide(
        &mut self,
        ids: &mut [usize],
        copies: &[(usize, usize)],
        random: &mut Variation,
        output: &mut [Vec<IVec3>],
    ) -> bool {
        if let [(copy, _)] = copies {
            output[*copy] = ids.iter().map(|&id| self.positions[id]).collect();
            return true;
        }
        let (left, right) = copies.split_at(copies.len() / 2);
        let demand =
            |group: &[(usize, usize)]| group.iter().map(|(_, weight)| weight).sum::<usize>();
        let split = ids.len() * demand(left) / demand(copies);
        let center = ids
            .iter()
            .map(|&i| self.positions[i].as_vec3())
            .sum::<Vec3>()
            / ids.len() as f32;

        for attempt in 0..32 {
            let mut normal = random.direction();
            // Bias towards the longest extent to avoid thin, sprawling regions.
            if attempt < 8 {
                let mut axis = Vec3::ZERO;
                for &i in ids.iter() {
                    let offset = self.positions[i].as_vec3() - center;
                    axis += offset * offset.dot(normal);
                }
                normal = axis.normalize_or(normal);
            }
            let (u, v) = normal.any_orthonormal_pair();
            let phase = random.direction() * 3.;
            let amplitude = 1.35 / (1. + attempt as f32 * 0.18);
            let scores = &mut self.scores;
            for &i in ids.iter() {
                let point = self.positions[i].as_vec3() - center;
                let a = point.dot(u);
                let b = point.dot(v);
                let lobes = (a * 0.69 + phase.x).sin()
                    + (b * 0.83 + phase.y).sin()
                    + 0.45 * ((a + b) * 1.28 + phase.z).sin();
                scores[i] = point.dot(normal) + amplitude * lobes;
            }
            ids.select_nth_unstable_by(split, |&a, &b| {
                scores[a].total_cmp(&scores[b]).then(a.cmp(&b))
            });
            let (low, high) = ids.split_at_mut(split);
            if self.connected(low)
                && self.connected(high)
                && self.divide(low, left, random, output)
                && self.divide(high, right, random, output)
            {
                return true;
            }
        }
        false
    }
}

pub(super) fn partition(
    seed: u32,
    blocks: &[IVec3],
    demands: &[usize],
) -> Result<Vec<Vec<IVec3>>, String> {
    let required = demands.iter().sum::<usize>();
    if blocks.len() < required {
        return Err(format!(
            "Nuclear layout requires {required} blocks, found {}",
            blocks.len()
        ));
    }
    let mut graph = RegionGraph::new(blocks);
    let mut random = Variation(seed ^ 0xbbc7_1691);
    let mut copies: Vec<_> = demands.iter().copied().enumerate().collect();
    for i in (1..copies.len()).rev() {
        let other = random.between(0., (i + 1) as f32) as usize;
        copies.swap(i, other);
    }
    let mut regions = vec![Vec::new(); demands.len()];
    let mut ids: Vec<_> = (0..blocks.len()).collect();
    if !graph.divide(&mut ids, &copies, &mut random, &mut regions) {
        return Err("Unable to partition connected chromosome territories".into());
    }
    Ok(regions)
}

// A visual cue for neighboring territories, independent of atomic colors.
pub(super) fn pigment(copy: usize) -> f32 {
    ((copy * 29) % super::COPIES) as f32 / (super::COPIES - 1) as f32
}

impl super::Genome {
    // Look into the selected territory from an empty patch. Prefer an
    // interface with a second copy so that both fibers are visible.
    pub(super) fn territory_view(&self, copy: usize) -> Option<(Vec3, Vec3)> {
        use super::{TILE_WIDTH, tile_center};
        let axes = [
            IVec3::X,
            IVec3::Y,
            IVec3::Z,
            IVec3::NEG_X,
            IVec3::NEG_Y,
            IVec3::NEG_Z,
        ];
        let mut best = None;
        for tile in self.copy_tiles(copy) {
            for outward in axes {
                let gap = tile.cell + outward;
                if self.spatial.contains_key(&gap) {
                    continue;
                }
                let center = tile_center(tile.cell);
                let eye = tile_center(gap);
                if eye.length() > center.length() + TILE_WIDTH * 0.9
                    || eye.distance(crate::cell_world::NUCLEOLUS) < 570.
                {
                    continue;
                }
                let mut score = 0.;
                let mut view = (eye, center);
                for side in axes {
                    if outward.dot(side) != 0 || self.spatial.contains_key(&(gap + side)) {
                        continue;
                    }
                    let Some(&index) = self.spatial.get(&(tile.cell + side)) else {
                        continue;
                    };
                    let neighbor = self.tiles[index].copy;
                    let contrast = (pigment(neighbor) - pigment(copy)).abs();
                    if neighbor == copy {
                        continue;
                    }
                    let tangent = outward.cross(side);
                    for lateral in [tangent, -tangent] {
                        let exposed = !self.spatial.contains_key(&(tile.cell + lateral));
                        let quality = 1. + contrast + if exposed { 0.45 } else { 0. };
                        if quality > score {
                            score = quality;
                            let along = side.as_vec3() * TILE_WIDTH;
                            let across = lateral.as_vec3() * TILE_WIDTH;
                            view = (
                                eye + along * 0.16 + across * 0.26,
                                center + along * 0.46 - across * 0.24,
                            );
                        }
                    }
                }
                if best.is_none_or(|(previous, _)| score > previous) {
                    best = Some((score, view));
                }
            }
        }
        best.map(|(_, view)| view)
    }
}

#[test]
fn territories_are_connected_sized_and_reproducible() {
    use super::{COPIES, Genome, TILE_WIDTH};
    let layout = Genome::new(17).unwrap();
    let replay = Genome::new(17).unwrap();
    assert!(
        layout
            .tiles
            .iter()
            .map(|tile| tile.cell)
            .eq(replay.tiles.iter().map(|tile| tile.cell))
    );
    for copy in 0..COPIES {
        let tiles = layout.copy_tiles(copy);
        let count = layout.copies[copy].count;
        let last = tiles.last().unwrap();
        assert!(last.first < count && last.first + layout.folds[last.fold].path.len() >= count);
        let (eye, pivot) = layout.territory_view(copy).unwrap();
        assert!(
            !layout
                .spatial
                .contains_key(&(eye / TILE_WIDTH).floor().as_ivec3())
        );
        assert_eq!(
            layout.tiles[layout.spatial[&(pivot / TILE_WIDTH).floor().as_ivec3()]].copy,
            copy
        );
        let cells: Vec<_> = tiles.iter().map(|t| t.cell).collect();
        let mut graph = RegionGraph::new(&cells);
        assert!(graph.connected(&(0..cells.len()).collect::<Vec<_>>()));
    }
}

//! Independent continuous paths through connected chromosome territories.
//! A spanning tree merges cycles on 2x2x2 tiles. Mirroring each adjacent
//! cube makes the chosen face edges coincide without a diagonal jump.
use super::{TILE_WIDTH, territories, tile_center};
use crate::{
    cell_world::NUCLEOLUS,
    morphology::{Boundary, Variation},
};
use glam::{IVec3, ivec3};
use std::collections::{BinaryHeap, HashMap};

const CYCLE: [usize; 8] = [0, 1, 3, 2, 6, 7, 5, 4];
// One distinct edge per face in the local cube, ordered -X,+X,-Y,+Y,-Z,+Z.
const PORTS: [(usize, usize); 6] = [(2, 6), (1, 3), (0, 1), (6, 7), (3, 2), (5, 4)];

fn tile(block: IVec3, corner: usize) -> IVec3 {
    let bits = ivec3(
        corner as i32 & 1,
        (corner >> 1) as i32 & 1,
        (corner >> 2) as i32 & 1,
    );
    block * 2 + (bits ^ (block & IVec3::ONE)) - IVec3::ONE
}

fn replace(edges: &mut [usize; 2], old: usize, new: usize) {
    let slot = usize::from(edges[0] != old);
    debug_assert_eq!(edges[slot], old);
    edges[slot] = new;
}

pub(super) fn routes(
    seed: u32,
    plans: &[Vec<usize>],
    seeds: &[u32],
) -> Result<Vec<Vec<IVec3>>, String> {
    let boundary = Boundary::new(seed, true);

    let mut blocks = Vec::new();
    for z in -15..=15 {
        for y in -15..=15 {
            for x in -15..=15 {
                let block = ivec3(x, y, z);
                // Leave clearance around the nucleolus and the DNA inspector.
                if (0..8).all(|corner| {
                    let center = tile_center(tile(block, corner));
                    let margin = TILE_WIDTH * 0.9 + 2. * super::CELL_OVERHANG;
                    boundary.contains(center, margin)
                        && center.distance(NUCLEOLUS) > 510. + margin
                        && center.length() > margin + 48.
                }) {
                    blocks.push(block);
                }
            }
        }
    }
    let demands: Vec<_> = plans.iter().map(|plan| plan.len().div_ceil(8)).collect();
    let regions = territories::partition(seed, &blocks, &demands)?;
    Ok(regions
        .iter()
        .enumerate()
        .map(|(copy, region)| {
            let mut path = route(seeds[copy], region, demands[copy]);
            path.truncate(plans[copy].len());
            path
        })
        .collect())
}

fn route(seed: u32, blocks: &[IVec3], required: usize) -> Vec<IVec3> {
    let mut random = Variation(seed ^ 0x4ce6_5971);
    let available: HashMap<_, _> = blocks
        .iter()
        .copied()
        .enumerate()
        .map(|(i, p)| (p, i))
        .collect();
    let mut edges = vec![[0; 2]; blocks.len() * 8];
    for index in 0..blocks.len() {
        for (i, &corner) in CYCLE.iter().enumerate() {
            edges[index * 8 + corner] = [
                index * 8 + CYCLE[(i + 7) % 8],
                index * 8 + CYCLE[(i + 1) % 8],
            ];
        }
    }
    let mut frontier = BinaryHeap::new();
    let mut visited = vec![false; blocks.len()];
    // Leave surplus space at the irregular periphery of each territory.
    let center = blocks.iter().map(|p| p.as_vec3()).sum::<glam::Vec3>() / blocks.len() as f32;
    let radius = |i: usize| blocks[i].as_vec3().distance(center);
    let root = (0..blocks.len())
        .min_by(|&a, &b| radius(a).total_cmp(&radius(b)))
        .unwrap();
    let mut occupied = 0;
    frontier.push((0, root, root, 0));
    while let Some((_, index, parent, port)) = frontier.pop() {
        if visited[index] {
            continue;
        }
        visited[index] = true;
        if index != parent {
            let (a, b) = PORTS[port];
            for (u, v) in [(a, b), (b, a)] {
                replace(&mut edges[parent * 8 + u], parent * 8 + v, index * 8 + u);
                replace(&mut edges[index * 8 + u], index * 8 + v, parent * 8 + u);
            }
        }
        occupied += 1;
        if occupied == required {
            break;
        }
        let block = blocks[index];
        for axis in 0..3 {
            for side in 0..2 {
                let mut next = block;
                next[axis] += 2 * side - 1;
                if let Some(&neighbor) = available.get(&next)
                    && !visited[neighbor]
                {
                    let face = (side ^ (block[axis] & 1)) as usize;
                    frontier.push((
                        ((64. - radius(neighbor) + random.between(0., 2.5)) * 65536.) as u32,
                        neighbor,
                        index,
                        2 * axis + face,
                    ));
                }
            }
        }
    }
    let mut result = Vec::with_capacity(edges.len());
    let mut current = root * 8;
    let mut previous = usize::MAX;
    loop {
        result.push(tile(blocks[current / 8], current % 8));
        let [a, b] = edges[current];
        (previous, current) = (current, if a == previous { b } else { a });
        if current == root * 8 {
            break;
        }
    }
    assert_eq!(result.len(), required * 8);
    result
}

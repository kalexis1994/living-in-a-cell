//! Synthetic diploid G1 genome with a coarse spatial index and random access
//! to local nucleosomes. Indices within each copy run from zero to count-1.
mod extrusion;
mod folding;
mod loop_motor;
mod nuclear_route;
mod streaming;
use super::{
    Core, WorldSeed,
    linker_path::{ENTRY, EXIT},
    territory::territory_cell,
};
use crate::morphology::Variation;
use glam::{IVec3, Quat, Vec3, ivec3};
use std::collections::HashMap;

// GRCh38 placed lengths including estimated gaps, chromosomes 1..22 and X.
// https://www.ncbi.nlm.nih.gov/grc/human/data?asm=GRCh38
const LENGTHS: [usize; 23] = [
    248956422, 242193529, 198295559, 190214555, 181538259, 170805979, 159345973, 145138636,
    138394717, 133797422, 135086622, 133275309, 114364328, 107043718, 101991189, 90338345,
    83257441, 80373285, 58617616, 64444167, 46709983, 50818468, 156040895,
];
const PITCH: f32 = 12.75;
const TILE_WIDTH: f32 = PITCH * 8.;
const CAPACITY: usize = 512;
const REPEAT: usize = 197;
const COPIES: usize = 46;
const LOCAL_RADIUS: f32 = 56.;
fn tile_center(cell: IVec3) -> Vec3 {
    (cell.as_vec3() + Vec3::splat(0.5)) * TILE_WIDTH
}

struct Tile {
    cell: IVec3,
    entrance: IVec3,
    axis: usize,
    copy: usize,
    first: usize,
    fold: usize,
}
impl Tile {
    fn orient(&self, mut point: IVec3) -> IVec3 {
        let x = point.x;
        point.x = point[self.axis];
        point[self.axis] = x;
        point ^ (self.entrance * 7)
    }
}

struct Chromosome {
    seed: u32,
    first_tile: usize,
    end_tile: usize,
    count: usize,
}
struct Genome {
    copies: Vec<Chromosome>,
    tiles: Vec<Tile>,
    spatial: HashMap<IVec3, usize>,
    folds: Vec<folding::Fold>,
    warp: [Vec3; 512],
}
fn slot(cell: IVec3) -> usize {
    (cell.x + 8 * cell.y + 64 * cell.z) as usize
}

impl Genome {
    fn new(seed: u32) -> Result<Self, String> {
        let route = nuclear_route::route(seed);
        let folds = folding::Fold::catalog();
        let mut tiles = Vec::new();
        let mut spatial = HashMap::new();
        let mut copies = Vec::new();
        let counts: Vec<_> = LENGTHS
            .iter()
            .flat_map(|length| [length.div_ceil(REPEAT); 2])
            .collect();
        let copy_seed =
            |copy: usize| WorldSeed(seed).stream(0) ^ 0x0101_0001u32.wrapping_mul(copy as u32 + 1);
        let plans: Vec<_> = counts
            .iter()
            .enumerate()
            .map(|(copy, &count)| folding::layout(copy_seed(copy), count, &folds))
            .collect();
        let required: usize = plans.iter().map(Vec::len).sum();
        if route.len() < required {
            return Err(format!(
                "Nuclear layout requires {required} tiles, found {}",
                route.len()
            ));
        }
        // Leave gaps between chromosomes only, never inside a continuous fiber.
        let gap = route.len() - required;
        for (copy, count) in counts.into_iter().enumerate() {
            // Multiplication by an odd stride permutes u32. A common world
            // mask preserves distinct seeds for all 46 homologs.
            let copy_seed = copy_seed(copy);
            let plan = &plans[copy];
            let mut random = Variation(copy_seed);
            let start = tiles.len() + copy * gap / COPIES;
            let cells = &route[start..start + plan.len()];
            copies.push(Chromosome {
                seed: copy_seed,
                first_tile: tiles.len(),
                end_tile: tiles.len() + plan.len(),
                count,
            });
            let mut first = 0;
            let mut entrance = IVec3::ZERO;
            for (index, &cell) in cells.iter().enumerate() {
                let delta = cells.get(index + 1).map_or(IVec3::X, |next| *next - cell);
                let face = if delta.x != 0 {
                    0
                } else if delta.y != 0 {
                    1
                } else {
                    2
                };
                let side = i32::from(delta[face] > 0);
                let axis = if entrance[face] != side {
                    face
                } else {
                    (face + 1 + usize::from(random.between(0., 1.) > 0.5)) % 3
                };
                spatial.insert(cell, tiles.len());
                tiles.push(Tile {
                    cell,
                    entrance,
                    axis,
                    copy,
                    first,
                    fold: plan[index],
                });
                first += folds[plan[index]].path.len();
                entrance[axis] ^= 1;
                entrance[face] ^= 1;
            }
        }
        // Shared transverse bends avoid discontinuities at domain boundaries.
        let phase = Variation(seed).direction() * 3.;
        let warp = std::array::from_fn(|i| {
            let x = i as f32;
            Vec3::new(
                (0.39 * x + phase.x).sin(),
                (0.48 * x + phase.y).sin(),
                (0.43 * x + phase.z).sin(),
            ) * 2.6
        });
        Ok(Self {
            copies,
            tiles,
            spatial,
            folds,
            warp,
        })
    }
    fn copy_tiles(&self, copy: usize) -> &[Tile] {
        let chromosome = &self.copies[copy];
        &self.tiles[chromosome.first_tile..chromosome.end_tile]
    }
    // Compare three consecutive tiles around the opening nearest the midpoint.
    fn landmark(&self, copy: usize, region: usize) -> usize {
        let tiles = self.copy_tiles(copy);
        let middle = self.copies[copy].count / 2;
        let ramp = (1..tiles.len() - 1)
            .filter(|&i| {
                tiles[i - 1].fold == folding::COMPACT && tiles[i + 1].fold == folding::OPEN
            })
            .min_by_key(|&i| tiles[i].first.abs_diff(middle))
            .expect("Missing chromatin transition");
        let tile = &tiles[match region {
            0 => ramp + 1,
            1 => ramp - 1,
            _ => ramp,
        }];
        let center = tile_center(tile.cell);
        let end = (tile.first + self.folds[tile.fold].path.len()).min(self.copies[copy].count);
        (tile.first..end)
            .min_by(|&a, &b| {
                self.center(copy, a)
                    .distance_squared(center)
                    .total_cmp(&self.center(copy, b).distance_squared(center))
            })
            .unwrap()
    }
    fn tile_at(&self, copy: usize, index: usize) -> &Tile {
        let tiles = self.copy_tiles(copy);
        &tiles[tiles.partition_point(|tile| tile.first <= index) - 1]
    }
    fn lattice(&self, copy: usize, index: usize) -> IVec3 {
        let tile = self.tile_at(copy, index);
        tile.cell * 8 + tile.orient(self.folds[tile.fold].path[index - tile.first])
    }
    fn center(&self, copy: usize, index: usize) -> Vec3 {
        let mut random =
            Variation(self.copies[copy].seed ^ (index as u32).wrapping_mul(0x9e3779b9));
        let cell = self.lattice(copy, index);
        let [x, y, z] = (cell + IVec3::splat(256)).to_array().map(|n| n as usize);
        (cell.as_vec3() + Vec3::splat(0.5)) * PITCH
            + Vec3::new(self.warp[y].x, self.warp[z].y, self.warp[x].z)
            + random.direction() * random.between(0.15, 0.68)
    }
    fn pose(&self, copy: usize, index: usize) -> Core {
        let chromosome = &self.copies[copy];
        let center = self.center(copy, index);
        let tangent = self.center(copy, (index + 1).min(chromosome.count - 1))
            - self.center(copy, index.saturating_sub(1));
        let mut random = Variation(chromosome.seed ^ (index as u32).wrapping_mul(2246822519) ^ 31);
        let rotation = Quat::from_rotation_arc(Vec3::X, tangent.normalize())
            * Quat::from_rotation_x(random.between(-0.65, 0.65));
        let exit = center + rotation * EXIT;
        Core {
            center,
            rotation,
            exit,
            next: exit,
        }
    }
    // Invert the local Hilbert orientation only in cells intersecting the camera sphere.
    fn nearby(&self, eye: Vec3, mut visit: impl FnMut(usize, usize)) {
        let min = ((eye - Vec3::splat(LOCAL_RADIUS)) / PITCH)
            .floor()
            .as_ivec3();
        let max = ((eye + Vec3::splat(LOCAL_RADIUS)) / PITCH)
            .floor()
            .as_ivec3();
        for z in min.z..=max.z {
            for y in min.y..=max.y {
                for x in min.x..=max.x {
                    let cell = ivec3(x, y, z);
                    let Some(&id) = self.spatial.get(&(cell >> 3u32)) else {
                        continue;
                    };
                    let tile = &self.tiles[id];
                    let mut local = (cell & IVec3::splat(7)) ^ (tile.entrance * 7);
                    let first = local.x;
                    local.x = local[tile.axis];
                    local[tile.axis] = first;
                    let Some(ordinal) = self.folds[tile.fold].ordinal(local) else {
                        continue;
                    };
                    let index = tile.first + ordinal;
                    if index < self.copies[tile.copy].count
                        && self.center(tile.copy, index).distance_squared(eye)
                            <= LOCAL_RADIUS.powi(2)
                    {
                        visit(tile.copy, index);
                    }
                }
            }
        }
    }
}

#[test]
fn routes_are_continuous_and_local() {
    for seed in [17, 0, 314159, u32::MAX] {
        let genome = Genome::new(seed).unwrap();
        assert_eq!(genome.spatial.len(), genome.tiles.len());
        assert_eq!(genome.copies.len(), 46);
        let boundary = crate::morphology::Boundary::new(seed, true);
        for tile in &genome.tiles {
            let center = tile_center(tile.cell);
            assert!(boundary.contains(center, TILE_WIDTH * 0.9));
            assert!(center.distance(crate::cell_world::NUCLEOLUS) > 510. + TILE_WIDTH * 0.9);
        }
        let mut seeds = std::collections::HashSet::new();
        for (id, copy) in genome.copies.iter().enumerate() {
            assert!(seeds.insert(copy.seed));
            for tile in genome.copy_tiles(id).iter().skip(1) {
                let i = tile.first;
                assert_eq!(
                    (genome.lattice(id, i) - genome.lattice(id, i - 1))
                        .abs()
                        .element_sum(),
                    1
                );
            }
            let target = copy.count / 2;
            let mut nearby = vec![];
            genome.nearby(genome.center(id, target), |a, b| nearby.push((a, b)));
            assert!(nearby.contains(&(id, target)) && nearby.len() < 400);
        }
    }
}

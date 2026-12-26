//! Synthetic load fixture. Only transforms are cached, never copies of 1BNA.
use crate::{Explorer, morphology::Variation};
use glam::{IVec3, Quat, Vec3, vec3};
use std::collections::HashMap;
use wasm_bindgen::prelude::*;

const EDGE: f32 = 16.;
const RANGE: f32 = 52.;
pub(crate) const BOUND: f32 = 3.3;
const CAPACITY: usize = 512;
const COPIES: usize = 4;
const ATOMS: usize = 486;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Placement {
    center: Vec3,
    rotation: Quat,
    identity: u32,
}

fn populate(cell: IVec3, seed: u32) -> [Placement; COPIES] {
    // Pack signed coordinates in a fixed domain so enlarging the grid keeps IDs.
    let [x, y, z] = (cell + IVec3::splat(16)).to_array().map(|v| v as u32);
    let base = ((x * 32 + y) * 32 + z) * COPIES as u32;
    let mut random = Variation((base ^ seed).wrapping_mul(2654435761));
    let offsets = [
        vec3(4., 4., 4.),
        vec3(12., 12., 4.),
        vec3(12., 4., 12.),
        vec3(4., 12., 12.),
    ];
    let mirror = random.between(0., 1.) < 0.5;
    std::array::from_fn(|slot| {
        let identity = base + slot as u32;
        if cell == IVec3::ZERO && slot == 0 {
            return Placement {
                identity,
                center: offsets[0],
                rotation: Quat::IDENTITY,
            };
        }
        let mut offset = offsets[slot];
        if mirror && cell != IVec3::ZERO {
            offset.x = EDGE - offset.x;
        }
        let center = cell.as_vec3() * EDGE + offset + random.direction() * random.between(0., 0.65);
        let rotation = Quat::from_axis_angle(
            random.direction(),
            random.between(0., std::f32::consts::TAU),
        );
        Placement {
            center,
            rotation,
            identity,
        }
    })
}

struct Region {
    copies: [Placement; COPIES],
    last_used: u32,
}
#[wasm_bindgen]
pub struct ProceduralGrid {
    half: i32,
    seed: u32,
    frame: u32,
    evictions: u32,
    generated: u32,
    cache: HashMap<IVec3, Region>,
    candidates: Vec<IVec3>,
    levels: HashMap<u32, usize>,
    focal_pixels: f32,
}

fn in_view(center: Vec3, radius: f32, slopes: [f32; 2]) -> bool {
    if center.z > radius || center.length_squared() > (RANGE + radius).powi(2) {
        return false;
    }
    let intersects = |value: f32, slope: f32| {
        value.abs() <= radius * (1. + slope * slope).sqrt() - center.z * slope
    };
    intersects(center.x, slopes[0]) && intersects(center.y, slopes[1])
}

// Retain the finer batch over a short plateau where both representations
// coincide. Reversing direction there changes neither shape nor shading.
fn transition(distance: f32, previous: usize, ranges: [f32; 3], scale: f32) -> (usize, f32) {
    let mut start = 0.735 * ranges[0] * scale;
    for (index, range) in ranges.into_iter().enumerate() {
        let end = range * scale;
        let joined = end * 0.965;
        let cutoff = if previous <= index { end } else { joined };
        if distance < cutoff {
            let fraction = ((distance - start) / (joined - start)).clamp(0., 1.);
            return (index, fraction * fraction * (3. - 2. * fraction));
        }
        start = end;
    }
    (3, 0.)
}

// Keep the reserve stable as individual copies enter and exit the frustum.
// Increase it for exceptionally wide fields of view.
fn detail_scale(
    mut upgrades: Vec<(f32, usize)>,
    limit: usize,
    visible: usize,
    coarse_cost: usize,
) -> f32 {
    const RESERVED_COPIES: usize = 400;
    let mut remaining = limit.saturating_sub(visible.max(RESERVED_COPIES) * coarse_cost);
    upgrades.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    for (ratio, cost) in upgrades {
        if cost > remaining {
            return ratio * 0.9999;
        }
        remaining -= cost;
    }
    1.
}

#[wasm_bindgen]
impl ProceduralGrid {
    #[wasm_bindgen(constructor)]
    pub fn new(side: u32, seed: u32) -> Self {
        assert!(matches!(side, 8 | 16 | 32));
        Self {
            half: side as i32 / 2,
            seed,
            frame: 0,
            generated: 0,
            evictions: 0,
            cache: HashMap::with_capacity(CAPACITY),
            candidates: Vec::new(),
            levels: HashMap::new(),
            focal_pixels: 729.,
        }
    }
    pub fn potential(&self) -> usize {
        (2 * self.half as usize).pow(3) * ATOMS * COPIES
    }
    pub fn resident(&self) -> usize {
        self.cache.len()
    }
    pub fn generated(&self) -> u32 {
        self.generated
    }
    pub fn evictions(&self) -> u32 {
        self.evictions
    }
    pub fn region_bytes(&self) -> usize {
        self.cache.len() * std::mem::size_of::<(IVec3, Region)>()
    }
    pub fn reset(&mut self) {
        self.cache.clear();
        self.levels.clear();
        self.candidates.clear();
        self.generated = 0;
        self.evictions = 0;
    }
    pub fn plan(&mut self, world: &Explorer, aspect: f32, focal: f32) {
        self.frame += 1;
        self.candidates.clear();
        let eye = world.camera.position;
        let basis = glam::Mat3::from_mat4(world.camera.view());
        let lower = ((eye - RANGE) / EDGE)
            .floor()
            .as_ivec3()
            .max(IVec3::splat(-self.half));
        let upper = ((eye + RANGE) / EDGE)
            .floor()
            .as_ivec3()
            .min(IVec3::splat(self.half - 1));
        for x in lower.x..=upper.x {
            for y in lower.y..=upper.y {
                for z in lower.z..=upper.z {
                    let key = IVec3::new(x, y, z);
                    let center = key.as_vec3() * EDGE + EDGE / 2.;
                    if in_view(
                        basis * (center - eye),
                        EDGE * 0.5 * 3f32.sqrt(),
                        [aspect / focal, 1. / focal],
                    ) {
                        if let Some(region) = self.cache.get_mut(&key) {
                            region.last_used = self.frame;
                        }
                        self.candidates.push(key);
                    }
                }
            }
        }
    }
    pub fn materialize(&mut self) {
        for &key in &self.candidates {
            if self.cache.contains_key(&key) {
                continue;
            }
            if self.cache.len() >= CAPACITY {
                let oldest = *self
                    .cache
                    .iter()
                    .min_by_key(|(cell, region)| (region.last_used, cell.to_array()))
                    .unwrap()
                    .0;
                self.cache.remove(&oldest);
                self.evictions += 1;
            }
            self.cache.insert(
                key,
                Region {
                    copies: populate(key, self.seed),
                    last_used: self.frame,
                },
            );
            self.generated += 1;
        }
    }
    pub fn set_focal_pixels(&mut self, pixels: f32) {
        self.focal_pixels = pixels;
    }
    pub fn fog_horizon(&self) -> f32 {
        RANGE
    }

    /// Relative center, stable ID, orientation, transition fraction and level.
    pub fn select(
        &mut self,
        world: &Explorer,
        aspect: f32,
        focal: f32,
        limit: usize,
        water: bool,
        isolated: bool,
    ) -> Vec<f32> {
        let basis = glam::Mat3::from_mat4(world.camera.view());
        let slopes = [aspect / focal, 1. / focal];
        let mut visible = Vec::new();
        let mut upgrades = Vec::new();
        // Each batch also submits the adjacent fixed surface for the dissolve.
        let counts =
            crate::detail_catalog::COUNTS.map(|[dna, oxygen]| dna + if water { oxygen } else { 0 });
        let costs: [usize; 4] =
            std::array::from_fn(|i| counts[i] + counts.get(i + 1).copied().unwrap_or(0));
        // A reference 0.34 nm diameter sets the projected error thresholds.
        let ranges = [
            (self.focal_pixels * 0.34 / 6.2).clamp(37., 41.),
            (self.focal_pixels * 0.34 / 5.4).clamp(44., 46.),
            51.,
        ];
        for key in &self.candidates {
            let Some(region) = self.cache.get(key) else {
                continue;
            };
            for placement in &region.copies {
                let relative = placement.center - world.camera.position;
                let view = basis * relative;
                let distance = (relative.length() - BOUND).max(0.);
                // Include a margin in budget planning so rotating the camera
                // cannot suddenly displace a detailed foreground molecule.
                let outside = |value: f32, slope: f32| {
                    (value.abs() + view.z * slope) / (1. + slope * slope).sqrt()
                };
                let margin = outside(view.x, slopes[0])
                    .max(outside(view.y, slopes[1]))
                    .max(view.z)
                    - BOUND;
                let error_distance = distance + margin.max(0.) * 10.;
                for (index, range) in ranges.iter().enumerate() {
                    if error_distance < *range {
                        upgrades.push((error_distance / range, costs[index] - costs[index + 1]));
                    }
                }
                if in_view(view, BOUND, slopes) {
                    visible.push((relative.length_squared(), relative, placement));
                }
            }
        }
        visible.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.2.identity.cmp(&b.2.identity)));
        if isolated {
            visible.truncate(1);
        }
        // Reserve coarse coverage first. The first unaffordable upgrade
        // limits the range for everyone, never the set of visible copies.
        let scale = detail_scale(upgrades, limit, visible.len(), costs[3]);
        let mut batches: [Vec<f32>; 4] = Default::default();
        let mut next_levels = HashMap::with_capacity(visible.len());
        for (squared, center, entity) in visible {
            let distance = (squared.sqrt() - BOUND).max(0.);
            let previous = self.levels.get(&entity.identity).copied().unwrap_or(3);
            let (level, blend) = if isolated {
                (0, 0.)
            } else {
                transition(distance, previous, ranges, scale)
            };
            next_levels.insert(entity.identity, level);
            let batch = &mut batches[level];
            batch.extend(center.to_array());
            batch.push(entity.identity as f32);
            batch.extend(entity.rotation.to_array());
            batch.extend([blend, level as f32]);
        }
        self.levels = next_levels;
        batches.into_iter().flatten().collect()
    }

    pub fn constrain(&self, world: &mut Explorer) {
        let bound = self.half as f32 * EDGE - 0.01;
        world.camera.position = world
            .camera
            .position
            .clamp(Vec3::splat(-bound), Vec3::splat(bound));
    }
    pub fn route(&self, world: &mut Explorer, progress: f32) {
        // Smoothed keyframes with a pause, a close flyby, acceleration and a reversal.
        let keys = [
            (vec3(4., 4., 10.), 0.),
            (vec3(4., 4., 10.), 0.),
            (vec3(4., 4., 6.8), 0.),
            (vec3(-2., 3., 6.), -0.55),
            (vec3(-8., 1., -6.), -1.1),
            (vec3(-8., 1., -6.), 1.92),
            (vec3(5., -5., -7.), 2.8),
            (vec3(7., -3., 4.), 0.8),
            (vec3(4., 4., 10.), 0.),
        ];
        let t = progress.clamp(0., 1.) * (keys.len() - 1) as f32;
        let index = (t as usize).min(keys.len() - 2);
        let blend = t - index as f32;
        let blend = blend * blend * (3. - 2. * blend);
        let (from, yaw) = keys[index];
        let (to, end_yaw) = keys[index + 1];
        world.camera.frame_dna(1., false);
        world.camera.position = from.lerp(to, blend);
        world
            .camera
            .rotate(-(yaw + (end_yaw - yaw) * blend) / 0.002, 0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn budget_preserves_all_visible_identities() {
        let mut grid = ProceduralGrid::new(32, 17);
        let mut world = Explorer::new();
        grid.set_focal_pixels(1500.);
        for step in 0..72 {
            grid.route(&mut world, step as f32 / 71.);
            grid.plan(&world, 2.4, 1.35);
            grid.materialize();
            let mut expected = None;
            for budget in [80000, 50000, 20000] {
                let data = grid.select(&world, 2.4, 1.35, budget, true, false);
                let mut ids = Vec::new();
                let mut cost = 0;
                for row in data.chunks_exact(10) {
                    ids.push(row[3] as u32);
                    cost += crate::detail_catalog::COUNTS
                        .iter()
                        .skip(row[9] as usize)
                        .take(2)
                        .flatten()
                        .sum::<usize>();
                }
                ids.sort_unstable();
                assert!(cost <= budget);
                if let Some(previous) = expected {
                    assert_eq!(ids, previous);
                }
                expected = Some(ids);
            }
        }
    }
    #[test]
    fn hysteresis_switches_only_after_convergence() {
        let ranges = [25., 35., 44.];
        for (index, range) in ranges.into_iter().enumerate() {
            for fraction in [0.965, 0.98, 0.999] {
                let distance = range * fraction;
                assert_eq!(transition(distance, index, ranges, 1.), (index, 1.));
                assert_eq!(transition(distance, index + 1, ranges, 1.), (index + 1, 0.));
            }
        }
    }
    fn sample(grid: &mut ProceduralGrid, world: &Explorer) -> Vec<f32> {
        grid.plan(world, 16. / 9., 1.35);
        grid.materialize();
        grid.select(world, 16. / 9., 1.35, 50000, false, false)
    }
    #[test]
    fn identical_neighborhoods_across_volume_sizes() {
        let mut world = Explorer::new();
        let mut grids = [8, 16, 32].map(|side| ProceduralGrid::new(side, 17));
        assert_eq!(
            grids.each_ref().map(|grid| grid.potential()),
            [995328, 7962624, 63700992]
        );
        for step in 0..41 {
            grids[0].route(&mut world, step as f32 / 40.);
            let expected = sample(&mut grids[0], &world);
            assert!(
                !expected.is_empty()
                    && expected
                        .chunks_exact(10)
                        .map(|row| crate::detail_catalog::COUNTS[row[9] as usize][0])
                        .sum::<usize>()
                        <= 50000
            );
            for grid in &mut grids[1..] {
                assert_eq!(expected, sample(grid, &world));
            }
        }
    }
    #[test]
    fn eviction_restores_the_same_placements() {
        let mut grid = ProceduralGrid::new(32, 17);
        let mut world = Explorer::new();
        grid.route(&mut world, 0.);
        let initial = sample(&mut grid, &world);
        for row in [-150., 0., 150.] {
            for step in -10..10 {
                world.camera.position = vec3(20. * step as f32, row, 120.);
                sample(&mut grid, &world);
                assert!(grid.resident() <= CAPACITY);
            }
        }
        assert!(grid.evictions > 0 && !grid.cache.contains_key(&IVec3::ZERO));
        grid.route(&mut world, 0.);
        assert_eq!(initial, sample(&mut grid, &world));
    }
    #[test]
    fn unique_ids_and_padded_ownership() {
        let mut ids = std::collections::HashSet::new();
        for x in -16..16 {
            for y in -16..16 {
                for z in -16..16 {
                    let cell = IVec3::new(x, y, z);
                    for item in populate(cell, 17) {
                        assert!(ids.insert(item.identity));
                        let local = item.center - cell.as_vec3() * EDGE;
                        assert!(
                            local.min_element() >= BOUND && local.max_element() <= EDGE - BOUND
                        );
                    }
                }
            }
        }
    }
}

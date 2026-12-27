//! Synthetic G1 territory. Coordinates are nanometers. Arm boundaries are
//! model landmarks, independent of experimental genome coordinates.
use super::{Core, WorldSeed};
use crate::morphology::Variation;
use glam::{Vec3, vec3};

const LONG_ARM_CORES: usize = 180_000;

// Decode the order-six 3D Hilbert traversal. Consecutive cells share a face.
pub(super) fn territory_cell(index: usize, order: usize) -> Vec3 {
    let mut axes = [0usize; 3];
    for level in (0..order).rev() {
        for (axis, value) in axes.iter_mut().enumerate() {
            *value = (*value << 1) | ((index >> (3 * level + 2 - axis)) & 1);
        }
    }
    let carry = axes[2] >> 1;
    axes[2] ^= axes[1];
    axes[1] ^= axes[0];
    axes[0] ^= carry;
    for bit in 1..order {
        let mask = (1 << bit) - 1;
        for axis in (0..3).rev() {
            if axes[axis] & (1 << bit) != 0 {
                axes[0] ^= mask;
            } else {
                let swap = (axes[0] ^ axes[axis]) & mask;
                axes[0] ^= swap;
                axes[axis] ^= swap;
            }
        }
    }
    Vec3::from_array(axes.map(|v| v as f32))
}

pub(super) fn extend_long_arm(points: &mut Vec<Vec3>, seed: WorldSeed) -> usize {
    let mut random = Variation(seed.stream(41));
    let phase = random.direction() * 3.;
    let end = *points.last().unwrap();
    let start = vec3(420., 720., -470.);
    // Route the centromeric interval above the short arm, with one continuous
    // outgoing linker per core and no new chain at the junction.
    let center = points.len() + 16;
    for i in 1..32 {
        let t = i as f32 / 32.;
        points.push(end.lerp(start, t) + Vec3::Y * (110. * (std::f32::consts::PI * t).sin()));
    }
    points.reserve(LONG_ARM_CORES);
    for index in 0..LONG_ARM_CORES {
        let cell = territory_cell(index, 6);
        let mut p = cell * vec3(19., -19., 19.);
        // Smooth, seeded shears keep the path continuous across domain faces.
        for (scale, amplitude) in [(0.004, 75.), (0.015, 12.)] {
            p.x += amplitude * ((p.y * scale + phase.x).sin() - phase.x.sin());
            p.y += amplitude * ((p.z * scale + phase.y).sin() - phase.y.sin());
            p.z += amplitude * ((p.x * scale + phase.z).sin() - phase.z.sin());
        }
        points.push(start + p + random.direction() * random.between(0.6, 1.8));
    }
    center
}

// Conservative spatial batches include outgoing linkers at chunk boundaries.
pub(super) struct FiberBatch {
    low: Vec3,
    high: Vec3,
    range: std::ops::Range<usize>,
}
impl FiberBatch {
    pub fn build(cores: &[Core]) -> Vec<Self> {
        const SIZE: usize = 64;
        cores
            .chunks(SIZE)
            .enumerate()
            .map(|(index, chunk)| {
                let mut low = chunk[0].center;
                let mut high = low;
                for core in chunk {
                    low = low.min(core.center).min(core.next);
                    high = high.max(core.center).max(core.next);
                }
                let start = index * SIZE;
                Self {
                    low,
                    high,
                    range: start..start + chunk.len(),
                }
            })
            .collect()
    }
    pub fn nearby(&self, eye: Vec3, radius: f32) -> std::ops::Range<usize> {
        if eye.clamp(self.low, self.high).distance_squared(eye) <= radius * radius {
            self.range.clone()
        } else {
            0..0
        }
    }
}

#[test]
fn seeded_territory_is_repeatable_and_connected_across_landmarks() {
    let sample = |seed| {
        let mut model =
            super::ChromatinArm::with_seed(include_str!("../../web/structures/1KX5.pdb"), seed)
                .unwrap();
        let last = model.count() - 1;
        let middle = model.centromere_index();
        let longest = model
            .cores
            .windows(2)
            .map(|pair| pair[0].center.distance(pair[1].center))
            .fold(0f32, f32::max);
        let longest_link = model
            .cores
            .iter()
            .map(|core| core.next.distance(core.exit))
            .fold(0f32, f32::max);
        println!("Seed {seed}, widest step {longest} nm, longest anchor span {longest_link} nm");
        assert!(longest_link < 0.34 * super::MAX_PAIRS as f32);
        assert!(middle < last - middle && model.focus < middle);
        assert!(model.cores.iter().all(|core| {
            let p = core.center;
            (-490.0..2020.0).contains(&p.x) && p.y.abs() < 1250. && p.z.abs() < 998.
        }));
        let mut world = crate::Explorer::new();
        let mut result = Vec::new();
        model.set_spontaneous(true);
        for index in [
            0,
            model.focus,
            middle - 1,
            middle,
            middle + 1,
            last,
            model.focus,
        ] {
            model.locate(&mut world, index as i32 - model.focus as i32, 13.);
            assert_eq!(world.camera.pivot, model.cores[index].center);
            model.advance_thermal(&world, 0.05, 310.);
            assert!(model.motion.active.contains(&index));
            assert!(model.active_cores() < 500);
            assert!(!model.placements(&world, false, 1.6).is_empty());
            let core = model.motion.pose(&model.cores, index);
            result.push((core.center, core.rotation));
        }
        result
    };
    let first = sample(314159);
    assert_eq!(first, sample(314159));
    assert_ne!(first, sample(17));
}

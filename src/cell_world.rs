use crate::morphology::{Boundary, Variation};
// Spatial landmarks for the cell explorer, in nanometers.
// Local chromatin geometry is streamed separately from the landmark catalog.
use glam::{Quat, Vec3, vec3};
use std::f32::consts::TAU;
use wasm_bindgen::prelude::*;
const FLUID_LIMIT_NM: f32 = 2450.;

#[wasm_bindgen]
pub struct WorldScenery {
    particles: Vec<f32>,
    pub(crate) plasma: Boundary,
    pub(crate) nuclear: Boundary,
    pub(crate) obstacles: Vec<(Vec3, f32)>,
}

#[wasm_bindgen]
impl WorldScenery {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u32) -> Self {
        let (particles, obstacles) = build_scenery(seed);
        Self {
            particles,
            obstacles,
            plasma: Boundary::new(seed, false),
            nuclear: Boundary::new(seed, true),
        }
    }
    pub fn near_cytosol(&self, world: &crate::Explorer) -> bool {
        let eye = world.camera.position;
        self.plasma.contains(eye, -500.) && !self.nuclear.contains(eye, 500.)
    }
    pub fn visible_particles(&self, world: &crate::Explorer) -> Vec<f32> {
        let eye = world.camera.position;
        let mut visible = Vec::new();
        for sphere in self.particles.chunks_exact(7) {
            if eye.distance_squared(Vec3::from_slice(sphere)) < (FLUID_LIMIT_NM + sphere[3]).powi(2)
            {
                visible.extend_from_slice(sphere);
            }
        }
        visible
    }
    pub fn surface_visible(&self, world: &crate::Explorer, nuclear: bool) -> bool {
        let boundary = if nuclear { &self.nuclear } else { &self.plasma };
        boundary.in_range(world.camera.position, FLUID_LIMIT_NM)
    }
    pub fn visit_organelle(&self, world: &mut crate::Explorer, name: &str) {
        let (center, _) = viewpoint(name);
        let distance = approach_distance(center, &self.particles);
        world.camera.frame_dna(distance, false);
        world.camera.position += center;
        world.camera.pivot = center;
        world.manual_speed = Some(18.);
    }
}
pub const CELL_RADIUS: f32 = 10000.;
pub const NUCLEUS_RADIUS: f32 = 3000.;
pub const RIBOSOME: Vec3 = vec3(4200., 450., 1300.);
pub const MITOCHONDRION: Vec3 = vec3(-4380., -1200., 1600.);
pub const NUCLEOLUS: Vec3 = vec3(-950., 680., -660.);

pub fn viewpoint(destination: &str) -> (Vec3, f32) {
    match destination {
        "cytoplasm" => (vec3(0., 0., 6100.), 16.),
        "nucleus" => (Vec3::ZERO, 8300.),
        "nucleolus" => (NUCLEOLUS, 508.),
        "mitochondrion" => (MITOCHONDRION, 260.),
        "ribosome" => (RIBOSOME, 29.),
        "molecule" => (Vec3::ZERO, 8.4),
        _ => (Vec3::ZERO, 28300.),
    }
}

// Place the eye just beyond the nearest surface along the preset's axis.
// Inflating each sphere also keeps off-axis bumps clear of the camera.
pub fn approach_distance(center: Vec3, spheres: &[f32]) -> f32 {
    let extent = if center == NUCLEOLUS { 530. } else { 1050. };
    spheres
        .chunks_exact(7)
        .filter_map(|row| {
            let offset = Vec3::from_slice(row) - center;
            if offset.length_squared() > extent * extent {
                return None;
            }
            let clearance = row[3] + 15.;
            let discriminant = clearance * clearance - offset.truncate().length_squared();
            (discriminant >= 0.).then(|| offset.z + discriminant.sqrt())
        })
        .fold(0., f32::max)
}

pub(crate) fn direction(index: i32, count: i32) -> Vec3 {
    let height = 1. - 2. * (index as f32 + 0.5) / count as f32;
    let radial = (1. - height * height).sqrt();
    let (sine, cosine) = (index as f32 * 2.3999631).sin_cos();
    vec3(radial * cosine, height, radial * sine)
}

#[derive(Default)]
struct Particles(Vec<f32>);
impl Particles {
    fn add(&mut self, position: Vec3, radius: f32, color: u32) {
        self.0.extend(position.to_array());
        self.0.push(radius);
        for shift in [16, 8, 0] {
            self.0.push(((color >> shift) & 255) as f32 / 255.);
        }
    }
    fn globule(&mut self, center: Vec3, radius: f32, color: u32) {
        self.add(center, radius * 0.91, color);
        for i in 0..180 {
            let normal = direction(i, 180);
            self.add(
                center + normal * radius * 0.89,
                radius * (0.13 + 0.055 * (i as f32).sin()),
                color,
            );
        }
    }
    fn mitochondrion(&mut self, center: Vec3, rotation: Quat, random: &mut Variation) {
        let bend = random.between(-225., 225.);
        let length = random.between(640., 980.);
        let width = random.between(220., 305.);
        let folds = random.between(21., 34.);
        let phase = random.between(0., TAU);
        // A cutaway with folds along the long axis.
        for i in 0..40 {
            let along = (i as f32 - 19.5) / 19.5;
            let ring =
                (1. - along.powi(4)).sqrt() * width * (1. + 0.09 * (along * 7. + phase).sin());
            let axis = vec3(
                length * along,
                bend * along * along,
                65. * (phase + along * 3.).cos(),
            );
            for j in 0..32 {
                let angle = j as f32 * TAU / 32. + random.between(-0.04, 0.04);
                if angle.sin() > 0.48 && along.abs() < 0.84 {
                    continue;
                }
                let point = axis + vec3(0., angle.cos(), angle.sin()) * ring;
                self.add(center + rotation * point, 46., 0xd5784a);
            }
            for j in -6..=6 {
                let side = j as f32 / 6.;
                let fold = 0.32
                    + 0.29 * (along * folds + side * 1.9 + phase + 0.6 * (along * 5.).cos()).sin();
                self.add(
                    center + rotation * (axis + vec3(0., side * ring * 0.78, ring * fold)),
                    44.,
                    0xffb56b,
                );
            }
        }
    }
}
#[cfg(test)]
fn scenery(seed: u32) -> Vec<f32> {
    build_scenery(seed).0
}

fn build_scenery(seed: u32) -> (Vec<f32>, Vec<(Vec3, f32)>) {
    let mut random = Variation(seed);
    let membrane = Boundary::new(seed, false);
    let nucleus = Boundary::new(seed, true);
    let mut scene = Particles::default();
    scene.globule(NUCLEOLUS, 465., 0xa684d9);
    // Preserve the seeded landmark stream formerly consumed by pore markers.
    for _ in 0..1600 {
        random.direction();
    }
    scene.mitochondrion(MITOCHONDRION, Quat::from_rotation_z(0.43), &mut random);
    let mut occupied = vec![(MITOCHONDRION, 1150.), (RIBOSOME, 130.)];
    for index in 0..205 {
        let large = index < 22;
        let clearance = if large {
            1150.
        } else {
            random.between(55., 240.)
        };
        for _ in 0..36 {
            let center = random.direction() * random.between(3250., 10500.);
            if !membrane.contains(center, clearance * 1.2)
                || nucleus.contains(center, -clearance * 1.2)
                || center.truncate().length() < clearance + 900.
                || (center - MITOCHONDRION).truncate().length() < clearance + 1100.
                || occupied
                    .iter()
                    .any(|&(other, radius)| center.distance(other) < radius + clearance)
            {
                continue;
            }
            occupied.push((center, clearance));
            if large {
                let orientation = Quat::from_rotation_z(random.between(0., TAU))
                    * Quat::from_rotation_y(random.between(-1., 1.));
                scene.mitochondrion(center, orientation, &mut random);
            } else {
                scene.add(center, clearance, [0x4badae, 0x5391b0, 0x66ccb5][index % 3]);
            }
            break;
        }
    }
    // Keep the translation site accessible without filling the ribosome itself.
    occupied[1].1 = 16.;
    for _ in 0..12000 {
        let center = random.direction() * random.between(3250., 11000.);
        if membrane.contains(center, 30.) && !nucleus.contains(center, -30.) {
            let radius = random.between(10., 24.);
            scene.add(center, radius, 0x6397ac);
            occupied.push((center, radius));
        }
    }
    for bead in -115..=115 {
        let offset = bead as f32 * 0.54;
        scene.add(RIBOSOME + messenger(offset), 0.43, 0xf7bf71);
    }
    (scene.0, occupied)
}
fn messenger(offset: f32) -> Vec3 {
    vec3(offset, 0.14 * offset, 1.75 * (offset * 0.18).sin())
}
pub fn translation(seconds: f32) -> Vec<f32> {
    let mut scene = Particles::default();
    let phase = (seconds / 19.).rem_euclid(1.);
    let center = RIBOSOME + messenger((phase - 0.5) * 19.);
    scene.globule(center + Vec3::Y * 5., 9., 0x4eb8c4);
    scene.globule(center - Vec3::Y * 4.7, 6., 0x9687d2);
    for bead in 0..(phase * 74.) as i32 {
        let t = bead as f32 * 0.42;
        scene.add(
            center
                + vec3(
                    -6. - t * 0.81,
                    10. + t * 0.28 + t.sin() * 1.6,
                    1.6 * t.cos(),
                ),
            0.58,
            0xe88297,
        );
    }
    scene.0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn organelle_arrivals_preserve_clearance_across_seeds() {
        for seed in [0, 17, 314159] {
            let spheres = scenery(seed);
            for center in [NUCLEOLUS, MITOCHONDRION] {
                let eye = center + Vec3::Z * approach_distance(center, &spheres);
                let gap = spheres
                    .chunks_exact(7)
                    .map(|row| Vec3::from_slice(row).distance(eye) - row[3])
                    .fold(f32::INFINITY, f32::min);
                assert!((gap - 15.).abs() < 0.002, "Clearance {gap} nm");
            }
        }
    }
    #[test]
    fn distant_cell_submits_no_geometry_and_nearby_surfaces_return() {
        let mut camera = crate::Explorer::new();
        assert!(
            include_str!("../web/shaders/fluid.glsl")
                .contains(&format!("fluidLimit={FLUID_LIMIT_NM}."))
        );
        for seed in [17, 314159] {
            let scene = WorldScenery::new(seed);
            camera.destination("cell");
            assert!(scene.visible_particles(&camera).is_empty());
            for nuclear in [true, false] {
                camera.destination("cell");
                assert!(!scene.surface_visible(&camera, nuclear));
                camera.visit_surface(seed, nuclear);
                assert!(scene.surface_visible(&camera, nuclear));
            }
            scene.visit_organelle(&mut camera, "mitochondrion");
            let particles = scene.visible_particles(&camera);
            assert!(!particles.is_empty());
            assert!(particles.len() < scene.particles.len());
            assert!(particles.chunks_exact(7).all(|s| {
                camera.camera.position.distance(Vec3::from_slice(s)) - s[3] <= FLUID_LIMIT_NM
            }));
        }
    }
    #[test]
    fn seeded_shapes_are_repeatable() {
        assert_eq!(scenery(17), scenery(17));
        assert_ne!(scenery(17), scenery(18));
    }
    #[test]
    fn landmarks_are_inside_the_correct_compartments() {
        assert!(NUCLEOLUS.length() + 465. < NUCLEUS_RADIUS);
        for center in [RIBOSOME, MITOCHONDRION] {
            assert!(center.length() > NUCLEUS_RADIUS && center.length() < CELL_RADIUS);
        }
        assert!(
            scenery(17).chunks_exact(7).all(
                |sphere| Boundary::new(17, false).contains(Vec3::from_slice(sphere), sphere[3])
            )
        );
    }
}

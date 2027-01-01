use crate::mitochondria::{GAP, HALF, Mitochondrion};
use crate::morphology::{Boundary, Variation};
// Spatial landmarks for the cell explorer, in nanometers.
// Local chromatin geometry is streamed separately from the landmark catalog.
use glam::{Quat, Vec3, vec3};
use std::f32::consts::TAU;
use wasm_bindgen::prelude::*;
const FLUID_LIMIT_NM: f32 = 2450.;

#[wasm_bindgen]
pub struct WorldScenery {
    pub(crate) gradients: Vec<crate::respiration::Gradient>,
    pub(crate) respiratory_tick: u64,
    particles: Vec<f32>,
    pub(crate) mitochondria: Vec<Mitochondrion>,
    pub(crate) plasma: Boundary,
    pub(crate) nuclear: Boundary,
    pub(crate) obstacles: Vec<(Vec3, f32)>,
}

#[wasm_bindgen]
impl WorldScenery {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u32) -> Self {
        let (scene, obstacles) = build_scenery(seed);
        Self {
            gradients: scene
                .1
                .iter()
                .map(|body| crate::respiration::Gradient::new(body.radius))
                .collect(),
            respiratory_tick: 0,
            particles: scene.0,
            mitochondria: scene.1,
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
    pub fn nearby_mitochondrion(&self, world: &crate::Explorer, reach: f32) -> i32 {
        self.mitochondria
            .iter()
            .position(|body| body.distance(world.camera.position) < reach)
            .map_or(-1, |i| i as i32)
    }
    pub fn mitochondrial_mesh(&self, index: usize) -> Vec<f32> {
        self.mitochondria[index].mesh()
    }
    pub fn visit_mitochondrion(&self, world: &mut crate::Explorer, station: &str) {
        let body = self.mitochondria[0];
        let inner = body.radius - GAP;
        let depth = body.crista(0, 0).depth;
        let (eye, target) = match station {
            "complex" | "interface" | "matrix-arm" | "electrons" | "ribbon" | "synthase"
            | "catalysis" | "rotor" => {
                let (eye, target) = match station {
                    "electrons" => (vec3(-6., 17., 7.5), vec3(-7., 0., 7.)),
                    "ribbon" => (vec3(-24., 13., 27.), vec3(-3., 2., 9.)),
                    "synthase" => (vec3(2., -30., 8.), vec3(0., 0., 5.)),
                    "rotor" => (vec3(-6., -15., 3.), vec3(0., 0., 0.)),
                    "catalysis" => (vec3(1., -4., 31.), vec3(0., 0., 11.)),
                    "interface" => (vec3(6., 10., 4.), vec3(4., 0., 0.)),
                    "matrix-arm" => (vec3(-11., 11., 14.), vec3(-9., 0., 11.)),
                    _ => (vec3(1., 26., 10.), vec3(-1., 0., 6.)),
                };
                let frame = if matches!(station, "ribbon" | "synthase" | "rotor" | "catalysis") {
                    body.synthase_frame()
                } else {
                    body.respiratory_frame()
                };
                (
                    body.local(frame.transform_point3(eye)),
                    body.local(frame.transform_point3(target)),
                )
            }
            "gap" => (
                vec3(38., 0., inner + GAP * 0.5),
                vec3(38., 30., inner + GAP * 0.5),
            ),
            "inner" => (vec3(36., 0., inner + 10.), vec3(36., 0., inner)),
            "mouth" => (vec3(7., 0., inner + 6.), Vec3::Z * (inner - depth)),
            "lumen" => (Vec3::Z * (inner - depth), Vec3::Z * (inner - depth - 10.)),
            "matrix" => (
                vec3(25., 0., inner - depth + 8.),
                vec3(0., 0., inner - depth),
            ),
            _ => (Vec3::Z * (body.radius + 15.), Vec3::Z * body.radius),
        };
        world.camera.frame_dna(1., false);
        world.camera.position = body.center + body.rotation * eye;
        world.camera.pivot = body.center + body.rotation * target;
        world.camera.face_origin();
        world.manual_speed = Some(9.);
    }
    pub fn visit_organelle(&self, world: &mut crate::Explorer, name: &str) {
        if name == "mitochondrion" {
            return self.visit_mitochondrion(world, "outer");
        }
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
struct Particles(Vec<f32>, Vec<Mitochondrion>);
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
        self.1.push(Mitochondrion::new(center, rotation, random.0));
        // Preserve the landmark stream consumed by the former cutaway geometry.
        for _ in 0..1285 {
            random.between(0., 1.);
        }
    }
}
#[cfg(test)]
fn scenery(seed: u32) -> Vec<f32> {
    build_scenery(seed).0.0
}

fn build_scenery(seed: u32) -> (Particles, Vec<(Vec3, f32)>) {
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
    occupied.retain(|&(_, r)| r != 1150.);
    for body in &scene.1 {
        for i in -8..=8 {
            let axis = Vec3::X * (HALF * i as f32 / 8.);
            occupied.push((body.center + body.rotation * axis, body.radius + 6.));
        }
    }
    for _ in 0..12000 {
        let center = random.direction() * random.between(3250., 11000.);
        if membrane.contains(center, 30.) && !nucleus.contains(center, -30.) {
            let radius = random.between(10., 24.);
            if scene
                .1
                .iter()
                .any(|body| body.distance(center) < radius + 5.)
            {
                continue;
            }
            scene.add(center, radius, 0x6397ac);
            occupied.push((center, radius));
        }
    }
    for bead in -115..=115 {
        let offset = bead as f32 * 0.54;
        scene.add(RIBOSOME + messenger(offset), 0.43, 0xf7bf71);
    }
    (scene, occupied)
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
            let scene = WorldScenery::new(seed);
            let mut camera = crate::Explorer::new();
            scene.visit_organelle(&mut camera, "mitochondrion");
            assert!((scene.mitochondria[0].distance(camera.camera.position) - 15.).abs() < 0.002);
            let center = NUCLEOLUS;
            {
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

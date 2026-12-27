//! Global sphere allocation. Camera queries never consume the packing RNG.
mod perinuclear;
use crate::vesicle_surface::{MAX_OFFSET, VesicleSurface};
mod recipe;
use crate::{Explorer, morphology::Variation, plasma_membrane::PlasmaMembrane};
use glam::{DVec3, Vec3};
use recipe::*;
use wasm_bindgen::prelude::*;

// Keep disjoint molecular streaming halos, including the inner and outer shells.
const GAP: f64 = 100.;
const LIMIT: f64 = CELL - RADIUS - GAP;
fn weight(distance: f64, maximum: f64) -> f64 {
    if maximum <= 0. {
        1.
    } else {
        (-distance / maximum / DECAY).exp()
    }
}
fn pack(seed: u32, uniform: bool, attempts: usize) -> Vec<DVec3> {
    let mut random = Variation(seed);
    let mut centers = Vec::with_capacity(COUNT);
    let minimum = (NUCLEUS + RADIUS + GAP).powi(3);
    for _ in 0..attempts {
        let distance = (minimum + (LIMIT.powi(3) - minimum) * random.between(0., 1.) as f64).cbrt();
        let direction = random.direction().as_dvec3().normalize();
        let draw = random.between(0., 1.) as f64;
        if !uniform && draw >= weight(distance - NUCLEUS, LIMIT - NUCLEUS) {
            continue;
        }
        let center = direction * distance;
        if centers
            .iter()
            .all(|other| center.distance_squared(*other) >= (2. * RADIUS + GAP).powi(2))
        {
            centers.push(center);
            if centers.len() == COUNT {
                break;
            }
        }
    }
    centers
}

#[wasm_bindgen]
pub struct EndosomeField {
    centers: Vec<DVec3>,
    seed: u32,
    region: Option<perinuclear::Region>,
}

#[wasm_bindgen]
impl EndosomeField {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: Option<u32>, uniform: bool) -> Self {
        let seed = seed.unwrap_or(SEED);
        Self {
            region: None,
            centers: pack(seed, uniform, COUNT * 1000),
            seed,
        }
    }
    pub fn hela(seed: u32, uniform: bool) -> Self {
        perinuclear::generate(seed, uniform)
    }
    pub fn outside_region(&self, world: &Explorer) -> bool {
        self.registered()
            && world
                .camera
                .position
                .abs()
                .cmpgt(Vec3::new(2048., 2682.88, 1024.))
                .any()
    }
    pub fn region_mesh(nucleus: bool) -> Vec<i16> {
        let bytes: &[u8] = if nucleus {
            include_bytes!("../web/structures/hela_nucleus.bin")
        } else {
            include_bytes!("../web/structures/hela_boundary.bin")
        };
        bytes
            .chunks_exact(2)
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
            .collect()
    }
    pub fn registered(&self) -> bool {
        self.region.is_some()
    }
    pub fn reference_bins(&self) -> Vec<u32> {
        perinuclear::histogram(perinuclear::reference().map(|(_, d, _)| d))
    }
    pub fn count(&self) -> usize {
        self.centers.len()
    }
    pub fn requested(&self) -> usize {
        self.region.as_ref().map_or(COUNT, |r| r.requested)
    }
    pub fn seed(&self) -> u32 {
        self.seed
    }
    pub fn diameter(&self) -> f64 {
        2. * if self.registered() {
            perinuclear::RADIUS_NM
        } else {
            RADIUS
        }
    }
    pub fn average_distance(&self) -> f64 {
        if let Some(r) = &self.region {
            return r.distances.iter().sum::<f64>() / self.count().max(1) as f64;
        }
        self.centers
            .iter()
            .map(|p| p.length() - NUCLEUS)
            .sum::<f64>()
            / self.count().max(1) as f64
    }
    pub fn distance_bins(&self) -> Vec<u32> {
        if let Some(r) = &self.region {
            return perinuclear::histogram(r.distances.iter().copied());
        }
        let mut bins = vec![0; ((CELL - NUCLEUS) / 1000.).ceil() as usize];
        for center in &self.centers {
            bins[((center.length() - NUCLEUS) / 1000.) as usize] += 1;
        }
        bins
    }
    pub fn container_shadows(&self) -> Vec<f32> {
        if self.registered() {
            return Vec::new();
        }
        [NUCLEUS, CELL]
            .into_iter()
            .flat_map(|r| [0., 0., 0., r as f32, 0., 0., 0.])
            .collect()
    }

    pub fn vesicle_shadows(
        &self,
        world: &Explorer,
        time: f32,
        aspect: f32,
        focal: f32,
    ) -> Vec<f32> {
        let eye = world.camera.position;
        let slope = glam::vec2(aspect, 1.) / focal;
        let padding = glam::vec2(slope.x.hypot(1.), slope.y.hypot(1.));
        let view = world.camera.view();
        let bound = self.diameter() as f32 * 0.5 + MAX_OFFSET;
        let mut instances = Vec::new();
        for (index, center) in self.centers.iter().enumerate() {
            let relative = center.as_vec3() - eye;
            if relative.length_squared() > (2450. + bound).powi(2) {
                continue;
            }
            let p = view.transform_vector3(relative);
            if p.z <= bound
                && (p.truncate().abs() + slope * p.z)
                    .cmple(padding * bound)
                    .all()
            {
                self.surface(index, time).append_shadow(eye, &mut instances);
            }
        }
        instances
    }

    pub fn visit(&self, world: &mut Explorer, index: usize, view: u8, time: f32) {
        if self.registered() && matches!(view, 4 | 5) {
            // A tangential view along the gap between the two segmented surfaces.
            world.camera.frame_dna(1., false);
            let (position, direction, speed) = if view == 5 {
                (
                    Vec3::new(-792., -115., -220.),
                    Vec3::new(0., 1000., -95.),
                    55.,
                )
            } else {
                (
                    Vec3::new(-792., -115., 344.),
                    Vec3::new(0., 1000., -270.),
                    160.,
                )
            };
            world.camera.position = position;
            world.camera.pivot = position + direction;
            world.camera.face_origin();
            world.manual_speed = Some(speed);
            return;
        }
        let Some(center) = self.centers.get(index) else {
            return;
        };
        let surface = center.as_vec3() + Vec3::Z * self.surface(index, time).radius_at(Vec3::Z);
        let (offset, speed) = match view {
            1 => (Vec3::new(-14., 0., 5.), 2.),
            2 => (Vec3::Z * 280., 45.),
            3 => (-Vec3::Z * 8., 2.),
            _ => (Vec3::Z * 8., 2.),
        };
        world.camera.frame_dna(8., false);
        world.camera.pivot = surface;
        world.camera.position = surface + offset;
        world.camera.face_origin();
        world.manual_speed = Some(speed);
    }
    pub fn nearest(&self, world: &Explorer) -> usize {
        let eye = world.camera.position.as_dvec3();
        self.centers
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a.distance_squared(eye).total_cmp(&b.distance_squared(eye)))
            .map_or(0, |(i, _)| i)
    }
    pub fn localize(&self, world: &Explorer, membrane: &mut PlasmaMembrane, time: f32) -> f32 {
        let index = self.nearest(world);
        let Some(center) = self.centers.get(index) else {
            return f32::INFINITY;
        };
        let center = center.as_vec3();
        membrane.set_vesicle(
            center,
            (self.diameter() * 0.5) as f32,
            self.vesicle_seed(index),
        );
        self.surface(index, time).elevation(world.camera.position)
    }
}

impl EndosomeField {
    fn vesicle_seed(&self, index: usize) -> u32 {
        self.seed ^ (index as u32).wrapping_mul(0x9e3779b9)
    }
    fn surface(&self, index: usize, time: f32) -> VesicleSurface {
        VesicleSurface::new(
            self.centers[index].as_vec3(),
            self.diameter() as f32 * 0.5,
            self.vesicle_seed(index),
            time,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packed_spheres_are_global_deterministic_and_separated() {
        assert_eq!(weight(0., 0.), 1.);
        for (d, expected) in [(0., 1.), (1., 0.367879), (10., 0.0000454)] {
            assert!((weight(d, 10.) - expected).abs() < 1e-6);
        }
        assert!(pack(SEED, false, 0).is_empty());
        for seed in [SEED, 17, 42, 314159] {
            let gradient = EndosomeField::new(Some(seed), false);
            let uniform = EndosomeField::new(Some(seed), true);
            eprintln!(
                "{seed} mean nuclear distances (nm) {} / {}",
                gradient.average_distance(),
                uniform.average_distance()
            );
            assert!(gradient.average_distance() < uniform.average_distance());
            for field in [gradient, uniform] {
                assert_eq!(field.count(), COUNT);
                assert_eq!(field.distance_bins().iter().sum::<u32>() as usize, COUNT);
                for (i, p) in field.centers.iter().enumerate() {
                    assert!((NUCLEUS + RADIUS + GAP..=LIMIT).contains(&p.length()));
                    for q in &field.centers[..i] {
                        assert!(p.distance(*q) >= 2. * RADIUS + GAP);
                    }
                }
            }
        }
        assert_eq!(
            EndosomeField::new(None, false).centers,
            pack(SEED, false, COUNT * 1000)
        );
    }
    #[test]
    fn surface_streaming_is_order_independent() {
        let field = EndosomeField::new(None, false);
        let mut camera = Explorer::new();
        let mut membrane = PlasmaMembrane::new(SEED);
        let mut sample = |i, view| {
            field.visit(&mut camera, i, view, 2.);
            assert_eq!(field.nearest(&camera), i);
            let height = field.localize(&camera, &mut membrane, 2.);
            assert!((height - if view == 3 { -8. } else { 8. }).abs() < 0.002);
            let atoms = membrane.particles(&camera, 2., 1.6, 2.1);
            for species in [0., 1., 2., 3.] {
                assert!(atoms.chunks_exact(7).any(|a| a[6] == species));
            }
            atoms
        };
        let first = sample(0, 0);
        let last = sample(COUNT - 1, 3);
        assert_eq!(last, sample(COUNT - 1, 3));
        assert_eq!(first, sample(0, 0));
    }
}

//! Procedural double envelope. Distances are in nanometers.
use crate::{
    Explorer,
    morphology::{Boundary, Variation},
};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};
use wasm_bindgen::prelude::*;

pub const SEPARATION: f32 = 35.;
const BEND_RADIUS: f32 = SEPARATION * 0.5;
const RIM_START: f32 = 66.;
pub const RIM_MARGIN: f32 = 32.;

pub struct NuclearLayer {
    pub inner: bool,
    pores: Vec<Vec3>,
}

impl NuclearLayer {
    pub fn new(seed: u32, inner: bool) -> Self {
        let boundary = Boundary::new(seed, true);
        let mut random = Variation(seed);
        let mut pores = Vec::new();
        for index in 0..1600 {
            let axis = (crate::cell_world::direction(index, 1600) + random.direction() * 0.039)
                .normalize();
            if index % 4 == 0 && axis.distance(Vec3::Z) * boundary.radius() > 95. {
                let center = boundary.mesh_point(axis.y.acos(), axis.z.atan2(axis.x));
                if pores
                    .iter()
                    .all(|other: &Vec3| other.distance(center) > 164.)
                {
                    pores.push(center);
                }
            }
        }
        Self { inner, pores }
    }

    pub fn nearby(&self, eye: Vec3, radius: f32) -> Vec<Vec3> {
        self.pores
            .iter()
            .copied()
            .filter(|p| p.distance(eye) < radius + RIM_START + SEPARATION)
            .collect()
    }

    // Map a strip of material to each quarter-circle at the pore neck.
    // The inner leaflet orientation reverses at the equator of the bend.
    pub fn wrap(&self, center: Vec3, normal: Vec3, pores: &[Vec3]) -> Option<(Vec3, Vec3)> {
        let radial = center.normalize();
        let outer = center + radial * if self.inner { SEPARATION } else { 0. };
        for &pore in pores {
            let delta = outer - pore;
            let distance = delta.length();
            if distance >= 96. {
                continue;
            }
            // Locally align both midplanes with the rigid scaffold.
            let axis = pore.normalize();
            let t = ((96. - distance) / 30.).clamp(0., 1.);
            let blend = t * t * (3. - 2. * t);
            let center = center - axis * delta.dot(axis) * blend;
            let normal = normal.lerp(axis, blend).normalize();
            if distance >= RIM_START {
                return Some((center, normal));
            }
            let angle = (RIM_START - distance) / BEND_RADIUS;
            if angle >= FRAC_PI_2 {
                return None;
            }
            let sideways = delta.reject_from_normalized(normal).normalize_or_zero();
            let (sin, cos) = angle.sin_cos();
            let sign = if self.inner { -1. } else { 1. };
            let point = center + sideways * (BEND_RADIUS * (angle - sin))
                - axis * (sign * BEND_RADIUS * (1. - cos));
            return Some((point, (normal * cos - sideways * sign * sin).normalize()));
        }
        Some((center, normal))
    }

    fn example_pore(&self) -> Vec3 {
        *self
            .pores
            .iter()
            .max_by(|a, b| a.z.total_cmp(&b.z))
            .unwrap()
    }
}

#[wasm_bindgen]
impl Explorer {
    pub fn visit_envelope(&mut self, seed: u32, view: &str) {
        self.camera.frame_dna(7., false);
        let boundary = Boundary::new(seed, true);
        let outer = boundary.mesh_point(PI * 0.5, PI * 0.5);
        let (eye, target) = match view {
            "bilayer" => (boundary.bilayer_viewpoint(outer), outer),
            "inner" => (
                outer - Vec3::Z * (SEPARATION + 7.),
                outer - Vec3::Z * SEPARATION,
            ),
            "gap" => {
                let eye = outer - Vec3::Z * (SEPARATION - 8.);
                (eye, eye + Vec3::X * 12. - Vec3::Z * 8.)
            }
            "overview" | "pore" | "channel" | "cytoplasmic" | "nucleoplasmic" => {
                let pore = NuclearLayer::new(seed, false).example_pore();
                let (origin, basis) = crate::nuclear_pore::frame(pore);
                let point = |r: f32, z| origin + basis * Vec3::new(-r, 0., z);
                match view {
                    "overview" => (point(38., 222.), origin),
                    "channel" => (point(19., 0.), point(30., 0.)),
                    "cytoplasmic" => (point(49., 44.), point(49., 31.)),
                    "nucleoplasmic" => (point(50., -44.), point(50., -31.)),
                    _ => (point(56., 8.), point(RIM_START - BEND_RADIUS, 0.)),
                }
            }
            _ => (outer + Vec3::Z * 7., outer),
        };
        self.camera.position = eye;
        self.camera.pivot = target;
        self.camera.face_origin();
        self.manual_speed = Some(if matches!(view, "overview" | "bilayer") {
            22.
        } else {
            2.
        });
    }
}

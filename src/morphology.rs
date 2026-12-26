//! Deterministic visual variation. The molecular coordinates are independent.
use crate::cell_world::{CELL_RADIUS, NUCLEUS_RADIUS};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

pub struct Variation(pub u32);
impl Variation {
    pub fn between(&mut self, min: f32, max: f32) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        min + (max - min) * ((self.0 >> 8) as f32 / 16777216.)
    }
    pub fn direction(&mut self) -> Vec3 {
        let z = self.between(-1., 1.);
        let radial = (1. - z * z).sqrt();
        let (sine, cosine) = self.between(0., TAU).sin_cos();
        vec3(radial * cosine, radial * sine, z)
    }
}

pub struct Boundary {
    pub origin: Vec3,
    radius: f32,
    phase: f32,
    softness: f32,
}
impl Boundary {
    pub fn new(seed: u32, nuclear: bool) -> Self {
        let mut variation = Variation(seed.wrapping_mul(2654435761));
        let phase = variation.between(0., TAU);
        if nuclear {
            Self {
                origin: Vec3::ZERO,
                radius: NUCLEUS_RADIUS,
                phase,
                softness: 0.36,
            }
        } else {
            Self {
                origin: vec3(740., -390., 0.),
                radius: CELL_RADIUS,
                phase,
                softness: 1.,
            }
        }
    }
    pub fn extent(&self, normal: Vec3) -> f32 {
        let phase = self.phase;
        let bulge = 0.103 * (normal.x * normal.x - normal.y * normal.y)
            + 0.044 * (normal.dot(vec3(4., 3., 2.)) + phase).sin()
            + 0.035 * (normal.dot(vec3(-3., 6., 1.)) - phase).cos()
            + 0.016 * (normal.dot(vec3(10., -5., 8.)) + phase).sin()
            + 0.009 * (normal.dot(vec3(14., 19., -6.)) - phase).cos();
        self.radius * (1. + bulge * self.softness)
    }
    pub fn contains(&self, position: Vec3, padding: f32) -> bool {
        let local = position - self.origin;
        local.length() + padding < self.extent(local.normalize_or_zero())
    }
    pub fn mesh(&self) -> Vec<f32> {
        const ROWS: usize = 88;
        const COLUMNS: usize = 176;
        let mut vertices = Vec::new();
        for row in 0..ROWS {
            for col in 0..=COLUMNS {
                for latitude in [row, row + 1] {
                    let (y, radial) = (PI * latitude as f32 / ROWS as f32).sin_cos();
                    let (sine, cosine) = (TAU * (col % COLUMNS) as f32 / COLUMNS as f32).sin_cos();
                    let normal = vec3(y * cosine, radial, y * sine);
                    let position = self.origin + normal * self.extent(normal);
                    vertices.extend(position.to_array());
                    vertices.extend(normal.to_array());
                }
            }
        }
        vertices
    }
}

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
    pub fn sphere(origin: Vec3, radius: f32) -> Self {
        Self {
            origin,
            radius,
            phase: 0.,
            softness: 0.,
        }
    }
    pub fn radius(&self) -> f32 {
        self.radius
    }
    const ROWS: usize = 88;
    const COLUMNS: usize = 176;

    // Match the diagonal of the triangle strip used by the distant envelope.
    pub fn mesh_point(&self, latitude: f32, longitude: f32) -> Vec3 {
        let row = (latitude / PI).clamp(0., 1.) * Self::ROWS as f32;
        let column = longitude.rem_euclid(TAU) / TAU * Self::COLUMNS as f32;
        let i = (row as usize).min(Self::ROWS - 1);
        let j = column as usize;
        let (u, v) = (row - i as f32, column - j as f32);
        // At either pole one triangle collapses to a line. Use the full fan.
        let v = if i == 0 {
            1. - u + u * v
        } else if i + 1 == Self::ROWS {
            (1. - u) * v
        } else {
            v
        };
        let point = |r, c| {
            let normal = Self::mesh_direction(r, c);
            self.origin + normal * self.extent(normal)
        };
        if u + v <= 1. {
            point(i, j) * (1. - u - v) + point(i + 1, j) * u + point(i, j + 1) * v
        } else {
            point(i + 1, j + 1) * (u + v - 1.)
                + point(i, j + 1) * (1. - u)
                + point(i + 1, j) * (1. - v)
        }
    }
    fn mesh_direction(row: usize, column: usize) -> Vec3 {
        let (y, radial) = (PI * row as f32 / Self::ROWS as f32).sin_cos();
        let (sine, cosine) =
            (TAU * (column % Self::COLUMNS) as f32 / Self::COLUMNS as f32).sin_cos();
        vec3(y * cosine, radial, y * sine)
    }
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
        if self.softness == 0. {
            return self.radius;
        }
        let phase = self.phase;
        let bulge = 0.103 * (normal.x * normal.x - normal.y * normal.y)
            + 0.044 * (normal.dot(vec3(4., 3., 2.)) + phase).sin()
            + 0.035 * (normal.dot(vec3(-3., 6., 1.)) - phase).cos()
            + 0.016 * (normal.dot(vec3(10., -5., 8.)) + phase).sin()
            + 0.009 * (normal.dot(vec3(14., 19., -6.)) - phase).cos();
        self.radius * (1. + bulge * self.softness)
    }
    // Bound all radial perturbations and allow for the chords between mesh vertices.
    pub fn in_range(&self, eye: Vec3, limit: f32) -> bool {
        let variation = self.radius * (0.21 * self.softness + 0.005);
        (eye.distance(self.origin) - self.radius).abs() <= limit + variation
    }
    pub fn contains(&self, position: Vec3, padding: f32) -> bool {
        let local = position - self.origin;
        local.length() + padding < self.extent(local.normalize_or_zero())
    }
    pub fn mesh(&self) -> Vec<f32> {
        const ROWS: usize = Boundary::ROWS;
        const COLUMNS: usize = Boundary::COLUMNS;
        let mut vertices = Vec::new();
        for row in 0..ROWS {
            for col in 0..=COLUMNS {
                for latitude in [row, row + 1] {
                    let normal = Self::mesh_direction(latitude, col);
                    let position = self.origin + normal * self.extent(normal);
                    vertices.extend(position.to_array());
                    vertices.extend(normal.to_array());
                }
            }
        }
        vertices
    }
}

//! Seeded low-order shape and traveling height modes on a closed midplane.
//! Coordinates are material directions, independent of camera and patch lifetime.
use crate::morphology::Variation;
use glam::{Vec3, vec3};
use std::f32::consts::TAU;

// Bounds include the static distortion, thermal modes and f32 rounding.
pub const MAX_OFFSET: f32 = 10.;
const QUADRUPOLE: f32 = 0.058;
const ASYMMETRY: f32 = 0.032;

#[derive(Clone, Copy)]
struct Wave {
    spatial: Vec3,
    phase: f32,
    amplitude: f32,
}

#[derive(Clone, Copy)]
pub(crate) struct VesicleSurface {
    pub origin: Vec3,
    radius: f32,
    first: Vec3,
    second: Vec3,
    waves: [Wave; 3],
}

impl VesicleSurface {
    pub fn new(origin: Vec3, radius: f32, seed: u32, time: f32) -> Self {
        let mut random = Variation(seed ^ 0xc0924f31);
        let (s, c) = random.between(0., TAU).sin_cos();
        let first = vec3(c, s, 0.);
        let second = vec3(-s, c, 0.);
        let mut wave = |axis: Vec3, wavelength: f32, amplitude: f32, speed: f32| {
            let phase = random.between(0., TAU) - time * speed * random.between(0.86, 1.14);
            Wave {
                spatial: axis.normalize() * (TAU * radius / wavelength),
                phase,
                amplitude,
            }
        };
        Self {
            origin,
            radius,
            first,
            second,
            waves: [
                wave(first + Vec3::Z * 0.35, 42., 0.68, 1.86),
                wave(second - Vec3::Z * 0.48, 29., 0.36, 2.43),
                wave(-first + second + Vec3::Z, 21., 0.18, 3.12),
            ],
        }
    }

    fn rest_shape(self, n: Vec3) -> (f32, Vec3) {
        let a = n.dot(self.first);
        let b = n.dot(self.second);
        let difference = a * a - b * b;
        let scale = QUADRUPOLE + ASYMMETRY * n.z;
        let gradient =
            2. * scale * (self.first * a - self.second * b) + Vec3::Z * (ASYMMETRY * difference);
        (difference * scale, gradient)
    }

    // A first-order area correction. For spherical harmonics of degree l,
    // the surface Laplacian has eigenvalue -l(l+1).
    pub fn material_direction(self, n: Vec3) -> Vec3 {
        let a = n.dot(self.first);
        let b = n.dot(self.second);
        let planar = 2. * (self.first * a - self.second * b);
        let correction = planar * (QUADRUPOLE / 3.)
            + (planar * n.z + Vec3::Z * (a * a - b * b)) * (ASYMMETRY / 6.);
        (n + correction.reject_from_normalized(n)).normalize()
    }

    pub fn rest_position(self, n: Vec3) -> Vec3 {
        self.origin + n * (self.radius * (1. + self.rest_shape(n).0))
    }
    pub fn wave_bound(self) -> f32 {
        self.waves.iter().map(|wave| wave.amplitude).sum::<f32>() + 0.01
    }

    pub fn radius_at(self, n: Vec3) -> f32 {
        let mut radius = self.radius * (1. + self.rest_shape(n).0);
        for wave in self.waves {
            radius += wave.amplitude * (wave.spatial.dot(n) + wave.phase).sin();
        }
        radius
    }

    pub fn frame(self, n: Vec3) -> (Vec3, Vec3) {
        let (height, slope) = self.rest_shape(n);
        let mut radius = self.radius * (1. + height);
        let mut gradient = self.radius * slope;
        for wave in self.waves {
            let (s, c) = (wave.spatial.dot(n) + wave.phase).sin_cos();
            radius += wave.amplitude * s;
            gradient += wave.spatial * (wave.amplitude * c);
        }
        let normal = (n * radius - gradient.reject_from_normalized(n)).normalize();
        (self.origin + n * radius, normal)
    }

    // Seven vec4 instance attributes for the optical silhouette.
    pub fn append_shadow(self, eye: Vec3, buffer: &mut Vec<f32>) {
        buffer.extend(self.origin.extend(self.radius).to_array());
        buffer.extend(self.first.extend(QUADRUPOLE).to_array());
        buffer.extend(self.second.extend(ASYMMETRY).to_array());
        for wave in self.waves {
            buffer.extend(wave.spatial.extend(wave.phase).to_array());
        }
        buffer.extend(self.waves.map(|w| w.amplitude));
        buffer.push(self.elevation(eye));
    }

    pub fn elevation(self, eye: Vec3) -> f32 {
        let radial = eye - self.origin;
        radial.length() - self.radius_at(radial.normalize_or(Vec3::Z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_surface_matches_its_normals_and_stays_inside_the_streaming_margin() {
        for radius in [80., 100.] {
            for time in [0., 1.4, 9., 120.] {
                let shape = VesicleSurface::new(Vec3::ZERO, radius, 742470, time);
                let mut volume = 0.;
                let mut area = 0.;
                let samples = 4096;
                for i in 0..samples {
                    let z = 2. * (i as f32 + 0.5) / samples as f32 - 1.;
                    let (s, c) = (i as f32 * 2.3999631).sin_cos();
                    let r = (1. - z * z).sqrt();
                    let n = vec3(r * c, r * s, z);
                    let (p, normal) = shape.frame(n);
                    assert!(normal.is_normalized() && n.dot(normal) > 0.85);
                    assert!((p.length() - radius).abs() < MAX_OFFSET);
                    assert!(shape.elevation(p).abs() < 0.001);
                    assert!(p.distance(shape.rest_position(n)) < shape.wave_bound());
                    let (x, y) = n.any_orthonormal_pair();
                    let derivative = |axis: Vec3| {
                        let sample =
                            |sign: f32| shape.frame((n + sign * 0.001 * axis).normalize()).0;
                        sample(1.) - sample(-1.)
                    };
                    assert!(derivative(x).cross(derivative(y)).normalize().dot(normal) > 0.9999);
                    let ratio = p.length() / radius;
                    volume += ratio.powi(3);
                    area += ratio.powi(2) / n.dot(normal);
                }
                let volume_ratio = volume / samples as f32;
                let area_ratio = area / samples as f32;
                eprintln!(
                    "radius {radius} time {time}: relative volume {volume_ratio}, area {area_ratio}"
                );
                assert!((volume_ratio - 1.).abs() < 0.01 && (area_ratio - 1.).abs() < 0.02);
            }
        }
    }
    #[test]
    fn waves_propagate_without_a_longitude_seam() {
        let initial = VesicleSurface::new(Vec3::ZERO, 80., 17, 0.);
        let later = VesicleSurface::new(Vec3::ZERO, 80., 17, 0.5);
        for (a, b) in initial.waves.into_iter().zip(later.waves) {
            let axis = a.spatial.normalize();
            let shift = (a.phase - b.phase) / a.spatial.length();
            assert!(shift > 0. && shift < 1.);
            let n = axis.any_orthonormal_vector();
            let next = n * (1. - shift * shift).sqrt() + axis * shift;
            assert!((a.spatial.dot(n) + a.phase - b.spatial.dot(next) - b.phase).abs() < 0.0001);
        }
        for n in [Vec3::Y, -Vec3::Y, Vec3::X] {
            let left = later.frame((n + Vec3::Z * 0.00001).normalize());
            let right = later.frame((n - Vec3::Z * 0.00001).normalize());
            assert!(left.0.distance(right.0) < 0.003 && left.1.dot(right.1) > 0.9999);
        }
    }
}

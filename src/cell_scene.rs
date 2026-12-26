use glam::{Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};

pub const CELL_RADIUS: f32 = 40.;
pub const NUCLEUS_RADIUS: f32 = 15.;
pub const RIBOSOME: Vec3 = vec3(21., 0., 0.);
const MINT: u32 = 0x39eed9;
const VIOLET: u32 = 0xb489ff;
const RNA: u32 = 0xffb451;
const PROTEIN: u32 = 0xff648e;

// Each WebGL instance contains center.xyz, radius and color.rgb.
#[derive(Default)]
struct Spheres(Vec<f32>);
impl Spheres {
    fn add(&mut self, center: Vec3, radius: f32, color: u32) {
        self.0.extend(center.to_array());
        self.0.push(radius);
        for shift in [16, 8, 0] {
            self.0.push(((color >> shift) & 255) as f32 / 255.);
        }
    }
    fn cluster(&mut self, center: Vec3, radius: f32, color: u32) {
        self.add(center, radius * 0.83, color);
        for index in 0..43 {
            self.add(
                center + sphere_direction(index, 43) * radius * 0.71,
                radius * (0.24 + 0.1 * (index as f32).sin()),
                color,
            );
        }
    }
}

fn sphere_direction(index: i32, count: i32) -> Vec3 {
    let height = 1. - 2. * (index as f32 + 0.5) / count as f32;
    let radius = (1. - height * height).sqrt();
    let (sine, cosine) = (index as f32 * 2.3999631).sin_cos();
    vec3(radius * cosine, height, radius * sine)
}

fn dna_axis(distance: f32) -> Vec3 {
    vec3(distance, 0.36 * distance, 0.45 * (distance * 0.6).sin())
}
fn strand_offset(distance: f32) -> Vec3 {
    let (sine, cosine) = (distance * 1.18).sin_cos();
    vec3(-0.34 * cosine, 0.94 * cosine, sine)
}

fn double_helix(scene: &mut Spheres, origin: Vec3, rotation: Quat, scale: f32) {
    for index in -144..=144 {
        let distance = index as f32 * 0.08;
        let center = origin + rotation * dna_axis(distance) * scale;
        let offset = rotation * strand_offset(distance) * scale;
        scene.add(center + offset, 0.155 * scale, MINT);
        scene.add(center - offset, 0.155 * scale, VIOLET);
        if index % 6 == 0 {
            for step in -10..=10 {
                let tint = if step < 0 { 0xe3baff } else { 0x90ffee };
                scene.add(center + offset * step as f32 / 11., 0.073 * scale, tint);
            }
        }
    }
}

fn membranes(scene: &mut Spheres) {
    for (radius, count, color) in [
        (NUCLEUS_RADIUS, 6400, 0x9881ff),
        (CELL_RADIUS, 12000, 0x227b86),
    ] {
        for index in 0..count {
            let normal = sphere_direction(index, count);
            // Leave a viewing corridor along the initial sight line.
            if normal.z > 0.83 && radius == NUCLEUS_RADIUS {
                continue;
            }
            scene.add(normal * radius, 0.045 * radius / NUCLEUS_RADIUS, color);
            if index % 117 == 0 {
                let tangent = normal.any_orthonormal_vector();
                for bead in 0..16 {
                    let angle = TAU * bead as f32 / 16.;
                    scene.add(
                        normal * radius + (Quat::from_axis_angle(normal, angle) * tangent) * 0.68,
                        0.17,
                        color,
                    );
                }
            }
        }
    }
}

pub fn scenery() -> Vec<f32> {
    let mut scene = Spheres::default();
    double_helix(&mut scene, Vec3::ZERO, Quat::IDENTITY, 1.);
    for index in 0..8 {
        let angle = TAU * index as f32 / 8.;
        let center = vec3(9. * angle.cos(), 9. * angle.sin(), -6.);
        double_helix(&mut scene, center, Quat::from_rotation_z(angle + 1.2), 0.58);
    }
    membranes(&mut scene);
    for index in 0..2800 {
        let radius = 3. + ((index as f32 * 0.618034).fract() * 33.);
        scene.add(
            sphere_direction(index, 2800) * radius,
            0.012 + radius * 0.0015,
            0x85a6c5,
        );
    }
    for index in 0..85 {
        let center = sphere_direction(index, 85) * (19. + (index % 7) as f32 * 2.4);
        if center.distance(RIBOSOME) > 8. && center.truncate().length() > 8. {
            scene.cluster(center, 0.5 + (index % 4) as f32 * 0.24, 0x31688b);
        }
    }
    for index in -65..=65 {
        let distance = index as f32 * 0.13;
        scene.add(RIBOSOME + messenger_path(distance), 0.105, RNA);
    }
    scene.0
}

fn messenger_path(distance: f32) -> Vec3 {
    vec3(distance, 0.13 * distance, 0.38 * (distance * 1.1).sin())
}

pub fn activity(seconds: f32) -> Vec<f32> {
    let mut scene = Spheres::default();
    let progress = (seconds / 16.).rem_euclid(1.);
    let distance = progress * 7. - 3.5;
    let polymerase = dna_axis(distance);
    scene.cluster(polymerase, 1.19, 0xff8762);
    for bead in 0..(progress * 52.) as i32 {
        let length = bead as f32 * 0.115;
        scene.add(
            polymerase
                + vec3(
                    -length * 0.72,
                    length * 0.66 + 0.32 * (length * 2.).sin(),
                    0.75 + 0.45 * length.sin(),
                ),
            0.102,
            RNA,
        );
    }
    let ribosome = RIBOSOME + messenger_path(distance);
    scene.cluster(ribosome + Vec3::Y * 0.54, 1.15, 0x51b7cf);
    scene.cluster(ribosome - Vec3::Y * 0.55, 0.76, VIOLET);
    for bead in 0..(progress * 24.) as i32 {
        let angle = bead as f32 * PI * 0.21;
        scene.add(
            ribosome
                + vec3(
                    -0.65 - angle * 0.31,
                    1. + angle * 0.14 + 0.47 * angle.sin(),
                    0.5 * angle.cos(),
                ),
            0.2,
            PROTEIN,
        );
    }
    scene.0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stations_are_in_distinct_compartments() {
        assert!(dna_axis(11.52).length() + 1.2 < NUCLEUS_RADIUS);
        assert!(RIBOSOME.length() - 3.5 > NUCLEUS_RADIUS);
    }
    #[test]
    fn chains_grow_then_restart() {
        assert!(activity(12.).len() > activity(3.).len());
        assert_eq!(activity(0.), activity(16.));
        assert_eq!(scenery().len() % 7, 0);
    }
}

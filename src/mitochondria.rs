//! Seeded capsules and tubular invaginations. All lengths are in nm.
use crate::morphology::Variation;
use glam::{Quat, Vec3, vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const GAP: f32 = 20.;
pub const HALF: f32 = 528.;
const PITCH: f32 = 96.;
const SECTORS: i32 = 12;
const SECTOR: f32 = TAU / SECTORS as f32;
const MOUTH: f32 = 20.;
const LIP: f32 = 10.;
const NECK: f32 = MOUTH - LIP;
const BEND: f32 = FRAC_PI_2 * LIP;

#[derive(Clone, Copy)]
pub struct Mitochondrion {
    pub center: Vec3,
    pub rotation: Quat,
    pub radius: f32,
    pub seed: u32,
}

#[derive(Clone, Copy)]
pub struct Ring {
    pub x: f32,
    pub radius: f32,
    axial: f32,
    radial: f32,
}

#[derive(Clone, Copy)]
pub struct Crista {
    pub x: f32,
    pub angle: f32,
    pub depth: f32,
    radius: f32,
}

pub type Frame = (Vec3, Vec3);

fn radial(angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    vec3(0., s, c)
}

impl Ring {
    pub fn frame(self, angle: f32) -> Frame {
        let up = radial(angle);
        (
            Vec3::X * self.x + up * self.radius,
            Vec3::X * self.axial + up * self.radial,
        )
    }
}

impl Crista {
    pub fn length(self) -> f32 {
        BEND + self.depth - LIP + FRAC_PI_2 * NECK
    }

    // Quarter-circle lip, cylindrical lumen and hemispherical blind end.
    pub fn profile(self, distance: f32) -> Ring {
        let t = (distance / BEND).min(1.) * FRAC_PI_2;
        let (s, c) = t.sin_cos();
        if distance < BEND {
            Ring {
                x: LIP * (1. - c),
                radius: MOUTH - LIP * s,
                axial: c,
                radial: -s,
            }
        } else {
            let depth = LIP + distance - BEND;
            let (s, c) = ((depth - self.depth).max(0.) / NECK).sin_cos();
            Ring {
                x: depth.min(self.depth) + NECK * s,
                radius: NECK * c.max(0.),
                axial: s,
                radial: -c,
            }
        }
    }

    pub fn frame(self, ring: Ring, azimuth: f32) -> Frame {
        let (s, c) = azimuth.sin_cos();
        let radius = self.radius - ring.x;
        let arc = ring.radius * s;
        let angle = self.angle + arc / radius;
        let up = radial(angle);
        let tangent = vec3(0., up.z, -up.y);
        let point = Vec3::X * (self.x + ring.radius * c) + up * radius;
        // Inverse transpose of the cylindrical mapping, including arc shear.
        let normal = up * (ring.axial + ring.radial * s * arc / radius)
            + (Vec3::X * c + tangent * s) * ring.radial;
        (point, normal.normalize())
    }
}

#[derive(Clone, Copy)]
pub(crate) struct MotorSite {
    pub frame: glam::Affine3A,
    pub phase: f32,
}

impl Mitochondrion {
    pub fn new(center: Vec3, rotation: Quat, seed: u32) -> Self {
        let radius = Variation(seed).between(232., 278.);
        Self {
            center,
            rotation,
            radius,
            seed,
        }
    }
    pub fn local(self, eye: Vec3) -> Vec3 {
        self.rotation.conjugate() * (eye - self.center)
    }
    pub fn world(self, (point, normal): Frame) -> Frame {
        (self.center + self.rotation * point, self.rotation * normal)
    }
    pub fn distance(self, eye: Vec3) -> f32 {
        let p = self.local(eye);
        (p - Vec3::X * p.x.clamp(-HALF, HALF)).length() - self.radius
    }
    pub fn crista(self, row: i32, column: i32) -> Crista {
        let mut random = Variation(
            self.seed
                ^ (row as u32).wrapping_mul(0x7f4a7c15)
                ^ (column.rem_euclid(SECTORS) as u32).wrapping_mul(0x91e10da5),
        );
        let offset = if row == 0 && column.rem_euclid(SECTORS) == 0 {
            0.
        } else {
            1.
        };
        Crista {
            x: row as f32 * PITCH + offset * random.between(-15., 15.),
            angle: column as f32 * SECTOR + offset * random.between(-0.045, 0.045),
            depth: random.between(80., 137.),
            radius: self.radius - GAP,
        }
    }
    // Principal axis along the tube, positive Z toward the matrix.
    pub fn respiratory_frame(self) -> glam::Affine3A {
        self.protein_frame(self.crista(0, 0), 48., 1.14)
    }
    pub fn synthase_frame(self) -> glam::Affine3A {
        self.protein_frame(self.crista(1, 0), 48., -0.65)
    }
    // Stable order by crista, dimer and side. Index zero is the tour anchor.
    pub(crate) fn motor_sites(self) -> Vec<MotorSite> {
        let mut sites = Vec::new();
        for row in -5i32..=5 {
            for column in 0..SECTORS {
                let tube = self.crista(row, column);
                let mut random =
                    Variation(self.seed ^ 0xd504be27 ^ ((row + 5) * SECTORS + column) as u32);
                // Face away from the central complex I and avoid opposing rows.
                let angle = if row <= 0 { std::f32::consts::PI } else { 0. };
                let pitch = random.between(14., 16.);
                let offset = random.between(-0.11, 0.11);
                for slot in -1..=6 {
                    let anchor = row == 1 && column == 0 && slot == 0;
                    let depth = 48. + slot as f32 * pitch;
                    if depth > tube.depth - 11. {
                        break;
                    }
                    // At small radii neighboring tubes converge. Leave room for F1.
                    if tube.radius - depth < 110. {
                        break;
                    }
                    let azimuth = angle
                        + if anchor {
                            0.
                        } else {
                            offset + random.between(-0.035, 0.035)
                        };
                    for side in [-1., 1.] {
                        let mut frame = self.protein_frame(tube, depth, azimuth + side * 0.65);
                        if side > 0. {
                            frame *= glam::Affine3A::from_rotation_z(std::f32::consts::PI);
                        }
                        let reference = anchor && side < 0.;
                        let phase = if reference {
                            0.
                        } else {
                            random.between(0., 12.)
                        };
                        sites.push(MotorSite { frame, phase });
                        if anchor && side > 0. {
                            let last = sites.len() - 1;
                            sites.swap(0, last - 1);
                            sites.swap(1, last);
                        }
                    }
                }
            }
        }
        sites
    }
    fn protein_frame(self, tube: Crista, depth: f32, azimuth: f32) -> glam::Affine3A {
        let (point, normal) = self.world(tube.frame(tube.profile(BEND + depth - LIP), azimuth));
        let along = (self.rotation * -radial(tube.angle))
            .reject_from_normalized(normal)
            .normalize();
        let basis = glam::Mat3::from_cols(along, (-normal).cross(along), -normal);
        glam::Affine3A::from_mat3_translation(basis, point)
    }
    pub fn region(self, eye: Vec3) -> Option<&'static str> {
        let distance = self.distance(eye);
        if distance > 2. {
            return None;
        }
        if distance >= -2. {
            return Some("Outer membrane");
        }
        let depth = -distance - GAP;
        if depth < -2. {
            return Some("Intermembrane space");
        }
        let point = self.local(eye);
        let angle = point.y.atan2(point.z);
        let row = (point.x / PITCH).round() as i32;
        if row.abs() <= 5 {
            let tube = self.crista(row, (angle / SECTOR).round() as i32);
            let arc = (angle - tube.angle) * (tube.radius - depth);
            let transverse = (point.x - tube.x).hypot(arc);
            if transverse <= MOUTH + 2. {
                let wall = if depth < LIP {
                    LIP - (MOUTH - transverse.min(MOUTH)).hypot(LIP - depth)
                } else {
                    transverse.hypot((depth - tube.depth).max(0.)) - NECK
                };
                return Some(if wall.abs() <= 2. {
                    "Inner membrane"
                } else if wall < 0. {
                    "Crista lumen"
                } else {
                    "Mitochondrial matrix"
                });
            }
        }
        Some(if depth <= 2. {
            "Inner membrane"
        } else {
            "Mitochondrial matrix"
        })
    }
    pub fn opening(self, x: f32, angle: f32) -> bool {
        let row = (x / PITCH).round() as i32;
        if row.abs() > 5 {
            return false;
        }
        let tube = self.crista(row, (angle / SECTOR).round() as i32);
        (x - tube.x).powi(2) + ((angle - tube.angle) * tube.radius).powi(2) < MOUTH * MOUTH
    }
    pub fn shell(radius: f32, distance: f32) -> Ring {
        let t = ((distance.abs() - HALF).max(0.) / radius).min(FRAC_PI_2);
        let (s, c) = t.sin_cos();
        Ring {
            x: distance.clamp(-HALF, HALF) + distance.signum() * radius * s,
            radius: radius * c.max(0.),
            axial: distance.signum() * s,
            radial: c,
        }
    }

    pub fn mesh(self) -> Vec<f32> {
        let mut vertices = Vec::new();
        // Join strips only through degenerate triangles.
        let mut strip = |count: usize, sample: &mut dyn FnMut(usize, usize) -> Frame| {
            for i in 0..=count {
                for side in 0..2 {
                    let (point, normal) = self.world(sample(i % count, side));
                    if i == 0 && side == 0 && !vertices.is_empty() {
                        vertices.extend_from_within(vertices.len() - 6..);
                        vertices.extend(point.to_array());
                        vertices.extend(normal.to_array());
                    }
                    vertices.extend(point.to_array());
                    vertices.extend(normal.to_array());
                }
            }
        };
        const EDGE: usize = 5;
        const STEPS: usize = EDGE * 4;
        for inner in [false, true] {
            let radius = self.radius - if inner { GAP } else { 0. };
            for i in -16_i32..=16 {
                if inner && i == 0 {
                    continue;
                }
                let arc = |n: i32| {
                    if n == 0 {
                        0.
                    } else {
                        n.signum() as f32 * (HALF + (n.abs() - 1) as f32 * radius * FRAC_PI_2 / 16.)
                    }
                };
                let a = if i == 0 { -HALF } else { arc(i) };
                let b = if i == 0 { HALF } else { arc(i + i.signum()) };
                strip(EDGE * SECTORS as usize, &mut |j, side| {
                    Self::shell(radius, [a, b][side])
                        .frame(j as f32 * SECTOR / EDGE as f32 - SECTOR * 0.5)
                });
            }
        }
        for row in -5..=5 {
            for column in 0..SECTORS {
                let tube = self.crista(row, column);
                // Connect each tile's perimeter to the circular mouth, then
                // continue down the same profile used by molecular sites.
                let perimeter = |j: usize| {
                    let t = (j % EDGE) as f32 / EDGE as f32 - 0.5;
                    let (x, y) = match j / EDGE {
                        0 => (0.5, t),
                        1 => (-t, 0.5),
                        2 => (-0.5, -t),
                        _ => (t, -0.5),
                    };
                    let x = (row as f32 + x) * PITCH;
                    let angle = (column as f32 + y) * SECTOR;
                    let azimuth = ((angle - tube.angle) * tube.radius).atan2(x - tube.x);
                    (Self::shell(tube.radius, x).frame(angle), azimuth)
                };
                strip(STEPS, &mut |j, side| {
                    let (rim, azimuth) = perimeter(j);
                    if side == 0 {
                        rim
                    } else {
                        tube.frame(tube.profile(0.), azimuth)
                    }
                });
                for k in 0..13 {
                    strip(STEPS, &mut |j, side| {
                        let d = match k + side {
                            n @ 0..=6 => BEND * n as f32 / 6.,
                            n => tube.length() - FRAC_PI_2 * NECK * (13 - n) as f32 / 6.,
                        };
                        tube.frame(tube.profile(d), perimeter(j).1)
                    });
                }
            }
        }
        vertices
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paired_motors_face_the_matrix_and_preserve_identity() {
        for seed in 0..20 {
            let body = Mitochondrion::new(Vec3::ZERO, Quat::IDENTITY, seed);
            let sites = body.motor_sites();
            assert_eq!(sites[0].frame, body.synthase_frame());
            assert_eq!(sites[0].phase, 0.);
            assert!(sites.len() >= 528 && sites.len().is_multiple_of(2));
            for pair in sites.chunks_exact(2) {
                let a = pair[0].frame;
                let b = pair[1].frame;
                let spacing = Vec3::from(a.translation - b.translation).length();
                assert!((11.5..12.6).contains(&spacing));
                for site in pair {
                    assert_eq!(
                        body.region(site.frame.transform_point3(Vec3::ZERO)),
                        Some("Inner membrane")
                    );
                    assert_eq!(
                        body.region(site.frame.transform_point3(Vec3::Z * 12.)),
                        Some("Mitochondrial matrix")
                    );
                    assert_eq!(
                        body.region(site.frame.transform_point3(-Vec3::Z * 4.)),
                        Some("Crista lumen")
                    );
                }
            }
        }
    }

    #[test]
    fn continuous_inner_surface_from_boundary_to_blind_end() {
        let body = Mitochondrion::new(Vec3::ZERO, Quat::IDENTITY, 17);
        for (row, sector) in [(0, 0), (-5, 11), (5, 7)] {
            let tube = body.crista(row, sector);
            for angle in [0., 1., 2.5, 4.8] {
                let (mouth, normal) = tube.frame(tube.profile(0.), angle);
                let shell =
                    Mitochondrion::shell(body.radius - GAP, mouth.x).frame(mouth.y.atan2(mouth.z));
                assert!(mouth.distance(shell.0) < 0.001 && normal.dot(shell.1) > 0.999);
                let mut last = (mouth, normal);
                for step in 1..=500 {
                    let d = tube.length() * step as f32 / 500.;
                    let frame = tube.frame(tube.profile(d), angle);
                    assert!(frame.0.distance(last.0) < 0.42);
                    assert!(frame.1.is_normalized() && frame.1.dot(last.1) > 0.998);
                    assert_eq!(body.region(frame.0), Some("Inner membrane"));
                    last = frame;
                }
                let end = Vec3::X * tube.x + radial(tube.angle) * (tube.radius - tube.depth - NECK);
                assert!(last.0.distance(end) < 0.001);
            }
        }
    }

    #[test]
    fn lumen_is_open_to_the_gap_and_closed_toward_matrix() {
        let body = Mitochondrion::new(Vec3::ZERO, Quat::IDENTITY, 17);
        let tube = body.crista(0, 0);
        assert_eq!(
            body.region(Vec3::Z * (tube.radius + GAP * 0.5)),
            Some("Intermembrane space")
        );
        assert!(body.opening(0., 0.) && body.opening(0., TAU));
        for i in 0..=100 {
            assert_eq!(
                body.region(Vec3::Z * (tube.radius - tube.depth * i as f32 / 100.)),
                Some("Crista lumen")
            );
        }
        assert_eq!(
            body.region(Vec3::Z * (tube.radius - tube.depth - NECK - 4.)),
            Some("Mitochondrial matrix")
        );
    }
}

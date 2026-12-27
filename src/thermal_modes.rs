//! Reduced thermal motion. Template modes are filtered once, independently
//! of the camera, the surface material and the number of molecule copies.
use crate::{
    covalent_topology::{BondKind, BondOrder, Bonds},
    morphology::Variation,
};
use glam::{Mat3, Vec3};

pub const FULL_ATOMIC_RANGE: f32 = 16.;
pub const ATOMIC_RANGE: f32 = 24.;
pub const FULL_COLLECTIVE_RANGE: f32 = 22.;
pub const RANGE: f32 = 28.;

fn fade(distance: f32, inner: f32, outer: f32) -> f32 {
    let t = ((outer - distance) / (outer - inner)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub fn atomic_weight(distance: f32) -> f32 {
    fade(distance, FULL_ATOMIC_RANGE, ATOMIC_RANGE)
}

/// Long transverse modes are sampled in world space. Adjacent atoms and
/// junctions in different instances therefore share the same displacement.
pub struct CollectiveMotion {
    pub(crate) phase: Vec3,
}

impl CollectiveMotion {
    pub fn new(time: f32) -> Self {
        Self {
            phase: Vec3::new(
                8.3 * time + 0.6 * (3.1 * time).sin(),
                -10.1 * time + 0.8 * (2.3 * time).sin(),
                6.7 * time + 0.9 * (4.3 * time).sin(),
            ),
        }
    }

    pub fn sample(&self, point: Vec3, distance: f32) -> Vec3 {
        let phase = Vec3::new(point.y * 0.52, point.z * 0.63, point.x * 0.47) + self.phase;
        let gain = 0.018 + 0.034 * (1. - fade(distance, 1., 8.));
        Vec3::new(phase.x.sin(), phase.y.sin(), phase.z.sin())
            * (gain * fade(distance, FULL_COLLECTIVE_RANGE, RANGE))
    }
}

fn stiffness(kind: BondKind) -> f32 {
    if kind.aromatic {
        return 0.95;
    }
    match kind.order {
        BondOrder::Single => 0.55,
        BondOrder::Double => 1.35,
        BondOrder::Triple => 2.1,
    }
}

pub struct ThermalModes(Vec<Mat3>);

impl ThermalModes {
    pub fn new(count: usize, bonds: &Bonds) -> Self {
        // Solve (I + L) u = noise for three independent vector fields.
        // L is the stiffness-weighted graph Laplacian. A fixed sweep count
        // bounds preparation cost and avoids any per-frame iterative solve.
        let mut random = Variation(0x3729a1c5);
        let drive: Vec<_> = (0..count)
            .map(|_| Mat3::from_cols(random.direction(), random.direction(), random.direction()))
            .collect();
        let mut diagonal = vec![1.; count];
        for &(a, b, kind) in bonds {
            let weight = stiffness(kind);
            diagonal[a] += weight;
            diagonal[b] += weight;
        }
        let mut modes = drive.clone();
        let mut next = drive.clone();
        for _ in 0..16 {
            next.copy_from_slice(&drive);
            for &(a, b, kind) in bonds {
                let weight = stiffness(kind);
                next[a] += modes[b] * weight;
                next[b] += modes[a] * weight;
            }
            for (mode, &scale) in next.iter_mut().zip(&diagonal) {
                *mode *= scale.recip();
            }
            std::mem::swap(&mut modes, &mut next);
        }
        Self(modes)
    }

    /// Three RGBA texels per mode, in GLSL column order.
    pub fn texture_data(&self) -> Vec<f32> {
        let mut data = Vec::with_capacity(self.0.len() * 12);
        for mode in &self.0 {
            for column in [mode.x_axis, mode.y_axis, mode.z_axis] {
                data.extend(column.extend(0.).to_array());
            }
        }
        data
    }

    pub fn sample(&self, id: usize, wave: Vec3) -> Vec3 {
        self.0[id] * wave
    }

    pub fn offset(
        &self,
        id: usize,
        point: Vec3,
        eye: Vec3,
        wave: Vec3,
        collective: &CollectiveMotion,
    ) -> Vec3 {
        let squared = point.distance_squared(eye);
        if squared >= RANGE * RANGE {
            return Vec3::ZERO;
        }
        let distance = squared.sqrt();
        let shared = collective.sample(point, distance);
        if distance >= ATOMIC_RANGE {
            return shared;
        }
        shared + self.sample(id, wave) * atomic_weight(distance)
    }
}

pub fn thermal_wave(time: f32, phase: f32) -> Vec3 {
    Vec3::new(
        (43. * time + phase).sin(),
        (57. * time + 3. * phase).sin(),
        (71. * time - 7. * phase).sin(),
    ) * 0.006
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cascades_share_motion_across_molecules_and_stop_at_the_horizon() {
        let field = CollectiveMotion::new(1.);
        let modes = ThermalModes::new(2, &vec![(0, 1, BondKind::SINGLE)]);
        let sample = |id, distance| {
            modes.offset(
                id,
                Vec3::X * distance,
                Vec3::ZERO,
                thermal_wave(1., 0.5),
                &field,
            )
        };
        assert_eq!(atomic_weight(16.), 1.);
        assert!(atomic_weight(22.) > 0.);
        assert_ne!(sample(0, 22.), sample(1, 22.));
        assert_eq!(sample(0, 25.), sample(1, 25.));
        assert!(sample(0, 25.).length() > 0.01);
        assert_eq!(sample(0, RANGE), Vec3::ZERO);
        for boundary in [
            FULL_ATOMIC_RANGE,
            ATOMIC_RANGE,
            FULL_COLLECTIVE_RANGE,
            RANGE,
        ] {
            assert!(sample(0, boundary - 0.001).distance(sample(0, boundary + 0.001)) < 0.0002);
        }
    }

    #[test]
    fn stronger_bonds_reduce_rms_stretch_under_identical_drive() {
        let rms = |order, aromatic| {
            let modes = ThermalModes::new(2, &vec![(0, 1, BondKind { order, aromatic })]);
            let length = 0.15;
            let mut sum = 0.;
            for frame in 0..600 {
                let wave = thermal_wave(frame as f32 / 120., 0.32);
                let delta = Vec3::X * length + modes.sample(1, wave) - modes.sample(0, wave);
                sum += (delta.length() - length).powi(2);
            }
            (sum / 600.).sqrt()
        };
        let values = [
            rms(BondOrder::Single, false),
            rms(BondOrder::Single, true),
            rms(BondOrder::Double, false),
            rms(BondOrder::Triple, false),
        ];
        println!("RMS bond stretch in nm: {values:?}");
        assert!(values.windows(2).all(|pair| pair[0] > pair[1]));
        assert_eq!(values[1], rms(BondOrder::Double, true));
    }
}

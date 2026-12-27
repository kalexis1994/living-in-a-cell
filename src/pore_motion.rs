//! Reduced elastic network for the two faces and waist of a nuclear pore.
//! Positions, velocities and exchanged impulses are in world axes.
use crate::{nuclear_envelope::SEPARATION, plasma_membrane::leaflet_flow};
use glam::{Mat3, Vec3};
use std::f32::consts::FRAC_PI_4;

const MASS: f32 = 48.;
const RING_STIFFNESS: f32 = 680.;
const BRIDGE_STIFFNESS: f32 = 1100.;
const CONTACT_STIFFNESS: f32 = 18.;
const DRAG: f32 = 5.;
const LIMIT: f32 = 0.26;

#[derive(Default)]
pub struct PoreMotion {
    pub offsets: [Vec3; 24],
    velocity: [Vec3; 24],
    impulses: [Vec3; 24],
    previous: Option<f32>,
    dt: f32,
}

// The GPU interpolates these same two material coordinates.
pub fn coordinates(local: Vec3) -> (f32, f32) {
    let angle = (local.y.atan2(local.x) / FRAC_PI_4).rem_euclid(8.);
    (angle, (local.z / (SEPARATION * 0.5)).clamp(-1., 1.))
}

fn weights(local: Vec3) -> [(usize, f32); 4] {
    let (angle, height) = coordinates(local);
    let a = angle as usize % 8;
    let b = (a + 1) % 8;
    let next = if height < 0. { 0 } else { 16 };
    let t = angle.fract();
    let w = height.abs();
    [
        (8 + a, (1. - t) * (1. - w)),
        (8 + b, t * (1. - w)),
        (next + a, (1. - t) * w),
        (next + b, t * w),
    ]
}

impl PoreMotion {
    pub fn displacement(&self, local: Vec3) -> Vec3 {
        weights(local)
            .into_iter()
            .map(|(i, w)| self.offsets[i] * w)
            .sum()
    }

    pub fn exchange(&mut self, local: Vec3, normal: Vec3, travel: Vec3) -> Vec3 {
        let extension = (travel - self.displacement(local)).reject_from_normalized(normal);
        let impulse = extension.clamp_length_max(0.45) * (self.dt * CONTACT_STIFFNESS);
        for (index, weight) in weights(local) {
            self.impulses[index] += impulse * weight;
        }
        -impulse
    }

    pub fn advance(&mut self, time: f32, origin: Vec3, basis: Mat3) {
        let elapsed = time - self.previous.replace(time).unwrap_or(time);
        if !(0. ..=0.5).contains(&elapsed) {
            *self = Self {
                previous: Some(time),
                ..Self::default()
            };
            return;
        }
        self.dt = elapsed.min(0.05);
        if self.dt == 0. {
            return;
        }
        for i in 0..24 {
            self.velocity[i] += self.impulses[i] / MASS;
            self.impulses[i] = Vec3::ZERO;
        }
        // Unresolved bilayers contribute the same lateral flow used by the
        // lipid solver, sampled on each side even when a face is out of view.
        let mut boundary = [Vec3::ZERO; 24];
        for spoke in 0..8 {
            let (s, c) = (spoke as f32 * FRAC_PI_4).sin_cos();
            for (row, side) in [(0, -1.), (16, 1.)] {
                let point = origin + basis * Vec3::new(60. * c, 60. * s, side * SEPARATION * 0.5);
                boundary[row + spoke] =
                    leaflet_flow(point, side, time).reject_from_normalized(basis.z_axis);
            }
        }
        let steps = (self.dt * 120.).ceil() as usize;
        let dt = self.dt / steps as f32;
        for _ in 0..steps {
            let mut forces = [Vec3::ZERO; 24];
            for i in 0..24 {
                let next = i / 8 * 8 + (i + 1) % 8;
                let circumferential = (self.offsets[next] - self.offsets[i]) * RING_STIFFNESS;
                forces[i] += circumferential;
                forces[next] -= circumferential;
                if i < 16 {
                    let bridge = (self.offsets[i + 8] - self.offsets[i]) * BRIDGE_STIFFNESS;
                    forces[i] += bridge;
                    forces[i + 8] -= bridge;
                }
                if !(8..16).contains(&i) {
                    forces[i] += (boundary[i] - self.offsets[i]) * 900.;
                }
            }
            let damping = (-dt * DRAG).exp();
            for (i, force) in forces.into_iter().enumerate() {
                self.velocity[i] = (self.velocity[i] + force * (dt / MASS)) * damping;
                self.offsets[i] = (self.offsets[i] + self.velocity[i] * dt).clamp_length_max(LIMIT);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lipid_pull_is_reciprocal_and_propagates_to_the_opposite_face() {
        for side in [-1., 1.] {
            let mut pulled = PoreMotion::default();
            let mut control = PoreMotion::default();
            let point = Vec3::new(54., 2., side * SEPARATION * 0.5);
            for state in [&mut pulled, &mut control] {
                state.advance(0., Vec3::ZERO, Mat3::IDENTITY);
                state.advance(0.02, Vec3::ZERO, Mat3::IDENTITY);
            }
            let reaction = pulled.exchange(point, Vec3::Z, 0.3 * Vec3::X);
            assert!(reaction.x < 0.);
            assert!((pulled.impulses.iter().copied().sum::<Vec3>() + reaction).length() < 1e-6);
            let opposite = Vec3::new(point.x, point.y, -point.z);
            let mut transmitted = 0_f32;
            for step in 2..40 {
                for state in [&mut pulled, &mut control] {
                    state.advance(step as f32 * 0.02, Vec3::ZERO, Mat3::IDENTITY);
                }
                transmitted = transmitted.max(
                    pulled
                        .displacement(opposite)
                        .distance(control.displacement(opposite)),
                );
            }
            assert!(transmitted > 1e-6);
        }
    }

    #[test]
    fn paused_and_suspended_pores_do_not_accumulate_kicks() {
        let mut state = PoreMotion::default();
        for i in 0..200 {
            state.advance(i as f32 * 0.05, Vec3::ZERO, Mat3::IDENTITY);
            assert!(state.offsets.iter().all(|p| p.length() <= LIMIT + 1e-6));
        }
        let time = state.previous.unwrap();
        let before = state.offsets;
        assert!(before.iter().any(|p| p.length() > 0.01));
        state.advance(time, Vec3::ZERO, Mat3::IDENTITY);
        assert_eq!(before, state.offsets);
        assert_eq!(state.exchange(Vec3::X, Vec3::Y, Vec3::X), Vec3::ZERO);
        assert!(
            state
                .displacement(Vec3::new(50., 0.0001, 0.))
                .distance(state.displacement(Vec3::new(50., -0.0001, 0.)))
                < 1e-5
        );
        state.advance(time + 1., Vec3::ZERO, Mat3::IDENTITY);
        assert_eq!(state.offsets, [Vec3::ZERO; 24]);
    }
}

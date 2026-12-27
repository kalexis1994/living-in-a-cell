//! Damped elastic propagation in material coordinates. Inputs are end
//! displacements in nm. The caller maps the resulting field onto its geometry.
use glam::Vec3;

#[derive(Clone, Copy, serde::Deserialize)]
pub struct Material {
    pub rigidity: f32,
    pub mass_per_nm: f32,
    pub drag_per_nm: f32,
}

/// World-space impulses exerted by the strand on prescribed endpoints.
/// The surrounding solvent takes the drag impulse separately.
#[derive(Clone, Copy, Default)]
pub struct EndImpulses {
    pub start: Vec3,
    pub end: Vec3,
}

/// Sum all attachments about one center of mass before updating the body.
#[derive(Clone, Copy, Default)]
pub struct BodyImpulse {
    pub linear: Vec3,
    pub angular: Vec3,
}

impl BodyImpulse {
    pub fn add_at(&mut self, lever: Vec3, impulse: Vec3) {
        self.linear += impulse;
        self.angular += lever.cross(impulse);
    }
    pub fn apply(self, velocity: &mut Vec3, spin: &mut Vec3, mass: f32, inertia: f32) {
        *velocity += self.linear / mass;
        *spin += self.angular / inertia;
    }
}

/// Small displacements around a prescribed rest pose. Velocities receive
/// attachment impulses and relax under the host's confinement and drag.
#[derive(Default)]
pub struct Recoil {
    pub offset: Vec3,
    pub tilt: Vec3,
    velocity: Vec3,
    spin: Vec3,
}

impl Recoil {
    pub fn kick(&mut self, impulse: BodyImpulse, mass: f32, inertia: f32) {
        impulse.apply(&mut self.velocity, &mut self.spin, mass, inertia);
    }
    pub fn drift(&mut self, dt: f32, restoring_rate_squared: f32, drag_rate: f32) {
        let decay = (-dt * drag_rate).exp();
        self.velocity = (self.velocity - self.offset * (restoring_rate_squared * dt)) * decay;
        self.spin = (self.spin - self.tilt * (restoring_rate_squared * dt)) * decay;
        self.offset += self.velocity * dt;
        self.tilt += self.spin * dt;
    }
}

#[derive(Clone)]
pub struct ElasticStrand {
    displacement: Vec<Vec3>,
    velocity: Vec<Vec3>,
    lengths: Vec<f32>,
    node_mass: Vec<f32>,
    material: Material,
    step_limit: f32,
}

impl ElasticStrand {
    pub fn new(lengths: Vec<f32>, material: Material) -> Self {
        assert!(material.mass_per_nm > 0. && material.rigidity > 0. && material.drag_per_nm >= 0.);
        assert!(!lengths.is_empty() && lengths.iter().all(|l| l.is_finite() && *l > 0.));
        let speed = (material.rigidity / material.mass_per_nm).sqrt();
        let step_limit = 0.4 * lengths.iter().copied().fold(f32::INFINITY, f32::min) / speed;
        let count = lengths.len() + 1;
        Self {
            displacement: vec![Vec3::ZERO; count],
            velocity: vec![Vec3::ZERO; count],
            node_mass: lengths
                .windows(2)
                .map(|pair| 0.5 * (pair[0] + pair[1]) * material.mass_per_nm)
                .collect(),
            lengths,
            material,
            step_limit,
        }
    }

    /// Lump folded material at an internal node, keeping the same drag/mass ratio.
    pub fn attach_length(&mut self, node: usize, length: f32) {
        assert!(length >= 0.);
        self.node_mass[node - 1] += length * self.material.mass_per_nm;
    }

    pub fn at(&self, index: usize) -> Vec3 {
        self.displacement[index]
    }

    pub fn force(&self, edge: usize) -> Vec3 {
        (self.displacement[edge + 1] - self.displacement[edge])
            * (self.material.rigidity / self.lengths[edge])
    }

    pub fn advance(&mut self, seconds: f32, ends: [Vec3; 2], viscosity: f32) -> EndImpulses {
        self.integrate(seconds, ends[0], Some(ends[1]), viscosity)
    }

    /// Drive only the first node. The last node has half an edge of mass
    /// and no external traction. Rebase after each step to avoid accumulating
    /// large coordinates. Velocities remain in the solvent frame.
    pub fn advance_free(&mut self, seconds: f32, root_delta: Vec3, viscosity: f32) -> Vec3 {
        let impulses = self.integrate(seconds, root_delta, None, viscosity);
        let origin = self.displacement[0];
        for value in &mut self.displacement {
            *value -= origin;
        }
        impulses.start
    }

    /// Apply an external impulse to a mobile node of a free-ended strand.
    pub fn kick_free_node(&mut self, node: usize, impulse: Vec3) {
        assert!((1..=self.lengths.len()).contains(&node));
        let mass = if node == self.lengths.len() {
            0.5 * self.lengths[node - 1] * self.material.mass_per_nm
        } else {
            self.node_mass[node - 1]
        };
        self.velocity[node] += impulse / mass;
    }

    pub fn strain(&self, edge: usize) -> Vec3 {
        (self.displacement[edge + 1] - self.displacement[edge]) / self.lengths[edge]
    }

    pub fn clear_motion(&mut self) {
        self.displacement.fill(Vec3::ZERO);
        self.velocity.fill(Vec3::ZERO);
    }

    fn integrate(
        &mut self,
        seconds: f32,
        root: Vec3,
        end: Option<Vec3>,
        viscosity: f32,
    ) -> EndImpulses {
        let mut impulses = EndImpulses::default();
        if seconds <= 0. {
            return impulses;
        }
        let last = self.lengths.len();
        let steps = (seconds / self.step_limit).ceil() as usize;
        let dt = seconds / steps as f32;
        let decay = (-dt * viscosity * self.material.drag_per_nm / self.material.mass_per_nm).exp();
        if let Some(fixed) = end {
            self.displacement[last] = fixed;
        }
        for step in 1..=steps {
            self.displacement[0] = if end.is_some() {
                root
            } else {
                root * (step as f32 / steps as f32)
            };
            let mut previous = self.force(0);
            // Use exactly the forces consumed by the neighboring nodes,
            // before velocity damping or any node displacement.
            impulses.start += previous * dt;
            for i in 1..last {
                let next = self.force(i);
                let mass = self.node_mass[i - 1];
                self.velocity[i] = (self.velocity[i] + (next - previous) * (dt / mass)) * decay;
                previous = next;
            }
            if end.is_some() {
                impulses.end -= previous * dt;
            } else {
                let mass = 0.5 * self.lengths[last - 1] * self.material.mass_per_nm;
                self.velocity[last] = (self.velocity[last] - previous * (dt / mass)) * decay;
                self.displacement[last] += self.velocity[last] * dt;
            }
            for i in 1..last {
                self.displacement[i] += self.velocity[i] * dt;
            }
        }
        impulses
    }
}

/// A tethered degree of freedom with viscous relaxation and thermal forcing.
/// The direction sample is isotropic with unit length (variance 1/3 per axis).
#[derive(serde::Deserialize)]
pub struct Compliance {
    mass: f32,
    drag: f32,
    stiffness: f32,
    thermal_energy: f32,
}

#[derive(Default)]
pub struct Tether {
    pub offset: Vec3,
    velocity: Vec3,
}

impl Tether {
    pub fn advance(
        &mut self,
        material: &Compliance,
        force: Vec3,
        direction: Vec3,
        dt: f32,
        viscosity: f32,
    ) {
        let decay = (-dt * viscosity * material.drag / material.mass).exp();
        let kick = (3. * material.thermal_energy * (1. - decay * decay) / material.mass).sqrt();
        self.velocity += (force - self.offset * material.stiffness) * (dt / material.mass);
        self.velocity = self.velocity * decay + direction * kick;
        self.offset += self.velocity * dt;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundary_impulses_balance_strand_momentum_across_substeps() {
        let material = Material {
            rigidity: 240.,
            mass_per_nm: 0.45,
            drag_per_nm: 0.,
        };
        for free in [true, false] {
            let mut chain = ElasticStrand::new(vec![0.4, 0.7, 0.8], material);
            chain.attach_length(1, 0.3);
            let mut total = Vec3::ZERO;
            for i in 0..60 {
                let drive = Vec3::Y * (0.04 * (i as f32 * 0.3).sin());
                if free {
                    total += chain.advance_free(0.025, drive, 1.);
                } else {
                    let impulse = chain.advance(0.025, [drive, Vec3::X * 0.02], 1.);
                    total += impulse.start + impulse.end;
                }
                let mut momentum =
                    chain.velocity[1] * chain.node_mass[0] + chain.velocity[2] * chain.node_mass[1];
                if free {
                    momentum += chain.velocity[3] * 0.4 * material.mass_per_nm;
                }
                assert!((total + momentum).length() < 1e-5);
            }
        }
    }

    #[test]
    fn two_chains_can_rotate_a_body_without_translating_it() {
        let mut load = BodyImpulse::default();
        load.add_at(Vec3::X, Vec3::Y);
        load.add_at(-Vec3::X, -Vec3::Y);
        let (mut v, mut w) = (Vec3::ZERO, Vec3::ZERO);
        load.apply(&mut v, &mut w, 2., 4.);
        assert_eq!(v, Vec3::ZERO);
        assert_eq!(w, Vec3::Z * 0.5);
    }

    #[test]
    fn free_end_receives_a_disturbance_only_through_neighbors() {
        let mut strand = ElasticStrand::new(
            vec![1.; 8],
            Material {
                rigidity: 100.,
                mass_per_nm: 1.,
                drag_per_nm: 4.,
            },
        );
        strand.advance_free(0.01, Vec3::Y, 1.);
        assert!(strand.force(0).y < 0.);
        assert_eq!(strand.force(7), Vec3::ZERO);
        let mut peak = 0_f32;
        for _ in 0..1200 {
            strand.advance_free(0.01, Vec3::ZERO, 1.);
            peak = peak.max(strand.strain(7).length());
        }
        assert!(peak > 0.001 && strand.at(8).length() < 0.001);
    }

    #[test]
    fn response_propagates_and_depends_on_material_and_drag() {
        let run = |rigidity, drag| {
            let mut strand = ElasticStrand::new(
                vec![1.; 10],
                Material {
                    rigidity,
                    mass_per_nm: 1.,
                    drag_per_nm: drag,
                },
            );
            strand.advance(0.01, [Vec3::X, Vec3::ZERO], 1.);
            assert!(strand.at(1).x > 0.);
            assert_eq!(strand.at(5), Vec3::ZERO);
            for _ in 0..49 {
                strand.advance(0.01, [Vec3::X, Vec3::ZERO], 1.);
            }
            let mid = strand.at(5).x;
            for _ in 0..2000 {
                strand.advance(0.01, [Vec3::ZERO; 2], 1.);
            }
            assert!(strand.at(5).length() < 0.001);
            mid
        };
        let reference = run(100., 3.);
        assert!(reference > run(50., 3.));
        assert!(reference > run(100., 10.));
    }
}

//! Reduced coordinates for one isolated 1KX5 particle. All displacements are
//! relative to the bound structure. A pair shares its frame across both strands.
use super::{AtomBlock, Placement, atom_blocks};
use crate::chromatin_arm::histone_tail::Tail;
use crate::morphology::Variation;
use glam::{Quat, Vec3, vec3};

pub(super) const CENTER: Vec3 = vec3(80., 0., 0.);
const PAIRS: usize = 147;
const DYAD: usize = PAIRS / 2;
const TETRAMER: usize = PAIRS;
const FIRST_DIMER: usize = PAIRS + 1;
const SECOND_DIMER: usize = PAIRS + 2;
const GROUPS: usize = PAIRS + 3;
const STEP: f64 = 1. / 240.;

#[derive(serde::Deserialize)]
struct Mechanics {
    pair_mass: f32,
    histone_mass: f32,
    backbone_stiffness: f32,
    docking_stiffness: f32,
    contact_stiffness: f32,
    capture_nm: f32,
    drag_rate: f32,
    thermal_energy: f32,
    tail_flexibility: f32,
    confinement: f32,
    alignment_stiffness: f32,
    exposure_pairs: f32,
    bend_drive: f32,
    bend_drag: f32,
    cooperativity: f32,
}

#[derive(Clone, Copy, Default)]
struct Body {
    offset: Vec3,
    velocity: Vec3,
}

// Each free group translates and tumbles around its own reference centroid.
#[derive(Clone, Copy, Default)]
struct Spin {
    angle: Vec3,
    velocity: Vec3,
}

const FREE_OFFSETS: [Vec3; 3] = [
    vec3(0.6, -5., -0.5),
    vec3(-5.2, -3.5, 2.8),
    vec3(5.7, -3.1, 0.3),
];

fn smooth_fraction(value: f32) -> f32 {
    let t = value.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

struct Motion {
    noise: Variation,
    spin: [Spin; 3],
    elapsed: f64,
    bodies: [Body; GROUPS],
    bend: [f32; PAIRS],
    angular_speed: [f32; PAIRS],
    engaged: [bool; 3],
    pending_steps: f64,
}

impl Motion {
    fn new(seed: u32, physics: &Mechanics) -> Self {
        let mut noise = Variation(seed ^ 0x981f5a1b);
        let mut bodies = [Body::default(); GROUPS];
        let mut spin = [Spin::default(); 3];
        for (slot, offset) in FREE_OFFSETS.into_iter().enumerate() {
            let body = &mut bodies[PAIRS + slot];
            let speed = (physics.thermal_energy / physics.mass(PAIRS + slot)).sqrt();
            body.offset = offset + noise.direction() * physics.capture_nm;
            body.velocity = noise.direction() * speed;
            spin[slot].angle = noise.direction() * noise.between(0.18, 0.48);
            spin[slot].velocity = noise.direction() * speed * 0.5;
        }
        Self {
            bodies,
            noise,
            spin,
            bend: [0.; PAIRS],
            angular_speed: [0.; PAIRS],
            engaged: [false; 3],
            pending_steps: 0.,
            elapsed: 0.,
        }
    }
}

impl Mechanics {
    fn mass(&self, group: usize) -> f32 {
        match group {
            TETRAMER => 4. * self.histone_mass,
            FIRST_DIMER | SECOND_DIMER => 2. * self.histone_mass,
            _ => self.pair_mass,
        }
    }
}

pub(super) struct Assembly {
    seed: u32,
    centers: [Vec3; 3],
    gyration_squared: [f32; 3],
    physics: Mechanics,
    motion: Motion,
    path: Vec<Vec3>,
    turns: [f32; PAIRS],
    joints: Vec<Vec<(Vec3, Vec3)>>,
    pub groups: Vec<usize>,
    pub blocks: Vec<AtomBlock>,
    pub poses: Vec<Placement>,
    tails: Vec<(usize, Tail)>,
}

impl Assembly {
    pub fn new(pdb: &str, atlas: &[f32], path: Vec<Vec3>, seed: u32) -> Result<Self, String> {
        let mut groups = Vec::new();
        for row in pdb
            .lines()
            .filter(|l| l.starts_with("ATOM  ") && l.len() >= 78 && l.is_ascii())
        {
            let group = match &row[21..22] {
                "A" | "B" | "E" | "F" => TETRAMER,
                "C" | "D" => FIRST_DIMER,
                "G" | "H" => SECOND_DIMER,
                chain => {
                    let residue = row[22..26]
                        .trim()
                        .parse::<i32>()
                        .map_err(|_| "Invalid DNA pair")?;
                    if residue.abs() > DYAD as i32 {
                        return Err("Invalid dyad offset".into());
                    }
                    (DYAD as i32 + if chain == "I" { residue } else { -residue }) as usize
                }
            };
            groups.push(group);
        }
        // Order each phosphodiester link from the dyad toward the free end.
        let mut joints = vec![Vec::new(); PAIRS];
        let point = |id: usize| Vec3::from_slice(&atlas[id * 8..]);
        for (a, b, _) in crate::covalent_topology::pdb_bonds(
            pdb.lines()
                .filter(|l| l.starts_with("ATOM  ") && l.len() >= 78 && l.is_ascii()),
        ) {
            let i = groups[a];
            let j = groups[b];
            if i >= PAIRS || j >= PAIRS || i.abs_diff(j) != 1 {
                continue;
            }
            if i.abs_diff(DYAD) > j.abs_diff(DYAD) {
                joints[i].push((point(b), point(a)));
            } else {
                joints[j].push((point(a), point(b)));
            }
        }
        if joints
            .iter()
            .enumerate()
            .any(|(i, row)| i != DYAD && row.len() != 2)
        {
            return Err("Missing 1KX5 backbone junction".into());
        }
        // Estimate the superhelical turn per joint from a smoothed radial trace.
        let radial = |i: usize| {
            let p = path[i.saturating_sub(3)..=(i + 3).min(PAIRS - 1)]
                .iter()
                .copied()
                .sum::<Vec3>();
            p.truncate().normalize()
        };
        let turns = std::array::from_fn(|i| {
            let a = i.saturating_sub(6);
            let b = (i + 6).min(PAIRS - 1);
            radial(a).angle_to(radial(b)) / (b - a) as f32
        });
        let mut centers = [Vec3::ZERO; 3];
        let mut gyration_squared = [0.; 3];
        for slot in 0..3 {
            let points = groups
                .iter()
                .enumerate()
                .filter(|&(_, g)| *g == PAIRS + slot)
                .map(|(id, _)| point(id));
            let count = points.clone().count() as f32;
            centers[slot] = points.clone().sum::<Vec3>() / count;
            gyration_squared[slot] = points
                .map(|v| v.distance_squared(centers[slot]))
                .sum::<f32>()
                / count;
        }
        // Keep each N–CA pivot on its parent. Split the atlas only at
        // movable boundaries so atoms and bonds share the same transform.
        let records: Vec<_> = pdb
            .lines()
            .filter(|l| l.starts_with("ATOM  ") && l.len() >= 78 && l.is_ascii())
            .collect();
        let rest: Vec<_> = atlas
            .chunks_exact(8)
            .take(groups.len())
            .map(Vec3::from_slice)
            .collect();
        let mut tails = Vec::new();
        let mut pose_count = GROUPS;
        for tail in Tail::from_reference(&records, &rest)? {
            let parent = groups[tail.tip];
            let mut first = tail.tip;
            for hinge in &tail.hinges {
                groups[first..hinge.nitrogen].fill(pose_count);
                first = hinge.nitrogen;
                pose_count += 1;
            }
            tails.push((parent, tail));
        }
        let mut blocks = Vec::new();
        let mut first = 0;
        while first < groups.len() {
            let mut end = first + 1;
            while end < groups.len() && groups[end] == groups[first] {
                end += 1;
            }
            blocks.extend(atom_blocks(&atlas[first * 8..end * 8], first));
            first = end;
        }
        let physics: Mechanics =
            serde_json::from_str(include_str!("../../../recipes/nucleosome_assembly.json"))
                .map_err(|e| e.to_string())?;
        let mut result = Self {
            seed,
            centers,
            gyration_squared,
            motion: Motion::new(seed, &physics),
            physics,
            path,
            turns,
            joints,
            groups,
            blocks,
            tails,
            poses: vec![
                Placement {
                    origin: CENTER,
                    rotation: Quat::IDENTITY,
                };
                pose_count
            ],
        };
        result.place();
        Ok(result)
    }

    pub(super) fn tail_template(&self) -> Vec<Tail> {
        self.tails.iter().map(|(_, tail)| tail.clone()).collect()
    }

    pub(super) fn segment(&self, id: usize) -> Option<usize> {
        self.groups.get(id)?.checked_sub(GROUPS)
    }

    pub fn reset(&mut self) {
        self.motion = Motion::new(self.seed, &self.physics);
        for (_, tail) in &mut self.tails {
            tail.reset();
        }
        self.place();
    }
    pub fn advance(&mut self, seconds: f32, viscosity: f32) {
        // Accumulate fractional steps to avoid losing an exact boundary to
        // roundoff from repeatedly subtracting 1/240 second.
        self.motion.pending_steps += seconds as f64 / STEP;
        while self.motion.pending_steps >= 1. {
            self.motion.pending_steps -= 1.;
            self.integrate(viscosity);
        }
        self.place();
    }

    fn integrate(&mut self, viscosity: f32) {
        let m = &mut self.motion;
        let p = &self.physics;
        let dt = STEP as f32;
        m.elapsed += STEP;
        let mut forces = [Vec3::ZERO; GROUPS];
        let mut attract = |a: usize, b: usize, k: f32| {
            let force = (m.bodies[b].offset - m.bodies[a].offset) * k;
            forces[a] += force;
            forces[b] -= force;
        };
        for i in 1..PAIRS {
            attract(i - 1, i, p.backbone_stiffness);
        }
        // The initial capture is distributed across the central turn.
        for i in DYAD - 4..=DYAD + 4 {
            attract(i, TETRAMER, p.docking_stiffness / 9.);
        }
        if m.bodies[DYAD].offset.distance(m.bodies[TETRAMER].offset) < p.capture_nm {
            m.engaged[0] = true;
        }
        // Integrate exposed curvature across a region instead of waiting
        // for a single pair to flip the entire docking spring on.
        let wrapped = |arm: &[f32]| arm.iter().map(|b| b.clamp(0., 1.)).sum::<f32>();
        let first = wrapped(&m.bend[DYAD + 1..]);
        let second = wrapped(&m.bend[..DYAD]);
        let exposure = |n: f32, center: f32| smooth_fraction((n - center) / p.exposure_pairs + 0.5);
        let availability = [
            1.,
            exposure(first, 26.),
            exposure(second, 26.) * exposure(first, 45.),
        ];
        for (side, dimer) in [(1, FIRST_DIMER), (2, SECOND_DIMER)] {
            let weight = availability[side];
            attract(dimer, TETRAMER, p.docking_stiffness * weight);
            if weight > p.cooperativity
                && m.bodies[dimer].offset.distance(m.bodies[TETRAMER].offset) < p.capture_nm
            {
                m.engaged[side] = true;
            }
        }
        // Adhesion can only bend the next joint once the previous one has
        // turned. Both arms use the previous step, independent of traversal.
        let previous = m.bend;
        for i in 0..PAIRS {
            let distance = i.abs_diff(DYAD);
            let partner = if distance <= 36 {
                TETRAMER
            } else if i > DYAD {
                FIRST_DIMER
            } else {
                SECOND_DIMER
            };
            let inner = if i > DYAD { i - 1 } else { i + 1 };
            let propagation = if distance <= 1 {
                1.
            } else {
                smooth_fraction((previous[inner] - p.cooperativity) * 2. + 0.5)
            };
            if propagation == 0. {
                continue;
            }
            let adhesion =
                p.contact_stiffness * previous[i].clamp(0., 1.) * availability[partner - PAIRS];
            attract(i, partner, adhesion);
            let separation = m.bodies[i].offset.distance(m.bodies[partner].offset);
            let affinity = 1. / (1. + (separation / p.capture_nm).powi(2));
            let torque = p.bend_drive
                * propagation
                * availability[partner - PAIRS]
                * affinity
                * (1. - previous[i]);
            m.angular_speed[i] =
                (m.angular_speed[i] + dt * torque) * (-dt * p.bend_drag * viscosity).exp();
            m.bend[i] += dt * m.angular_speed[i];
        }
        // Dissipate relative impact velocity without removing the recoil of
        // the whole complex. Each newly seated group shares its impulse.
        for (group, anchor, mass) in [
            (TETRAMER, DYAD, 4. * p.histone_mass),
            (FIRST_DIMER, TETRAMER, 2. * p.histone_mass),
            (SECOND_DIMER, TETRAMER, 2. * p.histone_mass),
        ] {
            let slot = group - PAIRS;
            let separation = m.bodies[group].offset.distance(m.bodies[anchor].offset);
            let contact = availability[slot] * smooth_fraction(2. - separation / p.capture_nm);
            let damping = (p.docking_stiffness * mass).sqrt() * contact;
            let drag = (m.bodies[anchor].velocity - m.bodies[group].velocity) * damping;
            forces[group] += drag;
            forces[anchor] -= drag;

            // Langevin kicks use the variance lost to drag over this step.
            // Free groups remain in the local solvent pocket until recruited.
            let decay = (-dt * p.drag_rate * viscosity).exp();
            let mobility = 1. - availability[slot];
            let kick = (3. * p.thermal_energy * (1. - decay * decay) / mass).sqrt();
            forces[group] +=
                (FREE_OFFSETS[slot] - m.bodies[group].offset) * p.confinement * mobility;
            m.bodies[group].velocity += m.noise.direction() * (kick * mobility / decay);
            let spin = &mut m.spin[slot];
            let radius_squared = self.gyration_squared[slot];
            let alignment = p.alignment_stiffness * availability[slot] / (mass * radius_squared);
            spin.velocity -= spin.angle * (dt * alignment);
            spin.velocity *= decay * (-dt * alignment.sqrt()).exp();
            spin.velocity += m.noise.direction() * (kick * mobility / radius_squared.sqrt());
            spin.angle += spin.velocity * dt;
        }
        for (i, (body, force)) in m.bodies.iter_mut().zip(forces).enumerate() {
            let mass = p.mass(i);
            body.velocity =
                (body.velocity + force * (dt / mass)) * (-dt * p.drag_rate * viscosity).exp();
            body.offset += body.velocity * dt;
        }
        let field = crate::thermal_modes::CollectiveMotion::new(m.elapsed as f32);
        let mut reactions = [crate::elastic_strand::BodyImpulse::default(); 3];
        for (parent, tail) in &mut self.tails {
            let slot = *parent - PAIRS;
            let rotation = Quat::from_scaled_axis(m.spin[slot].angle);
            let pivot = self.centers[slot];
            let origin = CENTER + m.bodies[*parent].offset + pivot - rotation * pivot;
            let (lever, impulse) = tail.advance(
                Placement { origin, rotation },
                Some(&field),
                dt,
                viscosity,
                self.physics.tail_flexibility,
            );
            reactions[slot].add_at(lever - rotation * pivot, impulse);
        }
        for (slot, reaction) in reactions.into_iter().enumerate() {
            let mass = p.mass(PAIRS + slot);
            reaction.apply(
                &mut m.bodies[PAIRS + slot].velocity,
                &mut m.spin[slot].velocity,
                mass,
                mass * self.gyration_squared[slot],
            );
        }
    }

    fn place(&mut self) {
        for (pose, body) in self.poses.iter_mut().zip(self.motion.bodies) {
            pose.origin = CENTER + body.offset;
        }
        for (slot, spin) in self.motion.spin.iter().enumerate() {
            let pose = &mut self.poses[PAIRS + slot];
            pose.rotation = Quat::from_scaled_axis(spin.angle);
            pose.origin += self.centers[slot] - pose.rotation * self.centers[slot];
        }
        let mut segment = GROUPS;
        for (parent, tail) in &mut self.tails {
            let base = self.poses[*parent];
            for hinge in &tail.hinges {
                self.poses[segment] = Placement {
                    origin: base.origin + base.rotation * hinge.translation,
                    rotation: base.rotation * hinge.rotation,
                };
                segment += 1;
            }
        }
        for sign in [-1, 1] {
            let mut rotation = Quat::IDENTITY;
            let mut translation = Vec3::ZERO;
            for step in 1..=DYAD {
                let i = (DYAD as i32 + sign * step as i32) as usize;
                let inner = (i as i32 - sign) as usize;
                let pivot = (self.path[i] + self.path[inner]) * 0.5;
                let angle = sign as f32 * self.turns[i] * (self.motion.bend[i] - 1.);
                let next = rotation * Quat::from_rotation_z(angle);
                translation += rotation * pivot - next * pivot;
                rotation = next;
                self.poses[i].rotation = rotation;
                self.poses[i].origin += translation;
                // Project both strand constraints on the same rigid pair.
                // Carry the correction outward so each subsequent hinge stays local.
                for _ in 0..4 {
                    for &(a, b) in &self.joints[i] {
                        let delta = (self.poses[i].origin - self.poses[inner].origin)
                            + (rotation * b - self.poses[inner].rotation * a);
                        let length = delta.length();
                        let rest = a.distance(b);
                        let correction = delta.normalize_or_zero()
                            * (length.clamp(rest * 0.6, rest * 1.34) - length);
                        self.poses[i].origin += correction;
                        translation += correction;
                    }
                }
            }
        }
    }

    pub fn time(&self) -> f32 {
        self.motion.elapsed as f32
    }
    pub fn status(&self) -> Vec<f32> {
        let [core, first, second] = self.motion.engaged;
        let bound = 4 * u8::from(core) + 2 * u8::from(first) + 2 * u8::from(second);
        let wrapped = self.motion.bend.iter().filter(|&&v| v >= 0.95).count();
        vec![bound as f32, wrapped as f32]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chromatin_arm::reference_core;

    #[test]
    fn free_dimers_remain_mobile_and_seeded_before_recruitment() {
        let pdb = include_str!("../../../web/structures/1KX5.pdb");
        let reference = reference_core(pdb).unwrap();
        let mut model = Assembly::new(pdb, &reference.atoms, reference.path, 17).unwrap();
        model.advance(1., 1.);
        let earlier = model.motion.bodies;
        let rotations = model.motion.spin;
        model.advance(0.6, 1.);
        assert!(!model.motion.engaged[1] && !model.motion.engaged[2]);
        for id in [FIRST_DIMER, SECOND_DIMER] {
            assert!(earlier[id].offset.distance(model.motion.bodies[id].offset) > 0.1);
            assert!(
                rotations[id - PAIRS]
                    .angle
                    .distance(model.motion.spin[id - PAIRS].angle)
                    > 0.03
            );
        }
        let position = model.poses[FIRST_DIMER].origin;
        model.reset();
        model.advance(1.6, 1.);
        assert_eq!(position, model.poses[FIRST_DIMER].origin);
        model.seed = 18;
        model.reset();
        model.advance(1.6, 1.);
        assert_ne!(position, model.poses[FIRST_DIMER].origin);
    }

    #[test]
    fn tail_tips_move_relative_to_the_bound_core_without_breaking_joints() {
        let pdb = include_str!("../../../web/structures/1KX5.pdb");
        let reference = reference_core(pdb).unwrap();
        let mut model = Assembly::new(pdb, &reference.atoms, reference.path, 742470).unwrap();
        model.advance(18., 1.);
        assert_eq!(model.status(), [8., 147.]);
        let rest = |i: usize| Vec3::from_slice(&reference.atoms[i * 8..]);
        let records: Vec<_> = pdb.lines().filter(|l| l.starts_with("ATOM  ")).collect();
        let mut peaks = [0_f32; 8];
        for _ in 0..100 {
            model.advance(0.02, 1.);
            for (slot, (parent, tail)) in model.tails.iter().enumerate() {
                let base = model.poses[*parent];
                let position = |id: usize| {
                    let pose = model.poses[model.groups[id]];
                    pose.origin + pose.rotation * rest(id)
                };
                let tip = tail.tip;
                peaks[slot] = peaks[slot]
                    .max(position(tip).distance(base.origin + base.rotation * rest(tip)));
                for hinge in &tail.hinges {
                    let n = hinge.nitrogen;
                    let bonded = records[..n]
                        .iter()
                        .rposition(|row| row[12..16].trim() == "C")
                        .unwrap();
                    assert!(rest(n).distance(rest(bonded)) < 0.15);
                    let delta =
                        position(n).distance(position(bonded)) - rest(n).distance(rest(bonded));
                    assert!(delta.abs() < 0.0001);
                }
            }
        }
        assert!(
            peaks[0] > 0.5 && peaks[1] > 0.5 && peaks.iter().all(|&p| p > 0.03),
            "{peaks:?}"
        );
    }

    #[test]
    fn viscosity_changes_momentum_and_replay_keeps_identity() {
        let pdb = include_str!("../../../web/structures/1KX5.pdb");
        let reference = reference_core(pdb).unwrap();
        let mut model = Assembly::new(pdb, &reference.atoms, reference.path, 742470).unwrap();
        let mut speeds = Vec::new();
        for viscosity in [0.5, 1., 2.] {
            model.reset();
            model.advance(0.25, viscosity);
            speeds.push(model.motion.bodies[TETRAMER].velocity.length());
            let point = model.poses[0].origin;
            model.advance(0., viscosity);
            assert_eq!(model.poses[0].origin, point);
            model.reset();
            for _ in 0..5 {
                model.advance(0.05, viscosity);
            }
            assert_eq!(model.poses[0].origin, point);
            model.advance(32., viscosity);
            assert_eq!(model.status(), [8., 147.]);
        }
        assert!(speeds[0] > speeds[1] && speeds[1] > speeds[2]);
    }

    #[test]
    fn identical_capture_with_and_without_attached_strands_changes_body_motion() {
        let pdb = include_str!("../../../web/structures/1KX5.pdb");
        let reference = reference_core(pdb).unwrap();
        let make = || Assembly::new(pdb, &reference.atoms, reference.path.clone(), 17).unwrap();
        let mut coupled = make();
        let mut detached = make();
        detached.tails.clear();
        coupled.advance(0.5, 1.);
        detached.advance(0.5, 1.);
        for slot in 0..3 {
            let delta = coupled.motion.bodies[PAIRS + slot].offset
                - detached.motion.bodies[PAIRS + slot].offset;
            let turn = coupled.motion.spin[slot].angle - detached.motion.spin[slot].angle;
            assert!(delta.length() > 1e-5 && turn.length() > 1e-5);
        }
    }

    #[test]
    fn assembly_transfers_momentum_and_recovers_reference_geometry() {
        let pdb = include_str!("../../../web/structures/1KX5.pdb");
        let reference = reference_core(pdb).unwrap();
        let mut model = Assembly::new(pdb, &reference.atoms, reference.path, 742470).unwrap();
        let backbone: Vec<_> = crate::covalent_topology::pdb_bonds(
            pdb.lines().filter(|line| line.starts_with("ATOM  ")),
        )
        .into_iter()
        .filter(|&(i, j, _)| model.groups[i] < PAIRS && model.groups[i] != model.groups[j])
        .collect();
        assert_eq!(backbone.len(), 2 * (PAIRS - 1));
        let mut longest = 0_f32;
        let mut seen = [false; 9];
        let mut worst = 0_f32;
        for frame in 1..=360 {
            model.advance(0.05, 1.);
            let m = &model.motion;
            if frame == 2 {
                assert!(m.bodies[TETRAMER].velocity.y > 0.);
                assert!(m.bodies[DYAD].velocity.y < 0.);
                assert!(m.bodies[0].velocity.length() < m.bodies[DYAD].velocity.length());
            }
            let status = model.status();
            seen[status[0] as usize] = true;
            let atom = |id: usize| {
                let pose = model.poses[model.groups[id]];
                pose.origin + pose.rotation * Vec3::from_slice(&reference.atoms[id * 8..])
            };
            for &(i, j, _) in &backbone {
                longest = longest.max(atom(i).distance(atom(j)));
            }
            for i in 1..PAIRS {
                let joint = (model.path[i] + model.path[i - 1]) * 0.5;
                let point = |p: Placement| p.origin + p.rotation * joint;
                worst = worst.max(point(model.poses[i]).distance(point(model.poses[i - 1])));
            }
        }
        assert!(seen[0] && seen[4] && seen[6] && seen[8]);
        assert!(worst < 0.08, "Pivot drift {worst}, longest bond {longest}");
        assert!(longest < 0.23, "Maximum backbone bond length {longest}");
        assert_eq!(model.status(), [8., 147.]);
        let offset = model.motion.bodies[DYAD].offset;
        for pose in &model.poses[..GROUPS] {
            assert!(pose.origin.distance(CENTER + offset) < 0.05);
        }
    }
}

//! Coarse educational model. Lengths in nm, playback time in seconds.
//! Damped separation and angular displacement per pair. Each nucleotide is a rigid body.
use crate::{
    chemistry::{Atom, Base},
    helix::{self, BasePair, PAIRS, TWIST},
};
use glam::{Quat, Vec3};
use std::ops::Range;

const STEP: f32 = 1. / 120.;
const MARGIN: usize = 14;
#[derive(Clone, Copy, Default)]
struct Opening {
    gap: f32,
    velocity: f32,
    phase: f32,
    angular_velocity: f32,
}

struct BackboneLink {
    oxygen: usize,
    phosphorus: usize,
    phosphate_oxygens: [usize; 3],
    length: f32,
}

pub struct DuplexMotion {
    pub pairs: Vec<BasePair>,
    pub(crate) local: Vec<Vec3>,
    openings: Vec<Opening>,
    links: Vec<[BackboneLink; 2]>,
    accumulator: f32,
    pub active: Option<Range<usize>>,
    pub suspended: bool,
    pub steps: u64,
    pub updated: Range<usize>,
    retired: Option<Range<usize>>,
}

impl DuplexMotion {
    pub fn new(atoms: &mut [Atom], pairs: Vec<BasePair>) -> Self {
        let local = atoms.iter().map(|atom| atom.position).collect::<Vec<_>>();
        for (index, pair) in pairs.iter().enumerate() {
            let rotation = helix::frame() * Quat::from_rotation_z(index as f32 * TWIST);
            for atom in &mut atoms[pair.strands[0].start..pair.strands[1].end] {
                atom.position = helix::center(index) + rotation * atom.position;
            }
        }
        let links = pairs
            .windows(2)
            .map(|adjacent| {
                std::array::from_fn(|side| {
                    let find = |pair: &BasePair, name: &str| {
                        pair.strands[side]
                            .clone()
                            .find(|&index| atoms[index].name == name)
                            .expect("validated template")
                    };
                    let oxygen = find(&adjacent[side], "O3'");
                    let phosphorus = find(&adjacent[1 - side], "P");
                    BackboneLink {
                        oxygen,
                        phosphorus,
                        phosphate_oxygens: ["OP1", "OP2", "O5'"]
                            .map(|name| find(&adjacent[1 - side], name)),
                        length: atoms[oxygen].position.distance(atoms[phosphorus].position),
                    }
                })
            })
            .collect();
        Self {
            pairs,
            local,
            links,
            openings: vec![Opening::default(); PAIRS],
            accumulator: 0.,
            active: None,
            suspended: false,
            steps: 0,
            updated: 0..0,
            retired: None,
        }
    }

    pub fn updated_segment(&self, index: usize) -> bool {
        let width = crate::spatial_segment::PAIRS_PER_SEGMENT;
        let overlaps = |region: &Range<usize>| {
            index * width < region.end && (index + 1) * width > region.start
        };
        overlaps(&self.updated) || self.retired.as_ref().is_some_and(overlaps)
    }
    pub fn advance(
        &mut self,
        atoms: &mut [Atom],
        elapsed: f32,
        site: usize,
        drive: bool,
        eye: Vec3,
    ) -> bool {
        let site = site.min(PAIRS - 1);
        if self.active.is_none() && !drive {
            self.suspended = false;
            return false;
        }
        // Hysteresis prevents rapid switching at the edge of the physics region.
        let focus = if drive {
            site
        } else {
            self.active
                .as_ref()
                .map_or(site, |range| site.clamp(range.start, range.end - 1))
        };
        self.suspended =
            eye.distance(helix::center(focus)) > if self.suspended { 11. } else { 14. };
        if self.suspended {
            return false;
        }
        self.accumulator += elapsed.clamp(0., 0.10);
        if self.accumulator < STEP {
            return false;
        }
        // An explicit jump starts a new experiment. Retire the old window
        // without stepping through the unvisited stretch in between.
        self.retired = None;
        if drive
            && self
                .active
                .as_ref()
                .is_some_and(|window| !window.contains(&site))
        {
            let old = self.active.take().unwrap();
            self.openings[old.clone()].fill(Opening::default());
            self.place_residues(atoms, old.clone());
            self.retired = Some(old);
        }
        let mut range = self.active.clone().unwrap_or(site..site + 1);
        if drive {
            range.start = range.start.min(site.saturating_sub(MARGIN));
            range.end = range.end.max((site + MARGIN + 1).min(PAIRS));
        }
        while self.accumulator >= STEP {
            self.accumulator -= STEP;
            self.steps += 1;
            self.integrate(range.clone(), site, drive);
        }
        // Retire settled pairs, preserving a guard band for neighboring constraints.
        let live = |index: &usize| {
            let state = self.openings[*index];
            (drive && index.abs_diff(site) <= 5)
                || state.gap > 0.00005
                || state.velocity.abs() > 0.0002
                || state.phase.abs() > 0.001
                || state.angular_velocity.abs() > 0.004
        };
        let first = range.clone().find(live);
        let last = range.clone().rfind(live);
        self.active = first
            .zip(last)
            .map(|(a, b)| a.saturating_sub(6)..(b + 7).min(PAIRS));
        for index in range.clone() {
            if !self
                .active
                .as_ref()
                .is_some_and(|current| current.contains(&index))
            {
                self.openings[index] = Opening::default();
            }
        }
        self.updated = range.clone();
        self.place_residues(atoms, range);
        if let Some(active) = self.active.clone() {
            self.constrain_backbone(atoms, active);
        }
        true
    }

    // Positive strain means the step is more twisted than its preferred
    // angle. Adjacent pairs receive equal and opposite torques.
    fn strain(&self, left: usize) -> f32 {
        let first = self.openings[left];
        let second = self.openings[left + 1];
        let fraction = ((first.gap + second.gap) / (2. * 0.67)).clamp(0., 1.);
        second.phase - first.phase + TWIST * 0.58 * fraction
    }

    pub fn step_angle(&self, left: usize) -> f32 {
        let left = left.min(PAIRS - 2);
        TWIST + self.openings[left + 1].phase - self.openings[left].phase
    }

    fn integrate(&mut self, range: Range<usize>, site: usize, drive: bool) {
        for index in range.clone() {
            let gap = self.openings[index].gap;
            let neighbors = [index.saturating_sub(1), (index + 1).min(PAIRS - 1)];
            let stacking = neighbors
                .map(|other| self.openings[other].gap - gap)
                .iter()
                .sum::<f32>();
            let strength = match self.pairs[index].bases[0] {
                Base::Adenine | Base::Thymine => 48.,
                _ => 60.,
            };
            let field = if drive {
                (1. - (index.abs_diff(site) as f32 / 6.).powi(2))
                    .max(0.)
                    .powi(2)
            } else {
                0.
            };
            let attraction = -strength * gap * (1. - 0.9 * field);
            let separation = field * 90. * (0.67 - gap);
            let right_strain = if index + 1 < PAIRS {
                self.strain(index)
            } else {
                0.
            };
            let left_strain = if index > 0 {
                self.strain(index - 1)
            } else {
                0.
            };
            let state = &mut self.openings[index];
            // Local restoring torque represents the surrounding helix. Free
            // physical ends have only a single torsional neighbor.
            let torque = 320. * (right_strain - left_strain)
                - 72. * state.phase
                - 18. * state.angular_velocity;
            state.angular_velocity += STEP * torque;
            state.velocity +=
                STEP * (attraction + separation + 80. * stacking - 15. * state.velocity);
        }
        for state in &mut self.openings[range] {
            state.phase += STEP * state.angular_velocity;
            state.gap = (state.gap + state.velocity * STEP).max(0.);
        }
    }

    pub(crate) fn pair_rotation(&self, index: usize) -> Quat {
        helix::frame() * Quat::from_rotation_z(index as f32 * TWIST + self.openings[index].phase)
    }

    fn place_residues(&self, atoms: &mut [Atom], range: Range<usize>) {
        for index in range.clone() {
            let gap = self.openings[index].gap;
            let rotation = self.pair_rotation(index);
            for side in 0..2 {
                let offset = Vec3::Y * gap * if side == 0 { 1. } else { -1. };
                for id in self.pairs[index].strands[side].clone() {
                    atoms[id].position =
                        helix::center(index) + rotation * (self.local[id] + offset);
                }
            }
        }
    }

    fn constrain_backbone(&self, atoms: &mut [Atom], range: Range<usize>) {
        // Project each O3'-P distance, translating entire residues so covalent
        // geometry within the nucleotide survives opening and closing.
        let mut corrections = vec![[Vec3::ZERO; 2]; range.len() + 2];
        for iteration in 0..64 {
            for index in range.start.saturating_sub(1)..range.end.min(PAIRS - 1) {
                for (side, link) in self.links[index].iter().enumerate() {
                    let left = index + 1 - range.start;
                    let right = left + 1;
                    let (first, second) = if side == 0 {
                        (link.oxygen, link.phosphorus)
                    } else {
                        (link.phosphorus, link.oxygen)
                    };
                    let separation = atoms[second].position + corrections[right][side]
                        - atoms[first].position
                        - corrections[left][side];
                    // Keep the bridging oxygen clear of the three other
                    // phosphate oxygens while enforcing the O3'–P distance.
                    let mut target = separation;
                    if iteration < 48 {
                        for neighbor in link.phosphate_oxygens {
                            let offset = atoms[neighbor].position - atoms[link.phosphorus].position;
                            let delta = if side == 0 {
                                target + offset
                            } else {
                                target - offset
                            };
                            const CLEARANCE: f32 = 0.211;
                            if delta.length_squared() < CLEARANCE * CLEARANCE {
                                target += delta.normalize_or_zero() * CLEARANCE - delta;
                            }
                        }
                    }
                    let error = separation - target.normalize_or_zero() * link.length;
                    let weight = if range.contains(&index) && range.contains(&(index + 1)) {
                        0.5
                    } else {
                        1.
                    };
                    if range.contains(&index) {
                        corrections[left][side] += weight * error;
                    }
                    if range.contains(&(index + 1)) {
                        corrections[right][side] -= weight * error;
                    }
                }
            }
        }
        for index in range.clone() {
            for side in 0..2 {
                for atom in &mut atoms[self.pairs[index].strands[side].clone()] {
                    atom.position += corrections[index + 1 - range.start][side];
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opening_preserves_links_and_relaxes() {
        let mut duplex = helix::build().unwrap();
        let atoms = &mut duplex.atoms;
        let mut motion = DuplexMotion::new(atoms, duplex.pairs);
        let rest = atoms.clone();
        let site = 49;
        let eye = helix::center(site) + Vec3::Z * 6.;
        let gap = |atoms: &[Atom]| {
            let centers = motionless_centers(atoms, site);
            centers[0].distance(centers[1])
        };
        let mut worst = 0f32;
        for step in 0..240 {
            motion.advance(atoms, 1. / 60., site, step < 90, eye);
            for link in motion.links.iter().flatten() {
                assert!((link.length - 0.16).abs() < 0.002);
                let length = atoms[link.oxygen]
                    .position
                    .distance(atoms[link.phosphorus].position);
                worst = worst.max((length - link.length).abs());
            }
            if step == 0 || step == 89 {
                let mut shortest = 1f32;
                for (i, a) in atoms.iter().enumerate() {
                    for b in atoms.iter().skip(i + 1).take(100) {
                        if a.residue == b.residue
                            || (a.residue.chain == b.residue.chain
                                && (a.name == "P" || b.name == "P"))
                        {
                            continue;
                        }
                        let distance = a.position.distance(b.position);

                        shortest = shortest.min(distance);
                    }
                }
                println!(
                    "min {shortest} angle {} worst {worst}",
                    motion.step_angle(site).to_degrees()
                );
                assert!(shortest > if step == 0 { 0.23 } else { 0.18 });
            }
            if step == 89 {
                println!(
                    "sugar separation {} -> {} nm, active {:?}",
                    gap(&rest),
                    gap(atoms),
                    motion.active
                );
                assert!(gap(atoms) > gap(&rest) + 0.2);
            }
        }
        println!("max error {worst} nm");
        assert!(worst < 0.003);
        assert!(motion.active.is_none());
        assert!(
            atoms
                .iter()
                .zip(rest)
                .all(|(atom, original)| atom.position.distance(original.position) < 0.0001)
        );
    }
    #[test]
    fn freezing_retains_state_and_skips_steps() {
        let mut duplex = helix::build().unwrap();
        let atoms = &mut duplex.atoms;
        let mut motion = DuplexMotion::new(atoms, duplex.pairs);
        let close = Vec3::Z * 6.;
        motion.advance(atoms, 0.05, 50, true, close);
        let previous = motion.steps;
        for _ in 0..30 {
            assert!(!motion.advance(atoms, 0.05, 50, true, Vec3::Z * 25.));
        }
        assert_eq!(motion.steps, previous);
        assert!(motion.suspended);
        assert!(motion.advance(atoms, 0.05, 50, true, close));
        assert!(motion.steps - previous <= 7);
        assert!(motion.active.unwrap().len() < PAIRS);
    }
    fn motionless_centers(atoms: &[Atom], site: usize) -> [Vec3; 2] {
        std::array::from_fn(|side| {
            atoms
                .iter()
                .find(|a| {
                    a.residue.chain == ['A', 'B'][side]
                        && a.residue.number == [site + 1, PAIRS - site][side] as u32
                        && a.name == "C1'"
                })
                .unwrap()
                .position
        })
    }
}

#[cfg(test)]
mod torsion_tests {
    use super::*;
    #[test]
    fn drive_moves_without_twisting_distant_pairs() {
        let mut duplex = helix::build().unwrap();
        let atoms = &mut duplex.atoms;
        let mut motion = DuplexMotion::new(atoms, duplex.pairs);
        let rest = atoms.clone();
        let mut shortest = f32::INFINITY;
        let mut peak = 0;
        let mut worst = 0f32;
        let mut worst_pair = String::new();
        for site in 0..PAIRS {
            let eye = helix::center(site) + Vec3::Z * 6.;
            for _ in 0..4 {
                motion.advance(atoms, 1. / 12., site, true, eye);
                let active = motion.active.as_ref().unwrap();
                peak = peak.max(active.len());
                for link in motion.links.iter().flatten() {
                    worst = worst.max(
                        (atoms[link.oxygen]
                            .position
                            .distance(atoms[link.phosphorus].position)
                            - link.length)
                            .abs(),
                    );
                }
            }
            if site == 50 {
                assert!(motion.step_angle(site) < TWIST - 0.035);
                assert!((motion.step_angle(30) - TWIST).abs() < 0.001);
                assert_eq!(atoms[0].position, rest[0].position);
                assert_eq!(
                    atoms.last().unwrap().position,
                    rest.last().unwrap().position
                );
            }
            for index in site.saturating_sub(7)..(site + 7).min(PAIRS - 1) {
                let first = &motion.pairs[index].strands;
                let second = &motion.pairs[index + 1].strands;
                for a in &atoms[first[0].start..first[1].end] {
                    for b in &atoms[first[0].start..second[1].end] {
                        if a.residue == b.residue {
                            continue;
                        }
                        if a.residue.chain == b.residue.chain && (a.name == "P" || b.name == "P") {
                            continue;
                        }
                        let distance = a.position.distance(b.position);
                        if distance < shortest {
                            shortest = distance;
                            worst_pair = format!(
                                "{site} {} {} {:?} {:?}",
                                a.name, b.name, a.residue, b.residue
                            );
                        }
                    }
                }
            }
        }
        println!("peak {peak} min {shortest} {worst_pair} error {worst}");
        assert!(worst < 0.003);
        assert!(shortest > 0.18);
        assert!(peak < 65);
    }
}

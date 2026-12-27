//! Coarse, illustrative Langevin motion. Distances are nm, angles radians,
//! and time is playback time. Constants are not fitted to in-vivo data.
use super::{
    Core,
    breathing::{Breathing, LoopBreathing},
    linker_path::EXIT,
};
use crate::morphology::Variation;
use glam::{Quat, Vec3};

pub(super) const INVERSE_INERTIA: f32 = 0.08;
const STEP: f32 = 1. / 120.;
pub(super) const ACTIVATE: f32 = 48.;
const SLEEP: f32 = 58.;
const CONTACT: f32 = 20.;
pub(super) const DRAG: f32 = 9.;
use super::{FiberBatch, WorldSeed};

struct State {
    offset: Vec3,
    ticks: u64,
    velocity: Vec3,
    tilt: Vec3,
    angular_velocity: Vec3,
    rotation: Quat,
    confinement: f32,
    active: bool,
    random: Variation,
}
impl State {
    fn new(index: usize, seed: u32) -> Self {
        Self {
            offset: Vec3::ZERO,
            ticks: 0,
            velocity: Vec3::ZERO,
            tilt: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            confinement: 0.,
            active: false,
            random: Variation((index as u32 ^ seed).wrapping_mul(2654435761)),
        }
    }
    fn impulse(&mut self) -> Vec3 {
        // Three independent standard Gaussian components via Box-Muller.
        let mut pair = || {
            let magnitude = (-2. * self.random.between(0.000001, 1.).ln()).sqrt();
            let (sin, cos) = self.random.between(0., std::f32::consts::TAU).sin_cos();
            (magnitude * sin, magnitude * cos)
        };
        let (x, y) = pair();
        Vec3::new(x, y, pair().0)
    }
    fn transform(&self, center: Vec3, point: Vec3) -> Vec3 {
        center + self.offset + self.rotation * (point - center)
    }
}

pub(super) struct ThermalMotion {
    states: Vec<State>,
    pub batches: Vec<FiberBatch>,
    pub(super) active: Vec<usize>,
    links: Vec<usize>,
    last_eye: Option<Vec3>,
    remainder: f32,
    pub(super) thermal_scale: f32,
}
impl ThermalMotion {
    pub fn new(cores: &[Core], seed: WorldSeed) -> Self {
        let seed = seed.stream(17);
        Self {
            batches: FiberBatch::build(cores),
            states: (0..cores.len())
                .map(|index| State::new(index, seed))
                .collect(),
            active: vec![],
            links: vec![],
            last_eye: None,
            remainder: 0.,
            thermal_scale: 0.,
        }
    }
    pub(super) fn ticks(&self, i: usize) -> u64 {
        self.states[i].ticks
    }
    pub(super) fn time(&self, i: usize) -> f32 {
        self.states[i].ticks as f32 * STEP
    }
    pub fn active_count(&self) -> usize {
        self.active.len()
    }
    pub fn react(&mut self, core: usize, impulse: crate::elastic_strand::BodyImpulse, mass: f32) {
        let state = &mut self.states[core];
        impulse.apply(
            &mut state.velocity,
            &mut state.angular_velocity,
            mass,
            mass / INVERSE_INERTIA,
        );
    }
    pub fn displacement(&self, index: usize) -> f32 {
        self.states[index].offset.length()
    }
    pub fn pose(&self, cores: &[Core], i: usize) -> Core {
        let rest = &cores[i];
        let state = &self.states[i];
        let exit = state.transform(rest.center, rest.exit);
        let next = if i + 1 < cores.len() {
            self.states[i + 1].transform(cores[i + 1].center, rest.next)
        } else {
            exit
        };
        Core {
            center: rest.center + state.offset,
            rotation: state.rotation * rest.rotation,
            exit,
            next,
        }
    }
    fn refresh(&mut self, cores: &[Core], eye: Vec3) {
        if self
            .last_eye
            .is_some_and(|last| last.distance_squared(eye) < 4.)
        {
            return;
        }
        self.last_eye = Some(eye);
        let previous = std::mem::take(&mut self.active);
        for &index in &previous {
            self.states[index].active = false;
        }
        self.links.clear();
        let mut neighborhood = Vec::new();
        for i in self
            .batches
            .iter()
            .flat_map(|batch| batch.nearby(eye, SLEEP + CONTACT))
        {
            let core = &cores[i];
            let distance = core.center.distance_squared(eye);
            if distance < (SLEEP + CONTACT).powi(2) {
                neighborhood.push(i);
            }
            let node = &mut self.states[i];
            node.active = distance
                < if previous.binary_search(&i).is_ok() {
                    SLEEP * SLEEP
                } else {
                    ACTIVATE * ACTIVATE
                };
            if node.active {
                self.active.push(i);
                if i > 0 && self.links.last() != Some(&(i - 1)) {
                    self.links.push(i - 1);
                }
                if i + 1 < cores.len() {
                    self.links.push(i);
                }
            }
        }
        // Count spatial contacts outside the two chain neighbors. The same
        // law applies on the exposed loop and inside the compact domain.
        for &i in &self.active {
            if self.states[i].confinement > 0. {
                continue;
            }
            let contacts = neighborhood
                .iter()
                .filter(|&&j| {
                    i.abs_diff(j) > 1
                        && cores[i].center.distance_squared(cores[j].center) < CONTACT * CONTACT
                })
                .count();
            self.states[i].confinement = 1. + contacts as f32 * 1.8;
        }
    }
    #[cfg(test)]
    pub fn advance(
        &mut self,
        cores: &[Core],
        eye: Vec3,
        seconds: f32,
        temperature: f32,
        breathing: Option<&mut LoopBreathing>,
    ) -> bool {
        self.advance_coupled(cores, eye, seconds, temperature, breathing, |_, _, _| {})
    }
    pub fn advance_coupled(
        &mut self,
        cores: &[Core],
        eye: Vec3,
        seconds: f32,
        temperature: f32,
        mut breathing: Option<&mut LoopBreathing>,
        mut after_step: impl FnMut(&mut Self, usize, f32),
    ) -> bool {
        self.refresh(cores, eye);
        if let Some(region) = breathing.as_deref_mut() {
            region.refresh(&self.active, cores, eye);
        }
        if self.active.is_empty() {
            return false;
        }
        self.remainder += seconds.clamp(0., 0.1);
        let drag = (-DRAG * STEP).exp();
        let noise = 1.55 * ((1. - drag * drag) * temperature.clamp(0., 500.) / 310.).sqrt();
        let mut changed = false;
        while self.remainder >= STEP {
            self.remainder -= STEP;
            self.thermal_scale = (temperature.clamp(0., 500.) / 310.).sqrt();
            self.integrate(cores, drag, noise, temperature, breathing.as_deref_mut());
            for j in 0..self.active.len() {
                let core = self.active[j];
                after_step(self, core, STEP);
            }
            changed = true;
        }
        changed
    }
    // Resist the change in the linker end-to-end vector at the displaced
    // attachment. The existing distance constraint acts on wrapped anchors.
    fn transmit_load(&mut self, cores: &[Core], exit: &mut Breathing) {
        let i = exit.core;
        exit.load = 0.;
        if !exit.open() || !self.states[i].active || !self.states[i + 1].active {
            return;
        }
        let core = self.pose(cores, i);
        let shift = core.rotation * (exit.exit() - EXIT);
        let mismatch = shift + (core.exit - cores[i].exit) - (core.next - cores[i].next);
        let stiffness = 14. * (shift.length() / 0.4).min(1.);
        let impulse = STEP * stiffness * mismatch;
        exit.load = stiffness * mismatch.length() / 28.;
        let neighbor = cores[i + 1].center + self.states[i + 1].offset;
        for (index, lever, change) in [
            (i, core.exit + shift - core.center, -impulse),
            (i + 1, core.next - neighbor, impulse),
        ] {
            let node = &mut self.states[index];
            node.velocity += change;
            node.angular_velocity += INVERSE_INERTIA * lever.cross(change);
        }
    }
    fn integrate(
        &mut self,
        cores: &[Core],
        drag: f32,
        noise: f32,
        temperature: f32,
        breathing: Option<&mut LoopBreathing>,
    ) {
        // Synchronous force evaluation, then a damped step and link projection.
        for &i in &self.active {
            let mut coupling = Vec3::ZERO;
            for j in [i.saturating_sub(1), (i + 1).min(cores.len() - 1)] {
                coupling += self.states[j].offset - self.states[i].offset;
            }
            let node = &mut self.states[i];
            let spring = 24. * node.confinement;
            let force = 18. * coupling - spring * node.offset;
            node.velocity = drag * node.velocity + STEP * force + noise * node.impulse();
            node.angular_velocity = drag * node.angular_velocity - STEP * spring * node.tilt
                + noise * 0.14 * node.impulse();
        }
        if let Some(region) = breathing {
            region.step(STEP, temperature, |exit| self.transmit_load(cores, exit));
        }
        for &i in &self.active {
            let node = &mut self.states[i];
            node.ticks += 1;
            node.offset += STEP * node.velocity;
            node.tilt += STEP * node.angular_velocity;
            node.rotation = Quat::from_scaled_axis(node.tilt);
        }
        // Project a distance constraint between the two rotating anchors.
        // The effective inverse inertia is in inverse square nanometers.

        for _ in 0..16 {
            let mut worst = 0_f32;
            for &i in &self.links {
                let rest = &cores[i];
                let (before, after) = self.states.split_at_mut(i + 1);
                let a = &mut before[i];
                let b = &mut after[0];
                let delta = b.transform(cores[i + 1].center, rest.next)
                    - a.transform(rest.center, rest.exit);
                let length = delta.length();
                if length < 1e-6 {
                    continue;
                }
                let error = length - rest.next.distance(rest.exit);
                worst = worst.max(error.abs());
                if error.abs() < 0.00015 {
                    continue;
                }
                let axis = delta / length;
                let lever_a = (a.rotation * (rest.exit - rest.center)).cross(axis);
                let lever_b = (b.rotation * (rest.next - cores[i + 1].center)).cross(axis);
                let mobility = |node: &State, lever: Vec3| {
                    if node.active {
                        1. + INVERSE_INERTIA * lever.length_squared()
                    } else {
                        0.
                    }
                };
                let scale = error / (mobility(a, lever_a) + mobility(b, lever_b));
                for (node, lever, amount) in [(a, lever_a, scale), (b, lever_b, -scale)] {
                    if !node.active {
                        continue;
                    }
                    let shift = axis * amount;
                    let turn = lever * (INVERSE_INERTIA * amount);
                    node.offset += shift;
                    node.velocity += shift / STEP;
                    node.tilt += turn;
                    node.angular_velocity += turn / STEP;
                    node.rotation = Quat::from_scaled_axis(node.tilt);
                }
            }
            if worst < 0.0003 {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {

    use crate::Explorer;
    use crate::chromatin_arm::ChromatinArm;
    #[test]
    fn thermal_motion_is_local_reproducible_and_preserves_linkers() {
        let mut arm = ChromatinArm::new(include_str!("../../web/structures/1KX5.pdb")).unwrap();
        let mut world = Explorer::new();
        let mut measure = |offset: i32| {
            arm.reset_thermal();
            arm.locate(&mut world, offset, 13.);
            let mut energy = 0.;
            let mut error = 0_f32;
            for _ in 0..180 {
                arm.advance_thermal(&world, 1. / 60., 310.);
                assert!((1..500).contains(&arm.active_cores()));
                energy += arm.displacement(offset).powi(2);
                for &i in &arm.motion.links {
                    let pose = arm.motion.pose(&arm.cores, i);
                    let rest = &arm.cores[i];
                    error = error
                        .max((pose.exit.distance(pose.next) - rest.exit.distance(rest.next)).abs());
                    assert!(
                        (pose.exit.distance(pose.center) - rest.exit.distance(rest.center)).abs()
                            < 0.0002
                    );
                }
            }
            let rms = (energy / 180.).sqrt();

            assert!(error < 0.001);
            rms
        };
        let compact = measure(-90);
        let exposed = measure(0);
        assert!(exposed > compact && compact > 0.);
        assert_eq!(exposed, measure(0));
        let id = arm.focus;
        let pose = arm.motion.pose(&arm.cores, id);
        let label = arm.describe(55);
        arm.focus(&mut world, false);
        assert!(!arm.advance_thermal(&world, 0.1, 310.));
        assert_eq!(arm.active_cores(), 0);
        arm.locate(&mut world, 0, 13.);
        arm.advance_thermal(&world, 0., 310.);
        assert_eq!(pose.center, arm.motion.pose(&arm.cores, id).center);
        assert_eq!(label, arm.describe(55));
        arm.reset_thermal();
        assert_eq!(arm.motion.pose(&arm.cores, id).center, arm.cores[id].center);
    }
}

#[test]
fn spontaneous_release_rebinds_and_moves_both_neighbors_under_identical_noise() {
    let mut arm = super::ChromatinArm::new(include_str!("../../web/structures/1KX5.pdb")).unwrap();
    let i = arm.focus;
    let eye = arm.cores[i].exit;
    let mut baseline = ThermalMotion::new(&arm.cores, arm.seed);
    arm.set_spontaneous(true);
    let region = &mut arm.linkers.breathing;
    let mut peak = 0.;
    let mut responses = [0f32; 2];
    let mut rebound = false;
    let mut load = 0f32;
    for tick in 0..840 {
        arm.motion
            .advance(&arm.cores, eye, STEP, 310., Some(region));
        baseline.advance(&arm.cores, eye, STEP, 310., None);
        if tick == 150 {
            let exit = region.selected();
            let snapshot = (exit.front, exit.exit(), exit.target);
            arm.motion
                .advance(&arm.cores, eye + Vec3::X * 100., 0.1, 310., Some(region));
            baseline.advance(&arm.cores, eye + Vec3::X * 100., 0.1, 310., None);
            let exit = region.selected();
            assert_eq!(snapshot, (exit.front, exit.exit(), exit.target));
        }
        let exit = region.selected();
        peak = exit.front.max(peak);
        load = load.max(exit.load);
        rebound |= peak >= 20. && !exit.open() && exit.metrics()[1] == exit.metrics()[2];
        for (response, index) in responses.iter_mut().zip([i - 1, i + 1]) {
            *response = response.max(
                arm.motion.states[index]
                    .offset
                    .distance(baseline.states[index].offset),
            );
        }
    }
    println!("Peak {peak} bp, relative load {load}, neighbor responses {responses:?} nm");
    assert!(rebound && load > 0.1 && responses.iter().all(|v| *v > 0.005));
}

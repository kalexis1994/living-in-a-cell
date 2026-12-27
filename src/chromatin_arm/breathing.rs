//! Reduced, reversible peeling at the exit of each exposed core.
//! Hinge axes pass through both O3' sites crossing a base-pair boundary.
use super::linker_path::EXIT;
use crate::morphology::Variation;
use glam::{Quat, Vec3};
use std::{collections::BTreeMap, rc::Rc};

const COUNT: usize = 30;
#[derive(Clone)]
struct Contact {
    dna: usize,
    histone: usize,
    rest: f32,
    attachment: f32,
}
#[derive(Clone)]
struct Joint {
    pivot: Vec3,
    axis: Vec3,
    bend: f32,
    angle: f32,
    velocity: f32,
    contacts: Vec<Contact>,
}
pub(super) struct Breathing {
    pub core: usize,
    pub target: usize,
    pub rotation: Quat,
    pub translation: Vec3,
    pub offsets: Vec<Vec3>,
    pub affected: Rc<[usize]>,
    assignment: Rc<[(usize, usize)]>,
    joints: Vec<Joint>,
    rest: Rc<[Vec3]>,
    pub automatic: bool,
    random: Variation,
    releasing: bool,
    pub load: f32,
    pub front: f32,
    remainder: f32,
    pub moving: bool,
}
impl Breathing {
    pub fn new(
        core: usize,
        atoms: &[f32],
        path: &[Vec3],
        pdb: &str,
        seed: super::WorldSeed,
    ) -> Result<Self, String> {
        let rest: Vec<_> = atoms
            .chunks_exact(8)
            .take(13607)
            .map(Vec3::from_slice)
            .collect();
        let mut assignment = vec![];
        let mut oxygens = [[None; 2]; COUNT];
        let mut histones = vec![];
        let mut phosphates = [[None; 2]; COUNT];
        for (id, line) in pdb.lines().filter(|l| l.starts_with("ATOM  ")).enumerate() {
            let name = line[12..16].trim();
            let side = match &line[21..22] {
                "I" => 0,
                "J" => 1,
                _ => {
                    if line[76..78].trim() == "N" {
                        histones.push(id);
                    }
                    continue;
                }
            };
            let residue = line[22..26]
                .trim()
                .parse::<i32>()
                .map_err(|_| "Missing DNA residue")?;
            let pair = if side == 0 { residue } else { -residue };
            let slot = pair - 44;
            if (0..COUNT as i32).contains(&slot) {
                assignment.push((id, slot as usize));
                if name == "P" {
                    phosphates[slot as usize][side] = Some(id);
                }
            }
            let boundary = slot + 1 - side as i32;
            if name == "O3'" && (0..COUNT as i32).contains(&boundary) {
                oxygens[boundary as usize][side] = Some(rest[id]);
            }
        }
        let mut joints = vec![];
        for (i, [left, right]) in oxygens.into_iter().enumerate() {
            let pivot = left.ok_or("Missing I backbone oxygen")?;
            let axis = (right.ok_or("Missing J backbone oxygen")? - pivot).normalize();
            let pair = 117 + i;
            let tangent = (path[(pair + 3).min(146)] - path[pair - 4]).normalize();
            // Bias the drive toward the exposed face of this 1KX5 copy to
            // clear the neighboring core and the protruding H3 tail.
            let drive = path[pair].normalize() * 0.052 - Vec3::new(0.030, 0., 0.025);
            let bend = axis.cross(tangent).dot(drive);
            let mut contacts = vec![];
            for dna in phosphates[i].into_iter().flatten() {
                if let Some((histone, length)) = histones
                    .iter()
                    .map(|&id| (id, rest[id].distance(rest[dna])))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    && length < 0.85
                {
                    contacts.push(Contact {
                        dna,
                        histone,
                        rest: length,
                        attachment: 1.,
                    });
                }
            }
            joints.push(Joint {
                pivot,
                axis,
                bend,
                angle: 0.,
                velocity: 0.,
                contacts,
            });
        }
        assignment.sort_by_key(|&(_, slot)| slot);
        Ok(Self {
            core,
            target: 0,
            rotation: Quat::IDENTITY,
            translation: Vec3::ZERO,
            offsets: vec![Vec3::ZERO; rest.len()],
            affected: assignment.iter().map(|v| v.0).collect(),
            assignment: assignment.into(),
            joints,
            rest: rest.into(),
            automatic: false,
            random: Variation(seed.stream(3)),
            releasing: false,
            load: 0.,
            front: 0.,
            remainder: 0.,
            moving: false,
        })
    }
    fn instantiate(&self, core: usize, automatic: bool) -> Self {
        let seed = (core as u32)
            .wrapping_sub(self.core as u32)
            .wrapping_mul(2654435761)
            ^ self.random.0;
        Self {
            core,
            automatic,
            random: Variation(seed),
            rest: self.rest.clone(),
            assignment: self.assignment.clone(),
            affected: self.affected.clone(),
            joints: self.joints.clone(),
            offsets: vec![Vec3::ZERO; self.offsets.len()],
            target: 0,
            rotation: Quat::IDENTITY,
            translation: Vec3::ZERO,
            releasing: false,
            load: 0.,
            front: 0.,
            remainder: 0.,
            moving: false,
        }
    }
    pub fn request(&mut self, pairs: usize) {
        self.target = pairs.min(COUNT);
        self.moving = true;
    }
    // Sample a release excursion only at a settled, wrapped exit. Advance
    // one pair at a time so contact adhesion can lag behind the moving front.
    pub fn thermal_step(&mut self, dt: f32, temperature: f32) {
        if self.automatic && self.front == self.target as f32 {
            let heat = temperature.clamp(0., 500.) / 310.;
            if self.target == 0 {
                let rate = heat * (3. * (heat - 1.)).exp();
                if !self.moving && self.random.between(0., 1.) < 1. - (-rate * dt).exp() {
                    self.releasing = true;
                    self.request(1);
                }
            } else {
                if self.releasing {
                    let fraction = self.front / COUNT as f32;
                    let barrier = (0.006 + 0.14 * fraction.powi(5) + 0.032 * self.load)
                        / heat.max(0.001).powi(3);
                    if self.target == COUNT || self.random.between(0., 1.) < barrier {
                        self.releasing = false;
                    }
                }
                self.request(if self.releasing {
                    self.target + 1
                } else {
                    self.target - 1
                });
            }
        }
        if self.moving {
            self.step(dt);
        }
    }
    pub fn open(&self) -> bool {
        self.moving || self.target > 0
    }
    pub fn exit(&self) -> Vec3 {
        self.rotation * EXIT + self.translation
    }
    pub fn metrics(&self) -> Vec<f32> {
        let contacts = self.joints.iter().flat_map(|j| &j.contacts);
        vec![
            self.exit().distance(EXIT),
            contacts.clone().filter(|c| c.attachment > 0.5).count() as f32,
            contacts.count() as f32,
        ]
    }
    pub fn advance(&mut self, seconds: f32) -> bool {
        if !self.moving {
            return false;
        }
        self.remainder += seconds.clamp(0., 0.1);
        const STEP: f32 = 1. / 120.;
        let mut changed = false;
        while self.remainder >= STEP && self.moving {
            self.step(STEP);
            self.remainder -= STEP;
            changed = true;
        }
        changed
    }
    fn step(&mut self, dt: f32) {
        self.front += (self.target as f32 - self.front).clamp(-16. * dt, 16. * dt);
        let mut settled = self.front == self.target as f32;
        let mut rotation = Quat::IDENTITY;
        let mut translation = Vec3::ZERO;
        let mut atoms = self.assignment.iter().peekable();
        for (i, joint) in self.joints.iter_mut().enumerate() {
            let released = self.front >= (COUNT - i) as f32;
            let mut adhesion = 0.;
            for contact in &mut joint.contacts {
                let point = self.rest[contact.dna] + self.offsets[contact.dna];
                let gap = point.distance(self.rest[contact.histone]) - contact.rest;
                let bind = !released && gap < 0.14;
                let goal = if bind { 1. } else { 0. };
                contact.attachment += (goal - contact.attachment) * dt * 10.;
                adhesion += contact.attachment;
                settled &= (contact.attachment - if released { 0. } else { 1. }).abs() < 0.001;
            }
            let target = if released { joint.bend } else { 0. };
            // Compliant angular drive and reversible contact restoring torque.
            let torque = 85. * (target - joint.angle) - 65. * adhesion * joint.angle;
            joint.velocity = (joint.velocity + dt * torque) / (1. + dt * 17.);
            joint.angle += dt * joint.velocity;
            settled &= (joint.angle - target).abs() < 0.00001 && joint.velocity.abs() < 0.0001;
            let turn = Quat::from_axis_angle(joint.axis, joint.angle);
            translation += rotation * (joint.pivot - turn * joint.pivot);
            rotation = (rotation * turn).normalize();
            while let Some(&&(atom, slot)) = atoms.peek() {
                if slot != i {
                    break;
                }
                self.offsets[atom] = rotation * self.rest[atom] + translation - self.rest[atom];
                atoms.next();
            }
        }
        self.rotation = rotation;
        self.translation = translation;
        if settled {
            self.moving = false;
            if self.target == 0 {
                self.offsets.fill(Vec3::ZERO);
                self.rotation = Quat::IDENTITY;
                self.translation = Vec3::ZERO;
            }
        }
    }
}

#[test]
fn released_segment_clears_adjacent_reference_cores() {
    use std::collections::HashMap;
    let mut arm = super::ChromatinArm::new(include_str!("../../web/structures/1KX5.pdb")).unwrap();
    let focus = arm.focus;
    let body = &arm.cores[focus];
    let opening = arm.linkers.breathing.selected_mut();
    let mut cells: HashMap<_, Vec<Vec3>> = HashMap::new();
    let cell = |p: Vec3| (p / 0.2).floor().as_ivec3();
    for j in focus - 1..=focus + 1 {
        let neighbor = &arm.cores[j];
        for &point in opening.rest.iter().skip(if j == focus { 6021 } else { 0 }) {
            let local = body.rotation.conjugate()
                * (neighbor.center - body.center + neighbor.rotation * point);
            cells.entry(cell(local)).or_default().push(local);
        }
    }
    let records: Vec<_> = include_str!("../../web/structures/1KX5.pdb")
        .lines()
        .filter(|l| l.starts_with("ATOM  "))
        .collect();
    let mut links = vec![];
    for &id in opening.affected.iter() {
        let line = records[id];
        let number = line[22..26].trim().parse::<i32>().unwrap();
        if line[12..16].trim() != "P" {
            continue;
        }
        let previous = records
            .iter()
            .position(|other| {
                other[21..22] == line[21..22]
                    && other[12..16].trim() == "O3'"
                    && other[22..26].trim().parse::<i32>().unwrap() == number - 1
            })
            .unwrap();
        links.push((previous, id));
    }
    assert_eq!(links.len(), 59);
    for n in 1..=30 {
        opening.request(n);
        for _ in 0..20 {
            opening.advance(0.1);
        }
        for &(a, b) in &links {
            let current = |i: usize| opening.rest[i] + opening.offsets[i];
            assert!(
                (current(a).distance(current(b)) - opening.rest[a].distance(opening.rest[b])).abs()
                    < 0.00001
            );
        }
        for &atom in opening.affected.iter() {
            let p = opening.rest[atom] + opening.offsets[atom];
            for x in -1..=1 {
                for y in -1..=1 {
                    for z in -1..=1 {
                        if let Some(neighbors) = cells.get(&(cell(p) + glam::ivec3(x, y, z))) {
                            assert!(
                                neighbors
                                    .iter()
                                    .all(|q| p.distance_squared(*q) >= 0.18 * 0.18),
                                "clash at {n} bp, atom {atom}"
                            );
                        }
                    }
                }
            }
        }
    }
}

// Only the exposed interval owns exit state. Its stable chain indices survive
// camera movement, route cache eviction and changes to GPU draw order.
pub(super) struct LoopBreathing {
    template: Breathing,
    selected: usize,
    exits: BTreeMap<usize, Breathing>,
    pub active: Vec<usize>,
    pub automatic: bool,
}

impl LoopBreathing {
    pub fn new(template: Breathing) -> Self {
        let center = template.core;
        let exits = BTreeMap::from([(center, template.instantiate(center, false))]);
        Self {
            template,
            selected: center,
            exits,
            active: vec![],
            automatic: false,
        }
    }
    pub fn selected(&self) -> &Breathing {
        &self.exits[&self.selected]
    }
    pub fn selected_mut(&mut self) -> &mut Breathing {
        self.exits.get_mut(&self.selected).unwrap()
    }
    pub fn select(&mut self, index: usize) {
        if self.automatic && self.exits.contains_key(&index) {
            self.selected = index;
        }
    }
    pub fn get(&self, core: usize) -> Option<&Breathing> {
        self.exits.get(&core)
    }
    pub fn set_automatic(&mut self, enabled: bool) {
        if self.automatic == enabled {
            return;
        }
        self.automatic = enabled;
        for exit in self.exits.values_mut() {
            exit.automatic = enabled;
            if !enabled && exit.core != self.selected && exit.open() {
                exit.request(0);
            }
        }
    }
    fn is_exposed(&self, index: usize) -> bool {
        let first = self.template.core + 1 - super::EXPOSED_COUNT / 2;
        (first..first + super::EXPOSED_COUNT).contains(&index)
    }
    // Unvisited exits have the same wrapped guide as newly activated exits.
    pub fn guide_pose(&self, index: usize) -> Option<(Quat, Vec3)> {
        self.is_exposed(index).then(|| {
            let exit = self.get(index).unwrap_or(&self.template);
            (exit.rotation, exit.exit())
        })
    }
    pub fn refresh(&mut self, nearby: &[usize], cores: &[super::Core], eye: Vec3) {
        self.active.clear();
        for &index in nearby {
            if !self.is_exposed(index)
                || cores[index].center.distance(eye) > super::thermal_motion::ACTIVATE
            {
                continue;
            }
            if self.automatic {
                self.exits
                    .entry(index)
                    .or_insert_with(|| self.template.instantiate(index, true));
            }
            if self
                .exits
                .get(&index)
                .is_some_and(|exit| exit.automatic || exit.open())
            {
                self.active.push(index);
            }
        }
    }
    pub fn step(&mut self, dt: f32, temperature: f32, mut transmit: impl FnMut(&mut Breathing)) {
        for index in &self.active {
            let exit = self.exits.get_mut(index).unwrap();
            exit.thermal_step(dt, temperature);
            transmit(exit);
        }
    }
    pub fn reset_loads(&mut self) {
        self.active.clear();
        for exit in self.exits.values_mut() {
            exit.load = 0.;
        }
    }
    pub fn openings(&self, frozen: bool) -> impl Iterator<Item = &Breathing> {
        let local = self
            .active
            .iter()
            .take(if frozen { 0 } else { self.active.len() })
            .map(|index| &self.exits[index]);
        let frozen_exits = frozen.then(|| self.exits.values()).into_iter().flatten();
        local.chain(frozen_exits).filter(|exit| exit.open())
    }
}

#[test]
fn adjacent_exits_have_independent_clocks_and_share_linker_load() {
    use super::{ChromatinArm, ThermalMotion};
    let mut arm = ChromatinArm::new(include_str!("../../web/structures/1KX5.pdb")).unwrap();
    let center = arm.focus;
    let eye = arm.cores[center].center;
    let region = &mut arm.linkers.breathing;
    let mut control = LoopBreathing::new(region.template.instantiate(center, false));
    let mut baseline = ThermalMotion::new(&arm.cores, arm.seed);
    region.set_automatic(true);
    control.set_automatic(true);
    baseline.advance(&arm.cores, eye, 0., 310., Some(&mut control));
    // Suppress only the previous exit without changing either core's thermal noise.
    control.exits.get_mut(&(center - 1)).unwrap().automatic = false;
    let mut shared_load = 0f32;
    let mut simultaneous = false;
    for _ in 0..160 {
        arm.motion
            .advance(&arm.cores, eye, 0.05, 310., Some(region));
        baseline.advance(&arm.cores, eye, 0.05, 310., Some(&mut control));
        let previous = region.get(center - 1).unwrap();
        let current = region.selected();
        if previous.load > 0.01 && current.load > 0.01 && current.front != previous.front {
            simultaneous = true;
            shared_load = shared_load.max((current.load - control.selected().load).abs());
        }
    }
    println!(
        "Local exits {}, peak load difference {shared_load}",
        region.active.len()
    );
    assert!(simultaneous && shared_load > 0.001);
    assert!(region.active.len() < super::EXPOSED_COUNT);
    let snapshot = |region: &LoopBreathing| {
        let exit = region.get(center - 1).unwrap();
        (exit.random.0, exit.front, exit.exit(), exit.metrics())
    };
    let before = snapshot(region);
    let remote = arm.cores[center + 36].center;
    arm.motion
        .advance(&arm.cores, remote, 0.1, 310., Some(region));
    assert!(region.active.contains(&(center + 36)));
    assert!(!region.active.contains(&(center - 1)));
    assert_eq!(before, snapshot(region));
    arm.motion.advance(&arm.cores, eye, 0., 310., Some(region));
    assert_eq!(before, snapshot(region));
    assert!(region.active.contains(&(center - 1)));
    assert!(region.exits.len() < super::EXPOSED_COUNT);
}

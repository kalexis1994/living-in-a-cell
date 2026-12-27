//! Local constrained modes in nm. Template indices never depend on draw order.
use super::linker_path::{LinkerPaths, MAX_PAIRS, Placement};
use super::{BLOCK_SIZE, Core, ThermalMotion};
use crate::morphology::Variation;
use glam::{Quat, Vec3};
use std::collections::HashMap;

const CORE_END: usize = 13607;
use crate::thermal_modes::{ATOMIC_RANGE, atomic_weight};
const SOLVER_RANGE: f32 = 4.8;
const NONE: usize = usize::MAX;

struct Hinge {
    nitrogen: usize,
    axis: Vec3,
    pivot: Vec3,
    rotation: Quat,
    translation: Vec3,
}
struct Tail {
    hinges: Vec<Hinge>,
    tip: usize,
    end: usize,
}
// A short train of seeded impulses excites an underdamped bend. Replaying
// the bounded history makes reactivation independent of the render cadence.
fn bend_response(age: f32) -> f32 {
    if !(0.0..1.2).contains(&age) {
        return 0.;
    }
    let onset = 1. - fade(age, 0., 0.06);
    1.65 * onset * fade(age, 0.85, 1.2) * (-4.4 * age).exp() * (15. * age).sin()
}

impl Tail {
    fn prepare(&mut self, core: usize, time: f32, strength: f32) {
        const PERIOD: f32 = 0.48;
        let seed =
            (core as u32).wrapping_mul(2654435761) ^ (self.tip as u32).wrapping_mul(2246822519);
        let clock = time + Variation(seed).between(0., PERIOD);
        let latest = (clock / PERIOD).floor() as i32;
        let impulses: [_; 4] = std::array::from_fn(|i| {
            let event = latest - i as i32;
            let mut random = Variation(seed ^ (event as u32).wrapping_mul(3266489917));
            let age = clock - event as f32 * PERIOD - random.between(0., 0.13);
            (age, random.direction() * random.between(0.55, 1.15))
        });
        let count = self.hinges.len() as f32;
        let mut rotation = Quat::IDENTITY;
        let mut translation = Vec3::ZERO;
        // Compose the root first. Each upstream segment inherits the complete
        // transform of its parent, keeping both atoms of every N-CA axis fixed
        // relative to that parent.
        for (index, hinge) in self.hinges.iter_mut().rev().enumerate() {
            let delay = index as f32 * 0.029;
            let impulse: Vec3 = impulses
                .iter()
                .map(|(age, axis)| *axis * bend_response(age - delay))
                .sum();
            let gain = 0.16 + 0.32 * (index as f32 / count).powi(2);
            let angle = strength * gain * impulse.dot(hinge.axis);
            let turn = Quat::from_axis_angle(hinge.axis, angle);
            translation += rotation * (hinge.pivot - turn * hinge.pivot);
            rotation *= turn;
            hinge.rotation = rotation;
            hinge.translation = translation;
        }
    }
    fn transform(&self, atom: usize, point: Vec3) -> Vec3 {
        self.hinges
            .iter()
            .find(|h| atom < h.nitrogen)
            .map_or(point, |h| h.rotation * point + h.translation)
    }
}
struct Particle {
    atom: usize,
    body: usize,
    position: Vec3,
    origin: Vec3,
    mobility: f32,
    output: usize,
}
struct Constraint {
    a: usize,
    b: usize,
    length: f32,
}
struct Body {
    core: usize,
    start: usize,
    end: usize,
    origin: Vec3,
    rotation: Quat,
    time: f32,
}

pub(super) struct AtomicMotion {
    modes: crate::thermal_modes::ThermalModes,
    wrapped: super::wrapped_dna::WrappedDna,
    stream: usize,
    rest: Vec<Vec3>,
    radii: Vec<f32>,
    bonds: Vec<Vec<(usize, f32)>>,
    tails: Vec<Tail>,
    blocks: Vec<(usize, usize, Vec3, f32)>,
    rows: HashMap<(usize, usize), usize>,
    pub offsets: Vec<f32>,
    pub max_excursion: f32,
    particles: Vec<Particle>,
    indices: Vec<usize>,
    springs: Vec<Constraint>,
    contacts: Vec<Constraint>,
    junction_bonds: Vec<(usize, usize)>,
    buckets: Vec<usize>,
    next: Vec<usize>,
}
fn fade(distance: f32, inner: f32, outer: f32) -> f32 {
    let t = ((outer - distance) / (outer - inner)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl AtomicMotion {
    pub fn new(
        pdb: &str,
        atoms: &[f32],
        linkers: &LinkerPaths,
        wrapped_path: &[Vec3],
    ) -> Result<Self, String> {
        let rest: Vec<_> = atoms.chunks_exact(8).map(Vec3::from_slice).collect();
        let radii = atoms.chunks_exact(8).map(|r| r[3]).collect();
        let records: Vec<_> = pdb
            .lines()
            .filter(|l| l.starts_with("ATOM  ") && l.len() >= 78 && l.is_ascii())
            .collect();
        let mut tails = vec![];
        // Exposed stretches of this specific 1KX5 template. Rotate the
        // N-terminal side about N-CA, skipping proline's closed ring.
        for (chain, limit) in [(b'E', 24), (b'A', 24), (b'H', 8), (b'B', 4), (b'G', 4)] {
            let start = records
                .iter()
                .position(|l| l.as_bytes()[21] == chain)
                .ok_or("Missing histone chain")?;
            let mut hinges = vec![];
            for (i, line) in records.iter().enumerate().skip(start) {
                let residue = line[22..26].trim().parse::<usize>().unwrap_or_default();
                if line.as_bytes()[21] != chain || residue > limit {
                    break;
                }
                if line[12..16].trim() == "CA" && residue % 2 == 0 && &line[17..20] != "PRO" {
                    if i == 0 || records[i - 1][12..16].trim() != "N" {
                        return Err("Invalid N–CA axis".into());
                    }
                    hinges.push(Hinge {
                        nitrogen: i - 1,
                        pivot: rest[i],
                        rotation: Quat::IDENTITY,
                        translation: Vec3::ZERO,
                        axis: (rest[i] - rest[i - 1]).normalize(),
                    });
                }
            }
            let end = hinges.last().ok_or("Missing histone terminus")?.nitrogen;
            tails.push(Tail {
                hinges,
                tip: start,
                end,
            });
        }
        // Rest-length mechanical neighbors only, never used as chemical identity.
        let mut bonds = vec![vec![]; rest.len()];
        let mut order: Vec<_> = (0..rest.len()).collect();
        order.sort_unstable_by(|&a, &b| rest[a].x.total_cmp(&rest[b].x));
        for (k, &i) in order.iter().enumerate() {
            for &j in &order[k + 1..] {
                if rest[j].x - rest[i].x > 0.195 {
                    break;
                }
                // Terminal phosphates are separate rigid placements.
                let cap = |id: usize| {
                    usize::from(id >= linkers.template.ends[MAX_PAIRS - 1])
                        + usize::from(id >= linkers.template.ends[MAX_PAIRS])
                };
                if cap(i) != cap(j) {
                    continue;
                }
                let length = rest[i].distance(rest[j]);
                if !(0.095..=0.195).contains(&length)
                    || records.get(i).map(|r| r.as_bytes()[21])
                        != records.get(j).map(|r| r.as_bytes()[21])
                {
                    continue;
                }
                bonds[i].push((j, length));
                bonds[j].push((i, length));
            }
        }
        let blocks = super::atom_blocks(&atoms[..CORE_END * 8], 0)
            .into_iter()
            .map(|b| (b.first, b.first + b.count, b.center, b.radius))
            .chain(
                linkers
                    .blocks
                    .iter()
                    .map(|b| (b.first, b.first + b.count, b.center, b.radius)),
            )
            .collect();
        Ok(Self {
            modes: super::chromatin_modes(
                &linkers.template,
                crate::covalent_topology::pdb_bonds(records.iter().copied()),
                &super::linker_bonds(&linkers.template)?,
            ),
            stream: linkers.seed.stream(0) as usize,
            wrapped: super::wrapped_dna::WrappedDna::new(&records, wrapped_path)?,
            indices: vec![NONE; rest.len()],
            rest,
            radii,
            bonds,
            tails,
            blocks,
            rows: HashMap::new(),
            offsets: vec![],
            max_excursion: 0.,
            particles: vec![],
            springs: vec![],
            contacts: vec![],
            junction_bonds: vec![],
            buckets: vec![NONE; 32768],
            next: vec![],
        })
    }
    pub fn tail_landmarks(&self) -> (Vec3, Vec3) {
        let tail = &self.tails[0];
        (self.rest[tail.tip], self.rest[tail.end])
    }
    pub fn active_count(&self) -> usize {
        self.particles.iter().filter(|p| p.mobility > 0.).count()
    }
    pub fn clear(&mut self) {
        self.rows.clear();
        self.offsets.clear();
        self.max_excursion = 0.;
        self.particles.clear();
        self.springs.clear();
        self.contacts.clear();
        self.junction_bonds.clear();
    }
    pub fn row(&self, core: usize, first: usize) -> f32 {
        self.rows.get(&(core, first)).map_or(-1., |&row| row as f32)
    }
    pub fn update(
        &mut self,
        motion: &ThermalMotion,
        cores: &[Core],
        linkers: &LinkerPaths,
        eye: Vec3,
        temperature: f32,
    ) {
        self.clear();
        let amplitude = (temperature.clamp(0., 500.) / 310.).sqrt();
        let mut junctions = vec![];
        for &core in &motion.active {
            let rest = &cores[core];
            if rest.center.distance_squared(eye) > (ATOMIC_RANGE + 28.).powi(2) {
                continue;
            }
            let pose = motion.pose(cores, core);
            let time = motion.time(core);
            if pose.center.distance_squared(eye) < (ATOMIC_RANGE + 12.).powi(2) {
                self.sample(
                    Body {
                        core,
                        start: 0,
                        end: CORE_END,
                        origin: pose.center - eye,
                        rotation: pose.rotation,
                        time,
                    },
                    amplitude,
                    &[],
                    linkers.breathing.get(core).filter(|exit| exit.open()),
                );
            }
            if core + 1 < cores.len()
                && pose.exit.lerp(pose.next, 0.5).distance(eye)
                    < pose.exit.distance(pose.next) * 0.5 + ATOMIC_RANGE
            {
                let frames = linkers.frames(cores, motion, core);
                let pairs = frames.len() - 2;
                self.sample(
                    Body {
                        core,
                        start: CORE_END,
                        end: self.rest.len(),
                        origin: -eye,
                        rotation: Quat::IDENTITY,
                        time,
                    },
                    amplitude,
                    &frames,
                    None,
                );
                let [exit_o3, exit_o5, entry_o3, entry_o5] = linkers.junctions;
                let first = linkers.template.backbone[0];
                let last = linkers.template.backbone[pairs - 1];
                let [left, right] = linkers.template.caps;
                for (body, atom, other) in [
                    (0, exit_o3, first[0]),
                    (0, exit_o5, left),
                    (1, first[3], left),
                    (2, entry_o3, last[2]),
                    (2, entry_o5, right),
                    (1, last[1], right),
                ] {
                    junctions.push(((2 * core + body, atom), (2 * core + 1, other)));
                }
            }
        }
        let find = |key| {
            self.particles
                .binary_search_by_key(&key, |p| (p.body, p.atom))
                .ok()
        };
        for (one, two) in junctions {
            if let (Some(a), Some(b)) = (find(one), find(two))
                && self.particles[a].mobility + self.particles[b].mobility > 0.
            {
                self.junction_bonds.push((a.min(b), a.max(b)));
                self.springs.push(Constraint { a, b, length: 0.16 });
            }
        }
        if self.particles.is_empty() {
            self.apply_openings(motion, cores, linkers, false);
            return;
        }
        self.find_contacts();
        let contact_passes = if self
            .contacts
            .iter()
            .any(|c| self.particles[c.a].body != self.particles[c.b].body)
        {
            10
        } else {
            5
        };
        for pass in 0..contact_passes + 55 {
            if pass < contact_passes {
                for pair in &self.contacts {
                    pair.project(&mut self.particles, true);
                }
            }
            let mut worst = 0f32;
            for pair in &self.springs {
                worst = worst.max(pair.project(&mut self.particles, false));
            }
            if pass >= contact_passes && worst < 0.00003 {
                break;
            }
        }
        for p in &self.particles {
            let delta = p.position - p.origin;
            self.max_excursion = self.max_excursion.max(delta.length_squared());
            self.offsets[p.output..p.output + 3].copy_from_slice(&delta.to_array());
        }
        self.max_excursion = self.max_excursion.sqrt();
        self.apply_openings(motion, cores, linkers, false);
    }
    pub fn apply_openings(
        &mut self,
        motion: &ThermalMotion,
        cores: &[Core],
        linkers: &LinkerPaths,
        frozen: bool,
    ) {
        let mut max_delta = 0f32;
        for opening in linkers.breathing.openings(frozen) {
            let rotation = motion.pose(cores, opening.core).rotation;
            for &atom in opening.affected.iter() {
                let delta = rotation * opening.offsets[atom];
                if delta == Vec3::ZERO {
                    continue;
                }
                max_delta = max_delta.max(delta.length_squared());
                let first = atom / BLOCK_SIZE * BLOCK_SIZE;
                let row = *self.rows.entry((opening.core, first)).or_insert_with(|| {
                    let row = self.offsets.len() / (4 * BLOCK_SIZE);
                    self.offsets.resize(self.offsets.len() + 4 * BLOCK_SIZE, 0.);
                    row
                });
                let output = 4 * (row * BLOCK_SIZE + atom - first);
                let total = Vec3::from_slice(&self.offsets[output..]) + delta;
                self.offsets[output..output + 3].copy_from_slice(&total.to_array());
            }
        }
        self.max_excursion += max_delta.sqrt();
    }

    fn sample(
        &mut self,
        body: Body,
        amplitude: f32,
        frames: &[Placement],
        opening: Option<&super::breathing::Breathing>,
    ) {
        let begin = self.particles.len();
        let stream = body.core ^ self.stream;
        let phase = (stream as u32).wrapping_mul(2654435761) as f32 * 1.46e-9;
        let wave = crate::thermal_modes::thermal_wave(body.time, phase);
        let strength = amplitude * (body.time * 4.).min(1.);
        let core_eye = body.rotation.conjugate() * -body.origin;
        let tail_weight = |tail: &Tail| fade(self.rest[tail.tip].distance(core_eye), 6., 12.);
        if body.start == 0 {
            for tail in &mut self.tails {
                let weight = tail_weight(tail);
                if weight > 0. {
                    tail.prepare(stream, body.time, strength * weight);
                }
            }
        }
        let core_blocks = CORE_END.div_ceil(BLOCK_SIZE);
        let count = if frames.is_empty() {
            core_blocks
        } else {
            frames.len()
        };
        for slot in 0..count {
            let (index, origin, rotation) = if frames.is_empty() {
                (slot, body.origin, body.rotation)
            } else {
                let index = if slot + 2 < frames.len() {
                    slot
                } else {
                    MAX_PAIRS + slot + 2 - frames.len()
                };
                let frame = frames[slot];
                (
                    core_blocks + index,
                    body.origin + frame.origin,
                    frame.rotation,
                )
            };
            let eye = rotation.conjugate() * -origin;
            let (first, end, center, radius) = self.blocks[index];

            if first < body.start || first >= body.end {
                continue;
            }
            let near = (opening.is_some() && first < 6021)
                || center.distance_squared(eye) < (ATOMIC_RANGE + radius).powi(2);
            let flex = body.start == 0
                && self
                    .tails
                    .iter()
                    .any(|t| t.tip < end && t.end + 1 >= first && tail_weight(t) > 0.);
            if !near && !flex {
                continue;
            }
            let row = self.offsets.len() / 4;
            for atom in first..end.min(body.end) {
                let point = self.rest[atom];
                let delta = opening.map_or(Vec3::ZERO, |b| b.offsets[atom]);
                let distance = (point + delta).distance(eye);
                let tail = if flex {
                    self.tails.iter().find(|t| atom >= t.tip && atom <= t.end)
                } else {
                    None
                };
                let bend = tail.map_or(0., tail_weight);
                let weight = atomic_weight(distance);
                if distance > SOLVER_RANGE + 0.45
                    && bend == 0.
                    && !(flex && self.tails.iter().any(|t| atom == t.end + 1))
                {
                    // Outside the contact shell only sample the cached modes.
                    if weight > 0. {
                        let offset = rotation * self.modes.sample(atom, wave) * (strength * weight);
                        self.offsets.resize((row + BLOCK_SIZE) * 4, 0.);
                        let slot = 4 * (row + atom - first);
                        self.offsets[slot..slot + 3].copy_from_slice(&offset.to_array());
                    }
                    continue;
                }
                let mobility = fade(distance, 2.8, SOLVER_RANGE);
                let mut target = tail
                    .filter(|_| bend > 0.)
                    .map_or(point, |t| t.transform(atom, point));
                target =
                    self.wrapped
                        .displaced(atom, target, body.time, phase, strength * mobility);
                target += self.modes.sample(atom, wave) * (strength * weight);
                let rest_position = origin + rotation * (point + delta);
                self.indices[atom] = self.particles.len();
                self.particles.push(Particle {
                    atom,
                    body: body.core * 2 + usize::from(body.start != 0),
                    origin: rest_position,
                    position: origin + rotation * (target + delta),
                    mobility: mobility.max(bend),
                    output: 4 * (row + atom - first),
                });
            }
            if self.offsets.len() > row * 4
                || self.particles.last().is_some_and(|p| p.output >= row * 4)
            {
                self.rows.insert((body.core, first), row / BLOCK_SIZE);
                self.offsets.resize((row + BLOCK_SIZE) * 4, 0.);
            }
        }
        for (index, p) in self.particles.iter().enumerate().skip(begin) {
            for &(other, length) in &self.bonds[p.atom] {
                let j = self.indices[other];
                if j != NONE && index < j && (p.mobility > 0. || self.particles[j].mobility > 0.) {
                    // At the edge of the local solve, the two fixed neighbors
                    // already follow the coarse bend. Fade only the correction.
                    let length = if body.start == CORE_END {
                        let native = p.origin.distance(self.particles[j].origin);
                        native
                            + (length - native)
                                * (p.mobility.min(self.particles[j].mobility) * 2.).min(1.)
                    } else {
                        length
                    };
                    self.springs.push(Constraint {
                        a: index,
                        b: j,
                        length,
                    });
                }
            }
        }
        for p in &self.particles[begin..] {
            self.indices[p.atom] = NONE;
        }
    }
    // Periodic bucket addresses are only a hash. Check real distances in nm.
    fn find_contacts(&mut self) {
        self.buckets.fill(NONE);
        self.next.clear();
        for (i, p) in self.particles.iter().enumerate() {
            let cell = (p.position / 0.40).floor().as_ivec3();
            let bucket =
                |x: i32, y: i32, z: i32| ((x & 31) + 32 * (y & 31) + 1024 * (z & 31)) as usize;
            for z in cell.z - 1..=cell.z + 1 {
                for y in cell.y - 1..=cell.y + 1 {
                    for x in cell.x - 1..=cell.x + 1 {
                        let mut j = self.buckets[bucket(x, y, z)];
                        while j != NONE {
                            let q = &self.particles[j];
                            let separation = p.position.distance_squared(q.position);
                            if separation < 0.38 * 0.38 && p.mobility + q.mobility > 0. {
                                let mut length = (self.radii[p.atom] + self.radii[q.atom]) * 0.94;
                                if p.body != q.body && self.junction_bonds.contains(&(j, i)) {
                                    j = self.next[j];
                                    continue;
                                }
                                if p.body == q.body
                                    && p.body % 2 == 1
                                    && self.bonds[p.atom].iter().any(|&(other, _)| other == q.atom)
                                {
                                    j = self.next[j];
                                    continue;
                                }
                                if p.body == q.body {
                                    let native = p.origin.distance(q.origin);
                                    if native < 0.21 {
                                        j = self.next[j];
                                        continue;
                                    }
                                    length = length.min(native - 0.004);
                                }
                                if separation < (length + 0.015).powi(2) {
                                    self.contacts.push(Constraint { a: i, b: j, length });
                                }
                            }
                            j = self.next[j];
                        }
                    }
                }
            }
            let head = &mut self.buckets[bucket(cell.x, cell.y, cell.z)];
            self.next.push(*head);
            *head = i;
        }
    }
}
impl Constraint {
    fn project(&self, particles: &mut [Particle], repel: bool) -> f32 {
        let a = &particles[self.a];
        let b = &particles[self.b];
        let delta = b.position - a.position;
        let distance = delta.length();
        if repel && distance >= self.length {
            return 0.;
        }
        let error = distance - self.length;
        // Soften deep clashes in the synthetic fold rather than pulling a
        // single atom out of its residue to resolve them in one iteration.
        let wa = a.mobility;
        let wb = b.mobility;
        let correction = if repel {
            error.max(-0.012) / (wa + wb).max(1.)
        } else {
            error / (wa + wb)
        };
        let shift = if distance > 1e-7 {
            delta * (correction / distance)
        } else {
            Vec3::X * correction
        };
        particles[self.a].position += shift * wa;
        particles[self.b].position -= shift * wb;
        error.abs()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Explorer, chromatin_arm::ChromatinArm};
    #[test]
    fn tail_impulse_has_a_delayed_rebound_and_settles() {
        assert_eq!(bend_response(-0.01), 0.);
        assert!(bend_response(0.10) > 0.9);
        assert!(bend_response(0.30) < -0.35);
        assert_eq!(bend_response(1.20), 0.);
    }
    #[test]
    fn near_field_bends_the_tip_and_keeps_bonds_and_identity() {
        let mut arm = ChromatinArm::new(include_str!("../../web/structures/1KX5.pdb")).unwrap();
        let mut world = Explorer::new();
        arm.locate_tail(&mut world);
        let tail = &arm.atomic.tails[0];
        let tip = tail.tip;
        let base = tail.end;
        let mut tip_peak = 0f32;
        let mut base_peak = 0f32;
        let mut error = 0f32;
        for _ in 0..50 {
            arm.advance_thermal(&world, 0.05, 310.);
            let local = &arm.atomic;
            let offset = |atom| {
                let p = local
                    .particles
                    .iter()
                    .find(|p| p.atom == atom && p.body == 2 * arm.focus)
                    .unwrap();
                let row = local.row(arm.focus, atom / BLOCK_SIZE * BLOCK_SIZE);
                assert!(row >= 0.);
                let packed = Vec3::from_slice(
                    &local.offsets[(row as usize * BLOCK_SIZE + atom % BLOCK_SIZE) * 4..],
                );
                assert_eq!(packed, p.position - p.origin);
                packed.length()
            };
            tip_peak = tip_peak.max(offset(tip));
            base_peak = base_peak.max(offset(base));
            for bond in &local.springs {
                let a = &local.particles[bond.a];
                let b = &local.particles[bond.b];
                if a.body == 2 * arm.focus {
                    error = error.max((a.position.distance(b.position) - bond.length).abs());
                }
            }
        }
        println!("tip {tip_peak} base {base_peak} error {error}");
        assert!(tip_peak > 0.5 && base_peak < 0.02 && error < 0.003);
        let label = arm.describe(tip);
        let time = arm.motion.time(arm.focus);
        let original_eye = world.camera.position;
        let snapshot = arm.atomic_offsets();
        arm.focus(&mut world, false);
        arm.advance_thermal(&world, 0.05, 310.);
        assert!(arm.atomic_offsets().is_empty());
        assert_eq!(arm.motion.time(arm.focus), time);
        // Rebuild all visible displacements from the saved clock and eye.
        world.camera.position = original_eye;
        arm.motion.advance(&arm.cores, original_eye, 0., 310., None);
        arm.atomic
            .update(&arm.motion, &arm.cores, &arm.linkers, original_eye, 310.);
        assert_eq!(arm.atomic_offsets(), snapshot);
        arm.locate_tail(&mut world);
        arm.advance_thermal(&world, 0.05, 310.);
        assert_eq!(arm.describe(tip), label);
        assert!((1..CORE_END).contains(&arm.active_atoms()));
    }
    #[test]
    fn local_contacts_separate_different_bodies_without_expanding_native_contacts() {
        let mut arm = ChromatinArm::new(include_str!("../../web/structures/1KX5.pdb")).unwrap();
        let local = &mut arm.atomic;
        for (body, x) in [(0, -0.14), (1, 0.14), (1, 0.38)] {
            let position = Vec3::X * x;
            local.particles.push(Particle {
                atom: 0,
                body,
                position,
                origin: position,
                mobility: 1.,
                output: 0,
            });
        }
        local.find_contacts();
        for pair in &local.contacts {
            pair.project(&mut local.particles, true);
        }
        let p = &local.particles;
        assert!(p[0].position.distance(p[1].position) > 0.28);
        assert!(p[1].position.distance(p[2].position) <= 0.241);
    }
    #[test]
    fn contacts_reduce_clashes_at_linker_junctions() {
        let mut arm = ChromatinArm::new(include_str!("../../web/structures/1KX5.pdb")).unwrap();
        let mut world = Explorer::new();
        let mut before = 0.;
        let mut after = 0.;
        let mut worst = 0f32;
        let mut count = 0;
        let mut severe = [0usize; 2];
        for offset in [-90, 0, 1, 2, -2] {
            world.camera.position =
                arm.cores[(arm.focus as i32 + offset) as usize].exit + Vec3::Y * 2.;
            for _ in 0..10 {
                arm.advance_thermal(&world, 0.05, 310.);
                let local = &arm.atomic;
                for pair in &local.contacts {
                    let a = &local.particles[pair.a];
                    let b = &local.particles[pair.b];
                    if a.body == b.body {
                        continue;
                    }
                    count += 1;
                    if a.mobility > 0.9 && b.mobility > 0.9 {
                        severe[0] += usize::from(a.origin.distance(b.origin) < 0.18);
                        severe[1] += usize::from(a.position.distance(b.position) < 0.18);
                    }
                    before += (pair.length - a.origin.distance(b.origin)).max(0.);
                    after += (pair.length - a.position.distance(b.position)).max(0.);
                }
                for pair in &local.springs {
                    let a = &local.particles[pair.a];
                    let b = &local.particles[pair.b];
                    worst = worst.max((pair.length - a.position.distance(b.position)).abs());
                }
            }
        }
        println!(
            "severe {severe:?}, interbody pairs {count} deficit {before} -> {after} worst bond error {worst}"
        );
        assert_eq!(severe[1], 0);
        assert!(count > 0 && after < before * 0.65 && worst < 0.002);
    }
}

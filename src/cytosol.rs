//! A bounded, seeded window of soluble molecules. All lengths are in nm.
use crate::brownian::{BrownianField, Motion, Particle};
use crate::collision_shape::CollisionShape;
use crate::{Explorer, cell_world::WorldScenery, chemistry::Element, morphology::Variation};
use glam::{IVec3, Mat3, Quat, Vec3};
use std::collections::HashMap;
use std::rc::Rc;
use wasm_bindgen::prelude::*;

const ATOMIC_RANGE: f32 = 26.;
const HAZE_RANGE: f32 = 63.;
const INITIAL_MARGIN: f32 = 0.55;
const MAX_TRAVEL: f32 = 3.;
const MOTION_RANGE: f32 = 28.;
const PITCH: f32 = 9.;
const WINDOW: i32 = 9;

struct SoluteAtom {
    serial: u32,
    residue: i32,
    position: Vec3,
    element: Element,
}

struct Solute {
    shape: Rc<CollisionShape>,
    atoms: Vec<SoluteAtom>,
    radius: f32,
    tint: Vec3,
}

impl Solute {
    fn parse(pdb: &str, tint: Vec3) -> Result<Self, String> {
        let mut atoms = Vec::new();

        for line in pdb.lines().filter(|l| l.starts_with("ATOM  ")) {
            if !line.is_ascii() || line.len() < 78 {
                return Err("Incomplete protein record".into());
            }
            if !matches!(line.as_bytes()[16], b' ' | b'A') || &line[21..22] != "A" {
                continue;
            }
            let coordinate = |i| {
                line[i..i + 8]
                    .trim()
                    .parse::<f32>()
                    .map_err(|_| "Invalid protein coordinate")
            };
            let position = Vec3::new(coordinate(30)?, coordinate(38)?, coordinate(46)?) * 0.1;
            if !position.is_finite() {
                return Err("Non-finite protein coordinate".into());
            }
            let element = match line[76..78].trim() {
                "C" => Element::Carbon,
                "O" => Element::Oxygen,
                "N" => Element::Nitrogen,
                "S" => Element::Sulfur,
                other => return Err(format!("Unsupported protein element {other}")),
            };

            atoms.push(SoluteAtom {
                serial: line[6..11]
                    .trim()
                    .parse()
                    .map_err(|_| "Invalid protein serial")?,
                residue: line[22..26]
                    .trim()
                    .parse()
                    .map_err(|_| "Invalid residue number")?,
                position,
                element,
            });
        }
        if atoms.is_empty() {
            return Err("Missing protein chain A".into());
        }
        Self::centered(atoms, tint, PITCH * 0.5)
    }
    fn metabolite(sdf: &str, tint: Vec3) -> Result<Self, String> {
        let mut rows = sdf.lines().skip(3);
        let count = rows
            .next()
            .and_then(|r| r.get(..3))
            .and_then(|s| s.trim().parse::<usize>().ok())
            .ok_or("Invalid SDF header")?;
        let mut atoms = Vec::new();
        for serial in 1..=count {
            let mut columns = rows.next().ok_or("Missing SDF atom")?.split_whitespace();
            let mut coordinate = || {
                columns
                    .next()
                    .and_then(|v| v.parse::<f32>().ok())
                    .filter(|x| x.is_finite())
                    .ok_or("Invalid SDF coordinate")
            };
            let position = Vec3::new(coordinate()?, coordinate()?, coordinate()?) * 0.1;
            let element = match columns.next() {
                Some("H") => continue,
                Some("S") => Element::Sulfur,
                Some("P") => Element::Phosphorus,
                Some("C") => Element::Carbon,
                Some("N") => Element::Nitrogen,
                Some("O") => Element::Oxygen,
                _ => return Err("Unsupported metabolite element".into()),
            };
            atoms.push(SoluteAtom {
                position,
                element,
                serial: serial as u32,
                residue: 1,
            });
        }
        Self::centered(atoms, tint, 1.65)
    }
    fn centered(mut atoms: Vec<SoluteAtom>, tint: Vec3, limit: f32) -> Result<Self, String> {
        if atoms.is_empty() {
            return Err("Missing solute atoms".into());
        }
        let center = atoms.iter().map(|atom| atom.position).sum::<Vec3>() / atoms.len() as f32;
        let mut radius = 0_f32;
        for atom in &mut atoms {
            atom.position -= center;
            radius = radius.max(atom.position.length() + atom.element.radius_nm());
        }
        if radius + INITIAL_MARGIN > limit {
            return Err("Solute exceeds the local exclusion radius".into());
        }
        let shape = Rc::new(CollisionShape::new(
            atoms
                .iter()
                .map(|a| (a.position, a.element.radius_nm()))
                .collect(),
        ));
        Ok(Self {
            shape,
            atoms,
            radius,
            tint,
        })
    }
}

#[derive(Clone, Copy)]
struct Site {
    origin: Vec3,
    kind: usize,
    priority: u32,
}

fn site(seed: u32, cell: IVec3) -> Site {
    let mut key = seed ^ 0x32f8_5c71;
    for coordinate in cell.to_array() {
        key ^= coordinate as u32;
        key = (key ^ (key >> 16)).wrapping_mul(0x7feb_352d);
        key = (key ^ (key >> 15)).wrapping_mul(0x846c_a68b);
        key ^= key >> 16;
    }
    let mut random = Variation(key);
    let offset = Vec3::from_array(std::array::from_fn(|_| random.between(0., 1.)));
    Site {
        origin: (cell.as_vec3() + offset) * PITCH,
        kind: usize::from(random.between(0., 1.) < 0.32),
        priority: key,
    }
}

impl Site {
    fn identity(self) -> [u32; 3] {
        self.origin.to_array().map(f32::to_bits)
    }

    fn particle(
        self,
        template: &Solute,
        travel: f32,
        previous: &HashMap<[u32; 3], Motion>,
    ) -> Particle<Site> {
        let mut random = Variation(self.priority ^ 0xa6b1_925d);
        let orientation = Quat::from_rotation_arc(Vec3::Z, random.direction())
            * Quat::from_rotation_z(random.between(0., std::f32::consts::TAU));
        Particle {
            data: self,
            orientation,
            shape: Some(template.shape.clone()),
            home: self.origin,
            radius: template.radius,
            travel,
            motion: previous
                .get(&self.identity())
                .copied()
                .unwrap_or_else(|| Motion::new(self.priority ^ 0x91af_2793)),
        }
    }
}

#[wasm_bindgen]
pub struct Cytosol {
    seed: u32,
    templates: [Solute; 4],
    window: Option<IVec3>,
    molecules: Vec<Particle<Site>>,
    dynamics: BrownianField,
    frames: [Vec<f32>; 4],
    density: Vec<f32>,
}

impl Cytosol {
    fn clearance(&self, site: Site) -> f32 {
        self.templates[site.kind].radius + INITIAL_MARGIN
    }

    fn refresh(&mut self, scene: &WorldScenery, eye: Vec3) {
        let anchor = (eye / PITCH).floor().as_ivec3();
        if self.window == Some(anchor) {
            return;
        }
        self.window = Some(anchor);
        let previous: HashMap<_, _> = self
            .molecules
            .drain(..)
            .filter(|p| p.motion.rotation != Quat::IDENTITY || p.motion.offset != Vec3::ZERO)
            .map(|p| (p.data.identity(), p.motion))
            .collect();
        let obstacles: Vec<_> = scene
            .obstacles
            .iter()
            .copied()
            .filter(|(p, r)| p.distance_squared(eye) < (r + 160.).powi(2))
            .collect();
        // Include a halo so acceptance never depends on which window is resident.
        let width = 2 * WINDOW + 1;
        let offset = |i: i32| {
            IVec3::new(i % width, (i / width) % width, i / (width * width)) - IVec3::splat(WINDOW)
        };
        let sites: Vec<_> = (0..width.pow(3))
            .map(|i| site(self.seed, anchor + offset(i)))
            .collect();
        let neighbors: [i32; 27] = std::array::from_fn(|i| {
            let i = i as i32;
            i % 3 - 1 + width * ((i / 3) % 3 - 1) + width * width * (i / 9 - 1)
        });
        let available = |center: Vec3, radius: f32| {
            scene.plasma.contains(center, radius + 4.)
                && !scene.nuclear.contains(center, -radius - 8.)
                && !obstacles
                    .iter()
                    .any(|(p, r)| center.distance_squared(*p) < (radius + r).powi(2))
        };
        let create = |candidate: Site, clearance: f32| {
            let radius = clearance - INITIAL_MARGIN;
            let travel = if available(candidate.origin, radius + MAX_TRAVEL) {
                MAX_TRAVEL
            } else {
                INITIAL_MARGIN
            };
            candidate.particle(&self.templates[candidate.kind], travel, &previous)
        };
        let mut accepted = vec![false; sites.len()];
        for (i, &candidate) in sites.iter().enumerate() {
            let delta = offset(i as i32);
            if delta.abs().max_element() >= WINDOW || delta.length_squared() > 81 {
                continue;
            }
            let center = candidate.origin;
            let radius = self.clearance(candidate);
            if !available(center, radius) {
                continue;
            }
            if neighbors.iter().any(|&step| {
                let other = sites[(i as i32 + step) as usize];
                (other.priority, step) < (candidate.priority, 0)
                    && center.distance_squared(other.origin)
                        < (radius + self.clearance(other)).powi(2)
            }) {
                continue;
            }
            accepted[i] = true;
            self.molecules.push(create(candidate, radius));
        }
        // Jitter within disjoint subcells. A 1.65 nm inset covers the entire
        // swept metabolite. Only protein exclusion needs a neighbor query.
        for (i, parent) in sites.iter().enumerate() {
            let delta = offset(i as i32);
            if delta.length_squared() > 36 {
                continue;
            }
            let base = (anchor + delta).as_vec3() * PITCH;
            let mut random = Variation(parent.priority ^ 0x24ac_d8f2);
            for slot in 0..8 {
                let shift = Vec3::from_array(std::array::from_fn(|axis| {
                    let side = ((slot >> axis) & 1) as f32;
                    side * PITCH * 0.5 + random.between(1.65, PITCH * 0.5 - 1.65)
                }));
                let origin = base + shift;
                let kind = if random.between(0., 1.) < 0.42 { 2 } else { 3 };
                let candidate = Site {
                    origin,
                    kind,
                    priority: random.0,
                };
                let radius = self.clearance(candidate);
                if !available(origin, radius)
                    || neighbors.iter().any(|&step| {
                        let j = (i as i32 + step) as usize;
                        accepted[j]
                            && sites[j].origin.distance_squared(origin)
                                < (radius + self.clearance(sites[j])).powi(2)
                    })
                {
                    continue;
                }
                self.molecules.push(create(candidate, radius));
            }
        }
    }
}

#[wasm_bindgen]
impl Cytosol {
    #[wasm_bindgen(constructor)]
    pub fn new(
        seed: u32,
        ubiquitin: &str,
        calmodulin: &str,
        atp: &str,
        glutathione: &str,
    ) -> Result<Self, String> {
        Ok(Self {
            seed,
            templates: [
                Solute::parse(ubiquitin, Vec3::new(0.36, 0.80, 0.66))?,
                Solute::parse(calmodulin, Vec3::new(0.99, 0.59, 0.33))?,
                Solute::metabolite(atp, Vec3::new(0.69, 0.51, 0.99))?,
                Solute::metabolite(glutathione, Vec3::new(0.42, 0.78, 0.98))?,
            ],
            window: None,
            molecules: Vec::new(),
            dynamics: BrownianField::new(MOTION_RANGE, 0.65),
            frames: Default::default(),
            density: Vec::new(),
        })
    }
    pub fn atom_horizon(&self) -> f32 {
        ATOMIC_RANGE
    }
    pub fn density_horizon(&self) -> f32 {
        HAZE_RANGE
    }
    pub fn template(&self, kind: usize) -> Vec<f32> {
        let mut data = Vec::new();
        let protein = &self.templates[kind];
        for atom in &protein.atoms {
            data.extend(atom.position.to_array());
            data.push(atom.element.radius_nm());
            let tint = match atom.element {
                Element::Nitrogen => Vec3::new(0.24, 0.42, 0.97),
                Element::Oxygen => Vec3::new(0.98, 0.27, 0.24),
                Element::Sulfur => Vec3::new(1., 0.85, 0.2),
                Element::Phosphorus => Vec3::new(1., 0.54, 0.18),
                _ => protein.tint,
            };
            data.extend(protein.tint.lerp(tint, 0.63).to_array());
            data.push(atom.element.atomic_number() as f32);
        }
        data
    }
    pub fn source_ids(&self, kind: usize) -> Vec<i32> {
        self.templates[kind]
            .atoms
            .iter()
            .flat_map(|a| [a.serial as i32, a.residue])
            .collect()
    }
    pub fn suspend(&mut self) {
        self.dynamics.suspend();
    }
    pub fn update(
        &mut self,
        scene: &WorldScenery,
        world: &Explorer,
        time: f32,
        aspect: f32,
        focal: f32,
    ) -> bool {
        let eye = world.camera.position;
        // Keep the preload margin independent of the resident simulation window.
        if scene.nuclear.contains(eye, 128.) || !scene.plasma.contains(eye, -128.) {
            self.suspend();
            self.density.clear();
            for batch in &mut self.frames {
                batch.clear();
            }
            return false;
        }
        self.refresh(scene, eye);
        self.dynamics.advance(&mut self.molecules, eye, time);
        self.density.clear();
        for batch in &mut self.frames {
            batch.clear();
        }
        let view = Mat3::from_mat4(world.camera.view());
        let slope = glam::vec2(aspect, 1.) / focal;
        let scale = glam::vec2(
            (1. + slope.x * slope.x).sqrt(),
            (1. + slope.y * slope.y).sqrt(),
        );
        for particle in &self.molecules {
            let site = &particle.data;
            if site.origin.distance_squared(eye) > (HAZE_RANGE + INITIAL_MARGIN).powi(2) {
                continue;
            }
            if site.kind >= 2
                && site.origin.distance_squared(eye) > (ATOMIC_RANGE + 1.65 + MAX_TRAVEL).powi(2)
            {
                continue;
            }
            let center = particle.home + particle.motion.offset;
            let relative = center - eye;
            let kind = site.kind;
            let radius = self.templates[kind].radius;
            let p = view * relative;
            if p.z > radius
                || (p.truncate().abs() + p.z * slope)
                    .cmpgt(scale * (radius + 3.))
                    .any()
            {
                continue;
            }
            if kind < 2 {
                self.density.extend(center.to_array());
                self.density.push(if kind == 0 { 4. } else { 7. });
            }
            if relative.length_squared() < (ATOMIC_RANGE + radius).powi(2) {
                self.frames[kind].extend(center.to_array());
                let rotation = Mat3::from_quat(particle.motion.rotation * particle.orientation);
                self.frames[kind].extend(rotation.to_cols_array());
            }
        }
        !self.density.is_empty() || self.frames.iter().any(|batch| !batch.is_empty())
    }
    pub fn frames(&self, kind: usize) -> Vec<f32> {
        self.frames[kind].clone()
    }
    pub fn density_samples(&self) -> Vec<f32> {
        self.density.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Cytosol {
        Cytosol::new(
            17,
            include_str!("../web/structures/1UBQ.pdb"),
            include_str!("../web/structures/1CLL.pdb"),
            include_str!("../web/structures/ATP.sdf"),
            include_str!("../web/structures/GSH.sdf"),
        )
        .unwrap()
    }
    #[test]
    fn templates_preserve_sources_and_scale() {
        let field = sample();
        assert_eq!(field.template(0).len(), 602 * 8);
        assert_eq!(field.template(1).len(), 1130 * 8);
        assert_eq!(field.template(2).len(), 31 * 8);
        assert_eq!(field.template(3).len(), 20 * 8);
        assert_eq!(field.source_ids(0)[..2], [1, 1]);
        let protein = &field.templates[0];
        assert!(
            (protein.atoms[0]
                .position
                .distance(protein.atoms[1].position)
                - 0.147)
                .abs()
                < 0.002
        );
        assert!(protein.radius > 2.6 && protein.radius < 2.9);
    }
    #[test]
    fn hierarchy_matches_exhaustive_contacts_for_rotated_solutes() {
        let field = sample();
        let mut hits = 0;
        for (left, right) in [(0, 2), (1, 3), (2, 3), (0, 1)] {
            let a = &field.templates[left];
            let b = &field.templates[right];
            for step in 0..6 {
                let rotation = Mat3::from_rotation_y(0.73 * step as f32);
                let shift = Vec3::X * ((step as f32 + 1.) / 6. * (a.radius + b.radius));
                let contact = a.shape.penetration(&b.shape, shift, rotation);
                let mut deepest = 0_f32;
                for atom in &b.atoms {
                    let center = shift + rotation * atom.position;
                    for other in &a.atoms {
                        let sum = atom.element.radius_nm() + other.element.radius_nm();
                        deepest = deepest.max(sum - center.distance(other.position));
                    }
                }
                assert_eq!(contact != Vec3::ZERO, deepest > 0.);
                if deepest > 0. {
                    hits += 1;
                    assert!((contact.length() - deepest - 0.001).abs() < 1e-5);
                }
            }
        }
        assert!(hits > 0 && hits < 24);
    }

    #[test]
    fn local_sites_are_separated_and_repeat_after_travel() {
        let mut field = sample();
        let scenery = WorldScenery::new(17);
        let mut world = Explorer::new();
        world.destination("cell");
        assert!(!scenery.near_cytosol(&world));
        world.destination("cytoplasm");
        assert!(scenery.near_cytosol(&world));
        assert!(field.update(&scenery, &world, 8., 1.6, 2.1));
        let frames = field.frames.clone();
        assert!(!frames[0].is_empty());
        for (i, a) in field.molecules.iter().enumerate() {
            let radius = field.clearance(a.data);
            for b in &field.molecules[..i] {
                assert!(a.data.origin.distance(b.data.origin) >= radius + field.clearance(b.data));
            }
        }
        field.update(&scenery, &world, 9., 1.6, 2.1);
        assert_ne!(frames, field.frames);
        let before_suspension = field.frames.clone();
        let moving = field
            .molecules
            .iter()
            .find(|p| p.home.distance(world.camera.position) < 10.)
            .unwrap();
        let home = moving.home;
        let motion = moving.motion;
        assert_ne!(motion.offset, Vec3::ZERO);
        world.camera.position += Vec3::X * PITCH;
        field.update(&scenery, &world, 9., 1.6, 2.1);
        let carried = field.molecules.iter().find(|p| p.home == home).unwrap();
        assert_eq!(carried.motion.offset, motion.offset);
        assert_eq!(carried.motion.rotation, motion.rotation);
        world.camera.position = Vec3::ZERO;
        assert!(!scenery.near_cytosol(&world));
        assert!(!field.update(&scenery, &world, 10., 1.6, 2.1));
        world.destination("cytoplasm");
        field.update(&scenery, &world, 20., 1.6, 2.1);
        assert_eq!(before_suspension, field.frames);
        let mut replay = sample();
        replay.update(&scenery, &world, 8., 1.6, 2.1);
        assert_eq!(frames, replay.frames);
        assert_ne!(site(17, IVec3::ZERO).origin, site(18, IVec3::ZERO).origin);
    }
}

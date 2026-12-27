//! One source sector of the dilated human NPC, instanced with PDB assembly 1.
use crate::pore_motion::{PoreMotion, coordinates};
use crate::{
    Explorer,
    chemistry::Element,
    nuclear_envelope::{NuclearLayer, SEPARATION},
};
use glam::{IVec3, Mat3, Vec3};
use std::{cell::RefCell, collections::HashMap, f32::consts::FRAC_PI_4, rc::Rc};
use wasm_bindgen::prelude::*;

const SECTOR_ATOMS: usize = 617_133;
const BLOCK: f32 = 2.;
const DETAIL: f32 = 18.;
const MOTION_MARGIN: f32 = 58.;
const GRID: usize = 332;
const VOLUME_WIDTH: usize = 256;
const VOXEL_NM: f32 = 168. / VOLUME_WIDTH as f32;
const VOLUME_DEPTH: usize = VOLUME_WIDTH / 2;
const VOLUME_RADIUS: f32 = 92.;
const SIGHT: f32 = 320.;
const DEPTH: usize = 104;

pub(crate) fn frame(pore: Vec3) -> (Vec3, Mat3) {
    let axis = pore.normalize();
    let x = axis.any_orthonormal_vector();
    (
        pore - axis * (SEPARATION * 0.5),
        Mat3::from_cols(x, axis.cross(x), axis),
    )
}

pub(crate) struct Exclusion(Vec<u8>);
impl Exclusion {
    fn index(site: IVec3) -> Option<usize> {
        let [x, y, z] = site.to_array().map(|n| n as usize);
        (x < GRID && y < GRID && z < DEPTH).then(|| x + GRID * (y + GRID * z))
    }
    fn grid(point: Vec3) -> Vec3 {
        point * 2. + Vec3::new(GRID as f32, GRID as f32, DEPTH as f32) * 0.5
    }
    fn record(&mut self, point: Vec3) {
        let cell = Self::grid(point).floor().as_ivec3();
        for z in 0..=1 {
            for y in 0..=1 {
                for x in 0..=1 {
                    if let Some(i) = Self::index(cell + IVec3::new(x, y, z)) {
                        self.0[i] = 1;
                    }
                }
            }
        }
    }
    pub fn overlaps(&self, center: Vec3, normal: Vec3, outer: bool) -> bool {
        let direction = normal * if outer { 0.4 } else { -0.4 };
        (0..=6).any(|i| {
            let point = center + direction * (i as f32);
            Self::index(Self::grid(point).round().as_ivec3())
                .is_some_and(|index| self.0[index] != 0)
        })
    }
}

#[derive(Default)]
pub(crate) struct PoreBarriers {
    mask: Option<Rc<Exclusion>>,
    frames: Vec<(Vec3, Mat3)>,
    network: Vec<(Vec3, Rc<RefCell<PoreMotion>>)>,
    active: Vec<Rc<RefCell<PoreMotion>>>,
}

impl PoreBarriers {
    pub fn attach(&mut self, scaffold: &NuclearPore) {
        self.mask = Some(scaffold.exclusion.clone());
        self.network = scaffold.network.clone();
    }

    pub fn localize(&mut self, pores: &[Vec3]) {
        self.frames.clear();
        self.active.clear();
        if self.mask.is_some() {
            self.frames.extend(pores.iter().copied().map(|pore| {
                let state = self.network.iter().find(|(id, _)| *id == pore).unwrap();
                self.active.push(state.1.clone());
                let (origin, basis) = frame(pore);
                (origin, basis.transpose())
            }));
        }
    }

    pub fn active(&self) -> bool {
        !self.frames.is_empty()
    }

    pub fn exchange(&self, rest: Vec3, point: Vec3, normal: Vec3) -> Vec3 {
        let mut reaction = Vec3::ZERO;
        for ((origin, inverse), motion) in self.frames.iter().zip(&self.active) {
            let local = *inverse * (rest - *origin);
            // The attachment belt follows the quarter-circle of the pore neck.
            let radius = local.truncate().length_squared();
            if radius < 63. * 63. && radius > 43. * 43. {
                reaction += motion.borrow_mut().exchange(local, normal, point - rest);
            }
        }
        reaction
    }

    pub fn blocked(&self, center: Vec3, normal: Vec3, outer: bool) -> bool {
        self.mask.as_ref().is_some_and(|mask| {
            self.frames.iter().any(|(origin, inverse)| {
                let relative = center - *origin;
                relative.length_squared() < 87. * 87.
                    && mask.overlaps(*inverse * relative, *inverse * normal, outer)
            })
        })
    }

    // Clip only the excursion into occupied volume. The rest site was
    // validated against the same mask during patch construction.
    pub fn displacement(&self, rest: Vec3) -> Vec3 {
        let mut displacement = Vec3::ZERO;
        for ((origin, inverse), motion) in self.frames.iter().zip(&self.active) {
            let local = *inverse * (rest - *origin);
            if local.length_squared() < 84. * 84. {
                displacement = motion.borrow().displacement(local);
                break;
            }
        }
        displacement
    }
    pub fn constrain(
        &self,
        rest: Vec3,
        center: &mut Vec3,
        normal: Vec3,
        outer: bool,
        displacement: Vec3,
    ) {
        if !self.blocked(*center - displacement, normal, outer) {
            return;
        }
        let (mut safe, mut blocked) = (rest, *center - displacement);
        for _ in 0..5 {
            let point = (safe + blocked) * 0.5;
            if self.blocked(point, normal, outer) {
                blocked = point;
            } else {
                safe = point;
            }
        }
        *center = safe + displacement;
    }
}

struct Site {
    position: Vec3,
    angle: f32,
    serial: u32,
    identity: u32,
    element: Element,
    entity: u8,
}

struct Block {
    center: Vec3,
    sites: Vec<Site>,
}

fn read_dictionary(input: &mut &[u8]) -> Vec<String> {
    let count = input[0];
    *input = &input[1..];
    (0..count)
        .map(|_| {
            let n = input[0] as usize;
            let text = std::str::from_utf8(&input[1..=n]).unwrap().to_owned();
            *input = &input[1 + n..];
            text
        })
        .collect()
}

#[wasm_bindgen]
pub struct NuclearPore {
    blocks: Vec<Block>,
    chains: Vec<String>,
    names: Vec<String>,
    residues: Vec<String>,
    network: Vec<(Vec3, Rc<RefCell<PoreMotion>>)>,
    layer: NuclearLayer,
    exclusion: Rc<Exclusion>,
}

#[wasm_bindgen]
impl NuclearPore {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u32, bytes: &[u8]) -> Self {
        assert!(bytes.starts_with(b"7R5J"));
        let mut input = &bytes[4..];
        let chains = read_dictionary(&mut input);
        let names = read_dictionary(&mut input);
        let residues = read_dictionary(&mut input);
        assert_eq!(input.len(), 16 * SECTOR_ATOMS);
        let entities: Vec<u8> = chains
            .iter()
            .map(|chain| chain.split_whitespace().last().unwrap().parse().unwrap())
            .collect();
        let mut groups = HashMap::<IVec3, Vec<Site>>::new();
        let mut exclusion = Exclusion(vec![0; GRID * GRID * DEPTH]);
        let rotations: [Mat3; 8] =
            std::array::from_fn(|i| Mat3::from_rotation_z(i as f32 * FRAC_PI_4));
        for (index, row) in input.chunks_exact(16).enumerate() {
            let value = |i: usize| f32::from_le_bytes(row[i..i + 4].try_into().unwrap());
            let position = Vec3::new(value(0), value(4), value(8));
            let identity = u32::from_le_bytes(row[12..].try_into().unwrap());
            let element = match names[((identity >> 19) & 255) as usize].as_bytes()[0] {
                b'C' => Element::Carbon,
                b'O' => Element::Oxygen,
                b'N' => Element::Nitrogen,
                b'S' => Element::Sulfur,
                _ => unreachable!(),
            };
            if position.z.abs() < 26. && position.truncate().length_squared() > 40. * 40. {
                for rotation in &rotations {
                    exclusion.record(*rotation * position);
                }
            }
            let key = (position / BLOCK).floor().as_ivec3();
            groups.entry(key).or_default().push(Site {
                position,
                angle: coordinates(position).0,
                serial: index as u32 + 1,
                identity,
                element,
                entity: entities[(identity & 127) as usize],
            });
        }
        let mut blocks: Vec<_> = groups
            .into_iter()
            .map(|(key, sites)| Block {
                center: (key.as_vec3() + 0.5) * BLOCK,
                sites,
            })
            .collect();
        blocks.sort_by_key(|block| block.sites[0].serial);
        let layer = NuclearLayer::new(seed, false);
        let network = layer
            .nearby(Vec3::ZERO, f32::INFINITY)
            .into_iter()
            .map(|p| (p, Rc::default()))
            .collect();
        Self {
            network,
            blocks,
            chains,
            names,
            residues,
            layer,
            exclusion: Rc::new(exclusion),
        }
    }

    // Lookup is independent of rendering order and the current camera.
    pub fn site_identity(&self, serial: u32) -> Option<String> {
        let site = self
            .blocks
            .iter()
            .flat_map(|block| &block.sites)
            .find(|s| s.serial == serial)?;
        let id = site.identity;
        Some(format!(
            "7R5J {} {} {} {} {}",
            serial,
            self.chains[(id & 127) as usize],
            self.residues[(id >> 27) as usize],
            (id >> 7) & 4095,
            self.names[((id >> 19) & 255) as usize]
        ))
    }

    /// Four protein populations per voxel, in the assembly rest frame.
    /// The occupancy grid is shared by every visible pore.
    pub fn optical_volume(&self) -> Vec<u8> {
        let mut volume = vec![0u8; VOLUME_WIDTH * VOLUME_WIDTH * VOLUME_DEPTH * 4];
        let origin = Vec3::new(
            VOLUME_WIDTH as f32,
            VOLUME_WIDTH as f32,
            VOLUME_DEPTH as f32,
        ) * 0.5;
        for sector in 0..8 {
            let rotation = Mat3::from_rotation_z(sector as f32 * FRAC_PI_4);
            for block in &self.blocks {
                for atom in &block.sites {
                    let p = rotation * atom.position / VOXEL_NM + origin;
                    let [x, y, z] = p.as_uvec3().to_array().map(|v| v as usize);
                    let group = match atom.entity {
                        1 | 2 | 8 | 22..=25 => 1,
                        10..=12 => 2,
                        13..=21 => 3,
                        _ => 0,
                    };
                    let index = 4 * (x + VOLUME_WIDTH * (y + VOLUME_WIDTH * z)) + group;
                    volume[index] =
                        volume[index].saturating_add((5. / VOXEL_NM.powi(3)).round() as u8);
                }
            }
        }
        volume
    }

    pub fn optical_width(&self) -> usize {
        VOLUME_WIDTH
    }

    pub fn voxel_size_nm(&self) -> f32 {
        VOXEL_NM
    }

    pub fn sight_range(&self) -> f32 {
        SIGHT
    }

    /// Instances in back-to-front order for premultiplied optical compositing.
    pub fn optical_frames(&self, world: &Explorer, aspect: f32, focal: f32) -> Vec<f32> {
        let eye = world.camera.position;
        let view = world.camera.view();
        let slope = glam::vec2(aspect, 1.) / focal;
        let margin = glam::vec2(slope.x.hypot(1.), slope.y.hypot(1.)) * VOLUME_RADIUS;
        let mut frames = Vec::new();
        let mut nearby = self.layer.nearby(eye, SIGHT + 12.);
        nearby.sort_by(|a, b| b.distance_squared(eye).total_cmp(&a.distance_squared(eye)));
        for pore in nearby {
            let (origin, basis) = frame(pore);
            let relative = origin - eye;
            let local = view.transform_vector3(relative);
            if relative.length_squared() > (SIGHT + VOLUME_RADIUS).powi(2)
                || local.z > VOLUME_RADIUS
                || (local.truncate().abs() + slope * local.z)
                    .cmpgt(margin)
                    .any()
            {
                continue;
            }
            frames.extend((basis.transpose() * -relative).to_array());
            frames.extend(basis.transpose().to_cols_array());
        }
        frames
    }

    pub fn atom_horizon(&self) -> f32 {
        DETAIL
    }
    pub fn advance(&self, world: &Explorer, time: f32) -> Vec<f32> {
        let mut offsets = Vec::new();
        for pore in self.layer.nearby(world.camera.position, MOTION_MARGIN) {
            let (origin, basis) = frame(pore);
            let mut motion = self
                .network
                .iter()
                .find(|(id, _)| *id == pore)
                .unwrap()
                .1
                .borrow_mut();
            motion.advance(time, origin, basis);
            for offset in motion.offsets {
                offsets.extend(offset.to_array());
            }
        }
        offsets
    }

    pub fn particles(&mut self, world: &Explorer, aspect: f32, focal: f32) -> Vec<f32> {
        let eye = world.camera.position;
        let view = world.camera.view();
        let mut rows = Vec::new();
        let slope = glam::vec2(aspect, 1.) / focal;
        let margin = glam::vec2(slope.x.hypot(1.), slope.y.hypot(1.));
        let visible = |point: Vec3, radius: f32| {
            let local = view.transform_vector3(point - eye);
            local.z < radius
                && (local.truncate().abs() + slope * local.z)
                    .cmple(margin * radius)
                    .all()
        };
        for (instance, pore) in self
            .layer
            .nearby(eye, MOTION_MARGIN)
            .into_iter()
            .enumerate()
        {
            let (origin, basis) = frame(pore);
            for sector in 0..8 {
                let rotation = basis * Mat3::from_rotation_z(sector as f32 * FRAC_PI_4);
                let camera = rotation.transpose() * (eye - origin);
                for block in &self.blocks {
                    let squared = camera.distance_squared(block.center);
                    if squared > (DETAIL + 2.4).powi(2) {
                        continue;
                    }
                    let center = origin + rotation * block.center;
                    if !visible(center, 2.4) {
                        continue;
                    }
                    for site in &block.sites {
                        if camera.distance_squared(site.position) > (DETAIL + 0.5).powi(2) {
                            continue;
                        }
                        let point = origin + rotation * site.position;
                        let radius = site.element.radius_nm();
                        if !visible(point, radius + 0.28) {
                            continue;
                        }
                        let angle = site.angle;
                        let height = (site.position.z / (SEPARATION * 0.5)).clamp(-1., 1.);
                        rows.extend(point.to_array());
                        rows.extend([
                            radius,
                            site.element.atomic_number() as f32,
                            site.entity as f32 + 0.5 + height * 0.25,
                            instance as f32 * 8.
                                + (angle + sector as f32).rem_euclid(8.).min(7.9999),
                        ]);
                    }
                }
            }
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plasma_membrane::PlasmaMembrane;
    #[test]
    fn assembly_preserves_source_identity_and_streams_at_both_faces() {
        let bytes = std::fs::read("web/structures/7R5J.bin").unwrap();
        let mut scaffold = NuclearPore::new(17, &bytes);
        assert_eq!(scaffold.site_identity(1).unwrap(), "7R5J 1 A 00 1 SER 4 N");
        assert_eq!(
            scaffold.site_identity(617133).unwrap(),
            "7R5J 617133 WC W0 25 PHE 741 OXT"
        );
        let count: usize = scaffold.blocks.iter().map(|block| block.sites.len()).sum();
        assert_eq!(count * 8, 4_937_064);
        let first = &scaffold.blocks[0].sites[0];
        assert!(
            first
                .position
                .distance(Vec3::new(-50.8402, -0.2959, 25.7444))
                < 0.0001
        );
        let mut camera = Explorer::new();
        let volume = scaffold.optical_volume();
        assert_eq!(volume.len(), VOLUME_WIDTH * VOLUME_WIDTH * VOLUME_DEPTH * 4);
        assert!(volume.chunks_exact(4).any(|site| site[2] > 0));
        for layer in volume.chunks_exact(VOLUME_WIDTH * VOLUME_WIDTH * 4) {
            let axis = 4 * (VOLUME_WIDTH + 1) * (VOLUME_WIDTH / 2);
            assert_eq!(&layer[axis..axis + 4], &[0; 4]);
        }
        camera.visit_envelope(17, "overview");
        assert!(!scaffold.optical_frames(&camera, 1.6, 2.1).is_empty());
        assert!(scaffold.particles(&camera, 1.6, 2.1).is_empty());
        camera.destination("cell");
        assert!(scaffold.optical_frames(&camera, 1.6, 2.1).is_empty());
        assert!(scaffold.particles(&camera, 1.6, 2.1).is_empty());
        for view in ["channel", "cytoplasmic", "nucleoplasmic", "pore"] {
            camera.visit_envelope(17, view);
            let sites = scaffold.particles(&camera, 1.6, 2.1);
            assert!(!sites.is_empty() && sites.len() / 7 < count, "{view}");
            let nearest = sites
                .chunks_exact(7)
                .map(|site| camera.camera.position.distance(Vec3::from_slice(site)))
                .fold(f32::INFINITY, f32::min);
            assert!(nearest > 1., "{view} clearance {nearest}");
            assert!(!scaffold.optical_frames(&camera, 1.6, 2.1).is_empty());
        }
        let pore = scaffold.layer.nearby(camera.camera.position, 0.)[0];
        let (origin, basis) = frame(pore);
        let mut barriers = PoreBarriers::default();
        barriers.attach(&scaffold);
        barriers.localize(&[pore]);
        let atom = origin + basis * scaffold.blocks[0].sites[0].position;
        let normal = basis.z_axis;
        let rest = origin + normal * 40.;
        assert!(barriers.blocked(atom, normal, false));
        let mut moved = atom;
        barriers.constrain(rest, &mut moved, normal, false, Vec3::ZERO);
        assert!(!barriers.blocked(moved, normal, false));
        assert!(moved.distance(atom) < rest.distance(atom));
        for inner in [true, false] {
            let mut layer = PlasmaMembrane::nuclear_layer(17, inner);
            layer.attach_scaffold(&scaffold);
            assert!(!layer.particles(&camera, 1., 1.6, 2.1).is_empty());
        }
    }
}

//! Local, deterministic mixed bilayer. Lengths are in nm.
use crate::nuclear_envelope::{NuclearLayer, RIM_MARGIN, SEPARATION};
use crate::vesicle_surface::{MAX_OFFSET, VesicleSurface};
mod bilayer_density;
mod bond_surfaces;
mod connectivity;
use bond_surfaces::{BondSurfaces, Template};
mod leaflet_motion;
mod lipid_instances;
mod lipid_mechanics;
mod measured_patch;
mod mitochondrial_patch;
mod nuclear_patch;
mod tail_contacts;
use measured_patch::MeasuredPatch;
mod protein_field;
mod templates;
use crate::thermal_modes::{CollectiveMotion, RANGE, thermal_wave};
use crate::{
    Explorer,
    chemistry::Element,
    morphology::{Boundary, Variation},
};
use glam::Vec3;
use leaflet_motion::LeafletMotion;
pub(crate) use leaflet_motion::leaflet_flow;
use protein_field::ProteinField;
use std::f32::consts::{PI, TAU};
use wasm_bindgen::prelude::*;

const TAIL_ROOT_OFFSET: f32 = 0.18;
const ROW_SPACING: f32 = 0.75;
const COLUMN_SPACING: f32 = 0.86;
const SHADOW_HORIZON: f32 = 32.;
const LIPID_BOUND: f32 = 3.;
const REBUILD_DISTANCE: f32 = 6.;
const SOLVER_MARGIN: f32 = 6.;
// The optical pass can use the packing margin without growing the solver.
const CORE_HORIZON: f32 = SHADOW_HORIZON + SOLVER_MARGIN;
const PATCH_RADIUS: f32 = SHADOW_HORIZON + LIPID_BOUND + REBUILD_DISTANCE + SOLVER_MARGIN;
const ATOM_HORIZON: f32 = 26.;
const DRAW_RADIUS: f32 = ATOM_HORIZON + LIPID_BOUND;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
struct LipidId {
    row: i32,
    column: i32,
    outer: bool,
}

#[derive(Clone, Copy)]
struct Lipid {
    cholesterol: bool,
    protein: Option<usize>,
    id: LipidId,
    center: Vec3,
    normal: Vec3,
    tangent: Vec3,
    phase: f32,
    lateral_limit: f32,
    clearance: f32,
    bend: [[f32; 5]; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Segment {
    Head,
    Glycerol,
    Tail(u8),
}

impl LipidId {
    fn variation(self, seed: u32) -> Variation {
        Variation(
            seed ^ (self.row as u32).wrapping_mul(0x9e3779b9)
                ^ (self.column as u32).wrapping_mul(0x85ebca6b)
                ^ if self.outer { 0x51ed270b } else { 0 },
        )
    }
}
impl Lipid {
    fn at_site(id: LipidId, center: Vec3, normal: Vec3, random: &mut Variation) -> Self {
        let (x, y) = normal.any_orthonormal_pair();
        let (sin, cos) = random.between(0., TAU).sin_cos();
        Self {
            protein: None,
            lateral_limit: f32::INFINITY,
            clearance: 0.4,
            bend: Default::default(),
            id,
            center,
            normal,
            tangent: x * cos + y * sin,
            phase: random.between(0., TAU),
            cholesterol: random.between(0., 1.) < 0.20,
        }
    }
    fn frame(&self, time: f32) -> (Vec3, Vec3) {
        let up = if self.id.outer {
            self.normal
        } else {
            -self.normal
        };
        let center = self.center + up * (0.018 * (self.phase + time * 3.).sin());
        (center, up)
    }

    // Use the phosphate and the two carbonyl anchors of the atomic template.
    fn density_sites(&self, time: f32) -> [(Vec3, f32); 3] {
        let (center, up) = self.frame(time);
        let tails = center + up * 1.49;
        [
            (center + up * 2.07, 0.42),
            (tails - self.tangent * TAIL_ROOT_OFFSET, -0.29),
            (tails + self.tangent * TAIL_ROOT_OFFSET, -0.29),
        ]
    }
    // The lipid ID, segment and site number identify an atom across patch rebuilds.
    fn atoms(&self, time: f32, mut emit: impl FnMut(Segment, u8, Element, Vec3)) {
        use Element::{Carbon, Nitrogen, Oxygen, Phosphorus};
        use Segment::{Glycerol, Head, Tail};
        let (center, up) = self.frame(time);
        let right = self.tangent;
        let forward = up.cross(right);
        let point = |x: f32, y: f32, z: f32| center + right * x + forward * y + up * z;
        // Synthetic phosphocholine and glycerol coordinates, without hydrogens.
        for (index, (element, x, y, z)) in [
            (Phosphorus, 0., 0., 2.07),
            (Oxygen, -0.12, 0.06, 2.12),
            (Oxygen, 0.12, 0.07, 2.13),
            (Oxygen, 0., 0.01, 1.92),
            (Oxygen, 0., -0.13, 2.14),
            (Carbon, 0., -0.16, 2.28),
            (Carbon, 0.1, -0.07, 2.35),
            (Nitrogen, 0.03, 0.04, 2.42),
            (Carbon, -0.11, 0.02, 2.44),
            (Carbon, 0.10, 0.05, 2.55),
            (Carbon, 0.07, 0.17, 2.36),
        ]
        .into_iter()
        .enumerate()
        {
            emit(Head, index as u8, element, point(x, y, z));
        }
        for (index, x) in [-0.13, 0., 0.13].into_iter().enumerate() {
            emit(
                Glycerol,
                index as u8,
                Carbon,
                point(x, 0., if index == 1 { 1.81 } else { 1.74 }),
            );
        }
        for chain in 0..2 {
            let side = if chain == 0 { -1. } else { 1. };
            let segment = Tail(chain);
            let carbon = point(side * TAIL_ROOT_OFFSET, 0., 1.49);
            emit(
                segment,
                0,
                Oxygen,
                point(side * TAIL_ROOT_OFFSET, 0.03, 1.62),
            );
            emit(segment, 1, Oxygen, carbon + forward * 0.123);
            emit(segment, 2, Carbon, carbon);
            for (index, local) in self.tail_carbons(chain as usize).enumerate() {
                emit(
                    segment,
                    index as u8 + 3,
                    Carbon,
                    point(local.x, local.y, local.z),
                );
            }
        }
    }

    // Contact sampling and rendering share the same constrained bond geometry.
    fn tail_carbons(&self, chain: usize) -> impl Iterator<Item = Vec3> + '_ {
        let side = if chain == 0 { -1. } else { 1. };
        // Each tail stays on its own side. Reserve a carbon radius at the
        // boundary with the nearest neighbor and bend into the free space.
        let reach = (self.clearance - 0.176).clamp(0.184, 0.32);
        let half_width = 0.172;
        let free = (reach * reach - half_width * half_width).sqrt();
        let swing = (free - 0.0653).max(0.);
        let mut height = 1.49;
        let mut previous = glam::vec2(side * TAIL_ROOT_OFFSET, 0.);
        let mut bend = 0.;
        (1..16).map(move |index| {
            // Interpolate one elastic span per three bonds within the steric envelope.
            let span = (index - 1) / 3;
            let target_bend = self.bend[chain][span].clamp(-swing, swing);
            let remaining = 3 - (index - 1) % 3;
            bend += ((target_bend - bend) / remaining as f32).clamp(-0.014, 0.014);
            let zigzag = if index % 2 == 0 { 0.0653 } else { -0.0653 };
            let target = glam::vec2(side * half_width, bend + zigzag);
            let step = (target - previous).clamp_length_max(0.146);
            height -= (0.153_f32.powi(2) - step.length_squared()).sqrt();
            previous += step;
            Vec3::new(previous.x, previous.y, height)
        })
    }
}

#[wasm_bindgen]
pub struct PlasmaMembrane {
    bonds: BondSurfaces,
    instances: lipid_instances::LipidInstances,
    measured: Option<MeasuredPatch>,
    pub(crate) mitochondrion: Option<crate::mitochondria::Mitochondrion>,
    pub(crate) motors: Vec<crate::mitochondria::MotorSite>,
    motor_contacts: Vec<crate::complex_i::MembraneContact>,
    respiratory_contact: Option<crate::complex_i::MembraneContact>,
    vesicle: bool,
    nuclear: Option<NuclearLayer>,
    cache: nuclear_patch::NuclearPatch,
    distant: Vec<Lipid>,
    transition: Vec<(usize, Lipid, f32)>,
    barriers: crate::nuclear_pore::PoreBarriers,
    proteins: ProteinField,
    sterol: Vec<templates::Site>,
    motion: LeafletMotion,
    density: Vec<f32>,
    boundary: Boundary,
    seed: u32,
    anchor: Option<Vec3>,
    lipids: Vec<Lipid>,
}

#[wasm_bindgen]
impl PlasmaMembrane {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u32) -> Self {
        let protein = templates::glycophorin();
        let sterol = templates::cholesterol();
        Self {
            instances: Default::default(),
            bonds: BondSurfaces::new(&protein, &sterol),
            motion: LeafletMotion::default(),
            measured: None,
            mitochondrion: None,
            motors: Vec::new(),
            motor_contacts: Vec::new(),
            respiratory_contact: None,
            vesicle: false,
            nuclear: None,
            cache: Default::default(),
            distant: Vec::new(),
            transition: Vec::new(),
            barriers: Default::default(),
            proteins: ProteinField::new(protein),
            sterol,
            density: Vec::new(),
            boundary: Boundary::new(seed, false),
            seed,
            anchor: None,
            lipids: Vec::new(),
        }
    }
    pub fn attach_synthase(&mut self, protein: &crate::atp_synthase::AtpSynthase) {
        self.motor_contacts = self
            .motors
            .iter()
            .map(|site| crate::complex_i::MembraneContact::motor(site.frame, protein.shape.clone()))
            .collect();
        self.anchor = None;
    }
    pub fn motor_count(&self) -> usize {
        self.motors.len()
    }
    pub fn synthase_distance(&self, world: &Explorer) -> f32 {
        self.motors
            .iter()
            .map(|m| Vec3::from(m.frame.translation).distance_squared(world.camera.position))
            .fold(f32::INFINITY, f32::min)
            .sqrt()
    }
    pub fn complex_distance(&self, world: &Explorer) -> f32 {
        self.mitochondrion.map_or(f32::INFINITY, |body| {
            body.respiratory_frame()
                .transform_point3(Vec3::ZERO)
                .distance(world.camera.position)
        })
    }
    pub fn attach_complex_i(&mut self, protein: &crate::complex_i::ComplexI) {
        if let Some(body) = self.mitochondrion {
            self.respiratory_contact = Some(crate::complex_i::MembraneContact::new(body, protein));
            self.anchor = None;
        }
    }
    pub fn mitochondrial_region(&self, world: &Explorer) -> Option<String> {
        self.mitochondrion?
            .region(world.camera.position)
            .map(str::to_owned)
    }
    pub fn mitochondrial_layer(scenery: &crate::cell_world::WorldScenery, index: usize) -> Self {
        let body = scenery.mitochondria[index];
        let mut layer = Self::new(body.seed);
        layer.mitochondrion = Some(body);
        layer.motors = body.motor_sites();
        layer.boundary = Boundary::sphere(body.center, body.radius);
        layer
    }
    pub fn nuclear_layer(seed: u32, inner: bool) -> Self {
        let mut patch = Self::new(seed ^ if inner { 0x9e3779b9 } else { 0x51ed270b });
        patch.boundary = Boundary::new(seed, true)
            .inset(if inner { SEPARATION } else { 0. })
            .with_material_frames();
        patch.nuclear = Some(NuclearLayer::new(seed, inner));
        patch
    }

    pub fn attach_scaffold(&mut self, scaffold: &crate::nuclear_pore::NuclearPore) {
        self.barriers.attach(scaffold);
        self.cache = Default::default();
        self.anchor = None;
    }

    pub fn near_pore_volume(&self, world: &Explorer) -> bool {
        self.nuclear.as_ref().is_some_and(|layer| {
            self.boundary.in_range(world.camera.position, 450.)
                && !layer.nearby(world.camera.position, 350.).is_empty()
        })
    }

    pub fn nearby_pore(&self, world: &Explorer) -> Vec<f32> {
        let eye = world.camera.position;
        let Some(layer) = &self.nuclear else {
            return Vec::new();
        };
        if !self.boundary.in_range(eye, 200.) {
            return Vec::new();
        }
        layer
            .nearby(eye, 150.)
            .into_iter()
            .min_by(|a, b| a.distance_squared(eye).total_cmp(&b.distance_squared(eye)))
            .map(|center| center.to_array().to_vec())
            .unwrap_or_default()
    }

    pub fn layer_mesh(&self) -> Vec<f32> {
        self.boundary.mesh()
    }

    pub fn nuclear_region(&self, world: &Explorer) -> Option<String> {
        let layer = self.nuclear.as_ref()?;
        let eye = world.camera.position;
        if !self.boundary.in_range(eye, 80.) {
            return None;
        }
        let axis = eye.normalize_or_zero();
        let outer = self
            .boundary
            .mesh_point(axis.y.acos(), axis.z.atan2(axis.x));
        let depth = outer.length() - eye.length();
        if !(-10. ..=SEPARATION + 10.).contains(&depth) {
            return None;
        }
        if layer
            .nearby(eye, 0.)
            .iter()
            .any(|p| outer.distance(*p) < 48.)
        {
            return Some("pore".into());
        }
        if depth.abs() < 2.6 {
            Some("outer".into())
        } else if (depth - SEPARATION).abs() < 2.6 {
            Some("inner".into())
        } else if (0. ..SEPARATION).contains(&depth) {
            Some("gap".into())
        } else {
            None
        }
    }

    pub fn load_hela_patch(&mut self) -> Vec<f32> {
        let origin = self.boundary.origin + Vec3::Z * self.boundary.extent(Vec3::Z);
        self.anchor = None;
        self.motion = LeafletMotion::default();
        self.measured
            .get_or_insert_with(|| MeasuredPatch::new(origin))
            .mesh()
    }

    pub fn patch_elevation(&self, world: &Explorer) -> Option<f32> {
        self.measured.as_ref()?.elevation(world.camera.position)
    }

    pub fn density_horizon(&self) -> f32 {
        CORE_HORIZON
    }
    pub fn atom_horizon(&self) -> f32 {
        ATOM_HORIZON
    }
    pub fn density_samples(&self) -> Vec<f32> {
        self.density.clone()
    }
    pub fn set_continuous_surface(&mut self, enabled: bool) {
        self.bonds.enabled = enabled;
    }
    pub fn set_gpu_motion(&mut self, enabled: bool) {
        self.bonds.gpu_motion = enabled;
    }
    pub fn thermal_modes(&self) -> Vec<f32> {
        self.bonds.thermal_modes()
    }
    pub fn bond_instances(&self) -> Vec<f32> {
        self.bonds.instances.clone()
    }
    pub fn particles(&mut self, world: &Explorer, time: f32, aspect: f32, focal: f32) -> Vec<f32> {
        let eye = world.camera.position;
        self.update_patch(eye);
        let collective = CollectiveMotion::new(time);
        let surface = self.vesicle.then(|| {
            VesicleSurface::new(
                self.boundary.origin,
                self.boundary.radius(),
                self.seed,
                time,
            )
        });
        if let Some(shape) = surface {
            self.proteins.follow_surface(shape);
        }
        let view = world.camera.view();
        let slope = glam::vec2(aspect, 1.) / focal;
        let plane_scale = glam::vec2(slope.x.hypot(1.), slope.y.hypot(1.));
        let visible = |position: Vec3, radius: f32| {
            let local = view.transform_vector3(position - eye);
            local.z <= radius
                && (local.truncate().abs() + slope * local.z)
                    .cmple(plane_scale * radius)
                    .all()
        };
        let mut rows = Vec::new();
        self.bonds.instances.clear();
        self.instances.clear();
        self.density.clear();
        self.motion.prepare(time);
        self.distant.clear();
        self.transition.clear();
        if self.lipids.is_empty() {
            return rows;
        }
        let anchor = self.anchor.unwrap();
        let axes = self
            .mitochondrion
            .map_or_else(
                || (anchor - self.boundary.origin).normalize_or(Vec3::Z),
                |body| body.rotation * Vec3::new(0.42, 0.52, 0.74).normalize(),
            )
            .any_orthonormal_pair();
        for site in &self.lipids {
            let mut lipid = *site;
            if let Some(shape) = surface {
                // Cached material sites move radially by at most the sum of the wave amplitudes.
                let margin = LIPID_BOUND + SOLVER_MARGIN + shape.wave_bound();
                if site.center.distance_squared(eye) > (SHADOW_HORIZON + margin).powi(2)
                    || !visible(site.center, margin)
                {
                    continue;
                }
                let (center, normal) = shape.frame(site.normal);
                lipid.center = center;
                lipid.tangent = site.tangent.reject_from_normalized(normal).normalize();
                lipid.normal = normal;
            }
            if lipid.center.distance_squared(eye)
                < (SHADOW_HORIZON + LIPID_BOUND + SOLVER_MARGIN).powi(2)
                && visible(lipid.center, LIPID_BOUND + SOLVER_MARGIN)
            {
                let distance = lipid.center.distance_squared(eye);
                let mitochondrial = self.mitochondrion.is_some();
                if (self.nuclear.is_some() && distance > 24_f32.powi(2))
                    || (mitochondrial && distance > 17_f32.powi(2))
                {
                    if visible(lipid.center, LIPID_BOUND) {
                        self.distant.push(lipid);
                    }
                } else {
                    if mitochondrial {
                        if !visible(lipid.center, LIPID_BOUND + 1.5) {
                            continue;
                        }
                        if distance > 13_f32.powi(2) || lipid.lateral_limit.is_finite() {
                            let t = ((distance.sqrt() - 13.) / 4.).max(0.);
                            self.transition.push((
                                self.motion.lipids.len(),
                                lipid,
                                t * t * (3. - 2. * t),
                            ));
                        }
                    }
                    self.motion.push(&lipid, time, anchor, axes);
                }
            }
        }
        self.motion
            .separate(&self.proteins, anchor, axes, surface, &self.barriers);
        self.motion.advance_chains(time, &self.barriers);
        // Blend the mechanical displacement, keeping the molecular template intact.
        for &(index, rest, weight) in &self.transition {
            let moving = &mut self.motion.lipids[index];
            moving.center = moving.center.lerp(rest.center, weight);
            if rest.lateral_limit.is_finite() {
                moving.center = rest.center
                    + (moving.center - rest.center).clamp_length_max(rest.lateral_limit);
            }
            moving.tangent = moving.tangent.lerp(rest.tangent, weight).normalize();
            moving.clearance += (rest.clearance - moving.clearance) * weight;
            for chain in &mut moving.bend {
                for angle in chain {
                    *angle *= 1. - weight;
                }
            }
            if let Some(contact) = self.motion.mechanics.contacts.get_mut(index) {
                *contact = tail_contacts::TailContacts::sample(moving, time);
            }
        }
        let gpu = self.bonds.gpu_motion;
        let mut submit = |position: Vec3,
                          element: Element,
                          tail: bool,
                          species: f32,
                          mode: f32,
                          phase: f32,
                          weight: f32| {
            let radius = element.radius_nm();
            if position.distance_squared(eye) < (ATOM_HORIZON + radius).powi(2)
                && visible(position, radius)
            {
                rows.extend(position.to_array());
                let number = element.atomic_number() as f32;
                if gpu {
                    // Exact integer packing keeps the seven-float sphere layout.
                    rows.extend([
                        radius,
                        number + 32. * f32::from(tail) + 64. * species + 256. * mode,
                        phase,
                        weight,
                    ]);
                } else {
                    rows.extend([radius, number, f32::from(tail), species]);
                }
            }
        };
        for protein in &self.proteins.copies {
            if self
                .measured
                .as_ref()
                .is_some_and(|patch| !patch.contains(protein.center))
                || !visible(protein.center, 4.)
                || protein.center.distance_squared(eye) > (SHADOW_HORIZON + 4.).powi(2)
            {
                continue;
            }
            let blend = self.bonds.enabled && protein.center.distance_squared(eye) < 19. * 19.;
            self.bonds.phase = protein.phase;
            let wave = (!gpu && protein.center.distance_squared(eye) < (RANGE + 4.).powi(2))
                .then(|| thermal_wave(time, protein.phase));
            for (i, site) in self.proteins.sites.iter().enumerate() {
                let position = protein.center + protein.orientation * site.position;
                if site.density_anchor && position.distance_squared(eye) < SHADOW_HORIZON.powi(2) {
                    self.density.extend(position.to_array());
                    self.density.push(0.34);
                }
                let chain = if site.chain == Some('A') { 2. } else { 3. };
                let position = position
                    + wave.map_or(Vec3::ZERO, |wave| {
                        self.bonds
                            .protein
                            .modes
                            .offset(i, position, eye, wave, &collective)
                    });
                submit(
                    position,
                    site.element,
                    false,
                    chain,
                    self.bonds.mode_index(Template::Protein, i),
                    protein.phase,
                    -1.,
                );
                if blend {
                    self.bonds.record(i, position, site.element, false, chain);
                }
            }
            if blend {
                self.bonds.emit(Template::Protein, eye, &visible);
            }
        }
        for (index, lipid) in self.motion.lipids.iter().chain(&self.distant).enumerate() {
            if self
                .measured
                .as_ref()
                .is_some_and(|patch| !patch.contains(lipid.center))
            {
                continue;
            }
            let distance_squared = lipid.center.distance_squared(eye);
            // One diffuse chain bundle per leaflet. The signed radius identifies
            // the hydrocarbon core separately from the carbonyl anchors.
            if distance_squared < (CORE_HORIZON + 1.).powi(2) {
                let (center, up) = lipid.frame(time);
                let core = center + up * 0.69;
                if core.distance_squared(eye) < CORE_HORIZON.powi(2) && visible(core, 1.8) {
                    self.density.extend(core.to_array());
                    self.density.push(-0.78);
                }
            }
            if distance_squared > (SHADOW_HORIZON + LIPID_BOUND).powi(2)
                || !visible(lipid.center, LIPID_BOUND)
            {
                continue;
            }
            // Sample the slow field once per lipid to avoid shearing its tails.
            let drift = if distance_squared < RANGE * RANGE {
                collective.sample(lipid.center, distance_squared.sqrt())
            } else {
                Vec3::ZERO
            };
            self.bonds.phase = lipid.phase;
            let wave = (!gpu
                && distance_squared < (crate::thermal_modes::ATOMIC_RANGE + LIPID_BOUND).powi(2))
            .then(|| thermal_wave(time, lipid.phase));
            let blend = self.bonds.enabled && distance_squared < 17. * 17.;
            if lipid.cholesterol {
                let (center, orientation) = lipid.sterol_frame(time);
                for (i, site) in self.sterol.iter().enumerate() {
                    let position = center + orientation * site.position;
                    if site.density_anchor
                        && position.distance_squared(eye) < SHADOW_HORIZON.powi(2)
                    {
                        self.density.extend(position.to_array());
                        self.density.push(0.28);
                    }
                    if distance_squared <= DRAW_RADIUS.powi(2) {
                        let weight = crate::thermal_modes::atomic_weight(position.distance(eye));
                        let delta = wave.map_or(Vec3::ZERO, |wave| {
                            self.bonds.cholesterol.modes.sample(i, wave) * weight
                        });
                        let position = position + drift + delta;
                        submit(
                            position,
                            site.element,
                            false,
                            1.,
                            self.bonds.mode_index(Template::Cholesterol, i),
                            lipid.phase,
                            weight,
                        );
                        if blend {
                            self.bonds.record(i, position, site.element, false, 1.);
                        }
                    }
                }
                if blend {
                    self.bonds.emit(Template::Cholesterol, eye, &visible);
                }
                continue;
            }
            for (position, radius) in lipid.density_sites(time) {
                if position.distance_squared(eye) < SHADOW_HORIZON.powi(2) && visible(position, 1.)
                {
                    self.density.extend(position.to_array());
                    self.density.push(radius);
                }
            }
            if distance_squared > DRAW_RADIUS.powi(2) {
                continue;
            }
            if gpu && self.instances.enabled {
                // Bound the entire head and both chains, including thermal travel.
                // Culling only affects the upload, after contact and density sampling.
                let (center, up) = lipid.frame(time);
                let middle = center + up * 1.3 + drift;
                const EXTENT: f32 = 1.65;
                let distance = middle.distance_squared(eye);
                if distance < (ATOM_HORIZON + EXTENT).powi(2) && visible(middle, EXTENT) {
                    let contact = self.motion.mechanics.contacts.get(index);
                    let bonded = blend && distance < (14. + EXTENT).powi(2);
                    self.instances.push(lipid, time, drift, contact, bonded);
                }
                continue;
            }
            let mut glycerol_weights = [0.; 2];
            lipid.atoms(time, |segment, index, element, position| {
                let tail = matches!(segment, Segment::Tail(_));
                let id = connectivity::dppc_site(segment, index);
                // Keep the long synthetic ester connectors at their native length.
                // Glycerol sites 1 and 2 precede their respective tail oxygens.
                let weight = match (segment, index) {
                    (Segment::Tail(chain), 0) => glycerol_weights[chain as usize],
                    _ => crate::thermal_modes::atomic_weight(position.distance(eye)),
                };
                if segment == Segment::Glycerol && index > 0 {
                    glycerol_weights[(index - 1) as usize] = weight;
                }
                let mode = self.bonds.mode_index(Template::Phospholipid, id);
                let delta = wave.map_or(Vec3::ZERO, |wave| {
                    self.bonds.phospholipid.modes.sample(mode as usize, wave) * weight
                });
                let position = position + drift + delta;
                submit(position, element, tail, 0., mode, lipid.phase, weight);
                if blend {
                    self.bonds.record(id, position, element, tail, 0.);
                }
            });
            if blend {
                self.bonds.emit(Template::Phospholipid, eye, &visible);
            }
        }
        rows
    }
}
impl PlasmaMembrane {
    pub(crate) fn set_vesicle(&mut self, center: Vec3, radius: f32, seed: u32) {
        self.vesicle = true;
        if self.boundary.origin != center || self.seed != seed || self.boundary.radius() != radius {
            self.anchor = None;
            self.motion = LeafletMotion::default();
            self.boundary = Boundary::sphere(center, radius);
            self.seed = seed;
        }
    }
    fn update_patch(&mut self, eye: Vec3) {
        if self
            .anchor
            .is_some_and(|last| last.distance_squared(eye) < REBUILD_DISTANCE.powi(2))
        {
            return;
        }
        self.lipids.clear();
        self.proteins.copies.clear();
        self.anchor = Some(eye);
        if let Some(body) = self.mitochondrion {
            if body.distance(eye) < PATCH_RADIUS {
                mitochondrial_patch::populate(body, eye, &mut self.lipids);
                let nearby =
                    self.motor_contacts
                        .iter()
                        .zip(&self.motors)
                        .filter_map(|(contact, site)| {
                            (Vec3::from(site.frame.translation).distance_squared(eye)
                                < (PATCH_RADIUS + 14.).powi(2))
                            .then_some(contact)
                        });
                for contact in self.respiratory_contact.iter().chain(nearby) {
                    self.lipids.retain_mut(|site| {
                        let up = if site.id.outer {
                            site.normal
                        } else {
                            -site.normal
                        };
                        let clearance = contact.clearance(site.center, up);
                        // Tail sweep, atom radius and a thermal margin in nm.
                        let free = clearance - 0.48;
                        if free < 1. {
                            site.lateral_limit = site.lateral_limit.min(free.max(0.));
                        }
                        free >= 0.
                    });
                }
            }
            return;
        }
        if let Some(patch) = &self.measured {
            patch.populate(self.seed, eye, &mut self.lipids, &mut self.proteins);
            self.proteins.reserve(&mut self.lipids);
            return;
        }
        let pores = self
            .nuclear
            .as_ref()
            .map(|layer| layer.nearby(eye, PATCH_RADIUS + RIM_MARGIN))
            .unwrap_or_default();
        self.barriers.localize(&pores);
        let padding = if self.vesicle {
            MAX_OFFSET
        } else if !pores.is_empty() {
            RIM_MARGIN
        } else {
            0.
        };
        let patch_radius = PATCH_RADIUS + padding;
        if !self.boundary.in_range(eye, 50. + padding) {
            return;
        }
        let local = eye - self.boundary.origin;
        let radius = self.boundary.radius();
        let latitude = local.x.hypot(local.z).atan2(local.y);
        let longitude = local.z.atan2(local.x);
        if self.boundary.mesh_point(latitude, longitude).distance(eye) > 50. + padding {
            return;
        }
        if let Some(layer) = &self.nuclear {
            self.cache.refresh(
                nuclear_patch::MaterialSurface {
                    seed: self.seed,
                    boundary: &self.boundary,
                    layer,
                    barriers: &self.barriers,
                    pores: &pores,
                },
                eye,
                &mut self.lipids,
            );
            return;
        }
        // Query only a small angular cap. Wrap columns at the longitude seam.
        let rows = (PI * radius / ROW_SPACING).round() as i32;
        let rest = self
            .vesicle
            .then(|| VesicleSurface::new(self.boundary.origin, radius, self.seed, 0.));
        let margin = patch_radius * 1.6 / local.length();
        let first = ((latitude - margin) * rows as f32 / PI).floor() as i32;
        let last = ((latitude + margin) * rows as f32 / PI).ceil() as i32;
        for row in first.max(0)..last.min(rows) {
            let angle = PI * (row as f32 + 0.5) / rows as f32;
            let columns = (TAU * radius * angle.sin() / COLUMN_SPACING)
                .round()
                .max(1.) as i32;
            let nearest = (longitude * columns as f32 / TAU).round() as i32;
            let span = if angle.sin() < margin {
                columns
            } else {
                (margin / angle.sin() * columns as f32 / TAU * 1.6).ceil() as i32 + 2
            };
            for offset in 0..columns.min(2 * span + 1) {
                let column = (nearest - span + offset).rem_euclid(columns);
                for outer in [false, true] {
                    let id = LipidId { row, column, outer };
                    let mut random = id.variation(self.seed);
                    let stagger = 0.5 * ((row % 2) as f32) + if outer { 0.23 } else { 0. };
                    let phi = TAU * (column as f32 + stagger + random.between(-0.19, 0.19))
                        / columns as f32;
                    let theta = angle + random.between(-0.16, 0.16) / radius;
                    let (center, normal) = if let Some(shape) = rest {
                        let (sin, cos) = theta.sin_cos();
                        let (s, c) = phi.sin_cos();
                        let n = shape.material_direction(Vec3::new(sin * c, cos, sin * s));
                        (self.boundary.origin + n * radius, n)
                    } else {
                        let center = self.boundary.mesh_point(theta, phi);
                        if center.distance_squared(eye) > patch_radius.powi(2) {
                            continue;
                        }
                        let radial = (center - self.boundary.origin).normalize();
                        let (a, b) = radial.any_orthonormal_pair();
                        let tangent_at = |axis: Vec3| {
                            let sample = |n: Vec3| n * self.boundary.extent(n);
                            sample((radial + axis * 0.001).normalize())
                                - sample((radial - axis * 0.001).normalize())
                        };
                        let normal = tangent_at(a).cross(tangent_at(b)).normalize();
                        (center, normal)
                    };
                    if center.distance_squared(eye) > patch_radius.powi(2) {
                        continue;
                    }
                    let lipid = Lipid::at_site(id, center, normal, &mut random);
                    // Evenly spaced rings with a reproducible site near the surface preset.
                    let ring = row - rows / 2;
                    let stride = 19;
                    let start = if ring == 0 {
                        (columns / 4).rem_euclid(stride)
                    } else {
                        (row * 7).rem_euclid(stride)
                    };
                    if outer
                        && ring % stride == 0
                        && column >= start
                        && (column - start) % stride == 0
                        && column - start + stride <= columns
                    {
                        self.proteins.add(&lipid);
                    }
                    self.lipids.push(lipid);
                }
            }
        }
        self.proteins.reserve(&mut self.lipids);
        if let Some(shape) = rest {
            for site in &mut self.lipids {
                site.normal = (site.center - shape.origin).normalize();
                site.center = shape.rest_position(site.normal);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_leaflets_follow_the_same_surface_across_patch_refreshes() {
        let mut camera = Explorer::new();
        let mut membrane = PlasmaMembrane::new(17);
        let field = crate::endosomes::EndosomeField::hela(17, true);
        let time = 8.;
        field.visit(&mut camera, 0, 0, time);
        field.localize(&camera, &mut membrane, time);
        let focus = camera.camera.pivot;
        let shape = VesicleSurface::new(membrane.boundary.origin, 80., 17, time);
        let mut sample = |camera: &Explorer| {
            membrane.particles(camera, time, 1.6, 2.1);
            let mut sides = [0, 0];
            let mut sites = std::collections::HashMap::new();
            for lipid in &membrane.motion.lipids {
                if lipid.center.distance(focus) > 4. {
                    continue;
                }
                let direction = (lipid.center - shape.origin).normalize();
                let (expected, normal) = shape.frame(direction);
                assert!(expected.distance(lipid.center) < 0.01);
                assert!(lipid.normal.dot(normal) > 0.999);
                let (center, axis) = lipid.frame(time);
                let sign = if lipid.id.outer { 1. } else { -1. };
                assert!(axis.dot(normal) * sign > 0.999);
                assert!(((center + axis * 2.07 - expected).dot(normal) * sign - 2.07).abs() < 0.03);
                sides[usize::from(lipid.id.outer)] += 1;
                sites.insert(
                    (lipid.id.row, lipid.id.column, lipid.id.outer),
                    lipid.center,
                );
            }
            assert!(sides.into_iter().all(|count| count > 20));
            sites
        };
        let first = sample(&camera);
        camera.camera.position.z += 7.;
        let second = sample(&camera);
        assert_eq!(first.len(), second.len());
        for (id, position) in first {
            assert!(second[&id].distance(position) < 0.005);
        }
    }

    #[test]
    fn gpu_membrane_sites_share_the_template_atlas_with_their_bonds() {
        let (mut patch, camera) = TestSurface::Endosome.prepare(17);
        patch.set_continuous_surface(true);
        patch.set_gpu_motion(true);
        let sites = patch.particles(&camera, 3., 1.6, 2.1);
        let count = patch.thermal_modes().len() / 12;
        let bonds = patch.bond_instances();
        assert!(!bonds.is_empty());
        assert_eq!(bonds.len() % 15, 0);
        for site in sites.chunks_exact(7) {
            assert!((site[4] as usize) / 256 < count);
            assert!(site[6] == -1. || (0.0..=1.).contains(&site[6]));
        }
        for edge in bonds.chunks_exact(15) {
            assert!((edge[11] as usize) < count && (edge[12] as usize) < count);
            assert_eq!(edge[13], edge[14]);
        }
        patch.set_continuous_surface(false);
        assert_eq!(sites, patch.particles(&camera, 3., 1.6, 2.1));
    }

    #[test]
    fn lipid_instances_reuse_contact_sites_without_changing_mechanics() {
        let (mut patch, mut camera) = TestSurface::Cell.prepare(17);
        camera.visit_membrane_profile(17);
        patch.set_gpu_motion(true);
        patch.set_continuous_surface(true);
        let template = patch.lipid_template();
        assert_eq!(template.len(), 400);
        assert_eq!(patch.lipid_edges().len(), 49 * 3);
        patch.set_lipid_instancing(true);
        for time in [0., 0.02, 0.02] {
            patch.particles(&camera, time, 1.6, 2.1);
            for bonded in [true, false] {
                let rows = patch.lipid_instances(bonded);
                assert!(!rows.is_empty());
                assert_eq!(rows.len() % 136, 0);
                for row in rows.chunks_exact(136).take(20) {
                    let center = Vec3::from_slice(row);
                    let up = Vec3::from_slice(&row[4..]);
                    let right = Vec3::from_slice(&row[8..]);
                    let lipid = patch
                        .motion
                        .lipids
                        .iter()
                        .chain(&patch.distant)
                        .find(|site| site.phase == row[3] && site.frame(time).0 == center)
                        .unwrap();
                    lipid.atoms(time, |segment, index, element, position| {
                        let id = connectivity::dppc_site(segment, index);
                        let site = &template[id * 8..];
                        assert_eq!(site[3], element.radius_nm());
                        let offset = site[7] as usize * 4;
                        let point = if offset == 0 {
                            center + right * site[0] + up.cross(right) * site[1] + up * site[2]
                        } else {
                            Vec3::from_slice(&row[offset..])
                        };
                        assert!(point.distance(position) < 0.002);
                    });
                }
            }
        }
    }

    #[test]
    fn surface_switch_preserves_atom_positions_and_density() {
        let (mut patch, camera) = TestSurface::Endosome.prepare(17);
        let original = patch.particles(&camera, 3., 1.6, 2.1);
        let density = patch.density_samples();
        patch.set_continuous_surface(true);
        assert_eq!(original, patch.particles(&camera, 3., 1.6, 2.1));
        assert_eq!(density, patch.density_samples());
        let mut seen = [false; 4];
        for edge in patch.bond_instances().chunks_exact(11) {
            assert!(matches!(edge[10], 1. | 2. | 4.));
            let species = edge[8] as usize / 64;
            assert_eq!(species, edge[9] as usize / 64);
            seen[species] = true;
            let length = Vec3::from_slice(edge).distance(Vec3::from_slice(&edge[4..]));
            // The synthetic glycerol-to-ester connector spans 0.264 nm.
            // Blend only where the original heavy-atom envelopes overlap.
            assert!(length < edge[3] + edge[7]);
            let maximum = if species == 0 { 0.265 } else { 0.2 };
            assert!((0.07..maximum).contains(&length), "{length}");
        }
        assert!(seen.into_iter().all(|found| found));
        patch.set_continuous_surface(false);
        assert_eq!(original, patch.particles(&camera, 3., 1.6, 2.1));
        assert!(patch.bond_instances().is_empty());
    }
    #[test]
    fn patch_reactivation_preserves_sites_and_seeded_motion() {
        let mut camera = Explorer::new();
        let mut patch = PlasmaMembrane::new(17);
        camera.destination("cell");
        assert!(patch.particles(&camera, 1., 1.6, 2.1).is_empty());
        camera.visit_surface(17, false);
        let first = patch.particles(&camera, 1., 1.6, 2.1);
        assert!(!first.is_empty() && first.len().is_multiple_of(7));
        camera.rotate(PI / 0.002, 0.);
        assert!(patch.particles(&camera, 1., 1.6, 2.1).is_empty());
        camera.visit_surface(17, false);
        assert!(patch.lipids.len() < 30000);
        assert_ne!(first, patch.particles(&camera, 2., 1.6, 2.1));
        camera.destination("nucleus");
        assert!(patch.particles(&camera, 1., 1.6, 2.1).is_empty());
        camera.visit_surface(17, false);
        assert_eq!(first, patch.particles(&camera, 1., 1.6, 2.1));
    }

    #[test]
    fn shadows_bridge_the_gap_between_the_envelope_and_atoms() {
        let mut camera = Explorer::new();
        camera.visit_surface(17, false);
        let mut patch = PlasmaMembrane::new(17);
        let surface = camera.camera.pivot;
        for side in [-1., 1.] {
            camera.visit_surface(17, false);
            if side < 0. {
                camera.rotate(PI / 0.002, 0.);
            }
            for distance in [60., 36., 30., 22., 7.] {
                camera.camera.position = surface + Vec3::Z * (side * distance);
                let atoms = patch.particles(&camera, 1., 1.6, 2.1);
                assert_eq!(atoms.is_empty(), distance > DRAW_RADIUS);
                assert_eq!(patch.density.is_empty(), distance > CORE_HORIZON);
                if distance == 36. {
                    assert!(patch.density.chunks_exact(4).all(|site| site[3] == -0.78));
                }
            }
        }
        let lipid = patch.lipids.iter().find(|l| !l.cholesterol).unwrap();
        let sites = lipid.density_sites(1.);
        let mut anchors = Vec::new();
        lipid.atoms(1., |segment, index, _, position| {
            if (segment == Segment::Head && index == 0)
                || (matches!(segment, Segment::Tail(_)) && index == 2)
            {
                anchors.push(position);
            }
        });
        for ((site, _), anchor) in sites.into_iter().zip(anchors) {
            assert!(site.distance(anchor) < 0.002);
        }
    }

    #[test]
    fn crossing_the_longitude_seam_preserves_shared_lipids() {
        let mut patch = PlasmaMembrane::new(17);
        let seam = patch.boundary.mesh_point(PI / 2., 0.);
        patch.update_patch(seam - Vec3::Z * 4.);
        let shared: Vec<_> = patch
            .lipids
            .iter()
            .filter(|lipid| lipid.center.distance(seam) < 4.)
            .map(|lipid| (lipid.id, lipid.center, lipid.tangent))
            .collect();
        assert!(shared.len() > 40);
        patch.update_patch(seam + Vec3::Z * 4.);
        for (id, center, tangent) in shared {
            let mut matches = patch.lipids.iter().filter(|lipid| lipid.id == id);
            let lipid = matches.next().unwrap();
            assert_eq!((lipid.center, lipid.tangent), (center, tangent));
            assert!(matches.next().is_none());
        }
    }

    #[test]
    fn leaflet_orientation_and_tail_bonds_survive_motion() {
        let mut patch = PlasmaMembrane::new(17);
        for direction in [Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z] {
            let center = patch.boundary.origin + direction * patch.boundary.extent(direction);
            patch.update_patch(center);
            for outer in [false, true] {
                let lipid = patch
                    .lipids
                    .iter()
                    .find(|lipid| lipid.id.outer == outer && !lipid.cholesterol)
                    .unwrap();
                assert!(lipid.normal.dot(direction) > 0.8);
                for time in [0., 1., 3.] {
                    let mut previous = Vec3::ZERO;
                    let mut counts = [0; 16];
                    let up = lipid.normal * if outer { 1. } else { -1. };
                    lipid.atoms(time, |segment, index, element, position| {
                        counts[element.atomic_number() as usize] += 1;
                        let height = (position - lipid.center).dot(up);
                        if segment == Segment::Head {
                            assert!(height > 1.8);
                        }
                        if matches!(segment, Segment::Tail(_)) {
                            if index > 2 {
                                assert!((position.distance(previous) - 0.153).abs() < 0.003);
                            }
                            if index == 17 {
                                assert!((0.175..0.39).contains(&height), "{height}");
                            }
                            previous = position;
                        }
                    });
                    assert_eq!((counts[6], counts[7], counts[8], counts[15]), (40, 1, 8, 1));
                }
            }
        }
    }
}

#[cfg(test)]
#[derive(Clone, Copy)]
enum TestSurface {
    Cell,
    HeLa,
    Endosome,
}
#[cfg(test)]
impl TestSurface {
    fn prepare(self, seed: u32) -> (PlasmaMembrane, Explorer) {
        let mut patch = PlasmaMembrane::new(seed);
        let mut camera = Explorer::new();
        camera.visit_surface(seed, false);
        match self {
            Self::HeLa => {
                patch.load_hela_patch();
            }
            Self::Endosome => {
                let field = crate::endosomes::EndosomeField::new(Some(seed), false);
                field.visit(&mut camera, 0, 0, 0.);
                field.localize(&camera, &mut patch, 0.);
            }
            Self::Cell => {}
        }
        (patch, camera)
    }
}
#[cfg(test)]
mod contact_tests {
    use super::*;
    use std::collections::HashMap;

    fn collect_tails(patch: &PlasmaMembrane, focus: Vec3, time: f32) -> Vec<(Vec3, Vec<Vec3>)> {
        patch
            .motion
            .lipids
            .iter()
            .filter(|lipid| lipid.center.distance(focus) < 5. && !lipid.cholesterol)
            .map(|lipid| {
                let mut positions = Vec::new();
                lipid.atoms(time, |segment, _, element, position| {
                    if matches!(segment, Segment::Tail(_)) && element == Element::Carbon {
                        positions.push(position);
                    }
                });
                (lipid.center, positions)
            })
            .collect()
    }

    #[test]
    fn moving_tails_keep_separate_axes_and_clear_the_opposite_leaflet() {
        check_tail_contacts(TestSurface::Cell);
    }

    #[test]
    fn measured_patch_tail_contacts() {
        check_tail_contacts(TestSurface::HeLa);
    }

    #[test]
    fn endosome_tail_contacts() {
        check_tail_contacts(TestSurface::Endosome);
    }
    fn check_tail_contacts(surface: TestSurface) {
        for seed in [17, 42, 314159, 742470] {
            let (mut patch, camera) = surface.prepare(seed);
            let focus = camera.camera.pivot;
            let mut minimum = f32::MAX;
            let mut closest_pair = f32::MAX;
            for time in [
                0., 0.016, 0.033, 0.05, 0.1, 0.15, 0.2, 0.25, 0.5, 1., 1.5, 3., 8., 12.,
            ] {
                patch.particles(&camera, time, 1.6, 2.1);
                let chains = collect_tails(&patch, focus, time);
                assert!(chains.len() > 100);
                for (i, (center, atoms)) in chains.iter().enumerate() {
                    for a in &atoms[..16] {
                        for b in &atoms[16..] {
                            closest_pair = closest_pair.min(a.distance(*b));
                        }
                    }
                    for (other, neighbors) in &chains[..i] {
                        if center.distance_squared(*other) > 1.21 {
                            continue;
                        }
                        for &a in atoms {
                            for &b in neighbors {
                                minimum = minimum.min(a.distance_squared(b));
                            }
                        }
                    }
                }
            }
            eprintln!(
                "Seed {seed}, minimum tail distances: {} / {}",
                minimum.sqrt(),
                closest_pair
            );
            assert!(minimum.sqrt() > 0.34 && closest_pair > 0.34);
        }
    }

    #[test]
    fn lateral_motion_is_continuous_across_cache_rebuilds() {
        let mut camera = Explorer::new();
        camera.visit_surface(17, false);
        let mut patch = PlasmaMembrane::new(17);
        let focus = camera.camera.pivot;
        let mut positions = |world: &Explorer, time| {
            patch.particles(world, time, 1.6, 2.1);
            patch
                .motion
                .lipids
                .iter()
                .filter(|lipid| lipid.center.distance(focus) < 5. && !lipid.cholesterol)
                .map(|lipid| {
                    (
                        (lipid.id.row, lipid.id.column, lipid.id.outer),
                        lipid.center,
                    )
                })
                .collect::<HashMap<_, _>>()
        };
        let first = positions(&camera, 1.);
        camera.camera.position.x += 6.2;
        let reloaded = positions(&camera, 1.);
        let later = positions(&camera, 3.);
        assert_eq!(first.len(), reloaded.len());
        let mut moved = 0;
        for (id, position) in first {
            assert!(position.distance(reloaded[&id]) < 0.003);
            if later
                .get(&id)
                .is_some_and(|other| position.distance(*other) > 0.13)
            {
                moved += 1;
            }
        }
        assert!(moved > 30);
    }
}

#[cfg(test)]
mod mixture_tests;

#[cfg(test)]
mod envelope_tests {
    use super::*;

    #[test]
    fn nuclear_layers_stream_independently_across_the_perinuclear_space() {
        let mut camera = Explorer::new();
        let mut outer = PlasmaMembrane::nuclear_layer(17, false);
        let mut inner = PlasmaMembrane::nuclear_layer(17, true);
        let mut pivots = Vec::new();
        for view in ["outer", "inner", "gap"] {
            camera.visit_envelope(17, view);
            pivots.push(camera.camera.pivot);
            let first = outer.particles(&camera, 1., 1.6, 1.35);
            let second = inner.particles(&camera, 1., 1.6, 1.35);
            assert_eq!(first.is_empty(), view != "outer");
            assert_eq!(second.is_empty(), view == "outer");
            for layer in [&outer, &inner] {
                assert!(layer.proteins.copies.is_empty());
                if view == "gap" && layer.nuclear.as_ref().unwrap().inner {
                    for side in [true, false] {
                        assert!(
                            layer
                                .motion
                                .lipids
                                .iter()
                                .any(|l| l.id.outer == side && !l.cholesterol)
                        );
                    }
                }
            }
        }
        assert!((pivots[0].distance(pivots[1]) - SEPARATION).abs() < 0.001);
        camera.camera.position = (pivots[0] + pivots[1]) * 0.5;
        camera.camera.pivot = camera.camera.position + Vec3::X;
        camera.camera.face_origin();
        for layer in [&mut outer, &mut inner] {
            assert!(!layer.particles(&camera, 1.016, 2., 1.).is_empty());
            assert!(!layer.density.is_empty());
        }
        assert_eq!(outer.nuclear_region(&camera).as_deref(), Some("gap"));
        camera.destination("cell");
        for layer in [&mut outer, &mut inner] {
            assert!(layer.particles(&camera, 2., 1.6, 1.35).is_empty());
            assert!(layer.lipids.is_empty());
        }
    }

    #[test]
    fn both_pore_rims_approach_the_neck_and_leave_the_axis_clear() {
        for seed in [17, 42, 742470] {
            let mut camera = Explorer::new();
            camera.visit_envelope(seed, "pore");
            for inner in [true, false] {
                let mut layer = PlasmaMembrane::nuclear_layer(seed, inner);
                let center = Vec3::from_slice(&layer.nearby_pore(&camera));
                let axis = center.normalize();
                let atoms = layer.particles(&camera, 1., 1.6, 1.35);
                assert!(!atoms.is_empty());
                assert!(atoms.chunks_exact(7).all(|row| {
                    (Vec3::from_slice(row) - center)
                        .reject_from_normalized(axis)
                        .length()
                        > 35.
                }));
                assert!(
                    layer
                        .lipids
                        .iter()
                        .any(|site| site.center.distance(camera.camera.pivot) < 3.
                            && site.normal.dot(axis).abs() < 0.3)
                );
            }
        }
    }
}

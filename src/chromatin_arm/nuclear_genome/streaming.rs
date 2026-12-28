use super::super::thermal_motion::{DRAG, INVERSE_INERTIA};
use super::super::{
    AtomBlock, BLOCK_SIZE, append_linker, atom_blocks,
    histone_tail::Tail,
    linker_path::{CORE_END, MAX_PAIRS, Placement, local_linker},
    reference_core,
};
use super::{COPIES, ENTRY, Genome, TILE_WIDTH};
use crate::elastic_strand::{BodyImpulse, Recoil};
use crate::thermal_modes::{RANGE, thermal_wave};
use crate::{Explorer, covalent_topology::BondKind};
use glam::{Mat3, Quat, Vec3, vec2};
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

#[path = "assembly.rs"]
mod assembly;
#[path = "surface_catalog.rs"]
mod surface_catalog;
use assembly::Assembly;
use surface_catalog::{SurfaceCatalog, endpoint};

const HORIZON: f32 = 28.;
const REFRESH: f32 = 4.;
struct LocalCore {
    pose: Placement,
    linker: Vec<Placement>,
}

struct MovingTails {
    recoil: Recoil,
    previous: Placement,
    mass: f32,
    tails: Vec<Tail>,
    segments: Vec<Placement>,
}

impl MovingTails {
    fn advance(&mut self, parent: Placement, time: f32, seconds: f32, viscosity: f32) {
        let steps = (seconds * 120.).ceil() as usize;
        for step in 1..=steps {
            let dt = seconds / steps as f32;
            let t = step as f32 / steps as f32;
            let field = crate::thermal_modes::CollectiveMotion::new(time - seconds * (1. - t));
            self.recoil.drift(dt, 24., DRAG * viscosity);
            let pose = displaced(
                Placement {
                    origin: self.previous.origin.lerp(parent.origin, t),
                    rotation: self.previous.rotation.slerp(parent.rotation, t),
                },
                &self.recoil,
            );
            let mut impulse = BodyImpulse::default();
            for tail in &mut self.tails {
                let (lever, reaction) = tail.advance(pose, Some(&field), dt, viscosity, 1.);
                impulse.add_at(lever, reaction);
            }
            self.recoil
                .kick(impulse, self.mass, self.mass / INVERSE_INERTIA);
        }
        self.previous = parent;
        let parent = displaced(parent, &self.recoil);
        self.segments.clear();
        for tail in &self.tails {
            for hinge in &tail.hinges {
                self.segments.push(Placement {
                    origin: parent.origin + parent.rotation * hinge.translation,
                    rotation: parent.rotation * hinge.rotation,
                });
            }
        }
    }
}

fn displaced(pose: Placement, recoil: &Recoil) -> Placement {
    Placement {
        origin: pose.origin + recoil.offset,
        rotation: Quat::from_scaled_axis(recoil.tilt) * pose.rotation,
    }
}

// Carry each endpoint rigidly with its core. Blend only the interior,
// leaving pair identity and the two terminal phosphate frames intact.
fn apply_recoil(
    frame: Placement,
    center: Vec3,
    state: Option<&MovingTails>,
    weight: f32,
) -> Placement {
    let Some(state) = state else { return frame };
    let turn = Quat::from_scaled_axis(state.recoil.tilt * weight);
    let relative = frame.origin - center;
    Placement {
        origin: frame.origin + (turn * relative - relative) + state.recoil.offset * weight,
        rotation: turn * frame.rotation,
    }
}

struct NucleosomeDetail {
    assembly: Assembly,
    atlas: Vec<f32>,
    catalog: SurfaceCatalog,
    wrapped_samples: [Vec3; 6],
    core_blocks: Vec<AtomBlock>,
    flexible_blocks: Vec<AtomBlock>,
    tail_template: Vec<Tail>,
    core_mass: f32,
    linker_blocks: Vec<AtomBlock>,
}

impl NucleosomeDetail {
    fn parse(seed: u32, pdb: &str) -> Result<Self, String> {
        let mut reference = reference_core(pdb)?;
        let core_blocks = atom_blocks(&reference.atoms, 0);
        let template = append_linker(&mut reference.atoms, &mut reference.labels, MAX_PAIRS)?;
        let mut first = CORE_END;
        let linker_blocks = template
            .ends
            .iter()
            .map(|&end| {
                let block = atom_blocks(&reference.atoms[first * 8..end * 8], first).remove(0);
                first = end;
                block
            })
            .collect();
        let wrapped_samples =
            std::array::from_fn(|i| reference.path[(2 * i + 1) * reference.path.len() / 12]);
        let assembly = Assembly::new(pdb, &reference.atoms, reference.path, seed)?;
        // Preserve the original bond catalog boundaries when splitting off a hinge.
        let mut flexible_blocks = Vec::new();
        for block in &core_blocks {
            let mut first = block.first;
            while first < block.first + block.count {
                let mut end = first + 1;
                while end < block.first + block.count
                    && assembly.segment(first) == assembly.segment(end)
                {
                    end += 1;
                }
                flexible_blocks.extend(atom_blocks(&reference.atoms[first * 8..end * 8], first));
                first = end;
            }
        }
        Ok(Self {
            tail_template: assembly.tail_template(),
            core_mass: super::super::reference_core_mass(),
            flexible_blocks,
            assembly,
            atlas: reference.atoms,
            catalog: SurfaceCatalog::new(pdb, template)?,
            wrapped_samples,
            core_blocks,
            linker_blocks,
        })
    }
}

#[wasm_bindgen]
pub struct NuclearGenome {
    genome: Genome,
    seed: u32,
    detail: Option<NucleosomeDetail>,
    viscosity: f32,
    assembling: bool,
    assembly_started: bool,
    sites: Vec<super::extrusion::Site>,
    pool: super::cohesin_pool::CohesinPool,
    active_site: Option<usize>,
    visible_sites: Vec<usize>,
    time: f32,
    gpu_motion: bool,
    offsets: Vec<f32>,
    continuous: bool,
    bonds: Vec<f32>,
    optical: OpticalWindow,
    displaced_cores: BTreeMap<(usize, usize), LocalCore>,
    moving_tails: BTreeMap<(usize, usize), MovingTails>,
    local: BTreeMap<(usize, usize), LocalCore>,
    last_eye: Option<Vec3>,
}

impl NuclearGenome {
    fn refresh(&mut self, eye: Vec3) {
        if self
            .last_eye
            .is_some_and(|last| eye.distance_squared(last) < REFRESH * REFRESH)
        {
            return;
        }
        self.last_eye = Some(eye);
        let mut old = std::mem::take(&mut self.local);
        let genome = &self.genome;
        genome.nearby(eye, |copy, index| {
            let key = (copy, index);
            let entry = old.remove(&key).unwrap_or_else(|| {
                let mut core = genome.pose(copy, index);
                let linker = if index + 1 < genome.copies[copy].count {
                    let next = genome.pose(copy, index + 1);
                    core.next = next.center + next.rotation * ENTRY;
                    local_linker(&core, &next)
                } else {
                    Vec::new()
                };
                LocalCore {
                    pose: Placement {
                        origin: core.center,
                        rotation: core.rotation,
                    },
                    linker,
                }
            });
            self.local.insert(key, entry);
        });
    }
}
#[path = "optical_window.rs"]
mod optical_window;
use optical_window::{OpticalWindow, deposit_density};

#[wasm_bindgen]
impl NuclearGenome {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u32, pdb: &str) -> Result<Self, String> {
        let mut world = Self::overview(seed)?;
        world.load_nucleosome(pdb)?;
        Ok(world)
    }

    // The clock, chromosomes and cohesin pool exist independently of atomic detail.
    pub fn overview(seed: u32) -> Result<Self, String> {
        let genome = Genome::new(seed)?;
        let mut sites: Vec<_> = (0..COPIES)
            .map(|copy| super::extrusion::Site::new(&genome, copy))
            .collect();
        let pool = super::cohesin_pool::CohesinPool::new(seed, &mut sites);
        Ok(Self {
            seed,
            detail: None,
            viscosity: 1.,
            displaced_cores: BTreeMap::new(),
            moving_tails: BTreeMap::new(),
            assembling: false,
            assembly_started: false,
            sites,
            pool,
            active_site: None,
            visible_sites: Vec::new(),
            genome,
            time: 0.,
            gpu_motion: false,
            offsets: Vec::new(),
            continuous: false,
            bonds: Vec::new(),
            optical: OpticalWindow::default(),
            local: BTreeMap::new(),
            last_eye: None,
        })
    }

    pub fn load_nucleosome(&mut self, pdb: &str) -> Result<(), String> {
        if self.detail.is_none() {
            self.detail = Some(NucleosomeDetail::parse(self.seed, pdb)?);
        }
        Ok(())
    }
    pub fn needs_nucleosome(&self, world: &Explorer) -> bool {
        self.detail.is_none() && world.distance() < world.nuclear_radius() * 1.75
    }
    pub fn template(&self) -> Vec<f32> {
        self.detail
            .as_ref()
            .map_or_else(Vec::new, |d| d.atlas.clone())
    }
    pub fn block_size(&self) -> usize {
        BLOCK_SIZE
    }
    pub fn resident_count(&self) -> usize {
        self.local.len()
    }
    pub fn total_count(&self) -> usize {
        self.genome.copies.iter().map(|copy| copy.count).sum()
    }
    pub fn copy_seed(&self, copy: usize) -> u32 {
        self.genome.copies[copy.min(COPIES - 1)].seed
    }
    pub fn copy_count(&self) -> usize {
        self.genome.copies.len()
    }
    // Optical occupancy only, independent of the active nucleosome solver.
    // The 4 nm lattice stays fixed in world space across camera refreshes.
    pub fn optical_volume(&mut self, center: &[f32]) -> Vec<u8> {
        let Some(detail) = self.detail.as_ref() else {
            return Vec::new();
        };
        let center = (Vec3::from_slice(center) * 0.25).round() * 4.;
        if center == self.optical.center && !self.optical.data.is_empty() {
            return self.optical.data.clone();
        }
        let low = center - Vec3::splat(256.);
        let origin = (low * 0.25).as_ivec3();
        // Include the previous linker and trilinear support at the edges.
        let padding = Vec3::splat(super::CELL_OVERHANG + 26.);
        let first = ((low - padding) / TILE_WIDTH).floor().as_ivec3();
        let last = ((center + Vec3::splat(256.) + padding) / TILE_WIDTH)
            .floor()
            .as_ivec3();
        let mut volume = Vec::new();
        for z in first.z..=last.z {
            for y in first.y..=last.y {
                for x in first.x..=last.x {
                    let Some(&id) = self.genome.spatial.get(&glam::ivec3(x, y, z)) else {
                        continue;
                    };
                    let tile = &self.genome.tiles[id];
                    if self.optical.covers(
                        center,
                        super::tile_center(tile.cell),
                        TILE_WIDTH * 0.5 + padding.x,
                    ) {
                        continue;
                    }
                    let count = self.genome.folds[tile.path_index]
                        .path
                        .len()
                        .min(self.genome.copies[tile.copy].count - tile.first);
                    let tint = super::territories::pigment(tile.copy);
                    let copy = &self.genome.copies[tile.copy];
                    let center_at = |index| self.genome.center(tile.copy, index);
                    let mut previous = center_at(tile.first.saturating_sub(1));
                    let mut current = center_at(tile.first);
                    let mut previous_exit = tile
                        .first
                        .checked_sub(1)
                        .map(|index| self.genome.pose(tile.copy, index).exit);
                    // Slide a three-center window along the chain. No atomic
                    // placements or mechanical state are allocated for this pass.
                    for index in tile.first..tile.first + count {
                        let next = center_at((index + 1).min(copy.count - 1));
                        if self.optical.covers(center, current, 26.)
                            || (current - center).abs().max_element() > 282.
                        {
                            previous_exit = None;
                            previous = current;
                            current = next;
                            continue;
                        }
                        let core =
                            Genome::oriented_core(copy.seed, index, current, next - previous);
                        let mut deposit = |point: Vec3, weight| {
                            deposit_density(&mut volume, point, origin, weight, tint);
                        };
                        deposit(current, 76.);
                        for point in detail.wrapped_samples {
                            deposit(current + core.rotation * point, 20.);
                        }
                        if index > 0 {
                            let exit = previous_exit
                                .unwrap_or_else(|| self.genome.pose(tile.copy, index - 1).exit);
                            let entry = current + core.rotation * ENTRY;
                            for t in [0.25, 0.5, 0.75] {
                                deposit(exit.lerp(entry, t), 59. / 3.);
                            }
                        }
                        previous_exit = Some(core.exit);
                        previous = current;
                        current = next;
                    }
                }
            }
        }
        self.optical.restore_overlap(center, &mut volume);
        self.optical = OpticalWindow {
            center,
            data: volume.clone(),
        };
        volume
    }
    pub fn volume_width(&self) -> f32 {
        64. * TILE_WIDTH
    }
    pub fn density(&self) -> Vec<u8> {
        // Accumulate displaced subdomains across cell boundaries. Each
        // sample represents at most 64 logical cores on the distant pass.
        let mut data = vec![0f32; 64 * 64 * 64];
        for tile in &self.genome.tiles {
            let path = &self.genome.folds[tile.path_index].path;
            let occupied = (self.genome.copies[tile.copy].count - tile.first).min(path.len());
            for segment in path[..occupied].chunks(64) {
                let cell = tile.cell * 8 + tile.orient(segment[segment.len() / 2]);
                let point = (cell.as_vec3() + Vec3::splat(0.5)) * super::PITCH
                    + self.genome.warp.offset(cell);
                let grid = point / TILE_WIDTH + Vec3::splat(31.5);
                let origin = grid.floor().as_ivec3();
                let t = grid - origin.as_vec3();
                let mass = segment.len() as f32 * 80. / super::CAPACITY as f32;
                for mask in 0..8 {
                    let offset = glam::ivec3(mask & 1, (mask >> 1) & 1, mask >> 2);
                    let index = origin + offset;
                    let weight = Vec3::ONE - (t - offset.as_vec3()).abs();
                    data[(index.x + 64 * (index.y + 64 * index.z)) as usize] +=
                        mass * weight.x * weight.y * weight.z;
                }
            }
        }
        data.into_iter().map(|mass| mass.round() as u8).collect()
    }
    pub fn visit_territory(&self, world: &mut Explorer, copy: usize) {
        let Some((eye, target)) = self.genome.territory_view(copy.min(COPIES - 1)) else {
            return self.visit_copy(world, copy);
        };
        world.camera.frame_dna(eye.distance(target), false);
        world.camera.pivot = target;
        world.camera.position = eye;
        world.camera.face_origin();
        world.automatic_speed();
    }
    pub fn visit_copy(&self, world: &mut Explorer, copy: usize) {
        let id = copy.min(COPIES - 1);
        let center = self.genome.center(id, self.genome.copies[id].count / 2);
        world.camera.frame_dna(11., false);
        world.camera.pivot = center;
        world.camera.position = center + Vec3::ONE.normalize() * 11.;
        world.camera.face_origin();
        world.automatic_speed();
    }
    pub fn set_continuous_surface(&mut self, enabled: bool) {
        self.continuous = enabled;
    }
    pub fn bond_instances(&self) -> Vec<f32> {
        self.bonds.clone()
    }
    pub fn visit_assembly(&mut self, world: &mut Explorer) {
        self.assembly_started = true;
        world.camera.frame_dna(18., false);
        world.camera.pivot = assembly::CENTER - Vec3::Y;
        world.camera.position = world.camera.pivot + Vec3::Z * 18.;
        world.camera.face_origin();
        world.automatic_speed();
    }
    pub fn reset_assembly(&mut self) {
        if let Some(detail) = &mut self.detail {
            detail.assembly.reset();
        }
    }
    pub fn assembly_time(&self) -> f32 {
        self.detail.as_ref().map_or(0., |d| d.assembly.time())
    }
    pub fn assembly_status(&self) -> Vec<f32> {
        self.detail
            .as_ref()
            .map_or_else(Vec::new, |d| d.assembly.status())
    }
    pub fn update_assembly(&mut self, world: &Explorer, seconds: f32) -> bool {
        let Some(detail) = self.detail.as_mut() else {
            return false;
        };
        self.assembling =
            self.assembly_started && world.camera.position.distance(assembly::CENTER) < 70.;
        if self.assembling {
            detail.assembly.advance(seconds, self.viscosity);
        }
        self.assembling
    }
    pub fn visit_loop(&mut self, world: &mut Explorer, copy: usize) {
        let copy = copy.min(COPIES - 1);
        let site = &self.sites[copy].model;
        world.camera.frame_dna(19., false);
        world.camera.pivot = site.base + site.up * 4.;
        world.camera.position = world.camera.pivot - site.front * 17. + site.up * 6.;
        world.camera.face_origin();
        world.automatic_speed();
    }

    pub fn set_loop_viscosity(&mut self, value: f32) {
        if value.is_finite() {
            self.viscosity = value.clamp(0.5, 2.);
        }
    }
    pub fn advance_tails(&mut self, world: &Explorer, time: f32, seconds: f32) -> bool {
        let Some(detail) = self.detail.as_ref() else {
            return false;
        };
        let near =
            |core: &LocalCore| core.pose.origin.distance_squared(world.camera.position) < 40. * 40.;
        self.moving_tails
            .retain(|key, _| self.local.get(key).is_some_and(near));
        for (&key, core) in &self.local {
            if !near(core) {
                continue;
            }
            let state = self.moving_tails.entry(key).or_insert_with(|| MovingTails {
                recoil: Recoil::default(),
                previous: core.pose,
                mass: detail.core_mass,
                tails: detail.tail_template.clone(),
                segments: Vec::new(),
            });
            state.advance(core.pose, time, seconds, self.viscosity);
        }
        self.displaced_cores.retain(|key, _| {
            self.local.contains_key(key)
                && (self.moving_tails.contains_key(key)
                    || self.moving_tails.contains_key(&(key.0, key.1 + 1)))
        });
        for (&key, core) in &self.local {
            let next_key = (key.0, key.1 + 1);
            let left = self.moving_tails.get(&key);
            let right = self.moving_tails.get(&next_key);
            if left.is_none() && right.is_none() {
                continue;
            }
            let pose = left.map_or(core.pose, |body| displaced(core.pose, &body.recoil));
            let target = self
                .displaced_cores
                .entry(key)
                .or_insert_with(|| LocalCore {
                    pose,
                    linker: Vec::new(),
                });
            target.pose = pose;
            target.linker.clear();
            let next_center = self
                .local
                .get(&next_key)
                .map_or(core.pose.origin, |next| next.pose.origin);
            let pairs = core.linker.len().saturating_sub(2);
            for (i, &frame) in core.linker.iter().enumerate() {
                let t = if i == pairs {
                    0.
                } else if i == pairs + 1 {
                    1.
                } else {
                    i as f32 / (pairs - 1) as f32
                };
                let w = t * t * (3. - 2. * t);
                let start = apply_recoil(frame, core.pose.origin, left, 1. - w);
                target
                    .linker
                    .push(apply_recoil(start, next_center, right, w));
            }
        }
        !self.moving_tails.is_empty()
    }
    pub fn advance_processes(
        &mut self,
        clock: &mut crate::simulation_clock::SimulationClock,
        elapsed: f64,
    ) -> bool {
        clock.advance(elapsed, || {
            self.pool.step(&mut self.sites, self.viscosity);
        })
    }

    pub fn sample_loops(&mut self, world: &Explorer) -> bool {
        self.visible_sites.clear();
        let eye = world.camera.position;
        self.refresh(eye);
        self.active_site = None;
        let mut nearest = f32::INFINITY;
        for (copy, window) in self.sites.iter_mut().enumerate() {
            if eye.distance_squared(window.center) > 95. * 95. {
                continue;
            }
            let model = &mut window.model;
            if eye.distance_squared(model.base) > 65. * 65. {
                continue;
            }
            let distance = eye.distance_squared(model.base);
            if distance < nearest {
                nearest = distance;
                self.active_site = Some(copy);
            }
            let index = model.index;
            self.visible_sites.push(copy);
            let state = model.sample();
            let previous = self.genome.pose(copy, index - 1);
            self.local.insert(
                (copy, index - 1),
                LocalCore {
                    pose: Placement {
                        origin: previous.center,
                        rotation: previous.rotation,
                    },
                    linker: state.incoming,
                },
            );
            self.local.insert(
                (copy, index),
                LocalCore {
                    pose: state.core,
                    linker: state.outgoing,
                },
            );
        }
        self.active_site.is_some()
    }
    pub fn loop_status(&self) -> Vec<f32> {
        self.active_site.map_or_else(Vec::new, |copy| {
            let model = &self.sites[copy].model;
            let mut status = model.status();
            status.extend(self.pool.status(copy));
            status
        })
    }
    pub fn cohesin_sites(&self) -> Vec<f32> {
        self.visible_sites
            .iter()
            .filter_map(|&copy| {
                self.pool
                    .molecule_seed(copy)
                    .map(|seed| self.sites[copy].model.protein(seed))
            })
            .flatten()
            .collect()
    }
    pub fn visit_fold(&self, world: &mut Explorer, copy: usize, region: usize) {
        let copy = copy.min(COPIES - 1);
        let index = self.genome.landmark(copy, region);
        let target = self.genome.center(copy, index);
        // Keep the same distance and lens across presets. Prefer sight lines
        // with clearance from the neighboring cores of the folded fiber.
        const VIEW_DISTANCE: f32 = 19.;
        let mut neighbors = Vec::new();
        self.genome.nearby(target, |c, i| {
            let relative = self.genome.center(c, i) - target;
            if relative.length_squared() > 36. * 36. {
                return;
            }
            if (c, i) != (copy, index) {
                neighbors.push((relative, 5.5));
            }
            if i + 1 < self.genome.copies[c].count {
                let mut core = self.genome.pose(c, i);
                let next = self.genome.pose(c, i + 1);
                core.next = next.center + next.rotation * ENTRY;
                let frames = local_linker(&core, &next);
                for (pair, f) in frames[..frames.len() - 2].iter().enumerate().step_by(4) {
                    let point =
                        f.origin + f.rotation * Vec3::Z * (pair as f32 * crate::helix::RISE);
                    neighbors.push((point - target, 1.2));
                }
            }
        });
        let mut best = f32::NEG_INFINITY;
        let mut offset = Vec3::Z;
        for x in -2..=2 {
            for y in -2..=2 {
                for z in -2..=2 {
                    if x == 0 && z == 0 {
                        continue;
                    }
                    let direction = Vec3::new(x as f32, y as f32, z as f32).normalize();
                    let clearance = neighbors
                        .iter()
                        .map(|(p, radius)| {
                            let closest = direction * p.dot(direction).clamp(5., VIEW_DISTANCE);
                            p.distance(closest) - radius
                        })
                        .fold(VIEW_DISTANCE, f32::min);
                    if clearance > best {
                        best = clearance;
                        offset = direction * VIEW_DISTANCE;
                    }
                }
            }
        }
        world.camera.frame_dna(VIEW_DISTANCE, false);
        world.camera.pivot = target;
        world.camera.position = target + offset;
        world.camera.face_origin();
        world.automatic_speed();
    }

    // Report the closest resident site, independent of the chosen bookmark.
    pub fn nearby_fold(&self, world: &Explorer) -> i32 {
        let mut best = HORIZON * HORIZON;
        let mut nearest = None;
        for (&key, core) in &self.local {
            let d = core.pose.origin.distance_squared(world.camera.position);
            if d < best {
                best = d;
                nearest = Some(key);
            }
        }
        nearest.map_or(-1, |(copy, index)| {
            self.genome.tile_at(copy, index).fold.min(2) as i32
        })
    }
    pub fn set_gpu_motion(&mut self, enabled: bool) {
        self.gpu_motion = enabled;
    }
    pub fn thermal_modes(&self) -> Vec<f32> {
        self.detail
            .as_ref()
            .map_or_else(Vec::new, |d| d.catalog.modes.texture_data())
    }
    pub fn set_time(&mut self, time: f32) {
        self.time = time;
    }
    pub fn atomic_offsets(&self) -> Vec<f32> {
        self.offsets.clone()
    }
    pub fn placements(&mut self, world: &Explorer, aspect: f32, focal: f32) -> Vec<f32> {
        let eye = world.camera.position;
        self.refresh(eye);
        let Some(detail) = self.detail.as_ref() else {
            return Vec::new();
        };
        let view = Mat3::from_mat4(world.camera.view());
        let slope = vec2(aspect, 1.) / focal;
        let normal = vec2(
            (1. + slope.x * slope.x).sqrt(),
            (1. + slope.y * slope.y).sqrt(),
        );
        let visible = |point: Vec3, radius: f32| {
            let relative = point - eye;
            if relative.length_squared() > (HORIZON + radius).powi(2) {
                return false;
            }
            let p = view * relative;
            p.z <= radius
                && (p.truncate().abs() + p.z * slope)
                    .cmple(normal * radius)
                    .all()
        };
        let mut output = Vec::new();
        self.bonds.clear();
        self.offsets.clear();
        let collective = crate::thermal_modes::CollectiveMotion::new(self.time);
        // The isolated reference fragment has its own placements and no genomic index.
        let fragment = LocalCore {
            pose: detail.assembly.poses[0],
            linker: Vec::new(),
        };
        let cores = self
            .local
            .iter()
            .map(|(&key, local)| {
                (
                    key.0,
                    key.1,
                    self.displaced_cores.get(&key).unwrap_or(local),
                    false,
                )
            })
            .chain(self.assembling.then_some((0, 0, &fragment, true)));
        for (copy, index, local, isolated) in cores {
            let assembly = &detail.assembly;
            let moving = self.moving_tails.get(&(copy, index));
            let pose_for = |id: usize, original: Placement| {
                if isolated {
                    assembly.poses[assembly.groups[id]]
                } else {
                    moving
                        .and_then(|state| {
                            assembly.segment(id).map(|segment| state.segments[segment])
                        })
                        .unwrap_or(original)
                }
            };
            // Identity stays in the map key. Only a small shading seed goes to the GPU.
            let tint = ((self.genome.copies[copy].seed ^ index as u32) & 0xffffff) as f32;
            let phase_for = |id: usize| {
                let seed = self.genome.copies[copy].seed ^ (id as u32).wrapping_mul(2654435761);
                seed as f32 * 1.46e-9
            };
            let wave_for = |id| thermal_wave(self.time, phase_for(id));
            let drive = std::cell::OnceCell::new();
            let offset = |id, point: Vec3, next_core: bool| {
                if point.distance_squared(eye) >= RANGE * RANGE {
                    return Vec3::ZERO;
                }
                let wave = if next_core {
                    wave_for(index + 1)
                } else {
                    *drive.get_or_init(|| wave_for(index))
                };
                detail
                    .catalog
                    .modes
                    .offset(id, point, eye, wave, &collective)
            };
            let mut bond = |a: Placement,
                            i: usize,
                            b: Placement,
                            j: usize,
                            kind: BondKind,
                            next_core: bool| {
                let (a, b) = (pose_for(i, a), pose_for(j, b));
                let (p, r, u) = endpoint(&detail.atlas, a, i);
                if p.distance_squared(eye) > 14.2 * 14.2 {
                    return;
                }
                let (q, s, v) = endpoint(&detail.atlas, b, j);
                let center = (p + q) * 0.5;
                // Skip broken template junctions rather than spanning open space.
                if p.distance_squared(q) > 0.23 * 0.23
                    || center.distance_squared(eye) >= 14. * 14.
                    || !visible(center, 0.32)
                {
                    return;
                }
                if self.gpu_motion {
                    self.bonds.extend(p.to_array());
                    self.bonds.push(r);
                    self.bonds.extend(q.to_array());
                    self.bonds.extend([
                        s,
                        u,
                        v,
                        kind.surface_class(),
                        tint,
                        i as f32,
                        j as f32,
                        phase_for(index + usize::from(next_core)),
                        phase_for(index),
                    ]);
                    return;
                }
                let p = p + offset(i, p, next_core);
                let q = q + offset(j, q, false);
                self.bonds.extend(p.to_array());
                self.bonds.push(r);
                self.bonds.extend(q.to_array());
                self.bonds.extend([s, u, v, kind.surface_class(), tint]);
            };
            let mut emit = |pose: Placement, block: &AtomBlock, pair: Option<usize>| {
                if visible(pose.origin + pose.rotation * block.center, block.radius) {
                    if !isolated
                        && self.continuous
                        && eye.distance_squared(pose.origin + pose.rotation * block.center)
                            < (14.2 + block.radius).powi(2)
                    {
                        for &(a, b, kind) in detail.catalog.block(block, pair) {
                            if pair.is_some()
                                || (block.first..block.first + block.count).contains(&a)
                            {
                                bond(pose, a, pose, b, kind, false);
                            }
                        }
                    }
                    output.extend(pose.origin.to_array());
                    output.push(tint);
                    output.extend(pose.rotation.to_array());
                    if self.gpu_motion {
                        output.extend([
                            block.first as f32,
                            block.count as f32,
                            phase_for(index),
                            0.,
                        ]);
                        return;
                    }
                    let mut row = -1.;
                    if eye.distance_squared(pose.origin + pose.rotation * block.center)
                        < (RANGE + block.radius).powi(2)
                    {
                        let start = self.offsets.len();
                        for id in block.first..block.first + block.count {
                            let point = endpoint(&detail.atlas, pose, id).0;
                            let delta = offset(id, point, false);
                            if delta != Vec3::ZERO {
                                if row < 0. {
                                    row = (start / (4 * BLOCK_SIZE)) as f32;
                                    self.offsets.resize(start + 4 * BLOCK_SIZE, 0.);
                                }
                                let slot = start + 4 * (id - block.first);
                                self.offsets[slot..slot + 3].copy_from_slice(&delta.to_array());
                            }
                        }
                    }
                    output.extend([block.first as f32, block.count as f32, row, 0.]);
                }
            };
            if isolated {
                for block in &assembly.blocks {
                    emit(assembly.poses[assembly.groups[block.first]], block, None);
                }
            } else if visible(local.pose.origin, 13.) {
                let blocks = if moving.is_some() {
                    &detail.flexible_blocks
                } else {
                    &detail.core_blocks
                };
                for block in blocks {
                    emit(pose_for(block.first, local.pose), block, None);
                }
            }
            let frames = &local.linker;
            if !frames.is_empty() {
                let blocks = detail.linker_blocks[..frames.len() - 2]
                    .iter()
                    .chain(&detail.linker_blocks[MAX_PAIRS..]);
                for (i, (&frame, block)) in frames.iter().zip(blocks).enumerate() {
                    let pair = if i < frames.len() - 2 {
                        i
                    } else {
                        MAX_PAIRS + i + 2 - frames.len()
                    };
                    emit(frame, block, Some(pair));
                }
                if self.continuous {
                    let key = (copy, index + 1);
                    let next = self
                        .displaced_cores
                        .get(&key)
                        .or_else(|| self.local.get(&key))
                        .map(|c| c.pose);
                    detail
                        .catalog
                        .junctions(local.pose, frames, next, |a, i, b, j, next_core| {
                            bond(a, i, b, j, BondKind::SINGLE, next_core)
                        });
                }
            }
            if isolated && self.continuous {
                for block in &detail.core_blocks {
                    for &(a, b, kind) in detail.catalog.block(block, None) {
                        bond(local.pose, a, local.pose, b, kind, false);
                    }
                }
            }
        }
        output
    }
    // Optical samples use the same poses as the visible atoms, including the
    // outgoing DNA. Fade before a newly resident core can contribute.
    pub fn density_horizon(&self) -> f32 {
        38.
    }
    pub fn fiber_density(&mut self, world: &Explorer) -> Vec<f32> {
        let eye = world.camera.position;
        self.refresh(eye);
        let Some(detail) = self.detail.as_ref() else {
            return Vec::new();
        };
        let mut samples = Vec::new();
        let mut sample = |point: Vec3, weight: f32| {
            if point.distance_squared(eye) < self.density_horizon().powi(2) {
                samples.extend(point.to_array());
                samples.push(weight);
            }
        };
        if self.assembling {
            for block in &detail.assembly.blocks {
                let pose = detail.assembly.poses[detail.assembly.groups[block.first]];
                sample(
                    pose.origin + pose.rotation * block.center,
                    block.count as f32 / BLOCK_SIZE as f32,
                );
            }
        }
        for (key, local) in &self.local {
            let local = self.displaced_cores.get(key).unwrap_or(local);
            let moving = self.moving_tails.get(key);
            let blocks = if moving.is_some() {
                &detail.flexible_blocks
            } else {
                &detail.core_blocks
            };
            for block in blocks {
                let pose = moving
                    .and_then(|state| {
                        detail
                            .assembly
                            .segment(block.first)
                            .map(|segment| state.segments[segment])
                    })
                    .unwrap_or(local.pose);
                sample(
                    pose.origin + pose.rotation * block.center,
                    block.count as f32 / BLOCK_SIZE as f32,
                );
            }
            for (frame, block) in local
                .linker
                .iter()
                .zip(&detail.linker_blocks)
                .take(local.linker.len().saturating_sub(2))
            {
                sample(
                    frame.origin + frame.rotation * block.center,
                    -(block.count as f32) / BLOCK_SIZE as f32,
                );
            }
        }
        samples
    }
    pub fn fog_horizon(&self) -> f32 {
        HORIZON
    }
}

#[test]
fn streaming_discards_distant_cores_and_recreates_identical_poses() {
    let mut genome =
        NuclearGenome::new(17, include_str!("../../../web/structures/1KX5.pdb")).unwrap();
    let mut camera = Explorer::new();
    assert!(genome.fiber_density(&camera).is_empty());
    assert_eq!(genome.resident_count(), 0);
    assert!(genome.total_count() > 30_000_000);
    genome.visit_copy(&mut camera, 0);
    let first = genome.placements(&camera, 1.7, 1.35);
    let density = genome.fiber_density(&camera);
    assert!(!density.is_empty());
    assert!(density.chunks_exact(4).all(|sample| {
        Vec3::from_slice(sample).distance(camera.camera.position) < genome.density_horizon()
    }));
    assert!(!first.is_empty() && genome.resident_count() < 400);
    genome.visit_copy(&mut camera, 45);
    assert_ne!(genome.placements(&camera, 1.7, 1.35), first);
    camera.destination("cell");
    assert!(genome.placements(&camera, 1.7, 1.35).is_empty());
    assert_eq!(genome.resident_count(), 0);
    genome.visit_copy(&mut camera, 0);
    assert_eq!(genome.placements(&camera, 1.7, 1.35), first);
    assert_eq!(genome.fiber_density(&camera), density);
}

#[test]
fn chromosome_ends_do_not_connect_distinct_copies() {
    let mut model =
        NuclearGenome::new(0, include_str!("../../../web/structures/1KX5.pdb")).unwrap();
    for copy in [0, 1, 44, 45] {
        let last = model.genome.copies[copy].count - 1;
        model.refresh(model.genome.center(copy, last));
        assert!(model.local[&(copy, last)].linker.is_empty());
        assert!(!model.local[&(copy, last - 1)].linker.is_empty());
    }
}

#[cfg(test)]
mod surface_tests {
    use super::*;
    fn advance(
        genome: &mut NuclearGenome,
        clock: &mut crate::simulation_clock::SimulationClock,
        seconds: f64,
    ) {
        let mut more = genome.advance_processes(clock, seconds);
        while more {
            more = genome.advance_processes(clock, 0.);
        }
    }
    #[test]
    fn observation_and_eviction_preserve_all_motor_histories() {
        use crate::simulation_clock::SimulationClock;
        let run = |route: usize| {
            let mut genome =
                NuclearGenome::new(17, include_str!("../../../web/structures/1KX5.pdb")).unwrap();
            let mut world = Explorer::new();
            let mut clock = SimulationClock::new();
            let mut history = Vec::new();
            let duration = if cfg!(debug_assertions) { 6 } else { 120 };
            for second in 0..duration {
                if route == 0 || (route == 1 && second == 0) {
                    genome.visit_loop(&mut world, 0);
                    genome.sample_loops(&world);
                } else if route == 1 && second == 1 {
                    world.destination("endosomes");
                    genome.sample_loops(&world);
                    assert!(genome.cohesin_sites().is_empty());
                    clock.set_paused(true);
                    advance(&mut genome, &mut clock, 10.);
                    clock.set_paused(false);
                }
                advance(&mut genome, &mut clock, 1.);
                let [_, free, capacity, waiting] = genome.pool.status(0);
                let mut owners = std::collections::BTreeSet::new();
                let mut queued = 0;
                for (id, site) in genome.sites.iter().enumerate() {
                    let molecule = genome.pool.status(id)[0] as usize;
                    use super::super::loop_motor::Phase;
                    let phase = site.model.response.phase;
                    queued += usize::from(phase == Phase::Waiting);
                    assert_eq!(
                        molecule == 0,
                        matches!(phase, Phase::Waiting | Phase::Recovering)
                    );
                    if molecule != 0 {
                        assert!(molecule <= capacity as usize && owners.insert(molecule));
                    }
                    let state = site.model.status();
                    history.push([state[0], state[1], state[3], state[4], molecule as f32]);
                }
                assert_eq!(owners.len() + free as usize, capacity as usize);
                assert_eq!(queued, waiting as usize);
            }
            assert_eq!(clock.seconds(), duration as f64);
            assert_eq!(genome.sites.len(), 46);
            assert!(history[..46].windows(2).any(|pair| pair[0] != pair[1]));
            genome.visit_loop(&mut world, 0);
            assert!(genome.sample_loops(&world));
            (history, genome.loop_status(), genome.cohesin_sites())
        };
        let watched = run(0);
        for route in [1, 2] {
            let replay = run(route);
            assert!(watched.0 == replay.0);
            assert_eq!(watched.1, replay.1);
            assert!(watched.2 == replay.2);
        }
    }

    #[test]
    fn extrusion_is_autonomous_reversible_and_keeps_both_terminal_contacts() {
        let mut model =
            NuclearGenome::new(742470, include_str!("../../../web/structures/1KX5.pdb")).unwrap();
        let mut world = Explorer::new();
        let mut clock = crate::simulation_clock::SimulationClock::new();
        model.visit_loop(&mut world, 0);
        // A site may start mid-cycle and then wait for a free complex.
        // Use the same 40 s limit as the complete cycle below.
        for _ in 0..40 * crate::simulation_clock::TICKS_PER_SECOND {
            if model.sites[0].model.status()[0] == 0. {
                break;
            }
            model.advance_processes(&mut clock, 1. / 120.);
        }
        assert_eq!(model.sites[0].model.status()[0], 0.);
        assert!(model.sample_loops(&world));
        let index = model.sites[0].model.index;
        let lengths = [index - 1, index].map(|i| model.local[&(0, i)].linker.len());
        let start = model.loop_status()[2];
        let initial_surface = model.cohesin_sites();
        model.sample_loops(&world);
        assert_eq!(initial_surface, model.cohesin_sites());
        let mut phases = [false; 7];
        let mut peak = start;
        let mut worst = 0_f32;
        for _ in 0..800 {
            advance(&mut model, &mut clock, 0.05);
            model.sample_loops(&world);
            let status = model.loop_status();
            phases[status[0] as usize] = true;
            if status[0] >= 5. {
                assert_eq!(status[5], 0.);
                assert!(model.cohesin_sites().is_empty());
            }
            peak = peak.max(status[2]);
            assert_eq!(
                [index - 1, index].map(|i| model.local[&(0, i)].linker.len()),
                lengths
            );
            for i in [index - 1, index] {
                let local = &model.local[&(0, i)];
                let next = model.local[&(0, i + 1)].pose;
                let mut anchors = 0;
                model.detail.as_ref().unwrap().catalog.junctions(
                    local.pose,
                    &local.linker,
                    Some(next),
                    |a, u, b, v, _| {
                        if u < CORE_END || v < CORE_END {
                            anchors += 1;
                            worst = worst.max(
                                endpoint(&model.detail.as_ref().unwrap().atlas, a, u)
                                    .0
                                    .distance(
                                        endpoint(&model.detail.as_ref().unwrap().atlas, b, v).0,
                                    ),
                            );
                        }
                    },
                );
                assert_eq!(anchors, 4);
            }
            if phases[3] && status[0] == 0. {
                break;
            }
        }
        assert!(worst < 0.23, "Worst terminal contact {worst}");
        assert!(phases.into_iter().all(|phase| phase));
        // The motor returns to rest while the contacts keep fluctuating.
        let relaxed = model.loop_status();
        assert!(relaxed[1] < 0.003 && peak > start + 10.);
        assert!(
            (relaxed[2] - start).abs() < 1.,
            "Relaxed span {}",
            relaxed[2]
        );
        advance(&mut model, &mut clock, 4.);
        model.sample_loops(&world);
        let state = model.loop_status();
        let surface = model.cohesin_sites();
        assert_ne!(surface, initial_surface);
        let eye = world.camera.position;
        world.camera.position = Vec3::splat(40000.);
        advance(&mut model, &mut clock, 5.);
        assert!(!model.sample_loops(&world));
        assert!(model.local.is_empty() && model.cohesin_sites().is_empty());
        world.camera.position = eye;
        model.sample_loops(&world);
        assert_ne!(state, model.loop_status());
        assert_ne!(surface, model.cohesin_sites());
        assert!(model.resident_count() < 400);
    }

    #[test]
    fn transition_preserves_both_strands_and_local_density_order() {
        let mut model =
            NuclearGenome::new(742470, include_str!("../../../web/structures/1KX5.pdb")).unwrap();
        let mut world = Explorer::new();
        let mut worst = 0_f32;
        for copy in 0..COPIES {
            let mut counts = [0; 3];
            for region in [0, 1, 2] {
                let index = model.genome.landmark(copy, region);
                let tile = model.genome.tile_at(copy, index);
                assert_eq!(tile.fold.min(2), region);
                model
                    .genome
                    .nearby(model.genome.center(copy, index), |_, _| counts[region] += 1);
                if region != 2 {
                    continue;
                }
                for next_index in [
                    tile.first,
                    tile.first + model.genome.folds[tile.fold].path.len(),
                ] {
                    let mut a = model.genome.pose(copy, next_index - 1);
                    let b = model.genome.pose(copy, next_index);
                    a.next = b.center + b.rotation * ENTRY;
                    let frames = local_linker(&a, &b);
                    let pose = |core: crate::chromatin_arm::Core| Placement {
                        origin: core.center,
                        rotation: core.rotation,
                    };
                    let mut joins = 0;
                    model.detail.as_ref().unwrap().catalog.junctions(
                        pose(a),
                        &frames,
                        Some(pose(b)),
                        |u, i, v, j, _| {
                            if i < CORE_END || j < CORE_END {
                                joins += 1;
                                let span = endpoint(&model.detail.as_ref().unwrap().atlas, u, i)
                                    .0
                                    .distance(
                                        endpoint(&model.detail.as_ref().unwrap().atlas, v, j).0,
                                    );
                                worst = worst.max(span);
                            }
                        },
                    );
                    assert_eq!(joins, 4);
                }
            }
            assert!(
                counts[0] < counts[2] && counts[2] < counts[1],
                "{copy}: {counts:?}"
            );
        }
        assert!(worst < 0.23, "Maximum junction length: {worst}");
        for region in [0, 2, 1] {
            model.visit_fold(&mut world, 0, region);
            model.refresh(world.camera.position);
            assert_eq!(model.nearby_fold(&world), region as i32);
        }
    }

    #[test]
    fn only_nearby_blocks_vibrate_and_reactivation_is_reproducible() {
        let mut genome =
            NuclearGenome::new(17, include_str!("../../../web/structures/1KX5.pdb")).unwrap();
        let mut camera = Explorer::new();
        genome.visit_copy(&mut camera, 0);
        camera.camera.position = camera.camera.pivot + Vec3::ONE.normalize() * 6.;
        genome.set_time(1.);
        let poses = genome.placements(&camera, 1.6, 2.1);
        let original = genome.atomic_offsets();
        assert!(!original.is_empty());
        assert!(poses.chunks_exact(12).any(|row| row[10] < 0.));
        assert_eq!(
            original.len(),
            poses.chunks_exact(12).filter(|row| row[10] >= 0.).count() * 4 * BLOCK_SIZE
        );
        genome.set_continuous_surface(true);
        assert_eq!(poses, genome.placements(&camera, 1.6, 2.1));
        assert_eq!(original, genome.atomic_offsets());
        genome.set_time(1.05);
        genome.placements(&camera, 1.6, 2.1);
        assert_ne!(original, genome.atomic_offsets());
        let eye = camera.camera.position;
        camera.camera.position = Vec3::splat(40000.);
        genome.placements(&camera, 1.6, 2.1);
        assert!(genome.atomic_offsets().is_empty());
        camera.camera.position = eye;
        genome.set_time(1.);
        genome.placements(&camera, 1.6, 2.1);
        assert_eq!(original, genome.atomic_offsets());
    }

    #[test]
    fn gpu_bonds_reconstruct_cpu_positions_including_junctions() {
        let mut genome =
            NuclearGenome::new(17, include_str!("../../../web/structures/1KX5.pdb")).unwrap();
        let mut camera = Explorer::new();
        genome.visit_copy(&mut camera, 0);
        genome.set_continuous_surface(true);
        genome.set_time(8.5);
        genome.placements(&camera, 1.6, 2.1);
        let reference = genome.bond_instances();
        genome.set_gpu_motion(true);
        let poses = genome.placements(&camera, 1.6, 2.1);
        assert!(genome.atomic_offsets().is_empty());
        assert!(!reference.is_empty());
        assert_eq!(reference.len() / 12, genome.bonds.len() / 16);
        let field = crate::thermal_modes::CollectiveMotion::new(8.5);
        let modes = genome.thermal_modes();
        for (cpu, gpu) in reference
            .chunks_exact(12)
            .zip(genome.bonds.chunks_exact(16))
        {
            for end in 0..2 {
                let point = Vec3::from_slice(&gpu[4 * end..]);
                let site = gpu[12 + end] as usize;
                let phase = gpu[14 + end];
                let wave = thermal_wave(8.5, phase);
                let columns = &modes[12 * site..];
                let basis = Mat3::from_cols(
                    Vec3::from_slice(columns),
                    Vec3::from_slice(&columns[4..]),
                    Vec3::from_slice(&columns[8..]),
                );
                let result = point
                    + (field.sample(point, point.distance(camera.camera.position)) + basis * wave);
                assert_eq!(result, Vec3::from_slice(&cpu[4 * end..]));
            }
        }
        let bonds = genome.bond_instances();
        genome.set_time(9.);
        assert_eq!(poses, genome.placements(&camera, 1.6, 2.1));
        assert_eq!(bonds, genome.bonds);
    }

    #[test]
    fn genome_surface_preserves_placements_and_never_links_opposite_strands() {
        let mut genome =
            NuclearGenome::new(17, include_str!("../../../web/structures/1KX5.pdb")).unwrap();
        let mut camera = Explorer::new();
        genome.visit_copy(&mut camera, 0);
        let original = genome.placements(&camera, 1.6, 2.1);
        genome.set_continuous_surface(true);
        assert_eq!(original, genome.placements(&camera, 1.6, 2.1));
        let mut dna = false;
        let mut protein = false;
        for edge in genome.bonds.chunks_exact(12) {
            assert!(matches!(edge[10], 1. | 2. | 4.));
            let chain = edge[8] as usize / 256;
            let other = edge[9] as usize / 256;
            // The wrapped strands I/J continue into linker strands A/B.
            assert!(
                chain == other || matches!((chain, other), (8, 10) | (9, 11) | (10, 8) | (11, 9)),
                "{chain} {other}"
            );
            dna |= chain >= 8;
            protein |= chain < 8;
            assert!(
                (0.07..0.231)
                    .contains(&Vec3::from_slice(edge).distance(Vec3::from_slice(&edge[4..]))),
                "Unexpected bond {edge:?}"
            );
        }
        assert!(dna && protein);
        genome.set_continuous_surface(false);
        genome.placements(&camera, 1.6, 2.1);
        assert!(genome.bonds.is_empty());
    }
}

#[test]
fn nearby_genome_tails_follow_the_field_without_moving_the_camera() {
    let mut genome =
        NuclearGenome::new(17, include_str!("../../../web/structures/1KX5.pdb")).unwrap();
    let mut world = Explorer::new();
    genome.visit_copy(&mut world, 0);
    genome.sample_loops(&world);
    for frame in 1..=30 {
        assert!(genome.advance_tails(&world, frame as f32 / 60., 1. / 60.));
    }
    assert!(genome.moving_tails.len() > 1);
    for state in genome.moving_tails.values() {
        assert_eq!(state.tails.len(), 8);
        for tail in &state.tails {
            assert!(
                tail.hinges
                    .iter()
                    .any(|hinge| hinge.rotation.xyz().length() > 1e-5)
            );
        }
    }
    assert!(
        genome
            .moving_tails
            .values()
            .any(|state| state.recoil.offset.length() > 1e-5 && state.recoil.tilt.length() > 1e-5)
    );
    let mut junctions = 0;
    for (&(copy, index), moved) in &genome.displaced_cores {
        let key = (copy, index + 1);
        let Some(next) = genome.displaced_cores.get(&key) else {
            continue;
        };
        let rest = &genome.local[&(copy, index)];
        assert_eq!(moved.linker.len(), rest.linker.len());
        let count = moved.linker.len();
        for (id, before, after) in [
            (count - 2, rest.pose, moved.pose),
            (count - 1, genome.local[&key].pose, next.pose),
        ] {
            let local = |pose: Placement, p: Placement| {
                pose.rotation.conjugate() * (p.origin - pose.origin)
            };
            assert!(
                local(before, rest.linker[id]).distance(local(after, moved.linker[id])) < 0.001
            );
            junctions += 1;
        }
    }
    assert!(junctions > 0);
    let rows = genome.placements(&world, 1.7, 1.2);
    assert!(!rows.is_empty());
    genome.advance_tails(&world, 0.5, 0.);
    assert_eq!(rows, genome.placements(&world, 1.7, 1.2));
    world.camera.position = Vec3::splat(40000.);
    genome.sample_loops(&world);
    assert!(!genome.advance_tails(&world, 1., 0.05));
}

#[test]
fn optical_fiber_is_stable_across_streaming_windows() {
    let mut genome =
        NuclearGenome::new(17, include_str!("../../../web/structures/1KX5.pdb")).unwrap();
    let center = genome.genome.center(0, 4000);
    let origin = (center / 32.).round() * 32.;
    let first = genome.optical_volume(&origin.to_array());
    let second = genome.optical_volume(&(origin + 32. * Vec3::X).to_array());
    genome.optical = OpticalWindow::default();
    let cold = genome.optical_volume(&(origin + 32. * Vec3::X).to_array());
    assert!(second == cold);
    assert_eq!(first.len(), 2 * 128 * 128 * 128);
    assert_eq!(genome.resident_count(), 0);
    assert!(first.iter().any(|&density| density > 0));
    for (a, b) in first.chunks_exact(256).zip(second.chunks_exact(256)) {
        assert_eq!(&a[32..240], &b[16..224]);
    }
    assert!(genome.density().iter().any(|&density| density > 0));
}

#[test]
fn loading_nucleosomes_preserves_autonomous_processes_and_seed() {
    let mut model = NuclearGenome::overview(17).unwrap();
    let mut world = Explorer::new();
    world.destination("cell");
    let mut clock = crate::simulation_clock::SimulationClock::new();
    assert!(!model.needs_nucleosome(&world));
    let seed = model.copy_seed(0);
    model.visit_copy(&mut world, 0);
    assert!(model.needs_nucleosome(&world));
    assert!(model.placements(&world, 1.7, 1.35).is_empty());
    model.advance_processes(&mut clock, 0.05);
    let status = model.pool.status(0);
    assert!(model.load_nucleosome("invalid").is_err());
    assert!(model.needs_nucleosome(&world));
    model
        .load_nucleosome(include_str!("../../../web/structures/1KX5.pdb"))
        .unwrap();
    assert_eq!(model.copy_seed(0), seed);
    assert_eq!(model.pool.status(0), status);
    assert!(!model.needs_nucleosome(&world));
    let first = model.placements(&world, 1.7, 1.35);
    assert!(!first.is_empty());
    model.load_nucleosome("").unwrap();
    assert_eq!(first, model.placements(&world, 1.7, 1.35));
}

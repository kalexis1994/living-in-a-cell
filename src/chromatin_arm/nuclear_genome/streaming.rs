use super::super::{
    AtomBlock, BLOCK_SIZE, append_linker, atom_blocks,
    linker_path::{CORE_END, MAX_PAIRS, Placement, local_linker},
    reference_core,
};
use super::{COPIES, ENTRY, Genome, TILE_WIDTH};
use crate::thermal_modes::{RANGE, thermal_wave};
use crate::{Explorer, covalent_topology::BondKind};
use glam::{Mat3, Vec3, vec2};
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

#[path = "surface_catalog.rs"]
mod surface_catalog;
use surface_catalog::{SurfaceCatalog, endpoint};

const HORIZON: f32 = 28.;
const REFRESH: f32 = 4.;
struct LocalCore {
    pose: Placement,
    linker: Vec<Placement>,
}

#[wasm_bindgen]
pub struct NuclearGenome {
    genome: Genome,
    atlas: Vec<f32>,
    catalog: SurfaceCatalog,
    time: f32,
    gpu_motion: bool,
    offsets: Vec<f32>,
    continuous: bool,
    bonds: Vec<f32>,
    core_blocks: Vec<AtomBlock>,
    linker_blocks: Vec<AtomBlock>,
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
#[wasm_bindgen]
impl NuclearGenome {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u32, pdb: &str) -> Result<Self, String> {
        let genome = Genome::new(seed)?;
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
        Ok(Self {
            genome,
            atlas: reference.atoms,
            catalog: SurfaceCatalog::new(pdb, template)?,
            time: 0.,
            gpu_motion: false,
            offsets: Vec::new(),
            continuous: false,
            bonds: Vec::new(),
            core_blocks,
            linker_blocks,
            local: BTreeMap::new(),
            last_eye: None,
        })
    }
    pub fn template(&self) -> Vec<f32> {
        self.atlas.clone()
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
    pub fn volume_width(&self) -> f32 {
        64. * TILE_WIDTH
    }
    pub fn density(&self) -> Vec<u8> {
        let mut data = vec![0; 64 * 64 * 64];
        for tile in &self.genome.tiles {
            let cell = tile.cell + glam::IVec3::splat(32);
            // Optical mass depends on occupancy, never the chromosome number.
            let occupied = (self.genome.copies[tile.copy].count - tile.first).min(super::CAPACITY);
            data[(cell.x + 64 * (cell.y + 64 * cell.z)) as usize] =
                (occupied * 80 / super::CAPACITY) as u8;
        }
        data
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
    pub fn set_gpu_motion(&mut self, enabled: bool) {
        self.gpu_motion = enabled;
    }
    pub fn thermal_modes(&self) -> Vec<f32> {
        self.catalog.modes.texture_data()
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
        for (&(copy, index), local) in &self.local {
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
                self.catalog.modes.offset(id, point, eye, wave, &collective)
            };
            let mut bond = |a: Placement,
                            i: usize,
                            b: Placement,
                            j: usize,
                            kind: BondKind,
                            next_core: bool| {
                let (p, r, u) = endpoint(&self.atlas, a, i);
                if p.distance_squared(eye) > 14.2 * 14.2 {
                    return;
                }
                let (q, s, v) = endpoint(&self.atlas, b, j);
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
                    if self.continuous
                        && eye.distance_squared(pose.origin + pose.rotation * block.center)
                            < (14.2 + block.radius).powi(2)
                    {
                        for &(a, b, kind) in self.catalog.block(block, pair) {
                            bond(pose, a, pose, b, kind, false);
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
                            let point = endpoint(&self.atlas, pose, id).0;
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
            if visible(local.pose.origin, 13.) {
                for block in &self.core_blocks {
                    emit(local.pose, block, None);
                }
            }
            let frames = &local.linker;
            if !frames.is_empty() {
                let blocks = self.linker_blocks[..frames.len() - 2]
                    .iter()
                    .chain(&self.linker_blocks[MAX_PAIRS..]);
                for (i, (&frame, block)) in frames.iter().zip(blocks).enumerate() {
                    let pair = if i < frames.len() - 2 {
                        i
                    } else {
                        MAX_PAIRS + i + 2 - frames.len()
                    };
                    emit(frame, block, Some(pair));
                }
                if self.continuous {
                    let next = self.local.get(&(copy, index + 1)).map(|c| c.pose);
                    self.catalog
                        .junctions(local.pose, frames, next, |a, i, b, j, next_core| {
                            bond(a, i, b, j, BondKind::SINGLE, next_core)
                        });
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
        let mut samples = Vec::new();
        let mut sample = |point: Vec3, weight: f32| {
            if point.distance_squared(eye) < self.density_horizon().powi(2) {
                samples.extend(point.to_array());
                samples.push(weight);
            }
        };
        for local in self.local.values() {
            for block in &self.core_blocks {
                sample(
                    local.pose.origin + local.pose.rotation * block.center,
                    block.count as f32 / BLOCK_SIZE as f32,
                );
            }
            for (frame, block) in local
                .linker
                .iter()
                .zip(&self.linker_blocks)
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
                    .contains(&Vec3::from_slice(edge).distance(Vec3::from_slice(&edge[4..])))
            );
        }
        assert!(dna && protein);
        genome.set_continuous_surface(false);
        genome.placements(&camera, 1.6, 2.1);
        assert!(genome.bonds.is_empty());
    }
}

//! Illustrative folded path, not an inferred chromosome conformation.
mod atomic_motion;
mod breathing;
mod histone_tail;
mod linker_path;
mod nuclear_genome;
mod territory;
mod thermal_motion;
mod world_seed;
use territory::FiberBatch;
use world_seed::WorldSeed;
mod wrapped_dna;
use crate::{Explorer, morphology::Variation};
use atomic_motion::AtomicMotion;
use glam::{Quat, Vec3, vec3};
use linker_path::{LinkerPaths, MAX_PAIRS};
use thermal_motion::ThermalMotion;
use wasm_bindgen::prelude::*;

const EXPOSED_COUNT: usize = 132;

// The coarse core and the isolated particle share the same mass convention.
fn reference_core_mass() -> f32 {
    #[derive(serde::Deserialize)]
    struct Masses {
        pair_mass: f32,
        histone_mass: f32,
    }
    let masses: Masses = serde_json::from_str(include_str!("../recipes/nucleosome_assembly.json"))
        .expect("Invalid assembly masses");
    147. * masses.pair_mass + 8. * masses.histone_mass
}

struct Core {
    center: Vec3,
    rotation: Quat,
    exit: Vec3,
    next: Vec3,
}
#[wasm_bindgen]
pub struct ChromatinArm {
    cores: Vec<Core>,
    centromere: usize,
    seed: WorldSeed,
    motion: ThermalMotion,
    atomic: AtomicMotion,
    atoms: Vec<f32>,
    core_radius: f32,
    core_blocks: Vec<AtomBlock>,
    linkers: LinkerPaths,
    labels: Vec<String>,
    focus: usize,
}

// The second texel carries identity, independent of the display palette.
// Chain slots 0..9 follow 1KX5 A..J. Generated DNA A/B has its own namespace.
#[derive(Clone, Copy)]
#[repr(u8)]
enum Molecule {
    Dna,
    H2A,
    H2B,
    H3,
    H4,
}

impl Molecule {
    fn from_reference(chain: &str) -> Result<Self, String> {
        match chain {
            "I" | "J" => Ok(Self::Dna),
            "A" | "E" => Ok(Self::H3),
            "B" | "F" => Ok(Self::H4),
            "C" | "G" => Ok(Self::H2A),
            "D" | "H" => Ok(Self::H2B),
            _ => Err(format!("Unknown 1KX5 chain: {chain}")),
        }
    }
}
fn sphere(
    rows: &mut Vec<f32>,
    point: Vec3,
    radius: f32,
    atomic_number: u8,
    molecule: Molecule,
    chain: u8,
) {
    rows.extend(point.to_array());
    rows.extend([
        radius,
        atomic_number as f32,
        molecule as u8 as f32,
        chain as f32,
        0.,
    ]);
}

fn folded_path(seed: u32) -> Vec<Vec3> {
    let mut rng = Variation(seed);
    let mut points = Vec::new();
    let mut forward = true;
    for layer in 0..96 {
        let t = layer as f32 / 95.;
        let radius = 214. * (1. - 0.38 * (-t * 18.).exp() - 0.22 * ((t - 1.) * 32.).exp());
        let rows = (radius / 15.).floor() as i32;
        for row in -rows..=rows {
            let z = if layer % 2 == 0 { row } else { -row };
            let span = ((radius / 15.).powi(2) - (z * z) as f32).sqrt().floor() as i32;
            for column in -span..=span {
                let x = if forward { column } else { -column };
                let local = vec3(x as f32, 0., z as f32) * 15.;
                let bend = vec3(
                    48. * (t * 5.).sin(),
                    (t - 0.5) * 1425.,
                    24. * (t * 7.).sin(),
                );
                let mut p = bend + Quat::from_rotation_y(t * 1.3) * local;
                // Smooth shears break up parallel rows without separating successive units.
                p.x += 11. * (p.z * 0.021 + p.y * 0.009).sin();
                p.y += 12. * (p.x * 0.018 + p.z * 0.012).cos();
                p.z += 9. * (p.y * 0.024 - p.x * 0.011).sin();
                points.push(p + rng.direction() * rng.between(0.8, 2.15));
            }
            forward = !forward;
        }
    }
    points
}

struct ReferenceCore {
    atoms: Vec<f32>,
    labels: Vec<String>,
    path: Vec<Vec3>,
}

fn reference_core(pdb: &str) -> Result<ReferenceCore, String> {
    let mut atoms = Vec::new();
    let mut labels = Vec::new();
    let mut sugars = [Vec::new(), Vec::new()];
    let mut dna_center = Vec3::ZERO;
    let mut dna_atoms = 0;
    for line in pdb
        .lines()
        .filter(|l| l.starts_with("ATOM  ") && l.len() >= 78 && l.is_ascii())
    {
        let coordinate = |i: usize| {
            line[i..i + 8]
                .trim()
                .parse::<f32>()
                .map_err(|_| "Invalid coordinate")
        };
        let point = vec3(coordinate(30)?, coordinate(38)?, coordinate(46)?) * 0.1;
        let chain = &line[21..22];
        let dna = matches!(chain, "I" | "J");
        if dna {
            dna_center += point;
            dna_atoms += 1;
            if line[12..16].trim() == "C1'" {
                sugars[usize::from(chain == "J")].push(point);
            }
        }
        use crate::chemistry::Element;
        let (radius, number) = match line[76..78].trim() {
            "S" => (0.18, 16),
            symbol => {
                let element = match symbol {
                    "C" => Element::Carbon,
                    "O" => Element::Oxygen,
                    "N" => Element::Nitrogen,
                    "P" => Element::Phosphorus,
                    _ => return Err("Unexpected element".into()),
                };
                (element.radius_nm(), element.atomic_number())
            }
        };
        sphere(
            &mut atoms,
            point,
            radius,
            number,
            Molecule::from_reference(chain)?,
            chain.as_bytes()[0] - b'A',
        );
        labels.push(format!(
            "{} · {} {} · {} · serial {}",
            chain,
            line[17..20].trim(),
            line[22..26].trim(),
            line[12..16].trim(),
            line[6..11].trim()
        ));
    }
    if sugars.iter().any(|row| row.len() != 147) || labels.len() != 13607 {
        return Err("Expected 1KX5".into());
    }
    dna_center /= dna_atoms as f32;
    for atom in atoms.chunks_exact_mut(8) {
        let centered = Vec3::from_slice(atom) - dna_center;
        atom[..3].copy_from_slice(&centered.to_array());
    }
    let path: Vec<_> = sugars[0]
        .iter()
        .zip(sugars[1].iter().rev())
        .map(|(a, b)| (*a + *b) * 0.5 - dna_center)
        .collect();
    Ok(ReferenceCore {
        atoms,
        labels,
        path,
    })
}

#[wasm_bindgen]
impl ChromatinArm {
    pub fn new(pdb: &str) -> Result<Self, String> {
        Self::with_seed(pdb, 17)
    }
    #[wasm_bindgen(constructor)]
    pub fn with_seed(pdb: &str, seed: u32) -> Result<Self, String> {
        let seed = WorldSeed(seed);
        let ReferenceCore {
            mut atoms,
            mut labels,
            path,
        } = reference_core(pdb)?;
        let mut points = folded_path(seed.stream(17));
        let anchor = points
            .iter()
            .enumerate()
            .filter(|(_, p)| p.y.abs() < 30. && p.x.abs() < 45.)
            .max_by(|(_, a), (_, b)| a.z.total_cmp(&b.z))
            .unwrap()
            .0;
        let start = points[anchor];
        let end = points[anchor + 1];
        // Illustrative accessible domain. Arc-length sampling keeps adjacent
        // cores close along the fiber while exposing it to the exterior.
        let curve = |t: f32| {
            let u = std::f32::consts::TAU * t;
            start.lerp(end, t)
                + vec3(
                    44. * (6. * u).sin() * u.sin().abs().sqrt(),
                    175. * u.sin(),
                    160. * (1. - u.cos()),
                )
        };
        let mut arc = vec![(0., start)];
        let mut length = 0.;
        for i in 1..=2048 {
            let p = curve(i as f32 / 2048.);
            length += p.distance(arc.last().unwrap().1);
            arc.push((length, p));
        }
        let exposed = (1..=EXPOSED_COUNT).map(|i| {
            let d = i as f32 * length / (EXPOSED_COUNT + 1) as f32;
            let j = arc.partition_point(|v| v.0 < d);
            let (a, p) = arc[j - 1];
            let (b, q) = arc[j];
            p.lerp(q, (d - a) / (b - a))
        });
        points.splice(anchor + 1..anchor + 1, exposed);
        let focus = anchor + EXPOSED_COUNT / 2;
        let centromere = territory::extend_long_arm(&mut points, seed);
        let mut rng = Variation(seed.stream(19));
        let mut cores: Vec<Core> = Vec::new();
        for (i, &center) in points.iter().enumerate() {
            let tangent =
                (points[(i + 1).min(points.len() - 1)] - points[i.saturating_sub(1)]).normalize();
            let rotation = Quat::from_rotation_arc(Vec3::X, tangent)
                * Quat::from_rotation_x(rng.between(-0.65, 0.65));
            if let Some(previous) = cores.last_mut() {
                previous.next = center + rotation * linker_path::ENTRY;
            }
            let exit = center + rotation * linker_path::EXIT;
            cores.push(Core {
                center,
                rotation,
                exit,
                next: exit,
            });
        }
        let core_radius = atoms
            .chunks_exact(8)
            .map(|row| Vec3::from_slice(row).length() + row[3])
            .fold(0., f32::max)
            + 0.001;
        let core_blocks = atom_blocks(&atoms, 0);
        let linker_template = append_linker(&mut atoms, &mut labels, MAX_PAIRS)?;
        let linkers = LinkerPaths::new(&cores, &atoms, linker_template, &path, pdb, focus, seed)?;
        Ok(Self {
            motion: ThermalMotion::new(&cores, seed),
            seed,
            centromere,
            cores,
            atomic: AtomicMotion::new(pdb, &atoms, &linkers, &path)?,
            atoms,
            core_radius,
            core_blocks,
            linkers,
            labels,
            focus,
        })
    }
    pub fn locate(&self, world: &mut Explorer, offset: i32, distance: f32) {
        let index = self
            .focus
            .saturating_add_signed(offset as isize)
            .min(self.cores.len() - 1);
        let center = self.cores[index].center;
        world.camera.frame_dna(distance, false);
        world.camera.position += center;
        world.camera.pivot = center;
        if distance > 100. {
            let pivot = center - Vec3::Z * 150.;
            world.camera.pivot = pivot;
            world.camera.position = pivot + vec3(-0.9, 0., 0.436).normalize() * distance;
            world.camera.face_origin();
        }
    }
    pub fn set_spontaneous(&mut self, enabled: bool) {
        self.linkers.breathing.set_automatic(enabled);
    }
    pub fn set_unwrapping(&mut self, pairs: usize) {
        self.set_spontaneous(false);
        self.linkers.breathing.selected_mut().request(pairs);
    }
    pub fn select_exit(&mut self, index: usize) {
        self.linkers.breathing.select(index);
    }
    pub fn active_exits(&self) -> Vec<f32> {
        let region = &self.linkers.breathing;
        region
            .active
            .iter()
            .flat_map(|&index| {
                let exit = region.get(index).unwrap();
                [index as f32, exit.front, exit.load]
            })
            .collect()
    }
    pub fn breathing_metrics(&self, world: &Explorer) -> Vec<f32> {
        let exit = self.linkers.breathing.selected();
        let mut metrics = exit.metrics();
        let near = world.camera.position.distance(self.cores[exit.core].center)
            <= thermal_motion::ACTIVATE;
        metrics.extend([
            if near { 1. } else { 0. },
            exit.front,
            exit.load,
            self.motion.displacement(exit.core - 1),
            self.motion.displacement(exit.core + 1),
            exit.core as f32,
        ]);
        metrics
    }
    pub fn advance_unwrapping(&mut self, world: &Explorer, seconds: f32, thermal: bool) -> bool {
        if thermal
            || self.linkers.breathing.automatic
            || world
                .camera
                .position
                .distance(self.cores[self.linkers.breathing.selected().core].center)
                > thermal_motion::ACTIVATE
        {
            return false;
        }
        let changed = self.linkers.advance_breathing(seconds);
        if changed {
            self.atomic.clear();
            self.atomic
                .apply_openings(&self.motion, &self.cores, &self.linkers, true);
        }
        changed
    }
    pub fn advance_thermal(&mut self, world: &Explorer, seconds: f32, temperature: f32) -> bool {
        let eye = world.camera.position;
        let changed = self.motion.advance_coupled(
            &self.cores,
            eye,
            seconds,
            temperature,
            Some(&mut self.linkers.breathing),
            |motion, core, step| {
                self.atomic
                    .exchange_impulses(motion, &self.cores, core, step)
            },
        );
        if changed
            || self.motion.active_count() == 0
            || !self.linkers.breathing.active.is_empty() && seconds == 0.
        {
            self.atomic
                .update(&self.motion, &self.cores, &self.linkers, eye, temperature);
        }
        changed
    }
    pub fn atomic_offsets(&self) -> Vec<f32> {
        self.atomic.offsets.clone()
    }
    pub fn active_atoms(&self) -> usize {
        self.atomic.active_count()
    }
    pub fn linker_metrics(&self, offset: i32) -> Vec<f32> {
        let index = self
            .focus
            .saturating_add_signed(offset as isize)
            .min(self.cores.len() - 2);
        let frames = self.linkers.frames(&self.cores, &self.motion, index);
        let pairs = frames.len() - 2;
        let (angle, spacing) = linker_path::step_metrics(&frames, (pairs - 1) / 2);
        vec![pairs as f32, angle, spacing]
    }
    pub fn locate_neighbors(&self, world: &mut Explorer) {
        let index = self.linkers.breathing.selected().core;
        let [previous, center, next] =
            [index - 1, index, index + 1].map(|i| self.motion.pose(&self.cores, i).center);
        let normal = (previous - center)
            .cross(next - center)
            .normalize_or(Vec3::Z);
        let pivot = (previous + next + center) / 3.;
        let exit = self.motion.pose(&self.cores, index).exit;
        let side = if normal.dot(exit - center) < 0. {
            -normal
        } else {
            normal
        };
        world.camera.frame_dna(19., false);
        world.camera.pivot = pivot;
        world.camera.position = pivot + side * 19.;
        world.camera.face_origin();
    }
    pub fn locate_breathing(&self, world: &mut Explorer) {
        let index = self.linkers.breathing.selected().core;
        let core = self.motion.pose(&self.cores, index);
        world.camera.frame_dna(8., false);
        world.camera.pivot = core.center + core.rotation * vec3(3.4, 2.4, -2.);
        world.camera.position =
            world.camera.pivot + core.rotation * vec3(-0.15, 0.35, -1.).normalize() * 8.;
        world.camera.face_origin();
    }
    pub fn locate_linker(&self, world: &mut Explorer, offset: i32) {
        let index = self
            .focus
            .saturating_add_signed(offset as isize)
            .min(self.cores.len() - 2);
        let core = self.motion.pose(&self.cores, index);
        let next = self.motion.pose(&self.cores, index + 1);
        let midpoint = core.exit.lerp(core.next, 0.5);
        let outward = (midpoint - core.center.lerp(next.center, 0.5)).normalize_or_zero();
        let side = (core.next - core.exit).cross(outward).normalize_or_zero();
        world.camera.frame_dna(10., false);
        world.camera.pivot = midpoint + outward * 1.4;
        world.camera.position = world.camera.pivot + (side + outward * 0.65).normalize() * 10.;
        world.camera.face_origin();
    }
    pub fn locate_tail(&self, world: &mut Explorer) {
        let core = self.motion.pose(&self.cores, self.focus);
        let (tip, base) = self.atomic.tail_landmarks();
        let axis = core.rotation * (tip - base);
        let side = axis.cross(Vec3::Y).normalize_or_zero();
        let center = core.center + core.rotation * tip.lerp(base, 0.55);
        world.camera.frame_dna(4.6, false);
        world.camera.pivot = center;
        world.camera.position = center + side * 4.6;
        world.camera.face_origin();
    }
    pub fn reset_thermal(&mut self) {
        self.atomic.reset_tails();
        self.motion = ThermalMotion::new(&self.cores, self.seed);
        self.linkers.reset_motion();
        self.linkers.breathing.reset_loads();
        self.atomic.clear();
        self.atomic
            .apply_openings(&self.motion, &self.cores, &self.linkers, true);
    }
    pub fn active_cores(&self) -> usize {
        self.motion.active_count()
    }
    pub fn displacement(&self, offset: i32) -> f32 {
        self.motion.displacement(
            self.focus
                .saturating_add_signed(offset as isize)
                .min(self.cores.len() - 1),
        )
    }
    pub fn focus_index(&self) -> usize {
        self.focus
    }
    pub fn centromere_index(&self) -> usize {
        self.centromere
    }
    pub fn count(&self) -> usize {
        self.cores.len()
    }
    pub fn template(&self) -> Vec<f32> {
        self.atoms.clone()
    }
    pub fn block_size(&self) -> usize {
        BLOCK_SIZE
    }
    pub fn describe(&self, index: usize) -> String {
        self.labels.get(index).cloned().unwrap_or_default()
    }
    pub fn focus(&self, world: &mut Explorer, near: bool) {
        world
            .camera
            .frame_dna(if near { 13. } else { 1270. }, false);
        if near {
            let center = self.cores[self.focus].center;
            world.camera.position += center;
            world.camera.pivot = center;
        } else {
            world.camera.pivot = vec3(680., 45., 50.);
            world.camera.position = world.camera.pivot + vec3(-330., 80., 1550.);
            world.camera.face_origin();
        }
    }
    pub fn fog_horizon(&self) -> f32 {
        32.
    }

    /// Trilinear splats of core centers, 16 nm cells. Only optical density
    /// survives at long range. The molecule catalog is never sampled there.
    pub fn density(&self) -> Vec<u8> {
        let mut voxels = vec![0f32; 160 * 160 * 128];
        for core in &self.cores {
            let grid = core.center / 16. + vec3(31.5, 79.5, 63.5);
            let origin = grid.floor().as_uvec3();
            let weight = grid.fract();
            for mask in 0..8 {
                let offset = glam::uvec3(mask & 1, (mask >> 1) & 1, (mask >> 2) & 1);
                let cell = origin + offset;
                let factor = Vec3::ONE - (weight - offset.as_vec3()).abs();
                voxels[((cell.z * 160 + cell.y) * 160 + cell.x) as usize] +=
                    factor.x * factor.y * factor.z;
            }
        }
        voxels
            .into_iter()
            .map(|v| (v * 160.).round() as u8)
            .collect()
    }

    pub fn placements(&self, world: &Explorer, isolated: bool, aspect: f32) -> Vec<f32> {
        self.visible_blocks(world, isolated, aspect, false, false)
    }
    pub fn fiber_density(
        &self,
        world: &Explorer,
        isolated: bool,
        aspect: f32,
        dna_only: bool,
    ) -> Vec<f32> {
        self.visible_blocks(world, isolated, aspect, true, dna_only)
    }
    pub fn density_horizon(&self) -> f32 {
        112.
    }
}

impl ChromatinArm {
    fn visible_blocks(
        &self,
        world: &Explorer,
        isolated: bool,
        aspect: f32,
        density: bool,
        dna_only: bool,
    ) -> Vec<f32> {
        let horizon = if density {
            self.density_horizon()
        } else {
            self.fog_horizon()
        };
        let padding = if density { 5. } else { 0. };
        let mut output = Vec::new();
        let direction = glam::Mat3::from_mat4(world.camera.view());
        let eye = world.camera.position;
        let slopes = glam::vec2(aspect, 1.) / 1.35;
        let normals = glam::vec2(
            (1. + slopes.x.powi(2)).sqrt(),
            (1. + slopes.y.powi(2)).sqrt(),
        );
        let visible = |point: Vec3, radius: f32| {
            let radius = radius + padding;
            let relative = point - eye;
            if relative.length_squared() > (horizon + radius).powi(2) {
                return false;
            }
            let view = direction * relative;
            view.z <= radius
                && (view.truncate().abs() + view.z * slopes)
                    .cmple(normals * radius)
                    .all()
        };
        for index in self
            .motion
            .batches
            .iter()
            .flat_map(|batch| batch.nearby(eye, horizon + padding + 48.))
        {
            let core = &self.cores[index];
            if isolated && index != self.focus {
                continue;
            }
            if !visible(
                core.center,
                (self.core_radius + 5. + self.atomic.max_excursion)
                    .max(core.next.distance(core.center) + 10.),
            ) {
                continue;
            }

            let core = self.motion.pose(&self.cores, index);
            let displacement = self.motion.displacement(index);
            let mut submit = |blocks: &[AtomBlock], origin: Vec3, rotation: Quat, end: usize| {
                for block in blocks {
                    if block.first >= end {
                        break;
                    }
                    let mut center = origin + rotation * block.center;
                    if density
                        && let Some(exit) = self.linkers.breathing.get(index)
                        && exit.open()
                        && block.first < 6021
                    {
                        let shifts = &exit.offsets[block.first..block.first + block.count];
                        center +=
                            rotation * (shifts.iter().copied().sum::<Vec3>() / block.count as f32);
                    }
                    let row = self.atomic.row(index, block.first);
                    if !visible(
                        center,
                        block.radius
                            + if row >= 0. {
                                self.atomic.max_excursion
                            } else {
                                0.
                            },
                    ) {
                        continue;
                    }
                    if density {
                        if dna_only && block.first >= 6021 {
                            continue;
                        }
                        let weight = block.count.min(end - block.first) as f32 / BLOCK_SIZE as f32;
                        output.extend(center.to_array());
                        output.push(weight);
                        continue;
                    }
                    output.extend(origin.to_array());
                    output.push(index as f32);
                    output.extend(rotation.to_array());
                    output.extend([
                        block.first as f32,
                        block.count.min(end - block.first) as f32,
                        row,
                        displacement,
                    ]);
                }
            };
            if visible(core.center, self.core_radius + self.atomic.max_excursion) {
                submit(&self.core_blocks, core.center, core.rotation, usize::MAX);
            }
            if isolated {
                continue;
            }
            if index + 1 < self.cores.len()
                && visible(
                    core.exit.lerp(core.next, 0.5),
                    core.exit.distance(core.next) * 0.5 + 8.,
                )
            {
                if density {
                    self.linkers.density_samples(
                        &self.cores,
                        &self.motion,
                        index,
                        |point, weight| {
                            if visible(point, 1.4) {
                                output.extend(point.to_array());
                                output.push(-weight);
                            }
                        },
                    );
                    continue;
                }
                let frames = self.linkers.frames(&self.cores, &self.motion, index);
                for (block, pose) in self.linkers.blocks_for(frames.len()).zip(frames) {
                    submit(
                        std::slice::from_ref(block),
                        pose.origin,
                        pose.rotation,
                        usize::MAX,
                    );
                }
            }
        }
        output
    }
}

// Culling bounds never become visible geometry. Each surviving range
// references the original catalog, including its stable picking indices.
const BLOCK_SIZE: usize = 128;
struct AtomBlock {
    first: usize,
    count: usize,
    center: Vec3,
    radius: f32,
}
fn atom_blocks(data: &[f32], offset: usize) -> Vec<AtomBlock> {
    data.chunks(BLOCK_SIZE * 8)
        .enumerate()
        .map(|(index, chunk)| {
            let count = chunk.len() / 8;
            let center = chunk.chunks_exact(8).map(Vec3::from_slice).sum::<Vec3>() / count as f32;
            let radius = chunk
                .chunks_exact(8)
                .map(|row| center.distance(Vec3::from_slice(row)) + row[3])
                .fold(0., f32::max);
            AtomBlock {
                first: offset + index * BLOCK_SIZE,
                count,
                center,
                radius: radius + 0.001,
            }
        })
        .collect()
}

// One reusable straight reference. Per-pair placements bend it in world space.
fn chromatin_modes(
    template: &LinkerTemplate,
    mut edges: crate::covalent_topology::Bonds,
    pairs: &[crate::covalent_topology::Bonds],
) -> crate::thermal_modes::ThermalModes {
    use crate::covalent_topology::BondKind;
    edges.extend(pairs.iter().flatten().copied());
    for adjacent in template.backbone.windows(2) {
        edges.push((adjacent[0][1], adjacent[1][0], BondKind::SINGLE));
        edges.push((adjacent[0][2], adjacent[1][3], BondKind::SINGLE));
    }
    crate::thermal_modes::ThermalModes::new(*template.ends.last().unwrap(), &edges)
}

fn linker_bonds(template: &LinkerTemplate) -> Result<Vec<crate::covalent_topology::Bonds>, String> {
    use crate::covalent_topology::{self, Bonds};
    use linker_path::{CORE_END, MAX_PAIRS};
    use std::collections::HashMap;
    let duplex = crate::helix::build()?;
    let mut pairs = vec![Bonds::new(); MAX_PAIRS + 2];
    let mut start = CORE_END;
    for (i, edges) in pairs.iter_mut().enumerate() {
        let pair = &duplex.pairs[12 + i % 12];
        if i < MAX_PAIRS {
            for (strand, base) in pair.strands.iter().zip(pair.bases) {
                let ids: HashMap<_, _> = duplex.atoms[strand.clone()]
                    .iter()
                    .enumerate()
                    .map(|(k, a)| (a.name.as_str(), start + k))
                    .collect();
                covalent_topology::nucleotide(base, &ids, edges);
                start += strand.len();
            }
        } else {
            // Mirror the two phosphate groups appended by append_linker.
            let source = &duplex.pairs[12];
            let side = 1 - (i - MAX_PAIRS);
            let ids = duplex.atoms[source.strands[side].clone()]
                .iter()
                .filter(|atom| matches!(atom.name.as_str(), "P" | "OP1" | "OP2"))
                .enumerate()
                .map(|(index, atom)| (atom.name.as_str(), start + index))
                .collect();
            covalent_topology::nucleotide(source.bases[side], &ids, edges);
            start += 3;
        }
        if start != template.ends[i] {
            return Err("Mismatched linker site order".into());
        }
    }
    Ok(pairs)
}

struct LinkerTemplate {
    ends: Vec<usize>,
    // P and O3' in strands A and B respectively.
    backbone: Vec<[usize; 4]>,
    caps: [usize; 2],
}
fn append_linker(
    data: &mut Vec<f32>,
    labels: &mut Vec<String>,
    pairs: usize,
) -> Result<LinkerTemplate, String> {
    use crate::helix;
    let duplex = helix::build()?;
    let mut ends = Vec::new();
    let mut backbone = Vec::new();
    let mut caps = [0; 2];
    for index in 0..pairs {
        let pair = &duplex.pairs[12 + index % 12];
        let rotation = Quat::from_rotation_z(index as f32 * helix::TWIST);
        let mut sites = [usize::MAX; 4];
        for (side, strand) in pair.strands.iter().enumerate() {
            for atom in &duplex.atoms[strand.clone()] {
                match atom.name.as_str() {
                    "P" => sites[2 * side] = labels.len(),
                    "O3'" => sites[2 * side + 1] = labels.len(),
                    _ => (),
                }
                let position = Vec3::Z * (index as f32 * helix::RISE) + rotation * atom.position;
                sphere(
                    data,
                    position,
                    atom.element.radius_nm(),
                    atom.element.atomic_number(),
                    Molecule::Dna,
                    10 + (atom.residue.chain as u8 - b'A'),
                );
                labels.push(format!(
                    "Generated linker DNA · pair {} · chain {} · {}",
                    index + 1,
                    atom.residue.chain,
                    atom.name
                ));
            }
        }
        if sites.contains(&usize::MAX) {
            return Err("Missing linker backbone site".into());
        }
        backbone.push(sites);
        ends.push(labels.len());
    }
    // 1KX5 starts both 5-prime residues at O5'. Add missing phosphate
    // groups to the synthetic catalog only, outside the original serials.
    for (side, shift) in linker_path::CAP_SHIFTS.into_iter().enumerate() {
        for atom in &duplex.atoms[duplex.pairs[12].strands[1 - side].clone()] {
            if !matches!(atom.name.as_str(), "P" | "OP1" | "OP2") {
                continue;
            }
            if atom.name == "P" {
                caps[side] = labels.len();
            }
            sphere(
                data,
                atom.position + shift,
                atom.element.radius_nm(),
                atom.element.atomic_number(),
                Molecule::Dna,
                11 - side as u8,
            );
            labels.push(format!(
                "Generated linker DNA · 5′ · chain {} · {}",
                atom.residue.chain, atom.name
            ));
        }
        ends.push(labels.len());
    }
    Ok(LinkerTemplate {
        ends,
        backbone,
        caps,
    })
}

#[test]
fn reference_and_fold_are_stable() {
    let arm = ChromatinArm::new(include_str!("../web/structures/1KX5.pdb")).unwrap();
    assert!(arm.count() > 40000);
    assert_eq!(arm.atoms.len(), arm.labels.len() * 8);
    assert!(arm.labels.len() > 13607);
    assert!(
        arm.atoms
            .chunks_exact(8)
            .all(|row| row[3] <= 0.18 && row[3] >= 0.152)
    );
    assert_eq!(
        arm.core_blocks.iter().map(|b| b.count).sum::<usize>(),
        13607
    );
    assert!(
        arm.cores
            .windows(2)
            .all(|pair| pair[0].next.distance(pair[1].center) < 7.)
    );
    let mut world = Explorer::new();
    arm.focus(&mut world, true);
    let horizon = arm.fog_horizon();
    assert_eq!(horizon, 32.);
    for distance in [13., 17., 20., 24., 30.] {
        arm.locate(&mut world, 0, distance);
        let isolated = arm.placements(&world, true, 1.78);
        assert!(!isolated.is_empty());
        assert!(isolated.chunks_exact(12).all(|p| p[8] + p[9] <= 13607.));
        if distance <= 24. {
            assert_eq!(
                isolated
                    .chunks_exact(12)
                    .map(|p| p[9] as usize)
                    .sum::<usize>(),
                13607
            );
        }
        assert!(
            arm.placements(&world, false, 1.78)
                .chunks_exact(12)
                .any(|p| p[8] >= 13607.)
        );
    }
    // No individual sphere inside the horizon may disappear with its block.
    arm.locate(&mut world, 0, 34.);
    let visible = arm.placements(&world, true, 1.78);
    let core = &arm.cores[arm.focus];
    for (id, row) in arm.atoms.chunks_exact(8).take(13607).enumerate() {
        let point = core.center + core.rotation * Vec3::from_slice(row);
        if point.distance(world.camera.position) - row[3] < horizon {
            assert!(
                visible
                    .chunks_exact(12)
                    .any(|p| (p[8] as usize..(p[8] + p[9]) as usize).contains(&id))
            );
        }
    }
    for distance in [24., 32., 48., 78.] {
        arm.locate(&mut world, 0, distance);
        let shadow = arm.fiber_density(&world, true, 1.78, false);
        assert_eq!(shadow.len() / 4, arm.core_blocks.len());
        assert!(
            arm.fiber_density(&world, false, 1.78, false)
                .chunks_exact(4)
                .any(|p| p[3] < 0.)
        );
        if distance >= 48. {
            assert!(arm.placements(&world, true, 1.78).is_empty());
        }
    }
    arm.focus(&mut world, false);
    assert!(arm.fiber_density(&world, false, 1.78, false).is_empty());
    assert!(arm.placements(&world, false, 1.78).is_empty());
    assert!(arm.density().iter().any(|&value| value > 0));
}

#[test]
fn catalog_preserves_element_species_and_chain_across_motion() {
    let pdb = include_str!("../web/structures/1KX5.pdb");
    let mut arm = ChromatinArm::new(pdb).unwrap();
    let original = arm.template();
    let mut seen = [false; 12];
    for (row, line) in original
        .chunks_exact(8)
        .zip(pdb.lines().filter(|l| l.starts_with("ATOM  ")))
    {
        let chain = (line.as_bytes()[21] - b'A') as usize;
        assert_eq!(row[6], chain as f32);
        assert_eq!(row[5], [3., 4., 1., 2., 3., 4., 1., 2., 0., 0.][chain]);
        assert_eq!(
            row[4],
            match line[76..78].trim() {
                "C" => 6.,
                "N" => 7.,
                "O" => 8.,
                "P" => 15.,
                "S" => 16.,
                _ => panic!(),
            }
        );
        seen[chain] = true;
    }
    for row in original.chunks_exact(8).skip(13607) {
        assert_eq!(row[5], 0.);
        assert!(row[6] == 10. || row[6] == 11.);
        seen[row[6] as usize] = true;
    }
    assert!(seen.into_iter().all(|v| v));
    let mut world = Explorer::new();
    arm.focus(&mut world, true);
    arm.advance_thermal(&world, 0.05, 310.);
    assert_eq!(arm.template(), original);
    let blocks = arm.placements(&world, true, 1.78);
    assert!(!blocks.is_empty() && arm.displacement(0) > 0.);
    assert!(
        blocks
            .chunks_exact(12)
            .all(|b| b[11] == arm.displacement(0))
    );
}

#[test]
fn fog_preserves_the_curved_linker_across_the_former_distance_cutoff() {
    let mut arm = ChromatinArm::new(include_str!("../web/structures/1KX5.pdb")).unwrap();
    let mut world = Explorer::new();
    arm.locate_linker(&mut world, 0);
    arm.advance_thermal(&world, 0.05, 310.);
    let core = arm.motion.pose(&arm.cores, arm.focus);
    let axis = (core.next - core.exit).normalize();
    let mut expected = Vec::new();
    arm.linkers
        .density_samples(&arm.cores, &arm.motion, arm.focus, |p, w| {
            expected.push([p.x, p.y, p.z, -w])
        });
    assert!(
        expected
            .iter()
            .any(|p| (Vec3::from_slice(p) - core.exit).cross(axis).length() > 1.)
    );
    let count = arm.linkers.frames(&arm.cores, &arm.motion, arm.focus).len() - 2;
    let mass = expected.iter().map(|p| -p[3]).sum::<f32>() * BLOCK_SIZE as f32;
    assert!((mass - (arm.linkers.template.ends[count - 1] - 13607 + 6) as f32).abs() < 0.002);
    for distance in [70., 46.01, 45.99, 34., 28., 46.01] {
        world.camera.position = core.exit + Vec3::Z * distance;
        world.camera.pivot = core.exit;
        world.camera.face_origin();
        let samples = arm.fiber_density(&world, false, 1.78, false);
        for point in &expected {
            assert!(
                samples.chunks_exact(4).any(|p| p == point),
                "missing sample at {distance} nm"
            );
        }
    }
}

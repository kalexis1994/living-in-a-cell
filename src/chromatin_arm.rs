//! Illustrative folded path, not an inferred chromosome conformation.
use crate::{Explorer, morphology::Variation};
use glam::{Quat, Vec3, vec3};
use wasm_bindgen::prelude::*;

struct Core {
    center: Vec3,
    rotation: Quat,
    exit: Vec3,
    next: Vec3,
}
#[wasm_bindgen]
pub struct ChromatinArm {
    cores: Vec<Core>,
    atoms: Vec<f32>,
    core_radius: f32,
    core_blocks: Vec<AtomBlock>,
    linker_blocks: Vec<AtomBlock>,
    linker_ends: Vec<usize>,
    labels: Vec<String>,
    focus: usize,
}

fn sphere(rows: &mut Vec<f32>, point: Vec3, radius: f32, color: Vec3) {
    rows.extend(point.to_array());
    rows.push(radius);
    rows.extend(color.to_array());
    rows.push(0.);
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

#[wasm_bindgen]
impl ChromatinArm {
    #[wasm_bindgen(constructor)]
    pub fn new(pdb: &str) -> Result<Self, String> {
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
                    .map_err(|_| "Coordenada inválida")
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
            let (r, color) = match line[76..78].trim() {
                "C" => (
                    0.17,
                    if dna {
                        vec3(0.36, 0.76, 0.91)
                    } else {
                        vec3(0.89, 0.67, 0.44)
                    },
                ),
                "O" => (0.152, vec3(0.95, 0.23, 0.20)),
                "N" => (0.155, vec3(0.21, 0.44, 0.98)),
                "P" => (0.18, vec3(1., 0.57, 0.09)),
                "S" => (0.18, vec3(1., 0.87, 0.18)),
                _ => return Err("Elemento inesperado".into()),
            };
            sphere(&mut atoms, point, r, color);
            labels.push(format!(
                "{} · {} {} · {} · serie {}",
                chain,
                line[17..20].trim(),
                line[22..26].trim(),
                line[12..16].trim(),
                line[6..11].trim()
            ));
        }
        if sugars.iter().any(|row| row.len() != 147) || labels.len() != 13607 {
            return Err("Se esperaba 1KX5".into());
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
        let mut points = folded_path(17);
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
        let exposed = (1..=132).map(|i| {
            let d = i as f32 * length / 133.;
            let j = arc.partition_point(|v| v.0 < d);
            let (a, p) = arc[j - 1];
            let (b, q) = arc[j];
            p.lerp(q, (d - a) / (b - a))
        });
        points.splice(anchor + 1..anchor + 1, exposed);
        let focus = anchor + 66;
        let mut rng = Variation(19);
        let mut cores: Vec<Core> = Vec::new();
        for (i, &center) in points.iter().enumerate() {
            let tangent =
                (points[(i + 1).min(points.len() - 1)] - points[i.saturating_sub(1)]).normalize();
            let rotation = Quat::from_rotation_arc(Vec3::X, tangent)
                * Quat::from_rotation_x(rng.between(-0.65, 0.65));
            if let Some(previous) = cores.last_mut() {
                previous.next = center + rotation * path[0];
            }
            let exit = center + rotation * path[146];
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
        let max_pairs = cores
            .iter()
            .map(|core| linker_pairs(core.exit.distance(core.next)))
            .max()
            .unwrap_or(0);
        let first_linker = labels.len();
        let linker_ends = append_linker(&mut atoms, &mut labels, max_pairs)?;
        let linker_blocks = atom_blocks(&atoms[first_linker * 8..], first_linker);
        Ok(Self {
            cores,
            atoms,
            core_radius,
            core_blocks,
            linker_blocks,
            linker_ends,
            labels,
            focus,
        })
    }
    pub fn locate(&self, world: &mut Explorer, offset: i32, distance: f32) {
        let index = (self.focus as i32 + offset.clamp(-100, 100)) as usize;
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
    pub fn focus_index(&self) -> usize {
        self.focus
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
            world.camera.position = vec3(-1000., 0., 800.);
            world.camera.face_origin();
        }
    }
    pub fn fog_horizon(&self) -> f32 {
        32.
    }

    /// Trilinear splats of core centers, 16 nm cells. Only optical density
    /// survives at long range. The molecule catalog is never sampled there.
    pub fn density(&self) -> Vec<u8> {
        let mut voxels = vec![0f32; 64 * 128 * 80];
        for core in &self.cores {
            let grid = core.center / 16. + vec3(31.5, 63.5, 31.5);
            let origin = grid.floor().as_uvec3();
            let weight = grid.fract();
            for mask in 0..8 {
                let offset = glam::uvec3(mask & 1, (mask >> 1) & 1, (mask >> 2) & 1);
                let cell = origin + offset;
                let factor = Vec3::ONE - (weight - offset.as_vec3()).abs();
                voxels[((cell.z * 128 + cell.y) * 64 + cell.x) as usize] +=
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
        for (index, core) in self.cores.iter().enumerate() {
            if isolated && index != self.focus {
                continue;
            }
            if !visible(
                core.center,
                (self.core_radius + 2.).max(core.next.distance(core.center) + 2.),
            ) {
                continue;
            }
            let mut submit = |blocks: &[AtomBlock], origin: Vec3, rotation: Quat, end: usize| {
                for block in blocks {
                    if block.first >= end {
                        break;
                    }
                    let center = origin + rotation * block.center;
                    if !visible(center, block.radius) {
                        continue;
                    }
                    if density {
                        let linker = block.first >= 13607;
                        if dna_only && !linker && block.first >= 6021 {
                            continue;
                        }
                        let weight = block.count.min(end - block.first) as f32 / BLOCK_SIZE as f32;
                        output.extend(center.to_array());
                        output.push(if linker { -weight } else { weight });
                        continue;
                    }
                    output.extend(origin.to_array());
                    output.push(index as f32);
                    output.extend(rotation.to_array());
                    output.extend([
                        block.first as f32,
                        block.count.min(end - block.first) as f32,
                    ]);
                }
            };
            if visible(core.center, self.core_radius) {
                submit(&self.core_blocks, core.center, core.rotation, usize::MAX);
            }
            if isolated {
                continue;
            }
            let axis = core.next - core.exit;
            let length = axis.length();
            let pairs = linker_pairs(length);
            if pairs > 0 && visible(core.exit + axis * 0.5, length * 0.5 + 2.) {
                let unit = axis / length;
                let rotation = Quat::from_rotation_arc(Vec3::Z, unit);
                let margin = 0.5 * (length - (pairs - 1) as f32 * crate::helix::RISE);
                submit(
                    &self.linker_blocks,
                    core.exit + margin * unit,
                    rotation,
                    self.linker_ends[pairs - 1],
                );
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

fn linker_pairs(length: f32) -> usize {
    ((length / crate::helix::RISE).round() as usize).saturating_sub(1)
}

// Straight, illustrative B-DNA segments. Preserve the rise and atom radii;
// split the residual distance evenly between the two ends.
fn append_linker(
    data: &mut Vec<f32>,
    labels: &mut Vec<String>,
    pairs: usize,
) -> Result<Vec<usize>, String> {
    use crate::{chemistry::Element, helix};
    let duplex = helix::build()?;
    let mut ends = Vec::new();
    for index in 0..pairs {
        let pair = &duplex.pairs[12 + index % 12];
        let rotation = Quat::from_rotation_z(index as f32 * helix::TWIST);
        for strand in &pair.strands {
            for atom in &duplex.atoms[strand.clone()] {
                let position = Vec3::Z * (index as f32 * helix::RISE) + rotation * atom.position;
                let tint = if atom.element == Element::Carbon {
                    vec3(0.36, 0.76, 0.91)
                } else {
                    Vec3::from_array(crate::dna_structure::palette(atom.element))
                };
                sphere(data, position, atom.element.radius_nm(), tint);
                labels.push(format!(
                    "ADN de enlace generado · par {} · cadena {} · {}",
                    index + 1,
                    atom.residue.chain,
                    atom.name
                ));
            }
        }
        ends.push(labels.len());
    }
    Ok(ends)
}

#[test]
fn reference_and_fold_are_stable() {
    let arm = ChromatinArm::new(include_str!("../web/structures/1KX5.pdb")).unwrap();
    assert!(arm.count() > 40000);
    assert_eq!(arm.atoms.len(), arm.labels.len() * 8);
    assert!(arm.labels.len() < 32768 && arm.labels.len() > 13607);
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
        assert!(isolated.chunks_exact(10).all(|p| p[8] + p[9] <= 13607.));
        if distance <= 24. {
            assert_eq!(
                isolated
                    .chunks_exact(10)
                    .map(|p| p[9] as usize)
                    .sum::<usize>(),
                13607
            );
        }
        assert!(
            arm.placements(&world, false, 1.78)
                .chunks_exact(10)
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
                    .chunks_exact(10)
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

use glam::Vec3;
use wasm_bindgen::prelude::*;

type Sphere = [f32; 8];
pub const COUNTS: [[usize; 2]; 4] = [[486, 80], [128, 16], [32, 4], [8, 1]];

// Split along the longest axis. Store each fixed surface only once.
fn cluster(atoms: &mut [Sphere], level: usize, rows: &mut [Vec<f32>; 4]) {
    let mut sphere = atoms[0];
    if level > 0 {
        sphere = [0.; 8];
        for atom in atoms.iter() {
            for index in 0..7 {
                sphere[index] += if index == 3 {
                    atom[index].powi(3)
                } else {
                    atom[index]
                };
            }
        }
        for (index, value) in sphere[..7].iter_mut().enumerate() {
            if index == 3 {
                *value = value.cbrt();
            } else {
                *value /= atoms.len() as f32;
            }
        }
        // Keep visual aggregates inside the same conservative culling bound.
        sphere[3] =
            sphere[3].min(super::procedural_grid::BOUND - Vec3::from_slice(&sphere).length());
    }
    rows[level].extend(sphere);

    if level > 0 {
        let children = if level == 1 { atoms.len() } else { 4 };
        partition(atoms, level - 1, children, rows);
    }
}
fn partition(atoms: &mut [Sphere], level: usize, groups: usize, rows: &mut [Vec<f32>; 4]) {
    if groups == 1 {
        return cluster(atoms, level, rows);
    }
    let mut minimum = Vec3::splat(f32::INFINITY);
    let mut maximum = -minimum;
    for atom in atoms.iter() {
        let point = Vec3::from_slice(atom);
        minimum = minimum.min(point);
        maximum = maximum.max(point);
    }
    let axis = (maximum - minimum).max_position();
    atoms.sort_by(|a, b| a[axis].total_cmp(&b[axis]));
    let left_groups = groups / 2;
    let (left, right) = atoms.split_at_mut(atoms.len() * left_groups / groups);
    partition(left, level, left_groups, rows);
    partition(right, level, groups - left_groups, rows);
}

#[wasm_bindgen]
pub fn detail_catalog(template: &[f32]) -> Vec<f32> {
    assert_eq!(template.len(), 566 * 8);
    let mut atoms: Vec<Sphere> = template
        .chunks_exact(8)
        .map(|row| row.try_into().unwrap())
        .collect();
    let mut rows = Default::default();
    let (dna, water) = atoms.split_at_mut(COUNTS[0][0]);
    partition(dna, 3, COUNTS[3][0], &mut rows);
    partition(water, 3, COUNTS[3][1], &mut rows);
    rows.into_iter().flatten().collect()
}

#[test]
fn fixed_surfaces_preserve_the_original_atoms_and_bounds() {
    let template = crate::dna_structure::DnaStructure::load_fixture(include_str!(
        "../web/structures/1BNA.pdb"
    ))
    .unwrap();
    let catalog = detail_catalog(&template);
    let mut remaining = &catalog[..];
    for (level, counts) in COUNTS.iter().enumerate() {
        let (current, next) = remaining.split_at(counts.iter().sum::<usize>() * 8);
        for row in current.chunks_exact(8) {
            assert!(row[3] > 0. && Vec3::from_slice(row).length() + row[3] <= 3.30001);
            if level == 0 {
                assert!(template.chunks_exact(8).any(|atom| atom == &row[..8]));
            }
        }
        remaining = next;
    }
    assert!(remaining.is_empty());
}

//! Shared rigid poses for both the atom and the nucleotide renderers.
use crate::{
    Explorer,
    chemistry::Base,
    dna_structure::{DnaStructure, palette},
    molecular_field,
};
use glam::{Quat, Vec3};
use wasm_bindgen::prelude::*;

const SIDE: usize = 72;
const BOUND: f32 = 1.05;
const BLEND_NM: f32 = 0.018;

struct Residue {
    pair: usize,
    side: usize,
    first: usize,
}
struct Template {
    base: Base,
    spheres: Vec<f32>,
    copies: Vec<Residue>,
}
fn strand_rotation(side: usize) -> Quat {
    if side == 0 {
        Quat::IDENTITY
    } else {
        Quat::from_xyzw(1., 0., 0., 0.)
    }
}

#[wasm_bindgen]
pub struct NucleotideScene {
    dna: DnaStructure,
    templates: Vec<Template>,
}

#[wasm_bindgen]
impl NucleotideScene {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<Self, String> {
        let dna = DnaStructure::extended()?;
        let motion = dna.motion.as_ref().unwrap();
        let mut templates: Vec<Template> = Vec::new();
        for (pair, entry) in motion.pairs.iter().enumerate() {
            for (side, range) in entry.strands.iter().enumerate() {
                let base = entry.bases[side];
                let copy = Residue {
                    pair,
                    side,
                    first: range.start,
                };
                // The two 5' termini lack the phosphate and need distinct fields.
                if let Some(template) = templates
                    .iter_mut()
                    .find(|t| t.base == base && t.spheres.len() == 8 * range.len())
                {
                    template.copies.push(copy);
                    continue;
                }
                let center = motion.local[range.clone()].iter().sum::<Vec3>() / range.len() as f32;
                let mut spheres = Vec::new();
                for (local, index) in range.clone().enumerate() {
                    let atom = &dna.atoms[index];
                    let position = strand_rotation(side) * (motion.local[index] - center);
                    if position.length() + atom.element.radius_nm() + 0.05 >= BOUND {
                        return Err("Plantilla fuera del campo del nucleótido".into());
                    }
                    spheres.extend(position.to_array());
                    spheres.push(atom.element.radius_nm());
                    spheres.extend(palette(atom.element));
                    spheres.push((local + 1) as f32);
                }
                templates.push(Template {
                    base,
                    spheres,
                    copies: vec![copy],
                });
            }
        }
        Ok(Self { dna, templates })
    }
    pub fn side(&self) -> usize {
        SIDE
    }
    pub fn bound(&self) -> f32 {
        BOUND
    }
    pub fn groups(&self) -> usize {
        self.templates.len()
    }
    pub fn template(&self, index: usize) -> Vec<f32> {
        self.templates[index].spheres.clone()
    }
    pub fn copies(&self, index: usize) -> usize {
        self.templates[index].copies.len()
    }
    pub fn tick(&mut self, seconds: f32, site: usize, drive: bool, world: &Explorer) {
        self.dna.tick(seconds, site, drive, world);
    }
    pub fn twist(&self, site: usize) -> f32 {
        self.dna.step_degrees(site)
    }
    pub fn suspended(&self) -> bool {
        self.dna.suspended()
    }
    pub fn describe(&self, key: usize) -> Result<String, String> {
        let first = key / 1024;
        let offset = key % 1024;
        if offset == 0 {
            return Err("Selección vacía".into());
        }
        self.dna.describe(first + offset - 1)
    }
    pub fn poses(&self, world: &Explorer) -> Vec<f32> {
        let motion = self.dna.motion.as_ref().unwrap();
        let mut result = Vec::with_capacity(motion.pairs.len() * 16);
        for template in &self.templates {
            let anchor = Vec3::from_slice(&template.spheres);
            for copy in &template.copies {
                let rotation = motion.pair_rotation(copy.pair) * strand_rotation(copy.side);
                // The simulated anchor includes backbone constraint corrections.
                let center =
                    self.dna.atoms[copy.first].position - rotation * anchor - world.camera.position;
                result.extend(center.to_array());
                result.push(copy.first as f32);
                result.extend(rotation.to_array());
            }
        }
        result
    }
}

pub fn bake_templates() -> Result<Vec<u8>, String> {
    let scene = NucleotideScene::new()?;
    Ok(scene
        .templates
        .iter()
        .flat_map(|t| molecular_field::bake(&t.spheres, SIDE, BOUND, BLEND_NM))
        .collect())
}

#[test]
fn both_renderers_match_every_atom_through_opening_and_release() {
    let mut scene = NucleotideScene::new().unwrap();
    let mut world = Explorer::new();
    world.frame_dna(7., false);
    let rest = scene.poses(&world);
    assert_eq!(rest.len(), 200 * 8);
    for frame in 0..240 {
        scene.tick(1. / 60., 49, frame < 90, &world);
        if frame == 75 {
            assert!(scene.twist(49) < 34. && scene.poses(&world) != rest);
        }
        if frame % 20 != 0 {
            continue;
        }
        let poses = scene.poses(&world);
        let mut rows = poses.chunks_exact(8);
        let mut verified = 0;
        for template in &scene.templates {
            for copy in &template.copies {
                let row = rows.next().unwrap();
                let rotation = Quat::from_slice(&row[4..]);
                for atom in template.spheres.chunks_exact(8) {
                    let point = Vec3::from_slice(row)
                        + world.camera.position
                        + rotation * Vec3::from_slice(atom);
                    let key = 1024 * row[3] as usize + atom[7] as usize;
                    let index = copy.first + atom[7] as usize - 1;
                    assert_eq!(scene.describe(key), scene.dna.describe(index));
                    assert!(point.distance(scene.dna.atoms[index].position) < 0.00001);
                    verified += 1;
                }
            }
        }
        assert_eq!(verified, scene.dna.atoms.len());
    }
    assert!((scene.twist(49) - 360. / 10.5).abs() < 0.01);
}

use crate::chemistry::*;
use glam::{Quat, Vec3};
use std::collections::BTreeMap;
use std::ops::Range;

pub const RISE: f32 = 0.34;
pub const TWIST: f32 = std::f32::consts::TAU / 10.5;
pub const PAIRS: usize = 100;
pub const TILT: f32 = 0.235;
pub fn axis() -> Vec3 {
    Quat::from_rotation_z(TILT) * Vec3::X
}
pub fn frame() -> Quat {
    Quat::from_rotation_z(TILT) * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)
}
pub fn center(index: usize) -> Vec3 {
    axis() * ((index as f32 - (PAIRS - 1) as f32 * 0.5) * RISE)
}

pub struct BasePair {
    pub strands: [Range<usize>; 2],
    pub bases: [Base; 2],
}
pub struct Duplex {
    pub atoms: Vec<Atom>,
    pub strands: BTreeMap<char, Strand>,
    pub pairs: Vec<BasePair>,
}
pub fn build() -> Result<Duplex, String> {
    let (templates, source) =
        crate::pdb_reader::read_dna(include_str!("../web/structures/nucleotide_templates.pdb"))?;
    let motif = b"CGCGAATTCGCG";
    let mut atoms = Vec::new();
    let mut strands = BTreeMap::<char, Strand>::new();
    let mut pairs = Vec::new();
    use Base::*;
    for index in 0..PAIRS {
        let bases = match motif[index % motif.len()] {
            b'A' => [Adenine, Thymine],
            b'T' => [Thymine, Adenine],
            b'C' => [Cytosine, Guanine],
            _ => [Guanine, Cytosine],
        };
        let ranges = std::array::from_fn(|side| {
            let start = atoms.len();
            let base = bases[side];
            let chain = ['A', 'B'][side];
            let number = if side == 0 { index + 1 } else { PAIRS - index } as u32;
            let mut groups = BTreeMap::<Group, Vec<u32>>::new();
            for template in &templates {
                if source[&'A'].nucleotides[&template.residue.number].base != base
                    || (number == 1 && template.group == Group::Phosphate)
                {
                    continue;
                }
                let mut atom = template.clone();
                atom.serial = (atoms.len() + 1) as u32;
                atom.residue = ResidueId { chain, number };
                if side == 1 {
                    atom.position *= Vec3::new(1., -1., -1.);
                }
                groups.entry(atom.group).or_default().push(atom.serial);
                atoms.push(atom);
            }
            strands
                .entry(chain)
                .or_default()
                .nucleotides
                .insert(number, Nucleotide { base, groups });
            start..atoms.len()
        });
        pairs.push(BasePair {
            strands: ranges,
            bases,
        });
    }
    Ok(Duplex {
        atoms,
        strands,
        pairs,
    })
}

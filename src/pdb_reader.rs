use crate::chemistry::*;
use glam::vec3;
use std::collections::BTreeMap;

const ANGSTROM_IN_NM: f32 = 0.1;

fn read_record(record: &str) -> Result<(Atom, Base), String> {
    let field = |start, end| {
        record
            .get(start..end)
            .map(str::trim)
            .ok_or("Incomplete ATOM record")
    };
    let coordinate = |start| {
        field(start, start + 8)?
            .parse::<f32>()
            .map_err(|_| "Invalid coordinate")
    };
    let position = vec3(coordinate(30)?, coordinate(38)?, coordinate(46)?) * ANGSTROM_IN_NM;
    if !position.is_finite() {
        return Err("Non-finite coordinate".into());
    }
    let element = match field(76, 78)? {
        "C" => Element::Carbon,
        "O" => Element::Oxygen,
        "N" => Element::Nitrogen,
        "P" => Element::Phosphorus,
        other => return Err(format!("Unexpected element: {other}")),
    };
    let base = match field(17, 20)? {
        "DA" => Base::Adenine,
        "DC" => Base::Cytosine,
        "DG" => Base::Guanine,
        "DT" => Base::Thymine,
        other => return Err(format!("Unexpected residue: {other}")),
    };
    let residue = ResidueId {
        chain: field(21, 22)?.chars().next().ok_or("Missing chain")?,
        number: field(22, 26)?
            .parse()
            .map_err(|_| "Invalid residue number")?,
    };
    let name = field(12, 16)?.to_owned();
    // PDB naming convention: bridging O3' and O5' belong to the sugar here.
    let group = match name.as_str() {
        "P" | "OP1" | "OP2" | "OP3" => Group::Phosphate,
        sugar if sugar.ends_with('\'') => Group::Deoxyribose,
        _ => Group::Base,
    };
    let serial = field(6, 11)?
        .parse()
        .map_err(|_| "Invalid atom identifier")?;
    Ok((
        Atom {
            serial,
            name,
            position,
            element,
            residue,
            group,
        },
        base,
    ))
}

pub fn read_dna(pdb: &str) -> Result<(Vec<Atom>, BTreeMap<char, Strand>), String> {
    let mut atoms = Vec::new();
    let mut strands = BTreeMap::<char, Strand>::new();
    let mut serials = std::collections::HashSet::new();
    for line in pdb.lines().filter(|line| line.starts_with("ATOM  ")) {
        let (atom, base) = read_record(line)?;
        if !serials.insert(atom.serial) {
            return Err("Duplicate atom identifier".into());
        }
        let strand = strands.entry(atom.residue.chain).or_default();
        let nucleotide = strand
            .nucleotides
            .entry(atom.residue.number)
            .or_insert_with(|| Nucleotide {
                base,
                groups: BTreeMap::new(),
            });
        if nucleotide.base != base {
            return Err("Incompatible bases in one residue".into());
        }
        nucleotide
            .groups
            .entry(atom.group)
            .or_default()
            .push(atom.serial);
        atoms.push(atom);
    }
    if atoms.is_empty() {
        return Err("File contains no DNA atoms".into());
    }
    Ok((atoms, strands))
}

//! CCD heavy-atom connectivity keyed by source atom IDs, independent of draw order.
use crate::chemistry::Base;
use std::{collections::HashMap, sync::OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BondOrder {
    Single = 1,
    Double = 2,
    Triple = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BondKind {
    pub order: BondOrder,
    pub aromatic: bool,
}

impl BondKind {
    pub const SINGLE: Self = Self {
        order: BondOrder::Single,
        aromatic: false,
    };

    // Stream an aromatic class while retaining the formal order in the topology.
    pub fn surface_class(self) -> f32 {
        if self.aromatic {
            4.
        } else {
            self.order as u8 as f32
        }
    }
}

pub type Bonds = Vec<(usize, usize, BondKind)>;
type Dictionary = HashMap<&'static str, Vec<(&'static str, &'static str, BondKind)>>;

fn dictionary() -> &'static Dictionary {
    static COMPONENTS: OnceLock<Dictionary> = OnceLock::new();
    COMPONENTS.get_or_init(|| {
        let mut components = Dictionary::new();
        for line in include_str!("ccd_bonds.txt").lines() {
            let mut fields = line.split_ascii_whitespace();
            let component = fields.next().unwrap();
            let first = fields.next().unwrap();
            let second = fields.next().unwrap();
            let order = match fields.next() {
                Some("SING") => BondOrder::Single,
                Some("DOUB") => BondOrder::Double,
                Some("TRIP") => BondOrder::Triple,
                _ => panic!("Unknown CCD order in {line}"),
            };
            let aromatic = match fields.next() {
                Some("Y") => true,
                Some("N") => false,
                _ => panic!("Invalid CCD aromatic flag in {line}"),
            };
            components.entry(component).or_default().push((
                first,
                second,
                BondKind { order, aromatic },
            ));
        }
        components
    })
}

pub fn connect_component(component: &str, ids: &HashMap<&str, usize>, edges: &mut Bonds) {
    if let Some(bonds) = dictionary().get(component) {
        for &(first, second, kind) in bonds {
            if let (Some(&a), Some(&b)) = (ids.get(first), ids.get(second)) {
                edges.push((a, b, kind));
            }
        }
    }
}

pub fn nucleotide(base: Base, ids: &HashMap<&str, usize>, edges: &mut Bonds) {
    let name = match base {
        Base::Adenine => "DA",
        Base::Cytosine => "DC",
        Base::Guanine => "DG",
        Base::Thymine => "DT",
    };
    connect_component(name, ids, edges);
}

pub fn pdb_bonds<'a>(records: impl Iterator<Item = &'a str>) -> Bonds {
    let rows = records.collect::<Vec<_>>();
    let mut edges = Bonds::new();
    let mut previous = None;
    let mut start = 0;
    for group in rows.chunk_by(|a, b| a[21..27] == b[21..27]) {
        let row = group[0];
        let chain = &row[21..22];
        let residue = row[22..26].trim().parse::<i32>().ok();
        let ids: HashMap<_, _> = group
            .iter()
            .enumerate()
            .map(|(i, s)| (s[12..16].trim(), start + i))
            .collect();
        let name = row[17..20].trim();
        let dna = matches!(name, "DA" | "DT" | "DC" | "DG");
        let (entry, exit) = if dna { ("P", "O3'") } else { ("N", "C") };
        if let Some((prior_chain, number, atom)) = previous
            && chain == prior_chain
            && Some(number + 1) == residue
            && let Some(&next) = ids.get(entry)
        {
            edges.push((atom, next, BondKind::SINGLE));
        }
        connect_component(name, &ids, &mut edges);
        previous = residue
            .zip(ids.get(exit))
            .map(|(number, &atom)| (chain, number, atom));
        start += group.len();
    }
    edges
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aromatic_class_preserves_ccd_formal_orders() {
        assert_eq!(dictionary().len(), 26);
        let mut edges = Bonds::new();
        let ids = HashMap::from([("N9", 9), ("C8", 8), ("N7", 7), ("C1'", 1)]);
        nucleotide(Base::Adenine, &ids, &mut edges);
        assert_eq!(edges.len(), 3);
        let kind = |a, b| edges.iter().find(|&&(i, j, _)| (i, j) == (a, b)).unwrap().2;
        assert_eq!(kind(1, 9), BondKind::SINGLE);
        assert_eq!(kind(9, 8).order, BondOrder::Single);
        assert_eq!(kind(8, 7).order, BondOrder::Double);
        assert_eq!(kind(9, 8).surface_class(), 4.);
        assert_eq!(kind(8, 7).surface_class(), 4.);
    }

    #[test]
    fn carbonyls_and_polymer_links_have_distinct_classes() {
        let mut edges = Bonds::new();
        connect_component(
            "ALA",
            &HashMap::from([("C", 1), ("O", 2), ("N", 3)]),
            &mut edges,
        );
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].2.surface_class(), 2.);
        assert_eq!(BondKind::SINGLE.surface_class(), 1.);
        assert_eq!(
            BondKind {
                order: BondOrder::Triple,
                aromatic: false
            }
            .surface_class(),
            3.
        );
    }
}

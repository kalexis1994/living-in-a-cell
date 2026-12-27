//! Heavy-atom connectivity for the three embedded membrane templates.
//! Indices refer to local template sites, never to a visible draw list.
use super::{Segment, templates::Site};
use std::collections::HashMap;

pub use crate::covalent_topology::Bonds;
use crate::covalent_topology::connect_component;

pub fn dppc_site(segment: Segment, index: u8) -> usize {
    let start = match segment {
        Segment::Head => 0,
        Segment::Glycerol => 11,
        Segment::Tail(chain) => 14 + 18 * usize::from(chain),
    };
    start + usize::from(index)
}

pub fn dppc() -> Bonds {
    // PCF site names in generator order. CCD numbering jumps after C30.
    let sites = [
        "P", "O12", "O14", "O11", "O13", "C11", "C12", "N", "C13", "C14", "C15", "C1", "C2", "C3",
        "O21", "O22", "C21", "C22", "C23", "C24", "C25", "C26", "C27", "C28", "C29", "C30", "C47",
        "C48", "C49", "C50", "C51", "C52", "O31", "O32", "C31", "C32", "C33", "C34", "C35", "C36",
        "C37", "C38", "C39", "C40", "C41", "C42", "C43", "C44", "C45", "C46",
    ];
    let ids = sites
        .into_iter()
        .enumerate()
        .map(|(i, name)| (name, i))
        .collect();
    let mut edges = Bonds::new();
    connect_component("PCF", &ids, &mut edges);
    edges
}

pub fn cholesterol(sites: &[Site]) -> Bonds {
    // CCD CLR carbon numbers. The hydroxyl oxygen is O1.
    let ids: HashMap<_, _> = sites
        .iter()
        .enumerate()
        .map(|(i, s)| (s.record.split_ascii_whitespace().nth(1).unwrap(), i))
        .collect();
    let mut edges = Bonds::new();
    connect_component("CLR", &ids, &mut edges);
    edges
}

pub fn glycophorin(sites: &[Site]) -> Bonds {
    crate::covalent_topology::pdb_bonds(sites.iter().map(|site| site.record))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plasma_membrane::templates;
    #[test]
    fn pcf_double_bonds_match_phosphate_and_both_carbonyls() {
        let mut doubles = dppc()
            .into_iter()
            .filter(|edge| edge.2.surface_class() == 2.)
            .map(|(a, b, _)| (a.min(b), a.max(b)))
            .collect::<Vec<_>>();
        doubles.sort_unstable();
        assert_eq!(doubles, [(0, 1), (15, 16), (33, 34)]);
    }

    #[test]
    fn bonds_cover_each_site_without_crossing_chains() {
        let protein = templates::glycophorin();
        let sterol = templates::cholesterol();
        for (sites, edges) in [
            (&protein, glycophorin(&protein)),
            (&sterol, cholesterol(&sterol)),
        ] {
            let mut counts = vec![0; sites.len()];
            for (a, b, _) in edges {
                assert_eq!(sites[a].chain, sites[b].chain);
                let length = sites[a].position.distance(sites[b].position);
                assert!((0.1..0.2).contains(&length), "{a} {b} {length}");
                counts[a] += 1;
                counts[b] += 1;
            }
            assert!(counts.iter().all(|n| (1..=4).contains(n)));
        }
        assert_eq!(cholesterol(&sterol).len(), 31);
        assert_eq!(dppc().len(), 49);
    }
}

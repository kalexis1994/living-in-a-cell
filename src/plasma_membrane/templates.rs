//! Heavy-atom templates in a local frame with +Z toward the extracellular side.
use super::{Element, Lipid};
use glam::{Mat3, Vec3, vec3};

pub(super) struct Site {
    pub position: Vec3,
    pub element: Element,
    // Original ATOM or CCD row, including the deposited atom and residue IDs.
    pub record: &'static str,
    pub chain: Option<char>,
    pub density_anchor: bool,
}

fn element(symbol: &str) -> Element {
    match symbol.trim() {
        "C" => Element::Carbon,
        "O" => Element::Oxygen,
        "N" => Element::Nitrogen,
        "S" => Element::Sulfur,
        _ => panic!("Invalid element in embedded membrane structure"),
    }
}

fn nm(field: &str) -> f32 {
    field
        .trim()
        .parse::<f32>()
        .expect("Invalid embedded coordinate")
        * 0.1
}

pub(super) fn glycophorin() -> Vec<Site> {
    include_str!("../../web/structures/1AFO_opm.pdb")
        .lines()
        .map(|record| Site {
            position: vec3(
                nm(&record[30..38]),
                nm(&record[38..46]),
                nm(&record[46..54]),
            ),
            element: element(&record[76..78]),
            chain: Some(record.as_bytes()[21] as char),
            density_anchor: &record[12..16] == " CA ",
            record,
        })
        .collect()
}

pub(super) fn cholesterol() -> Vec<Site> {
    let mut sites: Vec<_> = include_str!("../../web/structures/CLR_atoms.txt")
        .lines()
        .map(|record| {
            let fields: Vec<_> = record.split_ascii_whitespace().collect();
            Site {
                position: vec3(nm(fields[15]), nm(fields[16]), nm(fields[17])),
                element: element(fields[3]),
                chain: None,
                density_anchor: matches!(fields[1], "C3" | "C17" | "C25"),
                record,
            }
        })
        .collect();
    debug_assert!(sites.iter().all(|site| site.record.starts_with("CLR ")));
    let center = sites.iter().map(|s| s.position).sum::<Vec3>() / sites.len() as f32;
    let oxygen = sites
        .iter()
        .find(|s| s.element == Element::Oxygen)
        .unwrap()
        .position;
    // Rigid rotation of the ideal coordinates. The hydroxyl faces the heads.
    for site in &mut sites {
        let p = site.position;
        site.position = vec3(p.y - center.y, center.z - p.z, 1.97 - (p.x - oxygen.x));
    }
    sites
}

impl Lipid {
    pub(super) fn sterol_frame(&self, time: f32) -> (Vec3, Mat3) {
        let (center, up) = self.frame(time);
        (
            center,
            Mat3::from_cols(self.tangent, up.cross(self.tangent), up),
        )
    }
}

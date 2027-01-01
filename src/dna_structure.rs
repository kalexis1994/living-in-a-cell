use crate::{chemistry::*, duplex_motion::DuplexMotion, spatial_segment::SpatialSegment};
use glam::{Quat, Vec3};
use wasm_bindgen::prelude::*;
const NEIGHBORS: usize = 24;
pub(crate) fn palette(element: Element) -> [f32; 3] {
    match element {
        Element::Carbon => [0.56, 0.61, 0.68],
        Element::Oxygen => [0.98, 0.21, 0.18],
        Element::Nitrogen => [0.20, 0.45, 1.0],
        Element::Phosphorus => [1., 0.57, 0.09],
        Element::Iron => [0.91, 0.39, 0.13],
        Element::Sulfur => [1., 0.87, 0.18],
    }
}
#[wasm_bindgen]
pub struct DnaStructure {
    pub(crate) atoms: Vec<Atom>,
    pub(crate) motion: Option<DuplexMotion>,
    segments: Vec<SpatialSegment>,
    strands: std::collections::BTreeMap<char, Strand>,
}

#[wasm_bindgen]
impl DnaStructure {
    #[wasm_bindgen(constructor)]
    pub fn new(pdb: &str) -> Result<Self, String> {
        let (mut atoms, strands) = crate::pdb_reader::read_dna(pdb)?;
        let centroid = atoms.iter().map(|atom| atom.position).sum::<Vec3>() / atoms.len() as f32;
        // Rigid alignment of 1BNA for a broadside view. No deformation.
        let orientation = Quat::from_rotation_z(0.48)
            * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)
            * Quat::from_rotation_x(0.28);
        for atom in &mut atoms {
            atom.position = orientation * (atom.position - centroid);
        }
        let segments = vec![SpatialSegment::new(&atoms, 0..atoms.len())];
        Ok(Self {
            atoms,
            strands,
            segments,
            motion: None,
        })
    }
    // Packed texture rows store local position/radius and tint/PDB serial.
    // Water sites in 1BNA contain only the resolved oxygen.
    pub fn load_fixture(pdb: &str) -> Result<Vec<f32>, String> {
        let (atoms, _) = crate::pdb_reader::read_dna(pdb)?;
        let center = atoms.iter().map(|atom| atom.position).sum::<Vec3>() / atoms.len() as f32;
        let orientation = Quat::from_rotation_z(0.48)
            * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)
            * Quat::from_rotation_x(0.28);
        let mut data = Vec::new();
        for atom in &atoms {
            data.extend((orientation * (atom.position - center)).to_array());
            data.push(atom.element.radius_nm());
            data.extend(palette(atom.element));
            data.push(atom.serial as f32);
        }
        if data.len() != 486 * 8 {
            return Err("Unexpected 1BNA template".into());
        }
        for line in pdb
            .lines()
            .filter(|line| line.starts_with("HETATM") && line.get(17..20) == Some("HOH"))
        {
            let coordinate = |offset| {
                line.get(offset..offset + 8)
                    .and_then(|field| field.trim().parse::<f32>().ok())
                    .ok_or("Invalid water coordinate")
            };
            let position = Vec3::new(coordinate(30)?, coordinate(38)?, coordinate(46)?) * 0.1;
            data.extend((orientation * (position - center)).to_array());
            data.extend([Element::Oxygen.radius_nm(), 0.31, 0.87, 0.96]);
            data.push(
                line[6..11]
                    .trim()
                    .parse::<f32>()
                    .map_err(|_| "Invalid serial")?,
            );
        }
        if data.len() != 566 * 8 {
            return Err("Expected 80 water sites".into());
        }
        Ok(data)
    }
    pub fn extended() -> Result<Self, String> {
        let crate::helix::Duplex {
            mut atoms,
            strands,
            pairs,
        } = crate::helix::build()?;
        let motion = DuplexMotion::new(&mut atoms, pairs);
        let segments = SpatialSegment::partition(&atoms, &motion.pairs);
        Ok(Self {
            atoms,
            strands,
            segments,
            motion: Some(motion),
        })
    }
    pub fn segment_bounds(&self) -> Vec<f32> {
        let mut result = Vec::new();
        for segment in &self.segments {
            result.extend(segment.center.to_array());
            result.extend([
                segment.radius,
                segment.atoms.start as f32,
                segment.atoms.end as f32,
            ]);
        }
        result
    }
    pub fn tick(
        &mut self,
        seconds: f32,
        site: usize,
        drive: bool,
        camera: &crate::Explorer,
    ) -> bool {
        let Some(motion) = &mut self.motion else {
            return false;
        };
        let changed = motion.advance(
            &mut self.atoms,
            seconds,
            site,
            drive,
            camera.camera.position,
        );
        if changed {
            for (index, segment) in self.segments.iter_mut().enumerate() {
                if !motion.updated_segment(index) {
                    continue;
                }
                *segment = SpatialSegment::new(&self.atoms, segment.atoms.clone());
            }
        }
        changed
    }
    // First entry is the starting step. The rest are angular deviations in
    // degrees. Outside this interval the graph is a straight baseline.
    pub fn twist_profile(&self) -> Vec<f32> {
        let Some(motion) = &self.motion else {
            return vec![];
        };
        let Some(range) = &motion.active else {
            return vec![];
        };
        let start = range.start.saturating_sub(1);
        let mut profile = vec![start as f32];
        for left in start..range.end.min(motion.pairs.len() - 1) {
            profile.push((motion.step_angle(left) - crate::helix::TWIST).to_degrees());
        }
        profile
    }
    pub fn step_degrees(&self, index: usize) -> f32 {
        self.motion
            .as_ref()
            .map_or(0., |motion| motion.step_angle(index).to_degrees())
    }
    pub fn active_pairs(&self) -> usize {
        self.motion
            .as_ref()
            .and_then(|motion| motion.active.as_ref())
            .map_or(0, |range| range.len())
    }
    pub fn suspended(&self) -> bool {
        self.motion.as_ref().is_some_and(|motion| motion.suspended)
    }
    pub fn pair_number(&self, index: usize) -> usize {
        let residue = self.atoms[index].residue;
        match residue.chain {
            'A' => residue.number as usize,
            _ => {
                self.strands[&residue.chain]
                    .nucleotides
                    .last_key_value()
                    .unwrap()
                    .0
                    .abs_diff(residue.number) as usize
                    + 1
            }
        }
    }
    pub fn segment_data(&self, index: usize, selection: i32, scope: &str) -> Vec<f32> {
        self.colors(self.segments[index].atoms.clone(), selection, scope)
    }
    pub fn updated_segment(&self, index: usize) -> bool {
        self.motion
            .as_ref()
            .is_some_and(|m| m.updated_segment(index))
    }
    pub fn describe(&self, index: usize) -> Result<String, String> {
        let atom = self.atoms.get(index).ok_or("Unknown atom")?;
        let residue = atom.residue;
        let nucleotide = &self.strands[&residue.chain].nucleotides[&residue.number];
        let base = match nucleotide.base {
            Base::Adenine => "Adenine",
            Base::Guanine => "Guanine",
            Base::Thymine => "Thymine",
            Base::Cytosine => "Cytosine",
        };
        let group = match atom.group {
            Group::Base => "Nitrogenous base",
            Group::Phosphate => "Phosphate",
            Group::Deoxyribose => "Deoxyribose",
        };
        let element = match atom.element {
            Element::Carbon => "Carbon",
            Element::Nitrogen => "Nitrogen",
            Element::Oxygen => "Oxygen",
            Element::Phosphorus => "Phosphorus",
            Element::Sulfur => "Sulfur",
            Element::Iron => "Iron",
        };
        Ok(format!(
            "{element} · {}  #{}\nChain {} · {} {}\n{group}\nZ = {} · Radius {:.3} nm",
            atom.name,
            atom.serial,
            residue.chain,
            base,
            residue.number,
            atom.element.atomic_number(),
            atom.element.radius_nm()
        ))
    }
    pub fn spheres(&self) -> Vec<f32> {
        self.highlight(-1, "atom")
    }
    pub fn highlight(&self, index: i32, scope: &str) -> Vec<f32> {
        self.colors(0..self.atoms.len(), index, scope)
    }
    fn colors(&self, range: std::ops::Range<usize>, index: i32, scope: &str) -> Vec<f32> {
        let selected = self.atoms.get(index as usize);
        let mut buffer = Vec::with_capacity(range.len() * 7);
        for id in range {
            let atom = &self.atoms[id];
            buffer.extend(atom.position.to_array());
            buffer.push(atom.element.radius_nm());
            let mut color = palette(atom.element);
            if let Some(target) = selected {
                let same_residue = target.residue == atom.residue;
                let matches = match scope {
                    "pair" => self.pair_number(index as usize) == self.pair_number(id),
                    "chain" => target.residue.chain == atom.residue.chain,
                    "nucleotide" => same_residue,
                    "group" => same_residue && target.group == atom.group,
                    _ => target.serial == atom.serial,
                };
                if !matches {
                    color = color.map(|channel| channel * 0.37);
                }
            }
            buffer.extend(color);
        }
        buffer
    }
    pub fn neighbor_count(&self) -> usize {
        NEIGHBORS
    }
    // The rest-pose shortlist is shared by all lighting levels.
    pub fn neighbor_indices(&self) -> Vec<u32> {
        let mut buffer = Vec::new();
        for (index, atom) in self.atoms.iter().enumerate() {
            let mut candidates: Vec<_> = self
                .segments
                .iter()
                .filter(|segment| segment.center.distance(atom.position) < segment.radius + 1.0)
                .flat_map(|segment| segment.atoms.clone())
                .filter(|&other| index != other)
                .collect();
            let distance =
                |other: usize| atom.position.distance_squared(self.atoms[other].position);
            if candidates.len() > NEIGHBORS {
                candidates.select_nth_unstable_by(NEIGHBORS, |left, right| {
                    distance(*left).total_cmp(&distance(*right))
                });
            }
            candidates.resize(NEIGHBORS, index);
            candidates.sort_unstable_by(|a, b| distance(*a).total_cmp(&distance(*b)));
            buffer.extend(candidates.into_iter().map(|id| id as u32));
        }
        buffer
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const PDB: &str = include_str!("../web/structures/1BNA.pdb");
    #[test]
    fn preserves_physical_distances_and_excludes_water() {
        let dna = DnaStructure::new(PDB).unwrap();
        assert_eq!(dna.atoms.len(), 486);
        assert_eq!(dna.strands.len(), 2);
        assert!(
            dna.strands
                .values()
                .all(|strand| strand.nucleotides.len() == 12)
        );
        assert_eq!(dna.strands[&'A'].nucleotides[&1].base, Base::Cytosine);
        assert_eq!(dna.atoms.iter().filter(|atom|atom.element==Element::Phosphorus && atom.group==Group::Phosphate).count(),22);
        assert!(dna.describe(0).unwrap().contains("Deoxyribose"));
        assert_eq!(dna.neighbor_indices().len(), 486 * NEIGHBORS);
        let oxygen = &dna.atoms[0];
        let carbon = &dna.atoms[1];
        assert!((oxygen.element.radius_nm() - 0.152).abs() < 1e-6);
        assert!((carbon.element.radius_nm() - 0.17).abs() < 1e-6);
        let measured = oxygen.position.distance(carbon.position);
        assert!((measured - glam::vec3(0.195, -0.274, -1.398).length() * 0.1).abs() < 1e-5);
    }
    #[test]
    fn highlighting_preserves_geometry_and_selects_groups() {
        let dna = DnaStructure::new(PDB).unwrap();
        let original = dna.spheres();
        let mut last = 0;
        for scope in ["atom", "group", "nucleotide", "chain"] {
            let colors = dna.highlight(0, scope);
            let mut count = 0;
            for (before, after) in original.chunks_exact(7).zip(colors.chunks_exact(7)) {
                assert_eq!(before[..4], after[..4]);
                if before == after {
                    count += 1;
                }
            }
            assert!(count > last && count < 486);
            last = count;
        }
    }
    #[test]
    fn load_fixture_fits_the_culling_sphere() {
        let fixture = DnaStructure::load_fixture(PDB).unwrap();
        let mut serials = std::collections::HashSet::new();
        for row in fixture.chunks_exact(8) {
            assert!(Vec3::from_slice(row).length() + row[3] < 3.3);
            assert!(serials.insert(row[7] as u32));
        }
    }
    #[test]
    fn rejects_missing_or_truncated_records() {
        assert!(DnaStructure::new("").is_err());
        assert!(DnaStructure::new("ATOM  1").is_err());
    }
}

#[cfg(test)]
mod extended_tests {
    use super::*;
    use crate::helix::{PAIRS, RISE, center};
    #[test]
    fn segments_keep_all_atom_identities_and_complementary_pairs() {
        let dna = DnaStructure::extended().unwrap();
        assert_eq!(dna.atoms.len(), 4094);
        assert_eq!(dna.segments.len(), 10);
        assert_eq!(dna.strands[&'A'].nucleotides.len(), 100);
        assert_eq!(dna.strands[&'B'].nucleotides.len(), 100);
        assert!((center(99).distance(center(0)) - 99. * RISE).abs() < 0.0001);
        let mut ids = std::collections::HashSet::new();
        for (index, pair) in dna.motion.as_ref().unwrap().pairs.iter().enumerate() {
            use Base::*;
            assert!(matches!(
                pair.bases,
                [Adenine, Thymine] | [Thymine, Adenine] | [Cytosine, Guanine] | [Guanine, Cytosine]
            ));
            for range in &pair.strands {
                for id in range.clone() {
                    let atom = &dna.atoms[id];
                    assert!(ids.insert(atom.serial));
                    assert_eq!(dna.pair_number(id), index + 1);
                    let nucleotide =
                        &dna.strands[&atom.residue.chain].nucleotides[&atom.residue.number];
                    assert!(nucleotide.groups[&atom.group].contains(&atom.serial));
                }
            }
        }
        assert_eq!(ids.len(), dna.atoms.len());
        assert_eq!(dna.motion.as_ref().unwrap().pairs.len(), PAIRS);
    }

    #[test]
    fn moving_and_jumping_do_not_break_segment_bounds_or_ids() {
        let mut dna = DnaStructure::extended().unwrap();
        let mut camera = crate::Explorer::new();
        let before = dna.describe(1950).unwrap();
        for site in (0..100).chain([0, 99, 1, 98]) {
            camera.focus_pair(site, 8.4, false);
            assert!(dna.tick(0.05, site, true, &camera));
            assert!(dna.active_pairs() < 80);
            for segment in &dna.segments {
                for atom in &dna.atoms[segment.atoms.clone()] {
                    assert!(
                        segment.center.distance(atom.position) + atom.element.radius_nm()
                            <= segment.radius + 1e-5
                    );
                }
            }
        }
        assert_eq!(before, dna.describe(1950).unwrap());
    }
}

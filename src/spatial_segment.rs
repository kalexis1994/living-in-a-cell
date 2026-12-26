use crate::{chemistry::Atom, helix::BasePair};
use glam::Vec3;
use std::ops::Range;

pub const PAIRS_PER_SEGMENT: usize = 10;
pub struct SpatialSegment {
    pub atoms: Range<usize>,
    pub center: Vec3,
    pub radius: f32,
}
impl SpatialSegment {
    pub fn new(atoms: &[Atom], range: Range<usize>) -> Self {
        let positions = &atoms[range.clone()];
        let center =
            positions.iter().map(|atom| atom.position).sum::<Vec3>() / positions.len() as f32;
        let radius = positions
            .iter()
            .map(|atom| atom.position.distance(center) + atom.element.radius_nm())
            .fold(0., f32::max);
        Self {
            atoms: range,
            center,
            radius,
        }
    }
    pub fn partition(atoms: &[Atom], pairs: &[BasePair]) -> Vec<Self> {
        pairs
            .chunks(PAIRS_PER_SEGMENT)
            .map(|chunk| {
                Self::new(
                    atoms,
                    chunk[0].strands[0].start..chunk.last().unwrap().strands[1].end,
                )
            })
            .collect()
    }
}

use glam::Vec3;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Element {
    Carbon,
    Oxygen,
    Nitrogen,
    Phosphorus,
    Sulfur,
    Iron,
}

impl Element {
    pub fn atomic_number(self) -> u8 {
        match self {
            Self::Carbon => 6,
            Self::Oxygen => 8,
            Self::Nitrogen => 7,
            Self::Phosphorus => 15,
            Self::Sulfur => 16,
            Self::Iron => 26,
        }
    }
    pub fn radius_nm(self) -> f32 {
        match self {
            Self::Carbon => 0.170,
            Self::Oxygen => 0.152,
            Self::Nitrogen => 0.155,
            Self::Phosphorus => 0.180,
            Self::Sulfur => 0.180,
            Self::Iron => 0.194,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Base {
    Adenine,
    Cytosine,
    Guanine,
    Thymine,
}

#[derive(Clone, Copy, Debug, PartialEq, Ord, Eq, PartialOrd)]
pub enum Group {
    Base,
    Deoxyribose,
    Phosphate,
}

#[derive(Clone, Copy, Debug, PartialEq, Ord, Eq, PartialOrd)]
pub struct ResidueId {
    pub chain: char,
    pub number: u32,
}

#[derive(Clone)]
pub struct Atom {
    pub serial: u32,
    pub name: String,
    pub position: Vec3,
    pub element: Element,
    pub residue: ResidueId,
    pub group: Group,
}

pub struct Nucleotide {
    pub base: Base,
    pub groups: BTreeMap<Group, Vec<u32>>,
}

#[derive(Default)]
pub struct Strand {
    pub nucleotides: BTreeMap<u32, Nucleotide>,
}

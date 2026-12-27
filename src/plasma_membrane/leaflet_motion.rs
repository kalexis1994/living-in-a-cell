//! Deterministic motion in the local tangent plane. All distances are nm.
use super::{Lipid, PATCH_RADIUS, protein_field::ProteinField};
use glam::{Vec3, vec3};

const SPACING: f32 = 0.83;
const BIN_WIDTH: f32 = 1.32;
const GRID: usize = (2. * PATCH_RADIUS / BIN_WIDTH) as usize + 8;
const EMPTY: usize = usize::MAX;

#[derive(Default)]
pub(super) struct LeafletMotion {
    pub lipids: Vec<Lipid>,
    bins: Vec<usize>,
    next: Vec<usize>,
    pairs: Vec<(usize, usize)>,
    corrections: Vec<Vec3>,
    root_offsets: Vec<Vec3>,
}

impl LeafletMotion {
    pub fn prepare(&mut self) {
        self.lipids.clear();
        self.bins.resize(GRID * GRID, EMPTY);
        self.bins.fill(EMPTY);
        self.next.clear();
        self.pairs.clear();
    }

    pub fn push(&mut self, lipid: &Lipid, time: f32, anchor: Vec3, axes: (Vec3, Vec3)) {
        let mut moving = *lipid;
        let side = if lipid.id.outer { 1. } else { -1. };
        let p = lipid.center;
        let phase = lipid.phase;
        // Transverse waves carry small groups together. Each lipid also wanders
        // independently. World coordinates keep the phase stable on re-entry.
        let flow = vec3(
            (p.y * 0.92 + p.z * 0.42 + side * time * 0.89).sin(),
            (p.z * 0.78 + p.x * 0.94 - side * time * 0.73).sin(),
            (p.x * 0.63 - p.y * 0.89 + side * time * 0.85).sin(),
        ) * 0.29;
        let across = lipid.normal.cross(lipid.tangent);
        let drift = flow
            + lipid.tangent * (0.145 * (phase + time * 1.79).sin())
            + across * (0.135 * (phase * 2.3 - time * 1.37).sin());
        moving.center += drift.reject_from_normalized(lipid.normal);
        let (sin, cos) =
            (0.38 * (time * 1.43 + phase).sin() + 0.13 * (time * 3.1 - phase).cos()).sin_cos();
        moving.tangent = lipid.tangent * cos + across * sin;
        moving.clearance = 0.5;

        self.lipids.push(moving);
        self.index_neighbors(self.lipids.len() - 1, anchor, axes);
    }

    fn index_neighbors(&mut self, current: usize, anchor: Vec3, axes: (Vec3, Vec3)) {
        let moving = &self.lipids[current];
        let offset = moving.center - anchor;
        let bin = |axis| (offset.dot(axis) / BIN_WIDTH + GRID as f32 * 0.5) as usize;
        let index = bin(axes.0) + GRID * bin(axes.1);

        for row in [index - GRID, index, index + GRID] {
            for start in &self.bins[row - 1..=row + 1] {
                let mut other = *start;
                while other != EMPTY {
                    let neighbor = &self.lipids[other];
                    if neighbor.id.outer == moving.id.outer
                        && neighbor.center.distance_squared(moving.center) < BIN_WIDTH * BIN_WIDTH
                    {
                        self.pairs.push((other, current));
                    }
                    other = self.next[other];
                }
            }
        }
        self.next.push(self.bins[index]);
        self.bins[index] = current;
    }

    // When axes converge, the roots of the two tails can be closer than their midplane sites.
    fn update_root_offsets(&mut self) {
        self.root_offsets.clear();
        for &(a, b) in &self.pairs {
            let first = &self.lipids[a];
            let second = &self.lipids[b];
            let delta = second.center - first.center;
            let offset = (second.normal - first.normal) * if first.id.outer { 1.49 } else { -1.49 };
            self.root_offsets.push(if delta.dot(offset) < 0. {
                offset
            } else {
                Vec3::ZERO
            });
        }
    }

    pub fn separate(
        &mut self,
        proteins: &ProteinField,
        anchor: Vec3,
        axes: (Vec3, Vec3),
        surface: Option<crate::vesicle_surface::VesicleSurface>,
    ) {
        self.corrections.resize(self.lipids.len(), Vec3::ZERO);
        // Parallel position corrections avoid giving earlier draw indices priority.
        for pass in 0..20 {
            // Protein exclusion can bring previously distant lipids into contact.
            if let Some(shape) = surface.filter(|_| pass == 6 || pass == 16) {
                for site in &mut self.lipids {
                    let (center, normal) = shape.frame((site.center - shape.origin).normalize());
                    site.center = center;
                    site.normal = normal;
                    site.tangent = site.tangent.reject_from_normalized(normal).normalize();
                }
            }
            if pass == 6 {
                self.bins.fill(EMPTY);
                self.next.clear();
                self.pairs.clear();
                for index in 0..self.lipids.len() {
                    self.index_neighbors(index, anchor, axes);
                }
            }
            if surface.is_some() && matches!(pass, 0 | 6 | 16) {
                self.update_root_offsets();
            }
            // Relax the preferred spacing first, then prioritize tight contacts.
            self.corrections.fill(Vec3::ZERO);
            for (pair, &(a, b)) in self.pairs.iter().enumerate() {
                let rigid = self.lipids[a].cholesterol || self.lipids[b].cholesterol;
                let spacing = if pass >= 16 {
                    0.715
                } else if rigid {
                    if pass < 8 { 0.85 } else { 0.765 }
                } else if pass < 8 {
                    SPACING
                } else {
                    0.735
                };
                let mut delta = self.lipids[b].center - self.lipids[a].center;
                if surface.is_some() {
                    delta += self.root_offsets[pair];
                }
                let squared = delta.length_squared();
                if squared >= spacing * spacing {
                    continue;
                }
                let correction = delta * (0.38 * (spacing / squared.sqrt().max(0.0001) - 1.));
                self.corrections[a] -= correction;
                self.corrections[b] += correction;
            }
            for (lipid, correction) in self.lipids.iter_mut().zip(&self.corrections) {
                lipid.center += correction.reject_from_normalized(lipid.normal);
                proteins.constrain(lipid);
            }
        }
        for (pair, &(a, b)) in self.pairs.iter().enumerate() {
            let mut delta = self.lipids[b].center - self.lipids[a].center;
            if surface.is_some() {
                delta += self.root_offsets[pair];
            }
            let half_gap = delta.length() * 0.5;
            self.lipids[a].clearance = self.lipids[a].clearance.min(half_gap);
            self.lipids[b].clearance = self.lipids[b].clearance.min(half_gap);
        }
    }
}

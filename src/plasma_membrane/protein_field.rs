//! A radial exclusion contour per leaflet, derived once from the protein atoms.
use super::{Lipid, templates::Site};
use glam::{Mat3, Vec2, Vec3};
use std::f32::consts::TAU;

const SECTORS: usize = 192;
const CONTACT_RANGE: f32 = 4.2;

pub(super) struct Protein {
    pub phase: f32,
    pub center: Vec3,
    pub orientation: Mat3,
    rest: Mat3,
}

pub(super) struct ProteinField {
    pub copies: Vec<Protein>,
    pub sites: Vec<Site>,
    contours: [[f32; SECTORS]; 2],
}

impl ProteinField {
    pub fn new(sites: Vec<Site>) -> Self {
        let mut contours = [[0_f32; SECTORS]; 2];
        for (side, contour) in contours.iter_mut().enumerate() {
            for (index, reach) in contour.iter_mut().enumerate() {
                let ray = Vec2::from_angle(index as f32 * TAU / SECTORS as f32);
                for atom in &sites {
                    let height = if side == 1 {
                        atom.position.z
                    } else {
                        -atom.position.z
                    };
                    // The swept lipid envelope includes the head, tail swing and
                    // angular sampling error. Ignore sites beyond this leaflet.
                    let gap = (height - height.clamp(0.15, 2.6)).abs();
                    let radius = atom.element.radius_nm() + 0.45;
                    let center = atom.position.truncate();
                    let along = center.dot(ray);
                    let discriminant = radius * radius - gap * gap - center.perp_dot(ray).powi(2);
                    if discriminant >= 0. {
                        *reach = reach.max(along + discriminant.sqrt());
                    }
                }
            }
        }
        Self {
            copies: Vec::new(),
            sites,
            contours,
        }
    }

    pub fn add(&mut self, lipid: &Lipid) {
        let orientation = Mat3::from_cols(
            lipid.tangent,
            lipid.normal.cross(lipid.tangent),
            lipid.normal,
        );
        self.copies.push(Protein {
            phase: lipid.phase,
            center: lipid.center,
            orientation,
            rest: orientation,
        });
    }

    pub fn follow_surface(&mut self, shape: crate::vesicle_surface::VesicleSurface) {
        for protein in &mut self.copies {
            let (center, normal) = shape.frame(protein.rest.z_axis);
            let tangent = protein
                .rest
                .x_axis
                .reject_from_normalized(normal)
                .normalize();
            protein.center = center;
            protein.orientation = Mat3::from_cols(tangent, normal.cross(tangent), normal);
        }
    }

    fn correction(&self, lipid: &Lipid, protein: &Protein, margin: f32) -> Vec3 {
        let local = protein.orientation.transpose() * (lipid.center - protein.center);
        let offset = local.truncate();
        let distance = offset.length();
        if distance > 3. {
            return Vec3::ZERO;
        }
        let sector = offset.y.atan2(offset.x).rem_euclid(TAU) * SECTORS as f32 / TAU;
        let i = sector as usize;
        let contour = &self.contours[usize::from(lipid.id.outer)];
        let left = contour[i % SECTORS];
        let right = contour[(i + 1) % SECTORS];
        let radius = left + (right - left) * sector.fract();
        let direction = offset.try_normalize().unwrap_or(Vec2::X);
        // Follow the local contour normal so compressed lipids can slide sideways.
        let slope = ((right - left) * SECTORS as f32 / (TAU * radius.max(0.1))).clamp(-1., 1.);
        let normal = direction - direction.perp() * slope;
        protein.orientation * (normal * (radius + margin - distance).max(0.)).extend(0.)
    }

    // Reserve space before motion starts so a protein never appears on top of
    // an existing patch. Keep only the local contact for subsequent iterations.
    pub fn reserve(&self, lipids: &mut Vec<Lipid>) {
        lipids.retain_mut(|lipid| {
            if let Some((index, protein)) = self.copies.iter().enumerate().find(|(_, p)| {
                p.center.distance_squared(lipid.center) < CONTACT_RANGE * CONTACT_RANGE
            }) {
                lipid.protein = Some(index);
                if self.correction(lipid, protein, 0.30).length_squared() > 0. {
                    return false;
                }
                // Let the first ring fill the space vacated by displaced sites.
                let inward = self.correction(lipid, protein, 1.1).clamp_length_max(0.8);
                lipid.center -= 0.33 * inward.reject_from_normalized(lipid.normal);
            }
            true
        });
    }

    pub fn constrain(&self, lipid: &mut Lipid) {
        if let Some(index) = lipid.protein {
            let correction = self.correction(lipid, &self.copies[index], 0.);
            lipid.center += correction.reject_from_normalized(lipid.normal);
        }
    }
}

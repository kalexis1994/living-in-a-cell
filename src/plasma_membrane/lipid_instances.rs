//! Shared DPPC template and contact coordinates for WebGL2.
use super::{
    Lipid, LipidId, PlasmaMembrane, Segment, Template, connectivity, tail_contacts::TailContacts,
};
use glam::Vec3;
use wasm_bindgen::prelude::*;

#[derive(Default)]
pub(super) struct LipidInstances {
    pub enabled: bool,
    bonded: Vec<f32>,
    spheres: Vec<f32>,
}

impl LipidInstances {
    pub fn clear(&mut self) {
        self.bonded.clear();
        self.spheres.clear();
    }

    pub fn push(
        &mut self,
        lipid: &Lipid,
        time: f32,
        drift: Vec3,
        contact: Option<&TailContacts>,
        blend: bool,
    ) {
        let data = if blend {
            &mut self.bonded
        } else {
            &mut self.spheres
        };
        let (center, up) = lipid.frame(time);
        data.extend(center.extend(lipid.phase).to_array());
        data.extend(up.extend(0.).to_array());
        data.extend(lipid.tangent.extend(0.).to_array());
        data.extend(drift.extend(0.).to_array());
        // Paused and distant sites may have no contact pass this frame.
        let fallback;
        let sample = match contact {
            Some(sample) => sample,
            None => {
                fallback = TailContacts::sample(lipid, time);
                &fallback
            }
        };
        for point in sample.carbons.iter().flatten() {
            data.extend(point.extend(0.).to_array());
        }
    }
}

#[wasm_bindgen]
impl PlasmaMembrane {
    pub fn set_lipid_instancing(&mut self, enabled: bool) {
        self.instances.enabled = enabled;
    }

    pub fn lipid_instances(&mut self, bonded: bool) -> Vec<f32> {
        std::mem::take(if bonded {
            &mut self.instances.bonded
        } else {
            &mut self.instances.spheres
        })
    }

    pub fn lipid_template(&self) -> Vec<f32> {
        let lipid = Lipid {
            id: LipidId {
                row: 0,
                column: 0,
                outer: true,
            },
            center: Vec3::ZERO,
            normal: Vec3::Z,
            tangent: Vec3::X,
            phase: 0.,
            lateral_limit: f32::INFINITY,
            clearance: 0.5,
            bend: Default::default(),
            cholesterol: false,
            protein: None,
        };
        let mut data = vec![0.; 50 * 8];
        lipid.atoms(0., |segment, index, element, position| {
            let site = connectivity::dppc_site(segment, index);
            let mode = self.bonds.mode_index(Template::Phospholipid, site);
            let carbon = match segment {
                Segment::Tail(chain) if index >= 3 => 4 + 15 * chain + index - 3,
                _ => 0,
            };
            let offset = site * 8;
            data[offset..offset + 4]
                .copy_from_slice(&position.extend(element.radius_nm()).to_array());
            data[offset + 4..offset + 8].copy_from_slice(&[
                element.atomic_number() as f32,
                f32::from(matches!(segment, Segment::Tail(_))),
                mode,
                carbon as f32,
            ]);
        });
        data
    }

    pub fn lipid_edges(&self) -> Vec<f32> {
        connectivity::dppc()
            .iter()
            .flat_map(|&(first, second, kind)| [first as f32, second as f32, kind.surface_class()])
            .collect()
    }
}

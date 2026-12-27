//! Per-molecule staging for the optional near-field surface pass.
use super::{
    Element,
    connectivity::{self, Bonds},
    templates::Site,
};
use glam::Vec3;

#[derive(Clone, Copy, Default)]
struct Endpoint {
    position: Vec3,
    radius: f32,
    identity: f32,
}
pub struct MolecularTemplate {
    edges: Bonds,
    pub modes: crate::thermal_modes::ThermalModes,
}
impl MolecularTemplate {
    fn new(count: usize, edges: Bonds) -> Self {
        Self {
            modes: crate::thermal_modes::ThermalModes::new(count, &edges),
            edges,
        }
    }
}
pub struct BondSurfaces {
    pub enabled: bool,
    pub gpu_motion: bool,
    pub phase: f32,
    sterol_count: usize,
    pub instances: Vec<f32>,
    pub protein: MolecularTemplate,
    pub cholesterol: MolecularTemplate,
    pub phospholipid: MolecularTemplate,
    sites: Vec<Endpoint>,
}

#[derive(Clone, Copy)]
pub enum Template {
    Protein,
    Cholesterol,
    Phospholipid,
}

impl BondSurfaces {
    pub fn new(protein: &[Site], sterol: &[Site]) -> Self {
        Self {
            enabled: false,
            gpu_motion: false,
            phase: 0.,
            sterol_count: sterol.len(),
            instances: vec![],
            protein: MolecularTemplate::new(protein.len(), connectivity::glycophorin(protein)),
            cholesterol: MolecularTemplate::new(sterol.len(), connectivity::cholesterol(sterol)),
            phospholipid: MolecularTemplate::new(50, connectivity::dppc()),
            sites: vec![Endpoint::default(); protein.len().max(50)],
        }
    }

    pub fn thermal_modes(&self) -> Vec<f32> {
        let mut data = self.phospholipid.modes.texture_data();
        data.extend(self.cholesterol.modes.texture_data());
        data.extend(self.protein.modes.texture_data());
        data
    }

    pub fn mode_index(&self, template: Template, index: usize) -> f32 {
        // The synthetic ester oxygens follow their glycerol anchors.
        let id = match template {
            Template::Phospholipid => match index {
                14 => 12,
                32 => 13,
                _ => index,
            },
            Template::Cholesterol => 50 + index,
            Template::Protein => 50 + self.sterol_count + index,
        };
        id as f32
    }

    pub fn record(
        &mut self,
        index: usize,
        position: Vec3,
        element: Element,
        tail: bool,
        species: f32,
    ) {
        // The shader unpacks element, tail flag and species from exact integers.
        self.sites[index] = Endpoint {
            position,
            radius: element.radius_nm(),
            identity: element.atomic_number() as f32 + 32. * f32::from(tail) + 64. * species,
        };
    }

    pub fn emit(&mut self, template: Template, eye: Vec3, visible: &impl Fn(Vec3, f32) -> bool) {
        let edges = match template {
            Template::Protein => &self.protein,
            Template::Cholesterol => &self.cholesterol,
            Template::Phospholipid => &self.phospholipid,
        };
        for &(first, second, kind) in &edges.edges {
            let a = self.sites[first];
            let b = self.sites[second];
            let middle = (a.position + b.position) * 0.5;
            if middle.distance_squared(eye) >= 14. * 14. || !visible(middle, 0.32) {
                continue;
            }
            self.instances.extend(a.position.to_array());
            self.instances.push(a.radius);
            self.instances.extend(b.position.to_array());
            self.instances
                .extend([b.radius, a.identity, b.identity, kind.surface_class()]);
            if self.gpu_motion {
                self.instances.extend([
                    self.mode_index(template, first),
                    self.mode_index(template, second),
                    self.phase,
                    self.phase,
                ]);
            }
        }
    }
}

//! Rigid 5XTD reference. Coordinates in the local membrane frame are in nm.
use crate::{chemistry::Element, collision_shape::CollisionShape, mitochondria::Mitochondrion};
use glam::{Affine3A, Vec3, vec3};
use std::rc::Rc;
use wasm_bindgen::prelude::*;

pub(crate) struct Site {
    pub(crate) position: Vec3,
    pub(crate) element: Element,
    pub(crate) serial: u32,
    pub(crate) chain: String,
    pub(crate) author_chain: String,
    pub(crate) residue: i32,
    pub(crate) component: String,
    pub(crate) name: String,
}

impl Site {
    fn color(&self) -> Vec3 {
        let tint = match self.component.as_str() {
            "FMN" => vec3(1., 0.89, 0.17),
            "SF4" | "FES" => return Vec3::from_array(crate::dna_structure::palette(self.element)),
            "CDL" | "PLX" | "PEE" | "8Q1" => vec3(0.38, 0.79, 0.65),
            _ => {
                let colors = [
                    vec3(0.94, 0.54, 0.32),
                    vec3(0.96, 0.72, 0.39),
                    vec3(0.82, 0.42, 0.36),
                    vec3(0.79, 0.57, 0.82),
                    vec3(0.68, 0.54, 0.87),
                    vec3(0.96, 0.68, 0.53),
                ];
                colors[self.chain.bytes().map(usize::from).sum::<usize>() % colors.len()]
            }
        };
        if matches!(self.element, Element::Carbon) {
            tint
        } else {
            tint.lerp(
                Vec3::from_array(crate::dna_structure::palette(self.element)),
                0.52,
            )
        }
    }
}

// The archived atom_site loop has one row per line and no missing coordinates.
// Read column names so an upstream layout change cannot silently swap axes.
pub fn complex_position(angstroms: Vec3) -> Vec3 {
    // The deposited lipid phosphate bands straddle z = 23.9 nm.
    let p = angstroms * 0.1 - vec3(27., 22., 23.9);
    vec3(0.8 * p.x + 0.6 * p.y, -0.6 * p.x + 0.8 * p.y, p.z)
}
fn parse_sites(source: &str) -> Result<Vec<Site>, String> {
    read_model(source, complex_position)
}
pub fn read_model(source: &str, transform: fn(Vec3) -> Vec3) -> Result<Vec<Site>, String> {
    let mut lines = source
        .lines()
        .skip_while(|s| !s.starts_with("_atom_site."))
        .peekable();
    let mut columns = Vec::new();
    while lines.peek().is_some_and(|s| s.starts_with("_atom_site.")) {
        columns.push(
            lines
                .next()
                .unwrap()
                .trim()
                .trim_start_matches("_atom_site."),
        );
    }
    let index = |key: &str| {
        columns
            .iter()
            .position(|&name| name == key)
            .ok_or_else(|| format!("Missing mmCIF atom_site column {key}"))
    };
    let xyz = [index("Cartn_x")?, index("Cartn_y")?, index("Cartn_z")?];
    let number = index("id")?;
    let symbol = index("type_symbol")?;
    let chain = index("label_asym_id")?;
    let author = index("auth_asym_id")?;
    let residue = index("auth_seq_id")?;
    let component = index("label_comp_id")?;
    let name = index("label_atom_id")?;
    let model = index("pdbx_PDB_model_num")?;
    let mut sites = Vec::with_capacity(66789);
    let mut fields = Vec::new();
    for line in lines.take_while(|s| !s.starts_with('#')) {
        fields.clear();
        fields.extend(line.split_ascii_whitespace());
        if fields.len() != columns.len() || fields[model] != "1" {
            return Err("Invalid mmCIF model row".into());
        }
        if matches!(fields[symbol], "H" | "MG") || fields[component] == "HOH" {
            continue;
        }
        let element = match fields[symbol] {
            "C" => Element::Carbon,
            "O" => Element::Oxygen,
            "N" => Element::Nitrogen,
            "S" => Element::Sulfur,
            "P" => Element::Phosphorus,
            "FE" => Element::Iron,
            _ => return Err("Unknown element in mmCIF".into()),
        };
        let coordinate = |i: usize| {
            fields[xyz[i]]
                .parse::<f32>()
                .map_err(|_| "Invalid mmCIF coordinate")
        };
        let position = transform(vec3(coordinate(0)?, coordinate(1)?, coordinate(2)?));
        if !position.is_finite() {
            return Err("Nonfinite mmCIF position".into());
        }
        sites.push(Site {
            position,
            element,
            serial: fields[number].parse().map_err(|_| "Invalid atom ID")?,
            chain: fields[chain].into(),
            author_chain: fields[author].into(),
            residue: fields[residue].parse().map_err(|_| "Invalid residue")?,
            component: fields[component].into(),
            name: fields[name].into(),
        });
    }
    Ok(sites)
}

#[wasm_bindgen]
pub struct ComplexI {
    sites: Vec<Site>,
    pub(crate) relay: crate::electron_transfer::Relay,
    shape: Rc<CollisionShape>,
}

#[wasm_bindgen]
impl ComplexI {
    #[wasm_bindgen(constructor)]
    pub fn new(source: &str) -> Result<Self, String> {
        let sites = parse_sites(source)?;
        if sites.len() != 66789
            || sites
                .iter()
                .filter(|s| matches!(s.element, Element::Iron))
                .count()
                != 28
        {
            return Err("Incomplete PDB 5XTD structure".into());
        }
        let shape = Rc::new(CollisionShape::new(
            sites
                .iter()
                .map(|s| (s.position, s.element.radius_nm()))
                .collect(),
        ));
        let relay = crate::electron_transfer::Relay::from_sites(&sites)?;
        Ok(Self {
            sites,
            shape,
            relay,
        })
    }
    pub fn source_site(&self, serial: u32) -> Option<String> {
        let site = self.sites.iter().find(|s| s.serial == serial)?;
        Some(format!(
            "5XTD {} {} {} {} {} {}",
            site.serial, site.chain, site.author_chain, site.residue, site.component, site.name
        ))
    }
    pub fn instances(&self, layer: &crate::plasma_membrane::PlasmaMembrane) -> Vec<f32> {
        let Some(body) = layer.mitochondrion else {
            return Vec::new();
        };
        let frame = body.respiratory_frame();
        let mut data = Vec::with_capacity(self.sites.len() * 7);
        for site in &self.sites {
            data.extend(frame.transform_point3(site.position).to_array());
            data.push(site.element.radius_nm());
            data.extend(site.color().to_array());
        }
        data
    }
}

pub struct MembraneContact {
    inverse: Affine3A,
    shape: Rc<CollisionShape>,
}

impl MembraneContact {
    pub fn new(body: Mitochondrion, protein: &ComplexI) -> Self {
        Self {
            inverse: body.respiratory_frame().inverse(),
            shape: protein.shape.clone(),
        }
    }
    pub fn motor(frame: Affine3A, shape: Rc<CollisionShape>) -> Self {
        Self {
            inverse: frame.inverse(),
            shape,
        }
    }
    // Sweep the leaflet from the tail tips to the headgroup. Keep the
    // two leaflets independent around asymmetric subunits and bound lipids.
    pub fn clearance(&self, center: Vec3, up: Vec3) -> f32 {
        let base = self.inverse.transform_point3(center);
        if base.abs().cmpgt(vec3(18., 13., 21.)).any() {
            return 2.;
        }
        let axis = self.inverse.transform_vector3(up);
        self.shape.shaft_clearance(base - axis * 0.1, axis, 2.8, 2.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Quat;

    #[test]
    fn import_preserves_identifiers_and_scales_angstroms_once() {
        let columns = [
            "id",
            "type_symbol",
            "label_atom_id",
            "label_comp_id",
            "label_asym_id",
            "auth_asym_id",
            "auth_seq_id",
            "Cartn_x",
            "Cartn_y",
            "Cartn_z",
            "pdbx_PDB_model_num",
        ];
        let header = columns.map(|name| format!("_atom_site.{name}")).join("\n");
        let data = format!(
            "{header}\n65596 FE FE1 SF4 TA A 501 207.556 149.350 352.468 1\n65597 S S1 SF4 TA A 501 209.556 149.350 352.468 1\n#"
        );
        let sites = parse_sites(&data).unwrap();
        assert_eq!(sites[0].chain, "TA");
        assert_eq!(sites[0].author_chain, "A");
        assert_eq!(sites[0].element.atomic_number(), 26);
        assert!((sites[0].position.distance(sites[1].position) - 0.2).abs() < 1e-5);
        assert!(parse_sites(&data.replace("207.556", "NaN")).is_err());
        assert!(ComplexI::new(&data).is_err());
    }

    #[test]
    fn placement_is_rigid_and_peripheral_arm_points_into_matrix() {
        for seed in [0, 17, 314159] {
            let body =
                Mitochondrion::new(vec3(450., -230., 173.), Quat::from_rotation_y(0.8), seed);
            let frame = body.respiratory_frame();
            assert!((frame.matrix3.determinant() - 1.).abs() < 1e-5);
            for (z, region) in [
                (-4., "Crista lumen"),
                (0., "Inner membrane"),
                (12., "Mitochondrial matrix"),
            ] {
                assert_eq!(
                    body.region(frame.transform_point3(Vec3::Z * z)),
                    Some(region)
                );
            }
            let a = frame.transform_point3(Vec3::X * 4.);
            let b = frame.transform_point3(Vec3::Y * 3.);
            assert!((a.distance(b) - 5.).abs() < 1e-4);
        }
    }

    #[test]
    fn clearance_is_leaflet_specific_and_includes_atom_radii() {
        let contact = MembraneContact {
            inverse: Affine3A::IDENTITY,
            shape: Rc::new(CollisionShape::new(vec![
                (Vec3::Z * 2., 0.17),
                (-Vec3::X * 4., 0.15),
            ])),
        };
        assert_eq!(contact.clearance(Vec3::ZERO, Vec3::Z), 0.);
        assert!(contact.clearance(Vec3::ZERO, -Vec3::Z) > 1.5);
        assert!((contact.clearance(Vec3::X, Vec3::Z) - 0.83).abs() < 1e-5);
    }
}

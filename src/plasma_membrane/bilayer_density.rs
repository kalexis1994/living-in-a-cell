//! Periodic molecular occupancy for unresolved bilayers. Coordinates are nm.
use super::{
    COLUMN_SPACING, Lipid, LipidId, PlasmaMembrane, ProteinField, ROW_SPACING, Segment, templates,
};
use crate::Explorer;
use glam::Vec3;
use wasm_bindgen::prelude::*;

const WIDTH: usize = 128;
const DEPTH: usize = 16;
const PITCH: f32 = 0.5;
const PERIOD: f32 = WIDTH as f32 * PITCH;

fn deposit(grid: &mut [u8], position: Vec3, channel: usize) {
    let [x, y, z] = (position / PITCH).floor().as_ivec3().to_array();
    let layer = z + DEPTH as i32 / 2;
    if !(0..DEPTH as i32).contains(&layer) {
        return;
    }
    let wrap = |i: i32| i.rem_euclid(WIDTH as i32) as usize;
    let index = 4 * (wrap(x) + WIDTH * (wrap(y) + WIDTH * layer as usize)) + channel;
    grid[index] = grid[index].saturating_add(29);
}

#[wasm_bindgen]
impl PlasmaMembrane {
    pub fn bilayer_density(&self) -> Vec<u8> {
        let mut grid = vec![0; WIDTH * WIDTH * DEPTH * 4];
        let mut proteins = ProteinField::new(templates::glycophorin());
        let rows = 2 * (PERIOD / (2. * ROW_SPACING)).round() as i32;
        let columns = (PERIOD / COLUMN_SPACING).round() as i32;
        let mut sites = Vec::new();
        for row in 0..rows {
            for column in 0..columns {
                for outer in [false, true] {
                    let id = LipidId { row, column, outer };
                    let mut random = id.variation(self.seed);
                    let stagger = 0.5 * (row % 2) as f32 + if outer { 0.23 } else { 0. };
                    let x = (column as f32 + stagger + random.between(-0.19, 0.19)) * PERIOD
                        / columns as f32;
                    let y = row as f32 * PERIOD / rows as f32 + random.between(-0.16, 0.16);
                    let lipid = Lipid::at_site(id, Vec3::new(x, y, 0.), Vec3::Z, &mut random);
                    if outer && row % 19 == 10 && column % 19 == 9 {
                        proteins.add(&lipid);
                    }
                    sites.push(lipid);
                }
            }
        }
        proteins.reserve(&mut sites);
        for lipid in sites {
            if lipid.cholesterol {
                let (origin, orientation) = lipid.sterol_frame(0.);
                for atom in &self.sterol {
                    deposit(&mut grid, origin + orientation * atom.position, 2);
                }
            } else {
                lipid.atoms(0., |segment, _, _, point| {
                    deposit(
                        &mut grid,
                        point,
                        usize::from(matches!(segment, Segment::Tail(_))),
                    );
                });
            }
        }
        for protein in &proteins.copies {
            for atom in &proteins.sites {
                deposit(
                    &mut grid,
                    protein.center + protein.orientation * atom.position,
                    3,
                );
            }
        }
        grid
    }

    pub fn bilayer_grid(&self) -> Vec<f32> {
        vec![WIDTH as f32, DEPTH as f32, PITCH]
    }

    pub fn within_bilayer_range(&self, world: &Explorer, range: f32) -> bool {
        let point = world.camera.position;
        if !self.boundary.in_range(point, range + 100.) {
            return false;
        }
        let direction = (point - self.boundary.origin).normalize_or_zero();
        let sample = self
            .boundary
            .mesh_point(direction.y.acos(), direction.z.atan2(direction.x));
        point.distance_squared(sample) < range * range
    }

    pub fn visible_openings(&self, world: &Explorer) -> Vec<f32> {
        let Some(layer) = &self.nuclear else {
            return vec![];
        };
        let eye = world.camera.position;
        let mut pores = layer.nearby(eye, 320.);
        pores.sort_by(|a, b| a.distance_squared(eye).total_cmp(&b.distance_squared(eye)));
        pores
            .into_iter()
            .take(32)
            .flat_map(|p| p.to_array())
            .collect()
    }
}

#[wasm_bindgen]
impl Explorer {
    pub fn visit_bilayer_overview(&mut self, seed: u32) {
        self.visit_surface(seed, false);
        self.camera.position =
            crate::morphology::Boundary::new(seed, false).bilayer_viewpoint(self.camera.pivot);
        self.camera.face_origin();
        self.manual_speed = Some(15.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_leaflets_survive_density_sampling_without_streaming_atoms() {
        let mut membrane = PlasmaMembrane::new(17);
        let data = membrane.bilayer_density();
        assert_eq!(data, membrane.bilayer_density());
        assert_ne!(data, PlasmaMembrane::new(18).bilayer_density());
        for side in data.chunks_exact(data.len() / 2) {
            for channel in 0..4 {
                assert!(side.chunks_exact(4).any(|v| v[channel] > 0));
            }
        }
        let mut world = Explorer::new();
        world.visit_bilayer_overview(17);
        assert!(membrane.within_bilayer_range(&world, 320.));
        assert!(!membrane.within_bilayer_range(&world, 26.));
        assert!(membrane.particles(&world, 0., 1.6, 1.35).is_empty());
        world.visit_envelope(17, "overview");
        let outer = PlasmaMembrane::nuclear_layer(17, false);
        assert!(!outer.visible_openings(&world).is_empty());
    }
}

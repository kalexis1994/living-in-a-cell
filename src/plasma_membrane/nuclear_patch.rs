//! Cache short material-space runs. Crossing a patch boundary only builds
//! the new fringe, including at the longitude seam or near a pole.
use super::*;
use crate::nuclear_pore::PoreBarriers;
use std::collections::HashMap;

const RUN: i32 = 16;

#[derive(Default)]
pub(super) struct NuclearPatch {
    runs: HashMap<(i32, i32), Vec<Lipid>>,
    previous: HashMap<(i32, i32), Vec<Lipid>>,
    pores: Vec<Vec3>,
}

pub(super) struct MaterialSurface<'a> {
    pub seed: u32,
    pub boundary: &'a Boundary,
    pub layer: &'a NuclearLayer,
    pub barriers: &'a PoreBarriers,
    pub pores: &'a [Vec3],
}

impl MaterialSurface<'_> {
    fn build(&self, row: i32, angle: f32, columns: i32, start: i32) -> Vec<Lipid> {
        let mut sites = Vec::with_capacity(2 * RUN as usize);
        for column in start..(start + RUN).min(columns) {
            for outer in [false, true] {
                let id = LipidId { row, column, outer };
                let mut random = id.variation(self.seed);
                let stagger = 0.5 * (row % 2) as f32 + if outer { 0.23 } else { 0. };
                let phi =
                    TAU * (column as f32 + stagger + random.between(-0.19, 0.19)) / columns as f32;
                let theta = angle + random.between(-0.16, 0.16) / self.boundary.radius();
                let (center, normal) = self.boundary.material_frame(theta, phi);
                let Some((center, normal)) = self.layer.wrap(center, normal, self.pores) else {
                    continue;
                };
                if !self.barriers.blocked(center, normal, outer) {
                    sites.push(Lipid::at_site(id, center, normal, &mut random));
                }
            }
        }
        sites
    }
}

impl NuclearPatch {
    pub fn refresh(&mut self, surface: MaterialSurface, eye: Vec3, lipids: &mut Vec<Lipid>) {
        if self.pores != surface.pores {
            // Only invalidate runs within reach of a changed rim. Include
            // the strip length and the inner-layer inset in the bound.
            for pore in self.pores.iter().chain(surface.pores) {
                if self.pores.contains(pore) != surface.pores.contains(pore) {
                    self.runs.retain(|_, sites| {
                        sites
                            .first()
                            .is_some_and(|site| site.center.distance_squared(*pore) > 155. * 155.)
                    });
                }
            }
            self.pores = surface.pores.to_vec();
        }
        std::mem::swap(&mut self.previous, &mut self.runs);
        self.runs.clear();
        let radius = surface.boundary.radius();
        let rows = (PI * radius / ROW_SPACING).round() as i32;
        let latitude = eye.x.hypot(eye.z).atan2(eye.y);
        let longitude = eye.z.atan2(eye.x);
        let reach = PATCH_RADIUS
            + if surface.pores.is_empty() {
                0.
            } else {
                RIM_MARGIN
            };
        let margin = (reach / eye.length()).asin() + 0.0006;
        let first = ((latitude - margin) * rows as f32 / PI).floor() as i32;
        let last = ((latitude + margin) * rows as f32 / PI).ceil() as i32;
        for row in first.max(0)..last.min(rows) {
            let angle = PI * (row as f32 + 0.5) / rows as f32;
            let columns = (TAU * radius * angle.sin() / COLUMN_SPACING)
                .round()
                .max(1.) as i32;
            let nearest = (longitude * columns as f32 / TAU).round() as i32;
            let span = if angle.sin() <= margin {
                columns
            } else {
                ((margin / angle.sin()).asin() * columns as f32 / TAU).ceil() as i32 + 2
            };
            let mut column = (nearest - span).rem_euclid(columns);
            let mut remaining = columns.min(2 * span + 1);
            while remaining > 0 {
                let start = column / RUN * RUN;
                let key = (row, start);
                self.runs.entry(key).or_insert_with(|| {
                    let sites = self
                        .previous
                        .remove(&key)
                        .unwrap_or_else(|| surface.build(row, angle, columns, start));
                    lipids.extend(
                        sites
                            .iter()
                            .filter(|s| s.center.distance_squared(eye) <= PATCH_RADIUS.powi(2))
                            .copied(),
                    );
                    sites
                });
                let end = (start + RUN).min(columns);
                remaining -= end - column;
                column = end % columns;
            }
        }
        self.previous.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_envelope_preserves_sites_when_crossing_longitude_seam() {
        let mut patch = PlasmaMembrane::nuclear_layer(17, false);
        let focus = patch.boundary.mesh_point(PI * 0.5, 0.);
        let current = |patch: &PlasmaMembrane| {
            patch
                .lipids
                .iter()
                .filter(|s| s.center.distance(focus) < 15.)
                .map(|site| (site.id, site.center))
                .collect::<HashMap<_, _>>()
        };
        patch.update_patch(focus - Vec3::Z * 4.);
        let first = current(&patch);
        assert!(first.len() > 500);
        patch.update_patch(focus + Vec3::Z * 4.);
        assert_eq!(first, current(&patch));
        patch.update_patch(Vec3::ZERO);
        patch.update_patch(focus);
        assert_eq!(first, current(&patch));
    }
}

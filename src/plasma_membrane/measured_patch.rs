//! OpenOrganelle jrc_hela-2, crop1. See docs/hela_crop1_sources.json.
//! The chart maps source (X, Y, Z) to local (X, Z, -Y) without scaling.
use super::{COLUMN_SPACING, Lipid, LipidId, PATCH_RADIUS, ROW_SPACING};
use glam::{Vec3, vec3};

const SIDE: usize = 192;
const RAW: &[u8; SIDE * SIDE] = include_bytes!("../../web/structures/hela_crop1_midplane.bin");
const DX: f32 = 2.;
const DY: f32 = 2.62;
const HALF_X: f32 = 32. * DX;
const HALF_Y: f32 = 32. * DY;
const SIGMA: f32 = 4.5;
const CENTER: f32 = 95.5;
const CONTACT_HALO: f32 = 12.;

pub(super) struct MeasuredPatch {
    pub origin: Vec3,
    samples: Vec<Vec3>,
    offset: f32,
    // Cumulative physical surface area per unit projected row width.
    row_distances: Vec<Vec<f32>>,
}

fn smooth(input: &[f32], stride: usize, pitch: f32) -> Vec<f32> {
    let taps = (4. * SIGMA / pitch).ceil() as isize;
    let weights: Vec<_> = (-taps..=taps)
        .map(|k| (-0.5 * (k as f32 * pitch / SIGMA).powi(2)).exp())
        .collect();
    let sum: f32 = weights.iter().sum();
    input
        .iter()
        .enumerate()
        .map(|(i, _)| {
            let index = (i / stride) % SIDE;
            weights
                .iter()
                .enumerate()
                .map(|(j, w)| {
                    let sample =
                        (index as isize + j as isize - taps).clamp(0, SIDE as isize - 1) as usize;
                    w * input[i - index * stride + sample * stride]
                })
                .sum::<f32>()
                / sum
        })
        .collect()
}

impl MeasuredPatch {
    pub fn new(origin: Vec3) -> Self {
        let raw: Vec<_> = RAW.iter().map(|&height| -(height as f32)).collect();
        let h = smooth(&smooth(&raw, 1, DX), SIDE, DY);
        let mut samples = vec![Vec3::ZERO; SIDE * SIDE];
        for y in 1..SIDE - 1 {
            for x in 1..SIDE - 1 {
                let i = y * SIDE + x;
                samples[i] = vec3(
                    (h[i + 1] - h[i - 1]) / (2. * DX),
                    (h[i + SIDE] - h[i - SIDE]) / (2. * DY),
                    h[i],
                );
            }
        }
        let mut patch = Self {
            origin,
            samples,
            offset: 0.,
            row_distances: Vec::new(),
        };
        patch.offset = patch.sample(0., 0.).z;
        for row in -Self::ROWS..=Self::ROWS {
            let mut distance = vec![0.; 2 * Self::WIDTH + 1];
            for sign in [-1., 1.] {
                let mut length = 0.;
                for i in 1..=Self::WIDTH {
                    let gradient = patch
                        .sample(sign * (i as f32 - 0.5), row as f32 * ROW_SPACING)
                        .truncate();
                    length += (1. + gradient.length_squared()).sqrt();
                    distance[(Self::WIDTH as f32 + sign * i as f32) as usize] = sign * length;
                }
            }
            patch.row_distances.push(distance);
        }
        patch
    }

    const WIDTH: usize = (HALF_X + CONTACT_HALO) as usize;
    const ROWS: i32 = ((HALF_Y + CONTACT_HALO) / ROW_SPACING) as i32;

    // X and Y store slopes, Z stores the fitted height in nm.
    fn sample(&self, x: f32, y: f32) -> Vec3 {
        let u = CENTER + x / DX;
        let v = CENTER + y / DY;
        let i = v.floor() as usize * SIDE + u.floor() as usize;
        let line = |j: usize| self.samples[j].lerp(self.samples[j + 1], u.fract());
        line(i).lerp(line(i + SIDE), v.fract())
    }

    fn point(&self, x: f32, y: f32) -> (Vec3, Vec3) {
        let sample = self.sample(x, y);
        (
            self.origin + vec3(x, y, sample.z - self.offset),
            vec3(-sample.x, -sample.y, 1.).normalize(),
        )
    }

    pub fn contains(&self, position: Vec3) -> bool {
        let p = position - self.origin;
        p.x.abs() <= HALF_X && p.y.abs() <= HALF_Y
    }

    pub fn elevation(&self, position: Vec3) -> Option<f32> {
        let p = position - self.origin;
        self.contains(position)
            .then(|| p.z - (self.sample(p.x, p.y).z - self.offset))
    }

    pub fn mesh(&self) -> Vec<f32> {
        let mut vertices = Vec::new();
        for row in 0..64 {
            // Repeat the shared endpoint to preserve winding on reversed rows.
            if row > 0 {
                vertices.extend_from_within(vertices.len() - 6..);
            }
            for column in 0..=64 {
                let x = if row % 2 == 0 { 64 - column } else { column };
                for y in [row, row + 1] {
                    let (position, normal) =
                        self.point(x as f32 * DX - HALF_X, y as f32 * DY - HALF_Y);
                    vertices.extend(position.to_array());
                    vertices.extend(normal.to_array());
                }
            }
        }
        vertices
    }

    pub fn populate(
        &self,
        seed: u32,
        eye: Vec3,
        lipids: &mut Vec<Lipid>,
        proteins: &mut super::ProteinField,
    ) {
        let local = eye - self.origin;
        if local.x.abs() > HALF_X + PATCH_RADIUS
            || local.y.abs() > HALF_Y + PATCH_RADIUS
            || local.z.abs() > PATCH_RADIUS + 64.
        {
            return;
        }
        for (i, distances) in self.row_distances.iter().enumerate() {
            let row = i as i32 - Self::ROWS;
            let y = row as f32 * ROW_SPACING;
            if (local.y - y).abs() > PATCH_RADIUS + 1. {
                continue;
            }
            let bound = |x: f32| {
                distances[(x + Self::WIDTH as f32).clamp(0., (2 * Self::WIDTH) as f32) as usize]
                    / COLUMN_SPACING
            };
            let first = bound(local.x - PATCH_RADIUS - 2.).floor() as i32 - 1;
            let last = bound(local.x + PATCH_RADIUS + 2.).ceil() as i32 + 1;
            for column in first..=last {
                for outer in [false, true] {
                    let id = LipidId { row, column, outer };
                    let mut random = id.variation(seed);
                    let stagger = 0.5 * row.rem_euclid(2) as f32 + if outer { 0.23 } else { 0. };
                    let target =
                        (column as f32 + stagger + random.between(-0.19, 0.19)) * COLUMN_SPACING;
                    let j = distances.partition_point(|&d| d < target);
                    if j == 0 || j == distances.len() {
                        continue;
                    }
                    let x = (j - 1) as f32 - Self::WIDTH as f32
                        + (target - distances[j - 1]) / (distances[j] - distances[j - 1]);
                    let (center, normal) = self.point(x, y + random.between(-0.16, 0.16));
                    if center.distance_squared(eye) > PATCH_RADIUS.powi(2) {
                        continue;
                    }
                    let lipid = Lipid::at_site(id, center, normal, &mut random);
                    if outer && row % 19 == 0 && (column - 7 * (row / 19)) % 19 == 0 {
                        proteins.add(&lipid);
                    }
                    lipids.push(lipid);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Explorer, plasma_membrane::PlasmaMembrane};

    #[test]
    fn measured_chart_preserves_scale_orientation_and_annotation_budget() {
        let patch = MeasuredPatch::new(Vec3::ZERO);
        let mut error = 0_f32;
        for row in 64..128 {
            for column in 64..128 {
                let x = (column as f32 - CENTER) * DX;
                let y = (row as f32 - CENTER) * DY;
                let (position, normal) = patch.point(x, y);
                error =
                    error.max((position.z + patch.offset + RAW[row * SIDE + column] as f32).abs());
                assert!(normal.z > 0. && normal.is_normalized());
                assert!(patch.elevation(position + normal).unwrap() > 0.);
                assert!(patch.elevation(position - normal).unwrap() < 0.);
            }
        }
        eprintln!("Maximum midpoint error {error} nm");
        assert!(error <= 4.);
        assert!(patch.elevation(Vec3::new(64.01, 0., 0.)).is_none());
        assert!(patch.elevation(Vec3::new(0., 83.85, 0.)).is_none());
        assert_eq!(patch.point(0., 0.).0, Vec3::ZERO);
        let mesh = patch.mesh();
        let points: Vec<_> = mesh.chunks_exact(6).map(Vec3::from_slice).collect();
        let mut faces = 0;
        for (i, tri) in points.windows(3).enumerate() {
            let area = (tri[1] - tri[0]).cross(tri[2] - tri[0]).z;
            if area != 0. {
                assert_eq!(area > 0., i % 2 == 0);
                faces += 1;
            }
        }
        assert_eq!(faces, 64 * 64 * 2);
    }

    #[test]
    fn dppc_control_preserves_site_density_and_phosphate_spacing() {
        let chart = MeasuredPatch::new(Vec3::ZERO);
        let mut membrane = PlasmaMembrane::new(17);
        // Inspect all sites before reserving protein footprints or placing sterols.
        chart.populate(17, Vec3::ZERO, &mut membrane.lipids, &mut membrane.proteins);
        let mut area = 0.;
        for y in -20..20 {
            for x in -20..20 {
                area += 1. / chart.point(x as f32 + 0.5, y as f32 + 0.5).1.z;
            }
        }
        let mut counts = [0usize; 2];
        for lipid in &mut membrane.lipids {
            if lipid.center.x.abs() >= 20. || lipid.center.y.abs() >= 20. {
                continue;
            }
            counts[usize::from(lipid.id.outer)] += 1;
            lipid.cholesterol = false;
            let mut opposite = *lipid;
            opposite.id.outer = !lipid.id.outer;
            let phosphate = |site: &Lipid| {
                let mut position = None;
                site.atoms(0., |_, _, element, point| {
                    if element == crate::chemistry::Element::Phosphorus {
                        position = Some(point);
                    }
                });
                position.unwrap()
            };
            assert!((phosphate(lipid).distance(phosphate(&opposite)) - 4.14).abs() <= 0.037);
        }
        for count in counts {
            let relative_density = count as f32 * ROW_SPACING * COLUMN_SPACING / area;
            assert!((relative_density - 1.).abs() < 0.025);
        }
    }

    #[test]
    fn measured_sites_reactivate_and_preserve_the_open_boundary() {
        let mut camera = Explorer::new();
        camera.visit_surface(17, false);
        let mut patch = PlasmaMembrane::new(17);
        patch.load_hela_patch();
        let first = patch.particles(&camera, 1., 1.6, 2.1);
        assert!((patch.patch_elevation(&camera).unwrap() - 7.).abs() < 0.002);
        for species in [0., 1., 2., 3.] {
            assert!(first.chunks_exact(7).any(|row| row[6] == species));
        }
        let mut ids = std::collections::HashSet::new();
        for site in &patch.lipids {
            assert!(ids.insert((site.id.row, site.id.column, site.id.outer)));
        }
        camera.camera.position.x += 63.;
        assert!(!patch.particles(&camera, 1., 1.6, 2.1).is_empty());
        camera.camera.position.x += 100.;
        assert!(patch.particles(&camera, 1., 1.6, 2.1).is_empty());
        assert!(patch.patch_elevation(&camera).is_none());
        camera.visit_surface(17, false);
        assert_eq!(patch.particles(&camera, 1., 1.6, 2.1), first);
    }
}

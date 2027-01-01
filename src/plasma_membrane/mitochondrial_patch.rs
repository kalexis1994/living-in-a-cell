//! Stable material coordinates for both mitochondrial bilayers.
use super::{COLUMN_SPACING, Lipid, LipidId, PATCH_RADIUS, ROW_SPACING};
use crate::mitochondria::{Frame, GAP, HALF, Mitochondrion};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};

struct Patch<'a> {
    body: Mitochondrion,
    eye: Vec3,
    sites: &'a mut Vec<Lipid>,
}

impl Patch<'_> {
    fn ring(
        &mut self,
        row: i32,
        radius: f32,
        interval: Option<(f32, f32)>,
        frame: impl Fn(f32) -> Option<Frame>,
    ) {
        let count = (TAU * radius / COLUMN_SPACING).round().max(1.) as i32;
        let pitch = TAU / count as f32;
        let (first, end) = if let Some((angle, span)) = interval {
            let start = ((angle - span) / pitch).floor() as i32 - 1;
            (
                start,
                (((angle + span) / pitch).ceil() as i32 + 1).min(start + count),
            )
        } else {
            (0, count)
        };
        for index in first..end {
            let column = index.rem_euclid(count);
            for outer in [true, false] {
                let id = LipidId { row, column, outer };
                let mut random = id.variation(self.body.seed);
                let stagger = 0.5 * (row & 1) as f32 + if outer { 0.25 } else { 0. };
                let angle = (column as f32 + stagger + random.between(-0.16, 0.16)) * pitch;
                let Some((point, normal)) = frame(angle) else {
                    continue;
                };
                if point.distance_squared(self.eye) > PATCH_RADIUS.powi(2) {
                    continue;
                }
                let (point, normal) = self.body.world((point, normal));
                let mut lipid = Lipid::at_site(id, point, normal, &mut random);
                lipid.cholesterol = false;
                self.sites.push(lipid);
            }
        }
    }
}

pub(super) fn populate(body: Mitochondrion, eye: Vec3, sites: &mut Vec<Lipid>) {
    let eye = body.local(eye);
    let mut patch = Patch { body, eye, sites };
    let angle = eye.y.atan2(eye.z);
    let radial = eye.y.hypot(eye.z);
    for inner in [false, true] {
        let radius = body.radius - if inner { GAP } else { 0. };
        let half = HALF + radius * FRAC_PI_2;
        let rows = (half / ROW_SPACING).round() as i32;
        for i in -rows..rows {
            let ring = Mitochondrion::shell(radius, (i as f32 + 0.5) * half / rows as f32);
            if (eye.x - ring.x).powi(2) + (radial - ring.radius).powi(2) > PATCH_RADIUS.powi(2) {
                continue;
            }
            let span = if ring.radius > PATCH_RADIUS {
                (PATCH_RADIUS / ring.radius).asin()
            } else {
                TAU
            };
            patch.ring(
                i + if inner { 5000 } else { 0 },
                ring.radius,
                Some((angle, span)),
                |a| {
                    if inner && body.opening(ring.x, a) {
                        None
                    } else {
                        Some(ring.frame(a))
                    }
                },
            );
        }
    }
    for row in -5..=5 {
        for column in 0..12 {
            let tube = body.crista(row, column);
            if (eye.x - tube.x).abs() > PATCH_RADIUS + 21. {
                continue;
            }
            let axis = Vec3::new(0., tube.angle.sin(), tube.angle.cos());
            let local = eye - Vec3::X * tube.x;
            if local.dot(axis) < 0.
                || local.reject_from_normalized(axis).length() > PATCH_RADIUS + 21.
            {
                continue;
            }
            let rows = (tube.length() / ROW_SPACING).round() as i32;
            for i in 0..rows {
                let ring = tube.profile((i as f32 + 0.5) * tube.length() / rows as f32);
                let id = 10000 + ((row + 5) * 12 + column) * 512 + i;
                patch.ring(id, ring.radius, None, |a| Some(tube.frame(ring, a)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Explorer, cell_world::WorldScenery, plasma_membrane::PlasmaMembrane};
    use std::collections::HashMap;

    #[test]
    fn streaming_preserves_both_leaflets_and_stationary_frames() {
        let scene = WorldScenery::new(17);
        let mut world = Explorer::new();
        scene.visit_mitochondrion(&mut world, "mouth");
        let mut layer = PlasmaMembrane::mitochondrial_layer(&scene, 0);
        let mut initial = Vec::new();
        populate(scene.mitochondria[0], world.camera.position, &mut initial);
        let sites: HashMap<_, _> = initial.iter().map(|l| (l.id, l.center)).collect();
        assert_eq!(sites.len(), initial.len());
        for outer in [true, false] {
            for range in [-2000..2000, 3000..7000, 10000..90000] {
                assert!(
                    initial
                        .iter()
                        .any(|l| l.id.outer == outer && range.contains(&l.id.row))
                );
            }
        }
        world.camera.position -= Vec3::Z * 8.;
        layer.set_lipid_instancing(true);
        layer.set_gpu_motion(true);
        for t in [8., 8., 8.02] {
            layer.particles(&world, t, 1.7, 2.);
            assert!(!layer.density_samples().is_empty());
        }
        let mut count = 0;
        for lipid in &layer.lipids {
            if let Some(position) = sites.get(&lipid.id) {
                assert_eq!(*position, lipid.center);
                count += 1;
            }
        }
        assert!(count > 1000);
    }
}

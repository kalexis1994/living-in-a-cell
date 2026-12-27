//! Registered candidate grid and held-out centroids. See docs/perinuclear.md.
use super::{EndosomeField, GAP, weight};
use crate::morphology::Variation;
use glam::DVec3;

pub const RADIUS_NM: f64 = 80.;
pub const BIN_NM: f64 = 250.;
const GRID: &[u8] = include_bytes!("../../web/structures/hela_candidates.bin");
const OBSERVED: &[u8] = include_bytes!("../../web/structures/hela_centroids.bin");

pub struct Region {
    pub distances: Vec<f64>,
    pub requested: usize,
}

fn candidates() -> impl Iterator<Item = (DVec3, f64)> {
    GRID.chunks_exact(8).map(|b| {
        let value = |i: usize| i16::from_le_bytes([b[i], b[i + 1]]) as f64;
        (DVec3::new(value(0), value(2), value(4)), value(6))
    })
}

pub fn reference() -> impl Iterator<Item = (DVec3, f64, f64)> {
    OBSERVED.chunks_exact(24).map(|b| {
        let value = |i: usize| f32::from_le_bytes(b[i..i + 4].try_into().unwrap()) as f64;
        (
            DVec3::new(value(0), value(4), value(8)),
            value(12),
            value(20),
        )
    })
}

pub fn histogram(distances: impl Iterator<Item = f64>) -> Vec<u32> {
    let mut bins = vec![0; 9];
    for d in distances {
        bins[(d / BIN_NM) as usize] += 1;
    }
    bins
}

pub fn generate(seed: u32, uniform: bool) -> EndosomeField {
    let grid: Vec<_> = candidates().collect();
    let training = grid.iter().filter(|(p, _)| p.x < 0.).count();
    let count = reference().filter(|(p, _, _)| p.x < 0.).count();
    let requested = (count * grid.len() + training / 2) / training;
    let maximum = grid.iter().map(|(_, d)| *d).fold(0., f64::max);
    let mut random = Variation(seed);
    let mut centers = Vec::with_capacity(requested);
    let mut distances = Vec::with_capacity(requested);
    for _ in 0..requested * 1000 {
        let i = random.between(0., grid.len() as f32) as usize;
        let (center, d) = grid[i.min(grid.len() - 1)];
        let draw = random.between(0., 1.) as f64;
        if !uniform && draw >= weight(d, maximum) {
            continue;
        }
        if centers
            .iter()
            .all(|other| center.distance_squared(*other) >= (2. * RADIUS_NM + GAP).powi(2))
        {
            centers.push(center);
            distances.push(d);
            if centers.len() == requested {
                break;
            }
        }
    }
    EndosomeField {
        centers,
        seed,
        region: Some(Region {
            distances,
            requested,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quantiles(mut values: Vec<f64>) -> Vec<usize> {
        values.sort_by(f64::total_cmp);
        [0.25, 0.5, 0.75]
            .iter()
            .map(|q| values[((values.len() - 1) as f64 * q).round() as usize].round() as usize)
            .collect()
    }
    fn neighbors(points: &[DVec3]) -> Vec<f64> {
        points
            .iter()
            .enumerate()
            .filter(|(_, p)| p.x >= 0.)
            .map(|(i, p)| {
                points
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, q)| p.distance(*q))
                    .fold(f64::INFINITY, f64::min)
            })
            .collect()
    }
    #[test]
    fn registered_scene_preserves_molecular_identity() {
        use crate::{Explorer, plasma_membrane::PlasmaMembrane};
        let mut camera = Explorer::new();
        let mut membrane = PlasmaMembrane::new(17);
        for nucleus in [false, true] {
            let mesh = EndosomeField::region_mesh(nucleus);
            assert!(!mesh.is_empty() && mesh.len().is_multiple_of(9));
        }
        for uniform in [true, false] {
            let field = generate(742470, uniform);
            field.visit(&mut camera, 0, 4, 3.);
            eprintln!(
                "overview clearance {}",
                field.localize(&camera, &mut membrane, 3.)
            );
            let mut sample = |index, view| {
                field.visit(&mut camera, index, view, 3.);
                let h = field.localize(&camera, &mut membrane, 3.);
                assert!((h.abs() - 8.).abs() < 0.001);
                assert_eq!(field.nearest(&camera), index);
                let sites = membrane.particles(&camera, 3., 1.6, 2.1);
                for species in [0., 1., 2., 3.] {
                    assert!(sites.chunks_exact(7).any(|s| s[6] == species));
                }
                sites
            };
            let start = sample(0, 0);
            sample(field.count() - 1, 3);
            assert_eq!(start, sample(0, 0));
        }
    }
    #[test]
    fn validate_held_out_half() {
        let observed: Vec<_> = reference().map(|(p, _, _)| p).collect();
        let reference_bins =
            histogram(reference().filter(|(p, _, _)| p.x >= 0.).map(|(_, d, _)| d));
        let volume = histogram(candidates().filter(|(p, _)| p.x >= 0.).map(|(_, d)| d));
        eprintln!(
            "grid {volume:?} observed {reference_bins:?} NN {:?} radii {:?}",
            quantiles(neighbors(&observed)),
            quantiles(
                reference()
                    .filter(|(p, _, _)| p.x >= 0.)
                    .map(|(_, _, r)| r)
                    .collect()
            )
        );
        let grid: std::collections::HashSet<_> = candidates().map(|(p, _)| p.as_ivec3()).collect();
        for uniform in [true, false] {
            let mut totals = vec![0; volume.len()];
            let mut error = 0.;
            let mut occupancy = 0.;
            let mut nn = Vec::new();
            for seed in 742470..742480 {
                let field = generate(seed, uniform);
                assert_eq!(field.count(), field.requested());
                for (i, p) in field.centers.iter().enumerate() {
                    assert!(grid.contains(&p.as_ivec3()));
                    assert!(
                        field.centers[..i]
                            .iter()
                            .all(|q| p.distance(*q) >= 2. * RADIUS_NM + GAP)
                    );
                }
                let bins = histogram(
                    field
                        .centers
                        .iter()
                        .zip(&field.region.unwrap().distances)
                        .filter(|(p, _)| p.x >= 0.)
                        .map(|(_, d)| *d),
                );
                let total = bins.iter().sum::<u32>() as f64;
                let measured = reference_bins.iter().sum::<u32>() as f64;
                occupancy += (total - measured).abs();
                for (i, n) in bins.iter().enumerate() {
                    totals[i] += n;
                    error += (*n as f64 / total - reference_bins[i] as f64 / measured).abs() / 2.;
                }
                nn.extend(neighbors(&field.centers));
            }
            eprintln!(
                "uniform={uniform} bins {totals:?} TV {} count MAE {} NN {:?}",
                error / 10.,
                occupancy / 10.,
                quantiles(nn)
            );
        }
    }
}

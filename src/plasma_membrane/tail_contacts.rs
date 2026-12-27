//! Soft repulsion between neighboring chains in the same leaflet.
use super::Lipid;
use glam::Vec3;

const CONTACT_DISTANCE: f32 = 0.42;
const REPULSION: f32 = 32.;

#[derive(Default)]
pub(super) struct TailContacts {
    pub carbons: [[Vec3; 15]; 2],
    deviation: [f32; 2],
    pub impulses: [[Vec3; 5]; 2],
    pub touched: bool,
}

impl TailContacts {
    pub fn sample(lipid: &Lipid, time: f32) -> Self {
        let mut sample = Self::default();
        if !lipid.cholesterol {
            let (center, up) = lipid.frame(time);
            let forward = up.cross(lipid.tangent);
            for (chain, sites) in sample.carbons.iter_mut().enumerate() {
                for (site, local) in sites.iter_mut().zip(lipid.tail_carbons(chain)) {
                    *site = center + lipid.tangent * local.x + forward * local.y + up * local.z;
                }
                sample.deviation[chain] = chord_deviation(sites);
            }
        }
        sample
    }

    pub fn repel(&mut self, other: &mut Self, dt: f32) {
        for (left, a) in self.carbons.iter().enumerate() {
            for (right, b) in other.carbons.iter().enumerate() {
                // Only equal indices interact. The distance between corresponding
                // points on the two endpoint chords bounds all fifteen pairs.
                let reach = CONTACT_DISTANCE + self.deviation[left] + other.deviation[right];
                if separated(a, b, reach) {
                    continue;
                }
                // A span carries three carbons. Use its closest facing pair
                // once to avoid tripling pressure on parallel chains.
                for span in 0..5 {
                    let mut closest = CONTACT_DISTANCE * CONTACT_DISTANCE;
                    let mut direction = Vec3::ZERO;
                    for index in 3 * span..3 * span + 3 {
                        let delta = a[index] - b[index];
                        let squared = delta.length_squared();
                        if squared < closest {
                            closest = squared;
                            direction = delta;
                        }
                    }
                    if direction == Vec3::ZERO {
                        continue;
                    }
                    let impulse =
                        direction * (REPULSION * dt * (CONTACT_DISTANCE / closest.sqrt() - 1.));
                    self.impulses[left][span] += impulse;
                    other.impulses[right][span] -= impulse;
                    self.touched = true;
                    other.touched = true;
                }
            }
        }
    }
}

fn chord_deviation(sites: &[Vec3; 15]) -> f32 {
    let step = (sites[14] - sites[0]) / 14.;
    sites
        .iter()
        .enumerate()
        .map(|(i, site)| ((*site - sites[0]) - step * i as f32).length_squared())
        .fold(0., f32::max)
        .sqrt()
}

fn separated(a: &[Vec3; 15], b: &[Vec3; 15], reach: f32) -> bool {
    let start = a[0] - b[0];
    let change = (a[14] - b[14]) - start;
    let slope = start.dot(change);
    let squared = change.length_squared();
    let minimum = if slope >= 0. {
        start
    } else if -slope >= squared {
        start + change
    } else {
        start - change * (slope / squared)
    };
    minimum.length_squared() > (reach + 0.0001).powi(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chord_culling_keeps_grazing_and_bent_contacts() {
        let mut rejected = 0;
        for angle in 0..60 {
            let (sin, cos) = (angle as f32 * 0.105).sin_cos();
            let a = std::array::from_fn(|i| {
                Vec3::new(10100., 0.06 * (i as f32 * 1.1).sin(), i as f32 * 0.08)
            });
            for shift in 0..100 {
                let b = std::array::from_fn(|i| {
                    let t = i as f32 / 14.;
                    Vec3::new(
                        10100. + shift as f32 * 0.014 + t * sin,
                        0.12 * (t * std::f32::consts::PI).sin(),
                        t * cos,
                    )
                });
                if separated(
                    &a,
                    &b,
                    CONTACT_DISTANCE + chord_deviation(&a) + chord_deviation(&b),
                ) {
                    rejected += 1;
                    assert!(
                        a.iter()
                            .zip(b)
                            .all(|(p, q)| p.distance(q) > CONTACT_DISTANCE)
                    );
                }
            }
        }
        assert!(rejected > 1000);
    }
}

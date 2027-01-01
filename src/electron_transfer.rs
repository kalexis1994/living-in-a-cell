//! A slowed redox occupancy display, sampled from absolute simulation seconds.
use crate::complex_i::{ComplexI, Site, complex_position};
use crate::plasma_membrane::PlasmaMembrane;
use glam::{Vec3, vec3};
use wasm_bindgen::prelude::*;

// Structural labels, not nearest neighbors. EB (N1a) lies off this path.
const PATH: [&str; 8] = ["UA", "TA", "DB", "CB", "BB", "VA", "WA", "YA"];
const STEP: f32 = 0.95;
const ACCEPTOR: usize = 8;
pub struct Relay(Vec<Vec<(Vec3, f32)>>);

impl Relay {
    pub fn from_sites(sites: &[Site]) -> Result<Self, String> {
        let mut groups = Vec::new();
        for (label, expected) in PATH.into_iter().zip([31, 8, 4, 8, 8, 8, 8, 8]) {
            let atoms: Vec<_> = sites
                .iter()
                .filter(|a| a.chain == label)
                .map(|a| (a.position, a.element.radius_nm()))
                .collect();
            if atoms.len() != expected {
                return Err(format!("Missing relay cofactor {label}"));
            }
            groups.push(atoms);
        }
        let mut quinone = Vec::new();
        for row in include_str!("ubiquinone_7qsk.txt").lines() {
            let mut fields = row.split_whitespace();
            let radius = if fields.nth(1) == Some("O") {
                0.152
            } else {
                0.17
            };
            fields.next();
            let mut coordinate = || {
                fields
                    .next()
                    .and_then(|s| s.parse::<f32>().ok())
                    .ok_or("Invalid U10 site")
            };
            quinone.push((
                complex_position(vec3(coordinate()?, coordinate()?, coordinate()?)),
                radius,
            ));
        }
        groups.push(quinone);
        Ok(Self(groups))
    }
}

struct Transfer {
    carrier: usize,
    electron: usize,
    fraction: f32,
}
impl Transfer {
    fn at(seconds: f32) -> Self {
        let tick = (seconds / STEP).rem_euclid(20.);
        Self {
            carrier: (tick as usize % 10).min(ACCEPTOR),
            electron: tick as usize / 10,
            fraction: tick.fract(),
        }
    }
    fn occupancy(&self, index: usize) -> f32 {
        if self.carrier == ACCEPTOR {
            return f32::from(index == ACCEPTOR);
        }
        // Crossfade the donor and acceptor states without a particle trajectory.
        let t = ((self.fraction - 0.73) / 0.27).clamp(0., 1.);
        let transferred = t * t * (3. - 2. * t);
        if index == self.carrier {
            1. - transferred
        } else if index == self.carrier + 1 {
            transferred
        } else {
            0.
        }
    }
}

#[wasm_bindgen]
impl ComplexI {
    pub fn redox_state(&self, seconds: f32) -> Vec<u32> {
        let step = Transfer::at(seconds);
        vec![
            step.carrier as u32,
            step.electron as u32 + 1,
            (step.electron + usize::from(step.carrier == ACCEPTOR)) as u32,
        ]
    }
    pub fn redox_sites(&self, layer: &PlasmaMembrane, seconds: f32) -> Vec<f32> {
        let Some(body) = layer.mitochondrion else {
            return vec![];
        };
        let frame = body.respiratory_frame();
        let step = Transfer::at(seconds);
        let mut rows = Vec::with_capacity(1050);
        for (index, group) in self.relay.0.iter().enumerate() {
            let amount = step.occupancy(index);
            let base = match index {
                0 => vec3(0.87, 0.55, 0.19),
                ACCEPTOR if step.electron == 1 => vec3(0.48, 0.85, 0.4),
                ACCEPTOR => vec3(0.59, 0.39, 0.93),
                _ => vec3(0.32, 0.58, 0.73),
            };
            for (atom, (point, radius)) in group.iter().enumerate() {
                let active = if index == ACCEPTOR && atom >= 6 {
                    amount * 0.3
                } else {
                    amount
                };
                let color = base.lerp(vec3(1., 0.92, 0.29), active) * (0.74 + active * 1.4);
                rows.extend(frame.transform_point3(*point).to_array());
                rows.push(*radius);
                rows.extend(color.to_array());
            }
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transfers_one_electron_at_a_time_and_holds_product() {
        for tick in 0..20 {
            let state = Transfer::at((tick as f32 + 0.85) * STEP);
            assert_eq!(state.carrier, (tick % 10).min(8));
            assert_eq!(state.electron, tick / 10);
            assert!(((0..9).map(|i| state.occupancy(i)).sum::<f32>() - 1.).abs() < 1e-5);
        }
        assert_eq!(Transfer::at(20. * STEP).carrier, 0);
        assert!(!PATH.contains(&"EB"));
    }
}

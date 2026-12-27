//! Load-sensitive motor feeding a damped strand from both ends.
use crate::elastic_strand::{Compliance, ElasticStrand, Material, Tether};
use crate::morphology::Variation;
use glam::Vec3;

#[derive(serde::Deserialize)]
pub(super) struct Properties {
    pub dna: Dna,
    pub cohesin: Motor,
    pub rest_height_nm: f32,
    pub max_extension_nm: f32,
}
#[derive(serde::Deserialize)]
pub(super) struct Dna {
    #[serde(flatten)]
    material: Material,
    segment_nm: f32,
}
#[derive(serde::Deserialize)]
pub(super) struct Motor {
    contact: Compliance,
    feed_nm_per_second: f32,
    stall_load: f32,
    pub loading_seconds: f32,
    holding_seconds: f32,
    pub gate_half_width_nm: f32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Phase {
    Loading,
    Extruding,
    Holding,
    Relaxing,
}

pub(super) struct Response {
    pub contacts: [Tether; 2],
    noise: Variation,
    strand: ElasticStrand,
    pub motor: Motor,
    middle: usize,
    end: usize,
    feed: f32,
    pub limit: f32,
    pub age: f32,
    pub phase: Phase,
    accumulated: f64,
    release_rate: f32,
}
impl Response {
    pub fn new(dna: Dna, motor: Motor, limit: f32, arms: [f32; 2], seed: u32) -> Self {
        let mut lengths = Vec::new();
        let mut middle = 0;
        for (side, length) in arms.into_iter().enumerate() {
            let n = (length / dna.segment_nm).ceil().max(2.) as usize;
            lengths.extend(std::iter::repeat_n(length / n as f32, n));
            if side == 0 {
                middle = n;
            }
        }
        let end = lengths.len();
        let mut strand = ElasticStrand::new(lengths, dna.material);
        // The wrapped DNA adds inertia and drag at the shared nucleosome.
        const WRAPPED_PAIRS: usize = 147;
        strand.attach_length(middle, WRAPPED_PAIRS as f32 * crate::helix::RISE);
        let release_rate = dna.material.rigidity / (dna.material.drag_per_nm * arms[0] * arms[1]);
        Self {
            contacts: Default::default(),
            noise: Variation(seed),
            strand,
            motor,
            middle,
            end,
            feed: 0.,
            limit,
            age: 0.,
            phase: Phase::Loading,
            accumulated: 0.,
            release_rate,
        }
    }
    pub fn load(&self) -> f32 {
        (self.strand.force(0).length() + self.strand.force(self.end - 1).length()) * 0.5
            / self.motor.stall_load
    }
    // The mismatch from a uniform displacement gradient bends the free span.
    pub fn bow(&self, incoming: bool) -> f32 {
        let (a, b) = if incoming {
            (0, self.middle)
        } else {
            (self.middle, self.end)
        };
        let mid = (a + b) / 2;
        let t = (mid - a) as f32 / (b - a) as f32;
        self.strand.at(mid).x - self.strand.at(a).lerp(self.strand.at(b), t).x
    }
    pub fn extension(&self) -> f32 {
        self.strand.at(self.middle).x.clamp(0., self.limit)
    }
    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.age = 0.;
    }
    pub fn step(&mut self, seconds: f32, viscosity: f32) {
        const DT: f32 = 1. / 120.;
        self.accumulated += seconds as f64;
        while self.accumulated + 1e-9 >= DT as f64 {
            self.accumulated -= DT as f64;
            self.age += DT;
            match self.phase {
                Phase::Loading => {
                    if self.age >= self.motor.loading_seconds {
                        self.enter(Phase::Extruding);
                    }
                }
                Phase::Extruding => {
                    let speed = self.motor.feed_nm_per_second * (1. - self.load()).max(0.);
                    self.feed = (self.feed + DT * speed).min(self.limit);
                    if self.feed >= self.limit {
                        self.enter(Phase::Holding);
                    }
                }
                Phase::Holding => {
                    if self.age >= self.motor.holding_seconds {
                        self.enter(Phase::Relaxing);
                    }
                }
                Phase::Relaxing => {
                    self.feed *= (-DT * self.release_rate / viscosity).exp();
                    if self.feed < 0.01 && self.extension() < 0.02 && self.load() < 0.01 {
                        self.feed = 0.;
                        self.enter(Phase::Loading);
                    }
                }
            }
            let impulses = self.strand.advance(DT, [Vec3::X * self.feed; 2], viscosity);
            // Resolve the two signed reactions in the local frame of each contact.
            let reactions = [impulses.start.x / DT, impulses.end.x / DT];
            for (contact, reaction) in self.contacts.iter_mut().zip(reactions) {
                contact.advance(
                    &self.motor.contact,
                    -Vec3::Y * reaction,
                    self.noise.direction(),
                    DT,
                    viscosity,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unequal_linkers_pull_the_contacts_even_without_thermal_noise() {
        let mut recipe: serde_json::Value =
            serde_json::from_str(include_str!("../../../recipes/loop_extrusion.json")).unwrap();
        recipe["cohesin"]["contact"]["thermal_energy"] = 0.0.into();
        let properties: Properties = serde_json::from_value(recipe).unwrap();
        let mut response = Response::new(
            properties.dna,
            properties.cohesin,
            properties.max_extension_nm,
            [18., 47.],
            1,
        );
        response.step(0.5, 1.);
        assert_eq!(response.contacts[0].offset, Vec3::ZERO);
        response.step(1.5, 1.);
        let [left, right] = response.contacts.each_ref().map(|contact| contact.offset.y);
        assert!(left.abs() > 0.01 && right.abs() > 0.01);
        assert!((left - right).abs() > 0.001);
    }
}

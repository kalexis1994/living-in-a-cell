//! A buffered inner membrane and a representative respiratory chain per organelle.
use crate::{
    cell_world::WorldScenery,
    simulation_clock::{SimulationClock, TICKS_PER_SECOND},
};
use wasm_bindgen::prelude::*;

const PROTONS_PER_PAIR: f64 = 10.;
const PROTONS_PER_TURN: f64 = 8.;
const MV_PER_PH: f64 = 61.54;
const ELECTRICAL_SHARE: f64 = 0.86;
const STALL_MV: f64 = 148.;
const LEAK_PER_SECOND: f64 = 0.007;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Gradient {
    stored: f64,
    mv_per_proton: f64,
    electron_pairs: f64,
    returned: f64,
    leaked: f64,
}

impl Gradient {
    pub(crate) fn new(radius_nm: f32) -> Self {
        // Effective capacitance of a representative membrane patch.
        let mv_per_proton = 12. * 250. / f64::from(radius_nm);
        Self {
            stored: 155. / mv_per_proton,
            mv_per_proton,
            electron_pairs: 0.,
            returned: 0.,
            leaked: 0.,
        }
    }
    fn force(&self) -> f64 {
        self.stored * self.mv_per_proton
    }
    fn step(&mut self, activity: f64) {
        let dt = 1. / f64::from(TICKS_PER_SECOND);
        let force = self.force();
        let backpressure = ((205. - force) / 25.).clamp(0., 1.);
        let pairs = activity * backpressure * dt / 19.;
        let leak = self.stored * LEAK_PER_SECOND * dt;
        let flux = ((force - STALL_MV) / 30.).clamp(0., 1.) * PROTONS_PER_TURN / 12.;
        let through_motor = flux * dt;
        self.electron_pairs += pairs;
        self.returned += through_motor;
        self.leaked += leak;
        self.stored += pairs * PROTONS_PER_PAIR - leak - through_motor;
    }
    fn snapshot(&self) -> Vec<f64> {
        let force = self.force();
        // Phase coordinates in the existing animation clips, never wall time.
        vec![
            self.electron_pairs.fract() * 19.,
            self.returned / PROTONS_PER_TURN * 12.,
            force,
            force * ELECTRICAL_SHARE,
            force * (1. - ELECTRICAL_SHARE) / MV_PER_PH,
            self.electron_pairs * PROTONS_PER_PAIR,
            self.leaked,
        ]
    }
}

#[wasm_bindgen]
impl WorldScenery {
    pub fn advance_respiration(&mut self, clock: &SimulationClock, activity: f64) {
        if !activity.is_finite() {
            return;
        }
        let activity = activity.clamp(0., 1.);
        while self.respiratory_tick < clock.tick() {
            for gradient in &mut self.gradients {
                gradient.step(activity);
            }
            self.respiratory_tick += 1;
        }
    }
    pub fn respiratory_state(&self, index: usize) -> Vec<f64> {
        self.gradients
            .get(index)
            .map(Gradient::snapshot)
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gradient_drives_coasting_stall_and_recovery() {
        let mut g = Gradient::new(250.);
        let start = g.stored;
        for _ in 0..3600 {
            g.step(1.);
        }
        assert!(g.force() > 160. && g.returned > 8.);
        let running = g.clone();
        for _ in 0..2400 {
            g.step(0.);
        }
        assert!(g.returned > running.returned && g.force() < STALL_MV);
        let stopped = g.clone();
        for _ in 0..1200 {
            g.step(0.);
        }
        assert_eq!(g.returned, stopped.returned);
        assert_eq!(g.electron_pairs, running.electron_pairs);
        for _ in 0..3600 {
            g.step(1.);
        }
        assert!(g.returned > stopped.returned && g.force() > 160.);
        assert!(
            (start + g.electron_pairs * PROTONS_PER_PAIR - g.leaked - g.returned - g.stored).abs()
                < 1e-9
        );
    }
    #[test]
    fn camera_and_sampling_do_not_drive_respiration() {
        let mut clock = SimulationClock::new();
        let mut live = WorldScenery::new(17);
        let mut away = WorldScenery::new(17);
        for _ in 0..600 {
            clock.advance(1. / 60., || {});
            live.advance_respiration(&clock, 0.8);
        }
        away.advance_respiration(&clock, 0.8);
        assert_eq!(live.gradients, away.gradients);
        assert!(live.gradients.len() > 1 && live.gradients.iter().all(|g| g.returned > 0.));
        clock.set_paused(true);
        clock.advance(4., || {});
        live.advance_respiration(&clock, 0.);
        assert_eq!(live.gradients, away.gradients);
    }
}

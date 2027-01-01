//! Integer simulation time. Display cadence only determines how often work is requested.
use wasm_bindgen::prelude::*;

pub(crate) const TICKS_PER_SECOND: u32 = 120;
pub(crate) const STEP_SECONDS: f32 = 1. / TICKS_PER_SECOND as f32;

#[wasm_bindgen]
#[derive(Default)]
pub struct SimulationClock {
    tick: u64,
    pending: f64,
    paused: bool,
}

#[wasm_bindgen]
impl SimulationClock {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }
    pub fn seconds(&self) -> f64 {
        self.tick as f64 / TICKS_PER_SECOND as f64
    }
    pub fn pending_seconds(&self) -> f64 {
        self.pending.max(0.) / TICKS_PER_SECOND as f64
    }
}

impl SimulationClock {
    pub(crate) fn tick(&self) -> u64 {
        self.tick
    }
    pub(crate) fn advance(&mut self, elapsed: f64, mut step: impl FnMut()) -> bool {
        if self.paused || !elapsed.is_finite() || elapsed < 0. {
            return false;
        }
        self.pending += elapsed * TICKS_PER_SECOND as f64;
        // Yield between small batches. Leave the balance for the next call.
        let due = (self.pending + 1e-9).floor() as u64;
        let batch = due.min(4);
        for _ in 0..batch {
            step();
            self.tick += 1;
        }
        self.pending -= batch as f64;
        due > batch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frame_partition_and_stalls_preserve_ticks() {
        for rate in [1, 30, 60, 144] {
            let mut clock = SimulationClock::new();
            let mut calls = 0;
            for _ in 0..rate * 120 {
                clock.advance(1. / rate as f64, || calls += 1);
            }
            while clock.advance(0., || calls += 1) {}
            assert_eq!(calls, 14400);
            assert_eq!(clock.seconds(), 120.);
        }
    }
    #[test]
    fn pause_preserves_fraction_and_backlog() {
        let mut clock = SimulationClock::new();
        assert!(clock.advance(10.5 / 120., || {}));
        clock.set_paused(true);
        assert!(!clock.advance(500., || panic!()));
        assert_eq!(clock.tick, 4);
        clock.set_paused(false);
        while clock.advance(0., || {}) {}
        clock.advance(0.5 / 120., || {});
        assert_eq!(clock.tick, 11);
    }
}

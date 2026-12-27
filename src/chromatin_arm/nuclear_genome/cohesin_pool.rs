//! Shared nuclear inventory. Only occupied sites need mechanical integration.
use super::{extrusion::Site, loop_motor::Phase};
use crate::{event_queue::EventQueue, simulation_clock::TICKS_PER_SECOND};
use std::collections::VecDeque;

#[derive(serde::Deserialize)]
struct Recipe {
    pool: Settings,
}

#[derive(serde::Deserialize)]
struct Settings {
    capacity: usize,
    recovery_seconds: [f32; 2],
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Event {
    Detach,
    StartExtrusion,
    ReleaseFeed,
    Request,
}

struct Inventory {
    free: VecDeque<usize>,
    waiting: VecDeque<usize>,
    assigned: Vec<Option<usize>>,
    active: Vec<usize>,
}

impl Inventory {
    fn new(sites: usize, capacity: usize) -> Self {
        Self {
            free: (1..=capacity).collect(),
            waiting: VecDeque::new(),
            assigned: vec![None; sites],
            active: Vec::with_capacity(capacity),
        }
    }

    fn bind_next(&mut self) -> Option<usize> {
        if self.free.is_empty() {
            return None;
        }
        let site = self.waiting.pop_front()?;
        assert!(self.assigned[site].is_none());
        self.assigned[site] = self.free.pop_front();
        self.active.push(site);
        Some(site)
    }

    fn detach(&mut self, site: usize) {
        let molecule = self.assigned[site]
            .take()
            .expect("Detached an unoccupied site");
        let index = self.active.iter().position(|&id| id == site).unwrap();
        self.active.swap_remove(index);
        self.free.push_back(molecule);
    }
}

pub(super) struct CohesinPool {
    seed: u32,
    settings: Settings,
    tick: u64,
    events: EventQueue<Event>,
    inventory: Inventory,
}

fn ticks(seconds: f32) -> u64 {
    ((seconds * TICKS_PER_SECOND as f32).round() as u64).max(1)
}

// One independent sample per site and cycle, unaffected by other sites or views.
fn eligibility(seed: u32, cycle: u64, [min, max]: [f32; 2]) -> u64 {
    let mut key = (seed as u64 ^ 0x434f_4845_5349_4e00)
        .wrapping_add(cycle.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    key = (key ^ (key >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    key = (key ^ (key >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    let fraction = ((key ^ (key >> 31)) >> 40) as f32 / 16777216.;
    ticks(min + (max - min) * fraction)
}

impl CohesinPool {
    pub fn new(seed: u32, sites: &mut [Site]) -> Self {
        let Recipe { pool: settings } =
            serde_json::from_str(include_str!("../../../recipes/loop_extrusion.json")).unwrap();
        let mut pool = Self {
            seed,
            tick: 0,
            events: EventQueue::new(sites.len()),
            inventory: Inventory::new(sites.len(), settings.capacity),
            settings,
        };
        for (id, site) in sites.iter().enumerate() {
            let first = eligibility(site.model.seed, 0, [0., 8.]);
            pool.events.schedule(first, 1, id, Event::Request);
        }
        for _ in 0..8 * TICKS_PER_SECOND {
            pool.step(sites, 1.);
        }
        pool
    }

    pub fn molecule_seed(&self, id: usize) -> Option<u32> {
        self.inventory.assigned[id]
            .map(|number| self.seed ^ (number as u32).wrapping_mul(2654435761))
    }

    pub fn status(&self, id: usize) -> [f32; 4] {
        [
            self.inventory.assigned[id].unwrap_or_default() as f32,
            self.inventory.free.len() as f32,
            self.settings.capacity as f32,
            self.inventory.waiting.len() as f32,
        ]
    }

    pub fn step(&mut self, sites: &mut [Site], viscosity: f32) {
        self.tick += 1;
        while let Some((id, event)) = self.events.pop_due(self.tick) {
            let model = &mut sites[id].model;
            let response = &mut model.response;
            match event {
                Event::Detach => {
                    self.inventory.detach(id);
                    response.contacts = Default::default();
                    response.cycles += 1;
                    response.enter(Phase::Recovering);
                    let delay =
                        eligibility(model.seed, response.cycles, self.settings.recovery_seconds);
                    self.events
                        .schedule(self.tick + delay, 1, id, Event::Request);
                }
                Event::Request => {
                    response.enter(Phase::Waiting);
                    self.inventory.waiting.push_back(id);
                }
                Event::StartExtrusion => response.enter(Phase::Extruding),
                Event::ReleaseFeed => response.enter(Phase::Relaxing),
            }
        }
        // Arbitrate only after every release and request at this tick is known.
        while let Some(id) = self.inventory.bind_next() {
            let response = &mut sites[id].model.response;
            response.enter(Phase::Loading);
            self.events.schedule(
                self.tick + ticks(response.motor.loading_seconds),
                0,
                id,
                Event::StartExtrusion,
            );
        }
        for &id in &self.inventory.active {
            let response = &mut sites[id].model.response;
            let previous = response.phase;
            response.step(viscosity);
            if previous != response.phase {
                let (seconds, event) = match response.phase {
                    Phase::Holding => (response.motor.holding_seconds, Event::ReleaseFeed),
                    Phase::Departing => (response.motor.departure_seconds, Event::Detach),
                    _ => unreachable!("Unexpected mechanical transition"),
                };
                self.events
                    .schedule(self.tick + ticks(seconds), 0, id, event);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simultaneous_claims_sleep_until_a_unique_unit_is_returned() {
        for count in [46, 460, 4600] {
            let mut inventory = Inventory::new(count, 30);
            let mut queue = EventQueue::new(count);
            for id in (0..count).rev() {
                queue.schedule(1, 1, id, Event::Request);
            }
            while let Some((id, _)) = queue.pop_due(1) {
                inventory.waiting.push_back(id);
            }
            for id in 0..30 {
                assert_eq!(inventory.bind_next(), Some(id));
            }
            assert_eq!(inventory.waiting.len(), count - 30);
            let start = std::time::Instant::now();
            for tick in 2..14402 {
                assert!(std::hint::black_box(&mut queue).pop_due(tick).is_none());
                assert_eq!(std::hint::black_box(&mut inventory).bind_next(), None);
            }
            println!(
                "{count} candidates, idle arbitration: {:?}, peak pending requests: {count}",
                start.elapsed()
            );
            for expected in 30..count {
                let previous = expected - 30;
                let unit = inventory.assigned[previous].unwrap();
                inventory.detach(previous);
                assert!(inventory.assigned[previous].is_none());
                assert_eq!(inventory.bind_next(), Some(expected));
                assert_eq!(inventory.assigned[expected], Some(unit));
            }
            assert!(inventory.waiting.is_empty());
            assert_eq!(inventory.active.len(), 30);
        }
    }

    #[test]
    fn eligibility_depends_only_on_site_and_cycle() {
        let draw = |seed, cycle| eligibility(seed, cycle, [0.5, 2.5]);
        let first = draw(17, 1);
        assert_ne!(first, draw(18, 1));
        assert_ne!(first, draw(17, 2));
        assert_eq!(first, draw(17, 1));
    }
}

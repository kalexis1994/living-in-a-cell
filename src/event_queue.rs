//! One outstanding deadline per stable process slot. Replacing a deadline
//! invalidates the old heap entry without searching through sleeping processes.
use std::{cmp::Reverse, collections::BinaryHeap};

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Deadline<E> {
    tick: u64,
    priority: u8,
    process: usize,
    generation: u64,
    event: E,
}

pub(crate) struct EventQueue<E> {
    deadlines: BinaryHeap<Reverse<Deadline<E>>>,
    generations: Vec<u64>,
}

impl<E: Ord> EventQueue<E> {
    pub fn new(processes: usize) -> Self {
        Self {
            deadlines: BinaryHeap::new(),
            generations: vec![0; processes],
        }
    }

    pub fn cancel(&mut self, process: usize) {
        self.generations[process] += 1;
    }

    pub fn schedule(&mut self, tick: u64, priority: u8, process: usize, event: E) {
        self.cancel(process);
        self.deadlines.push(Reverse(Deadline {
            tick,
            priority,
            process,
            generation: self.generations[process],
            event,
        }));
    }

    pub fn pop_due(&mut self, tick: u64) -> Option<(usize, E)> {
        while self.deadlines.peek()?.0.tick <= tick {
            let Reverse(next) = self.deadlines.pop()?;
            if next.generation == self.generations[next.process] {
                return Some((next.process, next.event));
            }
        }
        None
    }
}

#[test]
fn deadlines_obey_priority_identity_cancellation_and_replacement() {
    let mut queue = EventQueue::new(5);
    for id in (0..5).rev() {
        queue.schedule(4, 1, id, 'a');
    }
    queue.schedule(4, 0, 3, 'b');
    queue.schedule(5, 0, 1, 'c');
    queue.cancel(0);
    assert_eq!(queue.pop_due(3), None);
    assert_eq!(queue.pop_due(4), Some((3, 'b')));
    assert_eq!(queue.pop_due(4), Some((2, 'a')));
    assert_eq!(queue.pop_due(4), Some((4, 'a')));
    assert_eq!(queue.pop_due(4), None);
    assert_eq!(queue.pop_due(5), Some((1, 'c')));
    assert_eq!(queue.pop_due(6), None);
}

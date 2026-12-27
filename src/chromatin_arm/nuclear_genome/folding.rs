//! A domain is a seeded run of folded tiles, a gradual opening, a sparse
//! stretch and a closing ramp. Every path has the same two boundary ports.
use super::{CAPACITY, Variation, slot, territory_cell};
use glam::IVec3;

pub(super) const OPEN: usize = 0;
pub(super) const COMPACT: usize = 1;
const VARIANTS: usize = 8;
const BASE_FOLDS: usize = 2 + 2 * VARIANTS;

pub(super) fn variant(kind: usize, random: &mut Variation) -> usize {
    if kind > COMPACT {
        return kind;
    }
    BASE_FOLDS + 2 * (random.between(0., VARIANTS as f32) as usize) + kind
}

// Move an elbow across its unit square if the opposite corner is free.
// In dense regions, reconnect two parallel edges and reverse the inner
// subpath instead. Neither operation changes the endpoints or core count.
fn vary_path(path: &mut [IVec3], random: &mut Variation) {
    let mut occupied = [false; CAPACITY];
    for &point in path.iter() {
        occupied[slot(point)] = true;
    }
    for _ in 0..path.len() * 6 {
        let i = random.between(1., (path.len() - 1) as f32) as usize;
        let a = path[i - 1];
        let b = path[i];
        let c = path[i + 1];
        let corner = a + c - b;
        if (a - c).length_squared() == 2 && !occupied[slot(corner)] {
            occupied[slot(b)] = false;
            occupied[slot(corner)] = true;
            path[i] = corner;
        } else {
            let end = (i + 48).min(path.len() - 1);
            for j in i + 2..end {
                if (path[j] - a).length_squared() == 1 && (path[j + 1] - b).length_squared() == 1 {
                    path[i..=j].reverse();
                    break;
                }
            }
        }
    }
}

const EMPTY: u16 = u16::MAX;

pub(super) struct Fold {
    pub path: Vec<IVec3>,
    inverse: [u16; CAPACITY],
}

impl Fold {
    pub fn ordinal(&self, cell: IVec3) -> Option<usize> {
        let value = self.inverse[slot(cell)];
        (value != EMPTY).then_some(value as usize)
    }

    pub fn catalog() -> Vec<Self> {
        let full: [_; CAPACITY] = std::array::from_fn(|i| territory_cell(i, 3).as_ivec3());
        (0..BASE_FOLDS + 2 * VARIANTS)
            .map(|index| {
                let kind = if index < BASE_FOLDS { index } else { index % 2 };
                let mut random = Variation(0x9275240d ^ (index as u32).wrapping_mul(0x9e37_79b9));
                let mut path = Vec::with_capacity(CAPACITY);
                for octant in 0..8 {
                    // Every 2x2x2 Hilbert subpath begins and ends on adjacent
                    // sites. A shortcut keeps both ports and removes six turns.
                    let closed = match kind {
                        OPEN => 0,
                        COMPACT => 8,
                        _ => {
                            let ramp = [1, 2, 3, 4, 4, 5, 6, 7][octant];
                            if kind % 2 == 0 { 8 - ramp } else { ramp }
                        }
                    };
                    let mut ranks = [0, 1, 2, 3, 4, 5, 6, 7];
                    for i in (1..8).rev() {
                        let other = random.between(0., (i + 1) as f32) as usize;
                        ranks.swap(i, other);
                    }
                    for (cell, rank) in ranks.into_iter().enumerate() {
                        let first = octant * 64 + cell * 8;
                        if rank < closed {
                            path.extend_from_slice(&full[first..first + 8]);
                        } else {
                            path.extend([full[first], full[first + 7]]);
                        }
                    }
                }
                vary_path(&mut path, &mut random);
                let mut inverse = [EMPTY; CAPACITY];
                for (index, &point) in path.iter().enumerate() {
                    inverse[slot(point)] = index as u16;
                }
                Self { path, inverse }
            })
            .collect()
    }
}

pub(super) fn layout(seed: u32, count: usize, folds: &[Fold]) -> Vec<usize> {
    let mut random = Variation(seed ^ 0xa81f_049b);
    let mut plan = Vec::new();
    let mut remaining = count;
    while remaining > 0 {
        let compact = random.between(4., 8.) as usize;
        let open = random.between(1., 3.) as usize;
        let opening = 2 + 2 * (random.between(0., VARIANTS as f32) as usize);
        let closing = 3 + 2 * (random.between(0., VARIANTS as f32) as usize);
        let domain = std::iter::repeat_n(COMPACT, compact)
            .chain([opening])
            .chain(std::iter::repeat_n(OPEN, open))
            .chain([closing]);
        for kind in domain {
            plan.push(kind);
            remaining = remaining.saturating_sub(folds[kind].path.len());
            if remaining == 0 {
                break;
            }
        }
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn open_and_compact_routes_each_have_distinct_variants() {
        let folds = Fold::catalog();
        for kind in [OPEN, COMPACT] {
            let paths: std::collections::HashSet<_> = (0..VARIANTS)
                .map(|i| &folds[BASE_FOLDS + 2 * i + kind].path)
                .collect();
            assert_eq!(paths.len(), VARIANTS);
        }
    }

    #[test]
    fn all_folds_retain_ports_unique_sites_and_face_continuity() {
        let folds = Fold::catalog();
        for (kind, fold) in folds.iter().enumerate() {
            let expected = match if kind < BASE_FOLDS { kind } else { kind % 2 } {
                OPEN => 128,
                COMPACT => 512,
                _ => 320,
            };
            assert_eq!(fold.path.len(), expected);
            assert_eq!(fold.path.first(), folds[COMPACT].path.first());
            assert_eq!(fold.path.last(), folds[COMPACT].path.last());
            for (i, &cell) in fold.path.iter().enumerate() {
                assert_eq!(fold.ordinal(cell), Some(i));
            }
            assert!(
                fold.path
                    .windows(2)
                    .all(|pair| (pair[1] - pair[0]).abs().element_sum() == 1)
            );
            assert_eq!(
                fold.inverse.iter().filter(|&&i| i != EMPTY).count(),
                expected
            );
        }
    }
}

//! Small coordinated torsional modes of wrapped 1KX5 base pairs.
//! Both strands share a local axis. End pairs are pinned to the linker frames.
use glam::{Quat, Vec3};

struct Pair {
    center: Vec3,
    axis: Vec3,
    envelope: f32,
}

pub(super) struct WrappedDna {
    assignment: Vec<Option<usize>>,
    pairs: Vec<Pair>,
}

impl WrappedDna {
    pub fn new(records: &[&str], path: &[Vec3]) -> Result<Self, String> {
        let mut assignment = Vec::with_capacity(records.len());
        for line in records {
            let direction = match &line[21..22] {
                "I" => 1,
                "J" => -1,
                _ => {
                    assignment.push(None);
                    continue;
                }
            };
            let residue = line[22..26]
                .trim()
                .parse::<i32>()
                .map_err(|_| "Invalid wrapped DNA residue")?;
            if !(-73..=73).contains(&residue) {
                return Err("Unexpected wrapped DNA residue".into());
            }
            assignment.push(Some((73 + direction * residue) as usize));
        }
        let last = path.len() - 1;
        let pairs = path
            .iter()
            .enumerate()
            .map(|(i, &center)| {
                let axis =
                    (path[(i + 3).min(last)] - path[i.saturating_sub(3)]).normalize_or_zero();
                let t = (i.min(last - i) as f32 / 7.).min(1.);
                Pair {
                    center,
                    axis,
                    envelope: t * t * (3. - 2. * t),
                }
            })
            .collect();
        Ok(Self { assignment, pairs })
    }
    pub fn displaced(
        &self,
        atom: usize,
        point: Vec3,
        time: f32,
        phase: f32,
        amplitude: f32,
    ) -> Vec3 {
        let Some(&Some(index)) = self.assignment.get(atom) else {
            return point;
        };
        let pair = &self.pairs[index];
        let weight = pair.envelope * amplitude;
        if weight == 0. {
            return point;
        }
        let slow = (time * 4.6 + phase + index as f32 * 0.24).sin();
        let fast = (time * 8.1 - phase - index as f32 * 0.41).sin();
        let turn = Quat::from_axis_angle(pair.axis, weight * (0.032 * slow + 0.015 * fast));
        pair.center + turn * (point - pair.center) + pair.axis * (weight * 0.009 * fast)
    }
}

#[test]
fn opposite_strands_share_a_frame_and_both_ends_are_fixed() {
    let pdb = include_str!("../../web/structures/1KX5.pdb");
    let records: Vec<_> = pdb.lines().filter(|l| l.starts_with("ATOM  ")).collect();
    let path: Vec<_> = (0..147)
        .map(|i| Vec3::Z * (i as f32 - 73.) * 0.34)
        .collect();
    let dna = WrappedDna::new(&records, &path).unwrap();
    let find = |ch: &str, n: &str| {
        records
            .iter()
            .position(|l| &l[21..22] == ch && l[22..26].trim() == n)
            .unwrap()
    };
    let a = find("I", "2");
    let b = find("J", "-2");
    let offset = |atom, p| dna.displaced(atom, p, 0.7, 0.2, 1.);
    assert_eq!(dna.assignment[a], dna.assignment[b]);
    let left = offset(a, Vec3::Y);
    let right = offset(b, -Vec3::Y);
    assert!((left.distance(right) - 2.).abs() < 1e-5 && left.distance(Vec3::Y) > 0.001);
    for ch in ["I", "J"] {
        for n in ["-73", "73"] {
            assert_eq!(offset(find(ch, n), Vec3::X), Vec3::X);
        }
    }
}

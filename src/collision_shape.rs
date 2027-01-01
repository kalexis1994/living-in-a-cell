//! A shared sphere hierarchy over rigid local geometry, in nanometers.
use glam::{Mat3, Vec3};

struct Node {
    center: Vec3,
    radius: f32,
    children: Option<[usize; 2]>,
}

pub struct CollisionShape {
    nodes: Vec<Node>,
}

impl CollisionShape {
    pub fn new(mut spheres: Vec<(Vec3, f32)>) -> Self {
        let mut shape = Self {
            nodes: Vec::with_capacity(2 * spheres.len()),
        };
        shape.build(&mut spheres);
        shape
    }

    fn build(&mut self, spheres: &mut [(Vec3, f32)]) -> usize {
        let index = self.nodes.len();
        let mut low = spheres[0].0;
        let mut high = low;
        for &(point, _) in spheres.iter() {
            low = low.min(point);
            high = high.max(point);
        }
        let center = (low + high) * 0.5;
        let radius = spheres
            .iter()
            .map(|(point, r)| center.distance(*point) + r)
            .fold(0., f32::max);
        self.nodes.push(Node {
            center,
            radius,
            children: None,
        });
        if spheres.len() > 1 {
            let axis = (high - low).max_position();
            let mid = spheres.len() / 2;
            spheres.select_nth_unstable_by(mid, |a, b| a.0[axis].total_cmp(&b.0[axis]));
            let (left, right) = spheres.split_at_mut(mid);
            self.nodes[index].children = Some([self.build(left), self.build(right)]);
        }
        index
    }

    // Surface clearance from a finite shaft. The direction must be normalized.
    pub fn shaft_clearance(&self, base: Vec3, axis: Vec3, length: f32, limit: f32) -> f32 {
        fn visit(
            nodes: &[Node],
            index: usize,
            base: Vec3,
            axis: Vec3,
            length: f32,
            best: &mut f32,
        ) {
            let node = &nodes[index];
            let offset = node.center - base;
            let delta = offset - axis * offset.dot(axis).clamp(0., length);
            if delta.length_squared() >= (node.radius + *best).powi(2) {
                return;
            }
            match node.children {
                Some(children) => {
                    for child in children {
                        visit(nodes, child, base, axis, length, best);
                        if *best == 0. {
                            break;
                        }
                    }
                }
                None => *best = (delta.length() - node.radius).max(0.),
            }
        }
        let mut best = limit;
        visit(&self.nodes, 0, base, axis, length, &mut best);
        best
    }

    // Express B in A's frame. Only intersecting branches reach individual spheres.
    pub fn penetration(&self, other: &Self, translation: Vec3, rotation: Mat3) -> Vec3 {
        let mut query = ContactQuery {
            a: self,
            b: other,
            translation,
            rotation,
            depth: 0.,
            separation: Vec3::ZERO,
        };
        query.visit(0, 0);
        query.separation
    }
}

struct ContactQuery<'a> {
    a: &'a CollisionShape,
    b: &'a CollisionShape,
    translation: Vec3,
    rotation: Mat3,
    depth: f32,
    separation: Vec3,
}

impl ContactQuery<'_> {
    fn visit(&mut self, i: usize, j: usize) {
        let a = &self.a.nodes[i];
        let b = &self.b.nodes[j];
        let delta = a.center - (self.translation + self.rotation * b.center);
        let sum = a.radius + b.radius;
        if sum <= self.depth || delta.length_squared() >= (sum - self.depth).powi(2) {
            return;
        }
        match (a.children, b.children) {
            (Some(children), _) if b.children.is_none() || a.radius >= b.radius => {
                for child in children {
                    self.visit(child, j);
                }
            }
            (_, Some(children)) => {
                for child in children {
                    self.visit(i, child);
                }
            }
            (None, None) => {
                self.depth = sum - delta.length();
                self.separation = delta.try_normalize().unwrap_or(Vec3::X) * (self.depth + 0.001);
            }
            _ => unreachable!(),
        }
    }
}

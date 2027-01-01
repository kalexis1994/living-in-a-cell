//! Local overdamped rigid-body diffusion. Lengths in nm, time in seconds.
use crate::collision_shape::CollisionShape;
use glam::{Mat3, Quat, Vec3};
use std::rc::Rc;

const STEP_HZ: f32 = 60.;
const EMPTY: usize = usize::MAX;

#[derive(Clone, Copy)]
pub struct Motion {
    pub offset: Vec3,
    pub rotation: Quat,
    stream: u32,
}

impl Motion {
    pub fn new(seed: u32) -> Self {
        Self {
            offset: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            stream: seed.max(1),
        }
    }

    // Three independent sums of four centered uniforms, approximately normal.
    fn noise(&mut self) -> Vec3 {
        let mut sum = Vec3::ZERO;
        for _ in 0..4 {
            let mut bits = self.stream;
            bits ^= bits << 13;
            bits ^= bits >> 17;
            bits ^= bits << 5;
            self.stream = bits;
            sum += Vec3::new(
                (bits & 1023) as f32,
                ((bits >> 10) & 1023) as f32,
                ((bits >> 20) & 1023) as f32,
            );
        }
        (sum - Vec3::splat(2046.)) * (3_f32.sqrt() / 1024.)
    }
}

pub struct Particle<T> {
    pub data: T,
    pub shape: Option<Rc<CollisionShape>>,
    pub orientation: Quat,
    pub home: Vec3,
    pub radius: f32,
    pub travel: f32,
    pub motion: Motion,
}

struct LocalBody {
    index: usize,
    home: Vec3,
    position: Vec3,
    mobility: f32,
    radius: f32,
    reach: f32,
    next: usize,
    last_change: usize,
}

impl LocalBody {
    fn constrain(&mut self) {
        self.position = self.home + (self.position - self.home).clamp_length_max(self.reach);
    }
}

pub struct BrownianField {
    range: f32,
    diffusivity_at_one_nm: f32,
    tick: Option<u64>,
    bodies: Vec<LocalBody>,
    heads: Vec<usize>,
    pairs: Vec<(usize, usize)>,
}

impl BrownianField {
    pub fn new(range: f32, diffusivity_at_one_nm: f32) -> Self {
        Self {
            range,
            diffusivity_at_one_nm,
            tick: None,
            bodies: vec![],
            heads: vec![],
            pairs: vec![],
        }
    }

    pub fn suspend(&mut self) {
        self.tick = None;
    }

    pub fn advance<T>(&mut self, particles: &mut [Particle<T>], eye: Vec3, seconds: f32) {
        let tick = (seconds * STEP_HZ).round() as u64;
        let elapsed = tick.saturating_sub(self.tick.replace(tick).unwrap_or(tick));
        if elapsed == 0 {
            return;
        }
        let diameter = 2. * particles.iter().map(|p| p.radius).fold(0.1, f32::max);
        let halo = self.range + diameter;
        self.bodies.clear();
        for (index, particle) in particles.iter_mut().enumerate() {
            let distance_squared = particle.home.distance_squared(eye);
            if distance_squared > (self.range + diameter * 0.5 + particle.radius).powi(2) {
                particle.motion.offset = Vec3::ZERO;
                continue;
            }
            // The mobile volume ends before the passive collision shell.
            let remaining = (self.range - distance_squared.sqrt()).max(0.);
            let reach = particle.travel.min(remaining * 0.5);
            let fraction = (remaining / 6.).min(1.);
            let mobility = fraction * fraction / particle.radius;
            self.bodies.push(LocalBody {
                index,
                home: particle.home,
                position: particle.home + particle.motion.offset,
                radius: particle.radius,
                mobility,
                reach,
                next: EMPTY,
                last_change: 0,
            });
        }
        if !self.bodies.iter().any(|body| body.mobility > 0.) {
            for body in &self.bodies {
                particles[body.index].motion.offset = Vec3::ZERO;
            }
            return;
        }
        // Drop excess time after a stall instead of accumulating frame debt.
        for _ in 0..elapsed.min(4) {
            for body in &mut self.bodies {
                body.last_change = 0;
                if body.mobility > 0. {
                    let motion = &mut particles[body.index].motion;
                    let sigma = (2. * self.diffusivity_at_one_nm * body.mobility / STEP_HZ).sqrt();
                    body.position += (motion.noise() * sigma).clamp_length_max(body.radius * 0.4);
                    let angle = motion.noise() * (sigma * 0.75_f32.sqrt() / body.radius);
                    motion.rotation = (Quat::from_scaled_axis(angle) * motion.rotation).normalize();
                }
                body.constrain();
            }
            self.find_contacts(eye, halo, diameter);
            for pass in 0..5 {
                let mut changed = false;
                for &(i, j) in &self.pairs {
                    let (previous, rest) = self.bodies.split_at_mut(i);
                    let (a, b) = (&mut rest[0], &mut previous[j]);
                    if a.last_change.max(b.last_change) < pass {
                        continue;
                    }
                    if separate(a, b, particles) {
                        a.last_change = pass + 1;
                        b.last_change = pass + 1;
                        changed = true;
                    }
                }
                if !changed {
                    break;
                }
            }
        }
        for body in &self.bodies {
            particles[body.index].motion.offset = body.position - body.home;
        }
    }

    // Insert each sphere after querying its neighbors so pairs occur only once.
    fn find_contacts(&mut self, eye: Vec3, halo: f32, diameter: f32) {
        let padding = diameter * 0.1;
        // Cap grid dimensions even for populations of tiny particles.
        let width = ((diameter + padding) * 0.5).max(halo / 16.);
        let side = (2. * halo / width).ceil() as usize + 6;
        self.heads.resize(side.pow(3), EMPTY);
        self.heads.fill(EMPTY);
        self.pairs.clear();
        for i in 0..self.bodies.len() {
            let a = &self.bodies[i];
            let local = (a.position - eye + Vec3::splat(halo)) / width + Vec3::splat(3.);
            let search = Vec3::splat((a.radius + diameter * 0.5 + padding) / width);
            let [left, bottom, back] = (local - search).as_uvec3().to_array().map(|v| v as usize);
            let [right, top, front] = (local + search).as_uvec3().to_array().map(|v| v as usize);
            for z in back..=front {
                for y in bottom..=top {
                    let row = side * (y + side * z);
                    for &head in &self.heads[row + left..=row + right] {
                        let mut j = head;
                        while j != EMPTY {
                            let b = &self.bodies[j];
                            if a.mobility + b.mobility > 0.
                                && a.position.distance_squared(b.position)
                                    < (a.radius + b.radius + padding).powi(2)
                            {
                                self.pairs.push((i, j));
                            }
                            j = b.next;
                        }
                    }
                }
            }
            let [x, y, z] = local.as_uvec3().to_array().map(|v| v as usize);
            let center = x + side * (y + side * z);
            self.bodies[i].next = self.heads[center];
            self.heads[center] = i;
        }
    }
}

fn separate<T>(a: &mut LocalBody, b: &mut LocalBody, particles: &[Particle<T>]) -> bool {
    let delta = a.position - b.position;
    let contact = a.radius + b.radius;
    if delta.length_squared() >= contact * contact {
        return false;
    }
    let first = &particles[a.index];
    let second = &particles[b.index];
    let correction = match (&first.shape, &second.shape) {
        (Some(left), Some(right)) => {
            let frame = Mat3::from_quat(first.motion.rotation * first.orientation);
            let inverse = frame.transpose();
            let other = Mat3::from_quat(second.motion.rotation * second.orientation);
            let local = left.penetration(right, inverse * -delta, inverse * other);
            if local == Vec3::ZERO {
                return false;
            }
            frame * local
        }
        _ => delta.try_normalize().unwrap_or(Vec3::X) * (contact - delta.length() + 0.001),
    };
    let share = a.mobility / (a.mobility + b.mobility);
    a.position += correction * share;
    b.position -= correction * (1. - share);
    a.constrain();
    b.constrain();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sphere(x: f32, radius: f32) -> Particle<()> {
        Particle {
            data: (),
            shape: None,
            orientation: Quat::IDENTITY,
            home: Vec3::X * x,
            radius,
            travel: 3.,
            motion: Motion::new(713),
        }
    }

    #[test]
    fn empty_and_inactive_regions_skip_grid_construction() {
        let mut field = BrownianField::new(28., 0.65);
        field.advance::<()>(&mut [], Vec3::ZERO, 0.);
        field.advance::<()>(&mut [], Vec3::ZERO, 1.);
        field.advance(&mut [sphere(80., 0.15)], Vec3::ZERO, 2.);
        assert!(field.heads.is_empty());
    }

    #[test]
    fn rotation_changes_contact_without_changing_outer_bounds() {
        let mut field = BrownianField::new(20., 0.);
        let mut particles = [sphere(0., 1.2), sphere(1.25, 0.2)];
        particles[0].shape = Some(Rc::new(CollisionShape::new(vec![
            (Vec3::Y, 0.2),
            (-Vec3::Y, 0.2),
        ])));
        particles[1].shape = Some(Rc::new(CollisionShape::new(vec![(Vec3::ZERO, 0.2)])));
        field.advance(&mut particles, Vec3::ZERO, 0.);
        field.advance(&mut particles, Vec3::ZERO, 0.02);
        assert_eq!(particles[1].motion.offset, Vec3::ZERO);
        particles[0].motion.rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
        field.advance(&mut particles, Vec3::ZERO, 0.04);
        assert!(particles[0].motion.offset.x < 0.);
        assert!(particles[1].motion.offset.x > 0.1);
    }

    #[test]
    fn contact_moves_both_neighbors_in_inverse_radius_ratio() {
        let mut field = BrownianField::new(20., 0.);
        let mut particles = [sphere(-1., 1.), sphere(2., 2.)];
        particles[0].motion.offset = Vec3::X * 0.6;
        field.advance(&mut particles, Vec3::ZERO, 0.);
        field.advance(&mut particles, Vec3::ZERO, 0.02);
        let [a, b] = particles.map(|p| p.motion.offset.x);
        assert!(a < 0.6 && b > 0. && a <= b);
        assert!((0.6 - a - 2. * b).abs() < 1e-5);
    }

    #[test]
    fn smaller_particles_diffuse_faster_with_the_same_random_stream() {
        let mut field = BrownianField::new(20., 0.3);
        let mut particles = [sphere(-5., 1.), sphere(5., 3.)];
        field.advance(&mut particles, Vec3::ZERO, 0.);
        field.advance(&mut particles, Vec3::ZERO, 1. / STEP_HZ);
        let [small, large] = particles.map(|p| p.motion);
        assert!((small.offset - large.offset * 3_f32.sqrt()).length() < 1e-5);
        assert!(
            small.rotation.angle_between(Quat::IDENTITY)
                > large.rotation.angle_between(Quat::IDENTITY)
        );
    }

    #[test]
    fn fixed_steps_repeat_and_suspension_does_not_accumulate_debt() {
        let simulate = |rate| {
            let mut field = BrownianField::new(20., 0.65);
            let mut particles = [sphere(0., 1.), sphere(50., 1.)];
            for frame in 0..=rate {
                field.advance(&mut particles, Vec3::ZERO, frame as f32 / rate as f32);
            }
            let before = particles[0].motion;
            field.suspend();
            field.advance(&mut particles, Vec3::ZERO, 100.);
            field.advance(&mut particles, Vec3::ZERO, 100.);
            assert_eq!(before.offset, particles[0].motion.offset);
            assert_eq!(before.rotation, particles[0].motion.rotation);
            assert_eq!(particles[1].motion.stream, 713);
            assert!(before.rotation.is_normalized());
            assert_ne!(before.offset, Vec3::ZERO);
            before.offset
        };
        assert_eq!(simulate(30), simulate(120));
    }
}

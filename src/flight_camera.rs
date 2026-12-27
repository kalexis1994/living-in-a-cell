use crate::cell_scene::{CELL_RADIUS, RIBOSOME};
use glam::{Mat4, Quat, Vec3};

#[derive(Default)]
pub struct FlightCamera {
    pub position: Vec3,
    pub pivot: Vec3,
    yaw: f32,
    pitch: f32,
    pending_motion: Vec3,
}

impl FlightCamera {
    pub fn visit(&mut self, station: u32) {
        *self = Self {
            position: match station {
                1 => Vec3::Z * 33.,
                2 => RIBOSOME + Vec3::Z * 8.,
                _ => Vec3::Z * 9.,
            },
            ..Self::default()
        };
    }

    pub fn frame_dna(&mut self, distance: f32, axial: bool) {
        self.pending_motion = Vec3::ZERO;
        self.pivot = Vec3::ZERO;
        let direction = if axial {
            Vec3::new(0.887, 0.462, 0.)
        } else {
            Vec3::Z
        };
        self.position = direction.normalize() * distance;
        self.face_origin();
    }
    pub fn face_origin(&mut self) {
        let direction = (self.position - self.pivot).normalize_or(Vec3::Z);
        self.yaw = direction.x.atan2(direction.z);
        self.pitch = -direction.y.asin();
    }
    fn orientation(&self) -> Quat {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(self.pitch)
    }

    pub fn rotate(&mut self, right: f32, down: f32) {
        self.yaw -= right * 0.002;
        self.pitch = (self.pitch - down * 0.002).clamp(-1.55, 1.55);
    }

    pub fn suggested_speed(&self) -> f32 {
        use crate::cell_world::RIBOSOME;
        let distance = self
            .position
            .length()
            .min(self.position.distance(RIBOSOME))
            .min(self.position.distance(self.pivot));
        (distance * 0.72).clamp(0.1, 20000.)
    }
    pub fn navigate_world(&mut self, axes: Vec3, seconds: f32, speed: f32) {
        use crate::cell_world::CELL_RADIUS as WORLD_RADIUS;
        let direction = self.orientation() * Vec3::new(axes.x, 0., -axes.z) + Vec3::Y * axes.y;
        // Accumulate sub-ulp travel when moving at atomic speeds far from the origin.
        let delta = self.pending_motion
            + direction.normalize_or_zero()
                * axes.length().min(1.)
                * speed
                * seconds.clamp(0., 0.1);
        let next = self.position + delta;
        self.pending_motion = delta - (next - self.position);
        self.position = next.clamp_length_max(6. * WORLD_RADIUS);
    }
    pub fn fly(&mut self, axes: Vec3, seconds: f32, fast: bool) {
        let direction = self.orientation() * Vec3::new(axes.x, 0., -axes.z) + Vec3::Y * axes.y;
        let speed = if fast { 13. } else { 4. };
        self.position = (self.position
            + direction.normalize_or_zero() * speed * seconds.clamp(0., 0.06))
        .clamp_length_max(CELL_RADIUS - 0.5);
    }

    pub fn view(&self) -> Mat4 {
        Mat4::from_rotation_translation(self.orientation(), self.position).inverse()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wheel_controls_only_the_speed_in_flight() {
        let mut world = crate::Explorer::new();
        world.destination("cell");
        let before = world.world_view();
        world.adjust_speed(-40.);
        assert_eq!(world.flight_speed(), 0.01);
        world.adjust_speed(1.);
        assert_eq!(world.flight_speed(), 0.02);
        assert_eq!(world.world_view(), before);
        world.destination("molecule");
        let start = world.distance();
        world.move_camera(0., 0., 1., 0.1, false);
        assert!((start - world.distance() - 0.002).abs() < 1e-6);
        world.automatic_speed();
        assert!(!world.speed_is_manual());
    }
    #[test]
    fn temporary_boost_preserves_the_selected_speed() {
        let mut world = crate::Explorer::new();
        world.destination("molecule");
        let base = world.flight_speed();
        assert_eq!(world.effective_speed(true), base * 3.);
        world.adjust_speed(-1.);
        let start = world.distance();
        world.move_camera(0., 0., 1., 0.1, true);
        assert!((start - world.distance() - 0.15 * base).abs() < 1e-5);
        assert_eq!(world.effective_speed(false), base / 2.);
    }
    #[test]
    fn tiny_steps_accumulate_far_from_origin() {
        let mut camera = FlightCamera::default();
        camera.frame_dna(28300., false);
        for _ in 0..600 {
            camera.navigate_world(Vec3::Z, 1. / 60., 0.01);
        }
        assert!((camera.position.z - 28299.9).abs() < 0.002);
    }
    #[test]
    fn analog_input_scales_world_speed_without_diagonal_boost() {
        let mut camera = FlightCamera::default();
        camera.navigate_world(Vec3::Z * 0.25, 0.1, 4.);
        assert!((camera.position.z + 0.1).abs() < 1e-6);
        let start = camera.position;
        camera.navigate_world(Vec3::ONE, 0.1, 4.);
        assert!((camera.position.distance(start) - 0.4).abs() < 1e-6);
    }
    #[test]
    fn diagonal_flight_preserves_speed() {
        let mut camera = FlightCamera::default();
        camera.fly(Vec3::ONE, 0.05, false);
        assert!((camera.position.length() - 0.2).abs() < 1e-5);
    }
    #[test]
    fn forward_follows_mouse_and_stays_inside_cell() {
        let mut camera = FlightCamera::default();
        camera.rotate(std::f32::consts::FRAC_PI_2 / 0.002, 0.);
        for _ in 0..200 {
            camera.fly(Vec3::Z, 0.05, true);
        }
        assert!(camera.position.x > CELL_RADIUS - 1. && camera.position.length() < CELL_RADIUS);
    }
}

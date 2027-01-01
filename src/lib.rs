mod atp_synthase;
mod brownian;
mod cell_scene;
mod cell_world;
mod chemistry;
mod chromatin_arm;
mod collision_shape;
mod complex_i;
mod covalent_topology;
mod cytosol;
mod detail_catalog;
mod dna_structure;
mod duplex_motion;
mod elastic_strand;
mod electron_transfer;
mod endosomes;
mod event_queue;
mod flight_camera;
mod helix;
mod mitochondria;
mod molecular_field;
mod morphology;
mod nuclear_envelope;
mod nuclear_pore;
pub mod nucleotide_scene;
mod pdb_reader;
mod plasma_membrane;
mod pore_motion;
mod procedural_grid;
mod respiration;
mod simulation_clock;
mod spatial_segment;
mod thermal_modes;
mod vesicle_surface;
use flight_camera::FlightCamera;
use glam::Vec3;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[derive(Default)]
pub struct Explorer {
    camera: FlightCamera,
    manual_speed: Option<f32>,
}

#[wasm_bindgen]
impl Explorer {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let mut explorer = Self::default();
        explorer.visit(0);
        explorer
    }
    pub fn destination(&mut self, name: &str) {
        let (pivot, distance) = cell_world::viewpoint(name);
        self.camera.frame_dna(distance, false);
        self.camera.position += pivot;
        self.camera.pivot = pivot;
        if name == "cytoplasm" {
            self.manual_speed = Some(9.);
        }
    }
    pub fn visit_surface(&mut self, seed: u32, nuclear: bool) {
        let boundary = morphology::Boundary::new(seed, nuclear);
        let surface = boundary.origin + Vec3::Z * boundary.extent(Vec3::Z);
        self.camera.frame_dna(if nuclear { 24. } else { 7. }, false);
        self.camera.pivot = surface;
        self.camera.position += surface;
        self.automatic_speed();
        self.adjust_speed(0.);
        if !nuclear {
            self.manual_speed = Some(1.5);
        }
    }
    pub fn visit_membrane_profile(&mut self, seed: u32) {
        self.visit_surface(seed, false);
        self.camera.position = self.camera.pivot + Vec3::new(-13., 0., 5.);
        self.camera.face_origin();
    }
    pub fn flight_speed(&self) -> f32 {
        self.manual_speed
            .unwrap_or_else(|| self.camera.suggested_speed())
    }
    pub fn adjust_speed(&mut self, octaves: f32) {
        self.manual_speed = Some((self.flight_speed() * octaves.exp2()).clamp(0.01, 100_000.));
    }
    pub fn automatic_speed(&mut self) {
        self.manual_speed = None;
    }
    pub fn speed_is_manual(&self) -> bool {
        self.manual_speed.is_some()
    }
    pub fn effective_speed(&self, boost: bool) -> f32 {
        self.flight_speed() * if boost { 3. } else { 1. }
    }
    pub fn move_camera(&mut self, right: f32, up: f32, forward: f32, seconds: f32, boost: bool) {
        self.camera.navigate_world(
            Vec3::new(right, up, forward),
            seconds,
            self.effective_speed(boost),
        );
    }
    pub fn world_eye(&self) -> Vec<f32> {
        self.camera.position.to_array().to_vec()
    }
    pub fn collective_phase(&self, time: f32) -> Vec<f32> {
        thermal_modes::CollectiveMotion::new(time)
            .phase
            .to_array()
            .to_vec()
    }
    pub fn thermal_ranges(&self) -> Vec<f32> {
        use thermal_modes::*;
        vec![
            FULL_ATOMIC_RANGE,
            ATOMIC_RANGE,
            FULL_COLLECTIVE_RANGE,
            RANGE,
        ]
    }
    pub fn world_view(&self) -> Vec<f32> {
        self.camera.view().to_cols_array().to_vec()
    }
    pub fn surface(&self, seed: u32, nuclear: bool) -> Vec<f32> {
        morphology::Boundary::new(seed, nuclear).mesh()
    }
    pub fn inside_boundary(&self, seed: u32, nuclear: bool) -> bool {
        morphology::Boundary::new(seed, nuclear).contains(self.camera.position, 0.)
    }
    pub fn translation(&self, seconds: f32) -> Vec<f32> {
        cell_world::translation(seconds)
    }
    pub fn ribosome_distance(&self) -> f32 {
        self.camera.position.distance(cell_world::RIBOSOME)
    }
    pub fn cell_radius(&self) -> f32 {
        cell_world::CELL_RADIUS
    }
    pub fn nuclear_radius(&self) -> f32 {
        cell_world::NUCLEUS_RADIUS
    }
    pub fn frame_dna(&mut self, distance: f32, axial: bool) {
        self.camera.frame_dna(distance, axial);
    }
    pub fn focus_pair(&mut self, index: usize, distance: f32, axial: bool) {
        self.camera.frame_dna(distance, false);
        let pivot = helix::center(index.min(helix::PAIRS - 1));
        self.camera.pivot = pivot;
        self.camera.position = pivot
            + if axial {
                helix::axis() * distance
            } else {
                Vec3::Z * distance
            };
        self.camera.face_origin();
    }
    pub fn distance(&self) -> f32 {
        self.camera.position.length()
    }
    pub fn visit(&mut self, station: u32) {
        self.camera.visit(station);
    }
    pub fn rotate(&mut self, right: f32, down: f32) {
        self.camera.rotate(right, down);
    }
    pub fn advance(
        &mut self,
        right: f32,
        up: f32,
        forward: f32,
        seconds: f32,
        fast: bool,
    ) -> Vec<f32> {
        self.camera
            .fly(Vec3::new(right, up, forward), seconds, fast);
        self.camera.view().to_cols_array().to_vec()
    }
    pub fn inside_nucleus(&self) -> bool {
        self.camera.position.length() < cell_scene::NUCLEUS_RADIUS
    }
    pub fn nucleus_radius(&self) -> f32 {
        cell_scene::NUCLEUS_RADIUS
    }
    pub fn scenery(&self) -> Vec<f32> {
        cell_scene::scenery()
    }
    pub fn activity(&self, seconds: f32) -> Vec<f32> {
        cell_scene::activity(seconds)
    }
}

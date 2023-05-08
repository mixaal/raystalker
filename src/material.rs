use vector3d::Vector3d;

const COLOR_SCALE: f32 = 0.2f32;
const EMS_STRENGTH: f32 = 0.1f32;

pub struct Material {
    pub diffuse: Vector3d<f32>,
    pub emission: Vector3d<f32>,
    pub emission_strength: f32,
}

impl Material {
    pub fn new_diffuse(r: f32, g: f32, b: f32) -> Self {
        Self {
            diffuse: Vector3d::new(r, g, b),
            // emission: Vector3d::new(0f32, 0f32, 0f32),
            // emission_strength: 0f32,
            emission: Vector3d::new(r * COLOR_SCALE, g * COLOR_SCALE, b * COLOR_SCALE),
            emission_strength: EMS_STRENGTH,
            // emission: Vector3d::new(r * 0.5f32, g * 0.5f32, b * 0.5f32),
            // emission_strength: 0.1f32,
        }
    }
    pub fn new_emission(r: f32, g: f32, b: f32, s: f32) -> Self {
        Self {
            diffuse: Vector3d::new(0f32, 0f32, 0f32),
            emission: Vector3d::new(r, g, b),
            emission_strength: s,
        }
    }
}

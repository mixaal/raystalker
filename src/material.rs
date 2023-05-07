use vector3d::Vector3d;

pub struct Material {
    pub diffuse: Vector3d<f32>,
}

impl Material {
    pub fn new(r: f32, g: f32, b: f32) -> Self {
        Self {
            diffuse: Vector3d::new(r, g, b),
        }
    }
}

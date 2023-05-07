use vector3d::Vector3d;

use crate::material::Material;

pub struct Sphere {
    pub center: Vector3d<f32>,
    pub radius: f32,
    pub material: Material,
}

impl Sphere {
    pub fn new(x: f32, y: f32, z: f32, r: f32, mat: Material) -> Self {
        Self {
            center: Vector3d::new(x, y, z),
            radius: r,
            material: mat,
        }
    }
}

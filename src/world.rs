use vector3d::Vector3d;

use crate::primitive::Sphere;

pub struct World {
    pub objects: Vec<Sphere>,
}

impl World {
    pub fn new() -> Self {
        Self {
            objects: Vec::new(),
        }
    }

    pub fn add(&mut self, sphere: Sphere) {
        self.objects.push(sphere);
    }

    pub fn update(&mut self) {
        let vel = Vector3d::new(0.01f32, 0f32, 0f32);
        for s in self.objects.iter_mut() {
            if s.light_source {
                continue;
            }
            s.center.x += vel.x;
            s.center.y += vel.y;
            s.center.z += vel.z;
        }
    }
}

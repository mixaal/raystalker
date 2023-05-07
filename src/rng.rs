use vector3d::Vector3d;

pub struct Rng {
    state: u32,
}

impl Rng {
    pub fn new(state: u32) -> Self {
        Self { state }
    }

    pub fn next(&mut self) -> f32 {
        self.state = self.state.wrapping_mul(747796405);
        self.state = self.state.wrapping_add(2891336453);
        let mut result =
            ((self.state >> ((self.state >> 28) + 4)) ^ self.state).wrapping_mul(277803737);
        result = (result >> 22) ^ result;
        return result as f32 / 4294967295.0f32;
    }

    pub fn random_direction(&mut self, samples: u32) -> Vector3d<f32> {
        let mut x = self.next() * 2f32 - 1f32;
        let mut y = self.next() * 2f32 - 1f32;
        let mut z = self.next() * 2f32 - 1f32;
        let mut point_in_cube = Vector3d::new(x, y, z);
        let mut dst = point_in_cube.dot(point_in_cube);
        for _ in 0..samples {
            if dst <= 1f32 {
                return Vector3d::new(x / dst, y / dst, z / dst);
            }
            x = self.next() * 2f32 - 1f32;
            y = self.next() * 2f32 - 1f32;
            z = self.next() * 2f32 - 1f32;
            point_in_cube = Vector3d::new(x, y, z);
            dst = point_in_cube.dot(point_in_cube);
        }
        return Vector3d::new(x / dst, y / dst, z / dst);
    }

    pub fn random_gauss(&mut self) -> f32 {
        let theta = 2f32 * 3.1415926f32 * self.next();
        let rho = (-2f32 * self.next().log10()).sqrt();
        rho * theta.cos()
    }
}

mod test {
    use super::Rng;

    #[test]
    fn test_rng() {
        let mut rng = Rng::new(0);
        for _ in 0..100000 {
            let v = rng.next();
            assert!(v >= 0f32);
            assert!(v <= 1f32);
        }
    }
}

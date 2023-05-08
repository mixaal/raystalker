// use nalgebra::{Isometry3, Perspective3, Point3, Vector3};
use sdl2::{render::Canvas, video::Window};
use vector3d::Vector3d;

use crate::{
    material::Material,
    rng::Rng,
    sdl::{sdl_clear, sdl_pixel, sdl_set_color},
    world::World,
};

const MAX_BOUNCE: u32 = 3;
const RAYS_TO_FIRE: u32 = 20;
const DEFAULT_WIDTH: u32 = 1920;
const DEFAULT_HEIGHT: u32 = 1080;
const DEG2RAD: f32 = 3.141592653589 / 180.0;
// static ZERO_VEC: Vector3d<f32> = Vector3d::new(0f32, 0f32, 0f32);

pub struct Camera {
    width: u32,
    height: u32,
    position: Vector3d<f32>,
    forward: Vector3d<f32>,
    up: Vector3d<f32>,
    right: Vector3d<f32>,
    aspect: f32,
    near: f32,
    far: f32,
    fov: f32,
    background_color: Vector3d<f32>,
    rng: Rng,
    _render_light: bool,
}

impl Camera {
    pub fn new_default() -> Self {
        Self::new(DEFAULT_WIDTH, DEFAULT_HEIGHT)
    }

    pub fn new(width: u32, height: u32) -> Self {
        let p = Vector3d::new(0.0f32, 0.0f32, -1.0f32);
        let f = Vector3d::new(0.0f32, 0.0f32, 1.0f32);
        let fov = 90f32;
        let znear = 1.0f32;
        let zfar = 100f32;
        Self {
            width: width,
            height: height,
            position: p,
            forward: f,
            right: Vector3d::new(1.0f32, 0f32, 0f32),
            up: Vector3d::new(0.0f32, 1.0f32, 0.0f32),
            near: znear,
            far: zfar,
            fov: fov,
            aspect: width as f32 / height as f32,
            background_color: Vector3d::new(0.3f32, 0.3f32, 1.0f32),
            rng: Rng::new(0),
            _render_light: true,
        }
    }

    pub fn toggle_light(&mut self) {
        if self._render_light {
            self._render_light = false;
        } else {
            self._render_light = true;
        }
    }

    pub fn set_clip(&mut self, znear: f32, zfar: f32) {
        self.near = znear;
        self.far = zfar;
    }

    pub fn set_fov(&mut self, fov: f32) {
        self.fov = fov;
    }

    pub fn set_position(&mut self, x: f32, y: f32, z: f32) {
        self.position.x = x;
        self.position.y = y;
        self.position.z = z;
    }

    pub fn set_forward(&mut self, x: f32, y: f32, z: f32) {
        self.forward.x = x;
        self.forward.y = y;
        self.forward.z = z;
    }

    pub fn set_up(&mut self, x: f32, y: f32, z: f32) {
        self.up.x = x;
        self.up.y = y;
        self.up.z = z;
    }

    pub fn set_right(&mut self, x: f32, y: f32, z: f32) {
        self.right.x = x;
        self.right.y = y;
        self.right.z = z;
    }

    pub fn bg(&mut self, r: f32, g: f32, b: f32) {
        self.background_color.x = r;
        self.background_color.y = g;
        self.background_color.z = b;
    }

    pub fn clear(&mut self, canvas: &mut Canvas<Window>) {
        sdl_clear(
            canvas,
            Self::u8c(self.background_color.x),
            Self::u8c(self.background_color.y),
            Self::u8c(self.background_color.z),
        );
    }

    pub fn render(
        &mut self,
        canvas: &mut Canvas<Window>,
        world: &World,
        x_samples: u32,
        y_samples: u32,
    ) {
        self.rays(x_samples, y_samples, canvas, world);
        canvas.present();
    }

    fn plane_dim(&self) -> (f32, f32) {
        let h = self.near * (self.fov * DEG2RAD * 0.5f32).tan() * 2f32;
        return (h * self.aspect, h);
    }

    fn rays(&mut self, x_point: u32, y_point: u32, canvas: &mut Canvas<Window>, world: &World) {
        let cam_t = self.position;
        let (plane_width, plane_height) = self.plane_dim();

        let bottom_left_local = Vector3d::new(-plane_width / 2f32, -plane_height / 2f32, self.near);
        //println!("bottom_left_local={bottom_left_local}");

        for x in 0..x_point {
            for y in 0..y_point {
                let tx = x as f32 / (x_point - 1) as f32;
                let ty = y as f32 / (y_point - 1) as f32;

                // tx -= 0.5f32;
                // ty -= 0.5f32;
                // tx *= 2f32;
                // ty *= 2f32;
                // println!("tx={tx} ty={ty}");

                let cam_point =
                    bottom_left_local + Vector3d::new(tx * plane_width, ty * plane_height, 0f32);

                let ray_point = cam_t
                    + self.right * cam_point.x
                    + self.up * cam_point.y
                    + self.forward * cam_point.z;
                // Self::draw_point_on_cam(other, ray_point, canvas);
                let dir = ray_point - cam_t;
                // println!("dir={dir}");

                let xx = tx * self.width as f32;
                let yy = ty * self.height as f32;
                // if xx as i32 == 110 && yy as i32 == 80 {
                //     println!("CATCH!");
                // }
                let mut total_light = Vector3d::new(0f32, 0f32, 0f32);
                let mut have_result = false;
                let mut income = 0;
                for _ in 0..RAYS_TO_FIRE {
                    let m = self.trace(self.position, dir, world);
                    if m.is_some() {
                        have_result = true;
                        let color = m.unwrap();
                        total_light = total_light + color;
                        income += 1;
                    }
                }
                if have_result {
                    total_light = total_light / income as f32;
                    sdl_set_color(canvas, total_light.x, total_light.y, total_light.z);
                    sdl_pixel(canvas, xx as i32, yy as i32);
                }
                // if xx as i32 == 110 && yy as i32 == 80 {
                //     sdl_set_color(canvas, 1f32, 1f32, 1f32);
                //     sdl_pixel(canvas, xx as i32, yy as i32);
                // }
            }
        }
    }

    fn calculate_intersection(
        origin: Vector3d<f32>,
        dir: Vector3d<f32>,
        far_plane: f32,
        world: &World,
    ) -> (Option<&Material>, f32, Vector3d<f32>, Vector3d<f32>, bool) {
        let mut m: Option<&Material> = None;
        let mut min_dst = far_plane;
        let mut normal = Vector3d::new(0f32, 0f32, 0f32);
        let mut hit_point = Vector3d::new(0f32, 0f32, 0f32);
        let mut some_hit = false;
        for sphere in world.objects.iter() {
            let sphere_center = sphere.center;
            let sphere_radius = sphere.radius;
            let (dst, n, hpoint, hit) = Self::ray_sphere(origin, dir, sphere_center, sphere_radius);
            if hit && dst < min_dst {
                some_hit = true;
                hit_point = hpoint;
                min_dst = dst;
                m = Some(&sphere.material);
                normal = n;
            }
        }
        return (m, min_dst, normal, hit_point, some_hit);
    }

    fn ray_sphere(
        origin: Vector3d<f32>,
        dir: Vector3d<f32>,
        sphere_center: Vector3d<f32>,
        sphere_radius: f32,
    ) -> (f32, Vector3d<f32>, Vector3d<f32>, bool) {
        let offset_origin = origin - sphere_center;
        let a = dir.dot(dir);
        let b = 2f32 * offset_origin.dot(dir);
        let c = offset_origin.dot(offset_origin) - sphere_radius * sphere_radius;
        let d = b * b - 4f32 * a * c;
        if d >= 0f32 {
            let dst = (-b - d.sqrt()) / (2f32 * a);
            if dst >= 0f32 {
                let hit_point = origin + dir * dst;
                let _n = hit_point - sphere_center;
                let d = _n.norm2().sqrt();
                let n = Vector3d::new(_n.x / d, _n.y / d, _n.z / d);
                // let nd = n.norm2().sqrt();
                // if nd > 1.01f32 {
                //     panic!("FFFFF: {nd}");
                // }
                return (dst, n, hit_point, true);
            }
        }
        return (
            -1f32,
            Vector3d::new(0f32, 0f32, 0f32),
            Vector3d::new(0f32, 0f32, 0f32),
            false,
        );
    }

    fn trace(
        &mut self,
        origin: Vector3d<f32>,
        dir: Vector3d<f32>,
        world: &World,
    ) -> Option<Vector3d<f32>> {
        let mut rayColor = Vector3d::new(1f32, 1f32, 1f32);
        let mut lightGathered = Vector3d::new(0.0f32, 0.0f32, 0.0f32);
        let mut color_out: Option<Vector3d<f32>> = None;
        let mut bounce_dir = dir;
        let mut origin_point = origin;
        let mut emittedLight = Vector3d::new(0f32, 0f32, 0f32);

        for o in 0..MAX_BOUNCE {
            let (mat, dst, normal, hit_point, hit) =
                Self::calculate_intersection(origin_point, bounce_dir, self.far, world);
            if hit && mat.is_some() {
                let _m = mat.unwrap();
                let color = _m.diffuse;
                let emission = _m.emission;
                let ems_s = _m.emission_strength;
                origin_point = hit_point;

                // Bounce the ray
                bounce_dir = Self::bounce(dir, normal);

                // Bounce with random
                bounce_dir = Self::random_hemisphere_direction(normal, &mut self.rng);

                // Modify normal with random shift and bounce
                // bounce_dir = Self::bounce(dir, Self::random_normal_shift(normal, &mut self.rng));

                emittedLight.x = emission.x * ems_s;
                emittedLight.y = emission.y * ems_s;
                emittedLight.z = emission.z * ems_s;

                lightGathered.x += emittedLight.x * rayColor.x;
                lightGathered.y += emittedLight.y * rayColor.y;
                lightGathered.z += emittedLight.z * rayColor.z;

                rayColor.x *= color.x;
                rayColor.y *= color.y;
                rayColor.z *= color.z;

                // color_out = Some(lightGathered);
            } else {
                break;
            }
        }
        if self._render_light {
            return Some(lightGathered);
        } else {
            return Some(rayColor);
        }
    }

    fn bounce(v: Vector3d<f32>, n: Vector3d<f32>) -> Vector3d<f32> {
        let u = Self::mul_vec3(n, n.dot(v));
        Vector3d::new(v.x - 2f32 * u.x, v.y - 2f32 * u.y, v.z - 2f32 * u.z)
    }

    fn mul_vec3(v: Vector3d<f32>, k: f32) -> Vector3d<f32> {
        Vector3d::new(v.x * k, v.y * k, v.z * k)
    }

    fn sgn(x: f32) -> f32 {
        if x >= 0f32 {
            return 1f32;
        } else {
            // return 0f32;
            return -1f32; // brighter
        }
    }

    fn random_normal_shift(normal: Vector3d<f32>, rng: &mut Rng) -> Vector3d<f32> {
        let dx = rng.next() / 10f32;
        let dy = rng.next() / 10f32;
        let dz = rng.next() / 10f32;
        return Vector3d::new(normal.x + dx, normal.y + dy, normal.z + dz);
    }

    fn random_hemisphere_direction(normal: Vector3d<f32>, rng: &mut Rng) -> Vector3d<f32> {
        let dir = rng.random_direction(10);
        // let s = dir.dot(normal).signum();
        let s = Self::sgn(dir.dot(normal));
        return dir * s;
    }

    fn u8c(x: f32) -> u8 {
        return (x * 255f32) as u8;
    }
}

mod test {
    use vector3d::Vector3d;

    use crate::camera::Camera;

    #[test]
    fn cam_aspect() {
        let cam = Camera::new(640, 480);
        assert_eq!(cam.aspect, 640f32 / 480f32);
    }

    #[test]
    fn cam_plane_dim() {
        let cam = Camera::new(640, 480);
        let (plane_width, plane_height) = cam.plane_dim();
        assert_eq!(2f32, plane_height);
        assert_eq!(2f32 * 640f32 / 480f32, plane_width);
    }
    #[test]
    fn cam_ray_bounce() {
        bounce_tst(
            Vector3d::new(1f32, -1f32, 0f32),
            Vector3d::new(0f32, 1f32, 0f32),
            Vector3d::new(1f32, 1f32, 0f32),
        );
        bounce_tst(
            Vector3d::new(0f32, -1f32, 0f32),
            Vector3d::new(0.707f32, 0.707f32, 0f32),
            Vector3d::new(1f32, 0f32, 0f32),
        );
    }

    fn bounce_tst(v: Vector3d<f32>, n: Vector3d<f32>, r: Vector3d<f32>) {
        let eps = 0.001f32;
        let b = Camera::bounce(v, n);
        assert!((r.x - b.x).abs() < eps);
        assert!((r.y - b.y).abs() < eps);
        assert!((r.z - b.z).abs() < eps);
    }
}

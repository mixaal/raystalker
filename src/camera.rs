use std::vec;

// use nalgebra::{Isometry3, Perspective3, Point3, Vector3};
use sdl2::{render::Canvas, video::Window};
use vector3d::Vector3d;

use crate::{
    material::Material,
    sdl::{sdl_clear, sdl_pixel, sdl_set_color},
    world::World,
};

const DEFAULT_WIDTH: u32 = 1920;
const DEFAULT_HEIGHT: u32 = 1080;
const DEG2RAD: f32 = 3.141592653589 / 180.0;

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
        &self,
        canvas: &mut Canvas<Window>,
        world: &World,
        x_samples: u32,
        y_samples: u32,
    ) {
        self.rays(x_samples, y_samples, canvas, world);
        canvas.present();
    }

    fn ray_sphere(
        &self,
        origin: Vector3d<f32>,
        dir: Vector3d<f32>,
        sphere_center: Vector3d<f32>,
        sphere_radius: f32,
        canvas: &mut Canvas<Window>,
    ) -> f32 {
        let offset_origin = origin - sphere_center;
        let a = dir.dot(dir);
        let b = 2f32 * offset_origin.dot(dir);
        let c = offset_origin.dot(offset_origin) - sphere_radius * sphere_radius;
        let d = b * b - 4f32 * a * c;
        if d >= 0f32 {
            let dst = (-b - d.sqrt()) / (2f32 * a);
            if dst >= 0f32 {
                let hit_point = origin + dir * dst;
                let _n = (hit_point - sphere_center);
                let d = _n.norm2();
                let n = Vector3d::new(_n.x / d, _n.y / d, _n.z / d);
                return dst;
            }
        }
        return -1f32;
    }

    fn plane_dim(&self) -> (f32, f32) {
        let h = self.near * (self.fov * DEG2RAD * 0.5f32).tan() * 2f32;
        return (h * self.aspect, h);
    }

    fn rays(&self, x_point: u32, y_point: u32, canvas: &mut Canvas<Window>, world: &World) {
        let cam_t = self.position;
        let (plane_height, plane_width) = self.plane_dim();

        let bottom_left_local = Vector3d::new(-plane_width / 2f32, -plane_height / 2f32, self.near);
        //println!("bottom_left_local={bottom_left_local}");

        for x in 0..x_point {
            for y in 0..y_point {
                let mut tx = x as f32 / (x_point - 1) as f32;
                let mut ty = y as f32 / (y_point - 1) as f32;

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

                let mut min_dst = self.far;
                let xx = tx * self.width as f32;
                let yy = ty * self.height as f32;
                let mut m: Option<&Material> = None;
                for sphere in world.objects.iter() {
                    let sphere_center = sphere.center;
                    let sphere_radius = sphere.radius;
                    let dst =
                        self.ray_sphere(self.position, dir, sphere_center, sphere_radius, canvas);
                    if dst > 0f32 && dst < min_dst {
                        min_dst = dst;
                        m = Some(&sphere.material);
                    }
                }

                if m.is_some() {
                    let mat = m.unwrap();
                    sdl_set_color(canvas, mat.diffuse.x, mat.diffuse.y, mat.diffuse.z);
                    sdl_pixel(canvas, xx as i32, yy as i32);
                }
            }
        }
    }

    fn draw_point(&self, point: Vector3d<f32>, canvas: &mut Canvas<Window>) {}

    fn draw_point_on_cam(cam: &Camera, point: Vector3d<f32>, canvas: &mut Canvas<Window>) {
        cam.draw_point(point, canvas);
    }

    fn u8c(x: f32) -> u8 {
        return (x * 255f32) as u8;
    }
}

mod test {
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
}

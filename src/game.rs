use std::time::Instant;

use sdl2::{event::Event, keyboard::Keycode};

use crate::{
    camera::Camera,
    material::Material,
    primitive::Sphere,
    sdl::{sdl_init, sdl_maintain_fps},
    world::World,
};

pub struct Game {
    width: u32,
    height: u32,
    sampling_rate_x: u32,
    sampling_rate_y: u32,
    camera_idx: usize,
    cameras: Vec<Camera>,
    fps: u32,
    world: World,
}

impl Game {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            sampling_rate_x: width,
            sampling_rate_y: height,
            camera_idx: 0,
            cameras: Vec::new(),
            fps: 60,
            world: World::new(),
        }
    }

    pub fn reset(&mut self) {}

    pub fn mainloop(&mut self) {
        let (mut event_pump, mut canvas) = sdl_init(self.width, self.height);
        let mut playing = true;

        let mut fps_cam = Camera::new(self.width, self.height);
        let mut top_cam = Camera::new(self.width, self.height);
        fps_cam.bg(0f32, 0f32, 0.1f32);
        top_cam.bg(0f32, 0f32, 0f32);
        top_cam.set_position(0f32, 5f32, 5f32);
        top_cam.set_forward(0f32, -1f32, 0f32);
        top_cam.set_up(0f32, 0f32, 1f32);

        self.cameras.push(fps_cam);
        self.cameras.push(top_cam);

        while playing {
            // reset game state
            self.reset();
            // setup player, missiles, alien missiles, aliens and final screens
            self.init();

            // main loop
            let mut now = Instant::now();
            'running: loop {
                let start = Instant::now();
                // handle keyboard events
                if self.keyhandler(&mut event_pump) {
                    playing = false;
                    break 'running;
                }
                // clear before drawing
                let main_cam = &mut self.cameras[self.camera_idx];

                main_cam.clear(&mut canvas);

                // finally draw the game and maintain fps
                main_cam.render(
                    &mut canvas,
                    &self.world,
                    self.sampling_rate_x,
                    self.sampling_rate_y,
                );
                // self.world.update();
                now = Instant::now();
                sdl_maintain_fps(start, self.fps);
            }
        }
    }

    fn init(&mut self) {
        self.world.add(Sphere::new(
            0f32,
            0.5f32,
            3f32,
            1f32,
            Material::new_diffuse(0f32, 1f32, 0f32),
            false,
        ));
        self.world.add(Sphere::new(
            0.3f32,
            -3f32,
            3f32,
            1f32,
            Material::new_diffuse(1f32, 0f32, 1f32),
            false,
        ));
        self.world.add(Sphere::new(
            -2f32,
            0f32,
            3f32,
            1f32,
            Material::new_diffuse(0f32, 0.3f32, 0.5f32),
            false,
        ));
        self.world.add(Sphere::new(
            0f32,
            21f32,
            0f32,
            20f32,
            Material::new_diffuse(0f32, 0.7f32, 1f32),
            false,
        ));
        self.world.add(Sphere::new(
            0f32,
            -25f32,
            0f32,
            20f32,
            Material::new_emission(1f32, 0.8f32, 0f32, 100f32),
            true,
        ));
    }

    fn keyhandler(&mut self, event_pump: &mut sdl2::EventPump) -> bool {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => {
                    return true;
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => {
                    return true;
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Left),
                    ..
                } => {
                    self.camera_idx += 1;
                    self.camera_idx %= 2;
                    return false;
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Right),
                    ..
                } => {
                    return false;
                }
                Event::KeyUp {
                    keycode: Some(Keycode::Left),
                    ..
                } => {
                    return false;
                }
                Event::KeyUp {
                    keycode: Some(Keycode::Right),
                    ..
                } => {
                    return false;
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Space),
                    ..
                } => {}
                Event::KeyUp {
                    keycode: Some(Keycode::Space),
                    ..
                } => {}
                Event::KeyDown {
                    keycode: Some(Keycode::P),
                    ..
                } => {
                    //println!("Pausing Music");
                    // sound_manager.stop_sound(&MUSIC_FILENAME.to_string());
                    self.cameras[self.camera_idx].toggle_light();
                }
                Event::KeyDown {
                    keycode: Some(Keycode::O),
                    ..
                } => {
                    println!("Resuming Music");
                    // sound_manager.resume_sound(&MUSIC_FILENAME.to_string());
                }
                _ => {}
            }
        }
        false
    }
}

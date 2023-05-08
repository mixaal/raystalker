use std::{env, ffi::OsString};

use raystalker::game::Game;




// const SCREEN_WIDTH: u32 = 320;
// const SCREEN_HEIGHT: u32 = 200;

fn main() {

    let screen_width: String = String::from("800");
    let screen_height: String = String::from("600");
    
    let width =  env::var("SCREEN_WIDTH").unwrap_or(screen_width);
    let height = env::var("SCREEN_HEIGHT").unwrap_or(screen_height);
    let mut game = Game::new(width.parse::<u32>().unwrap(), height.parse::<u32>().unwrap());
    game.mainloop();
}

use raystalker::game::Game;

const SCREEN_WIDTH: u32 = 320;
const SCREEN_HEIGHT: u32 = 200;

fn main() {
    let mut game = Game::new(SCREEN_WIDTH, SCREEN_HEIGHT);
    game.mainloop();
}

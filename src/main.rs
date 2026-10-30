use macroquad::prelude::*;

mod world;
mod camera;
use world::{World, Tile};
use camera::Camera;

struct Game {
    world: World,
    cam: Camera,
}

impl Game {
    fn init() -> Self {
        let world = World::generate(5, 100, 100);
        Game {
            world,
            cam: Camera::default(),
        }
    }

    fn draw(&self) {
        let side_length = self.cam.scale;
        for h in 0..self.world.height {
            for w in 0..self.world.width {
                let x0 = w as f32 * side_length + self.cam.offset.x;
                let y0 = h as f32 * side_length + self.cam.offset.y;
                draw_rectangle(
                    x0,
                    y0,
                    side_length,
                    side_length,
                    self.world.tiles[h * self.world.width + w].color(),
                );
            }
        }
    }

    async fn game_loop(&mut self) {
        {
            loop {
                clear_background(BLACK);

                self.cam.update();
                self.draw();

                next_frame().await
            }
        }
    }
}

#[macroquad::main("Main")]
async fn main() {
    let mut game = Game::init();
    game.game_loop().await;
}

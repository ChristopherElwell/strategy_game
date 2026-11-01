use macroquad::prelude::*;

mod camera;
mod world;
use camera::HexCamera;
use world::{Tile, World};

struct Game {
    world: World,
    cam: HexCamera,
}

impl Game {
    const border_thickness: f32 = 0.08;

    fn init() -> Self {
        let world = World::generate(5, 50, 50);
        Game {
            world,
            cam: HexCamera::default(),
        }
    }

    fn draw(&self) {
        let hex_w = 3.0_f32.sqrt(); // width of one hex (flat side to flat side)
        let row_h = 1.5; // vertical distance between rows

        for h in 0..self.world.height {
            let shift = if h % 2 == 1 { hex_w / 2.0 } else { 0.0 };
            for w in 0..self.world.width {
                let tile = self.world.tiles[h * self.world.width + w];
                let x0 = w as f32 * hex_w + shift;
                let y0 = h as f32 * row_h;
                draw_hexagon(
                    x0,
                    y0,
                    1.0 - Self::border_thickness,
                    Self::border_thickness,
                    true,
                    tile.border_colour(),
                    tile.colour(),
                );
            }
        }
    }

    async fn game_loop(&mut self) {
            loop {
                clear_background(BLACK);

                self.cam.update();
                self.cam.apply();
                self.draw();

                next_frame().await
            }
    }
}

#[macroquad::main("Main")]
async fn main() {
    let mut game = Game::init();
    game.game_loop().await;
}

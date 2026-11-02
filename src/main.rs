use macroquad::prelude::*;

mod camera;
mod world;
use camera::HexCamera;
use world::{Tile, World};

struct Game {
    world: World,
    cam: HexCamera,
    cursor_tile: usize,
}

impl Game {
    const BORDER_THICKNESS: f32 = 0.02;
    const HEX_W: f32 = 1.732_050_8; // sqrt(3)
    const ROW_H: f32 = 1.5;

    fn init() -> Self {
        let world = World::generate(5, 50, 50);
        Game {
            world,
            cam: HexCamera::default(),
            cursor_tile: 0,
        }
    }

    fn draw(&self) {
        for h in 0..self.world.height {
            let shift = if h % 2 == 1 { Self::HEX_W / 2.0 } else { 0.0 };
            for w in 0..self.world.width {
                let index = h * self.world.width + w;
                let tile = self.world.tiles[index];
                let x0 = w as f32 * Self::HEX_W + shift;
                let y0 = h as f32 * Self::ROW_H;
                let colour = if index == self.cursor_tile {
                    RED
                } else {
                    tile.colour()
                };
                draw_hexagon(
                    x0,
                    y0,
                    1.0 - Self::BORDER_THICKNESS,
                    Self::BORDER_THICKNESS,
                    true,
                    GRAY,
                    colour,
                );
            }
        }

        // let cursor = self.cam.cursor_pos();
        // draw_circle(cursor.x, cursor.y, 5.0, RED);
    }

    fn get_user_input(&mut self) {
        let cursor = self.cam.cursor_pos();
        let h = (cursor.y / Self::ROW_H).round() as usize;
        let shift = if h % 2 == 1 { Self::HEX_W / 2.0 } else { 0.0 };
        let w = ((cursor.x - shift) / Self::HEX_W).round() as usize;
        self.cursor_tile = h * self.world.width + w;
    }

    async fn game_loop(&mut self) {
        loop {
            clear_background(BLACK);

            self.cam.update();
            self.cam.apply();

            self.get_user_input();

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

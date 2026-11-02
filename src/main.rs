use egui_macroquad::egui;
use macroquad::prelude::*;
use macroquad::ui::{Id, Ui, hash, root_ui, widgets};
use std::ops::Range;

use noise::{Fbm, MultiFractal, NoiseFn, Perlin};

mod camera;
mod world;
use camera::HexCamera;
use world::{Tile, World};

fn slider_f64(ui: &mut Ui, id: Id, label: &str, range: Range<f32>, v: &mut f64) -> bool {
    let before = *v as f32;
    let mut t = before;
    ui.slider(id, label, range, &mut t);
    if t != before {
        *v = t as f64;
        true
    } else {
        false
    }
}

fn slider_usize(ui: &mut Ui, id: Id, label: &str, range: Range<f32>, v: &mut usize) -> bool {
    let before = *v as f32;
    let mut t = before;
    ui.slider(id, label, range, &mut t);
    let new = t.round() as usize;
    if new != *v {
        *v = new;
        true
    } else {
        false
    }
}

struct Game {
    world: World,
    cam: HexCamera,
    cursor_tile: usize,
    ui_hovered: bool,
}

impl Game {
    const BORDER_THICKNESS: f32 = 0.02;

    fn init() -> Self {
        let mut world = World::new(5, 50, 50);
        world.generate();
        Game {
            world,
            cam: HexCamera::default(),
            cursor_tile: 0,
            ui_hovered: false,
        }
    }

    fn draw(&self) {
        for h in 0..self.world.height {
            let shift = if h % 2 == 1 { Tile::HEX_W / 2.0 } else { 0.0 };
            for w in 0..self.world.width {
                let index = h * self.world.width + w;
                let tile = self.world.tiles[index];
                let x0 = w as f32 * Tile::HEX_W + shift;
                let y0 = h as f32 * Tile::ROW_H;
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
        if self.ui_hovered {
            return;
        }
        let cursor = self.cam.cursor_pos();
        let h = (cursor.y / Tile::ROW_H).round() as usize;
        let shift = if h % 2 == 1 { Tile::HEX_W / 2.0 } else { 0.0 };
        let w = ((cursor.x - shift) / Tile::HEX_W).round() as usize;
        self.cursor_tile = h * self.world.width + w;
        println!(
            "e: {:.2}, m: {:.2}",
            self.world.elevation(w, h),
            self.world.moisture(w, h)
        );
    }

    fn render_debug_menu(&mut self) {
        let mut changed = false;
        let mut hovered = false;
        let w = &mut self.world;

        egui_macroquad::ui(|ctx| {
            egui::Window::new("World gen").show(ctx, |ui| {
                ui.heading("Biome thresholds");
                changed |= ui
                    .add(egui::Slider::new(&mut w.sea_floor, -1.0..=1.0).text("sea floor"))
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut w.desert_moisture_ub, -1.0..=1.0)
                            .text("desert moisture ub"),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut w.plains_moisture_ub, -1.0..=1.0)
                            .text("plains moisture ub"),
                    )
                    .changed();

                ui.separator();
                ui.heading("Elevation noise");
                changed |= ui
                    .add(egui::Slider::new(&mut w.elevation_octs, 1..=10).text("octaves"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut w.elevation_freq, 0.005..=0.5).text("frequency"))
                    .changed();

                ui.separator();
                ui.heading("Moisture noise");
                changed |= ui
                    .add(egui::Slider::new(&mut w.moisture_octs, 1..=10).text("octaves"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut w.moisture_freq, 0.005..=0.5).text("frequency"))
                    .changed();

                ui.separator();
                ui.heading("Island Bonus");
                changed |= ui
                    .add(egui::Slider::new(&mut w.island_size, 0.005..=1.0).text("size"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut w.island_height, 0.005..=1.0).text("height"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut w.island_falloff, 1.0..=4.0).text("falloff"))
                    .changed();
            });

            hovered = ctx.is_pointer_over_area() || ctx.wants_pointer_input();
        });

        self.ui_hovered = hovered;
        if changed {
            self.world.generate();
        }
    }

    async fn game_loop(&mut self) {
        loop {
            clear_background(BLACK);

            self.cam.update();
            self.cam.apply();

            self.get_user_input();

            self.draw();

            set_default_camera();
            self.render_debug_menu();
            egui_macroquad::draw();

            next_frame().await
        }
    }
}

#[macroquad::main("Main")]
async fn main() {
    let mut game = Game::init();
    game.game_loop().await;
}

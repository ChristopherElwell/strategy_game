use egui_macroquad::egui;
use macroquad::prelude::*;

mod camera;
mod pos;
mod world;
use camera::HexCamera;
use pos::HexPos;
use world::{GenParams, Tile, World};

struct Game {
    world: World,
    cam: HexCamera,
    cursor_tile: HexPos,
    ui_hovered: bool,
    seed: u32,
}

impl Game {
    fn init() -> Self {
        let mut world = World::new(None, None);
        world.generate(None);
        Game {
            world,
            cam: HexCamera::default(),
            cursor_tile: HexPos::default(),
            ui_hovered: false,
            seed: 0,
        }
    }

    fn get_user_input(&mut self) {
        if self.ui_hovered {
            return;
        }
        let cursor = self.cam.cursor_pos();
        let h = (cursor.y / Tile::ROW_H).round() as usize;
        let shift = if h % 2 == 1 { Tile::HEX_W / 2.0 } else { 0.0 };
        let w = ((cursor.x - shift) / Tile::HEX_W).round() as usize;
        self.cursor_tile = HexPos { x: w, y: h };
    }

    fn render_debug_menu(&mut self) {
        let mut changed = false;
        let mut hovered = false;
        let params = &mut self.world.params;

        egui_macroquad::ui(|ctx| {
            egui::Window::new("World gen").show(ctx, |ui| {
            ui.label(format!("FPS: {}", get_fps()));
                ui.heading("Biome thresholds");
                changed |= ui
                    .add(egui::Slider::new(&mut params.sea_floor, -1.0..=1.0).text("sea floor"))
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut params.desert_moisture_ub, -1.0..=1.0)
                            .text("desert moisture ub"),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut params.plains_moisture_ub, -1.0..=1.0)
                            .text("plains moisture ub"),
                    )
                    .changed();

                ui.separator();
                ui.heading("Elevation noise");
                changed |= ui
                    .add(egui::Slider::new(&mut params.elevation_octs, 1..=10).text("octaves"))
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut params.elevation_freq, 0.005..=0.5)
                            .text("frequency"),
                    )
                    .changed();

                ui.separator();
                ui.heading("Moisture noise");
                changed |= ui
                    .add(egui::Slider::new(&mut params.moisture_octs, 1..=10).text("octaves"))
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut params.moisture_freq, 0.005..=0.5).text("frequency"),
                    )
                    .changed();

                ui.separator();
                ui.heading("Island Bonus");
                changed |= ui
                    .add(egui::Slider::new(&mut params.island_size, 0.005..=1.0).text("size"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut params.island_height, 0.005..=1.0).text("height"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut params.island_falloff, 1.0..=4.0).text("falloff"))
                    .changed();

                ui.separator();
                ui.heading("World Size");
                changed |= ui
                    .add(egui::Slider::new(&mut params.width, 10..=100).text("Width"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut params.height, 10..=100).text("Height"))
                    .changed();
            });

            hovered = ctx.is_pointer_over_area() || ctx.wants_pointer_input();
        });

        self.ui_hovered = hovered;
        if changed {
            self.world.generate(Some(self.seed));
        }

        if is_key_pressed(KeyCode::Space) {
            self.seed += 1;
            self.world.generate(Some(self.seed));
        }
    }

    async fn game_loop(&mut self) {
        loop {
            clear_background(BLACK);

            self.cam.update();
            self.cam.apply();

            self.get_user_input();

            self.world.draw(self.cursor_tile);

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

use egui_macroquad::egui;
use macroquad::prelude::*;

mod camera;
mod pos;
mod terrain_noise;
mod tile;
mod world;
use camera::HexCamera;
use tile::TileKind;
use world::World;

use crate::world::GenParams;

struct Game {
    world: World,
    cam: HexCamera,
    ui_hovered: bool,
    seed: u32,
    gen_params: GenParams,
}

impl Game {
    fn init() -> Self {
        let mut world = World::new(None, None);
        world.generate(None);
        Game {
            world,
            cam: HexCamera::default(),
            ui_hovered: false,
            seed: 0,
            gen_params: GenParams::default(),
        }
    }

    fn get_user_input(&mut self) -> Option<Vec2> {
        if is_key_pressed(KeyCode::G) {
            self.world.toggle_grid();
        }
        if self.ui_hovered {
            return None;
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            Some(self.cam.cursor_pos())
        } else {
            None
        }
    }

    fn render_debug_menu(&mut self) {
        let mut changed = false;
        egui_macroquad::ui(|ctx| {
            egui::Window::new("World gen")
                .default_width(520.0)
                .default_open(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label(format!("FPS: {}", get_fps()));
                    ui.separator();

                    ui.columns(2, |cols| {
                        // ---------- LEFT COLUMN ----------
                        {
                            let ui = &mut cols[0];

                            changed |= self.gen_params.elevation_params.ui(ui, "Elevation noise");
                            changed |= self.gen_params.ridge_params.ui(ui, "Ridge noise");
                            changed |= self.gen_params.moisture_params.ui(ui, "Moisture noise");
                            changed |= self.gen_params.temperature_params.ui(ui, "Temperature noise");
                            changed |= self.gen_params.warp_params.ui(ui, "Warp noise");
                            changed |= self.gen_params.grain_params.ui(ui, "Grain noise");
                            ui.separator();
                            egui::CollapsingHeader::new("World Size").show(ui, |ui| {
                                changed |= ui
                                    .add(
                                        egui::Slider::new(&mut self.gen_params.width, 10..=100)
                                            .text("Width"),
                                    )
                                    .changed();
                                changed |= ui
                                    .add(
                                        egui::Slider::new(&mut self.gen_params.height, 10..=100)
                                            .text("Height"),
                                    )
                                    .changed();
                            });

                            egui::CollapsingHeader::new("Texture").show(ui, |ui| {
                                changed |= ui
                                    .add(
                                        egui::Slider::new(&mut self.gen_params.px_per_w_unit, 2..=128)
                                            .text("Pixels per world unit"),
                                    )
                                    .changed();
                            });
                        }

                        // ---------- RIGHT COLUMN ----------
                        {
                            let ui = &mut cols[1];
                            egui::ScrollArea::vertical().show(ui, |ui| {
                                for kind in TileKind::ALL {
                                    changed |= self
                                        .gen_params
                                        .biome_detail_params
                                        .at_mut(kind)
                                        .ui(ui, &kind.to_string());
                                }
                            });
                        }
                    });
                });
        });

        if is_key_pressed(KeyCode::Space) {
            self.seed += 1;
            self.world.set_params(&self.gen_params);
            self.world.generate(Some(self.seed));
        }
        if is_key_pressed(KeyCode::Enter) {
            self.world.set_params(&self.gen_params);
            self.world.generate(Some(self.seed));
        }
    }

    async fn game_loop(&mut self) {
        loop {
            self.cam.update();
            self.cam.apply();

            let cursor_pos = self.get_user_input();

            self.world.draw(cursor_pos);

            set_default_camera();
            self.render_debug_menu();
            draw_rectangle(10.0, 10.0, 30.0, 30.0, Color::new(0.0, 0.0, 0.0, 0.0));
            egui_macroquad::draw();

            next_frame().await
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Hex Game".to_owned(),
        window_width: 1280,
        window_height: 720,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::init();
    game.game_loop().await;
}

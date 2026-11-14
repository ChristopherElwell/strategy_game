use egui_macroquad::egui;
use macroquad::prelude::*;

mod camera;
mod pos;
mod terrain_noise;
mod tile;
mod world;
use camera::HexCamera;
use terrain_noise::{NoiseParams};
use tile::{TileKind, TileParam};
use world::World;

use crate::{terrain_noise::TerrainNoises, tile::Tile, world::GenParams};

struct Game {
    world: World,
    cam: HexCamera,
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
            ui_hovered: false,
            seed: 0,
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
        let mut hovered = false;
        let mut params = self.world.params().clone();

        egui_macroquad::ui(|ctx| {
            egui::Window::new("World gen")
                .default_width(520.0)
                .default_open(false)
                .show(ctx, |ui| {
                    ui.label(format!("FPS: {}", get_fps()));
                    ui.separator();

                    ui.columns(2, |cols| {
                        // ---------- LEFT COLUMN ----------
                        {
                            let ui = &mut cols[0];

                            changed |= params.elevation_params.ui(
                                ui,
                                "Elevation noise",
                            );
                            changed |= params.ridge_params.ui(
                                ui,
                                "Ridge noise",
                            );
                            changed |= params.moisture_params.ui(
                                ui,
                                "Moisture noise",
                            );
                            changed |= params.temperature_params.ui(
                                ui,
                                "Temperature noise",
                            );
                            changed |= params.warp_params.ui(
                                ui,
                                "Warp noise",
                            );
                            changed |= params.grain_params.ui(
                                ui,
                                "Grain noise",
                            );
                        ui.separator();
                        egui::CollapsingHeader::new("World Size")
                            .show(ui, |ui| {
                                changed |= ui
                                    .add(
                                        egui::Slider::new(&mut params.width, 10..=100)
                                            .text("Width"),
                                    )
                                    .changed();
                                changed |= ui
                                    .add(
                                        egui::Slider::new(&mut params.height, 10..=100)
                                            .text("Height"),
                                    )
                                    .changed();
                            });

                        egui::CollapsingHeader::new("Texture")
                            .show(ui, |ui| {
                                changed |= ui
                                    .add(
                                        egui::Slider::new(&mut params.px_per_w_unit, 2..=128)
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
                                    changed |= params.biome_detail_params.at_mut(kind).ui(
                                        ui,
                                        &kind.to_string(),
                                    );
                                }
                            });
                        }
                    });
                });
        });
        self.ui_hovered = hovered;
        self.world.set_params(&params);

        if is_key_pressed(KeyCode::Space) {
            self.seed += 1;
            self.world.generate(Some(self.seed));
        }
        if is_key_pressed(KeyCode::Enter) {
            self.world.generate(Some(self.seed));
        }
    }

    fn colour32(c: macroquad::color::Color) -> egui::Color32 {
        egui::Color32::from_rgb(
            (c.r * 255.0) as u8,
            (c.g * 255.0) as u8,
            (c.b * 255.0) as u8,
        )
    }

    pub fn stats_ui(&self, ctx: &egui::Context, sums: &TileParam<usize>, maxes: &TileParam<usize>) {
        let total: usize = TileKind::ALL.iter().map(|&k| *sums.at(k)).sum();

        egui::Window::new("World stats").show(ctx, |ui| {
            egui::Grid::new("stats_grid")
                .striped(true)
                .num_columns(4)
                .show(ui, |ui| {
                    ui.strong("Biome");
                    ui.strong("Tiles");
                    ui.strong("Share");
                    ui.strong("Largest group");
                    ui.end_row();

                    for kind in TileKind::ALL {
                        let sum = *sums.at(kind);
                        let share = if total > 0 {
                            sum as f32 * 100.0 / total as f32
                        } else {
                            0.0
                        };

                        ui.colored_label(Self::colour32(kind.colour()), format!("{kind:?}"));
                        ui.label(sum.to_string());
                        ui.label(format!("{share:.1}%"));
                        ui.label(maxes.at(kind).to_string());
                        ui.end_row();
                    }

                    ui.strong("Total");
                    ui.strong(total.to_string());
                    ui.end_row();
                });
        });
    }

    async fn game_loop(&mut self) {
        loop {
            self.cam.update();
            self.cam.apply();

            let cursor_pos = self.get_user_input();

            self.world.draw(cursor_pos);

            set_default_camera();
            self.render_debug_menu();
            egui_macroquad::draw();

            next_frame().await
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Hex Game".to_owned(),
        window_width: 1280,
        window_height:720,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::init();
    game.game_loop().await;
}

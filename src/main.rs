use egui_macroquad::egui;
use macroquad::prelude::*;

mod camera;
mod pos;
mod tile;
mod world;
use camera::HexCamera;
use tile::{TileKind, TileParam};
use world::World;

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
            egui::Window::new("World gen").show(ctx, |ui| {
                ui.label(format!("FPS: {}", get_fps()));
                ui.heading("Biome thresholds");
                changed |= ui
                    .add(egui::Slider::new(&mut params.sea_floor, -1.0..=1.0).text("sea floor"))
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut params.mountain_elevation_lb, -1.0..=1.0)
                            .text("Mountain Elevation LB"),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut params.tundra_temp_ub, -1.0..=1.0)
                            .text("Tundra Temp UB"),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut params.desert_temp_lb, -1.0..=1.0)
                            .text("Desert Temp LB"),
                    )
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
                ui.heading("Ridge noise");
                changed |= ui
                    .add(egui::Slider::new(&mut params.ridge_octs, 1..=10).text("octaves"))
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut params.ridge_freq, 0.005..=0.5)
                            .text("frequency"),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut params.ridge_amp, 0.005..=0.5)
                            .text("Amplitude"),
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
                ui.heading("Temperature noise");
                changed |= ui
                    .add(egui::Slider::new(&mut params.temp_octs, 1..=10).text("octaves"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut params.temp_freq, 0.005..=0.5).text("frequency"))
                    .changed();

                ui.separator();
                ui.heading("Warp Noise");
                changed |= ui
                    .add(egui::Slider::new(&mut params.warp_octs, 1..=10).text("octaves"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut params.warp_freq, 0.005..=50.0).text("frequency"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut params.warp_amp, 0.005..=5.0).text("Amp"))
                    .changed();

                ui.separator();
                ui.heading("Ocean Detail Noise");
                changed |= ui
                    .add(
                        egui::Slider::new(params.detail_octs.at_mut(TileKind::Ocean), 1..=10)
                            .text("octaves"),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(
                            params.detail_freqs.at_mut(TileKind::Ocean),
                            0.005..=50.0,
                        )
                        .text("frequency"),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(params.detail_amps.at_mut(TileKind::Ocean), 0.005..=5.0)
                            .text("Amp"),
                    )
                    .changed();

                ui.separator();
                ui.heading("Plains Detail Noise");
                changed |= ui
                    .add(
                        egui::Slider::new(params.detail_octs.at_mut(TileKind::Plains), 1..=10)
                            .text("octaves"),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(
                            params.detail_freqs.at_mut(TileKind::Plains),
                            0.005..=50.0,
                        )
                        .text("frequency"),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(params.detail_amps.at_mut(TileKind::Plains), 0.005..=5.0)
                            .text("Amp"),
                    )
                    .changed();

                ui.separator();
                ui.heading("Desert Detail Noise");
                changed |= ui
                    .add(
                        egui::Slider::new(params.detail_octs.at_mut(TileKind::Desert), 1..=10)
                            .text("octaves"),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(
                            params.detail_freqs.at_mut(TileKind::Desert),
                            0.005..=50.0,
                        )
                        .text("frequency"),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(params.detail_amps.at_mut(TileKind::Desert), 0.005..=5.0)
                            .text("Amp"),
                    )
                    .changed();

                ui.separator();
                ui.heading("Forest Detail Noise");
                changed |= ui
                    .add(
                        egui::Slider::new(params.detail_octs.at_mut(TileKind::Forest), 1..=10)
                            .text("octaves"),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(
                            params.detail_freqs.at_mut(TileKind::Forest),
                            0.005..=50.0,
                        )
                        .text("frequency"),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(params.detail_amps.at_mut(TileKind::Forest), 0.005..=5.0)
                            .text("Amp"),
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

                ui.separator();
                ui.heading("Texture");
                changed |= ui
                    .add(
                        egui::Slider::new(&mut params.px_per_w_unit, 2..=128)
                            .text("Pixels per world unit"),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut params.blend_radius, 0.005..=5.0)
                            .text("Blending Radius"),
                    )
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut params.blend_falloff, 1..=5).text("Blend Falloff"))
                    .changed();
            });

            hovered = ctx.is_pointer_over_area() || ctx.wants_pointer_input();
            let (sums, maxes) = self.world.get_stats();
            self.stats_ui(ctx, &sums, &maxes);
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
#[macroquad::main("Main")]
async fn main() {
    let mut game = Game::init();
    game.game_loop().await;
}

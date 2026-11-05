use super::World;
use crate::pos::{HexDir, HexPos};
use crate::world::{self, Tile, TileKind};
use macroquad::prelude::*;
use rayon::prelude::*;
use noise::{Fbm, MultiFractal, NoiseFn, Perlin};

impl World {
    pub fn build_text(&mut self) {
        self.warp_x_map = Fbm::<Perlin>::new(self.seed.wrapping_add(Self::WARP_X_SEED_OFFSET))
            .set_octaves(self.params.warp_octs)
            .set_frequency(self.params.warp_freq)
            .set_lacunarity(2.0)
            .set_persistence(0.5);
        self.warp_y_map = Fbm::<Perlin>::new(self.seed.wrapping_add(Self::WARP_Y_SEED_OFFSET))
            .set_octaves(self.params.warp_octs)
            .set_frequency(self.params.warp_freq)
            .set_lacunarity(2.0)
            .set_persistence(0.5);
        for kind in TileKind::ALL {
            *self.detail_maps.at_mut(kind) = Fbm::<Perlin>::new(self.seed.wrapping_add(Self::DETAIL_SEED_OFFSET))
            .set_octaves(*self.params.detail_octs.at(kind))
            .set_frequency(*self.params.detail_freqs.at(kind))
            .set_lacunarity(2.0)
            .set_persistence(0.5);
        }

        let (world_width, world_height) = self.world_size();
        let text_width = (world_width * self.params.px_per_w_unit as f32).ceil() as usize;
        let text_height = (world_height * self.params.px_per_w_unit as f32).ceil() as usize;

        let mut img = Image::gen_image_color(
            text_width as u16,
            text_height as u16,
            TileKind::Ocean.colour(),
        );
        img.get_image_data_mut()
            .par_iter_mut()
            .enumerate()
            .for_each(|(idx, pixel)| {

            let px = idx % text_width;
            let py = idx / text_width;
                let colour = self.colour_at_world(px as f64 / self.params.px_per_w_unit as f64, py as f64 / self.params.px_per_w_unit as f64);
                *pixel = colour.into();
            });
        let tex = Texture2D::from_image(&img);
        tex.set_filter(FilterMode::Nearest);
        self.texture = Some(tex);
    }

    fn colour_at_world(&self, x: f64, y: f64) -> Color {
        let warped_w = Vec2::new(
            (x + self.params.warp_amp * self.warp_x_map.get([x, y])) as f32,
            (y + self.params.warp_amp * self.warp_y_map.get([x, y])) as f32,
        );
        let warped_h = HexPos::from_world(warped_w);

        let mut sum = [0.0f32; 3];
        let mut total = 0.0f32;

        let neighbourhood = std::iter::once(warped_h).chain(warped_h.neighbours());
        for neighbour in neighbourhood {
            let kind = self.at(neighbour).map_or(TileKind::Ocean, |t| t.kind);
            let d = (neighbour.to_world() - warped_w).length();
            let w = (1.0 - d / self.params.blend_radius).max(0.0).powi(self.params.blend_falloff as i32);
            let c = kind.colour();
            sum[0] += c.r * w;
            sum[1] += c.g * w;
            sum[2] += c.b * w;
            total += w;
        }

            let root_kind = self.at(warped_h).map_or(TileKind::Ocean, |t| t.kind);

        let detail = (self.params.detail_amps.at(root_kind) * self.detail_maps.at(root_kind).get([x, y])) as f32;
        let r = (sum[0] / total + detail).clamp(0.0, 1.0);
        let g = (sum[1] / total + detail).clamp(0.0, 1.0);
        let b = (sum[2] / total + detail).clamp(0.0, 1.0);
        Color::new(r, g, b, 1.0)
    }
}

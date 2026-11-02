use macroquad::prelude::*;
use noise::{Fbm, MultiFractal, NoiseFn, Perlin};

use crate::pos::HexPos;

#[derive(Clone, Copy, PartialEq)]
pub enum Tile {
    Ocean,
    Desert,
    Forest,
    Plains,
}

impl Tile {
    pub const HEX_W: f32 = 1.732_050_8; // sqrt(3)
    pub const ROW_H: f32 = 1.5;

    pub fn colour(self) -> Color {
        match self {
            Tile::Ocean => Color::from_hex(0x3a7ca5),  // calm blue
            Tile::Desert => Color::from_hex(0xe8cf8a), // warm sand
            Tile::Plains => Color::from_hex(0x9cc96b), // light meadow green
            Tile::Forest => Color::from_hex(0x2f7d46), // deep green
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct GenParams {
    pub height: usize,
    pub width: usize,

    pub sea_floor: f64,
    pub desert_moisture_ub: f64,
    pub plains_moisture_ub: f64,

    pub elevation_octs: usize,
    pub elevation_freq: f64,
    pub moisture_octs: usize,
    pub moisture_freq: f64,
    pub island_size: f64,
    pub island_height: f64,
    pub island_falloff: f64,
}

impl Default for GenParams {
    fn default() -> GenParams {
        GenParams {
            height: 50,
            width: 50,
            sea_floor: 0.0,
            desert_moisture_ub: -0.2,
            plains_moisture_ub: 0.2,

            elevation_octs: 2,
            elevation_freq: 0.12,
            moisture_octs: 3,
            moisture_freq: 0.13,

            island_size: 1.0,
            island_height: 0.8,
            island_falloff: 2.0,
        }
    }
}

impl GenParams {
    pub fn tile_from_stats(&self, elevation: f64, moisture: f64) -> Tile {
        if elevation <= self.sea_floor {
            return Tile::Ocean;
        }
        if moisture <= self.desert_moisture_ub {
            return Tile::Desert;
        }
        if moisture <= self.plains_moisture_ub {
            return Tile::Plains;
        }
        Tile::Forest
    }
}

pub struct World {
    pub tiles: Vec<Tile>,

    pub seed: u32,

    pub elevation_map: Fbm<Perlin>,
    pub moisture_map: Fbm<Perlin>,

    pub params: GenParams,
}

impl World {
    const BORDER_THICKNESS: f32 = 0.02;

    pub fn set_params(&mut self, params: &GenParams) {
        self.params = *params;
    }

    pub fn generate(&mut self, seed: Option<u32>) {
        self.seed = match seed {
            Some(p) => p,
            None => self.seed,
        };

        self.elevation_map = Fbm::<Perlin>::new(self.seed)
            .set_octaves(self.params.elevation_octs)
            .set_frequency(self.params.elevation_freq)
            .set_lacunarity(2.0)
            .set_persistence(0.5);
        self.moisture_map = Fbm::<Perlin>::new(self.seed + 1)
            .set_octaves(self.params.moisture_octs)
            .set_frequency(self.params.moisture_freq)
            .set_lacunarity(2.0)
            .set_persistence(0.5);

        self.tiles = (0..self.params.height)
            .flat_map(|h| (0..self.params.width).map(move |w| (w, h)))
            .map(|(w, h)| {
                self.params
                    .tile_from_stats(self.elevation(w, h), self.moisture(w, h))
            })
            .collect();
    }

    pub fn elevation(&self, w: usize, h: usize) -> f64 {
        let (x, y) = Self::tile_pos(w, h);

        // center of the actual tile layout, in world units
        let cx =
            ((self.params.width - 1) as f64 * Tile::HEX_W as f64 + Tile::HEX_W as f64 / 2.0) / 2.0;
        let cy = ((self.params.height - 1) as f64 * Tile::ROW_H as f64) / 2.0;

        // one radius for both axes keeps the island round
        let radius = cx.min(cy) * self.params.island_size;

        let d = (((x - cx).powi(2) + (y - cy).powi(2)).sqrt() / radius).min(1.0);
        let mask = 1.0 - d.powf(self.params.island_falloff); // 1 center, 0 at radius and beyond

        let noise = self.elevation_map.get([x, y]);
        noise + self.params.island_height * (mask - 0.5) * 2.0
    }

    pub fn moisture(&self, w: usize, h: usize) -> f64 {
        let (x, y) = Self::tile_pos(w, h);
        self.moisture_map.get([x, y])
    }

    fn tile_pos(w: usize, h: usize) -> (f64, f64) {
        let shift = if h % 2 == 1 {
            Tile::HEX_W as f64 / 2.0
        } else {
            0.0
        };
        (
            w as f64 * Tile::HEX_W as f64 + shift,
            h as f64 * Tile::ROW_H as f64,
        )
    }

    pub fn new(seed: Option<u32>, params: Option<GenParams>) -> Self {
        let params = params.unwrap_or_default();
        let seed = seed.unwrap_or_else(rand::rand);
        World {
            tiles: vec![Tile::Ocean; params.width * params.height],
            seed,
            elevation_map: Fbm::<Perlin>::new(seed),
            moisture_map: Fbm::<Perlin>::new(seed + 1),
            params,
        }
    }

    pub fn draw(&self, cursor_tile: HexPos) {
        clear_background(Tile::Ocean.colour());

        for h in 0..self.params.height {
            let shift = if h % 2 == 1 { Tile::HEX_W / 2.0 } else { 0.0 };
            for w in 0..self.params.width {
                let index = h * self.params.width + w;
                let tile = self.tiles[index];
                if (tile == Tile::Ocean){
                    continue;
                }
                let x0 = w as f32 * Tile::HEX_W + shift;
                let y0 = h as f32 * Tile::ROW_H;
                let colour = if index == cursor_tile.index(self.params.width) {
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
    }
}

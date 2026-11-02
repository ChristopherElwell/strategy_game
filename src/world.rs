use macroquad::prelude::*;
use noise::{Fbm, MultiFractal, NoiseFn, Perlin};

#[derive(Clone, Copy, PartialEq)]
pub enum Tile {
    Ocean,
    Desert,
    Forest,
    Plains,
}

impl Tile {
    const ALL: [Tile; 4] = [Tile::Ocean, Tile::Desert, Tile::Forest, Tile::Plains];

    pub const HEX_W: f32 = 1.732_050_8; // sqrt(3)
    pub const ROW_H: f32 = 1.5;

    fn random() -> Tile {
        Self::ALL[rand::gen_range(0, Self::ALL.len())]
    }

    pub fn colour(self) -> Color {
        match self {
            Tile::Ocean => Color::from_hex(0x3a7ca5),  // calm blue
            Tile::Desert => Color::from_hex(0xe8cf8a), // warm sand
            Tile::Plains => Color::from_hex(0x9cc96b), // light meadow green
            Tile::Forest => Color::from_hex(0x2f7d46), // deep green
        }
    }

    pub fn border_colour(self) -> Color {
        match self {
            Tile::Ocean => Color::from_hex(0x2b5f84),
            Tile::Desert => Color::from_hex(0xc4a95f),
            Tile::Plains => Color::from_hex(0x74a24a),
            Tile::Forest => Color::from_hex(0x1f5a31),
        }
    }
}

pub struct World {
    pub tiles: Vec<Tile>,
    pub height: usize,
    pub width: usize,

    seed: u32,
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

    pub elevation_map: Fbm<Perlin>,
    pub moisture_map: Fbm<Perlin>,
}

impl World {
    pub fn generate(&mut self) {
        self.elevation_map = Fbm::<Perlin>::new(self.seed)
            .set_octaves(self.elevation_octs)
            .set_frequency(self.elevation_freq)
            .set_lacunarity(2.0)
            .set_persistence(0.5);
        self.moisture_map = Fbm::<Perlin>::new(self.seed + 1)
            .set_octaves(self.moisture_octs)
            .set_frequency(self.moisture_freq)
            .set_lacunarity(2.0)
            .set_persistence(0.5);

        self.tiles = (0..self.height)
            .flat_map(|h| (0..self.width).map(move |w| (w, h)))
            .map(|(w, h)| self.tile_from_stats(self.elevation(w, h), self.moisture(w, h)))
            .collect();
    }

    pub fn elevation(&self, w: usize, h: usize) -> f64 {
        let (x, y) = Self::tile_pos(w, h);

        // center of the actual tile layout, in world units
        let cx = ((self.width - 1) as f64 * Tile::HEX_W as f64 + Tile::HEX_W as f64 / 2.0) / 2.0;
        let cy = ((self.height - 1) as f64 * Tile::ROW_H as f64) / 2.0;

        // one radius for both axes keeps the island round
        let radius = cx.min(cy) * self.island_size;

        let d = (((x - cx).powi(2) + (y - cy).powi(2)).sqrt() / radius).min(1.0);
        let mask = 1.0 - d.powf(self.island_falloff); // 1 center, 0 at radius and beyond

        let noise = self.elevation_map.get([x, y]);
        noise + self.island_height * (mask - 0.5) * 2.0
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

    pub fn new(seed: u32, height: usize, width: usize) -> Self {
        World {
            tiles: vec![Tile::Ocean; width * height],
            height,
            width,
            seed,
            sea_floor: 0.2,
            desert_moisture_ub: 0.4,
            plains_moisture_ub: 0.6,

            elevation_octs: 2,
            elevation_freq: 0.05,
            moisture_octs: 2,
            moisture_freq: 0.1,
            elevation_map: Fbm::<Perlin>::new(seed),
            moisture_map: Fbm::<Perlin>::new(seed + 1),

            island_size: 0.8,
            island_height: 0.5,
            island_falloff: 2.0,
        }
    }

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

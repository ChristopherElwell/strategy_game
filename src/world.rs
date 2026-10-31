use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Tile {
    Ocean,
    Desert,
    Forest,
    Plains,
}

impl Tile {
    const ALL: [Tile; 4] = [Tile::Ocean, Tile::Desert, Tile::Forest, Tile::Plains];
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
}

impl World {
    pub fn generate(seed: u64, height: usize, width: usize) -> Self {
        let mut tiles = vec![Tile::Ocean; width * height];
        rand::srand(seed);
        for t in tiles.iter_mut() {
            *t = Tile::random();
        }
        World {
            tiles,
            height,
            width,
        }
    }
}

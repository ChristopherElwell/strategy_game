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

    pub fn color(self) -> Color {
        match self {
            Tile::Ocean => BLUE,
            Tile::Desert => YELLOW,
            Tile::Plains => GREEN,
            Tile::Forest => GREEN,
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

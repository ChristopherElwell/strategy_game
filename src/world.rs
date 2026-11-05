use std::{collections::HashSet, vec};

use macroquad::prelude::*;
use noise::{Fbm, MultiFractal, NoiseFn, Perlin};

use crate::pos::{HexDir, HexPos};

#[derive(Clone, Copy, PartialEq)]
pub enum TileKind {
    Ocean,
    Desert,
    Forest,
    Plains,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Tile {
    pub kind: TileKind,
    pub group: Option<usize>,
}

impl Tile {
    pub const HEX_W: f32 = 1.732_050_8; // sqrt(3)
    pub const ROW_H: f32 = 1.5;

    fn colour(self) -> Color {
        self.kind.colour()
    }
}

impl TileKind {
    pub fn colour(self) -> Color {
        match self {
            TileKind::Ocean => Color::from_hex(0x3a7ca5), // calm blue
            TileKind::Desert => Color::from_hex(0xe8cf8a), // warm sand
            TileKind::Plains => Color::from_hex(0x9cc96b), // light meadow green
            TileKind::Forest => Color::from_hex(0x2f7d46), // deep green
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
            return Tile {
                kind: TileKind::Ocean,
                group: None,
            };
        }
        if moisture <= self.desert_moisture_ub {
            return Tile {
                kind: TileKind::Desert,
                group: None,
            };
        }
        if moisture <= self.plains_moisture_ub {
            return Tile {
                kind: TileKind::Plains,
                group: None,
            };
        }
        Tile {
            kind: TileKind::Forest,
            group: None,
        }
    }
}

pub struct World {
    pub tiles: Vec<Tile>,

    pub seed: u32,

    pub elevation_map: Fbm<Perlin>,
    pub moisture_map: Fbm<Perlin>,

    pub params: GenParams,

    groups: Vec<HashSet<HexPos>>,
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
        self.index();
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
            tiles: vec![
                Tile {
                    kind: TileKind::Ocean,
                    group: None
                };
                params.width * params.height
            ],
            seed,
            elevation_map: Fbm::<Perlin>::new(seed),
            moisture_map: Fbm::<Perlin>::new(seed + 1),
            params,
            groups: Vec::new(),
        }
    }

    pub fn draw(&self, cursor_pos: Option<Vec2>) {
        clear_background(TileKind::Ocean.colour());

        let cursor_idx = cursor_pos.and_then(|p| self.cursor_to_idx(p));
        let cursor_pos = cursor_idx.map(|i| self.pos(i));
        let neighbours = cursor_pos.map(|p| p.neighbours());
        let cursor_group = cursor_idx.map(|i| self.tiles[i].group);

        for h in 0..self.params.height {
            let shift = if h % 2 == 1 { Tile::HEX_W / 2.0 } else { 0.0 };
            for w in 0..self.params.width {
                let index = h * self.params.width + w;
                let pos = self.pos(index);
                let tile = self.tiles[index];
                if tile.kind == TileKind::Ocean {
                    continue;
                }
                let x0 = w as f32 * Tile::HEX_W + shift;
                let y0 = h as f32 * Tile::ROW_H;
                let colour = if Some(tile.group) == cursor_group {
                    RED
                } else if Some(index) == cursor_idx {
                    BLUE
                } else {
                    tile.colour()
                };
                // let colour = if neighbours.as_ref().is_some_and(|p| p.contains(&pos)) {
                //     RED
                // } else {
                //     tile.colour()
                // };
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

    pub fn idx(&self, p: HexPos) -> Option<usize> {
        let row = p.r;
        let col = p.q + (p.r - (p.r & 1)) / 2;
        let (w, h) = (self.params.width as i32, self.params.height as i32);
        if col < 0 || row < 0 || col >= w || row >= h {
            return None;
        }
        Some(row as usize * self.params.width + col as usize)
    }
    fn pos(&self, index: usize) -> HexPos {
        let w = (index % self.params.width) as i32;
        let h = (index / self.params.width) as i32;
        HexPos {
            q: w - (h - (h & 1)) / 2,
            r: h,
        }
    }

    fn cursor_to_idx(&self, cursor: Vec2) -> Option<usize> {
        if cursor.y < 0.0 || cursor.x < 0.0 {
            return None;
        }
        let h = (cursor.y / Tile::ROW_H).round() as usize;
        let shift = if h % 2 == 1 { Tile::HEX_W / 2.0 } else { 0.0 };
        let w = ((cursor.x - shift) / Tile::HEX_W).round() as usize;
        if w >= self.params.width || h >= self.params.height {
            return None;
        }
        let idx = w + h * self.params.width;
        if idx < self.tiles.len() {
            Some(idx)
        } else {
            None
        }
    }

    pub fn at(&self, pos: HexPos) -> Option<&Tile> {
        let idx = self.idx(pos);
        match idx {
            None => None,
            Some(p) => Some(&self.tiles[p]),
        }
    }

    fn at_mut(&mut self, pos: HexPos) -> Option<&mut Tile> {
        let idx = self.idx(pos);
        match idx {
            None => None,
            Some(p) => Some(&mut self.tiles[p]),
        }
    }

    pub fn index(&mut self) {
        let mut group_idx: usize = 0;

        for idx in 0..self.tiles.len() {
            if self.tiles[idx].group.is_some() {
                continue;
            }

            let mut set: HashSet<HexPos> = HashSet::new();
            self.flood_search(&mut set, self.pos(idx), group_idx);
            self.groups.push(set);
            group_idx += 1;
        }
    }

    fn flood_search(&mut self, set: &mut HashSet<HexPos>, root_pos: HexPos, group_id: usize) {
        let Some(root_tile) = self.at(root_pos) else {
            panic!();
            return;
        };
        let root_kind = root_tile.kind;
        let mut stack = vec![root_pos];

        while let Some(next_pos) = stack.pop() {
            let Some(tile) = self.at_mut(next_pos) else {
                continue;
            };
            if tile.group.is_some() || tile.kind != root_kind {
                continue;
            }
            set.insert(next_pos);
            tile.group = Some(group_id);
            stack.extend(next_pos.neighbours().iter().copied());
        }
    }
}

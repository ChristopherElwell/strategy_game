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
    pub const HEX_SIDE_LENGTH: f32 = 1.0;

    fn colour(self) -> Color {
        self.kind.colour()
    }
    fn highlighted(self) -> Color {
        self.kind.highlighted()
    }
}

impl TileKind {
    const HIGHLIGHT_COLOUR: Color = Color::from_rgba(0xFF, 0xFF, 0xFF, 0x10);
    const HIGHLIGHT_BORDER_COLOUR: Color = Color::from_rgba(0x00, 0x00, 0x00, 0x30);
    
    pub fn colour(self) -> Color {
        match self {
            TileKind::Ocean => Color::from_hex(0x3a7ca5), // calm blue
            TileKind::Desert => Color::from_hex(0xe8cf8a), // warm sand
            TileKind::Plains => Color::from_hex(0x9cc96b), // light meadow green
            TileKind::Forest => Color::from_hex(0x2f7d46), // deep green
        }
    }

    pub fn highlighted(self) -> Color {
        let base = self.colour();
        let h = Self::HIGHLIGHT_COLOUR;
        let a = h.a;
        Color::new(
            base.r * (1.0 - a) + h.r * a,
            base.g * (1.0 - a) + h.g * a,
            base.b * (1.0 - a) + h.b * a,
            base.a, // base tiles are opaque, so keep that
        )
    }

    pub fn highlighted_border(self) -> Color {
        let base = self.colour();
        let h = Self::HIGHLIGHT_BORDER_COLOUR;
        let a = h.a;
        Color::new(
            base.r * (1.0 - a) + h.r * a,
            base.g * (1.0 - a) + h.g * a,
            base.b * (1.0 - a) + h.b * a,
            base.a, // base tiles are opaque, so keep that
        )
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
    const HIGHLIGHTED_BORDER_THICKNESS: f32 = 0.1;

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

        let n_tiles = self.params.width * self.params.height;
        self.tiles = (0..n_tiles)
            .map(|idx| {
                let pos = self.pos(idx);
                self.params
                    .tile_from_stats(self.elevation(pos), self.moisture(pos))
            })
            .collect();
        self.index();
    }

    pub fn elevation(&self, pos: HexPos) -> f64 {
        let world_pos = pos.to_world();
        let x = world_pos.x as f64;
        let y = world_pos.y as f64;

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

    pub fn moisture(&self, pos: HexPos) -> f64 {
        let world_pos = pos.to_world();
        let x = world_pos.x as f64;
        let y = world_pos.y as f64;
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

    fn get_highlight_groups(&self, cursor_pos: Option<Vec2>) -> Option<usize> {
        let cursor_idx = cursor_pos.and_then(|p| self.cursor_to_idx(p));
        let cursor_tile = cursor_idx.map(|i| self.tiles[i]);
        if cursor_tile.is_none() || cursor_tile.unwrap().kind == TileKind::Ocean {
            None
        }
        else {
            cursor_idx.map(|i| self.tiles[i].group)?
        }
    }

    pub fn draw(&self, cursor: Option<Vec2>) {
        clear_background(TileKind::Ocean.colour());

        let hovered = self.get_highlight_groups(cursor);

        for (idx, tile) in self.tiles.iter().enumerate() {
            if tile.kind == TileKind::Ocean {
                continue;
            }

            let pos = self.pos(idx);
            let world_pos = pos.to_world();

            let colour = if tile.group.is_some() && tile.group == hovered {
                tile.highlighted()
            } else {
                tile.colour()
            };

            draw_hexagon(
                world_pos.x,
                world_pos.y,
                1.0 - Self::BORDER_THICKNESS,
                Self::BORDER_THICKNESS,
                true,
                GRAY,
                colour,
            );
        }

        for (idx, tile) in self.tiles.iter().enumerate() {
            if tile.group.is_none() || tile.group != hovered {
                continue;
            }

            let pos = self.pos(idx);
            let border_col = tile.kind.highlighted_border();

            for neighbour in pos
                .neighbours()
                .into_iter()
                .filter(|&p| self.at(p).is_some_and(|t| t.kind != tile.kind))
            {
                World::draw_border(pos, neighbour, border_col);
            }
        }
    }

    pub fn draw_border(a: HexPos, b: HexPos, col: Color) {
        let a = a.to_world();
        let b = b.to_world();
        let c = (a + b) / 2.0;
        let d = a - b;
        let p = Vec2::new(-d.y, d.x).normalize() * Tile::HEX_SIDE_LENGTH / 2.0;
        let l1 = c - p;
        let l2 = c + p;
        draw_line(
            l1.x,
            l1.y,
            l2.x,
            l2.y,
            Self::HIGHLIGHTED_BORDER_THICKNESS,
            col,
        );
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

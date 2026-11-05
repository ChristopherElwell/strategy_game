mod rendering;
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
    pub const NUM_KINDS: usize = 4;
    const ALL : [TileKind; Self::NUM_KINDS] = [TileKind::Ocean, TileKind::Desert, TileKind::Forest, TileKind::Plains];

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
pub struct TileParam<T> {
    pub params : [T; TileKind::NUM_KINDS],
}

impl<T: Clone> TileParam<T> {
    pub fn at(&self, kind : TileKind) -> &T {
        &self.params[kind as usize]
    }
    pub fn at_mut(&mut self, kind : TileKind) -> &mut T{
        &mut self.params[kind as usize]
    }
    pub fn new(val: T) -> TileParam<T> {
        TileParam {
            params: std::array::from_fn(|_| val.clone())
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
    pub warp_octs: usize,
    pub warp_freq: f64,
    pub warp_amp: f64,

    pub detail_octs: TileParam<usize>,
    pub detail_freqs: TileParam<f64>,
    pub detail_amps: TileParam<f64>,

    pub island_size: f64,
    pub island_height: f64,
    pub island_falloff: f64,

    pub px_per_w_unit: usize,
    pub blend_radius: f32,
    pub blend_falloff: usize,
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
            warp_octs: 3,
            warp_freq: 0.13,
            warp_amp: 1.0,

            detail_octs: TileParam::new(3),
            detail_freqs: TileParam::new(10.0),
            detail_amps: TileParam::new(0.1),

            island_size: 1.0,
            island_height: 0.8,
            island_falloff: 2.0,

            px_per_w_unit: 8,
            blend_radius: 1.1,
            blend_falloff: 2,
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
    tiles: Vec<Tile>,

    seed: u32,

    elevation_map: Fbm<Perlin>,
    moisture_map: Fbm<Perlin>,
    warp_x_map: Fbm<Perlin>,
    warp_y_map: Fbm<Perlin>,
    detail_maps: TileParam<Fbm<Perlin>>,

    params: GenParams,

    groups: Vec<HashSet<HexPos>>,

    texture: Option<Texture2D>,

    draw_grid: bool,
}

impl World {
    const BORDER_THICKNESS: f32 = 0.02;
    const HIGHLIGHTED_BORDER_THICKNESS: f32 = 0.1;
    const ELEVATION_SEED_OFFSET: u32 = 0;
    const MOISTURE_SEED_OFFSET: u32 = 1;
    const WARP_X_SEED_OFFSET: u32 = 2;
    const WARP_Y_SEED_OFFSET: u32 = 3;
    const DETAIL_SEED_OFFSET: u32 = 4;

    pub fn toggle_grid(&mut self) {
        self.draw_grid = !self.draw_grid;
    }

    pub fn set_params(&mut self, params: &GenParams) {
        self.params = *params;
    }

    pub fn params(&self) -> &GenParams {
        &self.params
    }

    pub fn generate(&mut self, seed: Option<u32>) {
        self.seed = match seed {
            Some(p) => p,
            None => self.seed,
        };

        self.elevation_map =
            Fbm::<Perlin>::new(self.seed.wrapping_add(Self::ELEVATION_SEED_OFFSET))
                .set_octaves(self.params.elevation_octs)
                .set_frequency(self.params.elevation_freq)
                .set_lacunarity(2.0)
                .set_persistence(0.5);
        self.moisture_map = Fbm::<Perlin>::new(self.seed.wrapping_add(Self::MOISTURE_SEED_OFFSET))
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
        self.build_text();
    }

    pub fn elevation(&self, pos: HexPos) -> f64 {
        let world_pos = pos.to_world();
        let x = world_pos.x as f64;
        let y = world_pos.y as f64;
        self.elevation_world_pos(x, y)
    }

    pub fn elevation_world_pos(&self, x: f64, y: f64) -> f64 {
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
        self.moisture_world_pos(x, y)
    }

    pub fn moisture_world_pos(&self, x: f64, y: f64) -> f64 {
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
            elevation_map: Fbm::<Perlin>::new(seed.wrapping_add(Self::ELEVATION_SEED_OFFSET)),
            moisture_map: Fbm::<Perlin>::new(seed.wrapping_add(Self::MOISTURE_SEED_OFFSET)),
            warp_x_map: Fbm::<Perlin>::new(seed.wrapping_add(Self::WARP_X_SEED_OFFSET)),
            warp_y_map: Fbm::<Perlin>::new(seed.wrapping_add(Self::WARP_Y_SEED_OFFSET)),
            detail_maps: TileParam::new(Fbm::<Perlin>::new(seed.wrapping_add(Self::DETAIL_SEED_OFFSET))),
            params,
            groups: Vec::new(),
            texture: None,
            draw_grid: true,
        }
    }

    fn get_highlight_groups(&self, cursor_pos: Option<Vec2>) -> Option<usize> {
        let cursor_idx = cursor_pos.and_then(|p| self.cursor_to_idx(p));
        let cursor_tile = cursor_idx.map(|i| self.tiles[i]);
        if cursor_tile.is_none() || cursor_tile.unwrap().kind == TileKind::Ocean {
            None
        } else {
            cursor_idx.map(|i| self.tiles[i].group)?
        }
    }

    pub fn world_size(&self) -> (f32, f32) {
        let w = self.params.width as f32 * Tile::HEX_W + Tile::HEX_W / 2.0;
        let h = (self.params.height as f32 - 1.0) * Tile::ROW_H + 2.0;
        (w, h)
    }

    pub fn draw(&self, cursor: Option<Vec2>) {
        clear_background(TileKind::Ocean.colour());
        let (ww, wh) = self.world_size();
        draw_texture_ex(
            self.texture
                .as_ref()
                .expect("Trying to draw with no texture"),
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(ww, wh)),
                ..Default::default()
            },
        );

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
                Color::from_rgba(0, 0, 0, 0)
                // tile.colour()
            };
            let border_colour = if self.draw_grid {
                GRAY
            } else {
                Color::from_rgba(0, 0, 0, 0)
            };

            draw_hexagon(
                world_pos.x,
                world_pos.y,
                1.0 - Self::BORDER_THICKNESS,
                Self::BORDER_THICKNESS,
                true,
                border_colour,
                Color::from_rgba(0, 0, 0, 0),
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

#[cfg(test)]
mod tests {
    use super::*;

    const W: usize = 5;
    const H: usize = 4;

    fn test_world() -> World {
        // adapt to your constructor
        let mut params = GenParams::default();
        params.width = W;
        params.height = H;
        World::new(None, Some(params))
    }

    #[test]
    fn index_to_pos_to_index() {
        let w = test_world();
        for i in 0..W * H {
            let p = w.pos(i);
            assert_eq!(w.idx(p), Some(i), "index {i} -> {p:?} did not round-trip");
        }
    }

    #[test]
    fn pos_to_index_to_pos() {
        let w = test_world();
        let mut seen = vec![false; W * H];
        for r in -10..10 {
            for q in -10..10 {
                let p = HexPos { q, r };
                if let Some(i) = w.idx(p) {
                    assert_eq!(w.pos(i), p, "{p:?} -> {i} did not round-trip");
                    assert!(!seen[i], "index {i} reached by two different positions");
                    seen[i] = true;
                }
            }
        }
        assert!(
            seen.iter().all(|&s| s),
            "some tiles are unreachable via idx"
        );
    }

    #[test]
    fn idx_rejects_out_of_bounds() {
        let w = test_world();
        assert_eq!(w.idx(HexPos { q: 0, r: -1 }), None);
        assert_eq!(w.idx(HexPos { q: 0, r: H as i32 }), None);
        assert_eq!(w.idx(HexPos { q: -100, r: 0 }), None);
        assert_eq!(w.idx(HexPos { q: W as i32, r: 0 }), None);
    }
}

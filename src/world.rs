mod rendering;

use std::{collections::HashSet, vec};

use macroquad::prelude::*;

use crate::pos::HexPos;
use crate::terrain_noise::NoiseSeedOffset;
use crate::terrain_noise::{
    BiomeTexture, DesertTexture, ForestTexture, JungleTexture, MountainTexture, NoiseKind,
    NoiseParams, OceanTexture, PlainsTexture, SavannaTexture, TaigaTexture, TerrainNoise,
    TerrainNoises, TundraTexture,
};

use crate::tile::{Tile, TileKind, TileParam};

#[derive(Clone, Copy, PartialEq)]
pub struct GenParams {
    pub height: usize,
    pub width: usize,
    pub px_per_unit: usize,

    pub elevation_params: NoiseParams,
    pub ridge_params: NoiseParams,
    pub moisture_params: NoiseParams,
    pub temperature_params: NoiseParams,
    pub warp_params: NoiseParams,
    pub ocean_params: NoiseParams,
    pub desert_params: NoiseParams,
    pub forest_params: NoiseParams,
    pub plains_params: NoiseParams,
    pub mountain_params: NoiseParams,
    pub tundra_params: NoiseParams,
    pub jungle_params: NoiseParams,
    pub savanna_params: NoiseParams,
    pub taiga_params: NoiseParams,

    pub px_per_w_unit: usize,
    pub blend_radius: f32,
    pub blend_falloff: usize,
}

impl Default for GenParams {
    fn default() -> GenParams {
        GenParams {
            height: 40,
            width: 40,
            px_per_unit: 64,
            elevation_params: NoiseParams::new(NoiseKind::FbmPerlin, 0.04, 1.0, 1, 0.0),
            moisture_params: NoiseParams::new(NoiseKind::FbmPerlin, 0.13, 1.0, 2, 0.0),
            ridge_params: NoiseParams::new(NoiseKind::Erosion, 0.1, 0.5, 1, 0.0),
            temperature_params: NoiseParams::new(NoiseKind::Billow, 0.01, 1.0, 2, 0.0),
            warp_params: NoiseParams::new(NoiseKind::Billow, 1.5, 0.4, 2, 0.0),

            px_per_w_unit: 16,
            blend_radius: 1.1,
            blend_falloff: 2,
            ocean_params: OceanTexture::default_params(),
            desert_params: DesertTexture::default_params(),
            forest_params: ForestTexture::default_params(),
            plains_params: PlainsTexture::default_params(),
            mountain_params: MountainTexture::default_params(),
            tundra_params: TundraTexture::default_params(),
            jungle_params: JungleTexture::default_params(),
            savanna_params: SavannaTexture::default_params(),
            taiga_params: TaigaTexture::default_params(),
        }
    }
}

pub struct Group {
    kind: TileKind,
    positions: HashSet<HexPos>,
}

pub struct World {
    params: GenParams,
    tiles: Vec<Tile>,

    seed: u32,

    biome_vecs: TileParam<Vec3>,

    island_size: f64,
    island_height: f64,
    island_falloff: f64,

    ocean_th: f64,
    mountain_th: f64,

    groups: Vec<Group>,

    texture: Option<Texture2D>,

    draw_grid: bool,
    selected_group: Option<usize>,
    selected_border: Vec<Vec<Vec2>>,
}

impl World {
    const BORDER_THICKNESS: f32 = 0.02;

    const BORDER_COLOUR: Color = Color::from_rgba(0x80, 0x80, 0x80, 0x80);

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
            params,
            ..Default::default()
        }
    }

    pub fn params(&self) -> &GenParams {
        &self.params
    }

    pub fn set_params(&mut self, params: &GenParams) {
        self.params = *params;
    }

    pub fn groups(&self) -> &Vec<Group> {
        &self.groups
    }

    pub fn get_biome(&self, biome_vec: Vec3) -> TileKind {
        let mut biome = TileKind::Ocean;
        let mut min_dist = f32::MAX;
        for kind in TileKind::ALL_LAND.iter() {
            let dist = (*self.biome_vecs.at(*kind) - biome_vec).length();
            if dist < min_dist {
                biome = *kind;
                min_dist = dist;
            }
        }
        biome
    }

    pub fn toggle_grid(&mut self) {
        self.draw_grid = !self.draw_grid;
    }

    pub fn generate(&mut self, seed: Option<u32>) {
        self.seed = match seed {
            Some(p) => p,
            None => self.seed,
        };

        let img = self.generate_image();
        self.texture = Some(Self::build_text(&img));
        self.index();
    }

    pub fn fill_tiles(&mut self, noises: &TerrainNoises) {
        let n_tiles = self.params.width * self.params.height;
        let mut r_vals = Vec::with_capacity(n_tiles);
        let mut m_vals = Vec::with_capacity(n_tiles);
        let mut t_vals = Vec::with_capacity(n_tiles);
        let mut indices = Vec::with_capacity(n_tiles);

        self.tiles = vec![
            Tile {
                kind: TileKind::Ocean,
                group: None
            };
            n_tiles
        ];

        for idx in 0..n_tiles {
            let pos = self.pos(idx);
            if self.elevation(noises, pos) < self.ocean_th {
                self.tiles[idx].kind = TileKind::Ocean;
                continue;
            }
            if noises.ridge.get(pos.to_world()) > self.mountain_th {
                self.tiles[idx].kind = TileKind::Mountain;
                continue;
            }
            r_vals.push(noises.ridge.get(pos.to_world()));
            m_vals.push(noises.moisture.get(pos.to_world()));
            t_vals.push(noises.temperature.get(pos.to_world()));
            indices.push(idx);
        }
        let e_norm = Self::rank_normalize(&r_vals);
        let m_norm = Self::rank_normalize(&m_vals);
        let t_norm = Self::rank_normalize(&t_vals);

        for (r, m, t, p) in e_norm
            .iter()
            .zip(m_norm.iter())
            .zip(t_norm.iter())
            .zip(indices.iter())
            .map(|(((e, m), t), p)| (e, m, t, p))
        {
            self.tiles[*p] = Tile {
                kind: self.get_biome(Vec3::new(*r as f32, *m as f32, *t as f32)),
                group: None,
            };
        }
    }

    pub fn rank_normalize(vec: &[f64]) -> Vec<f64> {
        let n = vec.len();
        let mut indices: Vec<usize> = (0..n).collect();
        indices.sort_by(|a, b| vec[*a].total_cmp(&vec[*b]));
        let mut ranks = vec![0.0; n];
        let mut i = 0;
        let denom = n.saturating_sub(1).max(1) as f64;
        while i < n {
            let mut j = i + 1;
            let idx = indices[i];
            while j < n && vec[idx] == vec[indices[j]] {
                j += 1;
            }
            let avg_rank = ((i + (j - 1)) as f64) / 2.0;
            let avg_rank_norm = avg_rank / denom;
            for k in i..j {
                ranks[indices[k]] = avg_rank_norm;
            }
            i = j;
        }
        ranks
    }

    pub fn elevation(&self, noises: &TerrainNoises, pos: HexPos) -> f64 {
        self.elevation_from_world(noises, pos.to_world())
    }

    pub fn elevation_from_world(&self, noises: &TerrainNoises, world_pos: Vec2) -> f64 {
        // center of the actual tile layout, in world units
        let x = world_pos.x as f64;
        let y = world_pos.y as f64;
        let cx =
            ((self.params.width - 1) as f64 * Tile::HEX_W as f64 + Tile::HEX_W as f64 / 2.0) / 2.0;
        let cy = ((self.params.height - 1) as f64 * Tile::ROW_H as f64) / 2.0;

        // one radius for both axes keeps the island round
        let radius = cx.min(cy) * self.island_size;

        let d = (((x - cx).powi(2) + (y - cy).powi(2)).sqrt() / radius).min(1.0);
        let mask = 1.0 - d.powf(self.island_falloff); // 1 center, 0 at radius and beyond

        let elevation_noise = noises.elevation.get(world_pos);
        elevation_noise + self.island_height * (mask - 0.5) * 2.0
    }

    fn update_highlight_groups(&mut self, cursor_pos: Option<Vec2>) {
        let cursor_idx = cursor_pos.and_then(|p| self.cursor_to_idx(p));
        let cursor_tile = cursor_idx.map(|i| self.tiles[i]);
        if cursor_tile.is_some() && cursor_tile.unwrap().kind != TileKind::Ocean {
            self.selected_group = cursor_idx.and_then(|i| self.tiles[i].group);
            let Some(group_id) = self.selected_group else {
                return;
            };
            self.selected_border = self.get_border(group_id);
        } else if cursor_pos.is_some() {
            self.selected_group = None;
        }
    }

    pub fn world_size(&self) -> (f32, f32) {
        let w = self.params.width as f32 * Tile::HEX_W + Tile::HEX_W / 2.0;
        let h = (self.params.height as f32 - 1.0) * Tile::ROW_H + 2.0;
        (w, h)
    }

    pub fn draw(&mut self, cursor: Option<Vec2>) {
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

        self.update_highlight_groups(cursor);

        for (idx, tile) in self.tiles.iter().enumerate() {
            if tile.kind == TileKind::Ocean {
                continue;
            }

            let pos = self.pos(idx);
            let world_pos = pos.to_world();

            let border_colour = if self.draw_grid {
                Self::BORDER_COLOUR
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

        let Some(group_id) = self.selected_group else {
            return;
        };
        let kind = self.groups[group_id].kind;
        for border in self.selected_border.iter() {
            Self::draw_closed_spline(border, kind.highlighted_border());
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
        self.selected_group = None;
        self.selected_border = Vec::new();
        self.groups = Vec::new();

        for idx in 0..self.tiles.len() {
            if self.tiles[idx].group.is_some() {
                continue;
            }
            let kind = self.tiles[idx].kind;

            let mut set: HashSet<HexPos> = HashSet::new();
            self.flood_search(&mut set, self.pos(idx), group_idx);
            self.groups.push(Group {
                kind,
                positions: set,
            });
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

impl Default for World {
    fn default() -> Self {
        World {
            params: GenParams::default(),
            tiles: vec![
                Tile {
                    kind: TileKind::Ocean,
                    group: None
                };
                900
            ],
            seed: 0,
            biome_vecs: TileKind::ALL
                .iter()
                .fold(TileParam::new(Vec3::ZERO), |params, &kind| {
                    params.with(kind, kind.default_biome_vec())
                }),

            island_size: 1.0,
            island_height: 0.8,
            island_falloff: 2.0,
            groups: Vec::new(),
            texture: None,
            draw_grid: true,
            selected_group: None,
            selected_border: Vec::new(),
            ocean_th: 0.0,
            mountain_th: 0.15,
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

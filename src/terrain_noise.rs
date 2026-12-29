use crate::{
    tile::{TileKind, TileParam},
    utils::{grain, linearstep, mix, smoothstep},
    world::GenParams,
};
use bevy_erosion_filter::cpu;
use egui_macroquad::egui;
use macroquad::prelude::*;
use noise::{Billow, Fbm, MultiFractal, NoiseFn, Perlin, RidgedMulti, Simplex};

#[derive(Clone)]
pub enum NoiseMap {
    FbmPerlin(Fbm<Perlin>),
    FbmSimplex(Fbm<Simplex>),
    Ridged(RidgedMulti<Perlin>),
    RidgedSimplex(RidgedMulti<Simplex>),
    Billow(Billow<Perlin>),
    Erosion(f64, usize, Vec2),
}

#[derive(Copy, Clone, PartialEq)]
pub enum NoiseKind {
    FbmPerlin,
    FbmSimplex,
    Ridged,
    RidgedSimplex,
    Billow,
    Erosion,
}

#[derive(Copy, Clone, PartialEq)]
pub enum NoiseSeedOffset {
    Elevation = 0,
    Moisture,
    Temperature,
    Ridge,
    WarpX,
    WarpY,
    Ocean,
    Desert,
    Forest,
    Plains,
    Mountain,
    Tundra,
    Jungle,
    Savanna,
    Taiga,
}

#[derive(Copy, Clone, PartialEq)]
pub struct NoiseParams {
    pub kind: NoiseKind,
    pub freq: f64,
    pub amp: f64,
    pub octs: usize,
    pub threshold: f64,
}

impl NoiseParams {
    pub const fn new(kind: NoiseKind, freq: f64, amp: f64, octs: usize, threshold: f64) -> Self {
        NoiseParams {
            kind,
            freq,
            amp,
            octs,
            threshold,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, title: &str) -> bool {
        let mut changed = false;
        egui::CollapsingHeader::new(title)
            .id_salt(title) // stable id even if two headers share a name
            .default_open(false)
            .show(ui, |ui| {
                changed |= ui
                    .add(egui::Slider::new(&mut self.octs, 1..=10).text("octaves"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut self.freq, 0.005..=50.0).text("frequency"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut self.threshold, -1.0..=1.0).text("threshold"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut self.amp, -1.0..=1.0).text("Amp"))
                    .changed();
            });
        changed
    }
}

impl Default for NoiseParams {
    fn default() -> Self {
        NoiseParams {
            freq: 0.1,
            amp: 0.5,
            octs: 2,
            kind: NoiseKind::FbmPerlin,
            threshold: 0.0,
        }
    }
}

#[derive(Clone)]
pub struct TerrainNoise {
    map: NoiseMap,
    pub amp: f64,
    pub threshold: f64,
}

impl TerrainNoise {
    const LACUNARITY: f64 = 2.0;
    const PERSISTANCE: f64 = 0.5;

    pub fn new(seed: u32, params: NoiseParams) -> TerrainNoise {
        let map = match params.kind {
            NoiseKind::FbmPerlin => NoiseMap::FbmPerlin(
                Fbm::<Perlin>::new(seed)
                    .set_octaves(params.octs)
                    .set_frequency(params.freq)
                    .set_lacunarity(Self::LACUNARITY)
                    .set_persistence(Self::PERSISTANCE),
            ),
            NoiseKind::FbmSimplex => NoiseMap::FbmSimplex(
                Fbm::<Simplex>::new(seed)
                    .set_octaves(params.octs)
                    .set_frequency(params.freq)
                    .set_lacunarity(Self::LACUNARITY)
                    .set_persistence(Self::PERSISTANCE),
            ),
            NoiseKind::Ridged => NoiseMap::Ridged(
                RidgedMulti::<Perlin>::new(seed)
                    .set_octaves(params.octs)
                    .set_frequency(params.freq)
                    .set_lacunarity(Self::LACUNARITY)
                    .set_persistence(Self::PERSISTANCE),
            ),
            NoiseKind::RidgedSimplex => NoiseMap::RidgedSimplex(
                RidgedMulti::<Simplex>::new(seed)
                    .set_octaves(params.octs)
                    .set_frequency(params.freq)
                    .set_lacunarity(Self::LACUNARITY)
                    .set_persistence(Self::PERSISTANCE),
            ),
            NoiseKind::Billow => NoiseMap::Billow(
                Billow::<Perlin>::new(seed)
                    .set_octaves(params.octs)
                    .set_frequency(params.freq)
                    .set_lacunarity(Self::LACUNARITY)
                    .set_persistence(Self::PERSISTANCE),
            ),
            NoiseKind::Erosion => {
                let ox = ((seed as f64 * 0.618_033_988_75).fract() * 256.0) as f32;
                let oy = ((seed as f64 * 0.754_877_666_25).fract() * 256.0) as f32;
                NoiseMap::Erosion(params.freq, params.octs, Vec2::new(ox, oy))
            } // NoiseKind::Worley => NoiseMap::Worley(Worley::new(seed).set_frequency(params.freq).set_return_type(ReturnType::Value)),
        };
        TerrainNoise {
            map,
            amp: params.amp,
            threshold: params.threshold,
        }
    }

    pub fn get(&self, pos: Vec2) -> f64 {
        let p = [pos.x as f64, pos.y as f64];
        let n = match &self.map {
            NoiseMap::FbmPerlin(n) => n.get(p),
            NoiseMap::FbmSimplex(n) => n.get(p),
            NoiseMap::Ridged(n) => n.get(p),
            NoiseMap::Billow(n) => n.get(p),
            NoiseMap::RidgedSimplex(n) => n.get(p),
            NoiseMap::Erosion(freq, oct, offset) => {
                Self::erosion_eval(pos, *freq as f32, *oct as i32, *offset).0 as f64
            }
        };
        n * self.amp
    }

    pub fn grad(&self, pos: Vec2, d: f32) -> Vec2 {
        // analytic gradient from the erosion filter, no extra samples needed
        if let NoiseMap::Erosion(freq, oct, offset) = &self.map {
            let (_, gx, gy) = Self::erosion_eval(pos, *freq as f32, *oct as i32, *offset);
            return Vec2::new(gx, gy) * self.amp as f32;
        }

        let dx = Vec2::new(d, 0.0);
        let dy = Vec2::new(0.0, d);
        let dzdx = self.get(pos + dx) - self.get(pos - dx);
        let dzdy = self.get(pos + dy) - self.get(pos - dy);
        Vec2::new(dzdx as f32 / (2.0 * d), dzdy as f32 / (2.0 * d))
    }

    pub fn threshold(&self, pos: Vec2) -> bool {
        self.get(pos) > self.threshold
    }

    fn erosion_eval(pos: Vec2, freq: f32, oct: i32, offset: Vec2) -> (f32, f32, f32) {
        let p32 = [pos.x + offset.x, pos.y + offset.y];
        let base = cpu::fbm(p32.into(), freq, oct, 2.0, 0.5);
        let params = cpu::ErosionFilterParams {
            scale: 1.0,
            octaves: 2,
            ..Default::default()
        };
        let fade_target = base.x.clamp(-1.0, 1.0);
        let f = cpu::erosion_filter(p32.into(), base, fade_target, &params);
        let e = base + f.delta;
        (e.x, e.y, e.z)
    }
}

impl Default for TerrainNoise {
    fn default() -> Self {
        TerrainNoise::new(rand::rand(), NoiseParams::default())
    }
}

#[derive(Clone, Default)]
pub struct TerrainNoises {
    pub ocean: OceanTexture,
    pub desert: DesertTexture,
    pub forest: ForestTexture,
    pub plains: PlainsTexture,
    pub mountain: MountainTexture,
    pub tundra: TundraTexture,
    pub jungle: JungleTexture,
    pub savanna: SavannaTexture,
    pub taiga: TaigaTexture,
    pub elevation: TerrainNoise,
    pub ridge: TerrainNoise,
    pub moisture: TerrainNoise,
    pub temperature: TerrainNoise,
    pub warp_x: TerrainNoise,
    pub warp_y: TerrainNoise,
}

impl TerrainNoises {
    pub fn new(seed: u32, params: &GenParams) -> Self {
        TerrainNoises {
            elevation: TerrainNoise::new(
                seed.wrapping_add(NoiseSeedOffset::Elevation as u32),
                params.elevation_params,
            ),
            moisture: TerrainNoise::new(
                seed.wrapping_add(NoiseSeedOffset::Moisture as u32),
                params.moisture_params,
            ),
            ridge: TerrainNoise::new(
                seed.wrapping_add(NoiseSeedOffset::Ridge as u32),
                params.ridge_params,
            ),
            temperature: TerrainNoise::new(
                seed.wrapping_add(NoiseSeedOffset::Temperature as u32),
                params.temperature_params,
            ),
            warp_x: TerrainNoise::new(
                seed.wrapping_add(NoiseSeedOffset::WarpX as u32),
                params.warp_params,
            ),
            warp_y: TerrainNoise::new(
                seed.wrapping_add(NoiseSeedOffset::WarpY as u32),
                params.warp_params,
            ),
            ocean: OceanTexture::with_params(
                seed.wrapping_add(NoiseSeedOffset::Ocean as u32),
                params.ocean_params,
            ),
            desert: DesertTexture::with_params(
                seed.wrapping_add(NoiseSeedOffset::Desert as u32),
                params.desert_params,
            ),
            forest: ForestTexture::with_params(
                seed.wrapping_add(NoiseSeedOffset::Forest as u32),
                params.forest_params,
            ),
            plains: PlainsTexture::with_params(
                seed.wrapping_add(NoiseSeedOffset::Plains as u32),
                params.plains_params,
            ),
            mountain: MountainTexture::with_params(
                seed.wrapping_add(NoiseSeedOffset::Mountain as u32),
                params.mountain_params,
            ),
            tundra: TundraTexture::with_params(
                seed.wrapping_add(NoiseSeedOffset::Tundra as u32),
                params.tundra_params,
            ),
            jungle: JungleTexture::with_params(
                seed.wrapping_add(NoiseSeedOffset::Jungle as u32),
                params.jungle_params,
            ),
            savanna: SavannaTexture::with_params(
                seed.wrapping_add(NoiseSeedOffset::Savanna as u32),
                params.savanna_params,
            ),
            taiga: TaigaTexture::with_params(
                seed.wrapping_add(NoiseSeedOffset::Taiga as u32),
                params.taiga_params,
            ),
        }
    }
}

pub trait BiomeTexture: Sized {
    const DEFAULT_PARAMS: NoiseParams;

    fn with_params(seed: u32, params: NoiseParams) -> Self;

    fn new(seed: u32) -> Self {
        Self::with_params(seed, Self::DEFAULT_PARAMS)
    }

    fn default_params() -> NoiseParams {
        Self::DEFAULT_PARAMS
    }
}

#[derive(Clone)]
pub struct OceanTexture {
    ripple: TerrainNoise,
}

impl BiomeTexture for OceanTexture {
    const DEFAULT_PARAMS: NoiseParams = NoiseParams::new(NoiseKind::Ridged, 0.5, 0.5, 3, 0.0);

    fn with_params(seed: u32, params: NoiseParams) -> Self {
        Self {
            ripple: TerrainNoise::new(seed, params),
        }
    }
}

impl OceanTexture {
    const BASE: Color = Color::from_hex(0x0576B3); // calm blue
    const DEEP_DETAIL: Color = Color::from_hex(0x62A78E);
    const SHALLOW_DETAIL: Color = Color::from_hex(0xA4CCBD);

    pub fn get(&self, pos: Vec3) -> Color {
        let elevation = pos.z as f64;
        let n = self.ripple.get(pos.xy());
        let e_n = n * 0.2 + elevation * 0.8;
        let e_n_norm = e_n * 0.5 + 0.5;
        let detail = mix(
            Self::DEEP_DETAIL,
            Self::SHALLOW_DETAIL,
            (elevation * 0.25) + 0.25,
        );
        mix(Self::BASE, detail, e_n_norm)
    }
}

impl Default for OceanTexture {
    fn default() -> Self {
        OceanTexture::new(rand::rand())
    }
}

#[derive(Clone)]
pub struct DesertTexture {
    noise: TerrainNoise,
}

impl BiomeTexture for DesertTexture {
    const DEFAULT_PARAMS: NoiseParams = NoiseParams::new(NoiseKind::FbmPerlin, 0.20, 0.6, 1, 0.2);

    fn with_params(seed: u32, params: NoiseParams) -> Self {
        Self {
            noise: TerrainNoise::new(seed, params),
        }
    }
}

impl DesertTexture {
    const KIND: TileKind = TileKind::Desert;
    const BASE: Color = Self::KIND.colour();
    const DETAIL: Color = Color::from_hex(0xd1b06a);

    pub fn get(&self, pos: Vec3) -> Color {
        Self::BASE
        // let wind = Vec2::new(0.0, 1.0);
        // let gn = noise.grad(pos, 0.0001);
        // let norm = ((n + 1.0) / 2.0) as f32;
        // let grad_norm = gn / 2.0;
        // let t = pos.dot(wind) * noise.threshold as f32 + (1.0 - noise.threshold as f32) * norm;
        // let grad_t = wind * noise.threshold as f32 + (1.0 - noise.threshold as f32) * grad_norm;
        // let warp = 0.3;
        // let a = ((noises.biome_detail.at(TileKind::Jungle).get(pos) + 1.0) / 2.0) as f32;
        // let ga = noises.biome_detail.at(TileKind::Jungle).grad(pos, 0.0001);
        // let phase = t / noise.amp as f32 + warp * a;
        // let x = phase.rem_euclid(1.0);
        // let grad_x = grad_t / noise.amp as f32 + (0.5 * warp) * ga;
        //
        // let h_dune = if x < 0.5 { 2.0 * x } else { 2.0 * (1.0 - x) };
        // let grad_dune = if x < 0.5 { 2.0 * grad_x } else { -2.0 * grad_x };
        //
        // let d = noises.biome_detail.at(TileKind::Forest).get(pos);
        // let gd = noises.biome_detail.at(TileKind::Forest).grad(pos, 0.0001);
        // let u = (d + 1.0) / 2.0;
        // let (m, dm_du) = smoothstep_d(0.2, 0.70, u);
        // let (m, dm_du) = (m as f32, dm_du as f32);
        // let grad_m = gd * 0.5 * dm_du;
        //
        // // product rule: h = h_dune * m
        // let h = h_dune * (m * 0.8 + 0.2);
        // let grad_h = grad_dune * (m * 0.8 + 0.2) + 0.8 * grad_m * h_dune;
        // let lit = grad_h.dot(Vec2::new(3.0, 2.0));
        // let r = 3.0;
        // // let lit_norm = smoothstep(-r, r, lit as f64) * 0.4;
        // let lit_norm = if lit > 0.1 { 0.3 } else { 0.0 };
        // let lit_colour = mix(base, TileKind::Mountain.detail_colour(), lit_norm);
        // let g = noises.grain.get(pos);
        // if noises.biome_detail.at(TileKind::Tundra).threshold > 0.0 {
        //     Color::new(h, h, h, 1.0)
        // } else {
        //     grain(lit_colour, g * 0.02)
        // }
    }
}

impl Default for DesertTexture {
    fn default() -> Self {
        DesertTexture::new(rand::rand())
    }
}

#[derive(Clone)]
pub struct ForestTexture {
    noise: TerrainNoise,
}

impl BiomeTexture for ForestTexture {
    const DEFAULT_PARAMS: NoiseParams = NoiseParams::new(NoiseKind::FbmSimplex, 0.1, 1.0, 1, 0.0);

    fn with_params(seed: u32, params: NoiseParams) -> Self {
        Self {
            noise: TerrainNoise::new(seed, params),
        }
    }
}

impl ForestTexture {
    const KIND: TileKind = TileKind::Forest;
    const BASE: Color = Self::KIND.colour();
    const DETAIL: Color = Color::from_hex(0x1f5f38);

    pub fn get(&self, pos: Vec3) -> Color {
        Self::BASE
    }
}

impl Default for ForestTexture {
    fn default() -> Self {
        ForestTexture::new(rand::rand())
    }
}

#[derive(Clone)]
pub struct PlainsTexture {
    noise: TerrainNoise,
}

impl BiomeTexture for PlainsTexture {
    const DEFAULT_PARAMS: NoiseParams = NoiseParams::new(NoiseKind::FbmSimplex, 0.20, 0.5, 3, 0.0);

    fn with_params(seed: u32, params: NoiseParams) -> Self {
        Self {
            noise: TerrainNoise::new(seed, params),
        }
    }
}

impl PlainsTexture {
    const KIND: TileKind = TileKind::Plains;
    const BASE: Color = Self::KIND.colour();
    const DETAIL: Color = Color::from_hex(0x86b85c);

    pub fn get(&self, pos: Vec3) -> Color {
        Self::BASE
    }
}

impl Default for PlainsTexture {
    fn default() -> Self {
        PlainsTexture::new(rand::rand())
    }
}

#[derive(Clone)]
pub struct MountainTexture {
    ridge: TerrainNoise,
}

impl BiomeTexture for MountainTexture {
    const DEFAULT_PARAMS: NoiseParams = NoiseParams::new(NoiseKind::Erosion, 0.1, 0.5, 2, 0.0);

    fn with_params(seed: u32, params: NoiseParams) -> Self {
        Self {
            ridge: TerrainNoise::new(seed, params),
        }
    }
}

impl MountainTexture {
    const KIND: TileKind = TileKind::Mountain;
    const ROCK: Color = Self::KIND.colour();
    const SNOW: Color = WHITE;
    const SUN: Color = Color::from_hex(0xFFF3B0);

    pub fn get(&self, pos: Vec3) -> Color {
        let sun = Vec2::new(1.0, 0.0);
        let grad = self.ridge.grad(pos.xy(), 0.01);
        let lit = grad.dot(sun);
        let slope = grad.length() as f64;
        let lit_norm = linearstep(0.0, 0.6, lit as f64);
        let slope_norm = smoothstep(0.01, 0.05, slope);
        let snowy_rock = mix(Self::SNOW, Self::ROCK, slope_norm);
        mix(snowy_rock, Self::SUN, lit_norm)
    }
}

impl Default for MountainTexture {
    fn default() -> Self {
        println!("MOUNTAIN DEFAULT");
        MountainTexture::new(rand::rand())
    }
}

#[derive(Clone)]
pub struct TundraTexture {
    ridge: TerrainNoise,
}

impl BiomeTexture for TundraTexture {
    const DEFAULT_PARAMS: NoiseParams = NoiseParams::new(NoiseKind::Erosion, 0.05, 0.5, 2, 0.0);

    fn with_params(seed: u32, params: NoiseParams) -> Self {
        Self {
            ridge: TerrainNoise::new(seed, params),
        }
    }
}

impl TundraTexture {
    const KIND: TileKind = TileKind::Tundra;
    const ROCK: Color = Self::KIND.colour();
    const SNOW: Color = WHITE;
    const SUN: Color = Color::from_hex(0xa9b89e);

    pub fn get(&self, pos: Vec3) -> Color {
        let sun = Vec2::new(1.0, 0.0);
        let grad = self.ridge.grad(pos.xy(), 0.01);
        let lit = grad.dot(sun);
        let slope = grad.length() as f64;
        let lit_norm = linearstep(0.0, 0.6, lit as f64);
        let slope_norm = smoothstep(0.1, 0.5, slope);
        let snowy_rock = mix(Self::SNOW, Self::ROCK, slope_norm);
        mix(snowy_rock, Self::SUN, lit_norm)
    }
}

impl Default for TundraTexture {
    fn default() -> Self {
        TundraTexture::new(rand::rand())
    }
}

#[derive(Clone)]
pub struct JungleTexture {
    noise: TerrainNoise,
}

impl BiomeTexture for JungleTexture {
    const DEFAULT_PARAMS: NoiseParams = NoiseParams::new(NoiseKind::FbmPerlin, 0.3, 0.7, 1, 0.0);

    fn with_params(seed: u32, params: NoiseParams) -> Self {
        Self {
            noise: TerrainNoise::new(seed, params),
        }
    }
}

impl JungleTexture {
    const KIND: TileKind = TileKind::Jungle;
    const BASE: Color = Self::KIND.colour();
    const DETAIL: Color = Color::from_hex(0xa9b89e);

    pub fn get(&self, pos: Vec3) -> Color {
        Self::BASE
    }
}

impl Default for JungleTexture {
    fn default() -> Self {
        JungleTexture::new(rand::rand())
    }
}

#[derive(Clone)]
pub struct SavannaTexture {
    noise: TerrainNoise,
    grain: TerrainNoise,
}

impl BiomeTexture for SavannaTexture {
    const DEFAULT_PARAMS: NoiseParams = NoiseParams::new(NoiseKind::Billow, 0.4, 0.8, 1, 0.6);

    fn with_params(seed: u32, params: NoiseParams) -> Self {
        Self {
            noise: TerrainNoise::new(seed, params),
            grain: TerrainNoise::new(seed.wrapping_add(1), Self::DEFAULT_GRAIN_PARAMS),
        }
    }
}

impl SavannaTexture {
    const KIND: TileKind = TileKind::Savanna;
    const GRASS: Color = Self::KIND.colour();
    const DRYER_GRASS: Color = Color::from_hex(0x6B7A3A);
    const DEFAULT_GRAIN_PARAMS: NoiseParams =
        NoiseParams::new(NoiseKind::FbmPerlin, 8.0, 1.0, 2, 0.0);

    pub fn new(seed: u32) -> Self {
        Self::with_params(seed, Self::DEFAULT_PARAMS)
    }

    pub fn with_params(seed: u32, params: NoiseParams) -> Self {
        Self {
            noise: TerrainNoise::new(seed, params),
            grain: TerrainNoise::new(seed, Self::DEFAULT_GRAIN_PARAMS),
        }
    }

    pub fn get(&self, pos: Vec3) -> Color {
        let g = self.grain.get(pos.xy());
        let shift = g;
        let shifted_pos = pos.xy() + 0.2 * Vec2::new(shift as f32, shift as f32);
        let moisture = (self.noise.get(shifted_pos) + 1.0) / 2.0;
        let bands = 4.0;
        let cutoff_moisture = (moisture - 0.2).max(0.0) / 0.8;
        let banded_moisture = (cutoff_moisture * bands).floor() / (bands - 1.0);
        grain(
            mix(Self::GRASS, Self::DRYER_GRASS, banded_moisture),
            g * 0.01,
        )
    }
}

impl Default for SavannaTexture {
    fn default() -> Self {
        SavannaTexture::new(rand::rand())
    }
}

#[derive(Clone)]
pub struct TaigaTexture {
    noise: TerrainNoise,
}

impl BiomeTexture for TaigaTexture {
    const DEFAULT_PARAMS: NoiseParams = NoiseParams::new(NoiseKind::Billow, 0.4, 0.8, 1, 0.6);

    fn with_params(seed: u32, params: NoiseParams) -> Self {
        Self {
            noise: TerrainNoise::new(seed, params),
        }
    }
}

impl TaigaTexture {
    const KIND: TileKind = TileKind::Taiga;
    const BASE: Color = Self::KIND.colour();
    const DETAIL: Color = Color::from_hex(0x365a4a);
    const DEFAULT_PARAMS: NoiseParams = NoiseParams::new(NoiseKind::FbmSimplex, 0.200, 1.0, 1, 0.0);

    pub fn new(seed: u32) -> Self {
        Self::with_params(seed, Self::DEFAULT_PARAMS)
    }

    pub fn with_params(seed: u32, params: NoiseParams) -> Self {
        Self {
            noise: TerrainNoise::new(seed, params),
        }
    }

    pub fn get(&self, pos: Vec3) -> Color {
        Self::BASE
    }
}

impl Default for TaigaTexture {
    fn default() -> Self {
        TaigaTexture::new(rand::rand())
    }
}

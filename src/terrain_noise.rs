use crate::{
    tile::{TileKind, TileParam},
    world::GenParams,
};
use bevy_erosion_filter::cpu;
use egui_macroquad::egui;
use macroquad::prelude::*;
use noise::{
    Billow, Fbm, MultiFractal, NoiseFn, Perlin, RidgedMulti, Simplex, Worley,
    core::worley::ReturnType,
};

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
    Detail,
    Grain,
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
    pub fn new(kind: NoiseKind, freq: f64, amp: f64, octs: usize, threshold: f64) -> Self {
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
        let mut params = cpu::ErosionFilterParams::default();
        params.scale = 1.0;
        params.octaves = 2;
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

#[derive(Clone)]
pub struct TerrainNoises {
    pub biome_detail: TileParam<TerrainNoise>,
    pub elevation: TerrainNoise,
    pub ridge: TerrainNoise,
    pub moisture: TerrainNoise,
    pub temperature: TerrainNoise,
    pub warp_x: TerrainNoise,
    pub warp_y: TerrainNoise,
    pub grain: TerrainNoise,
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

            biome_detail: TileKind::ALL.iter().fold(
                TileParam::new(TerrainNoise::default()),
                |acc, &kind| {
                    acc.with(
                        kind,
                        TerrainNoise::new(
                            seed.wrapping_add(NoiseSeedOffset::Detail as u32 + kind as u32),
                            *params.biome_detail_params.at(kind),
                        ),
                    )
                },
            ),
            grain: TerrainNoise::new(
                seed.wrapping_add(NoiseSeedOffset::Grain as u32),
                params.grain_params,
            ),
        }
    }
}

impl Default for TerrainNoises {
    fn default() -> Self {
        TerrainNoises {
            biome_detail: TileParam::new(TerrainNoise::default()),
            elevation: TerrainNoise::default(),
            ridge: TerrainNoise::default(),
            moisture: TerrainNoise::default(),
            temperature: TerrainNoise::default(),
            warp_x: TerrainNoise::default(),
            warp_y: TerrainNoise::default(),
            grain: TerrainNoise::default(),
        }
    }
}

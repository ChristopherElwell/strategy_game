use crate::{
    tile::{TileKind, TileParam},
    world::GenParams,
};
use egui_macroquad::egui;
use macroquad::prelude::*;
use noise::{Billow, Fbm, MultiFractal, NoiseFn, Perlin, RidgedMulti, Simplex, Worley, core::worley::ReturnType};

#[derive(Clone)]
pub enum NoiseMap {
    FbmPerlin(Fbm<Perlin>),
    FbmSimplex(Fbm<Simplex>),
    Ridged(RidgedMulti<Perlin>),
    Billow(Billow<Perlin>),
}

#[derive(Copy, Clone, PartialEq)]
pub enum NoiseKind {
    FbmPerlin,
    FbmSimplex,
    Ridged,
    Billow,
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
            threshold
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
            threshold: 0.0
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
            NoiseKind::Billow => NoiseMap::Billow(
                Billow::<Perlin>::new(seed)
                    .set_octaves(params.octs)
                    .set_frequency(params.freq)
                    .set_lacunarity(Self::LACUNARITY)
                    .set_persistence(Self::PERSISTANCE),
            ),
            // NoiseKind::Worley => NoiseMap::Worley(Worley::new(seed).set_frequency(params.freq).set_return_type(ReturnType::Value)),
        };
        TerrainNoise { map, amp: params.amp, threshold: params.threshold }
    }

    pub fn get(&self, pos: Vec2) -> f64 {
        let p = [pos.x as f64, pos.y as f64];
        let n = match &self.map {
            NoiseMap::FbmPerlin(n) => n.get(p),
            NoiseMap::FbmSimplex(n) => n.get(p),
            NoiseMap::Ridged(n) => n.get(p),
            NoiseMap::Billow(n) => n.get(p),
            // NoiseMap::Worley(n) => n.get(p),
        };
        n * self.amp
    }

    pub fn threshold(&self, pos: Vec2) -> bool {
        self.get(pos) > self.threshold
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

use std::fmt;

use crate::terrain_noise::{NoiseKind, NoiseParams, TerrainNoise};
use macroquad::prelude::*;
use noise::{Billow, Fbm, MultiFractal, NoiseFn, Perlin, RidgedMulti, Simplex, Worley};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TileKind {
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

#[derive(Clone, Copy, PartialEq)]
pub struct Tile {
    pub kind: TileKind,
    pub group: Option<usize>,
}

impl Tile {
    pub const HEX_W: f32 = 1.732_050_8; // sqrt(3)
    pub const ROW_H: f32 = 1.5;
    pub const HEX_SIDE_LENGTH: f32 = 1.0;

    pub fn colour(self) -> Color {
        self.kind.colour()
    }
    pub fn highlighted(self) -> Color {
        self.kind.highlighted()
    }
}

impl TileKind {
    const HIGHLIGHT_COLOUR: Color = Color::from_rgba(0xFF, 0xFF, 0xFF, 0x10);
    const HIGHLIGHT_BORDER_COLOUR: Color = Color::from_rgba(0x00, 0x00, 0x00, 0x30);
    pub const NUM_KINDS: usize = 9;
    pub const ALL: [TileKind; Self::NUM_KINDS] = [
        TileKind::Ocean,
        TileKind::Desert,
        TileKind::Forest,
        TileKind::Plains,
        TileKind::Mountain,
        TileKind::Tundra,
        TileKind::Jungle,
        TileKind::Savanna,
        TileKind::Taiga,
    ];

    pub const ALL_LAND: [TileKind; Self::NUM_KINDS - 2] = [
        TileKind::Desert,
        TileKind::Forest,
        TileKind::Plains,
        TileKind::Tundra,
        TileKind::Jungle,
        TileKind::Savanna,
        TileKind::Taiga,
    ];

    pub fn colour(self) -> Color {
        match self {
            TileKind::Ocean => Color::from_hex(0x0576B3), // calm blue
            TileKind::Desert => Color::from_hex(0xe8cf8a), // warm sand
            TileKind::Plains => Color::from_hex(0x9cc96b), // light meadow green
            TileKind::Forest => Color::from_hex(0x2f7d46), // deep green
            TileKind::Tundra => Color::from_hex(0xd3e0e2), // pale icy blue-white
            // TileKind::Mountain => Color::from_hex(0x39413E), // cool granite grey
            TileKind::Mountain => Color::from_hex(0x55625E), // cool granite grey
            TileKind::Jungle => Color::from_hex(0x178f3c), // vivid saturated green
            TileKind::Savanna => Color::from_hex(0xc4b255), // golden dry grass
            TileKind::Taiga => Color::from_hex(0x4b7a66), // dark blue-green conifer
        }
    }

    pub fn detail_colour(self) -> Color {
        match self {
            TileKind::Ocean => Color::from_hex(0x62A78E),
            TileKind::Desert => Color::from_hex(0xd1b06a),
            TileKind::Plains => Color::from_hex(0x86b85c),
            TileKind::Forest => Color::from_hex(0x1f5f38),
            TileKind::Tundra => Color::from_hex(0xa9b89e),
            TileKind::Mountain => Color::from_hex(0xFFF3B0),
            TileKind::Jungle => Color::from_hex(0x0b5e2a),
            TileKind::Savanna => Color::from_hex(0x6B7A3A),
            TileKind::Taiga => Color::from_hex(0x365a4a),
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

    pub fn default_detail_noise(self) -> NoiseParams {
        match self {
            TileKind::Ocean => NoiseParams::new(NoiseKind::Ridged, 0.5, 0.5, 3, 0.0),
            TileKind::Desert => NoiseParams::new(NoiseKind::FbmSimplex, 0.30, 0.5, 3, 0.0),
            TileKind::Plains => NoiseParams::new(NoiseKind::FbmSimplex, 0.20, 0.5, 3, 0.0),
            TileKind::Forest => NoiseParams::new(NoiseKind::FbmSimplex, 0.5, 1.0, 1, 0.0),
            TileKind::Tundra => NoiseParams::new(NoiseKind::FbmSimplex, 0.80, 1.0, 1, 0.0),
            TileKind::Mountain => NoiseParams::new(NoiseKind::Erosion, 0.30, 1.0, 1, 0.15),
            TileKind::Jungle => NoiseParams::new(NoiseKind::Billow, 0.100, 0.7, 5, 0.0),
            TileKind::Savanna => NoiseParams::new(NoiseKind::Billow, 0.4, 0.8, 1, 0.6),
            TileKind::Taiga => NoiseParams::new(NoiseKind::FbmSimplex, 0.200, 1.0, 1, 0.0),
        }
    }

    pub fn default_biome_vec(self) -> Vec3 {
        match self {
            TileKind::Desert => vec3(0.25, 0.05, 0.90),
            TileKind::Forest => vec3(0.45, 0.80, 0.65),
            TileKind::Plains => vec3(0.70, 0.40, 0.70),
            TileKind::Mountain => vec3(0.8, 0.45, 0.35),
            TileKind::Tundra => vec3(0.85, 0.35, 0.05),
            TileKind::Jungle => vec3(0.35, 0.95, 0.95),
            TileKind::Savanna => vec3(0.50, 0.25, 0.80),
            TileKind::Taiga => vec3(0.65, 0.65, 0.20),
            TileKind::Ocean => Vec3::ZERO,
        }
    }
}

impl fmt::Display for TileKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let s = match self {
            TileKind::Ocean => "Ocean",
            TileKind::Desert => "Desert",
            TileKind::Forest => "Forest",
            TileKind::Plains => "Plains",
            TileKind::Mountain => "Mountain",
            TileKind::Tundra => "Tundra",
            TileKind::Jungle => "Jungle",
            TileKind::Savanna => "Savanna",
            TileKind::Taiga => "Taiga",
        };
        write!(f, "{s}")
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct TileParam<T> {
    pub params: [T; TileKind::NUM_KINDS],
}

impl<T: Clone> TileParam<T> {
    pub fn at(&self, kind: TileKind) -> &T {
        &self.params[kind as usize]
    }
    pub fn at_mut(&mut self, kind: TileKind) -> &mut T {
        &mut self.params[kind as usize]
    }
    pub fn new(val: T) -> TileParam<T> {
        TileParam {
            params: std::array::from_fn(|_| val.clone()),
        }
    }
}

impl<T: Clone> TileParam<T> {
    pub fn with(mut self, kind: TileKind, val: T) -> Self {
        self.params[kind as usize] = val;
        self
    }
}

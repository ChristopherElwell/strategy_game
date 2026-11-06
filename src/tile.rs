use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TileKind {
    Ocean,
    Desert,
    Forest,
    Plains,
    Mountain,
    Tundra,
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
    pub const NUM_KINDS: usize = 6;
    pub const ALL: [TileKind; Self::NUM_KINDS] = [
        TileKind::Ocean,
        TileKind::Desert,
        TileKind::Forest,
        TileKind::Plains,
        TileKind::Mountain,
        TileKind::Tundra,
    ];

    pub fn colour(self) -> Color {
        match self {
            TileKind::Ocean => Color::from_hex(0x3a7ca5), // calm blue
            TileKind::Desert => Color::from_hex(0xe8cf8a), // warm sand
            TileKind::Plains => Color::from_hex(0x9cc96b), // light meadow green
            TileKind::Forest => Color::from_hex(0x2f7d46), // deep green
            TileKind::Tundra => Color::from_hex(0xb8c4bb), // frosty grey-green
            TileKind::Mountain => Color::from_hex(0x7d7a78), // slate grey-brown rock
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

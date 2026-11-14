use crate::tile::Tile;
use macroquad::prelude::*;
use std::{collections::HashSet, ops::Add};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum HexDir {
    E,
    W,
    NE,
    NW,
    SE,
    SW,
}

impl HexDir {
    pub const ALL: [HexDir; 6] = [
        HexDir::E,
        HexDir::NE,
        HexDir::NW,
        HexDir::W,
        HexDir::SW,
        HexDir::SE,
    ];

    pub fn step_ccw(&self) -> HexDir {
        match self {
            HexDir::E => HexDir::NE,
            HexDir::W => HexDir::SW,
            HexDir::NE => HexDir::NW,
            HexDir::NW => HexDir::W,
            HexDir::SE => HexDir::E,
            HexDir::SW => HexDir::SE,
        }
    }

    pub fn step_cw(&self) -> HexDir {
        match self {
            HexDir::E => HexDir::SE,
            HexDir::W => HexDir::NW,
            HexDir::NE => HexDir::E,
            HexDir::NW => HexDir::NE,
            HexDir::SE => HexDir::SW,
            HexDir::SW => HexDir::W,
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HexPos {
    pub q: i32,
    pub r: i32,
}

impl Add<HexDir> for HexPos {
    type Output = HexPos;
    fn add(self, dir: HexDir) -> HexPos {
        // flat-top axial directions
        let (dq, dr) = match dir {
            HexDir::E => (1, 0),
            HexDir::W => (-1, 0),
            HexDir::NE => (1, -1),
            HexDir::NW => (0, -1),
            HexDir::SE => (0, 1),
            HexDir::SW => (-1, 1),
        };
        HexPos {
            q: self.q + dq,
            r: self.r + dr,
        }
    }
}

impl HexPos {
    pub fn neighbours(&self) -> HashSet<HexPos> {
        HexDir::ALL.iter().map(|&d| *self + d).collect()
    }

    pub fn to_world(self) -> Vec2 {
        let row = self.r;
        let col = self.q + (self.r - (self.r & 1)) / 2;
        let shift = if row & 1 == 1 { Tile::HEX_W / 2.0 } else { 0.0 };
        Vec2::new(col as f32 * Tile::HEX_W + shift, row as f32 * Tile::ROW_H)
    }

    pub fn from_world(pos: Vec2) -> HexPos {
        let r = (pos.y / Tile::ROW_H).round() as i32;
        let shift = if r & 1 == 1 { Tile::HEX_W / 2.0 } else { 0.0 };

        let col = (pos.x - shift) / Tile::HEX_W;
        let q = (col - (((r - (r & 1)) / 2) as f32)).round() as i32;
        let rough = HexPos { r, q };
        std::iter::once(rough)
            .chain(rough.neighbours())
            .min_by(|a, b| {
                let da = (a.to_world() - pos).length_squared();
                let db = (b.to_world() - pos).length_squared();
                da.partial_cmp(&db).unwrap()
            })
            .unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: usize = 5;
    const H: usize = 4;

    #[test]
    fn world_to_pos_roundtrip() {
        let cases: [HexPos; 10] = [
            HexPos { q: 0, r: 0 },
            HexPos { q: 1, r: 0 },
            HexPos { q: 0, r: 1 }, // odd row
            HexPos { q: -1, r: 0 },
            HexPos { q: 0, r: -1 }, // negative odd row
            HexPos { q: 1, r: -1 },
            HexPos { q: -1, r: 1 },
            HexPos { q: 5, r: 3 },
            HexPos { q: -4, r: 7 },
            HexPos { q: 10, r: -6 },
        ];
        for case in cases {
            assert_eq!(
                case,
                HexPos::from_world(case.to_world()),
                "round-trip failed for {case:?}"
            );
        }
    }

    #[test]
    fn from_world_tolerates_offsets_within_hex() {
        // inradius is sqrt(3)/2 ~ 0.866, so any offset shorter than that must stay in the hex
        let offsets = [
            (0.3, 0.0),
            (-0.3, 0.0),
            (0.0, 0.4),
            (0.0, -0.4),
            (0.25, 0.25),
            (-0.25, -0.25),
        ];
        for q in -3..=3 {
            for r in -3..=3 {
                let p = HexPos { q, r };
                let c = p.to_world();
                for (dx, dy) in offsets {
                    let got = HexPos::from_world(c + vec2(dx, dy));
                    assert_eq!(got, p, "{p:?} offset ({dx}, {dy})");
                }
            }
        }
    }
}

use std::{collections::HashSet, ops::Add};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HexDir {
    E,
    W,
    NE,
    NW,
    SE,
    SW,
}

impl HexDir {
    const ALL: [HexDir; 6] = [
        HexDir::E,
        HexDir::W,
        HexDir::NE,
        HexDir::NW,
        HexDir::SE,
        HexDir::SW,
    ];
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Hash)]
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
}

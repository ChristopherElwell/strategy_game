#[derive(Clone, Copy, PartialEq)]
pub struct HexPos {
    pub x: usize,
    pub y: usize,
}

impl Default for HexPos {
    fn default() -> HexPos {
        HexPos {
            x: 0, y: 0
        }
    }
}

impl HexPos {
    pub fn index(&self, width: usize) -> usize {
        self.y * width + self.x
    }
}

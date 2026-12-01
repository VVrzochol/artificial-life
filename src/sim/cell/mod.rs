#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CellKind {
    Mouth = 0,
    Producer = 1,
    Mover = 2,
    Killer = 3,
    Armor = 4,
    Eye = 5,
    Food = 6,
    Wall = 7,
}

impl CellKind {
    #[inline]
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(CellKind::Mouth),
            1 => Some(CellKind::Producer),
            2 => Some(CellKind::Mover),
            3 => Some(CellKind::Killer),
            4 => Some(CellKind::Armor),
            5 => Some(CellKind::Eye),
            6 => Some(CellKind::Food),
            7 => Some(CellKind::Wall),
            _ => None,
        }
    }

    pub fn color(self) -> [f32; 3] {
        match self {
            CellKind::Mouth => [1.0, 0.5, 0.0],      // Orange
            CellKind::Producer => [0.0, 1.0, 0.2],    // Green
            CellKind::Mover => [0.5, 0.8, 1.0],       // Light Blue
            CellKind::Killer => [1.0, 0.0, 0.0],      // Red
            CellKind::Armor => [0.5, 0.0, 1.0],       // Purple
            CellKind::Eye => [1.0, 1.0, 1.0],         // White
            CellKind::Food => [0.0, 0.3, 0.8],        // Brighter Blue
            CellKind::Wall => [0.4, 0.4, 0.45],       // Gray
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BodyCell {
    pub dx: i32,
    pub dy: i32,
    pub kind: CellKind,
    pub dir: u8, // 0:up,1:right,2:down,3:left (used by eyes)
}
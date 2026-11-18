use crate::sim::cell::{BodyCell, CellKind};
use crate::sim::rng::Rng;

#[derive(Clone, Debug)]
pub struct Genome {
    pub cells: Vec<BodyCell>,
}

impl Genome {
    pub fn starter() -> Self {
        let mut g = Self {
            cells: vec![
                BodyCell { dx: -1, dy: -1, kind: CellKind::Producer, dir: 0 },
                BodyCell { dx: 0, dy: 0, kind: CellKind::Mouth, dir: 0 },
                BodyCell { dx: 1, dy: 1, kind: CellKind::Producer, dir: 0 },
            ],
        };
        g.enforce_constraints();
        g
    }
    pub fn has_mover(&self) -> bool {
        self.cells.iter().any(|c| c.kind == CellKind::Mover)
    }

    pub fn has_eyes(&self) -> bool {
        self.cells.iter().any(|c| c.kind == CellKind::Eye)
    }

    // Repo-style anatomy mutation: try add, change, remove independently.
    // Returns true if any structural/state change occurred.
    pub fn mutate(&mut self, rng: &mut Rng) -> bool {
        let add_prob = 0.25;
        let change_prob = 0.25;
        let remove_prob = 0.5;  // Higher chance to remove
        let mut changed = false;

        if rng.next_f32() < add_prob && !self.cells.is_empty() {
            let base = self.cells[(rng.next_u64() as usize) % self.cells.len()];
            let (dx, dy) = random_adjacent(base.dx, base.dy, rng);
            if !self.cells.iter().any(|c| c.dx == dx && c.dy == dy) {
                let has_mover = self.has_mover();
                let kind = random_body_kind(rng, has_mover);
                let dir = match kind {
                    CellKind::Eye | CellKind::Mover => (rng.next_u64() % 4) as u8,
                    _ => 0,
                };
                self.cells.push(BodyCell { dx, dy, kind, dir });
                changed = true;
            }
        }

        if rng.next_f32() < change_prob && !self.cells.is_empty() {
            let i = (rng.next_u64() as usize) % self.cells.len();
            if !(self.cells[i].dx == 0 && self.cells[i].dy == 0) || self.cells.len() > 1 {
                let _old = self.cells[i].kind;
                let has_mover_elsewhere = self.cells.iter().enumerate().any(|(j, c)| j != i && c.kind == CellKind::Mover);
                let new_kind = random_body_kind(rng, has_mover_elsewhere);
                self.cells[i].kind = new_kind;
                // Reset dir based on new kind - only Eye and Mover use direction
                self.cells[i].dir = match new_kind {
                    CellKind::Eye | CellKind::Mover => (rng.next_u64() % 4) as u8,
                    _ => 0,
                };
                changed = true;
            }
        }

        if rng.next_f32() < remove_prob && self.cells.len() > 1 {
            // Movers are more likely to delete producers
            let has_mover = self.has_mover();
            let remove_idx = if has_mover && rng.next_f32() < 0.5 {
                // Try to find a producer to remove
                let producers: Vec<usize> = self.cells.iter().enumerate()
                    .filter(|(i, c)| c.kind == CellKind::Producer && *i != 0)
                    .map(|(i, _)| i)
                    .collect();
                if !producers.is_empty() {
                    producers[(rng.next_u64() as usize) % producers.len()]
                } else {
                    (rng.next_u64() as usize) % self.cells.len()
                }
            } else {
                (rng.next_u64() as usize) % self.cells.len()
            };
            // do not remove center pivot
            if !(self.cells[remove_idx].dx == 0 && self.cells[remove_idx].dy == 0) {
                self.cells.remove(remove_idx);
                changed = true;
            }
        }

        self.enforce_constraints();
        changed
    }

    pub fn enforce_constraints(&mut self) {
        if self.cells.is_empty() {
            self.cells.push(BodyCell { dx: 0, dy: 0, kind: CellKind::Mouth, dir: 0 });
        }
        // ensure center exists (pivot)
        if !self.cells.iter().any(|c| c.dx == 0 && c.dy == 0) {
            self.cells.push(BodyCell { dx: 0, dy: 0, kind: CellKind::Mouth, dir: 0 });
            self.enforce_constraints();
        }
    }
}

fn random_body_kind(rng: &mut Rng, has_mover: bool) -> CellKind {
    if has_mover {
        match rng.next_u64() % 6 {
            0 => CellKind::Mouth,
            1 => CellKind::Producer,
            2 => CellKind::Killer,
            3 => CellKind::Armor,
            4 => CellKind::Mover,
            _ => CellKind::Eye,
        }
    } else {
        // No eye if no mover, but can still add mover
        match rng.next_u64() % 5 {
            0 => CellKind::Mouth,
            1 => CellKind::Producer,
            2 => CellKind::Killer,
            3 => CellKind::Armor,
            _ => CellKind::Mover,
        }
    }
}

fn random_adjacent(x: i32, y: i32, rng: &mut Rng) -> (i32, i32) {
    match rng.next_u64() % 8 {
        0 => (x + 1, y),
        1 => (x - 1, y),
        2 => (x, y + 1),
        3 => (x, y - 1),
        4 => (x + 1, y + 1),
        5 => (x + 1, y - 1),
        6 => (x - 1, y + 1),
        _ => (x - 1, y - 1),
    }
}
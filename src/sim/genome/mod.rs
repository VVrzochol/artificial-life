use crate::sim::cell::{BodyCell, CellKind};
use crate::sim::helpers::rotate_delta;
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

    pub fn species_hash(&self) -> u64 {
        let mut best: Option<u64> = None;
        for turns in 0..4u64 {
            let rotated: Vec<(i32, i32, u8)> = self.cells.iter().map(|c| {
                let (dx, dy) = rotate_delta(c.dx, c.dy, turns);
                (dx, dy, c.kind as u8)
            }).collect();
            let mut sorted = rotated.clone();
            sorted.sort();
            // normalize: translate so min dx=0, min dy=0
            let minx = sorted.iter().map(|t| t.0).min().unwrap_or(0);
            let miny = sorted.iter().map(|t| t.1).min().unwrap_or(0);
            let mut h: u64 = 0xcbf29ce484222325;
            for (dx, dy, kind) in sorted {
                h ^= ((dx - minx) as u64).wrapping_mul(0x100000001b3);
                h = h.wrapping_mul(0x100000001b3);
                h ^= ((dy - miny) as u64).wrapping_mul(0x100000001b3);
                h = h.wrapping_mul(0x100000001b3);
                h ^= kind as u64;
                h = h.wrapping_mul(0x100000001b3);
            }
            match best {
                None => best = Some(h),
                Some(b) if h < b => best = Some(h),
                _ => {}
            }
        }
        best.unwrap_or(0)
    }

    // Repo-style anatomy mutation: try add, change, remove independently.
    // Returns true if any structural/state change occurred.
    pub fn mutate(&mut self, rng: &mut Rng, multiple: bool) -> bool {
        let add_prob = 0.25;
        let change_prob = 0.25;
        let remove_prob = 0.5;  // Higher chance to remove
        let mut changed = false;

        if !multiple {
            // Single mutation mode: pick exactly one mutation type
            let roll = rng.next_f32();
            if roll < add_prob && !self.cells.is_empty() {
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
            } else if roll < add_prob + change_prob && !self.cells.is_empty() {
                let i = (rng.next_u64() as usize) % self.cells.len();
                if !(self.cells[i].dx == 0 && self.cells[i].dy == 0) || self.cells.len() > 1 {
                    let has_mover_elsewhere = self.cells.iter().enumerate().any(|(j, c)| j != i && c.kind == CellKind::Mover);
                    let new_kind = random_body_kind(rng, has_mover_elsewhere);
                    self.cells[i].kind = new_kind;
                    self.cells[i].dir = 0;
                    changed = true;
                }
            } else if self.cells.len() > 1 {
                // Remove mutation
                let has_mover = self.has_mover();
                let remove_idx = if has_mover && rng.next_f32() < 0.5 {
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
                self.cells.remove(remove_idx);
                changed = true;
            }
            return changed;
        }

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
                // Reset dir to 0 on kind change; direction set during reproduction rotation
                self.cells[i].dir = 0;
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
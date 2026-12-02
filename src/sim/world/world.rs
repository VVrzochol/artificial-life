//! World-related methods on Simulation: food, walls, occupied grid, owner grid, cell kinds.
//! Grid indexing and map rebuilding logic.

use crate::sim::cell::CellKind;
use crate::sim::helpers::{NO_KIND, NO_OWNER};

#[allow(dead_code)]
impl crate::sim::Simulation {
    #[inline]
    pub fn size_x(&self) -> usize {
        (self.world_half_x as usize) * 2
    }

    #[inline]
    pub fn idx(&self, x: i32, y: i32) -> usize {
        (y + self.world_half_y) as usize * self.size_x() + (x + self.world_half_x) as usize
    }

    #[inline]
    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= -self.world_half_x && x < self.world_half_x && y >= -self.world_half_y && y < self.world_half_y
    }

    pub fn food_count(&self) -> usize {
        self.food_count
    }

    pub fn walls(&self) -> &[bool] {
        &self.walls
    }

    pub fn food_cells(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        let size_x = self.size_x();
        let half_x = self.world_half_x;
        let half_y = self.world_half_y;
        self.food.iter().enumerate().filter_map(move |(i, &has)| {
            if has {
                let x = (i % size_x) as i32 - half_x;
                let y = (i / size_x) as i32 - half_y;
                Some((x, y))
            } else {
                None
            }
        })
    }

    pub fn food_mut(&mut self) -> &mut Vec<bool> {
        &mut self.food
    }

    pub fn food_count_mut(&mut self) -> &mut usize {
        &mut self.food_count
    }

    pub fn place_food(&mut self, x: i32, y: i32) {
        if !self.in_bounds(x, y) {
            return;
        }
        let i = self.idx(x, y);
        if self.walls[i] || self.occupied[i] {
            return;
        }
        if !self.food[i] {
            self.food[i] = true;
            self.food_count += 1;
        }
    }

    pub fn place_wall(&mut self, x: i32, y: i32) {
        if !self.in_bounds(x, y) {
            return;
        }
        let i = self.idx(x, y);
        if self.food[i] || self.occupied[i] {
            return;
        }
        self.walls[i] = true;
    }

    pub fn remove_wall(&mut self, x: i32, y: i32) {
        if !self.in_bounds(x, y) {
            return;
        }
        let i = self.idx(x, y);
        self.walls[i] = false;
    }

    pub fn kill_at(&mut self, x: i32, y: i32) {
        if !self.in_bounds(x, y) {
            return;
        }
        let i = self.idx(x, y);
        let owner = self.owner[i];
        if owner == NO_OWNER {
            return;
        }
        let oi = owner as usize;
        if oi >= self.organisms.len() {
            return;
        }
        // Instantly turn into food
        let org = &self.organisms[oi];
        for cell in &org.genome.cells {
            let cx = org.x + cell.dx;
            let cy = org.y + cell.dy;
            if self.in_bounds(cx, cy) {
                let ci = self.idx(cx, cy);
                if !self.food[ci] && !self.walls[ci] {
                    self.food[ci] = true;
                    self.food_count += 1;
                }
            }
        }
        // Remove organism immediately
        self.organisms.remove(oi);
        // Rebuild maps to clear stale occupied/owner/cell_kind
        self.rebuild_maps();
    }

    pub fn erase_at(&mut self, x: i32, y: i32) {
        if !self.in_bounds(x, y) {
            return;
        }
        let i = self.idx(x, y);
        // Remove food
        if self.food[i] {
            self.food[i] = false;
            self.food_count = self.food_count.saturating_sub(1);
        }
        // Remove wall
        self.walls[i] = false;
        // Kill any organism at this cell
        let owner = self.owner[i];
        if owner != NO_OWNER {
            let oi = owner as usize;
            if oi < self.organisms.len() {
                self.organisms[oi].energy = 0.0;
            }
        }
    }

    pub fn rebuild_maps(&mut self) {
        self.occupied.fill(false);
        self.owner.fill(NO_OWNER);
        self.cell_kind.fill(NO_KIND);
        // Restore walls first so organisms can't overwrite them
        for i in 0..self.walls.len() {
            if self.walls[i] {
                self.occupied[i] = true;
                self.owner[i] = NO_OWNER;
                self.cell_kind[i] = CellKind::Wall as u8;
            }
        }
        for (oi, org) in self.organisms.iter().enumerate() {
            for cell in &org.genome.cells {
                let x = org.x + cell.dx;
                let y = org.y + cell.dy;
                if self.in_bounds(x, y) {
                    let i = self.idx(x, y);
                    if self.occupied[i] && !self.walls[i] {
                        let existing_owner = self.owner[i];
                        let existing_kind = CellKind::from_u8(self.cell_kind[i]).unwrap_or(CellKind::Mouth);
                        let new_kind = cell.kind;
                        eprintln!(
                            "OVERLAP at ({}, {}): org {:?} {:?} vs org {:?} {:?}",
                            x, y, existing_owner, existing_kind, oi, new_kind
                        );
                    }
                    if !self.walls[i] {
                        self.occupied[i] = true;
                        self.owner[i] = oi as u32;
                        self.cell_kind[i] = cell.kind as u8;
                    }
                }
            }
        }
    }
}

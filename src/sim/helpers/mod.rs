pub const DEFAULT_WORLD_HALF_X: i32 = 150;
pub const DEFAULT_WORLD_HALF_Y: i32 = 125;
pub const NO_OWNER: u32 = u32::MAX;
pub const NO_KIND: u8 = u8::MAX;

pub fn in_bounds(x: i32, y: i32, half_x: i32, half_y: i32) -> bool {
    x >= -half_x && x < half_x && y >= -half_y && y < half_y
}

#[inline]
pub fn idx(x: i32, y: i32, half_x: i32, half_y: i32, size_x: usize) -> usize {
    (y + half_y) as usize * size_x + (x + half_x) as usize
}

pub fn neighbors4(x: i32, y: i32) -> [(i32, i32); 4] {
    [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
}

pub fn neighbors8(x: i32, y: i32) -> [(i32, i32); 8] {
    [
        (x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1),
        (x + 1, y + 1), (x + 1, y - 1), (x - 1, y + 1), (x - 1, y - 1),
    ]
}

pub fn random_dir4(rng: &mut crate::sim::rng::Rng) -> (i32, i32) {
    neighbors4(0, 0)[(rng.next_u64() as usize) % 4]
}

#[allow(dead_code)]
pub fn opposite_dir(d: (i32, i32)) -> (i32, i32) { (-d.0, -d.1) }

#[allow(dead_code)]
pub fn dir_to_turns(from: (i32, i32), to: (i32, i32)) -> u64 {
    let from_idx = match from { (0, 1) => 0, (1, 0) => 1, (0, -1) => 2, (-1, 0) => 3, _ => 0 };
    let to_idx = match to { (0, 1) => 0, (1, 0) => 1, (0, -1) => 2, (-1, 0) => 3, _ => 0 };
    ((to_idx + 4 - from_idx) % 4) as u64
}

pub fn dir_vec(dir: u8) -> (i32, i32) {
    match dir % 4 { 0 => (0, 1), 1 => (1, 0), 2 => (0, -1), _ => (-1, 0) }
}

pub fn rotate_dir(dir: u8, turns: u64) -> u8 { ((dir as u64 + turns) % 4) as u8 }

pub fn rotate_org(
    org: &mut crate::sim::organism::Organism,
    turns: u64,
    occupied: &mut [bool],
    owner: &mut [u32],
    cell_kind: &mut [u8],
    oi: u32,
    half_x: i32,
    half_y: i32,
    size_x: usize,
) -> bool {
    let turns = turns % 4;
    let mut new_positions = Vec::with_capacity(org.genome.cells.len());
    let mut new_positions_set = std::collections::HashSet::new();
    
    // Clear old positions from grids
    for cell in &org.genome.cells {
        let x = org.x + cell.dx;
        let y = org.y + cell.dy;
        if x >= -half_x && x < half_x && y >= -half_y && y < half_y {
            let i = (y + half_y) as usize * size_x + (x + half_x) as usize;
            occupied[i] = false;
            owner[i] = crate::sim::helpers::NO_OWNER;
            cell_kind[i] = crate::sim::helpers::NO_KIND;
        }
    }
    
    // Check new positions
    for cell in &org.genome.cells {
        let (ndx, ndy) = match turns {
            1 => (-cell.dy, cell.dx),
            2 => (-cell.dx, -cell.dy),
            3 => (cell.dy, -cell.dx),
            _ => (cell.dx, cell.dy),
        };
        let x = org.x + ndx;
        let y = org.y + ndy;
        if x < -half_x || x >= half_x || y < -half_y || y >= half_y {
            // Restore old positions on failure
            for cell in &org.genome.cells {
                let x = org.x + cell.dx;
                let y = org.y + cell.dy;
                if x >= -half_x && x < half_x && y >= -half_y && y < half_y {
                    let i = (y + half_y) as usize * size_x + (x + half_x) as usize;
                    occupied[i] = true;
                    owner[i] = oi;
                    cell_kind[i] = cell.kind as u8;
                }
            }
            return false;
        }
        let i = (y + half_y) as usize * size_x + (x + half_x) as usize;
        if occupied[i] && owner[i] != oi {
            // Restore old positions on failure
            for cell in &org.genome.cells {
                let x = org.x + cell.dx;
                let y = org.y + cell.dy;
                if x >= -half_x && x < half_x && y >= -half_y && y < half_y {
                    let i = (y + half_y) as usize * size_x + (x + half_x) as usize;
                    occupied[i] = true;
                    owner[i] = oi;
                    cell_kind[i] = cell.kind as u8;
                }
            }
            return false;
        }
        if !new_positions_set.insert((x, y)) {
            // Restore old positions on failure
            for cell in &org.genome.cells {
                let x = org.x + cell.dx;
                let y = org.y + cell.dy;
                if x >= -half_x && x < half_x && y >= -half_y && y < half_y {
                    let i = (y + half_y) as usize * size_x + (x + half_x) as usize;
                    occupied[i] = true;
                    owner[i] = oi;
                    cell_kind[i] = cell.kind as u8;
                }
            }
            return false;
        }
        new_positions.push((ndx, ndy));
    }
    
    // Apply rotation to organism cells
    for (cell, (ndx, ndy)) in org.genome.cells.iter_mut().zip(new_positions) {
        cell.dx = ndx;
        cell.dy = ndy;
        if cell.kind == crate::sim::cell::CellKind::Eye || cell.kind == crate::sim::cell::CellKind::Mover {
            cell.dir = rotate_dir(cell.dir, turns);
        }
    }
    
    // Write new positions to grids
    for cell in &org.genome.cells {
        let x = org.x + cell.dx;
        let y = org.y + cell.dy;
        if x >= -half_x && x < half_x && y >= -half_y && y < half_y {
            let i = (y + half_y) as usize * size_x + (x + half_x) as usize;
            occupied[i] = true;
            owner[i] = oi;
            cell_kind[i] = cell.kind as u8;
        }
    }
    
    let (dx, dy) = org.move_dir;
    org.move_dir = match turns {
        1 => (-dy, dx),
        2 => (-dx, -dy),
        3 => (dy, -dx),
        _ => (dx, dy),
    };
    true
}

pub fn attempt_move(
    org: &mut crate::sim::organism::Organism,
    occupied: &mut [bool],
    owner: &mut [u32],
    cell_kind: &mut [u8],
    oi: u32,
    food: &[bool],
    walls: &[bool],
    half_x: i32,
    half_y: i32,
    size_x: usize,
) -> bool {
    for cell in &org.genome.cells {
        let x = org.x + cell.dx;
        let y = org.y + cell.dy;
        if x >= -half_x && x < half_x && y >= -half_y && y < half_y {
            let i = (y + half_y) as usize * size_x + (x + half_x) as usize;
            occupied[i] = false;
            owner[i] = NO_OWNER;
            cell_kind[i] = NO_KIND;
        }
    }
    let nx = org.x + org.move_dir.0;
    let ny = org.y + org.move_dir.1;
    let can_move = org.genome.cells.iter().all(|c| {
        let x = nx + c.dx;
        let y = ny + c.dy;
        x >= -half_x && x < half_x && y >= -half_y && y < half_y && {
            let i = (y + half_y) as usize * size_x + (x + half_x) as usize;
            !occupied[i] && !food[i] && !walls[i]
        }
    });
    if can_move {
        org.x = nx;
        org.y = ny;
    }
    for cell in &org.genome.cells {
        let x = org.x + cell.dx;
        let y = org.y + cell.dy;
        if x >= -half_x && x < half_x && y >= -half_y && y < half_y {
            let i = (y + half_y) as usize * size_x + (x + half_x) as usize;
            occupied[i] = true;
            owner[i] = oi;
            cell_kind[i] = cell.kind as u8;
        }
    }
    can_move
}

pub fn random_spawn_offset(rng: &mut crate::sim::rng::Rng) -> (i32, i32) {
    let d = 3 + (rng.next_u64() % 3) as i32;
    match rng.next_u64() % 8 {
        0 => (d, 0), 1 => (-d, 0), 2 => (0, d), 3 => (0, -d),
        4 => (d, d), 5 => (d, -d), 6 => (-d, d), _ => (-d, -d),
    }
}

#[inline]
pub fn rotate_delta(dx: i32, dy: i32, turns: u64) -> (i32, i32) {
    match turns % 4 {
        0 => (dx, dy),
        1 => (-dy, dx),
        2 => (-dx, -dy),
        _ => (dy, -dx),
    }
}
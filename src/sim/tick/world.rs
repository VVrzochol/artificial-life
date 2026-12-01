use crate::sim::helpers::*;

pub fn resize_world(sim: &mut crate::sim::Simulation, half_x: i32, half_y: i32) {
    if half_x == sim.world_half_x && half_y == sim.world_half_y {
        return;
    }
    let new_size_x = (half_x as usize) * 2;
    let new_size_y = (half_y as usize) * 2;
    let new_cells = new_size_x * new_size_y;

    let mut new_food = vec![false; new_cells];
    let mut new_occupied = vec![false; new_cells];
    let mut new_owner = vec![NO_OWNER; new_cells];
    let mut new_cell_kind = vec![NO_KIND; new_cells];
    let mut new_walls = vec![false; new_cells];

    let old_size_x = sim.size_x();
    let old_half_x = sim.world_half_x;
    let old_half_y = sim.world_half_y;

    for y in -old_half_y..old_half_y {
        for x in -old_half_x..old_half_x {
            if in_bounds(x, y, half_x, half_y) {
                let old_i = idx(x, y, old_half_x, old_half_y, old_size_x);
                let new_i = idx(x, y, half_x, half_y, new_size_x);
                if sim.food[old_i] {
                    new_food[new_i] = true;
                }
                if sim.walls[old_i] {
                    new_walls[new_i] = true;
                }
                if sim.occupied[old_i] {
                    new_occupied[new_i] = true;
                    new_owner[new_i] = sim.owner[old_i];
                    new_cell_kind[new_i] = sim.cell_kind[old_i];
                }
            }
        }
    }

    sim.world_half_x = half_x;
    sim.world_half_y = half_y;

    sim.food = new_food;
    sim.walls = new_walls;
    sim.occupied = new_occupied;
    sim.owner = new_owner;
    sim.cell_kind = new_cell_kind;
    sim.food_count = sim.food.iter().filter(|&&f| f).count();

    sim.survivors.clear();
    for org in sim.organisms.drain(..) {
        let mut fits = true;
        for cell in &org.genome.cells {
            let x = org.x + cell.dx;
            let y = org.y + cell.dy;
            if !in_bounds(x, y, half_x, half_y) {
                fits = false;
                break;
            }
        }
        if fits {
            sim.survivors.push(org);
        } else {
            for cell in &org.genome.cells {
                let x = org.x + cell.dx;
                let y = org.y + cell.dy;
                if in_bounds(x, y, half_x, half_y) {
                    let i = idx(x, y, half_x, half_y, new_size_x);
                    if !sim.food[i] {
                        sim.food[i] = true;
                        sim.food_count += 1;
                    }
                }
            }
        }
    }
    std::mem::swap(&mut sim.organisms, &mut sim.survivors);
}
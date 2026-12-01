use crate::sim::helpers::*;

pub fn tick_aging(sim: &mut crate::sim::Simulation) {
    for org in &mut sim.organisms {
        org.age += 1;
        // Energy cost per cell per tick
        let cell_cost = org.genome.cells.len() as f32 * sim.energy_cost;
        org.energy -= cell_cost;
    }
    sim.survivors.clear();
    let half_x = sim.world_half_x;
    let half_y = sim.world_half_y;
    let size_x = sim.size_x();
    for org in sim.organisms.drain(..) {
        let lifespan = (org.genome.cells.len() as f32 * sim.lifespan_multiplier) as u32;
        let energy_ok = org.energy > 0.0;
        let age_ok = org.age < lifespan.max(1);
        if energy_ok && age_ok {
            sim.survivors.push(org);
        } else {
            for cell in &org.genome.cells {
                let x = org.x + cell.dx;
                let y = org.y + cell.dy;
                if in_bounds(x, y, half_x, half_y) {
                    let i = idx(x, y, half_x, half_y, size_x);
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
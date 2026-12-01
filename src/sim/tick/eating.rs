use crate::sim::cell::CellKind;
use crate::sim::helpers::*;

pub fn tick_eating(sim: &mut crate::sim::Simulation) {
    for oi in 0..sim.organisms.len() {
        let org_x = sim.organisms[oi].x;
        let org_y = sim.organisms[oi].y;
        let cells_len = sim.organisms[oi].genome.cells.len();
        for ci in 0..cells_len {
            if sim.organisms[oi].genome.cells[ci].kind != CellKind::Mouth {
                continue;
            }
            let cx = org_x + sim.organisms[oi].genome.cells[ci].dx;
            let cy = org_y + sim.organisms[oi].genome.cells[ci].dy;
            for (nx, ny) in neighbors4(cx, cy) {
                if sim.in_bounds(nx, ny) {
                    let fi = sim.idx(nx, ny);
                    if sim.food[fi] && !sim.walls[fi] {
                        sim.food[fi] = false;
                        sim.food_count = sim.food_count.saturating_sub(1);
                        sim.organisms[oi].energy += 10.0;
                        sim.organisms[oi].food_eaten += 1;
                        sim.organisms[oi].total_food_eaten += 1;
                    }
                }
            }
        }
    }
}
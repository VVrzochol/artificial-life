use crate::sim::cell::CellKind;
use crate::sim::helpers::*;

pub fn tick_spawning(sim: &mut crate::sim::Simulation) {
    for oi in 0..sim.organisms.len() {
        if sim.organisms[oi].genome.has_mover() {
            continue;
        }
        let org_x = sim.organisms[oi].x;
        let org_y = sim.organisms[oi].y;
        let cells_len = sim.organisms[oi].genome.cells.len();
        for ci in 0..cells_len {
            if sim.organisms[oi].genome.cells[ci].kind != CellKind::Producer {
                continue;
            }
            if sim.rng.next_f32() >= sim.production_chance {
                continue;
            }
            let cx = org_x + sim.organisms[oi].genome.cells[ci].dx;
            let cy = org_y + sim.organisms[oi].genome.cells[ci].dy;
            let dirs = neighbors4(cx, cy);
            let (nx, ny) = dirs[(sim.rng.next_u64() as usize) % dirs.len()];
            if sim.in_bounds(nx, ny) {
                let ni = sim.idx(nx, ny);
                if !sim.occupied[ni] && !sim.food[ni] {
                    sim.food[ni] = true;
                    sim.food_count += 1;
                }
            }
        }
    }
}
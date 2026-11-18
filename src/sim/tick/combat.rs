use crate::sim::cell::CellKind;
use crate::sim::helpers::*;

pub fn tick_combat(sim: &mut crate::sim::Simulation) {
    let n = sim.organisms.len();
    sim.damage_buf.clear();
    sim.damage_buf.resize(n, 0);
    for oi in 0..n {
        let org_x = sim.organisms[oi].x;
        let org_y = sim.organisms[oi].y;
        let cells_len = sim.organisms[oi].genome.cells.len();
        for ci in 0..cells_len {
            if sim.organisms[oi].genome.cells[ci].kind != CellKind::Killer {
                continue;
            }
            let kx = org_x + sim.organisms[oi].genome.cells[ci].dx;
            let ky = org_y + sim.organisms[oi].genome.cells[ci].dy;
            for (nx, ny) in neighbors8(kx, ky) {
                if !sim.in_bounds(nx, ny) {
                    continue;
                }
                let i = sim.idx(nx, ny);
                let ti = sim.owner[i];
                if ti == NO_OWNER || ti == oi as u32 {
                    continue;
                }
                if sim.cell_kind[i] == CellKind::Armor as u8 {
                    continue;
                }
                sim.damage_buf[ti as usize] = sim.damage_buf[ti as usize].saturating_add(2); // Buffed: 2 damage per hit
            }
        }
    }
    let mut any_dead = false;
    for (oi, org) in sim.organisms.iter_mut().enumerate() {
        if sim.damage_buf[oi] > 0 {
            org.damage = org.damage.saturating_add(sim.damage_buf[oi]);
            if org.damage >= org.genome.cells.len() as u32 {
                any_dead = true;
            }
        }
    }
    if any_dead {
        sim.survivors.clear();
        let half_x = sim.world_half_x;
        let half_y = sim.world_half_y;
        let size_x = sim.size_x();
        for org in sim.organisms.drain(..) {
            if org.damage >= org.genome.cells.len() as u32 {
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
            } else {
                sim.survivors.push(org);
            }
        }
        std::mem::swap(&mut sim.organisms, &mut sim.survivors);
        // Note: rebuild_maps will be called by the main tick loop after this
    }
}
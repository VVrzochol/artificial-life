use crate::sim::organism::Organism;
use crate::sim::helpers::*;

pub fn tick_reproduction(sim: &mut crate::sim::Simulation) {
    sim.offspring.clear();
    for oi in 0..sim.organisms.len() {
        let cost = sim.organisms[oi].genome.cells.len() as u32;
        if cost == 0 || sim.organisms[oi].food_eaten < cost {
            continue;
        }
        while sim.organisms[oi].food_eaten >= cost {
            if sim.organisms.len() + sim.offspring.len() >= sim.max_organisms {
                break;
            }
            sim.organisms[oi].food_eaten -= cost;

            let (ox, oy) = random_spawn_offset(&mut sim.rng);
            let turns = sim.rng.next_u64() % 4;
            let bx = sim.organisms[oi].x + ox;
            let by = sim.organisms[oi].y + oy;

            let fits = sim.organisms[oi].genome.cells.iter().all(|c| {
                let (dx, dy) = rotate_delta(c.dx, c.dy, turns);
                let x = bx + dx;
                let y = by + dy;
                if !sim.in_bounds(x, y) {
                    return false;
                }
                let i = sim.idx(x, y);
                !sim.occupied[i] && !sim.food[i]
            });
            if !fits {
                sim.organisms[oi].food_eaten += cost;
                break;
            }

            let mut child_genome = sim.organisms[oi].genome.clone();
            let mut child_brain = sim.organisms[oi].brain.clone();
            let mut child_move_range = sim.organisms[oi].move_range;

            if sim.rng.next_f32() < sim.mutation_rate {
                if child_genome.has_mover() && child_genome.has_eyes() && sim.rng.next_f32() < 0.1 {
                    child_brain.mutate(&mut sim.rng);
                    let delta = (sim.rng.next_u64() % 5) as i32 - 2;
                    child_move_range = (child_move_range as i32 + delta).max(1) as u32;
                } else {
                    child_genome.mutate(&mut sim.rng);
                    if child_genome.has_eyes() {
                        child_brain.perturb(&mut sim.rng);
                    }
                }
            }
            // Apply rotation AFTER mutation to preserve eye directions
            for cell in &mut child_genome.cells {
                let (dx, dy) = rotate_delta(cell.dx, cell.dy, turns);
                cell.dx = dx;
                cell.dy = dy;
                cell.dir = rotate_dir(cell.dir, turns);
            }
            // Always enforce constraints (mutation or not)
            child_genome.enforce_constraints();

            let child_ok = child_genome.cells.iter().all(|c| {
                let x = bx + c.dx;
                let y = by + c.dy;
                sim.in_bounds(x, y) && {
                    let i = sim.idx(x, y);
                    !sim.occupied[i] && !sim.food[i]
                }
            });
            if !child_ok {
                sim.organisms[oi].food_eaten += cost;
                break;
            }

            let child_oi = (sim.organisms.len() + sim.offspring.len()) as u32;
            for c in &child_genome.cells {
                let i = sim.idx(bx + c.dx, by + c.dy);
                sim.occupied[i] = true;
                sim.owner[i] = child_oi;
                sim.cell_kind[i] = c.kind as u8;
            }
            sim.offspring.push(Organism {
                id: sim.next_id,
                x: bx,
                y: by,
                energy: 100.0,
                age: 0,
                food_eaten: 0,
                damage: 0,
                genome: child_genome,
                brain: child_brain,
                move_dir: random_dir4(&mut sim.rng),
                move_count: 0,
                move_range: child_move_range,
            });
            sim.next_id += 1;
        }
    }
    sim.organisms.append(&mut sim.offspring);
}
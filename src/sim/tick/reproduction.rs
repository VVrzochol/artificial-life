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

            let mut child_genome = sim.organisms[oi].genome.clone();
            let mut child_brain = sim.organisms[oi].brain.clone();
            let mut child_move_range = sim.organisms[oi].move_range;

            let parent_hash = sim.organisms[oi].genome.species_hash();
            let parent_species_id = sim.organisms[oi].species_id;

            let mut new_species = false;
            if sim.rng.next_f32() < sim.mutation_rate {
                // Always mutate genome, sometimes also brain
                child_genome.mutate(&mut sim.rng, sim.multiple_mutations);
                if sim.rng.next_f32() < 1.0 {
                    child_brain.mutate(&mut sim.rng, sim.mutation_rate);
                }
                let delta = (sim.rng.next_u64() % 5) as i32 - 2;
                child_move_range = (child_move_range as i32 + delta).max(1) as u32;
                if child_genome.species_hash() != parent_hash {
                    new_species = true;
                }
            }
            // Apply rotation AFTER mutation to preserve eye directions
            for cell in &mut child_genome.cells {
                let (dx, dy) = rotate_delta(cell.dx, cell.dy, turns);
                cell.dx = dx;
                cell.dy = dy;
                cell.dir = rotate_dir(cell.dir, turns);
            }
            child_genome.enforce_constraints();

            let child_ok = child_genome.cells.iter().all(|c| {
                let x = bx + c.dx;
                let y = by + c.dy;
                sim.in_bounds(x, y) && {
                    let i = sim.idx(x, y);
                    !sim.occupied[i] && !sim.food[i] && !sim.walls[i]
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

            let mut child_lineage = sim.organisms[oi].lineage.clone();
            child_lineage.push(sim.organisms[oi].id);

            let child_hash = child_genome.species_hash();
            // Always record the parent's body for its species so the ancestor
            // chain can render every generation, not only speciation events.
            sim.species_bodies
                .insert(parent_species_id, sim.organisms[oi].genome.cells.clone());
            let (child_species_id, child_species_parent) = if new_species {
                // Check if this genome hash already exists as a species
                if let Some(&existing_id) = sim.species_hash_to_id.get(&child_hash) {
                    (existing_id, sim.species_parent.get(&existing_id).copied().flatten())
                } else {
                    let sid = sim.next_species_id;
                    sim.next_species_id += 1;
                    sim.species_parent.insert(sid, Some(parent_species_id));
                    sim.species_bodies.insert(sid, child_genome.cells.clone());
                    sim.species_hash_to_id.insert(child_hash, sid);
                    (sid, Some(parent_species_id))
                }
            } else {
                (parent_species_id, sim.species_parent.get(&parent_species_id).copied().flatten())
            };

            sim.offspring.push(Organism {
                id: sim.next_id,
                parent_id: Some(sim.organisms[oi].id),
                lineage: child_lineage,
                x: bx,
                y: by,
                energy: 100.0,
                age: 0,
                food_eaten: 0,
                total_food_eaten: 0,
                times_reproduced: 0,
                damage: 0,
                genome: child_genome,
                brain: child_brain,
                move_dir: random_dir4(&mut sim.rng),
                move_count: 0,
                move_range: child_move_range,
                species_id: child_species_id,
                species_parent: child_species_parent,
            });
            sim.organisms[oi].times_reproduced += 1;
            sim.next_id += 1;
        }
    }
    sim.organisms.append(&mut sim.offspring);
}

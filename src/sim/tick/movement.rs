use crate::sim::brain::Decision;
use crate::sim::helpers::*;

pub fn tick_movement(sim: &mut crate::sim::Simulation) {
    for oi in 0..sim.organisms.len() {
        if !sim.organisms[oi].genome.has_mover() {
            continue;
        }
        let has_eyes = sim.organisms[oi].genome.has_eyes();
        let half_x = sim.world_half_x;
        let half_y = sim.world_half_y;
        let size_x = sim.size_x();

        if has_eyes {
            let rotate_dec = sim.organisms[oi].brain.decision_for_rotate();
            match rotate_dec {
                Decision::RotateLeft => {
                    let _ = rotate_org(
                        &mut sim.organisms[oi],
                        1,
                        &mut sim.occupied,
                        &mut sim.owner,
                        &mut sim.cell_kind,
                        oi as u32,
                        half_x,
                        half_y,
                        size_x,
                    );
                    sim.organisms[oi].move_count = 0;
                }
                Decision::RotateRight => {
                    let _ = rotate_org(
                        &mut sim.organisms[oi],
                        3,
                        &mut sim.occupied,
                        &mut sim.owner,
                        &mut sim.cell_kind,
                        oi as u32,
                        half_x,
                        half_y,
                        size_x,
                    );
                    sim.organisms[oi].move_count = 0;
                }
                _ => {}
            }
        }

        // All organisms with movers occasionally rotate to check surroundings
        // (15% chance per tick, same as eyeless organisms)
        if sim.rng.next_f32() < 0.15 {
            let turn = if sim.rng.next_f32() < 0.5 { 1 } else { 3 };
            let _ = rotate_org(
                &mut sim.organisms[oi],
                turn,
                &mut sim.occupied,
                &mut sim.owner,
                &mut sim.cell_kind,
                oi as u32,
                half_x,
                half_y,
                size_x,
            );
            sim.organisms[oi].move_count = 0;
        }

        sim.organisms[oi].move_count += 1;
        let moved = attempt_move(
            &mut sim.organisms[oi],
            &mut sim.occupied,
            &mut sim.owner,
            &mut sim.cell_kind,
            oi as u32,
            &sim.food,
            half_x,
            half_y,
            size_x,
        );
        if sim.organisms[oi].move_count > sim.organisms[oi].move_range || !moved {
            sim.organisms[oi].move_dir = random_dir4(&mut sim.rng);
            sim.organisms[oi].move_count = 0;
        }
    }
}
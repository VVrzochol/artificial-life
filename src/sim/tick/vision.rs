use crate::sim::helpers::*;

const LOOK_RANGE: i32 = 25;
const NO_OWNER: u32 = u32::MAX;

pub fn tick_vision(sim: &mut crate::sim::Simulation) {
    for oi in 0..sim.organisms.len() {
        let has_eyes = sim.organisms[oi].genome.has_eyes();
        let has_mover = sim.organisms[oi].genome.has_mover();
        if !has_eyes || !has_mover {
            continue;
        }

        let half_x = sim.world_half_x;
        let half_y = sim.world_half_y;
        let size_x = sim.size_x();

        // Clone brain and organism data to avoid borrow issues
        let org_id = sim.organisms[oi].id;
        let org_x = sim.organisms[oi].x;
        let org_y = sim.organisms[oi].y;
        let org_energy = sim.organisms[oi].energy;
        let org_food_eaten = sim.organisms[oi].food_eaten;
        let genome_cells = sim.organisms[oi].genome.cells.clone();
        let mut brain = sim.organisms[oi].brain.clone();
        brain.energy = org_energy;

        // Run brain for a few cycles per tick
        for _ in 0..4 {
            let (food_dir, enemy_dir, mouth_dir, wall_dir) = sense_all(sim, org_id, org_x, org_y, &genome_cells);

            // Eye memory: store last known food direction
            if let Some((fdx, fdy)) = food_dir {
                brain.memory[0] = fdx;
                brain.memory[1] = fdy;
                // Brain reward: +energy for finding food via vision
                sim.organisms[oi].energy += 2.0;
            }

            // If no food visible, use remembered direction (eye memory)
            let effective_food_dir = if food_dir.is_some() {
                food_dir
            } else if brain.memory[0] != 0 || brain.memory[1] != 0 {
                Some((brain.memory[0], brain.memory[1]))
            } else {
                None
            };

            if brain.pc >= brain.program.instructions.len() {
                brain.pc = 0;
            }
            let op = brain.program.instructions[brain.pc];
            brain.pc += 1;

            match op {
                crate::sim::brain::Op::Nop => {}
                crate::sim::brain::Op::MoveForward => {
                    brain.last_sense_result = effective_food_dir.is_some();
                }
                crate::sim::brain::Op::MoveBackward => {
                    brain.last_sense_result = enemy_dir.is_some();
                }
                crate::sim::brain::Op::TurnLeft => {
                    let _ = rotate_org_idx(
                        sim, oi, 1, half_x, half_y, size_x
                    );
                }
                crate::sim::brain::Op::TurnRight => {
                    let _ = rotate_org_idx(
                        sim, oi, 3, half_x, half_y, size_x
                    );
                }
                crate::sim::brain::Op::TurnAround => {
                    let _ = rotate_org_idx(
                        sim, oi, 2, half_x, half_y, size_x
                    );
                }
                crate::sim::brain::Op::SenseFood => {
                    brain.last_sense_result = effective_food_dir.is_some();
                }
                crate::sim::brain::Op::SenseEnemy => {
                    brain.last_sense_result = enemy_dir.is_some();
                }
                crate::sim::brain::Op::SenseMouth => {
                    brain.last_sense_result = mouth_dir.is_some();
                }
                crate::sim::brain::Op::SenseEmpty => {
                    brain.last_sense_result = !effective_food_dir.is_some() && !enemy_dir.is_some() && !wall_dir.is_some();
                }
                crate::sim::brain::Op::SenseWall => {
                    brain.last_sense_result = wall_dir.is_some();
                }
                crate::sim::brain::Op::IfFood => {
                    if !effective_food_dir.is_some() {
                        brain.pc = (brain.pc + 1) % brain.program.instructions.len();
                    }
                }
                crate::sim::brain::Op::IfEnemy => {
                    if !enemy_dir.is_some() {
                        brain.pc = (brain.pc + 1) % brain.program.instructions.len();
                    }
                }
                crate::sim::brain::Op::IfMouth => {
                    if !mouth_dir.is_some() {
                        brain.pc = (brain.pc + 1) % brain.program.instructions.len();
                    }
                }
                crate::sim::brain::Op::IfEmpty => {
                    if effective_food_dir.is_some() || enemy_dir.is_some() || wall_dir.is_some() {
                        brain.pc = (brain.pc + 1) % brain.program.instructions.len();
                    }
                }
                crate::sim::brain::Op::IfWall => {
                    if !wall_dir.is_some() {
                        brain.pc = (brain.pc + 1) % brain.program.instructions.len();
                    }
                }
                crate::sim::brain::Op::IfEnergyLow => {
                    if org_energy > 30.0 {
                        brain.pc = (brain.pc + 1) % brain.program.instructions.len();
                    }
                }
                crate::sim::brain::Op::IfCarryingFood => {
                    if org_food_eaten == 0 {
                        brain.pc = (brain.pc + 1) % brain.program.instructions.len();
                    }
                }
                crate::sim::brain::Op::Jump => {
                    if brain.pc < brain.program.instructions.len() {
                        let offset = brain.program.instructions[brain.pc] as usize;
                        brain.pc = (brain.pc + offset) % brain.program.instructions.len();
                    }
                }
                crate::sim::brain::Op::JumpBack => {
                    brain.pc = brain.pc.saturating_sub(2).max(0);
                }
                crate::sim::brain::Op::SetMem => {
                    if brain.pc < brain.program.instructions.len() {
                        let idx = (brain.program.instructions[brain.pc] as usize) % 4;
                        brain.memory[idx] = 1;
                        brain.pc += 1;
                    }
                }
                crate::sim::brain::Op::GetMem => {
                    if brain.pc < brain.program.instructions.len() {
                        let idx = (brain.program.instructions[brain.pc] as usize) % 4;
                        brain.last_sense_result = brain.memory[idx] != 0;
                        brain.pc += 1;
                    }
                }
                crate::sim::brain::Op::IncMem => {
                    if brain.pc < brain.program.instructions.len() {
                        let idx = (brain.program.instructions[brain.pc] as usize) % 4;
                        brain.memory[idx] = brain.memory[idx].saturating_add(1);
                        brain.pc += 1;
                    }
                }
                crate::sim::brain::Op::DecMem => {
                    if brain.pc < brain.program.instructions.len() {
                        let idx = (brain.program.instructions[brain.pc] as usize) % 4;
                        brain.memory[idx] = brain.memory[idx].saturating_sub(1);
                        brain.pc += 1;
                    }
                }
                crate::sim::brain::Op::AimAtFood => {
                    if let Some(dir) = effective_food_dir {
                        sim.organisms[oi].move_dir = dir;
                        sim.organisms[oi].move_count = 0;
                    }
                }
                crate::sim::brain::Op::AimAtEnemy => {
                    if let Some(dir) = enemy_dir {
                        sim.organisms[oi].move_dir = opposite_dir(dir);
                        sim.organisms[oi].move_count = 0;
                    }
                }
                crate::sim::brain::Op::AimAtMouth => {
                    if let Some(dir) = mouth_dir {
                        sim.organisms[oi].move_dir = dir;
                        sim.organisms[oi].move_count = 0;
                    }
                }
                crate::sim::brain::Op::AimAtWall => {
                    if let Some(dir) = wall_dir {
                        sim.organisms[oi].move_dir = dir;
                        sim.organisms[oi].move_count = 0;
                    }
                }
                crate::sim::brain::Op::Wait => {}
                crate::sim::brain::Op::SenseDistance => {
                    brain.memory[2] = effective_food_dir.map(|_| 1).unwrap_or(0);
                }
                crate::sim::brain::Op::IfEnergyHigh => {
                    if org_energy <= 70.0 {
                        brain.pc = (brain.pc + 1) % brain.program.instructions.len();
                    }
                }
                crate::sim::brain::Op::IfNearEdge => {
                    let near = org_x.abs() >= sim.world_half_x - 5 || org_y.abs() >= sim.world_half_y - 5;
                    if !near {
                        brain.pc = (brain.pc + 1) % brain.program.instructions.len();
                    }
                }
                crate::sim::brain::Op::IfAlone => {
                    if enemy_dir.is_some() {
                        brain.pc = (brain.pc + 1) % brain.program.instructions.len();
                    }
                }
                crate::sim::brain::Op::StoreFoodDir => {
                    if let Some((fdx, fdy)) = effective_food_dir {
                        brain.memory[0] = fdx;
                        brain.memory[1] = fdy;
                    }
                }
                crate::sim::brain::Op::RecallFoodDir => {
                    if brain.memory[0] != 0 || brain.memory[1] != 0 {
                        sim.organisms[oi].move_dir = (brain.memory[0], brain.memory[1]);
                        sim.organisms[oi].move_count = 0;
                    }
                }
                crate::sim::brain::Op::Flee => {
                    if let Some(dir) = enemy_dir {
                        sim.organisms[oi].move_dir = opposite_dir(dir);
                        sim.organisms[oi].move_count = 0;
                    }
                }
                crate::sim::brain::Op::ChaseFood => {
                    if let Some(dir) = effective_food_dir {
                        sim.organisms[oi].move_dir = dir;
                        sim.organisms[oi].move_count = 0;
                    }
                }
                crate::sim::brain::Op::ChaseEnemy => {
                    if let Some(dir) = enemy_dir {
                        sim.organisms[oi].move_dir = dir;
                        sim.organisms[oi].move_count = 0;
                    }
                }
                crate::sim::brain::Op::TurnTowardFood => {
                    if let Some((fdx, fdy)) = effective_food_dir {
                        // rotate organism to face food direction
                        let cur = sim.organisms[oi].move_dir;
                        if cur != (fdx, fdy) {
                            let _ = rotate_org_idx(sim, oi, 1, half_x, half_y, size_x);
                        }
                    }
                }
                crate::sim::brain::Op::TurnTowardEnemy => {
                    if let Some((edx, edy)) = enemy_dir {
                        let cur = sim.organisms[oi].move_dir;
                        if cur != (edx, edy) {
                            let _ = rotate_org_idx(sim, oi, 1, half_x, half_y, size_x);
                        }
                    }
                }
                crate::sim::brain::Op::TurnTowardWall => {
                    if let Some((wdx, wdy)) = wall_dir {
                        let cur = sim.organisms[oi].move_dir;
                        if cur != (wdx, wdy) {
                            let _ = rotate_org_idx(sim, oi, 1, half_x, half_y, size_x);
                        }
                    }
                }
                crate::sim::brain::Op::FleeWall => {
                    if let Some(dir) = wall_dir {
                        sim.organisms[oi].move_dir = opposite_dir(dir);
                        sim.organisms[oi].move_count = 0;
                    }
                }
            }
        }

        // Write back brain state
        sim.organisms[oi].brain = brain;
    }
}

fn sense_all(
    sim: &crate::sim::Simulation,
    org_id: u64,
    org_x: i32,
    org_y: i32,
    genome_cells: &[crate::sim::cell::BodyCell],
) -> (Option<(i32, i32)>, Option<(i32, i32)>, Option<(i32, i32)>, Option<(i32, i32)>) {
    let mut food_dir = None;
    let mut enemy_dir = None;
    let mut mouth_dir = None;
    let mut wall_dir = None;

    for ec in genome_cells {
        if ec.kind != crate::sim::cell::CellKind::Eye {
            continue;
        }
        let (dx, dy) = dir_vec(ec.dir);
        let sx = org_x + ec.dx;
        let sy = org_y + ec.dy;

        for step in 1..=LOOK_RANGE {
            let x = sx + dx * step;
            let y = sy + dy * step;
            if !sim.in_bounds(x, y) {
                break;
            }
            let i = sim.idx(x, y);
            let own = sim.owner[i];
            if sim.walls[i] {
                if wall_dir.is_none() {
                    wall_dir = Some((dx, dy));
                }
            } else if own != NO_OWNER {
                if own != org_id as u32 && enemy_dir.is_none() {
                    enemy_dir = Some((dx, dy));
                }
            } else if sim.food[i] && food_dir.is_none() {
                food_dir = Some((dx, dy));
            } else if let Some(crate::sim::cell::CellKind::Mouth) = crate::sim::cell::CellKind::from_u8(sim.cell_kind[i]) {
                if mouth_dir.is_none() {
                    mouth_dir = Some((dx, dy));
                }
            }
            if food_dir.is_some() && enemy_dir.is_some() && mouth_dir.is_some() && wall_dir.is_some() {
                break;
            }
        }
        if food_dir.is_some() && enemy_dir.is_some() && mouth_dir.is_some() && wall_dir.is_some() {
            break;
        }
    }
    (food_dir, enemy_dir, mouth_dir, wall_dir)
}

fn rotate_org_idx(
    sim: &mut crate::sim::Simulation,
    oi: usize,
    turns: u64,
    half_x: i32,
    half_y: i32,
    size_x: usize,
) -> bool {
    crate::sim::helpers::rotate_org(
        &mut sim.organisms[oi],
        turns,
        &mut sim.occupied,
        &mut sim.owner,
        &mut sim.cell_kind,
        oi as u32,
        half_x,
        half_y,
        size_x,
    )
}

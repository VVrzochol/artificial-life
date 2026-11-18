use crate::sim::brain::MoveDir;
use crate::sim::cell::CellKind;
use crate::sim::helpers::*;

const LOOK_RANGE: i32 = 25;
const NO_OWNER: u32 = u32::MAX;

pub fn tick_vision(sim: &mut crate::sim::Simulation) {
    for oi in 0..sim.organisms.len() {
        let has_eyes = sim.organisms[oi].genome.has_eyes();
        let has_mover = sim.organisms[oi].genome.has_mover();
        // Only organisms with BOTH eyes and movers can act on vision
        if !has_eyes || !has_mover {
            continue;
        }
        let half_x = sim.world_half_x;
        let half_y = sim.world_half_y;
        let size_x = sim.size_x();
        if let Some((target_dir, move_dir)) = observe_best(sim, oi) {
            // Apply the movement decision directly
            // move_dir is where the organism wants to move relative to the target
            let final_dir = apply_move_decision(target_dir, move_dir);
            
            // If the organism wants to rotate, handle rotation
            if let Some(turns) = dir_to_turns_opt(sim.organisms[oi].move_dir, final_dir) {
                if turns > 0 {
                    let _ = rotate_org(
                        &mut sim.organisms[oi],
                        turns,
                        &mut sim.occupied,
                        &mut sim.owner,
                        &mut sim.cell_kind,
                        oi as u32,
                        half_x,
                        half_y,
                        size_x,
                    );
                }
            }
            
            // Set move_dir toward the decided direction
            sim.organisms[oi].move_dir = final_dir;
            sim.organisms[oi].move_count = 0;
        }
    }
}

fn observe_best(sim: &crate::sim::Simulation, oi: usize) -> Option<((i32, i32), MoveDir)> {
    let org = &sim.organisms[oi];
    let mut best_dist = LOOK_RANGE + 1;
    let mut best: Option<((i32, i32), MoveDir)> = None;
    for ec in &org.genome.cells {
        if ec.kind != CellKind::Eye {
            continue;
        }
        let (dx, dy) = dir_vec(ec.dir);
        let sx = org.x + ec.dx;
        let sy = org.y + ec.dy;
        for step in 1..=LOOK_RANGE {
            let x = sx + dx * step;
            let y = sy + dy * step;
            if !sim.in_bounds(x, y) {
                break;
            }
            let i = sim.idx(x, y);
            let own = sim.owner[i];
            if own != NO_OWNER {
                if own == oi as u32 {
                    continue;
                }
                if step < best_dist {
                    let target_kind = CellKind::from_u8(sim.cell_kind[i]).unwrap_or(CellKind::Mouth);
                    let dec = org.brain.decision_for(target_kind);
                    best_dist = step;
                    best = Some(((dx, dy), dec));
                }
                break;
            } else if sim.food[i] {
                if step < best_dist {
                    let dec = org.brain.decision_for(CellKind::Food);
                    best_dist = step;
                    best = Some(((dx, dy), dec));
                }
                break;
            }
        }
    }
    best
}

fn apply_move_decision(target_dir: (i32, i32), decision: MoveDir) -> (i32, i32) {
    match decision {
        MoveDir::Up => target_dir,
        MoveDir::Right => (target_dir.1, -target_dir.0),   // 90° clockwise from target
        MoveDir::Down => (-target_dir.0, -target_dir.1),  // opposite (retreat)
        MoveDir::Left => (-target_dir.1, target_dir.0),   // 90° counter-clockwise
        MoveDir::None => (0, 0), // No movement
    }
}

fn dir_to_turns_opt(from: (i32, i32), to: (i32, i32)) -> Option<u64> {
    if from == (0, 0) || to == (0, 0) {
        return None;
    }
    let from_idx = match from { (0, 1) => 0, (1, 0) => 1, (0, -1) => 2, (-1, 0) => 3, _ => return None };
    let to_idx = match to { (0, 1) => 0, (1, 0) => 1, (0, -1) => 2, (-1, 0) => 3, _ => return None };
    Some(((to_idx + 4 - from_idx) % 4) as u64)
}
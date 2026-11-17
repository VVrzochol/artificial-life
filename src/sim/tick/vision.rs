use crate::sim::brain::Decision;
use crate::sim::cell::CellKind;
use crate::sim::helpers::*;

const LOOK_RANGE: i32 = 25;
const NO_OWNER: u32 = u32::MAX;

pub fn tick_vision(sim: &mut crate::sim::Simulation) {
    for oi in 0..sim.organisms.len() {
        let has_eyes = sim.organisms[oi].genome.has_eyes();
        if !has_eyes {
            continue;
        }
        let half_x = sim.world_half_x;
        let half_y = sim.world_half_y;
        let size_x = sim.size_x();
        if let Some((dir, decision)) = observe_best(sim, oi) {
            match decision {
                Decision::Chase => {
                    let turn = dir_to_turns(sim.organisms[oi].move_dir, dir);
                    if turn > 0 {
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
                    }
                    sim.organisms[oi].move_count = 0;
                }
                Decision::Retreat => {
                    let retreat_dir = opposite_dir(dir);
                    let turn = dir_to_turns(sim.organisms[oi].move_dir, retreat_dir);
                    if turn > 0 {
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
                    }
                    sim.organisms[oi].move_count = 0;
                }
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
                Decision::Neutral => {}
            }
        }
    }
}

fn observe_best(sim: &crate::sim::Simulation, oi: usize) -> Option<((i32, i32), Decision)> {
    let org = &sim.organisms[oi];
    let mut best_dist = LOOK_RANGE + 1;
    let mut best: Option<((i32, i32), Decision)> = None;
    for ec in &org.genome.cells {
        if ec.kind != CellKind::Eye {
            continue;
        }
        let abs_dir = rotate_dir(ec.dir, 0);
        let (dx, dy) = dir_vec(abs_dir);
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
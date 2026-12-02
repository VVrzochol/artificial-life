//! Brain virtual machine: `Brain` struct with instruction execution and sensing.

use crate::sim::cell::CellKind;
use crate::sim::helpers::{dir_vec, opposite_dir, NO_OWNER};
use crate::sim::rng::Rng;
use crate::sim::Simulation;
use crate::sim::brain::ops::{Action, Op, Program};

#[derive(Clone, Debug)]
pub struct Brain {
    pub program: Program,
    pub pc: usize,
    pub memory: [i32; 4],
    #[allow(dead_code)]
    pub flags: [bool; 4],
    pub last_sense_result: bool,
    pub energy: f32,
}

impl Brain {
    pub fn new() -> Self {
        let mut p = Program::new();
        // default starter program
        p.instructions[0] = Op::SenseFood;
        p.instructions[1] = Op::IfFood;
        p.instructions[2] = Op::AimAtFood;
        p.instructions[3] = Op::MoveForward;
        p.instructions[4] = Op::SenseEnemy;
        p.instructions[5] = Op::IfEnemy;
        p.instructions[6] = Op::Flee;
        Self {
            program: p,
            pc: 0,
            memory: [0; 4],
            flags: [false; 4],
            last_sense_result: false,
            energy: 100.0,
        }
    }

    pub fn random(rng: &mut Rng) -> Self {
        Self {
            program: Program::random(rng),
            pc: 0,
            memory: [0; 4],
            flags: [false; 4],
            last_sense_result: false,
            energy: 100.0,
        }
    }

    #[allow(dead_code)]
    pub fn reset(&mut self) {
        self.pc = 0;
        self.flags = [false; 4];
        self.last_sense_result = false;
    }

    #[allow(dead_code)]
    pub fn step(
        &mut self,
        sim: &Simulation,
        org: &crate::sim::organism::Organism,
    ) -> Option<Action> {
        if self.pc >= self.program.instructions.len() {
            self.pc = 0;
        }
        let op = self.program.instructions[self.pc];
        self.pc += 1;

        let (food_dir, enemy_dir, mouth_dir, wall_dir) = self.sense_all(sim, org);

        match op {
            Op::Nop => {}
            Op::MoveForward => return Some(Action::Move(1)),
            Op::MoveBackward => return Some(Action::Move(-1)),
            Op::TurnLeft => return Some(Action::Rotate(1)),
            Op::TurnRight => return Some(Action::Rotate(3)),
            Op::TurnAround => return Some(Action::Rotate(2)),
            Op::SenseFood => self.last_sense_result = food_dir.is_some(),
            Op::SenseEnemy => self.last_sense_result = enemy_dir.is_some(),
            Op::SenseMouth => self.last_sense_result = mouth_dir.is_some(),
            Op::SenseEmpty => self.last_sense_result = !food_dir.is_some() && !enemy_dir.is_some(),
            Op::SenseWall => self.last_sense_result = wall_dir.is_some(),
            Op::IfFood => {
                if !food_dir.is_some() {
                    self.pc = (self.pc + 1) % self.program.instructions.len();
                }
            }
            Op::IfEnemy => {
                if !enemy_dir.is_some() {
                    self.pc = (self.pc + 1) % self.program.instructions.len();
                }
            }
            Op::IfMouth => {
                if !mouth_dir.is_some() {
                    self.pc = (self.pc + 1) % self.program.instructions.len();
                }
            }
            Op::IfEmpty => {
                if food_dir.is_some() || enemy_dir.is_some() {
                    self.pc = (self.pc + 1) % self.program.instructions.len();
                }
            }
            Op::IfWall => {
                if !wall_dir.is_some() {
                    self.pc = (self.pc + 1) % self.program.instructions.len();
                }
            }
            Op::IfEnergyLow => {
                if org.energy > 30.0 {
                    self.pc = (self.pc + 1) % self.program.instructions.len();
                }
            }
            Op::IfCarryingFood => {
                if org.food_eaten == 0 {
                    self.pc = (self.pc + 1) % self.program.instructions.len();
                }
            }
            Op::Jump => {
                if self.pc < self.program.instructions.len() {
                    let offset = self.program.instructions[self.pc] as usize;
                    self.pc = (self.pc + offset) % self.program.instructions.len();
                }
            }
            Op::JumpBack => {
                self.pc = self.pc.saturating_sub(2).max(0);
            }
            Op::SetMem => {
                if self.pc < self.program.instructions.len() {
                    let idx = (self.program.instructions[self.pc] as usize) % 4;
                    self.memory[idx] = 1;
                    self.pc += 1;
                }
            }
            Op::GetMem => {
                if self.pc < self.program.instructions.len() {
                    let idx = (self.program.instructions[self.pc] as usize) % 4;
                    self.last_sense_result = self.memory[idx] != 0;
                    self.pc += 1;
                }
            }
            Op::IncMem => {
                if self.pc < self.program.instructions.len() {
                    let idx = (self.program.instructions[self.pc] as usize) % 4;
                    self.memory[idx] = self.memory[idx].saturating_add(1);
                    self.pc += 1;
                }
            }
            Op::DecMem => {
                if self.pc < self.program.instructions.len() {
                    let idx = (self.program.instructions[self.pc] as usize) % 4;
                    self.memory[idx] = self.memory[idx].saturating_sub(1);
                    self.pc += 1;
                }
            }
            Op::AimAtFood => {
                if let Some(dir) = food_dir {
                    return Some(Action::Aim(dir));
                }
            }
            Op::AimAtEnemy => {
                if let Some(dir) = enemy_dir {
                    return Some(Action::Aim(opposite_dir(dir)));
                }
            }
            Op::AimAtMouth => {
                if let Some(dir) = mouth_dir {
                    return Some(Action::Aim(dir));
                }
            }
            Op::AimAtWall => {
                if let Some(dir) = wall_dir {
                    return Some(Action::Aim(dir));
                }
            }
            _ => {}
        }
        None
    }

    #[allow(dead_code)]
    fn sense_all(
        &self,
        sim: &Simulation,
        org: &crate::sim::organism::Organism,
    ) -> (Option<(i32, i32)>, Option<(i32, i32)>, Option<(i32, i32)>, Option<(i32, i32)>) {
        let mut food_dir = None;
        let mut enemy_dir = None;
        let mut mouth_dir = None;
        let mut wall_dir = None;
        
        for ec in &org.genome.cells {
            if ec.kind != CellKind::Eye {
                continue;
            }
            let (dx, dy) = dir_vec(ec.dir);
            let sx = org.x + ec.dx;
            let sy = org.y + ec.dy;
            
            for step in 1..=25 {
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
                    if own != org.id as u32 && enemy_dir.is_none() {
                        enemy_dir = Some((dx, dy));
                    }
                } else if sim.food[i] && food_dir.is_none() {
                    food_dir = Some((dx, dy));
                } else if let Some(CellKind::Mouth) = CellKind::from_u8(sim.cell_kind[i]) {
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

    pub fn mutate(&mut self, rng: &mut Rng, _rate: f32) {
        self.program.mutate(rng);
    }

    #[allow(dead_code)]
    pub fn perturb(&mut self, rng: &mut Rng) {
        self.program.mutate(rng);
    }
}

impl Default for Brain {
    fn default() -> Self {
        Self::new()
    }
}

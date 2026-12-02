//! Brain operations: `Op` enum, `Program` struct, and `Action` enum.

use crate::sim::rng::Rng;

const MAX_INSTRUCTIONS: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Nop,
    // Movement
    MoveForward,
    MoveBackward,
    TurnLeft,
    TurnRight,
    TurnAround,
    Wait,
    // Sensing
    SenseFood,
    SenseEnemy,
    SenseMouth,
    SenseEmpty,
    SenseDistance,
    SenseWall,
    // Flow control
    IfFood,
    IfEnemy,
    IfMouth,
    IfEmpty,
    IfEnergyLow,
    IfEnergyHigh,
    IfCarryingFood,
    IfNearEdge,
    IfAlone,
    IfWall,
    Jump,
    JumpBack,
    // Memory/State
    SetMem,
    GetMem,
    IncMem,
    DecMem,
    StoreFoodDir,
    RecallFoodDir,
    // Aiming
    AimAtFood,
    AimAtEnemy,
    AimAtMouth,
    AimAtWall,
    // Advanced actions
    Flee,
    ChaseFood,
    ChaseEnemy,
    TurnTowardFood,
    TurnTowardEnemy,
    TurnTowardWall,
    FleeWall,
}

impl Op {
    pub fn random(rng: &mut Rng) -> Self {
        match rng.next_u64() % 43 {
            0 => Op::Nop,
            1 => Op::MoveForward,
            2 => Op::MoveBackward,
            3 => Op::TurnLeft,
            4 => Op::TurnRight,
            5 => Op::TurnAround,
            6 => Op::Wait,
            7 => Op::SenseFood,
            8 => Op::SenseEnemy,
            9 => Op::SenseMouth,
            10 => Op::SenseEmpty,
            11 => Op::SenseDistance,
            12 => Op::SenseWall,
            13 => Op::IfFood,
            14 => Op::IfEnemy,
            15 => Op::IfMouth,
            16 => Op::IfEmpty,
            17 => Op::IfEnergyLow,
            18 => Op::IfEnergyHigh,
            19 => Op::IfCarryingFood,
            20 => Op::IfNearEdge,
            21 => Op::IfAlone,
            22 => Op::IfWall,
            23 => Op::Jump,
            24 => Op::JumpBack,
            25 => Op::SetMem,
            26 => Op::GetMem,
            27 => Op::IncMem,
            28 => Op::DecMem,
            29 => Op::StoreFoodDir,
            30 => Op::RecallFoodDir,
            31 => Op::AimAtFood,
            32 => Op::AimAtEnemy,
            33 => Op::AimAtMouth,
            34 => Op::AimAtWall,
            35 => Op::Flee,
            36 => Op::ChaseFood,
            37 => Op::ChaseEnemy,
            38 => Op::TurnTowardFood,
            39 => Op::TurnTowardEnemy,
            40 => Op::TurnTowardWall,
            41 => Op::FleeWall,
            42 => Op::Wait,
            _ => Op::Nop,
        }
    }

    pub fn mutate(&self, rng: &mut Rng) -> Self {
        if rng.next_f32() < 0.6 {
            return Self::random(rng);
        }
        *self
    }
}

#[derive(Clone, Debug)]
pub struct Program {
    pub instructions: Vec<Op>,
}

impl Program {
    pub fn new() -> Self {
        Self {
            instructions: vec![Op::Nop; MAX_INSTRUCTIONS],
        }
    }

    pub fn random(rng: &mut Rng) -> Self {
        let len = 4 + (rng.next_u64() % 16) as usize;
        let mut instructions = Vec::with_capacity(MAX_INSTRUCTIONS);
        for _ in 0..len {
            instructions.push(Op::random(rng));
        }
        while instructions.len() < MAX_INSTRUCTIONS {
            instructions.push(Op::Nop);
        }
        Self { instructions }
    }

    pub fn mutate(&mut self, rng: &mut Rng) {
        if rng.next_f32() < 0.6 && !self.instructions.is_empty() {
            let i = (rng.next_u64() as usize) % self.instructions.len();
            self.instructions[i] = self.instructions[i].mutate(rng);
        }
        if rng.next_f32() < 0.5 && self.instructions.len() < MAX_INSTRUCTIONS {
            let i = (rng.next_u64() as usize) % (self.instructions.len() + 1);
            self.instructions.insert(i, Op::random(rng));
            if self.instructions.len() > MAX_INSTRUCTIONS {
                self.instructions.pop();
            }
        }
        if rng.next_f32() < 0.3 && self.instructions.len() > 4 {
            let i = (rng.next_u64() as usize) % self.instructions.len();
            let j = (rng.next_u64() as usize) % self.instructions.len();
            self.instructions.swap(i, j);
        }
        if rng.next_f32() < 0.3 && self.instructions.len() > 4 {
            let i = (rng.next_u64() as usize) % self.instructions.len();
            self.instructions.remove(i);
            self.instructions.push(Op::Nop);
        }
    }
    #[allow(dead_code)]
    pub fn crossover(&self, other: &Self, rng: &mut Rng) -> Self {
        let mut child = Self::new();
        let len = self.instructions.len().min(other.instructions.len());
        let split = (rng.next_u64() as usize) % (len + 1);
        for i in 0..MAX_INSTRUCTIONS {
            if i < split {
                child.instructions[i] = self.instructions[i];
            } else {
                child.instructions[i] = other.instructions[i];
            }
        }
        child
    }
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub enum Action {
    Move(i32),      // 1 = forward, -1 = backward
    Rotate(u64),    // 1=left, 2=around, 3=right
    Aim((i32, i32)), // set move_dir to this direction
}

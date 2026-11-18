use crate::sim::cell::CellKind;
use crate::sim::rng::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveDir {
    Up = 0,
    Right = 1,
    Down = 2,
    Left = 3,
    None = 4,
}

impl MoveDir {
    #[allow(dead_code)]
    pub fn random(rng: &mut Rng) -> Self {
        match rng.next_u64() % 5 {
            0 => MoveDir::Up,
            1 => MoveDir::Right,
            2 => MoveDir::Down,
            3 => MoveDir::Left,
            _ => MoveDir::None,
        }
    }

    pub fn mutate_small(&self, rng: &mut Rng) -> Self {
        let options = [
            MoveDir::Up,
            MoveDir::Right,
            MoveDir::Down,
            MoveDir::Left,
            MoveDir::None,
        ];
        let idx = options.iter().position(|&d| d == *self).unwrap_or(4);
        let new_idx = match rng.next_u64() % 3 {
            0 => (idx + 4) % 5,
            1 => idx,
            _ => (idx + 1) % 5,
        };
        options[new_idx]
    }

    #[allow(dead_code)]
    pub fn to_dir_vec(self) -> Option<(i32, i32)> {
        match self {
            MoveDir::Up => Some((0, 1)),
            MoveDir::Right => Some((1, 0)),
            MoveDir::Down => Some((0, -1)),
            MoveDir::Left => Some((-1, 0)),
            MoveDir::None => None,
        }
    }

    #[allow(dead_code)]
    pub fn opposite(self) -> Self {
        match self {
            MoveDir::Up => MoveDir::Down,
            MoveDir::Right => MoveDir::Left,
            MoveDir::Down => MoveDir::Up,
            MoveDir::Left => MoveDir::Right,
            MoveDir::None => MoveDir::None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Brain {
    pub decide_food: MoveDir,
    pub decide_mouth: MoveDir,
    pub decide_producer: MoveDir,
    pub decide_mover: MoveDir,
    pub decide_killer: MoveDir,
    pub decide_armor: MoveDir,
    pub decide_eye: MoveDir,
    pub decide_rotate: MoveDir,
}

impl Brain {
    pub fn new() -> Self {
        Self {
            decide_food: MoveDir::Up,      // Will evolve
            decide_mouth: MoveDir::None,
            decide_producer: MoveDir::None,
            decide_mover: MoveDir::None,
            decide_killer: MoveDir::None,
            decide_armor: MoveDir::None,
            decide_eye: MoveDir::None,
            decide_rotate: MoveDir::None,
        }
    }

    pub fn decision_for(&self, kind: CellKind) -> MoveDir {
        match kind {
            CellKind::Food => self.decide_food,
            CellKind::Mouth => self.decide_mouth,
            CellKind::Producer => self.decide_producer,
            CellKind::Mover => self.decide_mover,
            CellKind::Killer => self.decide_killer,
            CellKind::Armor => self.decide_armor,
            CellKind::Eye => self.decide_eye,
        }
    }

    pub fn decision_for_rotate(&self) -> MoveDir {
        self.decide_rotate
    }

    pub fn set_decision(&mut self, kind: CellKind, decision: MoveDir) {
        match kind {
            CellKind::Food => self.decide_food = decision,
            CellKind::Mouth => self.decide_mouth = decision,
            CellKind::Producer => self.decide_producer = decision,
            CellKind::Mover => self.decide_mover = decision,
            CellKind::Killer => self.decide_killer = decision,
            CellKind::Armor => self.decide_armor = decision,
            CellKind::Eye => self.decide_eye = decision,
        }
    }
    
    pub fn mutate(&mut self, rng: &mut Rng) {
        let kinds = [
            CellKind::Food,
            CellKind::Mouth,
            CellKind::Producer,
            CellKind::Mover,
            CellKind::Killer,
            CellKind::Armor,
            CellKind::Eye,
        ];
        let k = kinds[(rng.next_u64() as usize) % kinds.len()];
        let current = self.decision_for(k);
        self.set_decision(k, current.mutate_small(rng));
        
        if rng.next_f32() < 0.3 {
            self.decide_rotate = self.decide_rotate.mutate_small(rng);
        }
    }

    pub fn perturb(&mut self, rng: &mut Rng) {
        self.decide_mouth = self.decide_mouth.mutate_small(rng);
        self.decide_producer = self.decide_producer.mutate_small(rng);
        self.decide_mover = self.decide_mover.mutate_small(rng);
        self.decide_killer = self.decide_killer.mutate_small(rng);
        self.decide_armor = self.decide_armor.mutate_small(rng);
        self.decide_eye = self.decide_eye.mutate_small(rng);
        self.decide_rotate = self.decide_rotate.mutate_small(rng);
    }
}

impl Default for Brain {
    fn default() -> Self {
        Self::new()
    }
}
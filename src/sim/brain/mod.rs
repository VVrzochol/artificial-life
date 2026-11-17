use crate::sim::cell::CellKind;
use crate::sim::rng::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Neutral,
    Retreat,
    Chase,
    RotateLeft,
    RotateRight,
}

impl Decision {
    // Small mutation: shift to adjacent decision in this ordering
    pub fn mutate_small(&self, rng: &mut Rng) -> Self {
        let options = [
            Decision::Neutral,
            Decision::Retreat,
            Decision::Chase,
            Decision::RotateLeft,
            Decision::RotateRight,
        ];
        let idx = options.iter().position(|&d| d == *self).unwrap_or(0);
        let new_idx = match rng.next_u64() % 3 {
            0 => (idx + 4) % 5, // previous
            1 => idx,           // same (no change)
            _ => (idx + 1) % 5, // next
        };
        options[new_idx]
    }
}

#[derive(Clone, Debug)]
pub struct Brain {
    pub decide_food: Decision,
    pub decide_mouth: Decision,
    pub decide_producer: Decision,
    pub decide_mover: Decision,
    pub decide_killer: Decision,
    pub decide_armor: Decision,
    pub decide_eye: Decision,
    pub decide_rotate: Decision,
}

impl Brain {
    pub fn new() -> Self {
        Self {
            decide_food: Decision::Chase,
            decide_mouth: Decision::Neutral,
            decide_producer: Decision::Neutral,
            decide_mover: Decision::Neutral,
            decide_killer: Decision::Retreat,
            decide_armor: Decision::Neutral,
            decide_eye: Decision::Neutral,
            decide_rotate: Decision::Neutral,
        }
    }

    pub fn decision_for(&self, kind: CellKind) -> Decision {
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

    pub fn decision_for_rotate(&self) -> Decision {
        self.decide_rotate
    }

    pub fn set_decision(&mut self, kind: CellKind, decision: Decision) {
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
        
        // Also mutate rotation decision with small step
        if rng.next_f32() < 0.3 {
            self.decide_rotate = self.decide_rotate.mutate_small(rng);
        }
    }

    // Slightly perturb decisions instead of completely randomizing
    // This preserves evolutionary progress when genome mutates
    pub fn perturb(&mut self, rng: &mut Rng) {
        self.decide_mouth = self.decide_mouth.mutate_small(rng);
        self.decide_producer = self.decide_producer.mutate_small(rng);
        self.decide_mover = self.decide_mover.mutate_small(rng);
        self.decide_killer = self.decide_killer.mutate_small(rng);
        self.decide_armor = self.decide_armor.mutate_small(rng);
        self.decide_eye = self.decide_eye.mutate_small(rng);
        self.decide_rotate = self.decide_rotate.mutate_small(rng);
        // Keep food as Chase (essential for survival)
    }
}

impl Default for Brain {
    fn default() -> Self {
        Self::new()
    }
}
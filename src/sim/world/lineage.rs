//! Lineage-related methods on Simulation: ancestor bodies storage.

use std::collections::HashMap;

use crate::sim::cell::BodyCell;

#[allow(dead_code)]
impl crate::sim::Simulation {
    pub fn ancestor_bodies(&self) -> &HashMap<u64, Vec<BodyCell>> {
        &self.ancestor_bodies
    }

    pub fn ancestor_bodies_mut(&mut self) -> &mut HashMap<u64, Vec<BodyCell>> {
        &mut self.ancestor_bodies
    }
}

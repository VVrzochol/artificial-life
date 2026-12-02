//! Species-related methods on Simulation: species bodies, parent relationships,
//! hash-to-id mapping. Species identity derives from genome cell layout (not brain).

use std::collections::HashMap;

use crate::sim::cell::BodyCell;

#[allow(dead_code)]
impl crate::sim::Simulation {
    pub fn species_bodies(&self) -> &HashMap<u64, Vec<BodyCell>> {
        &self.species_bodies
    }

    pub fn species_parent(&self) -> &HashMap<u64, Option<u64>> {
        &self.species_parent
    }

    pub fn next_species_id(&self) -> u64 {
        self.next_species_id
    }

    /// Register a species hash, returning its id. Creates a new id if unseen.
    pub fn register_species(&mut self, species_hash: u64, cells: &[BodyCell]) -> u64 {
        let species_id = *self
            .species_hash_to_id
            .entry(species_hash)
            .or_insert_with(|| {
                let sid = self.next_species_id;
                self.next_species_id += 1;
                sid
            });

        self.species_bodies
            .entry(species_id)
            .or_insert_with(|| cells.to_vec());

        species_id
    }

    pub fn set_species_parent(&mut self, species_id: u64, parent: Option<u64>) {
        self.species_parent.insert(species_id, parent);
    }
}

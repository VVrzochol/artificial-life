//! Organism spawning: create new organisms with genome, brain, and species assignment.

use crate::sim::brain::Brain;
use crate::sim::cell::BodyCell;
use crate::sim::genome::Genome;
use crate::sim::Simulation;

impl Simulation {
    pub fn spawn_organism(
        &mut self,
        cells: Vec<BodyCell>,
        x: i32,
        y: i32,
        energy: f32,
    ) -> Option<u64> {
        if self.organisms.len() >= self.max_organisms {
            return None;
        }

        let genome = Genome { cells };
        let has_eyes = genome.has_eyes();
        let has_mover = genome.has_mover();
        let brain = if has_eyes && has_mover {
            Brain::random(&mut self.rng)
        } else {
            Brain::new()
        };

        let id = self.next_id;
        self.next_id += 1;

        let species_hash = genome.species_hash();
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
            .or_insert_with(|| genome.cells.clone());

        self.species_parent.insert(species_id, None);

        self.organisms.push(crate::sim::organism::Organism {
            id,
            parent_id: None,
            lineage: vec![],
            x,
            y,
            energy,
            age: 0,
            food_eaten: 0,
            total_food_eaten: 0,
            times_reproduced: 0,
            damage: 0,
            genome,
            brain,
            move_dir: (0, 1),
            move_count: 0,
            move_range: 4,
            species_id,
            species_parent: None,
        });

        Some(id)
    }
}

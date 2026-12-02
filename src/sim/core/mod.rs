//! Core simulation: `Simulation` struct, constructor, tick loop, reset, clear.
//! Submodules: `spawn` (organism spawning).

pub mod spawn;

use std::collections::HashMap;

use crate::sim::brain::Brain;
use crate::sim::cell::BodyCell;
use crate::sim::genome::Genome;
use crate::sim::helpers::{DEFAULT_WORLD_HALF_X, DEFAULT_WORLD_HALF_Y};
use crate::sim::organism::Organism;
use crate::sim::rng::Rng;
use crate::sim::tick;

pub struct Simulation {
    pub organisms: Vec<Organism>,
    pub food: Vec<bool>,
    pub food_count: usize,
    pub walls: Vec<bool>,
    pub occupied: Vec<bool>,
    pub owner: Vec<u32>,
    pub cell_kind: Vec<u8>,
    pub damage_buf: Vec<u32>,
    pub survivors: Vec<Organism>,
    pub offspring: Vec<Organism>,
    pub rng: Rng,
    pub next_id: u64,
    pub step: u64,
    pub paused: bool,
    pub production_chance: f32,
    pub lifespan_multiplier: f32,
    pub max_organisms: usize,
    pub mutation_rate: f32,
    pub energy_cost: f32,
    pub world_half_x: i32,
    pub world_half_y: i32,
    #[allow(dead_code)]
    pub ancestor_bodies: HashMap<u64, Vec<BodyCell>>,
    pub next_species_id: u64,
    pub species_bodies: HashMap<u64, Vec<BodyCell>>,
    pub species_parent: HashMap<u64, Option<u64>>,
    pub species_hash_to_id: HashMap<u64, u64>,
    pub multiple_mutations: bool,
}

impl Simulation {
    pub fn new() -> Self {
        Self::with_size(DEFAULT_WORLD_HALF_X, DEFAULT_WORLD_HALF_Y)
    }

    fn with_size(half_x: i32, half_y: i32) -> Self {
        let size_x = (half_x as usize) * 2;
        let size_y = (half_y as usize) * 2;
        let cells = size_x * size_y;
        let starter_genome = Genome::starter();
        let starter_hash = starter_genome.species_hash();
        let starter_cells = starter_genome.cells.clone();
        let has_eyes = starter_genome.has_eyes();
        let has_mover = starter_genome.has_mover();
        let brain = if has_eyes && has_mover {
            Brain::random(&mut Rng::new(42))
        } else {
            Brain::new()
        };
        let organisms = vec![Organism {
            id: 0,
            parent_id: None,
            lineage: vec![],
            x: 0,
            y: 0,
            energy: 100.0,
            age: 0,
            food_eaten: 0,
            total_food_eaten: 0,
            times_reproduced: 0,
            damage: 0,
            genome: starter_genome,
            brain,
            move_dir: (0, 1),
            move_count: 0,
            move_range: 4,
            species_id: 0,
            species_parent: None,
        }];
        let mut species_hash_to_id = HashMap::new();
        species_hash_to_id.insert(starter_hash, 0);
        let mut species_bodies = HashMap::new();
        species_bodies.insert(0, starter_cells);
        Self {
            organisms,
            food: vec![false; cells],
            walls: vec![false; cells],
            food_count: 0,
            occupied: vec![false; cells],
            owner: vec![0; cells],
            cell_kind: vec![u8::MAX; cells],
            damage_buf: Vec::new(),
            survivors: Vec::with_capacity(1024),
            offspring: Vec::with_capacity(256),
            rng: Rng::new(42),
            next_id: 1,
            step: 0,
            paused: false,
            production_chance: 0.05,
            lifespan_multiplier: 50.0,
            max_organisms: 600,
            mutation_rate: 0.05,
            energy_cost: 0.3,
            world_half_x: half_x,
            world_half_y: half_y,
            ancestor_bodies: HashMap::new(),
            next_species_id: 1,
            species_bodies,
            species_parent: HashMap::new(),
            species_hash_to_id,
            multiple_mutations: false,
        }
    }

    pub fn organisms(&self) -> &[Organism] {
        &self.organisms
    }

    #[allow(dead_code)]
    pub fn organisms_mut(&mut self) -> &mut Vec<Organism> {
        &mut self.organisms
    }

    pub fn reset(&mut self) {
        let production_chance = self.production_chance;
        let lifespan_multiplier = self.lifespan_multiplier;
        let max_organisms = self.max_organisms;
        let mutation_rate = self.mutation_rate;
        let multiple_mutations = self.multiple_mutations;
        let half_x = self.world_half_x;
        let half_y = self.world_half_y;
        *self = Self::with_size(half_x, half_y);
        self.production_chance = production_chance;
        self.lifespan_multiplier = lifespan_multiplier;
        self.max_organisms = max_organisms;
        self.mutation_rate = mutation_rate;
        self.multiple_mutations = multiple_mutations;
        self.paused = true;
    }

    pub fn clear(&mut self) {
        let production_chance = self.production_chance;
        let lifespan_multiplier = self.lifespan_multiplier;
        let max_organisms = self.max_organisms;
        let mutation_rate = self.mutation_rate;
        let multiple_mutations = self.multiple_mutations;
        let half_x = self.world_half_x;
        let half_y = self.world_half_y;
        *self = Self::with_size(half_x, half_y);
        self.production_chance = production_chance;
        self.lifespan_multiplier = lifespan_multiplier;
        self.max_organisms = max_organisms;
        self.mutation_rate = mutation_rate;
        self.multiple_mutations = multiple_mutations;
        self.paused = true;
        // Clear all organisms and food
        self.organisms.clear();
        self.food.fill(false);
        self.food_count = 0;
        self.occupied.fill(false);
        self.owner.fill(u32::MAX);
        self.cell_kind.fill(u8::MAX);
        self.step = 0;
        self.next_id = 0;
    }

    pub fn resize_world(&mut self, half_x: i32, half_y: i32) {
        tick::world::resize_world(self, half_x, half_y);
    }

    pub fn tick(&mut self) {
        self.step += 1;

        // Age organisms; dead ones become food.
        tick::aging::tick_aging(self);

        self.rebuild_maps();

        // Mouths eat adjacent (4-dir) food.
        tick::eating::tick_eating(self);

        // Eyes observe and brain decides rotation direction (for organisms with eyes).
        tick::vision::tick_vision(self);

        // Rebuild after vision rotations so movement uses correct positions.
        self.rebuild_maps();

        // Movement for movers (works with or without eyes).
        tick::movement::tick_movement(self);

        self.rebuild_maps();

        // Killers harm adjacent organisms.
        tick::combat::tick_combat(self);

        // Reproduction with mutation.
        tick::reproduction::tick_reproduction(self);

        self.rebuild_maps();

        // Producers spawn food if organism has no mover.
        tick::spawning::tick_spawning(self);
    }
}

//! Pure simulation core (no Bevy dependencies).

use std::collections::HashMap;

use self::helpers::{DEFAULT_WORLD_HALF_X, DEFAULT_WORLD_HALF_Y, NO_KIND, NO_OWNER};

pub mod brain;
pub mod cell;
pub mod genome;
pub mod organism;
pub mod rng;

pub mod helpers;
pub mod tick;

pub use brain::Brain;
pub use cell::{BodyCell, CellKind};
pub use genome::Genome;
pub use organism::Organism;
pub use rng::Rng;


    pub struct Simulation {
    organisms: Vec<Organism>,
    food: Vec<bool>,
    food_count: usize,
    walls: Vec<bool>,
    occupied: Vec<bool>,
    owner: Vec<u32>,
    cell_kind: Vec<u8>,
    damage_buf: Vec<u32>,
    survivors: Vec<Organism>,
    offspring: Vec<Organism>,
    rng: Rng,
    next_id: u64,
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
            owner: vec![NO_OWNER; cells],
            cell_kind: vec![NO_KIND; cells],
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

    #[inline]
    pub fn size_x(&self) -> usize { (self.world_half_x as usize) * 2 }
    #[inline]
    pub fn idx(&self, x: i32, y: i32) -> usize { (y + self.world_half_y) as usize * self.size_x() + (x + self.world_half_x) as usize }
    #[inline]
    fn in_bounds(&self, x: i32, y: i32) -> bool { x >= -self.world_half_x && x < self.world_half_x && y >= -self.world_half_y && y < self.world_half_y }

    pub fn organisms(&self) -> &[Organism] {
        &self.organisms
    }
    
    #[allow(dead_code)]
    pub fn organisms_mut(&mut self) -> &mut Vec<Organism> {
        &mut self.organisms
    }

    #[allow(dead_code)]
    pub fn ancestor_bodies(&self) -> &HashMap<u64, Vec<BodyCell>> {
        &self.ancestor_bodies
    }

    #[allow(dead_code)]
    pub fn ancestor_bodies_mut(&mut self) -> &mut HashMap<u64, Vec<BodyCell>> {
        &mut self.ancestor_bodies
    }

    pub fn species_bodies(&self) -> &HashMap<u64, Vec<BodyCell>> {
        &self.species_bodies
    }

    pub fn species_parent(&self) -> &HashMap<u64, Option<u64>> {
        &self.species_parent
    }

    #[allow(dead_code)]
    pub fn next_species_id(&self) -> u64 {
        self.next_species_id
    }

    pub fn food_count(&self) -> usize {
        self.food_count
    }

    pub fn walls(&self) -> &[bool] {
        &self.walls
    }

    pub fn food_cells(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        let size_x = self.size_x();
        let half_x = self.world_half_x;
        let half_y = self.world_half_y;
        self.food.iter().enumerate().filter_map(move |(i, &has)| {
            if has {
                let x = (i % size_x) as i32 - half_x;
                let y = (i / size_x) as i32 - half_y;
                Some((x, y))
            } else {
                None
            }
        })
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
        self.owner.fill(NO_OWNER);
        self.cell_kind.fill(NO_KIND);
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

    pub fn rebuild_maps(&mut self) {
        self.occupied.fill(false);
        self.owner.fill(NO_OWNER);
        self.cell_kind.fill(NO_KIND);
        // Restore walls first so organisms can't overwrite them
        for i in 0..self.walls.len() {
            if self.walls[i] {
                self.occupied[i] = true;
                self.owner[i] = NO_OWNER;
                self.cell_kind[i] = CellKind::Wall as u8;
            }
        }
        for (oi, org) in self.organisms.iter().enumerate() {
            for cell in &org.genome.cells {
                let x = org.x + cell.dx;
                let y = org.y + cell.dy;
                if self.in_bounds(x, y) {
                    let i = self.idx(x, y);
                    if self.occupied[i] && !self.walls[i] {
                        let existing_owner = self.owner[i];
                        let existing_kind = CellKind::from_u8(self.cell_kind[i]).unwrap_or(CellKind::Mouth);
                        let new_kind = cell.kind;
                        eprintln!(
                            "OVERLAP at ({}, {}): org {:?} {:?} vs org {:?} {:?}",
                            x, y, existing_owner, existing_kind, oi, new_kind
                        );
                    }
                    if !self.walls[i] {
                        self.occupied[i] = true;
                        self.owner[i] = oi as u32;
                        self.cell_kind[i] = cell.kind as u8;
                    }
                }
            }
        }
    }
    
    #[allow(dead_code)]
    pub fn food_mut(&mut self) -> &mut Vec<bool> {
        &mut self.food
    }
    
    #[allow(dead_code)]
    pub fn food_count_mut(&mut self) -> &mut usize {
        &mut self.food_count
    }

    pub fn place_food(&mut self, x: i32, y: i32) {
        if !self.in_bounds(x, y) { return; }
        let i = self.idx(x, y);
        if self.walls[i] || self.occupied[i] { return; }
        if !self.food[i] {
            self.food[i] = true;
            self.food_count += 1;
        }
    }

    pub fn place_wall(&mut self, x: i32, y: i32) {
        if !self.in_bounds(x, y) { return; }
        let i = self.idx(x, y);
        if self.food[i] || self.occupied[i] { return; }
        self.walls[i] = true;
    }

    pub fn remove_wall(&mut self, x: i32, y: i32) {
        if !self.in_bounds(x, y) { return; }
        let i = self.idx(x, y);
        self.walls[i] = false;
    }

    pub fn kill_at(&mut self, x: i32, y: i32) {
        if !self.in_bounds(x, y) { return; }
        let i = self.idx(x, y);
        let owner = self.owner[i];
        if owner == NO_OWNER { return; }
        let oi = owner as usize;
        if oi >= self.organisms.len() { return; }
        // Instantly turn into food
        let org = &self.organisms[oi];
        for cell in &org.genome.cells {
            let cx = org.x + cell.dx;
            let cy = org.y + cell.dy;
            if self.in_bounds(cx, cy) {
                let ci = self.idx(cx, cy);
                if !self.food[ci] && !self.walls[ci] {
                    self.food[ci] = true;
                    self.food_count += 1;
                }
            }
        }
        // Remove organism immediately
        self.organisms.remove(oi);
        // Rebuild maps to clear stale occupied/owner/cell_kind
        self.rebuild_maps();
    }

    pub fn erase_at(&mut self, x: i32, y: i32) {
        if !self.in_bounds(x, y) { return; }
        let i = self.idx(x, y);
        // Remove food
        if self.food[i] {
            self.food[i] = false;
            self.food_count = self.food_count.saturating_sub(1);
        }
        // Remove wall
        self.walls[i] = false;
        // Kill any organism at this cell
        let owner = self.owner[i];
        if owner != NO_OWNER {
            let oi = owner as usize;
            if oi < self.organisms.len() {
                self.organisms[oi].energy = 0.0;
            }
        }
    }
}
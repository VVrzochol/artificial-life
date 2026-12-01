use crate::sim::brain::Brain;
use crate::sim::genome::Genome;

#[derive(Clone, Debug)]
pub struct Organism {
    #[allow(dead_code)]
    pub id: u64,
    pub parent_id: Option<u64>,
    pub lineage: Vec<u64>,
    pub x: i32,
    pub y: i32,
    pub energy: f32,
    pub age: u32,
    pub food_eaten: u32,
    pub total_food_eaten: u32,
    pub times_reproduced: u32,
    pub damage: u32,
    pub genome: Genome,
    pub brain: Brain,
    pub move_dir: (i32, i32),
    pub move_count: u32,
    pub move_range: u32,
    pub species_id: u64,
    pub species_parent: Option<u64>,
}
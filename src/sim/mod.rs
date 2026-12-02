//! Pure simulation core (no Bevy dependencies).

pub mod brain;
pub mod cell;
pub mod core;
pub mod genome;
pub mod helpers;
pub mod organism;
pub mod rng;
pub mod tick;
pub mod world;

pub use brain::Brain;
pub use cell::{BodyCell, CellKind};
pub use core::Simulation;
pub use genome::Genome;
pub use organism::Organism;
pub use rng::Rng;

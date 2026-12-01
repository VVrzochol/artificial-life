use bevy::prelude::*;

use crate::sim::Simulation;

#[derive(Resource, Default)]
pub struct FocusedInput {
    pub kind: Option<InputKind>,
    pub buffer: String,
    pub original: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InputKind {
    Production,
    Lifespan,
    MaxOrganisms,
    Mutation,
    EnergyCost,
    WorldSizeX,
    WorldSizeY,
    Tps,
}

pub fn apply_text_value(kind: InputKind, text: &str, sim: &mut Simulation) {
    match kind {
        InputKind::Production => {
            if let Ok(v) = text.parse::<f32>() {
                sim.production_chance = (v / 100.0).clamp(0.0, 1.0);
            }
        }
        InputKind::Lifespan => {
            if let Ok(v) = text.parse::<f32>() {
                sim.lifespan_multiplier = v.clamp(10.0, 1000.0);
            }
        }
        InputKind::MaxOrganisms => {
            if let Ok(v) = text.parse::<usize>() {
                sim.max_organisms = v.clamp(1, 5000);
            }
        }
        InputKind::Mutation => {
            if let Ok(v) = text.parse::<f32>() {
                sim.mutation_rate = (v / 100.0).clamp(0.0, 1.0);
            }
        }
        InputKind::EnergyCost => {
            if let Ok(v) = text.parse::<f32>() {
                sim.energy_cost = v.clamp(0.0, 5.0);
            }
        }
        InputKind::WorldSizeX => {
            if let Ok(v) = text.parse::<i32>() {
                sim.resize_world((v / 2).clamp(10, 500), sim.world_half_y);
            }
        }
        InputKind::WorldSizeY => {
            if let Ok(v) = text.parse::<i32>() {
                sim.resize_world(sim.world_half_x, (v / 2).clamp(10, 500));
            }
        }
        InputKind::Tps => {}
    }
}
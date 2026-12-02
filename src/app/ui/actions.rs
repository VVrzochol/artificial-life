use bevy::prelude::*;

use crate::sim::Simulation;

#[derive(Component, Clone, Copy, PartialEq)]
pub enum UiAction {
    TogglePause,
    Reset,
    Clear,
    ProdDown,
    ProdUp,
    LifeDown,
    LifeUp,
    MaxDown,
    MaxUp,
    MutDown,
    MutUp,
    EnergyCostDown,
    EnergyCostUp,
    WorldSizeXDown,
    WorldSizeXUp,
    WorldSizeYDown,
    WorldSizeYUp,
    ToggleMultiMut,
    Step,
    ShowGrid,
}

pub fn apply_action(action: UiAction, sim: &mut Simulation) {
    match action {
        UiAction::TogglePause => sim.paused = !sim.paused,
        UiAction::Reset => sim.reset(),
        UiAction::Clear => sim.clear(),
        UiAction::ProdDown => sim.production_chance = (sim.production_chance - 0.01).max(0.0),
        UiAction::ProdUp => sim.production_chance = (sim.production_chance + 0.01).min(1.0),
        UiAction::LifeDown => sim.lifespan_multiplier = (sim.lifespan_multiplier - 10.0).max(10.0),
        UiAction::LifeUp => sim.lifespan_multiplier = (sim.lifespan_multiplier + 10.0).min(1000.0),
        UiAction::MaxDown => sim.max_organisms = sim.max_organisms.saturating_sub(50).max(1),
        UiAction::MaxUp => sim.max_organisms = (sim.max_organisms + 50).min(5000),
        UiAction::MutDown => sim.mutation_rate = (sim.mutation_rate - 0.01).max(0.0),
        UiAction::MutUp => sim.mutation_rate = (sim.mutation_rate + 0.01).min(1.0),
        UiAction::EnergyCostDown => sim.energy_cost = (sim.energy_cost - 0.05).max(0.0),
        UiAction::EnergyCostUp => sim.energy_cost = (sim.energy_cost + 0.05).min(5.0),
        UiAction::WorldSizeXDown => sim.resize_world((sim.world_half_x - 5).max(10), sim.world_half_y),
        UiAction::WorldSizeXUp => sim.resize_world((sim.world_half_x + 5).min(500), sim.world_half_y),
        UiAction::WorldSizeYDown => sim.resize_world(sim.world_half_x, (sim.world_half_y - 5).max(10)),
        UiAction::WorldSizeYUp => sim.resize_world(sim.world_half_x, (sim.world_half_y + 5).min(500)),
        UiAction::ToggleMultiMut => sim.multiple_mutations = !sim.multiple_mutations,
        UiAction::Step => sim.tick(),
        UiAction::ShowGrid => {}
    }
}
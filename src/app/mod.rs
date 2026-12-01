//! Bevy application, rendering, and input integration.
//! Simulation rules live in `sim` and must not depend on Bevy.

mod camera;
mod draw;
mod grid;
mod inspect;
mod organisms;
mod ui;

use bevy::prelude::*;

use crate::sim::Simulation;

#[derive(Resource)]
pub struct SimWorld(pub Simulation);

pub fn run() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.08, 0.09, 0.1)))
        .insert_resource(SimWorld(Simulation::new()))
        .init_resource::<organisms::RenderPool>()
        .init_resource::<organisms::PupilPool>()
        .init_resource::<inspect::SelectedOrganism>()
        .init_resource::<inspect::OutlineEntities>()
        .init_resource::<inspect::InspectorChildren>()
        .init_resource::<inspect::InspectorLastId>()
        .init_resource::<inspect::InspectorStatsText>()
        .init_resource::<inspect::InspectorBrainTexts>()
        .init_resource::<draw::DrawState>()
        .insert_resource(Time::<Fixed>::from_seconds(0.01))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Artificial Life Simulation".to_string(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, (camera::setup, ui::setup, inspect::setup_inspect, draw::setup_brush_cursor))
        .add_systems(FixedUpdate, step_sim)
        .add_systems(
            Update,
            (
                camera::zoom,
                camera::pan,
                ui::interact,
                inspect::handle_click,
                draw::handle_draw,
                draw::reset_last_painted,
                grid::draw,
                organisms::draw,
                inspect::draw_outline,
                inspect::update_inspector_window,
                ui::update_text,
            ),
        )
        .run();
}

fn step_sim(mut sim: ResMut<SimWorld>) {
    if !sim.0.paused {
        sim.0.tick();
    }
}

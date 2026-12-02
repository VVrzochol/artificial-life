//! Bevy application core: `SimWorld` resource, `run()` entry point, `step_sim` system.

use bevy::prelude::*;

use crate::app::camera;
use crate::app::inspect;
use crate::app::render::{draw, grid, organisms};
use crate::app::ui;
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
        .init_resource::<ui::GridPopupOpen>()
        .init_resource::<ui::EditorCells>()
        .init_resource::<ui::EditorSelectedKind>()
        .init_resource::<ui::EditorSelectedDirection>()
        .init_resource::<ui::EditorBrushMode>()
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
        .add_systems(
            Update,
            (
                ui::manage_grid_popup,
                ui::close_grid_on_click,
                ui::editor_paint,
                ui::editor_select_kind,
                ui::editor_select_direction,
                ui::editor_clear,
                ui::editor_toggle_brush,
                ui::editor_update_brush_text,
                ui::editor_update_colors,
                ui::editor_spawn_on_click,
            ),
        )
        .add_systems(PostUpdate, camera::pan)
        .run();
}

fn step_sim(mut sim: ResMut<SimWorld>) {
    if !sim.0.paused {
        sim.0.tick();
    }
}

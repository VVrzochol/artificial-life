//! Inspection: organism selection, outline, and inspector panel.
//! Submodules: `outline` (yellow outline rendering), `panel` (stats/body/lineage popups).

pub mod outline;
pub mod panel;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::app::render::draw::{DrawMode, DrawState};
use crate::app::render::grid::CELL_SIZE;
use crate::app::core::SimWorld;

#[derive(Resource, Default)]
pub struct SelectedOrganism {
    pub id: Option<u64>,
}

pub use outline::{draw_outline, OutlineEntities};
pub use panel::{
    update_inspector_window, AncestorBodies, InspectorBody, InspectorBrainTexts, InspectorChildren,
    InspectorLastId, InspectorStatsText, InspectorWindow, LineageLastIndex, LineageViewIndex,
};

pub fn setup_inspect(mut commands: Commands) {
    commands.init_resource::<SelectedOrganism>();
    commands.init_resource::<OutlineEntities>();
    commands.init_resource::<InspectorChildren>();
    commands.init_resource::<InspectorLastId>();
    commands.init_resource::<LineageViewIndex>();
    commands.init_resource::<InspectorStatsText>();
    commands.init_resource::<InspectorBrainTexts>();
    commands.init_resource::<AncestorBodies>();
    commands.init_resource::<LineageLastIndex>();
    commands.init_resource::<InspectorWindow>();
    commands.init_resource::<InspectorBody>();
}

pub fn handle_click(
    mouse: Res<ButtonInput<MouseButton>>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    mut sim: ResMut<SimWorld>,
    mut selected: ResMut<SelectedOrganism>,
    draw: Res<DrawState>,
    ui_interactions: Query<&Interaction, With<Button>>,
) {
    if draw.mode != DrawMode::Pointer {
        return;
    }
    if draw.ui_blocked {
        return;
    }
    // Block clicks when cursor is over any UI button/input/slider
    for interaction in &ui_interactions {
        if matches!(interaction, Interaction::Hovered | Interaction::Pressed) {
            return;
        }
    }
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Ok(window) = window_q.single() else { return; };
    let Some(cursor) = window.cursor_position() else { return; };
    let Ok((camera, cam_tf)) = camera_q.single() else { return; };
    let Ok(world_pos) = camera.viewport_to_world_2d(cam_tf, cursor) else { return; };

    let gx = (world_pos.x / CELL_SIZE).floor() as i32;
    let gy = (world_pos.y / CELL_SIZE).floor() as i32;

    let mut found = None;
    for org in sim.0.organisms() {
        for cell in &org.genome.cells {
            if org.x + cell.dx == gx && org.y + cell.dy == gy {
                found = Some(org.id);
                break;
            }
        }
        if found.is_some() { break; }
    }
    if let Some(fid) = found {
        selected.id = Some(fid);
        sim.0.paused = true;
        #[cfg(feature = "debug")]
        eprintln!("[DEBUG] Selected organism {}", fid);
    } else {
        selected.id = None;
        #[cfg(feature = "debug")]
        eprintln!("[DEBUG] Deselected (click on empty space)");
    }
}

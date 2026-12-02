use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::app::render::grid::CELL_SIZE;
use crate::app::core::SimWorld;

#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
pub enum DrawMode {
    #[default]
    Pointer,
    Food,
    Wall,
    Kill,
    Erase,
}

#[derive(Resource, Default)]
pub struct DrawState {
    pub mode: DrawMode,
    pub last_painted_cell: Option<(i32, i32)>,
    pub brush_size: u32,
    pub ui_blocked: bool,
}

#[derive(Component)]
pub struct BrushCursor;

pub fn handle_draw(
    mouse: Res<ButtonInput<MouseButton>>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    mut sim: ResMut<SimWorld>,
    mut draw: ResMut<DrawState>,
    mut cursor_q: Query<&mut Transform, With<BrushCursor>>,
) {
    if draw.mode == DrawMode::Pointer {
        if let Ok(mut tf) = cursor_q.single_mut() {
            tf.translation.z = -100.0;
        }
        return;
    }

    // Do not paint when the mouse is over any UI element
    if draw.ui_blocked {
        if let Ok(mut tf) = cursor_q.single_mut() {
            tf.translation.z = -100.0;
        }
        return;
    }

    let Ok(window) = window_q.single() else { return; };
    let Some(cursor) = window.cursor_position() else { return; };
    let Ok((camera, cam_tf)) = camera_q.single() else { return; };
    let Ok(world_pos) = camera.viewport_to_world_2d(cam_tf, cursor) else { return; };

    let gx = (world_pos.x / CELL_SIZE).floor() as i32;
    let gy = (world_pos.y / CELL_SIZE).floor() as i32;

    // Show brush cursor at mouse position
    if let Ok(mut tf) = cursor_q.single_mut() {
        let cell_center_x = (gx as f32 + 0.5) * CELL_SIZE;
        let cell_center_y = (gy as f32 + 0.5) * CELL_SIZE;
        tf.translation = Vec3::new(cell_center_x, cell_center_y, 2.0);
        // Scale brush cursor to match brush size
        let brush_px = (draw.brush_size.max(1) as f32) * CELL_SIZE;
        let base_px = CELL_SIZE - 1.0;
        tf.scale = Vec3::splat(brush_px / base_px);
    }

    // Only paint when mouse is held down (continuous fluid motion)
    if !mouse.pressed(MouseButton::Left) {
        return;
    }

    // Skip if same cell as last paint (avoid redundant work)
    if draw.last_painted_cell == Some((gx, gy)) {
        return;
    }
    draw.last_painted_cell = Some((gx, gy));

    let radius = (draw.brush_size - 1) as i32 / 2;
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let px = gx + dx;
            let py = gy + dy;
            match draw.mode {
                DrawMode::Food => sim.0.place_food(px, py),
                DrawMode::Wall => sim.0.place_wall(px, py),
                DrawMode::Kill => sim.0.kill_at(px, py),
                DrawMode::Erase => {
                    sim.0.erase_at(px, py);
                }
                DrawMode::Pointer => {}
            }
        }
    }
}

pub fn reset_last_painted(mouse: Res<ButtonInput<MouseButton>>, mut draw: ResMut<DrawState>) {
    if mouse.just_released(MouseButton::Left) {
        draw.last_painted_cell = None;
    }
}

pub fn setup_brush_cursor(mut commands: Commands) {
    commands.spawn((
        Sprite {
            color: Color::srgba(1.0, 1.0, 1.0, 0.3),
            custom_size: Some(Vec2::splat(CELL_SIZE - 1.0)),
            ..default()
        },
        Transform::from_translation(Vec3::new(0.0, 0.0, 2.0)),
        BrushCursor,
        Visibility::Inherited,
    ));
}

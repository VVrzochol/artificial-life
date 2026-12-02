//! Camera2d setup, zoom, and pan systems.

use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::prelude::*;

const ZOOM_MIN: f32 = 0.1;
const ZOOM_MAX: f32 = 20.0;
const ZOOM_STEP: f32 = 0.1;

pub fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}

pub fn zoom(
    mut wheel: MessageReader<MouseWheel>,
    keys: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Projection, With<Camera2d>>,
) {
    let mut delta = 0.0;
    for ev in wheel.read() {
        delta += ev.y;
    }
    if keys.pressed(KeyCode::Equal) || keys.pressed(KeyCode::NumpadAdd) {
        delta += ZOOM_STEP;
    }
    if keys.pressed(KeyCode::Minus) || keys.pressed(KeyCode::NumpadSubtract) {
        delta -= ZOOM_STEP;
    }
    if delta == 0.0 {
        return;
    }

    let factor = 0.9_f32.powf(delta);
    for mut projection in &mut query {
        if let Projection::Orthographic(ortho) = &mut *projection {
            ortho.scale = (ortho.scale * factor).clamp(ZOOM_MIN, ZOOM_MAX);
        }
    }
}

pub fn pan(
    buttons: Res<ButtonInput<MouseButton>>,
    mut motion: MessageReader<MouseMotion>,
    mut query: Query<(&mut Transform, &Projection), With<Camera2d>>,
) {
    if !buttons.pressed(MouseButton::Right) {
        motion.clear();
        return;
    }

    let mut delta = Vec2::ZERO;
    for ev in motion.read() {
        delta += ev.delta;
    }
    if delta == Vec2::ZERO {
        return;
    }

    for (mut transform, projection) in &mut query {
        let scale = match projection {
            Projection::Orthographic(ortho) => ortho.scale,
            _ => 1.0,
        };
        transform.translation.x -= delta.x * scale;
        transform.translation.y += delta.y * scale;
    }
}

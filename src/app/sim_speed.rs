use std::time::Duration;

use bevy::prelude::*;

const MIN_STEP: f64 = 0.02;
const MAX_STEP: f64 = 1.0;
const FACTOR: f64 = 1.25;

pub fn adjust(keys: Res<ButtonInput<KeyCode>>, mut time: ResMut<Time<Fixed>>) {
    let mut step = time.timestep().as_secs_f64();
    let mut changed = false;

    if keys.just_pressed(KeyCode::Period) || keys.just_pressed(KeyCode::BracketRight) {
        step = (step / FACTOR).max(MIN_STEP);
        changed = true;
    }
    if keys.just_pressed(KeyCode::Comma) || keys.just_pressed(KeyCode::BracketLeft) {
        step = (step * FACTOR).min(MAX_STEP);
        changed = true;
    }

    if changed {
        time.set_timestep(Duration::from_secs_f64(step));
    }
}

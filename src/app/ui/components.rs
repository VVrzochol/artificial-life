use bevy::prelude::*;

use crate::app::ui::input::InputKind;

#[derive(Component)]
pub struct StepText;

#[derive(Component)]
pub struct PauseText;

#[derive(Component)]
pub struct SpeedSlider;

#[derive(Component)]
pub struct SpeedFill;

#[derive(Component)]
pub struct InputField {
    pub kind: InputKind,
}

#[derive(Component)]
pub struct InputFieldText {
    pub kind: InputKind,
}

#[derive(Component)]
pub struct MultiMutText;
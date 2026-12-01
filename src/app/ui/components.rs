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

#[derive(Component)]
pub struct DrawModeText;

#[derive(Component, Clone, Copy)]
pub struct DrawAction(pub crate::app::draw::DrawMode);

#[derive(Component)]
pub struct BrushSizeSlider;

#[derive(Component)]
pub struct BrushSizeFill;

#[derive(Component)]
pub struct BrushSizeText;
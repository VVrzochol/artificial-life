use bevy::prelude::*;

use crate::app::ui::input::InputKind;
use crate::sim::cell::{BodyCell, CellKind};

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
pub struct DrawAction(pub crate::app::render::draw::DrawMode);

#[derive(Component)]
pub struct BrushSizeSlider;

#[derive(Component)]
pub struct BrushSizeFill;

#[derive(Component)]
pub struct BrushSizeText;

#[derive(Component)]
pub struct GridPopup;

#[derive(Component)]
pub struct GridCell;

#[derive(Component)]
pub struct GridCellPos {
    pub x: i32,
    pub y: i32,
}

#[derive(Component)]
pub struct GridCellPupil;

#[derive(Component)]
pub struct CloseGridButton;

#[derive(Component)]
pub struct EditorPaletteButton;

#[derive(Component)]
pub struct EditorPaletteKind(pub CellKind);

#[derive(Component)]
pub struct EditorDirectionButton(pub u8);

#[derive(Component)]
pub struct EditorSpawnButton;

#[derive(Component)]
pub struct EditorClearButton;

#[derive(Component)]
pub struct EditorBrushText;

#[derive(Resource, Default)]
pub struct GridPopupOpen(pub bool);

#[derive(Resource, Default)]
pub struct EditorCells(pub std::collections::HashMap<(i32, i32), BodyCell>);

#[derive(Resource)]
pub struct EditorSelectedKind(pub CellKind);

impl Default for EditorSelectedKind {
    fn default() -> Self {
        Self(CellKind::Mouth)
    }
}

#[derive(Resource, Default)]
pub struct EditorSelectedDirection(pub u8);

#[derive(Component)]
pub struct EditorSelectedKindText;

#[derive(Resource, Default)]
pub struct EditorBrushMode(pub bool);
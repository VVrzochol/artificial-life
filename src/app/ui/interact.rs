use std::time::Duration;

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::app::render::draw::{DrawMode, DrawState};
use crate::app::ui::actions::{apply_action, UiAction};
use crate::app::ui::components::*;
use crate::app::ui::input::{FocusedInput, InputKind, apply_text_value};

pub fn interact(
    keys: Res<ButtonInput<KeyCode>>,
    mut buttons: Query<
        (&Interaction, &UiAction, &mut BackgroundColor),
        (Changed<Interaction>, Without<SpeedSlider>, Without<InputField>, Without<DrawAction>),
    >,
    mut draw_buttons: Query<
        (&Interaction, &DrawAction, &mut BackgroundColor),
        Changed<Interaction>,
    >,
    // Current-state queries (no Changed filter) to detect hover/press on any frame
    all_buttons: Query<&Interaction, With<Button>>,
    all_input_fields: Query<&Interaction, With<InputField>>,
    all_sliders: Query<&Interaction, Or<(With<SpeedSlider>, With<BrushSizeSlider>)>>,
    mut input_fields: Query<(&Interaction, &InputField, &mut BackgroundColor, &mut BorderColor), (Changed<Interaction>, Without<DrawAction>)>,
    speed_sliders: Query<(&Interaction, &RelativeCursorPosition), (With<SpeedSlider>, Without<BrushSizeSlider>)>,
    brush_sliders: Query<(&Interaction, &RelativeCursorPosition), (With<BrushSizeSlider>, Without<SpeedSlider>)>,
    mut time: ResMut<Time<Fixed>>,
    mut sim: ResMut<crate::app::core::SimWorld>,
    mut draw: ResMut<DrawState>,
    mut focused: ResMut<FocusedInput>,
    mut input_texts: Query<(&InputFieldText, &mut Text), Without<BrushSizeText>>,
    mut brush_text: Query<&mut Text, (With<BrushSizeText>, Without<InputFieldText>)>,
    mut grid_popup_open: ResMut<GridPopupOpen>,
) {
    // Check current hover/press state across ALL UI elements (not just changed ones)
    // so ui_blocked stays true while mouse is held over UI, not just on the press frame.
    let mut ui_hovered = false;
    for interaction in &all_buttons {
        if matches!(interaction, Interaction::Pressed | Interaction::Hovered) {
            ui_hovered = true;
        }
    }
    for interaction in &all_input_fields {
        if matches!(interaction, Interaction::Pressed | Interaction::Hovered) {
            ui_hovered = true;
        }
    }
    for interaction in &all_sliders {
        if matches!(interaction, Interaction::Pressed | Interaction::Hovered) {
            ui_hovered = true;
        }
    }

    for (state, action, mut bg) in &mut buttons {
        match *state {
            Interaction::Pressed => {
                ui_hovered = true;
                *bg = BackgroundColor(Color::srgb(0.4, 0.4, 0.5));
                if *action == UiAction::ShowGrid {
                    grid_popup_open.0 = !grid_popup_open.0;
                } else {
                    apply_action(*action, &mut sim.0);
                }
            }
            Interaction::Hovered => {
                ui_hovered = true;
                *bg = BackgroundColor(Color::srgb(0.32, 0.32, 0.38));
            }
            Interaction::None => *bg = BackgroundColor(Color::srgb(0.25, 0.25, 0.3)),
        }
    }

    for (state, action, mut bg) in &mut draw_buttons {
        match *state {
            Interaction::Pressed => {
                ui_hovered = true;
                *bg = BackgroundColor(Color::srgb(0.4, 0.4, 0.5));
                draw.mode = action.0;
                if draw.mode != DrawMode::Pointer {
                    sim.0.paused = true;
                } else {
                    sim.0.paused = false;
                }
            }
            Interaction::Hovered => {
                ui_hovered = true;
                *bg = BackgroundColor(Color::srgb(0.32, 0.32, 0.38));
            }
            Interaction::None => *bg = BackgroundColor(Color::srgb(0.25, 0.25, 0.3)),
        }
    }

    // Space toggles pause
    if keys.just_pressed(KeyCode::Space) {
        apply_action(UiAction::TogglePause, &mut sim.0);
    }

    for (state, field, mut bg, mut border) in &mut input_fields {
        match *state {
            Interaction::Pressed => {
                ui_hovered = true;
                *bg = BackgroundColor(Color::srgb(0.25, 0.25, 0.3));
                *border = BorderColor::all(Color::srgb(0.3, 0.7, 0.9));
                focused.kind = Some(field.kind);
                let original = match field.kind {
                    InputKind::Production => format!("{:.0}", sim.0.production_chance * 100.0),
                    InputKind::Lifespan => format!("{:.0}", sim.0.lifespan_multiplier),
                    InputKind::MaxOrganisms => format!("{}", sim.0.max_organisms),
                    InputKind::Mutation => format!("{:.0}", sim.0.mutation_rate * 100.0),
                    InputKind::EnergyCost => format!("{:.2}", sim.0.energy_cost),
                    InputKind::WorldSizeX => format!("{}", sim.0.world_half_x * 2),
                    InputKind::WorldSizeY => format!("{}", sim.0.world_half_y * 2),
                    InputKind::Tps => format!("{:.0}", 1.0 / time.timestep().as_secs_f64()),
                };
                focused.original = original.clone();
                focused.buffer.clear(); // Clear buffer for easy typing
                for (f, mut text) in &mut input_texts {
                    if f.kind == field.kind {
                        text.0 = String::new(); // Show empty field
                    }
                }
            }
            Interaction::Hovered => {
                ui_hovered = true;
                *bg = BackgroundColor(Color::srgb(0.2, 0.2, 0.24));
                *border = BorderColor::all(Color::srgb(0.4, 0.4, 0.45));
            }
            Interaction::None => {
                let is_focused = focused.kind == Some(field.kind);
                *bg = BackgroundColor(if is_focused {
                    Color::srgb(0.2, 0.2, 0.24)
                } else {
                    Color::srgb(0.15, 0.15, 0.18)
                });
                *border = BorderColor::all(if is_focused {
                    Color::srgb(0.3, 0.7, 0.9)
                } else {
                    Color::srgb(0.3, 0.3, 0.35)
                });
            }
        }
    }

    // Speed slider
    for (state, rel) in &speed_sliders {
        if *state == Interaction::Pressed {
            if let Some(pos) = rel.normalized {
                let t = ((pos.x + 0.5).clamp(0.0, 1.0)) as f64;
                let tps = 1.0 + t * 999.0;
                time.set_timestep(Duration::from_secs_f64(1.0 / tps));
            }
        }
    }

    // Brush size slider
    for (state, rel) in &brush_sliders {
        match *state {
            Interaction::Pressed | Interaction::Hovered => ui_hovered = true,
            Interaction::None => {}
        }
        if *state == Interaction::Pressed {
            if let Some(pos) = rel.normalized {
                let t = ((pos.x + 0.5).clamp(0.0, 1.0)) as f64;
                let size = 1 + ((t * 4.0) as u32) * 2; // odd sizes: 1, 3, 5, 7, 9
                draw.brush_size = size;
            }
        }
    }

    // Also check speed slider hover
    for (state, _rel) in &speed_sliders {
        if matches!(*state, Interaction::Pressed | Interaction::Hovered) {
            ui_hovered = true;
        }
    }

    draw.ui_blocked = ui_hovered;

    // Update brush size text
    if let Ok(mut t) = brush_text.single_mut() {
        **t = format!("Size: {}x{}", draw.brush_size, draw.brush_size);
    }

    let Some(kind) = focused.kind else { return };

    for key in keys.get_just_pressed() {
        match key {
            KeyCode::Digit0 => focused.buffer.push('0'),
            KeyCode::Digit1 => focused.buffer.push('1'),
            KeyCode::Digit2 => focused.buffer.push('2'),
            KeyCode::Digit3 => focused.buffer.push('3'),
            KeyCode::Digit4 => focused.buffer.push('4'),
            KeyCode::Digit5 => focused.buffer.push('5'),
            KeyCode::Digit6 => focused.buffer.push('6'),
            KeyCode::Digit7 => focused.buffer.push('7'),
            KeyCode::Digit8 => focused.buffer.push('8'),
            KeyCode::Digit9 => focused.buffer.push('9'),
            KeyCode::Period => focused.buffer.push('.'),
            KeyCode::Minus => focused.buffer.push('-'),
            KeyCode::Backspace => { focused.buffer.pop(); }
            KeyCode::Enter => {
                match kind {
                    InputKind::Tps => {
                        if let Ok(v) = focused.buffer.parse::<f64>() {
                            let tps = v.clamp(1.0, 1000.0);
                            time.set_timestep(Duration::from_secs_f64(1.0 / tps));
                        }
                    }
                    _ => {
                        apply_text_value(kind, &focused.buffer, &mut sim.0);
                    }
                }
                focused.kind = None;
                focused.buffer.clear();
            }
            KeyCode::Escape => {
                // Restore original value
                for (f, mut text) in &mut input_texts {
                    if f.kind == kind {
                        text.0 = focused.original.clone();
                    }
                }
                focused.kind = None;
                focused.buffer.clear();
                focused.original.clear();
            }
            _ => {}
        }
    }

    for (field, mut text) in &mut input_texts {
        if focused.kind == Some(field.kind) {
            if !focused.buffer.is_empty() {
                text.0 = focused.buffer.clone();
            }
        }
    }
}

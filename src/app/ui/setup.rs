use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::app::draw::DrawMode;
use crate::app::ui::actions::UiAction;
use crate::app::ui::components::*;
use crate::app::ui::input::{FocusedInput, InputKind};

pub fn setup(mut commands: Commands) {
    commands.init_resource::<FocusedInput>();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(10.0),
                left: Val::Px(10.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(8.0)),
                width: Val::Px(360.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.05, 0.07, 0.8)),
        ))
        .with_children(|root| {
            root.spawn((
                Text::new("Step: 0"),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                StepText,
            ));

            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|row| {
                spawn_action_button(row, "Stop", PauseText, UiAction::TogglePause);
                spawn_action_button(row, "Step", (), UiAction::Step);
                spawn_action_button(row, "Reset", (), UiAction::Reset);
                spawn_action_button(row, "Clear", (), UiAction::Clear);
            });

            spawn_input_only_row(root, "TPS", (), InputKind::Tps);
            spawn_slider_row(root);
            spawn_row(root, "Production", (), UiAction::ProdDown, UiAction::ProdUp, InputKind::Production);
            spawn_row(root, "Lifespan", (), UiAction::LifeDown, UiAction::LifeUp, InputKind::Lifespan);
            spawn_row(root, "Max organisms", (), UiAction::MaxDown, UiAction::MaxUp, InputKind::MaxOrganisms);
            spawn_row(root, "Mutation", (), UiAction::MutDown, UiAction::MutUp, InputKind::Mutation);
            spawn_row(root, "Energy Cost", (), UiAction::EnergyCostDown, UiAction::EnergyCostUp, InputKind::EnergyCost);
            spawn_row(root, "World W", (), UiAction::WorldSizeXDown, UiAction::WorldSizeXUp, InputKind::WorldSizeX);
            spawn_row(root, "World H", (), UiAction::WorldSizeYDown, UiAction::WorldSizeYUp, InputKind::WorldSizeY);
            spawn_multi_toggle_row(root);
            spawn_draw_row(root);
        });
}

fn spawn_draw_row(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|col| {
            col.spawn((
                Text::new("Draw Mode:"),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                DrawModeText,
            ));
            col.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|row| {
                spawn_draw_button(row, "Pointer", DrawAction(DrawMode::Pointer));
                spawn_draw_button(row, "Food", DrawAction(DrawMode::Food));
                spawn_draw_button(row, "Wall", DrawAction(DrawMode::Wall));
                spawn_draw_button(row, "Kill", DrawAction(DrawMode::Kill));
                spawn_draw_button(row, "Erase", DrawAction(DrawMode::Erase));
            });

            col.spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Text::new("Size: "),
                    TextFont {
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    BrushSizeText,
                ));
            });

            col.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                ..default()
            })
            .with_children(|col| {
                col.spawn((
                    Button,
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(18.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.2, 0.2, 0.24)),
                    RelativeCursorPosition::default(),
                    BrushSizeSlider,
                ))
                .with_children(|track| {
                    track.spawn((
                        Node {
                            width: Val::Percent(2.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.3, 0.7, 0.9)),
                        BrushSizeFill,
                    ));
                });
            });
        });
}

fn spawn_draw_button(parent: &mut ChildSpawnerCommands, label: &str, action: DrawAction) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(60.0),
                height: Val::Px(24.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.25, 0.25, 0.3)),
            action,
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

fn spawn_action_button(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    marker: impl Bundle,
    action: UiAction,
) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(80.0),
                height: Val::Px(28.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.25, 0.25, 0.3)),
            action,
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                marker,
            ));
        });
}

fn spawn_slider_row(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|col| {
            col.spawn((
                Button,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(18.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.2, 0.2, 0.24)),
                RelativeCursorPosition::default(),
                SpeedSlider,
            ))
            .with_children(|track| {
                track.spawn((
                    Node {
                        width: Val::Percent(2.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.3, 0.7, 0.9)),
                    SpeedFill,
                ));
            });
        });
}

fn spawn_row(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    _marker: impl Sized,
    down: UiAction,
    up: UiAction,
    kind: InputKind,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Text::new(format!("{label}: ")),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            spawn_button(row, "-", down);
            spawn_button(row, "+", up);
            spawn_input_field(row, kind);
        });
}

fn spawn_input_only_row(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    _marker: impl Sized,
    kind: InputKind,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Text::new(format!("{label}: ")),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            spawn_input_field(row, kind);
        });
}

fn spawn_input_field(parent: &mut ChildSpawnerCommands, kind: InputKind) {
    let initial = match kind {
        InputKind::Production => "5",
        InputKind::Lifespan => "50",
        InputKind::MaxOrganisms => "1000",
        InputKind::Mutation => "5",
        InputKind::EnergyCost => "0.3",
        InputKind::WorldSizeX => "100",
        InputKind::WorldSizeY => "75",
        InputKind::Tps => "5",
    };
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(70.0),
                height: Val::Px(24.0),
                padding: UiRect::horizontal(Val::Px(4.0)),
                border: UiRect::all(Val::Px(1.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.15, 0.15, 0.18)),
            BorderColor::all(Color::srgb(0.3, 0.3, 0.35)),
            InputField { kind },
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(initial),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                InputFieldText { kind },
            ));
        });
}

fn spawn_button(parent: &mut ChildSpawnerCommands, label: &str, action: UiAction) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(24.0),
                height: Val::Px(24.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.25, 0.25, 0.3)),
            action,
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

fn spawn_multi_toggle_row(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Text::new("Multi-mutate: "),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            spawn_button(row, "", UiAction::ToggleMultiMut);
            row.spawn((
                Text::new("OFF"),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.2, 0.2)),
                MultiMutText,
            ));
        });
}
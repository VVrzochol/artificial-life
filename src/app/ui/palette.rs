//! Draw mode palette: draw mode buttons and brush size slider.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::app::render::draw::DrawMode;
use crate::app::ui::components::*;

pub fn spawn_draw_row(parent: &mut ChildSpawnerCommands) {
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

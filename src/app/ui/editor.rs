use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::app::render::draw::DrawState;
use crate::app::render::organisms::RenderPool;
use crate::app::ui::components::*;
use crate::sim::cell::CellKind;
use crate::sim::BodyCell;

pub fn close_grid_on_click(
    mut open: ResMut<GridPopupOpen>,
    close_btn: Query<&Interaction, (With<CloseGridButton>, Changed<Interaction>)>,
) {
    for interaction in &close_btn {
        if *interaction == Interaction::Pressed {
            open.0 = false;
        }
    }
}

pub fn manage_grid_popup(
    mut commands: Commands,
    open: Res<GridPopupOpen>,
    mut vis_q: Query<&mut Visibility, With<GridPopup>>,
) {
    let exists = vis_q.iter().next().is_some();
    if open.0 {
        if !exists {
            spawn_grid_popup(&mut commands);
        }
        for mut vis in &mut vis_q {
            *vis = Visibility::Inherited;
        }
    } else if exists {
        for mut vis in &mut vis_q {
            *vis = Visibility::Hidden;
        }
    }
}

pub fn editor_paint(
    mut editor_cells: ResMut<EditorCells>,
    selected_kind: Res<EditorSelectedKind>,
    selected_dir: Res<EditorSelectedDirection>,
    grid_cells: Query<(&Interaction, &GridCellPos), (Changed<Interaction>, With<GridCell>)>,
) {
    for (interaction, pos) in &grid_cells {
        if *interaction == Interaction::Pressed {
            let key = (pos.x, pos.y);
            let new_cell = BodyCell {
                dx: pos.x,
                dy: pos.y,
                kind: selected_kind.0,
                dir: if selected_kind.0 == CellKind::Eye {
                    selected_dir.0
                } else {
                    0
                },
            };
            match editor_cells.0.get(&key) {
                Some(existing) if existing.kind == selected_kind.0
                    && existing.dir == new_cell.dir =>
                {
                    editor_cells.0.remove(&key);
                }
                _ => {
                    editor_cells.0.insert(key, new_cell);
                }
            }
        }
    }
}

pub fn editor_select_kind(
    mut selected_kind: ResMut<EditorSelectedKind>,
    palette: Query<(&Interaction, &EditorPaletteKind), Changed<Interaction>>,
    mut text: Query<(&mut Text, &mut TextColor), With<EditorSelectedKindText>>,
) {
    for (interaction, kind) in &palette {
        if *interaction == Interaction::Pressed {
            selected_kind.0 = kind.0;
            if let Ok((mut t, mut c)) = text.single_mut() {
                let label = match kind.0 {
                    CellKind::Mouth => "Mouth",
                    CellKind::Producer => "Producer",
                    CellKind::Mover => "Mover",
                    CellKind::Killer => "Killer",
                    CellKind::Armor => "Armor",
                    CellKind::Eye => "Eye",
                    _ => "?",
                };
                **t = format!("Selected: {label}");
                let col = kind.0.color();
                **c = Color::srgb(col[0], col[1], col[2]);
            }
        }
    }
}

pub fn editor_select_direction(
    mut selected_dir: ResMut<EditorSelectedDirection>,
    dir_buttons: Query<(&Interaction, &EditorDirectionButton), Changed<Interaction>>,
) {
    for (interaction, btn) in &dir_buttons {
        if *interaction == Interaction::Pressed {
            selected_dir.0 = btn.0;
        }
    }
}

pub fn editor_clear(
    mut editor_cells: ResMut<EditorCells>,
    clear_btn: Query<&Interaction, (With<EditorClearButton>, Changed<Interaction>)>,
) {
    for interaction in &clear_btn {
        if *interaction == Interaction::Pressed {
            editor_cells.0.clear();
        }
    }
}

pub fn editor_toggle_brush(
    mut brush_mode: ResMut<EditorBrushMode>,
    spawn_btn: Query<&Interaction, (With<EditorSpawnButton>, Changed<Interaction>)>,
) {
    for interaction in &spawn_btn {
        if *interaction == Interaction::Pressed {
            brush_mode.0 = !brush_mode.0;
        }
    }
}

pub fn editor_update_brush_text(
    brush_mode: Res<EditorBrushMode>,
    mut text: Query<(&mut Text, &mut TextColor), With<EditorBrushText>>,
) {
    if let Ok((mut t, mut c)) = text.single_mut() {
        if brush_mode.0 {
            **t = "Spawn: Brush (click grid)".to_string();
            **c = Color::srgb(0.0, 1.0, 0.5);
        } else {
            **t = "Spawn: Brush".to_string();
            **c = Color::WHITE;
        }
    }
}

pub fn editor_update_colors(
    editor_cells: Res<EditorCells>,
    mut grid_cells: Query<(
        Entity,
        &GridCellPos,
        &mut BackgroundColor,
        &Children,
    ), With<GridCell>>,
    mut pupil_q: Query<(&mut Node, &mut Visibility), With<GridCellPupil>>,
) {
    for (_entity, pos, mut bg, children) in &mut grid_cells {
        let key = (pos.x, pos.y);
        if let Some(cell) = editor_cells.0.get(&key) {
            let c = cell.kind.color();
            bg.0 = Color::srgb(c[0], c[1], c[2]);
            // Show/update pupil for Eye cells
            for child in children.iter() {
                if let Ok((mut pupil_node, mut vis)) = pupil_q.get_mut(child) {
                    if cell.kind == CellKind::Eye {
                        *vis = Visibility::Visible;
                        // Directional pupil line pushed to the cell edge
                        let cell_size = 26.0;
                        let center = (cell_size - 4.0) / 2.0; // 11.0
                        let margin = 1.0;
                        let (w, h, left, top) = match cell.dir % 4 {
                            0 => (4.0, 10.0, center, margin),              // up: top edge
                            1 => (10.0, 4.0, cell_size - 10.0 - margin, center), // right: right edge
                            2 => (4.0, 10.0, center, cell_size - 10.0 - margin), // down: bottom edge
                            _ => (10.0, 4.0, margin, center),              // left: left edge
                        };
                        pupil_node.width = Val::Px(w);
                        pupil_node.height = Val::Px(h);
                        pupil_node.left = Val::Px(left);
                        pupil_node.top = Val::Px(top);
                    } else {
                        *vis = Visibility::Hidden;
                    }
                }
            }
        } else {
            bg.0 = Color::srgb(0.2, 0.2, 0.24);
            for child in children.iter() {
                if let Ok((mut _node, mut vis)) = pupil_q.get_mut(child) {
                    *vis = Visibility::Hidden;
                }
            }
        }
    }
}

pub fn editor_spawn_on_click(
    mut sim: ResMut<crate::app::core::SimWorld>,
    mut render_pool: ResMut<RenderPool>,
    editor_cells: Res<EditorCells>,
    brush_mode: Res<EditorBrushMode>,
    draw: Res<DrawState>,
    mouse: Res<ButtonInput<MouseButton>>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
) {
    if !brush_mode.0 {
        return;
    }
    if draw.ui_blocked {
        return;
    }
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    if editor_cells.0.is_empty() {
        return;
    }
    let Ok(window) = window_q.single() else { return; };
    let Some(cursor) = window.cursor_position() else { return; };
    let Ok((camera, cam_tf)) = camera_q.single() else { return; };
    let Ok(world_pos) = camera.viewport_to_world_2d(cam_tf, cursor) else { return; };

    let gx = (world_pos.x / crate::app::render::grid::CELL_SIZE).floor() as i32;
    let gy = (world_pos.y / crate::app::render::grid::CELL_SIZE).floor() as i32;

    let cells: Vec<BodyCell> = editor_cells.0.values().cloned().collect();

    match sim.0.spawn_organism(cells, gx, gy, 100.0) {
        Some(_id) => {
            render_pool.drawn_step = None;
            #[cfg(feature = "debug")]
            eprintln!("[DEBUG] Spawned creature at ({gx}, {gy}) with {} cells", editor_cells.0.len());
        }
        None => {
            #[cfg(feature = "debug")]
            eprintln!("[DEBUG] Spawn failed at ({gx}, {gy}): max organisms reached");
        }
    }
}

fn spawn_grid_popup(commands: &mut Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(150.0),
                left: Val::Px(400.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(12.0)),
                width: Val::Px(340.0),
                height: Val::Px(420.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.1, 0.1, 0.15, 0.95)),
            Visibility::default(),
            GridPopup,
        ))
        .with_children(|root| {
            // Title bar with close button
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    width: Val::Percent(100.0),
                    ..default()
                },
            ))
            .with_children(|bar| {
                bar.spawn((
                    Text::new("Organism Editor"),
                    TextFont {
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));
                bar.spawn((
                    Button,
                    Node {
                        width: Val::Px(24.0),
                        height: Val::Px(24.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.6, 0.2, 0.2)),
                    CloseGridButton,
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("✕"),
                        TextFont {
                            font_size: 14.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
            });

            // Cell kind palette
            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(4.0),
                width: Val::Percent(100.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Text::new("Paint: "),
                    TextFont {
                        font_size: 12.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.7, 0.7, 0.7)),
                ));
                for kind in [
                    CellKind::Mouth,
                    CellKind::Producer,
                    CellKind::Mover,
                    CellKind::Killer,
                    CellKind::Armor,
                    CellKind::Eye,
                ] {
                    let c = kind.color();
                    row.spawn((
                        Button,
                        Node {
                            width: Val::Px(24.0),
                            height: Val::Px(20.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(c[0], c[1], c[2])),
                        EditorPaletteButton,
                        EditorPaletteKind(kind),
                    ));
                }
            });

            // Eye direction selector
            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(4.0),
                width: Val::Percent(100.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Text::new("Eye dir: "),
                    TextFont {
                        font_size: 12.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.7, 0.7, 0.7)),
                ));
                for (label, dir) in [
                    ("N", 0u8),
                    ("E", 1u8),
                    ("S", 2u8),
                    ("W", 3u8),
                ] {
                    row.spawn((
                        Button,
                        Node {
                            width: Val::Px(24.0),
                            height: Val::Px(20.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.3, 0.3, 0.35)),
                        EditorDirectionButton(dir),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new(label),
                            TextFont {
                                font_size: 12.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
                }
            });

            // Selected kind indicator
            root.spawn((
                Text::new("Selected: Mouth"),
                TextFont {
                    font_size: 12.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.5, 0.0)),
                EditorSelectedKindText,
            ));

            // Instructions
            root.spawn((
                Text::new("Click cells to paint • Click again to clear"),
                TextFont {
                    font_size: 10.0,
                    ..default()
                },
                TextColor(Color::srgb(0.5, 0.5, 0.6)),
            ));

            // 10x10 grid of cells
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.0),
                    width: Val::Percent(100.0),
                    ..default()
                },
            ))
            .with_children(|grid| {
                for gy in -5..=4 {
                    grid.spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(2.0),
                            width: Val::Percent(100.0),
                            ..default()
                        },
                    ))
                    .with_children(|row| {
                        for gx in -5..=4 {
                            row.spawn((
                                Button,
                                Node {
                                    width: Val::Px(26.0),
                                    height: Val::Px(26.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.2, 0.2, 0.24)),
                                GridCell,
                                GridCellPos { x: gx, y: gy },
                            ))
                            .with_children(|cell| {
                                cell.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: Val::Px(4.0),
                                        height: Val::Px(10.0),
                                        left: Val::Px(11.0),
                                        top: Val::Px(1.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::BLACK),
                                    Visibility::Hidden,
                                    GridCellPupil,
                                ));
                            });
                        }
                    });
                }
            });

            // Clear button
            root.spawn((
                Button,
                Node {
                    width: Val::Px(120.0),
                    height: Val::Px(30.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.6, 0.2, 0.2)),
                EditorClearButton,
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("Clear Grid"),
                    TextFont {
                        font_size: 13.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));
            });

            // Spawn brush toggle button
            root.spawn((
                Button,
                Node {
                    width: Val::Px(120.0),
                    height: Val::Px(30.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.2, 0.6, 0.3)),
                EditorSpawnButton,
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("Spawn: Brush"),
                    TextFont {
                        font_size: 13.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    EditorBrushText,
                ));
            });

            // Brush mode hint
            root.spawn((
                Text::new("Click brush button, then click on main grid"),
                TextFont {
                    font_size: 10.0,
                    ..default()
                },
                TextColor(Color::srgb(0.5, 0.5, 0.6)),
            ));
        });
}

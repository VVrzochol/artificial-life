use std::collections::HashMap;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::app::draw::{DrawMode, DrawState};
use crate::app::grid::CELL_SIZE;
use crate::app::SimWorld;
use crate::app::ui::components::{BrushSizeText, DrawModeText, InputFieldText, MultiMutText, PauseText, StepText};
use crate::sim::{BodyCell, CellKind};

#[derive(Resource, Default)]
pub struct SelectedOrganism {
    pub id: Option<u64>,
}

#[derive(Resource, Default)]
pub struct OutlineEntities {
    pub entities: Vec<Entity>,
}

#[derive(Resource, Default)]
pub struct InspectorChildren {
    pub entities: Vec<Entity>,
}

#[derive(Resource, Default)]
pub struct InspectorWindow(pub Option<Entity>);

#[derive(Resource, Default)]
pub struct InspectorBody(pub Option<Entity>);

#[derive(Resource, Default)]
pub struct InspectorLastId(pub Option<u64>);
#[derive(Resource, Default)]
pub struct LineageViewIndex(pub usize);
#[derive(Resource, Default)]
pub struct LineageLastIndex(pub usize);
#[derive(Resource, Default)]
pub struct InspectorStatsText(pub Option<Entity>);
#[derive(Resource, Default)]
pub struct InspectorBrainTexts(pub Vec<Entity>);

#[allow(dead_code)]
#[derive(Resource, Default)]
pub struct AncestorBodies(pub HashMap<u64, Vec<(CellKind, i32, i32)>>);

#[allow(dead_code)]
#[derive(Component)]
pub struct InspectorPanel;

#[allow(dead_code)]
#[derive(Component)]
pub struct InspectorText;

pub fn setup_inspect(mut commands: Commands) {
    commands.init_resource::<SelectedOrganism>();
    commands.init_resource::<OutlineEntities>();
    commands.init_resource::<InspectorChildren>();
    commands.init_resource::<InspectorLastId>();
    commands.init_resource::<LineageViewIndex>();
    commands.init_resource::<InspectorStatsText>();
    commands.init_resource::<InspectorBrainTexts>();
    commands.init_resource::<AncestorBodies>();
    commands.init_resource::<LineageLastIndex>();
    commands.init_resource::<InspectorWindow>();
    commands.init_resource::<InspectorBody>();
}

pub fn handle_click(
    mouse: Res<ButtonInput<MouseButton>>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    mut sim: ResMut<SimWorld>,
    mut selected: ResMut<SelectedOrganism>,
    draw: Res<DrawState>,
    ui_interactions: Query<&Interaction, With<Button>>,
) {
    if draw.mode != DrawMode::Pointer {
        return;
    }
    if draw.ui_blocked {
        return;
    }
    // Block clicks when cursor is over any UI button/input/slider
    for interaction in &ui_interactions {
        if matches!(interaction, Interaction::Hovered | Interaction::Pressed) {
            return;
        }
    }
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Ok(window) = window_q.single() else { return; };
    let Some(cursor) = window.cursor_position() else { return; };
    let Ok((camera, cam_tf)) = camera_q.single() else { return; };
    let Ok(world_pos) = camera.viewport_to_world_2d(cam_tf, cursor) else { return; };

    let gx = (world_pos.x / CELL_SIZE).floor() as i32;
    let gy = (world_pos.y / CELL_SIZE).floor() as i32;

    let mut found = None;
    for org in sim.0.organisms() {
        for cell in &org.genome.cells {
            if org.x + cell.dx == gx && org.y + cell.dy == gy {
                found = Some(org.id);
                break;
            }
        }
        if found.is_some() { break; }
    }
    if let Some(fid) = found {
        selected.id = Some(fid);
        sim.0.paused = true;
        #[cfg(feature = "debug")]
        eprintln!("[DEBUG] Selected organism {}", fid);
    } else {
        selected.id = None;
        #[cfg(feature = "debug")]
        eprintln!("[DEBUG] Deselected (click on empty space)");
    }
}

pub fn draw_outline(
    mut commands: Commands,
    sim: Res<SimWorld>,
    selected: Res<SelectedOrganism>,
    mut outline: ResMut<OutlineEntities>,
) {
    for e in outline.entities.drain(..) {
        commands.entity(e).despawn();
    }
    let Some(id) = selected.id else { return; };
    let Some(org) = sim.0.organisms().iter().find(|o| o.id == id) else { return; };
    let cells: Vec<(i32, i32)> = org.genome.cells.iter().map(|c| (org.x + c.dx, org.y + c.dy)).collect();
    let t = 6.0;
    for &(cx_i, cy_i) in &cells {
        let cx = (cx_i as f32 + 0.5) * CELL_SIZE;
        let cy = (cy_i as f32 + 0.5) * CELL_SIZE;
        if !cells.contains(&(cx_i, cy_i + 1)) {
            let e = commands.spawn((Sprite { color: Color::srgb(1.0,1.0,0.0), custom_size: Some(Vec2::new(CELL_SIZE + 2.0, t)), ..default() }, Transform::from_translation(Vec3::new(cx, cy + CELL_SIZE/2.0, 1.1)))).id();
            outline.entities.push(e);
        }
        if !cells.contains(&(cx_i, cy_i - 1)) {
            let e = commands.spawn((Sprite { color: Color::srgb(1.0,1.0,0.0), custom_size: Some(Vec2::new(CELL_SIZE + 2.0, t)), ..default() }, Transform::from_translation(Vec3::new(cx, cy - CELL_SIZE/2.0, 1.1)))).id();
            outline.entities.push(e);
        }
        if !cells.contains(&(cx_i - 1, cy_i)) {
            let e = commands.spawn((Sprite { color: Color::srgb(1.0,1.0,0.0), custom_size: Some(Vec2::new(t, CELL_SIZE + 2.0)), ..default() }, Transform::from_translation(Vec3::new(cx - CELL_SIZE/2.0, cy, 1.1)))).id();
            outline.entities.push(e);
        }
        if !cells.contains(&(cx_i + 1, cy_i)) {
            let e = commands.spawn((Sprite { color: Color::srgb(1.0,1.0,0.0), custom_size: Some(Vec2::new(t, CELL_SIZE + 2.0)), ..default() }, Transform::from_translation(Vec3::new(cx + CELL_SIZE/2.0, cy, 1.1)))).id();
            outline.entities.push(e);
        }
    }
}

pub fn update_inspector_window(
    sim: Res<SimWorld>,
    mut selected: ResMut<SelectedOrganism>,
    mut last_id: ResMut<InspectorLastId>,
    mut last_lineage_index: ResMut<LineageLastIndex>,
    mut stats_text: ResMut<InspectorStatsText>,
    mut brain_texts: ResMut<InspectorBrainTexts>,
    mut children: ResMut<InspectorChildren>,
    mut window: ResMut<InspectorWindow>,
    mut body: ResMut<InspectorBody>,
    mut lineage_index: ResMut<LineageViewIndex>,
    mut commands: Commands,
    mut text_q: Query<&mut Text, (Without<InputFieldText>, Without<BrushSizeText>, Without<DrawModeText>, Without<StepText>, Without<PauseText>, Without<MultiMutText>)>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    // Always process key input first so navigation works even on early-return frames
    if selected.id.is_some() {
        if keys.just_pressed(KeyCode::ArrowLeft) {
            #[cfg(feature = "debug")]
            eprintln!("[DEBUG] ArrowLeft pressed, lineage_index: {} -> {}", lineage_index.0, lineage_index.0.saturating_sub(1));
            lineage_index.0 = lineage_index.0.saturating_sub(1);
        }
        if keys.just_pressed(KeyCode::ArrowRight) {
            #[cfg(feature = "debug")]
            eprintln!("[DEBUG] ArrowRight pressed, lineage_index: {} -> {}", lineage_index.0, lineage_index.0.saturating_add(1));
            lineage_index.0 = lineage_index.0.saturating_add(1);
        }
    }

    // deselected: clean up popups (despawn children first, then parent)
    if last_id.0.is_some() && selected.id.is_none() {
        #[cfg(feature = "debug")]
        eprintln!("[DEBUG] Deselecting organism, cleaning up popups");
        for e in children.entities.drain(..) {
            if commands.get_entity(e).is_ok() {
                commands.entity(e).despawn();
            }
        }
        stats_text.0 = None;
        brain_texts.0.clear();
        if let Some(e) = window.0.take() {
            if commands.get_entity(e).is_ok() {
                commands.entity(e).despawn();
            }
        }
        if let Some(e) = body.0.take() {
            if commands.get_entity(e).is_ok() {
                commands.entity(e).despawn();
            }
        }
    }

    let changed = last_id.0 != selected.id || last_lineage_index.0 != lineage_index.0;
    let was_new_selection = last_id.0 != selected.id;
    if !changed {
        if let Some(id) = selected.id {
            if let Some(org) = sim.0.organisms().iter().find(|o| o.id == id) {
                if let Some(e) = stats_text.0 {
                    if let Ok(mut t) = text_q.get_mut(e) {
                        **t = format!(
                            "Organism #{}\nSpecies: {}\nParent species: {}\nParent: {}\nAge: {}\nEnergy: {:.1}\nCells: {}\nFood eaten: {} (total {})\nTimes reproduced: {}\nBrain ({} instr):\n",
                            org.id, org.species_id, org.species_parent.map_or_else(|| "–".to_string(), |p| p.to_string()), org.parent_id.map_or_else(|| "–".to_string(), |p| p.to_string()), org.age, org.energy, org.genome.cells.len(), org.food_eaten, org.total_food_eaten, org.times_reproduced, org.brain.program.instructions.len()
                        );
                    }
                }
                for (i, op) in org.brain.program.instructions.iter().enumerate() {
                    if i < brain_texts.0.len() {
                        if let Ok(mut t) = text_q.get_mut(brain_texts.0[i]) {
                            **t = format!("{}: {:?}", i, op);
                        }
                    }
                }
            }
        }
        return;
    }

    if let Some(id) = selected.id {
        let org_exists = sim.0.organisms().iter().any(|o| o.id == id);
        if !org_exists {
            #[cfg(feature = "debug")]
            eprintln!("[DEBUG] Selected organism {} no longer exists, deselecting", id);
            selected.id = None;
            last_id.0 = None;
            stats_text.0 = None;
            brain_texts.0.clear();
            if let Some(e) = window.0.take() {
                if commands.get_entity(e).is_ok() {
                    commands.entity(e).despawn();
                }
            }
            if let Some(e) = body.0.take() {
                if commands.get_entity(e).is_ok() {
                    commands.entity(e).despawn();
                }
            }
            return;
        }
    }
    last_id.0 = selected.id;
    last_lineage_index.0 = lineage_index.0;

    // clean up previous entities
    #[cfg(feature = "debug")]
    eprintln!("[DEBUG] Rebuilding inspector: selected.id={:?}, lineage_index={}, was_new_selection={}", selected.id, lineage_index.0, was_new_selection);
    for e in children.entities.drain(..) {
        if commands.get_entity(e).is_ok() {
            commands.entity(e).despawn();
        }
    }
    stats_text.0 = None;
    brain_texts.0.clear();

    if let Some(id) = selected.id {
        let Some(org) = sim.0.organisms().iter().find(|o| o.id == id) else { return; };

        // despawn old parent entities to prevent stacking dark layers
        if let Some(e) = window.0.take() {
            if commands.get_entity(e).is_ok() {
                commands.entity(e).despawn();
            }
        }
        if let Some(e) = body.0.take() {
            if commands.get_entity(e).is_ok() {
                commands.entity(e).despawn();
            }
        }

        // spawn root window entity
        let instr_lines = org.brain.program.instructions.len() as f32;
        let text_lines = 8.0 + instr_lines;
        let text_h = text_lines * 16.0;
        let h = (20.0 + text_h + 24.0).clamp(120.0, 800.0);
        let window_entity = commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(30.0),
                right: Val::Px(10.0),
                width: Val::Px(280.0),
                height: Val::Px(h),
                padding: UiRect::all(Val::Px(10.0)),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(Val::Px(3.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.05, 0.07, 0.95)),
            BorderColor::all(Color::srgb(0.3, 0.7, 0.9)),
        )).id();
        window.0 = Some(window_entity);

        // stats
        let stats_entity = commands.spawn((
            Text::new(format!(
                "Organism #{}\nSpecies: {}\nParent species: {}\nParent: {}\nAge: {}\nEnergy: {:.1}\nCells: {}\nFood eaten: {} (total {})\nTimes reproduced: {}\nBrain ({} instr):\n",
                org.id, org.species_id, org.species_parent.map_or_else(|| "–".to_string(), |p| p.to_string()), org.parent_id.map_or_else(|| "–".to_string(), |p| p.to_string()), org.age, org.energy, org.genome.cells.len(), org.food_eaten, org.total_food_eaten, org.times_reproduced, org.brain.program.instructions.len()
            )),
            TextFont { font_size: 14.0, ..default() },
            TextColor(Color::WHITE),
        )).id();
        stats_text.0 = Some(stats_entity);
        commands.entity(window_entity).add_child(stats_entity);
        children.entities.push(stats_entity);

        for (i, op) in org.brain.program.instructions.iter().enumerate() {
            let e = commands.spawn((
                Text::new(format!("{}: {:?}", i, op)),
                TextFont { font_size: 12.0, ..default() },
                TextColor(Color::WHITE),
            )).id();
            commands.entity(window_entity).add_child(e);
            children.entities.push(e);
            brain_texts.0.push(e);
        }

        // second popup: body visual (left side) — species lineage
        let species_id = org.species_id;
        let mut species_chain: Vec<u64> = vec![species_id];
        let mut cur = species_id;
        while let Some(parent) = sim.0.species_parent().get(&cur).and_then(|p| *p) {
            species_chain.push(parent);
            cur = parent;
        }
        // lineage chain display: current species first, oldest ancestor last
        // species_chain is already current -> parent -> ... -> oldest
        let max_view = species_chain.len() - 1;
        // reset to current species when viewing a new organism
        if was_new_selection {
            lineage_index.0 = 0;
        }
        if lineage_index.0 > max_view {
            lineage_index.0 = max_view;
        }
        let clamped_view = lineage_index.0;
        let view_species_id = species_chain[clamped_view];

        let view_cells: Vec<BodyCell> = if clamped_view == 0 {
            org.genome.cells.clone()
        } else {
            sim.0.species_bodies().get(&view_species_id).cloned().unwrap_or_else(|| org.genome.cells.clone())
        };
        let has_body = clamped_view > 0 && sim.0.species_bodies().contains_key(&view_species_id);
        #[cfg(feature = "debug")]
        eprintln!("[DEBUG] Body view: clamped_view={}, view_species_id={}, has_body={}, species_bodies has {} entries, species_parent has {} entries",
            clamped_view, view_species_id, has_body, sim.0.species_bodies().len(), sim.0.species_parent().len());
        let body_to_show = if has_body { &view_cells } else { &org.genome.cells };

        let minx = body_to_show.iter().map(|c| c.dx).min().unwrap_or(0);
        let maxx = body_to_show.iter().map(|c| c.dx).max().unwrap_or(0);
        let miny = body_to_show.iter().map(|c| c.dy).min().unwrap_or(0);
        let maxy = body_to_show.iter().map(|c| c.dy).max().unwrap_or(0);
        let cell_size = 24.0;
        let body_w = ((maxx - minx + 1) as f32 * cell_size + 300.0).clamp(240.0, 700.0);
        let body_h = ((maxy - miny + 1) as f32 * cell_size + 140.0 + 24.0).clamp(140.0, 700.0);
        let body_entity = commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(30.0),
                right: Val::Px(310.0),
                width: Val::Px(body_w),
                height: Val::Px(body_h),
                padding: UiRect::all(Val::Px(8.0)),
                border: UiRect::all(Val::Px(3.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.05, 0.07, 0.95)),
            BorderColor::all(Color::srgb(0.3, 0.7, 0.9)),
        )).id();
        body.0 = Some(body_entity);

        let nav_entity = commands.spawn((
            Node {
                position_type: PositionType::Relative,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                width: Val::Percent(100.0),
                row_gap: Val::Px(2.0),
                padding: UiRect::all(Val::Px(4.0)),
                ..default()
            },
        )).id();
        commands.entity(body_entity).add_child(nav_entity);
        children.entities.push(nav_entity);

        // lineage chain display: current species first, oldest ancestor last
        let row_entity = commands.spawn((
            Node {
                position_type: PositionType::Relative,
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                width: Val::Percent(100.0),
                ..default()
            },
        )).id();
        commands.entity(nav_entity).add_child(row_entity);
        children.entities.push(row_entity);

        let left_text = commands.spawn((
            Text::new("←"),
            TextFont { font_size: 14.0, ..default() },
            TextColor(Color::WHITE),
        )).id();
        commands.entity(row_entity).add_child(left_text);
        children.entities.push(left_text);

        for (i, &cid) in species_chain.iter().enumerate() {
            let is_current = i == clamped_view;
            let label = if i == 0 { format!("current (Species {cid})") } else { format!("Gen {} (Species {cid})", i) };
            let color = if is_current { Color::srgb(1.0, 1.0, 0.0) } else { Color::srgb(0.6, 0.6, 0.6) };
            let sep_entity = commands.spawn((
                Text::new(" → "),
                TextFont { font_size: 12.0, ..default() },
                TextColor(Color::srgb(0.4, 0.4, 0.4)),
            )).id();
            commands.entity(row_entity).add_child(sep_entity);
            children.entities.push(sep_entity);
            let id_text = commands.spawn((
                Text::new(label),
                TextFont { font_size: 12.0, ..default() },
                TextColor(color),
            )).id();
            commands.entity(row_entity).add_child(id_text);
            children.entities.push(id_text);
        }

        let right_text = commands.spawn((
            Text::new("→"),
            TextFont { font_size: 14.0, ..default() },
            TextColor(Color::WHITE),
        )).id();
        commands.entity(row_entity).add_child(right_text);
        children.entities.push(right_text);

        let index_text = commands.spawn((
            Text::new(format!("Gen {} of {}", clamped_view + 1, max_view + 1)),
            TextFont { font_size: 11.0, ..default() },
            TextColor(Color::srgb(0.8, 0.8, 0.8)),
        )).id();
        commands.entity(nav_entity).add_child(index_text);
        children.entities.push(index_text);

        let title_entity = commands.spawn((
            Text::new("Body"),
            TextFont { font_size: 14.0, ..default() },
            TextColor(Color::WHITE),
        )).id();
        commands.entity(body_entity).add_child(title_entity);
        children.entities.push(title_entity);

        if clamped_view > 0 && !has_body {
            let no_body = commands.spawn((
                Text::new("No body recorded (no mutation at this ancestor) — showing current body"),
                TextFont { font_size: 10.0, ..default() },
                TextColor(Color::srgb(0.7, 0.7, 0.7)),
            )).id();
            commands.entity(body_entity).add_child(no_body);
            children.entities.push(no_body);
        }

        let cell_offset_y = 150.0;
        for c in body_to_show.iter() {
            let x = c.dx - minx;
            let y = c.dy - miny;
            let color = c.kind.color();
            let col = Color::srgb(color[0], color[1], color[2]);
            let e = commands.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(x as f32 * cell_size),
                    top: Val::Px(y as f32 * cell_size + cell_offset_y),
                    width: Val::Px(cell_size - 2.0),
                    height: Val::Px(cell_size - 2.0),
                    ..default()
                },
                BackgroundColor(col),
            )).id();
            commands.entity(body_entity).add_child(e);
            children.entities.push(e);

                if c.kind == crate::sim::cell::CellKind::Eye {
                    let cell_cx = x as f32 * cell_size + cell_size / 2.0;
                    let cell_cy = y as f32 * cell_size + cell_offset_y + cell_size / 2.0;
                    let sub_size = cell_size / 3.0;
                    let pattern_up = [
                        (0, 0, false), (1, 0, true),  (2, 0, false),
                        (0, 1, false), (1, 1, true),  (2, 1, false),
                        (0, 2, false), (1, 2, false), (2, 2, false),
                    ];
                    let pattern: [(i32, i32, bool); 9] = match c.dir % 4 {
                        0 => pattern_up,
                        1 => [
                            (0, 0, false), (1, 0, false), (2, 0, false),
                            (0, 1, false), (1, 1, true),  (2, 1, true),
                            (0, 2, false), (1, 2, false), (2, 2, false),
                        ],
                        2 => [
                            (0, 0, false), (1, 0, false), (2, 0, false),
                            (0, 1, false), (1, 1, true),  (2, 1, false),
                            (0, 2, false), (1, 2, true),  (2, 2, false),
                        ],
                        _ => [
                            (0, 0, false), (1, 0, false), (2, 0, false),
                            (0, 1, true),  (1, 1, true),  (2, 1, false),
                            (0, 2, false), (1, 2, false), (2, 2, false),
                        ],
                    };
                    for (px, py, is_pupil) in pattern {
                        if !is_pupil { continue; }
                        let offset_x = (px as f32 - 1.0) * sub_size;
                        let offset_y = (py as f32 - 1.0) * sub_size;
                        let pupil_e = commands.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(cell_cx + offset_x - sub_size / 2.0),
                                top: Val::Px(cell_cy + offset_y - sub_size / 2.0),
                                width: Val::Px(sub_size),
                                height: Val::Px(sub_size),
                                ..default()
                            },
                            BackgroundColor(Color::BLACK),
                        )).id();
                        commands.entity(body_entity).add_child(pupil_e);
                        children.entities.push(pupil_e);
                }
            }
        }
        last_id.0 = selected.id;
        last_lineage_index.0 = lineage_index.0;
    }
}

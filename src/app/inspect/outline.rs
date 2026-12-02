//! Outline rendering for the selected organism.

use bevy::prelude::*;

use crate::app::render::grid::CELL_SIZE;
use crate::app::core::SimWorld;

#[derive(Resource, Default)]
pub struct OutlineEntities {
    pub entities: Vec<Entity>,
}

pub fn draw_outline(
    mut commands: Commands,
    sim: Res<SimWorld>,
    selected: Res<crate::app::inspect::SelectedOrganism>,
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
            let e = commands.spawn((Sprite { color: Color::srgb(1.0, 1.0, 0.0), custom_size: Some(Vec2::new(CELL_SIZE + 2.0, t)), ..default() }, Transform::from_translation(Vec3::new(cx, cy + CELL_SIZE / 2.0, 1.1)))).id();
            outline.entities.push(e);
        }
        if !cells.contains(&(cx_i, cy_i - 1)) {
            let e = commands.spawn((Sprite { color: Color::srgb(1.0, 1.0, 0.0), custom_size: Some(Vec2::new(CELL_SIZE + 2.0, t)), ..default() }, Transform::from_translation(Vec3::new(cx, cy - CELL_SIZE / 2.0, 1.1)))).id();
            outline.entities.push(e);
        }
        if !cells.contains(&(cx_i - 1, cy_i)) {
            let e = commands.spawn((Sprite { color: Color::srgb(1.0, 1.0, 0.0), custom_size: Some(Vec2::new(t, CELL_SIZE + 2.0)), ..default() }, Transform::from_translation(Vec3::new(cx - CELL_SIZE / 2.0, cy, 1.1)))).id();
            outline.entities.push(e);
        }
        if !cells.contains(&(cx_i + 1, cy_i)) {
            let e = commands.spawn((Sprite { color: Color::srgb(1.0, 1.0, 0.0), custom_size: Some(Vec2::new(t, CELL_SIZE + 2.0)), ..default() }, Transform::from_translation(Vec3::new(cx + CELL_SIZE / 2.0, cy, 1.1)))).id();
            outline.entities.push(e);
        }
    }
}

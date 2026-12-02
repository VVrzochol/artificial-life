//! RenderCell / EyePupil components, RenderPool / PupilPool resources, and organism drawing.

use bevy::prelude::*;
use bevy::ecs::system::ParamSet;

use crate::app::render::grid::CELL_SIZE;
use crate::app::core::SimWorld;
use crate::app::render::draw::{DrawMode, DrawState};
use crate::sim::cell::CellKind;

#[derive(Component)]
pub struct RenderCell;

#[derive(Component)]
pub struct EyePupil;

#[derive(Resource, Default)]
pub struct RenderPool {
    pub entities: Vec<Entity>,
    pub drawn_step: Option<u64>,
}

#[derive(Resource, Default)]
pub struct PupilPool {
    pub entities: Vec<Entity>,
}

pub fn draw(
    mut commands: Commands,
    mut pool: ResMut<RenderPool>,
    mut pupil_pool: ResMut<PupilPool>,
    mut q_set: ParamSet<(
        Query<(&mut Sprite, &mut Transform, &mut Visibility), With<RenderCell>>,
        Query<(&mut Sprite, &mut Transform, &mut Visibility), With<EyePupil>>,
    )>,
    sim: Res<SimWorld>,
    draw: Res<DrawState>,
) {
    if draw.mode == DrawMode::Pointer && pool.drawn_step == Some(sim.0.step) {
        return;
    }
    pool.drawn_step = Some(sim.0.step);

    let mut cell_i = 0;
    let mut pupil_i = 0;

    let food_color = {
        let c = CellKind::Food.color();
        Color::srgb(c[0], c[1], c[2])
    };

    let wall_color = {
        let c = CellKind::Wall.color();
        Color::srgb(c[0], c[1], c[2])
    };

    if sim.0.food_count() > 0 {
        for (x, y) in sim.0.food_cells() {
            place_cell(&mut commands, &mut pool, &mut q_set.p0(), &mut cell_i, x, y, food_color);
        }
    }

    // Render walls
    let size_x = sim.0.size_x();
    let half_x = sim.0.world_half_x;
    let half_y = sim.0.world_half_y;
    for (i, &has_wall) in sim.0.walls().iter().enumerate() {
        if has_wall {
            let x = (i % size_x) as i32 - half_x;
            let y = (i / size_x) as i32 - half_y;
            place_cell(&mut commands, &mut pool, &mut q_set.p0(), &mut cell_i, x, y, wall_color);
        }
    }

    for org in sim.0.organisms() {
        for cell in &org.genome.cells {
            let c = cell.kind.color();
            place_cell(
                &mut commands,
                &mut pool,
                &mut q_set.p0(),
                &mut cell_i,
                org.x + cell.dx,
                org.y + cell.dy,
                Color::srgb(c[0], c[1], c[2]),
            );
            if cell.kind == CellKind::Eye {
                place_pupil(
                    &mut commands,
                    &mut pupil_pool,
                    &mut q_set.p1(),
                    &mut pupil_i,
                    org.x + cell.dx,
                    org.y + cell.dy,
                    cell.dir,
                );
            }
        }
    }

    for &e in pool.entities.iter().skip(cell_i) {
        if let Ok((_, _, mut vis)) = q_set.p0().get_mut(e) {
            *vis = Visibility::Hidden;
        }
    }
    for &e in pupil_pool.entities.iter().skip(pupil_i) {
        if let Ok((_, _, mut vis)) = q_set.p1().get_mut(e) {
            *vis = Visibility::Hidden;
        }
    }
}

fn place_cell(
    commands: &mut Commands,
    pool: &mut RenderPool,
    q: &mut Query<(&mut Sprite, &mut Transform, &mut Visibility), With<RenderCell>>,
    i: &mut usize,
    x: i32,
    y: i32,
    color: Color,
) {
    let pos = Vec3::new((x as f32 + 0.5) * CELL_SIZE, (y as f32 + 0.5) * CELL_SIZE, 1.0);
    if *i < pool.entities.len() {
        let e = pool.entities[*i];
        if let Ok((mut sprite, mut tf, mut vis)) = q.get_mut(e) {
            sprite.color = color;
            tf.translation = pos;
            *vis = Visibility::Inherited;
        } else {
            let e = spawn_cell(commands, pos, color);
            pool.entities[*i] = e;
        }
    } else {
        let e = spawn_cell(commands, pos, color);
        pool.entities.push(e);
    }
    *i += 1;
}

fn place_pupil(
    commands: &mut Commands,
    pool: &mut PupilPool,
    q: &mut Query<(&mut Sprite, &mut Transform, &mut Visibility), With<EyePupil>>,
    i: &mut usize,
    x: i32,
    y: i32,
    _dir: u8,
) {
    // Main simulation: eyes render as plain white squares, no pupil slit.
    // The slit is kept only in the editor grid and inspector panel.
    let cell_pos = Vec3::new((x as f32 + 0.5) * CELL_SIZE, (y as f32 + 0.5) * CELL_SIZE, 1.1);
    let sub_size = (CELL_SIZE - 1.0) / 2.0;

    if *i < pool.entities.len() {
        let e = pool.entities[*i];
        if let Ok((mut sprite, mut tf, mut vis)) = q.get_mut(e) {
            sprite.color = Color::srgb(0.1, 0.1, 0.1);
            tf.translation = cell_pos;
            tf.scale = Vec3::new(1.0, 1.0, 1.0);
            tf.rotation = Quat::IDENTITY;
            sprite.custom_size = Some(Vec2::splat(sub_size * 0.9));
            *vis = Visibility::Hidden;
        } else {
            let e = spawn_pupil(commands, cell_pos, sub_size * 0.9);
            pool.entities[*i] = e;
        }
    } else {
        let e = spawn_pupil(commands, cell_pos, sub_size * 0.9);
        pool.entities.push(e);
    }
    *i += 1;
}

fn spawn_cell(commands: &mut Commands, pos: Vec3, color: Color) -> Entity {
    commands
        .spawn((
            Sprite {
                color,
                custom_size: Some(Vec2::splat(CELL_SIZE - 1.0)),
                ..default()
            },
            Transform::from_translation(pos),
            Visibility::Inherited,
            RenderCell,
        ))
        .id()
}

fn spawn_pupil(commands: &mut Commands, pos: Vec3, size: f32) -> Entity {
    commands
        .spawn((
            Sprite {
                color: Color::srgb(0.1, 0.1, 0.1),
                custom_size: Some(Vec2::splat(size)),
                ..default()
            },
            Transform::from_translation(pos),
            Visibility::Inherited,
            EyePupil,
        ))
        .id()
}

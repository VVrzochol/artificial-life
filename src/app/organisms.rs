use bevy::prelude::*;
use bevy::ecs::system::ParamSet;

use crate::app::grid::CELL_SIZE;
use crate::app::SimWorld;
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
    draw: Res<crate::app::draw::DrawState>,
) {
    if draw.mode == crate::app::draw::DrawMode::Pointer
        && pool.drawn_step == Some(sim.0.step)
    {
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
    dir: u8,
) {
    let cell_pos = Vec3::new((x as f32 + 0.5) * CELL_SIZE, (y as f32 + 0.5) * CELL_SIZE, 1.1);
    let sub_size = (CELL_SIZE - 1.0) / 3.0;

    // 3x3 pattern for "looking up": pupils at top-middle and center
    // py=0 is top row, py=2 is bottom row (flipped for Bevy)
    let pattern_up = [
        (0, 0, false), (1, 0, true),  (2, 0, false),
        (0, 1, false), (1, 1, true),  (2, 1, false),
        (0, 2, false), (1, 2, false), (2, 2, false),
    ];

    // Rotate pattern based on direction
    // Up has pupils at center (1,1) and top-middle (1,0)
    // Right (90° CW): center (1,1) and right-middle (2,1)
    // Down (180°): center (1,1) and bottom-middle (1,2)
    // Left (270° CW): center (1,1) and left-middle (0,1)
    let pattern: [(i32, i32, bool); 9] = match dir % 4 {
        0 => pattern_up, // up: center + top-middle
        1 => [ // right: center + right-middle
            (0, 0, false), (1, 0, false), (2, 0, false),
            (0, 1, false), (1, 1, true),  (2, 1, true),
            (0, 2, false), (1, 2, false), (2, 2, false),
        ],
        2 => [ // down: center + bottom-middle
            (0, 0, false), (1, 0, false), (2, 0, false),
            (0, 1, false), (1, 1, true),  (2, 1, false),
            (0, 2, false), (1, 2, true),  (2, 2, false),
        ],
        _ => [ // left: center + left-middle
            (0, 0, false), (1, 0, false), (2, 0, false),
            (0, 1, true),  (1, 1, true),  (2, 1, false),
            (0, 2, false), (1, 2, false), (2, 2, false),
        ],
    };

    for (px, py, is_pupil) in pattern {
        if !is_pupil { continue; }
        
        let offset_x = (px as f32 - 1.0) * sub_size;
        let offset_y = (1.0 - py as f32) * sub_size; // y flipped for Bevy coords
        let pupil_pos = Vec3::new(cell_pos.x + offset_x, cell_pos.y + offset_y, cell_pos.z);

        if *i < pool.entities.len() {
            let e = pool.entities[*i];
            if let Ok((mut sprite, mut tf, mut vis)) = q.get_mut(e) {
                sprite.color = Color::srgb(0.1, 0.1, 0.1);
                tf.translation = pupil_pos;
                tf.scale = Vec3::new(1.0, 1.0, 1.0);
                tf.rotation = Quat::IDENTITY;
                sprite.custom_size = Some(Vec2::splat(sub_size));
                *vis = Visibility::Inherited;
            } else {
                let e = spawn_pupil(commands, pupil_pos, sub_size);
                pool.entities[*i] = e;
            }
        } else {
            let e = spawn_pupil(commands, pupil_pos, sub_size);
            pool.entities.push(e);
        }
        *i += 1;
    }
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
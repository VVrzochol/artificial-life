pub const CELL_SIZE: f32 = 16.0;
const COLOR: bevy::prelude::Color = bevy::prelude::Color::srgb(0.2, 0.22, 0.25);
const AXIS_COLOR: bevy::prelude::Color = bevy::prelude::Color::srgb(0.35, 0.38, 0.42);

use bevy::prelude::*;

pub fn draw(sim: Res<crate::app::core::SimWorld>, mut gizmos: Gizmos) {
    let half_x = sim.0.world_half_x;
    let half_y = sim.0.world_half_y;
    let extent_x = half_x as f32 * CELL_SIZE;
    let extent_y = half_y as f32 * CELL_SIZE;
    // Horizontal lines (constant y)
    for i in -half_y..=half_y {
        let p = i as f32 * CELL_SIZE;
        let color = if i == 0 { AXIS_COLOR } else { COLOR };
        gizmos.line_2d(Vec2::new(-extent_x, p), Vec2::new(extent_x, p), color);
    }
    // Vertical lines (constant x)
    for i in -half_x..=half_x {
        let p = i as f32 * CELL_SIZE;
        let color = if i == 0 { AXIS_COLOR } else { COLOR };
        gizmos.line_2d(Vec2::new(p, -extent_y), Vec2::new(p, extent_y), color);
    }
}

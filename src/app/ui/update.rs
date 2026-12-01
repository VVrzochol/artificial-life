use bevy::prelude::*;

use crate::app::ui::components::*;
use crate::app::ui::input::{FocusedInput, InputKind};

pub fn update_text(
    time: Res<Time<Fixed>>,
    sim: Res<crate::app::SimWorld>,
    focused: Res<FocusedInput>,
    mut step_text: Query<&mut Text, (With<StepText>, Without<InputFieldText>, Without<PauseText>, Without<MultiMutText>)>,
    mut pause_text: Query<
        &mut Text,
        (With<PauseText>, Without<StepText>, Without<InputFieldText>, Without<MultiMutText>),
    >,
    mut multi_text: Query<(&mut Text, &mut TextColor), (With<MultiMutText>, Without<InputFieldText>, Without<StepText>, Without<PauseText>)>,
    mut fill: Query<&mut Node, With<SpeedFill>>,
    mut input_texts: Query<(&InputFieldText, &mut Text)>,
) {
    let tps = (1.0 / time.timestep().as_secs_f64().max(0.001)).clamp(1.0, 1000.0);

    if let Ok(mut t) = step_text.single_mut() {
        **t = format!("Step: {}", sim.0.step);
    }
    if let Ok(mut t) = pause_text.single_mut() {
        **t = if sim.0.paused { "Start".to_string() } else { "Stop".to_string() };
    }
    if let Ok((mut t, mut c)) = multi_text.single_mut() {
        if sim.0.multiple_mutations {
            **t = "ON".to_string();
            c.0 = Color::srgb(0.2, 0.8, 0.2);
        } else {
            **t = "OFF".to_string();
            c.0 = Color::srgb(0.8, 0.2, 0.2);
        }
    }

    let prod_str = format!("{:.0}%", sim.0.production_chance * 100.0);
    let life_str = format!("{:.0}x", sim.0.lifespan_multiplier);
    let max_str = format!("{}", sim.0.max_organisms);
    let mut_str = format!("{:.0}%", sim.0.mutation_rate * 100.0);
    let energy_str = format!("{:.2}", sim.0.energy_cost);
    let world_w_str = format!("{}", sim.0.world_half_x * 2);
    let world_h_str = format!("{}", sim.0.world_half_y * 2);
    let tps_str = format!("{:.0}", 1.0 / time.timestep().as_secs_f64());

    for (field, mut text) in &mut input_texts {
        if focused.kind == Some(field.kind) {
            if !focused.buffer.is_empty() {
                text.0 = focused.buffer.clone();
            }
        } else {
            text.0 = match field.kind {
                InputKind::Production => prod_str.clone(),
                InputKind::Lifespan => life_str.clone(),
                InputKind::MaxOrganisms => max_str.clone(),
                InputKind::Mutation => mut_str.clone(),
                InputKind::EnergyCost => energy_str.clone(),
                InputKind::WorldSizeX => world_w_str.clone(),
                InputKind::WorldSizeY => world_h_str.clone(),
                InputKind::Tps => tps_str.clone(),
            };
        }
    }

    if let Ok(mut node) = fill.single_mut() {
        let pct = ((tps - 1.0) / 999.0) * 100.0;
        node.width = Val::Percent(pct as f32);
    }
}
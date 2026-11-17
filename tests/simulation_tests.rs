use af_1::sim::{Simulation, Genome, Brain, Rng, CellKind, Organism};
use af_1::sim::brain::Decision;
use af_1::sim::cell::BodyCell;

#[test]
fn test_simulation_creation() {
    let sim = Simulation::new();
    assert_eq!(sim.step, 0);
    assert_eq!(sim.organisms().len(), 1);
    assert_eq!(sim.organisms()[0].genome.cells.len(), 3);
    assert!(!sim.paused);
}

#[test]
fn test_simulation_tick_increments_step() {
    let mut sim = Simulation::new();
    sim.tick();
    assert_eq!(sim.step, 1);
    sim.tick();
    assert_eq!(sim.step, 2);
}

#[test]
fn test_organism_ages_and_dies() {
    let mut sim = Simulation::new();
    sim.lifespan_multiplier = 1.0; // lifespan = cell_count * 1.0 = 3
    
    // Age to death (3 ticks)
    for _ in 0..3 {
        sim.tick();
    }
    
    // Organism should be dead, converted to food
    assert_eq!(sim.organisms().len(), 0);
    assert!(sim.food_count() > 0);
}

#[test]
fn test_mouth_eats_food() {
    let mut sim = Simulation::new();
    sim.production_chance = 0.0; // Disable production to isolate eating test
    
    // Find mouth position - starter genome has mouth at (0,0)
    let mouth_cell = sim.organisms()[0].genome.cells.iter()
        .find(|c| c.kind == CellKind::Mouth).unwrap();
    let mouth_x = sim.organisms()[0].x + mouth_cell.dx;
    let mouth_y = sim.organisms()[0].y + mouth_cell.dy;
    
    // Add food at mouth position + right (mouth eats adjacent 4-dir)
    let food_x = mouth_x + 1;
    let food_y = mouth_y;
    let idx = sim.idx(food_x, food_y);
    sim.food_mut()[idx] = true;
    *sim.food_count_mut() = 1;
    
    // Need to rebuild maps so food is known
    sim.rebuild_maps();
    
    let initial_food_eaten = sim.organisms()[0].food_eaten;
    sim.tick();
    
    assert_eq!(sim.organisms()[0].food_eaten, initial_food_eaten + 1);
    assert_eq!(sim.food_count(), 0);
}

#[test]
fn test_reproduction_creates_offspring() {
    let mut sim = Simulation::new();
    sim.mutation_rate = 0.0; // No mutation for predictable test
    sim.max_organisms = 10;
    
    // Give organism enough food to reproduce (cost = 3 cells)
    sim.organisms_mut()[0].food_eaten = 3;
    
    sim.tick();
    
    assert_eq!(sim.organisms().len(), 2);
    assert_eq!(sim.organisms()[0].food_eaten, 0); // Cost deducted
    assert_eq!(sim.organisms()[1].age, 0); // Child starts at age 0
    assert_eq!(sim.organisms()[1].genome.cells.len(), 3); // Same genome
}

#[test]
fn test_reproduction_respects_max_organisms() {
    let mut sim = Simulation::new();
    sim.mutation_rate = 0.0;
    sim.max_organisms = 2;
    
    sim.organisms_mut()[0].food_eaten = 100; // Enough for many children
    
    sim.tick();
    
    assert_eq!(sim.organisms().len(), 2); // Capped at max_organisms
}

#[test]
fn test_mover_moves() {
    let mut sim = Simulation::new();
    
    // Add mover to genome
    sim.organisms_mut()[0].genome.cells.push(BodyCell {
        dx: 0, dy: 0, kind: CellKind::Mover, dir: 0,
    });
    sim.organisms_mut()[0].genome.enforce_constraints();
    sim.organisms_mut()[0].move_range = 10;
    
    let initial_pos = (sim.organisms()[0].x, sim.organisms()[0].y);
    
    // Move several ticks
    for _ in 0..5 {
        sim.tick();
    }
    
    // Position should have changed
    assert_ne!((sim.organisms()[0].x, sim.organisms()[0].y), initial_pos);
}

#[test]
fn test_killer_damages_adjacent() {
    let mut sim = Simulation::new();
    
    // Add killer to organism 0 at position (1, 0) relative to organism
    sim.organisms_mut()[0].genome.cells.push(BodyCell {
        dx: 1, dy: 0, kind: CellKind::Killer, dir: 0,
    });
    sim.organisms_mut()[0].genome.enforce_constraints();
    
    // Add a second organism at (2, 0) - adjacent to killer at (1, 0)
    let mut org2 = sim.organisms()[0].clone();
    org2.id = 1;
    org2.x = 2;
    org2.y = 0;
    org2.food_eaten = 0;
    // Remove killer from org2
    org2.genome.cells.retain(|c| c.kind != CellKind::Killer);
    sim.organisms_mut().push(org2);
    sim.rebuild_maps();
    
    let initial_damage = sim.organisms()[1].damage;
    sim.tick();
    
    assert!(sim.organisms()[1].damage > initial_damage);
}

#[test]
fn test_armor_blocks_killer() {
    let mut sim = Simulation::new();
    
    // Organism 0 has killer at (1, 0)
    sim.organisms_mut()[0].genome.cells.push(BodyCell {
        dx: 1, dy: 0, kind: CellKind::Killer, dir: 0,
    });
    sim.organisms_mut()[0].genome.enforce_constraints();
    
    // Create org2 with BOTH cells armored (mouth and armor) to fully protect from 8-neighbor killer
    // Killer at (1,0) hits 8 neighbors including (2,0) and (2,1)
    // So we put armor on both cells of org1
    let mut org2 = Organism {
        id: 1,
        x: 2,
        y: 0,
        energy: 100.0,
        age: 0,
        food_eaten: 0,
        damage: 0,
        genome: Genome { cells: vec![] },
        brain: Brain::new(),
        move_dir: (0, 1),
        move_count: 0,
        move_range: 4,
    };
    // Put armor on the center pivot cell (mouth replaced with armor)
    org2.genome.cells.push(BodyCell {
        dx: 0, dy: 0, kind: CellKind::Armor, dir: 0,
    });
    // Add another armor cell at (0, 1) relative = (2, 1) absolute - also in killer range
    org2.genome.cells.push(BodyCell {
        dx: 0, dy: 1, kind: CellKind::Armor, dir: 0,
    });
    org2.genome.enforce_constraints();
    sim.organisms_mut().push(org2);
    sim.rebuild_maps();
    
    let initial_damage = sim.organisms()[1].damage;
    sim.tick();
    
    // All cells in killer range are armored, so no damage
    assert_eq!(sim.organisms()[1].damage, initial_damage);
}

#[test]
fn test_producer_spawns_food() {
    let mut sim = Simulation::new();
    sim.production_chance = 1.0; // Always produce
    
    // Organism has no mover, has producer
    sim.organisms_mut()[0].genome.cells.retain(|c| c.kind != CellKind::Mover);
    
    let initial_food = sim.food_count();
    sim.tick();
    
    assert!(sim.food_count() > initial_food);
}

#[test]
fn test_producer_blocked_by_mover() {
    let mut sim = Simulation::new();
    sim.production_chance = 1.0;
    
    // Add mover - should block production
    sim.organisms_mut()[0].genome.cells.push(BodyCell {
        dx: 0, dy: 0, kind: CellKind::Mover, dir: 0,
    });
    sim.organisms_mut()[0].genome.enforce_constraints();
    
    let initial_food = sim.food_count();
    sim.tick();
    
    assert_eq!(sim.food_count(), initial_food); // No food produced
}

#[test]
fn test_world_resize_preserves_organisms() {
    let mut sim = Simulation::new();
    
    sim.resize_world(50, 50); // Smaller world
    
    assert_eq!(sim.world_half_x, 50);
    assert_eq!(sim.world_half_y, 50);
    assert_eq!(sim.organisms().len(), 1); // Organism at origin still fits
}

#[test]
fn test_world_resize_removes_out_of_bounds() {
    let mut sim = Simulation::new();
    
    // Move organism to x=29 - world half_x is 100, so this is in bounds
    // When resized to half_x=30, organism center at x=29 is in bounds
    // But cell at dx=1 -> x=30 is OUT of bounds (bounds are -30 to 29)
    // So organism is removed, but cells at x=28, 29 become food
    sim.organisms_mut()[0].x = 29;
    sim.organisms_mut()[0].y = 0;
    sim.rebuild_maps();
    
    // Resize to half_x=30, organism has cell at x=30 which is out of bounds
    sim.resize_world(30, 50); // Smaller world, organism removed due to cell at x=30
    
    assert_eq!(sim.organisms().len(), 0); // Organism removed
    // Cells at x=28, 29 were in bounds and became food
    assert!(sim.food_count() > 0); // Converted to food
}

#[test]
fn test_reset_preserves_config() {
    let mut sim = Simulation::new();
    sim.production_chance = 0.1;
    sim.lifespan_multiplier = 200.0;
    sim.max_organisms = 500;
    sim.mutation_rate = 0.1;
    
    sim.tick();
    sim.tick();
    
    sim.reset();
    
    assert_eq!(sim.step, 0);
    assert_eq!(sim.production_chance, 0.1);
    assert_eq!(sim.lifespan_multiplier, 200.0);
    assert_eq!(sim.max_organisms, 500);
    assert_eq!(sim.mutation_rate, 0.1);
    assert_eq!(sim.organisms().len(), 1);
    assert_eq!(sim.world_half_x, 100);
    assert_eq!(sim.world_half_y, 75);
}

#[test]
fn test_genome_starter_has_center_pivot() {
    let genome = Genome::starter();
    
    assert!(genome.cells.iter().any(|c| c.dx == 0 && c.dy == 0));
    assert_eq!(genome.cells.len(), 3);
}

#[test]
fn test_genome_mutation_preserves_center() {
    let mut rng = Rng::new(42);
    let mut genome = Genome::starter();
    
    for _ in 0..100 {
        genome.mutate(&mut rng);
    }
    
    assert!(genome.cells.iter().any(|c| c.dx == 0 && c.dy == 0));
    assert!(!genome.cells.is_empty());
}

#[test]
fn test_genome_has_mover_eye_detection() {
    let mut genome = Genome::starter();
    
    assert!(!genome.has_mover());
    assert!(!genome.has_eyes());
    
    genome.cells.push(BodyCell {
        dx: 1, dy: 0, kind: CellKind::Mover, dir: 0,
    });
    assert!(genome.has_mover());
    
    genome.cells.push(BodyCell {
        dx: 0, dy: 1, kind: CellKind::Eye, dir: 0,
    });
    assert!(genome.has_eyes());
}

#[test]
fn test_brain_default_decisions() {
    let brain = Brain::new();
    
    assert_eq!(brain.decision_for(CellKind::Food), Decision::Chase);
    assert_eq!(brain.decision_for(CellKind::Killer), Decision::Retreat);
    assert_eq!(brain.decision_for(CellKind::Mouth), Decision::Neutral);
    assert_eq!(brain.decision_for_rotate(), Decision::Neutral);
}

#[test]
fn test_brain_mutate_changes_decision() {
    let mut rng = Rng::new(123);
    
    // Run multiple times to be sure
    let mut changed = false;
    for _ in 0..100 {
        let mut b = Brain::new();
        let orig = b.decide_food;
        b.mutate(&mut rng);
        if b.decide_food != orig {
            changed = true;
            break;
        }
    }
    assert!(changed);
}

#[test]
fn test_brain_perturb_changes_some() {
    let mut brain = Brain::new();
    let mut rng = Rng::new(456);
    
    brain.perturb(&mut rng);
    
    // Food should remain Chase (essential for survival)
    assert_eq!(brain.decide_food, Decision::Chase);
    // Others should have small mutations - at least one should differ from default
    let defaults = [
        brain.decide_mouth, brain.decide_producer, brain.decide_mover,
        brain.decide_killer, brain.decide_armor, brain.decide_eye,
        brain.decide_rotate,
    ];
    // Not all should be Neutral (since perturb does small steps)
    assert!(!defaults.iter().all(|d| *d == Decision::Neutral));
}

#[test]
fn test_rng_deterministic() {
    let mut rng1 = Rng::new(42);
    let mut rng2 = Rng::new(42);
    
    for _ in 0..1000 {
        assert_eq!(rng1.next_u64(), rng2.next_u64());
        assert_eq!(rng1.next_f32(), rng2.next_f32());
    }
}

#[test]
fn test_rng_different_seeds() {
    let mut rng1 = Rng::new(42);
    let mut rng2 = Rng::new(43);
    
    let mut different = false;
    for _ in 0..100 {
        if rng1.next_u64() != rng2.next_u64() {
            different = true;
            break;
        }
    }
    assert!(different);
}

#[test]
fn test_cell_kind_from_u8() {
    assert_eq!(CellKind::from_u8(0), Some(CellKind::Mouth));
    assert_eq!(CellKind::from_u8(1), Some(CellKind::Producer));
    assert_eq!(CellKind::from_u8(2), Some(CellKind::Mover));
    assert_eq!(CellKind::from_u8(3), Some(CellKind::Killer));
    assert_eq!(CellKind::from_u8(4), Some(CellKind::Armor));
    assert_eq!(CellKind::from_u8(5), Some(CellKind::Eye));
    assert_eq!(CellKind::from_u8(6), Some(CellKind::Food));
    assert_eq!(CellKind::from_u8(7), None);
    assert_eq!(CellKind::from_u8(255), None);
}

#[test]
fn test_cell_kind_colors() {
    assert_eq!(CellKind::Mouth.color(), [1.0, 0.5, 0.0]);
    assert_eq!(CellKind::Producer.color(), [0.0, 1.0, 0.2]);
    assert_eq!(CellKind::Mover.color(), [0.5, 0.8, 1.0]);
    assert_eq!(CellKind::Killer.color(), [1.0, 0.0, 0.0]);
    assert_eq!(CellKind::Armor.color(), [0.5, 0.0, 1.0]);
    assert_eq!(CellKind::Eye.color(), [1.0, 1.0, 1.0]);
    assert_eq!(CellKind::Food.color(), [0.0, 0.3, 0.8]);
}

#[test]
fn test_simulation_deterministic_with_same_seed() {
    let mut sim1 = Simulation::new();
    let mut sim2 = Simulation::new();
    
    for _ in 0..50 {
        sim1.tick();
        sim2.tick();
    }
    
    assert_eq!(sim1.step, sim2.step);
    assert_eq!(sim1.organisms().len(), sim2.organisms().len());
    assert_eq!(sim1.food_count(), sim2.food_count());
    for (o1, o2) in sim1.organisms().iter().zip(sim2.organisms().iter()) {
        assert_eq!(o1.x, o2.x);
        assert_eq!(o1.y, o2.y);
        assert_eq!(o1.genome.cells.len(), o2.genome.cells.len());
    }
}

#[test]
fn test_eye_and_mover_rotate() {
    let mut sim = Simulation::new();
    
    // Add both eye and mover to organism
    sim.organisms_mut()[0].genome.cells.push(BodyCell {
        dx: 1, dy: 0, kind: CellKind::Eye, dir: 0,
    });
    sim.organisms_mut()[0].genome.cells.push(BodyCell {
        dx: 0, dy: 1, kind: CellKind::Mover, dir: 0,
    });
    sim.organisms_mut()[0].genome.enforce_constraints();
    sim.organisms_mut()[0].move_range = 10;
    
    // Set brain to rotate (for vision tick rotation)
    sim.organisms_mut()[0].brain.decide_rotate = Decision::RotateLeft;
    sim.organisms_mut()[0].brain.decide_food = Decision::Chase;
    sim.organisms_mut()[0].brain.decide_mover = Decision::Chase;
    
    let initial_dir = sim.organisms()[0].genome.cells.iter()
        .find(|c| c.kind == CellKind::Eye).unwrap().dir;
    
    // Run several ticks - should rotate due to 15% random chance in movement tick
    // and/or vision tick if something is seen
    let mut rotated = false;
    for _ in 0..100 {
        sim.tick();
        let current_dir = sim.organisms()[0].genome.cells.iter()
            .find(|c| c.kind == CellKind::Eye).unwrap().dir;
        if current_dir != initial_dir {
            rotated = true;
            break;
        }
    }
    
    // Should have rotated at least once (15% chance per tick, virtually certain in 100 ticks)
    assert!(rotated, "Organism with eye and mover should rotate within 100 ticks");
}
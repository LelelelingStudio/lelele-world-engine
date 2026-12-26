use hecs::World as HecsWorld;
use lwe_core::World as PrototypeWorld;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

const ENTITY_COUNT: u64 = 5_000;
const UPDATE_PASSES: usize = 20;
const POSITION_SCHEMA: &str = "benchmark.position";
const VELOCITY_SCHEMA: &str = "benchmark.velocity";

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
struct Position {
    x: i64,
    y: i64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
struct Velocity {
    x: i64,
    y: i64,
}

fn measure_prototype() -> Result<(Duration, Duration, i64), Box<dyn std::error::Error>> {
    let mut world = PrototypeWorld::new(1);
    world.register_component_schema(POSITION_SCHEMA, 1)?;
    world.register_component_schema(VELOCITY_SCHEMA, 1)?;
    world.start()?;

    let setup_start = Instant::now();
    let mut first_entity = None;
    for _ in 0..ENTITY_COUNT {
        let entity = world.create_entity()?;
        first_entity.get_or_insert(entity);
        world.attach_component(entity, POSITION_SCHEMA, &Position { x: 0, y: 0 })?;
        world.attach_component(entity, VELOCITY_SCHEMA, &Velocity { x: 1, y: 2 })?;
    }
    let setup_time = setup_start.elapsed();

    let update_start = Instant::now();
    for _ in 0..UPDATE_PASSES {
        let entities = world.entities_with_component(POSITION_SCHEMA)?;
        for entity in entities {
            let mut position: Position = world
                .get_component(entity, POSITION_SCHEMA)?
                .expect("position component exists");
            let velocity: Velocity = world
                .get_component(entity, VELOCITY_SCHEMA)?
                .expect("velocity component exists");
            position.x += velocity.x;
            position.y += velocity.y;
            world.update_component(entity, POSITION_SCHEMA, &position)?;
        }
    }
    let update_time = update_start.elapsed();

    let first_entity = first_entity.expect("benchmark creates at least one entity");
    let position: Position = world
        .get_component(first_entity, POSITION_SCHEMA)?
        .expect("position component exists");
    let expected = UPDATE_PASSES as i64;
    assert_eq!(position.x, expected);
    assert_eq!(position.y, expected * 2);

    Ok((setup_time, update_time, position.x))
}

fn measure_hecs() -> (Duration, Duration, i64) {
    let mut world = HecsWorld::new();

    let setup_start = Instant::now();
    let mut first_entity = None;
    for _ in 0..ENTITY_COUNT {
        let entity = world.spawn((Position { x: 0, y: 0 }, Velocity { x: 1, y: 2 }));
        first_entity.get_or_insert(entity);
    }
    let setup_time = setup_start.elapsed();

    let update_start = Instant::now();
    for _ in 0..UPDATE_PASSES {
        for (mut position, velocity) in world.query_mut::<(&mut Position, &Velocity)>() {
            position.x += velocity.x;
            position.y += velocity.y;
        }
    }
    let update_time = update_start.elapsed();

    let first_entity = first_entity.expect("benchmark creates at least one entity");
    let position = world
        .get::<&Position>(first_entity)
        .expect("position component exists");
    let expected = UPDATE_PASSES as i64;
    assert_eq!(position.x, expected);
    assert_eq!(position.y, expected * 2);

    (setup_time, update_time, position.x)
}

fn print_result(name: &str, setup: Duration, update: Duration) {
    println!(
        "{name}: setup={:.3} ms, updates={:.3} ms ({} entities × {} passes)",
        setup.as_secs_f64() * 1_000.0,
        update.as_secs_f64() * 1_000.0,
        ENTITY_COUNT,
        UPDATE_PASSES
    );
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (prototype_setup, prototype_update, prototype_value) = measure_prototype()?;
    let (hecs_setup, hecs_update, hecs_value) = measure_hecs();

    assert_eq!(prototype_value, hecs_value);

    println!("Lelele World Engine — ECS comparison (diagnostic, not a performance claim)");
    println!("Rust benchmark: {ENTITY_COUNT} entities, {UPDATE_PASSES} update passes");
    print_result(
        "Current JSON/BTreeMap prototype",
        prototype_setup,
        prototype_update,
    );
    print_result("hecs typed ECS", hecs_setup, hecs_update);
    println!("Both implementations produced the same final component value: {prototype_value}");
    Ok(())
}

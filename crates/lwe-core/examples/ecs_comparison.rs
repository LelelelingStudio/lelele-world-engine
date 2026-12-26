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
    world.register_component_schema::<Position>(POSITION_SCHEMA, 1)?;
    world.register_component_schema::<Velocity>(VELOCITY_SCHEMA, 1)?;
    world.start()?;

    let setup_start = Instant::now();
    for _ in 0..ENTITY_COUNT {
        let entity = world.create_entity()?;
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

    let mut checksum = 0;
    for entity in world.entities_with_component(POSITION_SCHEMA)? {
        let position: Position = world
            .get_component(entity, POSITION_SCHEMA)?
            .expect("position component exists");
        checksum += position.x;
    }
    let expected_checksum = ENTITY_COUNT as i64 * UPDATE_PASSES as i64;
    assert_eq!(checksum, expected_checksum);

    Ok((setup_time, update_time, checksum))
}

fn measure_hecs() -> (Duration, Duration, i64) {
    let mut world = HecsWorld::new();

    let setup_start = Instant::now();
    for _ in 0..ENTITY_COUNT {
        world.spawn((Position { x: 0, y: 0 }, Velocity { x: 1, y: 2 }));
    }
    let setup_time = setup_start.elapsed();

    let update_start = Instant::now();
    for _ in 0..UPDATE_PASSES {
        for (position, velocity) in world.query_mut::<(&mut Position, &Velocity)>() {
            position.x += velocity.x;
            position.y += velocity.y;
        }
    }
    let update_time = update_start.elapsed();

    let checksum = world
        .query::<&Position>()
        .iter()
        .map(|position| position.x)
        .sum::<i64>();
    let expected_checksum = ENTITY_COUNT as i64 * UPDATE_PASSES as i64;
    assert_eq!(checksum, expected_checksum);

    (setup_time, update_time, checksum)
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

    println!("Lelele World Engine — typed ECS wrapper comparison (diagnostic only)");
    println!("Rust benchmark: {ENTITY_COUNT} entities, {UPDATE_PASSES} update passes");
    print_result(
        "LWE typed component API",
        prototype_setup,
        prototype_update,
    );
    print_result("hecs direct query API", hecs_setup, hecs_update);
    println!("Both implementations produced the same checksum: {prototype_value}");
    Ok(())
}
